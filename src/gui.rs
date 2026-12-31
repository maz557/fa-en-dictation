//! Native Win32 GUI: one reliable hold-to-talk recording path, recording indicator,
//! tested insertion modes, failure/recovery states, tray icon and single instance.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, Ordering};
use std::sync::{Arc, Mutex, OnceLock, mpsc};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use tinyasr::{Event, Models, Options, Session};

use crate::config::{InsertMode, LangMode, Settings, is_fresh_install, load_settings, save_settings};
use crate::hotwords::{Hotword, add_term, bias_terms, load_hotwords};
use crate::{
    HOTWORD_BOOST, Resampler, SAMPLE_RATE, apply_output_layers, detect_lang, foreground_window,
    insert_text, join_words, load_en, load_fa, load_lid, set_clipboard_text, to_mono,
    transcribe_utterance,
};

struct Status {
    phase: String,
    model: String,
    lid: String,
    committed: String,
    live: String,
    error: String,
    notice: String,
}

pub(crate) struct Shared {
    running: AtomicBool,
    ready: AtomicBool,
    cancel: AtomicBool,
    recording: AtomicBool,
    hotkey_held: AtomicBool,
    target: AtomicIsize,
    last_target: AtomicIsize,
    main_hwnd: AtomicIsize,
    settings: Mutex<Settings>,
    status: Mutex<Status>,
}

impl Shared {
    fn new(settings: Settings) -> Self {
        Self {
            running: AtomicBool::new(false),
            ready: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
            recording: AtomicBool::new(false),
            hotkey_held: AtomicBool::new(false),
            target: AtomicIsize::new(0),
            last_target: AtomicIsize::new(0),
            main_hwnd: AtomicIsize::new(0),
            settings: Mutex::new(settings),
            status: Mutex::new(Status {
                phase: "در حال بارگذاری مدل...".into(),
                model: "—".into(),
                lid: "—".into(),
                committed: String::new(),
                live: String::new(),
                error: String::new(),
                notice: String::new(),
            }),
        }
    }
}

// ---------------------------------------------------------------- worker

struct Mic {
    _stream: cpal::Stream,
    rx: mpsc::Receiver<Vec<f32>>,
    rate: u32,
}

fn find_device(host: &cpal::Host, name: &str) -> Option<cpal::Device> {
    if !name.is_empty() {
        if let Ok(devs) = host.input_devices() {
            for d in devs {
                if d.name().map(|n| n == name).unwrap_or(false) {
                    return Some(d);
                }
            }
        }
    }
    host.default_input_device()
}

fn open_stream(device: &cpal::Device) -> Result<(cpal::Stream, mpsc::Receiver<Vec<f32>>, u32), String> {
    let cfg = device.default_input_config().map_err(|e| e.to_string())?;
    let (fmt, rate, ch) = (cfg.sample_format(), cfg.sample_rate().0, cfg.channels() as usize);
    let (tx, rx) = mpsc::channel::<Vec<f32>>();
    let err_fn = |e: cpal::StreamError| eprintln!("[mic error] {e}");
    let stream = match fmt {
        cpal::SampleFormat::F32 => device.build_input_stream(&cfg.clone().into(), move |data: &[f32], _| { let _ = tx.send(to_mono(data, ch)); }, err_fn, None),
        cpal::SampleFormat::I16 => device.build_input_stream(&cfg.clone().into(), move |data: &[i16], _| { let _ = tx.send(to_mono(data, ch)); }, err_fn, None),
        cpal::SampleFormat::U16 => device.build_input_stream(&cfg.clone().into(), move |data: &[u16], _| { let _ = tx.send(to_mono(data, ch)); }, err_fn, None),
        cpal::SampleFormat::I32 => device.build_input_stream(&cfg.clone().into(), move |data: &[i32], _| { let _ = tx.send(to_mono(data, ch)); }, err_fn, None),
        cpal::SampleFormat::F64 => device.build_input_stream(&cfg.clone().into(), move |data: &[f64], _| { let _ = tx.send(to_mono(data, ch)); }, err_fn, None),
        other => return Err(format!("فرمت میکروفون پشتیبانی نشد: {other}")),
    }.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, rx, rate))
}

fn open_mic(device_name: &str) -> Result<Mic, String> {
    let host = cpal::default_host();
    let device = find_device(&host, device_name).ok_or("میکروفونی یافت نشد")?;
    let (stream, rx, rate) = open_stream(&device).map_err(|e| format!("میکروفون: {e}"))?;
    Ok(Mic { _stream: stream, rx, rate })
}

fn beep(enabled: bool, start: bool) {
    if !enabled {
        return;
    }
    unsafe {
        // MB_ICONASTERISK is non-blocking and available on every supported Windows.
        let _ = if start { MessageBeep(0x40) } else { MessageBeep(0x30) };
    }
}

fn append_committed(prior: &str, new_text: &str) -> String {
    if new_text.is_empty() {
        return prior.to_string();
    }
    if prior.is_empty() {
        return new_text.to_string();
    }
    format!("{prior}\n{new_text}")
}

#[cfg(test)]
mod tests {
    use super::{PreviewText, append_committed};

    #[test]
    fn committed_transcript_appends_without_losing_prior_text() {
        assert_eq!(append_committed("", "اول"), "اول");
        assert_eq!(append_committed("اول", ""), "اول");
        assert_eq!(append_committed("اول", "دوم"), "اول\nدوم");
    }

    #[test]
    fn live_preview_combines_commits_and_partial_and_canonicalizes() {
        use tinyasr::{Event, Word};
        let w = |text: &str| Word { text: text.to_string(), start: 0.0, end: 0.0, join: false };
        let hw = vec![crate::hotwords::Hotword { term: "fastapi".into(), canonical: Some("FastAPI".into()) }];
        let mut pt = PreviewText::new(hw, false, false, false);
        let ev1 = vec![Event::Partial { open: vec![w("fast"), w("api")], tail: vec![w("server")] }];
        assert_eq!(pt.apply(ev1).as_deref(), Some("fast api server"));
        let ev2 = vec![
            Event::Commit(vec![w("fastapi")]),
            Event::Partial { open: vec![w("works")], tail: vec![] },
        ];
        assert_eq!(pt.apply(ev2).as_deref(), Some("FastAPI works"));
        let ev3 = vec![Event::Partial { open: vec![w("works")], tail: vec![] }];
        assert_eq!(pt.apply(ev3), None);
    }

    #[test]
    fn first_run_choice_maps_default_to_pure() {
        use crate::config::LangMode;
        assert_eq!(super::first_run_mode(0), LangMode::FaPure);
        assert_eq!(super::first_run_mode(1), LangMode::FaMixed);
        assert_eq!(super::first_run_mode(2), LangMode::En);
        assert_eq!(super::first_run_mode(3), LangMode::Auto);
    }

    #[test]
    fn live_preview_mixed_persian_restores_technical_terms() {
        use tinyasr::{Event, Word};
        let w = |text: &str| Word { text: text.to_string(), start: 0.0, end: 0.0, join: false };
        let mut pt = PreviewText::new(vec![], true, false, true);
        let ev = vec![Event::Partial { open: vec![w("ویندوز"), w("۱۱"), w("را"), w("چک"), w("کن")], tail: vec![] }];
        assert_eq!(pt.apply(ev).as_deref(), Some("Windows 11 را چک کن"));
    }

    #[test]
    fn live_preview_pure_persian_transliterates_latin() {
        use tinyasr::{Event, Word};
        let w = |text: &str| Word { text: text.to_string(), start: 0.0, end: 0.0, join: false };
        let mut pt = PreviewText::new(vec![], true, true, false);
        let ev = vec![Event::Partial { open: vec![w("Windows"), w("11"), w("FastAPI")], tail: vec![] }];
        let out = pt.apply(ev).unwrap();
        assert!(!out.chars().any(|c| c.is_ascii_alphabetic()), "{out}");
        assert!(out.contains("ویندوز"), "{out}");
        assert!(out.contains("11"), "{out}");
    }
}

fn set_phase(shared: &Shared, phase: &str) {
    shared.status.lock().unwrap().phase = phase.to_string();
}

fn set_notice(shared: &Shared, notice: &str) {
    shared.status.lock().unwrap().notice = notice.to_string();
}

fn set_error(shared: &Shared, phase: &str, err: String) {
    let mut st = shared.status.lock().unwrap();
    st.phase = phase.to_string();
    st.error = err;
    st.notice.clear();
}

fn drain_mic(mic: &mut Mic, rs: &mut Resampler) -> (Vec<f32>, bool) {
    let mut out = Vec::new();
    let mut disconnected = false;
    loop {
        match mic.rx.try_recv() {
            Ok(chunk) => out.extend(rs.push(&chunk)),
            Err(mpsc::TryRecvError::Empty) => break,
            Err(mpsc::TryRecvError::Disconnected) => { disconnected = true; break; }
        }
    }
    (out, disconnected)
}

/// Text state of the live preview: final words from the streaming session plus its open tail.
struct PreviewText {
    hotwords: Vec<Hotword>,
    text_layer: bool,
    pure_persian: bool,
    mixed_persian: bool,
    committed: String,
    partial: String,
    last_published: String,
}

impl PreviewText {
    fn new(hotwords: Vec<Hotword>, text_layer: bool, pure_persian: bool, mixed_persian: bool) -> Self {
        Self {
            hotwords,
            text_layer,
            pure_persian,
            mixed_persian,
            committed: String::new(),
            partial: String::new(),
            last_published: String::new(),
        }
    }

    fn apply(&mut self, events: Vec<Event>) -> Option<String> {
        let mut changed = false;
        for ev in events {
            match ev {
                Event::Commit(words) => {
                    let line = join_words(&words);
                    if !line.trim().is_empty() {
                        if !self.committed.is_empty() {
                            self.committed.push(' ');
                        }
                        self.committed.push_str(&line);
                        changed = true;
                    }
                }
                Event::Partial { open, tail } => {
                    let mut all = open;
                    all.extend(tail);
                    let line = join_words(&all);
                    if line != self.partial {
                        self.partial = line;
                        changed = true;
                    }
                }
                Event::Replace(_) | Event::Eou { .. } => {}
            }
        }
        if !changed {
            return None;
        }
        let raw = if self.partial.is_empty() {
            self.committed.clone()
        } else if self.committed.is_empty() {
            self.partial.clone()
        } else {
            format!("{} {}", self.committed, self.partial)
        };
        let text = apply_output_layers(&raw, self.text_layer, &self.hotwords, self.pure_persian, self.mixed_persian);
        if text == self.last_published {
            None
        } else {
            self.last_published = text.clone();
            Some(text)
        }
    }
}

/// Streaming tinyasr Session used only for the live preview; the final text still comes from the
/// batch full-context pass when recording stops.
struct PreviewState<'m> {
    sess: Session<'m>,
    text: PreviewText,
}

impl<'m> PreviewState<'m> {
    fn new(model: &'m Models, lang: &str, hotwords: Vec<Hotword>, text_layer: bool, pure_persian: bool, mixed_persian: bool) -> Result<Self, String> {
        let mut sess = Session::new(model, lang, Options { low_cpu: true, ..Default::default() })?;
        if !pure_persian && !hotwords.is_empty() && HOTWORD_BOOST > 0.0 {
            let terms = bias_terms(&hotwords);
            let refs: Vec<&str> = terms.iter().map(|s| s.as_str()).collect();
            sess.set_context_phrases(&refs, HOTWORD_BOOST);
        }
        Ok(Self { sess, text: PreviewText::new(hotwords, text_layer, pure_persian, mixed_persian) })
    }

    fn push(&mut self, shared: &Shared, audio: &[f32]) {
        if audio.is_empty() {
            return;
        }
        let events = self.sess.push(audio);
        if let Some(text) = self.text.apply(events) {
            shared.status.lock().unwrap().live = text;
        }
    }
}

fn worker(dir: PathBuf, root: PathBuf, shared: Arc<Shared>, start_settings: Settings) {
    let mut en: Option<Models> = None;
    let mut lid: Option<tinyasr::lid::Model> = None;
    let mut mic: Option<Mic> = None;
    let mut rs: Option<Resampler> = None;
    let mut pre_roll: VecDeque<f32> = VecDeque::new();
    let pre_roll_cap = (SAMPLE_RATE as usize) / 5; // 200 ms

    let mut fa = match load_fa(&dir) {
        Ok(m) => m,
        Err(e) => { set_error(&shared, "خطا در بارگذاری مدل", e); return; }
    };
    let initial_phase = "آماده".to_string();
    set_phase(&shared, &initial_phase);

    let mut wanted_device = start_settings.device.clone();

    loop {
        // Ensure the microphone stream is open and ready before recording.
        if mic.is_none() {
            let wanted = {
                let s = shared.settings.lock().unwrap();
                s.device.clone()
            };
            wanted_device = wanted.clone();
            match open_mic(&wanted) {
                Ok(m) => {
                    rs = Some(Resampler::new(m.rate));
                    mic = Some(m);
                    pre_roll.clear();
                    set_phase(&shared, "آماده");
                    shared.status.lock().unwrap().error.clear();
                    shared.ready.store(true, Ordering::SeqCst);
                }
                Err(e) => {
                    shared.ready.store(false, Ordering::SeqCst);
                    set_error(&shared, "میکروفون آماده نیست", e);
                    if shared.running.load(Ordering::SeqCst) {
                        shared.running.store(false, Ordering::SeqCst);
                    }
                    thread::sleep(Duration::from_millis(700));
                    continue;
                }
            }
        }

        // Idle: keep draining the mic and retain a short pre-roll so the first syllable is not lost.
        while !shared.running.load(Ordering::SeqCst) {
            let device_changed = {
                let s = shared.settings.lock().unwrap();
                s.device != wanted_device
            };
            if device_changed {
                shared.ready.store(false, Ordering::SeqCst);
                set_phase(&shared, "در حال تعویض میکروفون...");
                mic = None;
                rs = None;
                pre_roll.clear();
                break;
            }
            if let (Some(m), Some(r)) = (mic.as_mut(), rs.as_mut()) {
                let (pcm, disc) = drain_mic(m, r);
                if disc {
                    shared.ready.store(false, Ordering::SeqCst);
                    mic = None;
                    rs = None;
                    break;
                }
                for s in pcm {
                    pre_roll.push_back(s);
                    while pre_roll.len() > pre_roll_cap { pre_roll.pop_front(); }
                }
            }
            thread::sleep(Duration::from_millis(15));
        }
        if mic.is_none() {
            continue;
        }

        // Start of a recording.
        let settings = shared.settings.lock().unwrap().clone();
        let target = shared.target.load(Ordering::SeqCst);
        let prior_committed = shared.status.lock().unwrap().committed.clone();
        shared.cancel.store(false, Ordering::SeqCst);
        shared.recording.store(true, Ordering::SeqCst);
        {
            let mut st = shared.status.lock().unwrap();
            st.phase = "در حال ضبط...".into();
            st.error.clear();
            st.notice.clear();
            st.live.clear();
        }
        beep(settings.beep, true);
        let hw = load_hotwords(&root);
        let mut buffer: Vec<f32> = pre_roll.drain(..).collect();

        // Live preview: manual modes use their model; Auto previews with the resident Persian
        // model, while the final language is still decided once by TinyLID after recording.
        let preview_lang = match settings.lang_mode {
            LangMode::FaPure => Some("fa"),
            LangMode::FaMixed => Some("fa"),
            LangMode::En => Some("en"),
            LangMode::Auto => Some("fa"),
        };
        let preview_pure = matches!(settings.lang_mode, LangMode::FaPure | LangMode::Auto);
        let preview_mixed = matches!(settings.lang_mode, LangMode::FaMixed);
        if preview_lang == Some("en") && en.is_none() {
            set_phase(&shared, "در حال بارگذاری مدل انگلیسی...");
            match load_en(&dir) {
                Ok(m) => en = Some(m),
                Err(e) => {
                    beep(settings.beep, false);
                    shared.recording.store(false, Ordering::SeqCst);
                    shared.running.store(false, Ordering::SeqCst);
                    set_error(&shared, "آماده", format!("مدل انگلیسی: {e}"));
                    continue;
                }
            }
        }
        let mut preview: Option<PreviewState<'_>> = match preview_lang {
            Some(code) => {
                let model: &Models = if code == "en" { en.as_ref().unwrap() } else { &fa };
                match PreviewState::new(model, code, hw.clone(), settings.text_layer, preview_pure, preview_mixed) {
                    Ok(p) => Some(p),
                    Err(e) => {
                        eprintln!("[preview] {e}");
                        None
                    }
                }
            }
            None => None,
        };
        set_phase(&shared, "در حال ضبط...");
        if let Some(p) = preview.as_mut() {
            p.push(&shared, &buffer);
        }
        let mut fed = buffer.len();
        let mut stream_error: Option<String> = None;

        loop {
            if !shared.running.load(Ordering::SeqCst) {
                break;
            }
            if let (Some(m), Some(r)) = (mic.as_mut(), rs.as_mut()) {
                match m.rx.recv_timeout(Duration::from_millis(20)) {
                    Ok(chunk) => {
                        buffer.extend(r.push(&chunk));
                        if let Some(p) = preview.as_mut() {
                            if buffer.len() > fed {
                                p.push(&shared, &buffer[fed..]);
                                fed = buffer.len();
                            }
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                    Err(mpsc::RecvTimeoutError::Disconnected) => {
                        stream_error = Some("اتصال میکروفون قطع شد".into());
                        shared.running.store(false, Ordering::SeqCst);
                        break;
                    }
                }
            }
        }
        // Drain whatever arrived at the tail.
        if let (Some(m), Some(r)) = (mic.as_mut(), rs.as_mut()) {
            let (pcm, disc) = drain_mic(m, r);
            buffer.extend(pcm);
            if disc {
                shared.ready.store(false, Ordering::SeqCst);
                mic = None;
                rs = None;
            }
        }
        drop(preview);
        shared.recording.store(false, Ordering::SeqCst);
        beep(settings.beep, false);
        if let Some(e) = stream_error {
            if !shared.cancel.load(Ordering::SeqCst) {
                set_notice(&shared, &e);
            }
        }

        if shared.cancel.load(Ordering::SeqCst) {
            {
                let mut st = shared.status.lock().unwrap();
                st.phase = "آماده".into();
                st.notice = "ضبط لغو شد؛ متن جدیدی درج نشد".into();
                st.committed = prior_committed;
                st.live.clear();
            }
            shared.running.store(false, Ordering::SeqCst);
            continue;
        }

        let min_samples = (SAMPLE_RATE as usize) / 10; // 100 ms
        if buffer.len() < min_samples {
            {
                let mut st = shared.status.lock().unwrap();
                st.phase = "آماده".into();
                st.notice = "صدای کافی ضبط نشد".into();
                st.committed = prior_committed;
                st.live.clear();
            }
            shared.running.store(false, Ordering::SeqCst);
            continue;
        }

        // Language decision (existing once-per-utterance/start baseline; per-utterance LID is not shipped).
        let (lang, lid_label, pure_persian, mixed_persian): (String, String, bool, bool) = match settings.lang_mode {
            LangMode::FaPure => ("fa".into(), "دستی: fa (فارسی خالص)".into(), true, false),
            LangMode::FaMixed => ("fa".into(), "دستی: fa (فارسی + انگلیسی)".into(), false, true),
            LangMode::En => ("en".into(), "دستی: en".into(), false, false),
            LangMode::Auto => {
                if lid.is_none() {
                    set_phase(&shared, "در حال بارگذاری مدل تشخیص زبان...");
                    match load_lid(&dir) {
                        Ok(m) => lid = Some(m),
                        Err(e) => {
                            shared.status.lock().unwrap().live.clear();
                            set_error(&shared, "آماده", format!("تشخیص زبان: {e}"));
                            shared.running.store(false, Ordering::SeqCst);
                            continue;
                        }
                    }
                }
                match lid.as_ref() {
                    Some(m) => {
                        let (chosen, raw_label) = detect_lang(m, &buffer);
                        let target = if chosen == "en" { "en" } else { "fa" };
                        (chosen, format!("{raw_label} → {target}"), target == "fa", false)
                    }
                    None => ("fa".into(), "نامشخص".into(), true, false),
                }
            }
        };

        let is_en = lang == "en";
        if is_en && en.is_none() {
            set_phase(&shared, "در حال بارگذاری مدل انگلیسی...");
            {
                let mut st = shared.status.lock().unwrap();
                st.model = "en-fa (در حال بارگذاری)".into();
                st.lid = lid_label.clone();
            }
            match load_en(&dir) {
                Ok(m) => en = Some(m),
                Err(e) => {
                    shared.status.lock().unwrap().live.clear();
                    set_error(&shared, "آماده", format!("مدل انگلیسی: {e}"));
                    shared.running.store(false, Ordering::SeqCst);
                    continue;
                }
            }
        }
        {
            let mut st = shared.status.lock().unwrap();
            st.model = if is_en {
                "انگلیسی خالص (en-fa)".into()
            } else if pure_persian {
                "فارسی خالص (fa)".into()
            } else {
                "فارسی + انگلیسی درون‌جمله (fa)".into()
            };
            st.lid = lid_label;
        }
        set_phase(&shared, "در حال پردازش...");

        let result = {
            let model: &mut Models = if is_en { en.as_mut().unwrap() } else { &mut fa };
            let code = if is_en { "en" } else { "fa" };
            transcribe_utterance(model, code, &buffer, &hw, HOTWORD_BOOST, settings.text_layer, pure_persian, mixed_persian)
        };

        match result {
            Ok(new_text) => {
                let combined = append_committed(&prior_committed, &new_text);
                {
                    let mut st = shared.status.lock().unwrap();
                    st.committed = combined;
                    st.live.clear();
                }
                if new_text.trim().is_empty() {
                    set_notice(&shared, "متنی تشخیص داده نشد");
                } else if shared.cancel.load(Ordering::SeqCst) {
                    set_notice(&shared, "لغو شد؛ متن در پنل نگه داشته شد و درج نشد");
                } else if settings.insertion == InsertMode::Clipboard {
                    match set_clipboard_text(&new_text) {
                        Ok(()) => set_notice(&shared, "در کلیپ‌بورد کپی شد؛ خودتان Ctrl+V کنید"),
                        Err(e) => set_notice(&shared, &format!("کپی در کلیپ‌بورد ناموفق بود: {e} — از دکمهٔ کپی استفاده کنید")),
                    }
                } else if target == 0 || target == shared.main_hwnd.load(Ordering::SeqCst) {
                    set_notice(&shared, "متن در پنل آماده است؛ برای درج خودکار، در برنامهٔ مقصد میانبر را نگه دارید");
                } else if foreground_window() != target {
                    set_notice(&shared, "مقصد تغییر کرد؛ متنی درج نشد — متن در پنل و دکمهٔ کپی در دسترس است");
                } else {
                    match insert_text(&new_text, settings.insertion, target) {
                        Ok("pasted") => set_notice(&shared, "در برنامهٔ مقصد درج شد (Ctrl+V)"),
                        Ok("typed") => set_notice(&shared, "در برنامهٔ مقصد تایپ شد"),
                        Ok(_) => set_notice(&shared, "در برنامهٔ مقصد درج شد"),
                        Err(e) => set_notice(&shared, &format!("{e} — متن در پنل نگه داشته شد؛ دکمهٔ کپی را بزنید")),
                    }
                }
            }
            Err(e) => {
                shared.status.lock().unwrap().live.clear();
                set_error(&shared, "آماده", format!("پردازش: {e}"));
            }
        }
        shared.recording.store(false, Ordering::SeqCst);
        shared.cancel.store(false, Ordering::SeqCst);
        shared.running.store(false, Ordering::SeqCst);
        {
            let mut st = shared.status.lock().unwrap();
            st.phase = "آماده".into();
        }
    }
}

// ---------------------------------------------------------------- Win32 bindings

mod win {
    use std::ffi::c_void;
    pub type HWND = *mut c_void;
    pub type HINSTANCE = *mut c_void;
    pub type HMENU = *mut c_void;
    pub type HICON = *mut c_void;
    pub type HCURSOR = *mut c_void;
    pub type HBRUSH = *mut c_void;
    pub type HFONT = *mut c_void;
    pub type LRESULT = isize;
    pub type WNDPROC = unsafe extern "system" fn(HWND, u32, usize, isize) -> LRESULT;

    #[repr(C)]
    pub struct POINT { pub x: i32, pub y: i32 }
    #[repr(C)]
    pub struct RECT { pub left: i32, pub top: i32, pub right: i32, pub bottom: i32 }
    #[repr(C)]
    pub struct MSG {
        pub hwnd: HWND, pub message: u32, pub wparam: usize, pub lparam: isize,
        pub time: u32, pub pt: POINT,
    }
    #[repr(C)]
    pub struct ACCEL { pub f_virt: u8, pub key: u16, pub cmd: u16 }
    #[repr(C)]
    pub struct WNDCLASSEXW {
        pub cb_size: u32, pub style: u32, pub wnd_proc: Option<WNDPROC>,
        pub cls_extra: i32, pub wnd_extra: i32, pub instance: HINSTANCE,
        pub icon: HICON, pub cursor: HCURSOR, pub background: HBRUSH,
        pub menu_name: *const u16, pub class_name: *const u16, pub icon_sm: HICON,
    }
    #[repr(C)]
    pub struct GUID { pub data1: u32, pub data2: u16, pub data3: u16, pub data4: [u8; 8] }
    #[repr(C)]
    pub struct NOTIFYICONDATAW {
        pub cb_size: u32, pub hwnd: HWND, pub u_id: u32, pub u_flags: u32,
        pub u_callback_message: u32, pub h_icon: HICON, pub sz_tip: [u16; 128],
        pub dw_state: u32, pub dw_state_mask: u32, pub sz_info: [u16; 256],
        pub u_timeout_or_version: u32, pub sz_info_title: [u16; 64],
        pub dw_info_flags: u32, pub guid_item: GUID, pub h_balloon_icon: HICON,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn RegisterClassExW(class: *const WNDCLASSEXW) -> u16;
        pub fn CreateWindowExW(ex: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: HWND, menu: HMENU, inst: HINSTANCE, param: *mut c_void) -> HWND;
        pub fn AdjustWindowRectEx(rect: *mut RECT, style: u32, menu: i32, ex_style: u32) -> i32;
        pub fn ShowWindow(hwnd: HWND, cmd: i32) -> i32;
        pub fn SetForegroundWindow(hwnd: HWND) -> i32;
        pub fn UpdateWindow(hwnd: HWND);
        pub fn GetMessageW(msg: *mut MSG, hwnd: HWND, min: u32, max: u32) -> i32;
        pub fn TranslateMessage(msg: *const MSG) -> i32;
        pub fn DispatchMessageW(msg: *const MSG) -> LRESULT;
        pub fn DefWindowProcW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> LRESULT;
        pub fn PostQuitMessage(code: i32);
        pub fn SendMessageW(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> LRESULT;
        pub fn SetWindowTextW(hwnd: HWND, text: *const u16) -> i32;
        pub fn GetWindowTextW(hwnd: HWND, buf: *mut u16, max: i32) -> i32;
        pub fn SetTimer(hwnd: HWND, id: usize, elapse: u32, func: *mut c_void) -> usize;
        pub fn RegisterHotKey(hwnd: HWND, id: i32, modifiers: u32, vk: u32) -> i32;
        pub fn EnableWindow(hwnd: HWND, enable: i32) -> i32;
        pub fn LoadCursorW(inst: HINSTANCE, name: *const u16) -> HCURSOR;
        pub fn LoadIconW(inst: HINSTANCE, name: *const u16) -> HICON;
        pub fn SetProcessDPIAware() -> i32;
        pub fn GetDpiForSystem() -> u32;
        pub fn DestroyWindow(hwnd: HWND) -> i32;
        pub fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, kind: u32) -> i32;
        pub fn CreateAcceleratorTableW(accel: *const ACCEL, count: i32) -> *mut c_void;
        pub fn TranslateAcceleratorW(hwnd: HWND, accel: *mut c_void, msg: *mut MSG) -> i32;
        pub fn DestroyAcceleratorTable(accel: *mut c_void) -> i32;
        pub fn GetAsyncKeyState(vk: i32) -> i16;
        pub fn GetSystemMetrics(index: i32) -> i32;
        pub fn CreatePopupMenu() -> HMENU;
        pub fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: *const u16) -> i32;
        pub fn TrackPopupMenu(menu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const c_void) -> i32;
        pub fn DestroyMenu(menu: HMENU) -> i32;
        pub fn GetCursorPos(pt: *mut POINT) -> i32;
        pub fn FindWindowW(class: *const u16, title: *const u16) -> HWND;
        pub fn MessageBeep(kind: u32) -> i32;
        pub fn IsDialogMessageW(hwnd: HWND, msg: *mut MSG) -> i32;
        pub fn CheckRadioButton(hwnd: HWND, first: i32, last: i32, check: i32) -> i32;
    }
    #[link(name = "shell32")]
    unsafe extern "system" {
        pub fn ShellExecuteW(hwnd: HWND, op: *const u16, file: *const u16, params: *const u16, dir: *const u16, show: i32) -> HINSTANCE;
        pub fn Shell_NotifyIconW(message: u32, data: *mut NOTIFYICONDATAW) -> i32;
    }
    #[link(name = "gdi32")]
    unsafe extern "system" {
        pub fn CreateFontW(h: i32, w: i32, esc: i32, ori: i32, weight: i32, italic: u32, underline: u32, strike: u32, charset: u32, out_prec: u32, clip_prec: u32, quality: u32, pitch: u32, face: *const u16) -> HFONT;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn GetModuleHandleW(name: *const u16) -> HINSTANCE;
        pub fn CreateMutexW(attrs: *mut c_void, initial: i32, name: *const u16) -> *mut c_void;
        pub fn GetLastError() -> u32;
    }
}

use win::*;

const WM_COMMAND: u32 = 0x0111;
const WM_TIMER: u32 = 0x0113;
const WM_HOTKEY: u32 = 0x0312;
const WM_DESTROY: u32 = 0x0002;
const WM_CLOSE: u32 = 0x0010;
const WM_SETFONT: u32 = 0x0030;
const WM_TRAY: u32 = 0x8001;
const EM_SETSEL: u32 = 0x00B1;
const EM_SCROLLCARET: u32 = 0x00B7;
const EM_SETCUEBANNER: u32 = 0x1501;
const CB_ADDSTRING: u32 = 0x0143;
const CB_SETCURSEL: u32 = 0x014E;
const CB_GETCURSEL: u32 = 0x0147;
const CB_GETLBTEXT: u32 = 0x0148;
const BM_GETCHECK: u32 = 0x00F0;
const BM_SETCHECK: u32 = 0x00F1;

const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_GROUP: u32 = 0x0002_0000;
const WS_VSCROLL: u32 = 0x0020_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_POPUP: u32 = 0x8000_0000;
const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;
const WS_EX_RTLREADING: u32 = 0x0000_2000;
const WS_EX_LEFTSCROLLBAR: u32 = 0x0000_4000;
const WS_EX_TOPMOST: u32 = 0x0000_0008;
const WS_EX_TRANSPARENT: u32 = 0x0000_0020;
const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;

const SS_NOPREFIX: u32 = 0x0080;
const BS_AUTOCHECKBOX: u32 = 0x0003;
const BS_AUTORADIOBUTTON: u32 = 0x0009;
const CBS_DROPDOWNLIST: u32 = 0x0003;
const ES_MULTILINE: u32 = 0x0004;
const ES_AUTOVSCROLL: u32 = 0x0040;
const ES_READONLY: u32 = 0x0800;
const ES_RIGHT: u32 = 0x0002;

const ID_LANG: u16 = 101;
const ID_DEV: u16 = 102;
const ID_START: u16 = 103;
const ID_STOP: u16 = 104;
const ID_BEEP: u16 = 105;
const ID_COPY: u16 = 106;
const ID_CLEAR: u16 = 107;
const ID_HOTWORDS: u16 = 108;
const ID_HELP: u16 = 109;
const ID_HELP_DOC: u16 = 110;
const ID_HELP_CLOSE: u16 = 111;
const ID_INSERT: u16 = 112;
const ID_ADDTERM: u16 = 113;
const ID_TERM: u16 = 114;
const ID_AUTOSTART: u16 = 115;
const ID_TRAY_OPEN: u16 = 201;
const ID_TRAY_EXIT: u16 = 202;
const ID_FIRST_PURE: u16 = 301;
const ID_FIRST_MIXED: u16 = 302;
const ID_FIRST_EN: u16 = 303;
const ID_FIRST_AUTO: u16 = 304;
const ID_FIRST_CONTINUE: u16 = 305;

const SW_HIDE: i32 = 0;
const SW_SHOW: i32 = 5;
const SW_SHOWNOACTIVATE: i32 = 4;

const NIM_ADD: u32 = 0;
const NIM_DELETE: u32 = 2;
const NIF_MESSAGE: u32 = 1;
const NIF_ICON: u32 = 2;
const NIF_TIP: u32 = 4;
const TPM_RIGHTBUTTON: u32 = 2;
const TPM_RETURNCMD: u32 = 0x0100;
const MF_STRING: u32 = 0;

const HELP_TEXT: &str = "راهنمای سریع — دیکتهٔ فارسی-انگلیسی (v0.2)

۱. زبان را انتخاب کنید:
• خودکار (آزمایشی تا پاس شدن G1a): زبان با مدل تشخیص زبان روی صدای همین ضبط انتخاب می‌شود؛ اگر فارسی انتخاب شود، خروجی «فارسی خالص» است و اگر انگلیسی انتخاب شود، «انگلیسی خالص». در نصب تازه پیش‌فرض «فارسی خالص» است و در اجرای اول حالت زبان انتخاب می‌شود.
• فارسی خالص: مدل fa، همهٔ واژه‌های انگلیسی با حروف فارسی نوشته می‌شوند (مثلاً Windows ← ویندوز).
• فارسی + کلمات انگلیسی درون‌جمله: مدل fa؛ واژه‌های فنی شناخته‌شده (مثل ویندوز) به شکل لاتین برمی‌گردند (Windows) و ارقام فارسی به لاتین تبدیل می‌شوند؛ hotwords فعال است.
• انگلیسی خالص: مدل en-fa.
در حالت دستی، مدل تشخیص زبان اصلاً بارگذاری نمی‌شود.

۲. روش درج را انتخاب کنید:
• چسباندن (Ctrl+V): متن در کلیپ‌بورد گذاشته و در برنامهٔ مقصد Paste می‌شود؛ کلیپ‌بورد قبلی فقط در صورت تغییرنکردن بازیابی می‌شود.
• تایپ یونیکد: کاراکترها با SendInput تایپ می‌شوند.
• فقط کلیپ‌بورد: متن فقط کپی می‌شود و خودتان Ctrl+V می‌زنید.
اگر مقصد بین شروع و پایان ضبط عوض شود، درج متوقف می‌شود و متن در پنل می‌ماند.

۳. برای صحبت، در برنامهٔ مقصد میانبر Ctrl+Alt+Space را نگه دارید و رها کنید.
   با دکمهٔ «شروع دیکته» هم می‌توانید ضبط را شروع/توقف کنید.
   Esc در حین ضبط، ضبط را لغو می‌کند.
   متن در حین ضبط به‌صورت زنده در پنل اضافه می‌شود و پس از رها کردن کلید، خروجی نهایی جای آن را می‌گیرد.
   در حالت «خودکار»، پیش‌نمایش زنده با مدل فارسی و به‌شکل «فارسی خالص» است و تشخیص زبان/خروجی نهایی همچنان یک‌بار پس از پایان ضبط انجام می‌شود.

۴. وضعیت‌ها:
   «میکروفون آماده نیست»، «در حال بارگذاری مدل...»، «در حال ضبط...»، «در حال پردازش...»، «مقصد تغییر کرد».
   در هر خطا یا شکست درج، متن در پنل می‌ماند و با دکمهٔ «کپی متن» قابل بازیابی است.

۵. محدودهٔ آزموده‌شدهٔ v0.2: Notepad، Word، Chrome، VS Code (ویرایشگر) و Telegram (فیلد پیام).
   ترمینال‌ها و پنجره‌های elevated خارج از محدوده هستند؛ از «فقط کلیپ‌بورد» و Ctrl+V دستی استفاده کنید.

۶. واژه‌های فنی: فایل hotwords.txt هر بار در شروع ضبط دوباره خوانده می‌شود.
   قالب هر خط: یک واژه، یا «واژه | شکل‌نمایش» مثل «fastapi | FastAPI».
   با کادر «افزودن واژه فنی...» و دکمهٔ افزودن، واژه به فایل اضافه می‌شود.

۷. Undo سراسری در v0.2 وجود ندارد؛ Esc قبل از درج و نگه‌داشتن متن در پنل، مسیر ایمن بازیابی است.
   گزینهٔ «اجرای خودکار با ویندوز» در پایین پنجره، مقدار HKCU Run را اضافه/حذف می‌کند (بدون دسترسی مدیر).
   بستن پنجره برنامه را به سینی سیستم می‌برد؛ خروج از منوی راست‌کلیک سینی.

راهنمای کامل: دکمهٔ «باز کردن راهنمای کامل» یا فایل docs/guide.md";

const LANG_OPTIONS: [&str; 4] = [
    "خودکار (آزمایشی؛ تشخیص زبان اعتبارسنجی‌نشده)",
    "فارسی خالص",
    "فارسی + کلمات انگلیسی درون‌جمله",
    "انگلیسی خالص",
];
const INSERT_OPTIONS: [&str; 3] = [
    "چسباندن (Ctrl+V)",
    "تایپ یونی‌کد",
    "فقط کلیپ‌بورد",
];

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[derive(Clone, Copy)]
struct Hwnd(*mut std::ffi::c_void);
unsafe impl Send for Hwnd {}
unsafe impl Sync for Hwnd {}

struct LastShown {
    status: String,
    info: String,
    text: String,
    running: bool,
    indicator: bool,
    start_enabled: bool,
    stop_enabled: bool,
}

struct Ui {
    lbl_status: Hwnd,
    lbl_info: Hwnd,
    edit_text: Hwnd,
    cb_lang: Hwnd,
    cb_dev: Hwnd,
    cb_insert: Hwnd,
    chk_beep: Hwnd,
    chk_autostart: Hwnd,
    btn_start: Hwnd,
    btn_stop: Hwnd,
    btn_clear: Hwnd,
    edit_term: Hwnd,
    last: Mutex<LastShown>,
}

static UI: OnceLock<Ui> = OnceLock::new();
static SHARED: OnceLock<Arc<Shared>> = OnceLock::new();
static CWD: OnceLock<PathBuf> = OnceLock::new();
static MAIN: OnceLock<Hwnd> = OnceLock::new();
static INDICATOR: OnceLock<Hwnd> = OnceLock::new();
static HELP: Mutex<Option<Hwnd>> = Mutex::new(None);
static SCALE: OnceLock<f64> = OnceLock::new();
static FONT: OnceLock<usize> = OnceLock::new();
static FONT_BOLD: OnceLock<usize> = OnceLock::new();
static TRAY_ADDED: AtomicBool = AtomicBool::new(false);
static HOTKEY_OK: AtomicBool = AtomicBool::new(false);

unsafe fn set_text(h: &Hwnd, s: &str) {
    let v = wide(s);
    unsafe { SetWindowTextW(h.0, v.as_ptr()) };
}

unsafe fn combo_sel(h: &Hwnd) -> Option<usize> {
    let i = unsafe { SendMessageW(h.0, CB_GETCURSEL, 0, 0) };
    if i < 0 { None } else { Some(i as usize) }
}

unsafe fn combo_text(h: &Hwnd) -> String {
    let Some(i) = (unsafe { combo_sel(h) }) else { return String::new(); };
    let mut buf = vec![0u16; 512];
    let n = unsafe { SendMessageW(h.0, CB_GETLBTEXT, i, buf.as_mut_ptr() as isize) };
    if n < 0 { return String::new(); }
    String::from_utf16_lossy(&buf[..n as usize])
}

unsafe fn edit_text(h: &Hwnd) -> String {
    let mut buf = vec![0u16; 512];
    let n = unsafe { GetWindowTextW(h.0, buf.as_mut_ptr(), buf.len() as i32) };
    if n <= 0 { return String::new(); }
    String::from_utf16_lossy(&buf[..n as usize])
}

fn read_controls(ui: &Ui) -> Settings {
    let lang_mode = match unsafe { combo_sel(&ui.cb_lang) } {
        Some(1) => LangMode::FaPure,
        Some(2) => LangMode::FaMixed,
        Some(3) => LangMode::En,
        _ => LangMode::Auto,
    };
    let insertion = match unsafe { combo_sel(&ui.cb_insert) } {
        Some(1) => InsertMode::Typing,
        Some(2) => InsertMode::Clipboard,
        _ => InsertMode::Paste,
    };
    let device = unsafe { combo_text(&ui.cb_dev) };
    let beep = unsafe { SendMessageW(ui.chk_beep.0, BM_GETCHECK, 0, 0) == 1 };
    Settings { lang_mode, device, autocopy: false, insertion, beep, text_layer: true }
}

fn refresh_status_notice(text: String) {
    if let Some(shared) = SHARED.get() {
        shared.status.lock().unwrap().notice = text;
    }
}

fn begin_start(hotkey: bool) {
    let (Some(ui), Some(shared), Some(cwd), Some(main)) = (UI.get(), SHARED.get(), CWD.get(), MAIN.get()) else { return; };
    if shared.running.load(Ordering::SeqCst) {
        return;
    }
    if !shared.ready.load(Ordering::SeqCst) {
        refresh_status_notice("برنامه هنوز آماده نیست؛ وضعیت را ببینید و چند لحظه صبر کنید".into());
        return;
    }
    let settings = read_controls(ui);
    save_settings(cwd, &settings);
    *shared.settings.lock().unwrap() = settings;
    let fg = foreground_window();
    let target = if fg != 0 && fg != main.0 as isize {
        shared.last_target.store(fg, Ordering::SeqCst);
        fg
    } else {
        shared.last_target.load(Ordering::SeqCst)
    };
    shared.target.store(target, Ordering::SeqCst);
    shared.cancel.store(false, Ordering::SeqCst);
    shared.hotkey_held.store(hotkey, Ordering::SeqCst);
    if !HOTKEY_OK.load(Ordering::SeqCst) {
        refresh_status_notice("میانبر Ctrl+Alt+Space ثبت نشد؛ از دکمهٔ شروع/توقف استفاده کنید".into());
    }
    shared.running.store(true, Ordering::SeqCst);
}

fn on_start() { begin_start(false); }

fn on_stop() {
    if let Some(shared) = SHARED.get() {
        shared.running.store(false, Ordering::SeqCst);
        shared.hotkey_held.store(false, Ordering::SeqCst);
    }
}

fn on_cancel() {
    if let Some(shared) = SHARED.get() {
        shared.cancel.store(true, Ordering::SeqCst);
        shared.running.store(false, Ordering::SeqCst);
        shared.hotkey_held.store(false, Ordering::SeqCst);
    }
}

fn on_settings_changed() {
    if let (Some(ui), Some(shared), Some(cwd)) = (UI.get(), SHARED.get(), CWD.get()) {
        let s = read_controls(ui);
        save_settings(cwd, &s);
        *shared.settings.lock().unwrap() = s;
    }
}

fn on_autostart_changed() {
    let Some(ui) = UI.get() else { return; };
    let checked = unsafe { SendMessageW(ui.chk_autostart.0, BM_GETCHECK, 0, 0) == 1 };
    match crate::autostart::set_enabled(checked) {
        Ok(()) => refresh_status_notice(if checked {
            "اجرای خودکار با ویندوز فعال شد".into()
        } else {
            "اجرای خودکار با ویندوز غیرفعال شد".into()
        }),
        Err(e) => {
            refresh_status_notice(format!("تغییر اجرای خودکار ناموفق بود: {e}"));
            unsafe { SendMessageW(ui.chk_autostart.0, BM_SETCHECK, if checked { 0 } else { 1 }, 0); }
        }
    }
}

fn on_copy() {
    if let Some(shared) = SHARED.get() {
        let text = shared.status.lock().unwrap().committed.clone();
        if !text.is_empty() {
            match set_clipboard_text(&text) {
                Ok(()) => refresh_status_notice("متن در کلیپ‌بورد کپی شد".into()),
                Err(e) => refresh_status_notice(format!("کپی ناموفق: {e}")),
            }
        }
    }
}

fn on_clear() {
    if let Some(shared) = SHARED.get() {
        let mut st = shared.status.lock().unwrap();
        st.committed.clear();
        st.live.clear();
        st.notice.clear();
    }
}

fn on_hotwords() {
    if let Some(cwd) = CWD.get() {
        let path = cwd.join("hotwords.txt");
        if !path.exists() {
            let _ = std::fs::write(&path, "# یک واژه فنی در هر خط؛ اختیاری: واژه | شکل‌نمایش\n");
        }
        let _ = std::process::Command::new("notepad").arg(&path).spawn();
    }
}

fn on_add_term() {
    let (Some(ui), Some(cwd)) = (UI.get(), CWD.get()) else { return; };
    let term = unsafe { edit_text(&ui.edit_term) };
    if term.trim().is_empty() {
        refresh_status_notice("واژه‌ای وارد نشده است".into());
        return;
    }
    match add_term(cwd, &term) {
        Ok(true) => {
            refresh_status_notice(format!("واژه «{}» به hotwords.txt اضافه شد", term.trim()));
            unsafe { set_text(&ui.edit_term, "") };
        }
        Ok(false) => refresh_status_notice("این واژه از قبل در فهرست بود".into()),
        Err(e) => refresh_status_notice(format!("افزودن واژه ناموفق: {e}")),
    }
}

#[allow(clippy::too_many_arguments)]
unsafe fn child(parent: HWND, inst: HINSTANCE, s: f64, font: usize, class: &str, text: &str, st: u32, ex: u32, x: i32, y: i32, w: i32, h: i32, id: u16) -> Hwnd {
    let sc = |v: i32| (v as f64 * s).round() as i32;
    let cls = wide(class);
    let txt = wide(text);
    let hw = unsafe {
        CreateWindowExW(ex, cls.as_ptr(), txt.as_ptr(), WS_CHILD | WS_VISIBLE | st, sc(x), sc(y), sc(w), sc(h), parent, id as usize as HMENU, inst, std::ptr::null_mut())
    };
    unsafe { SendMessageW(hw, WM_SETFONT, font, 1) };
    Hwnd(hw)
}

static FIRST_RUN_CHOICE: AtomicU8 = AtomicU8::new(0);

fn first_run_mode(choice: u8) -> LangMode {
    match choice {
        1 => LangMode::FaMixed,
        2 => LangMode::En,
        3 => LangMode::Auto,
        _ => LangMode::FaPure,
    }
}

unsafe extern "system" fn first_run_wndproc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = (wp & 0xFFFF) as u16;
            match id {
                ID_FIRST_PURE | ID_FIRST_MIXED | ID_FIRST_EN | ID_FIRST_AUTO => {
                    let choice = match id {
                        ID_FIRST_MIXED => 1,
                        ID_FIRST_EN => 2,
                        ID_FIRST_AUTO => 3,
                        _ => 0,
                    };
                    FIRST_RUN_CHOICE.store(choice, Ordering::SeqCst);
                    unsafe { CheckRadioButton(hwnd, ID_FIRST_PURE as i32, ID_FIRST_AUTO as i32, id as i32); }
                }
                ID_FIRST_CONTINUE => { unsafe { DestroyWindow(hwnd); } }
                _ => {}
            }
            0
        }
        WM_CLOSE => { unsafe { DestroyWindow(hwnd); } 0 }
        WM_DESTROY => { unsafe { PostQuitMessage(0); } 0 }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

/// First-run mode chooser for fresh installs (plan v4.2 D26). Defaults to Pure Persian;
/// Auto is labelled experimental until the human G1a routing test passes.
fn show_first_run_choice(inst: HINSTANCE, s: f64, font: usize, font_bold: usize) -> LangMode {
    FIRST_RUN_CHOICE.store(0, Ordering::SeqCst);
    unsafe {
        let class_name = wide("FaEnDictationFirstRun");
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            wnd_proc: Some(first_run_wndproc),
            cls_extra: 0,
            wnd_extra: 0,
            instance: inst,
            icon: LoadIconW(std::ptr::null_mut(), 32512 as *const u16),
            cursor: LoadCursorW(std::ptr::null_mut(), 32512 as *const u16),
            background: 6 as HBRUSH,
            menu_name: std::ptr::null(),
            class_name: class_name.as_ptr(),
            icon_sm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc);
        let title = wide("fa-en-dictation — انتخاب حالت زبان (اجرای اول)");
        let style = WS_CAPTION | WS_SYSMENU | WS_VISIBLE;
        let mut frame = RECT { left: 0, top: 0, right: (760.0 * s).round() as i32, bottom: (410.0 * s).round() as i32 };
        let _ = AdjustWindowRectEx(&mut frame, style, 0, 0);
        let fw = frame.right - frame.left;
        let fh = frame.bottom - frame.top;
        let sw = GetSystemMetrics(0);
        let sh = GetSystemMetrics(1);
        let x = ((sw - fw) / 2).max(0);
        let y = ((sh - fh) / 2).max(0);
        let hw = CreateWindowExW(0, class_name.as_ptr(), title.as_ptr(), style, x, y, fw, fh, std::ptr::null_mut(), std::ptr::null_mut(), inst, std::ptr::null_mut());
        if hw.is_null() { return LangMode::FaPure; }
        let _ = child(hw, inst, s, font_bold, "STATIC", "انتخاب حالت زبان برای شروع", SS_NOPREFIX, WS_EX_RTLREADING, 16, 12, 728, 26, 0);
        let _ = child(hw, inst, s, font, "STATIC", "این انتخاب ذخیره می‌شود و بعداً از منوی «زبان» قابل تغییر است. نمونهٔ خروجی هر حالت کنار آن آمده است.", SS_NOPREFIX, WS_EX_RTLREADING, 16, 40, 728, 36, 0);
        let pure = child(hw, inst, s, font, "BUTTON", "فارسی خالص (پیش‌فرض توصیه‌شده) — مثال: «ویندوز ۱۱ را چک کن»", WS_TABSTOP | WS_GROUP | BS_AUTORADIOBUTTON, 0, 18, 86, 724, 26, ID_FIRST_PURE);
        SendMessageW(pure.0, BM_SETCHECK, 1, 0);
        let _ = child(hw, inst, s, font, "BUTTON", "فارسی + کلمات انگلیسی درون‌جمله — مثال: «Windows 11 را چک کن»", WS_TABSTOP | BS_AUTORADIOBUTTON, 0, 18, 118, 724, 26, ID_FIRST_MIXED);
        let _ = child(hw, inst, s, font, "BUTTON", "انگلیسی خالص — مثال: Check Windows 11.", WS_TABSTOP | BS_AUTORADIOBUTTON, 0, 18, 150, 724, 26, ID_FIRST_EN);
        let _ = child(hw, inst, s, font, "BUTTON", "خودکار — آزمایشی (تشخیص زبان هنوز اعتبارسنجی انسانی نشده)", WS_TABSTOP | BS_AUTORADIOBUTTON, 0, 18, 182, 724, 26, ID_FIRST_AUTO);
        let _ = child(hw, inst, s, font, "STATIC", "توجه: در آزمون مصنوعی، حالت خودکار ۴ جملهٔ انگلیسی از ۴ را اشتباه فارسی تشخیص داد؛ تا پاس شدن تست انسانی G1a، پیش‌فرض نصب تازه «فارسی خالص» است و حالت خودکار آزمایشی می‌ماند.", SS_NOPREFIX, WS_EX_RTLREADING, 18, 216, 724, 48, 0);
        let _ = child(hw, inst, s, font, "STATIC", "با بستن این پنجره، حالت «فارسی خالص» ذخیره می‌شود.", SS_NOPREFIX, WS_EX_RTLREADING, 18, 274, 724, 24, 0);
        let _ = child(hw, inst, s, font_bold, "BUTTON", "ادامه (ذخیره و اجرا)", WS_TABSTOP | WS_GROUP | 0x0001, 0, 508, 322, 234, 36, ID_FIRST_CONTINUE);
        ShowWindow(hw, SW_SHOW);
        UpdateWindow(hw);
        SetForegroundWindow(hw);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(hw, &mut msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        first_run_mode(FIRST_RUN_CHOICE.load(Ordering::SeqCst))
    }
}

fn show_help() {
    if let Some(h) = *HELP.lock().unwrap() {
        unsafe { SetForegroundWindow(h.0) };
        return;
    }
    let Some(&s) = SCALE.get() else { return; };
    let font = *FONT.get().unwrap_or(&0);
    let font_bold = *FONT_BOLD.get().unwrap_or(&0);
    let sc = |v: i32| (v as f64 * s).round() as i32;
    unsafe {
        let inst = GetModuleHandleW(std::ptr::null());
        let class_name = wide("FaEnDictationGui");
        let title = wide("راهنما — دیکتهٔ فارسی-انگلیسی");
        let style = WS_CAPTION | WS_SYSMENU | WS_VISIBLE;
        let hw = CreateWindowExW(0, class_name.as_ptr(), title.as_ptr(), style, sc(150), sc(80), sc(660), sc(600), std::ptr::null_mut(), std::ptr::null_mut(), inst, std::ptr::null_mut());
        if hw.is_null() { return; }
        let _edit = child(hw, inst, s, font, "EDIT", HELP_TEXT, ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY | ES_RIGHT | WS_VSCROLL | WS_TABSTOP, WS_EX_CLIENTEDGE | WS_EX_RTLREADING | WS_EX_LEFTSCROLLBAR, 12, 12, 620, 486, 0);
        let _ = child(hw, inst, s, font_bold, "BUTTON", "باز کردن راهنمای کامل (Markdown/Word)", WS_TABSTOP, 0, 12, 510, 300, 34, ID_HELP_DOC);
        let _ = child(hw, inst, s, font, "BUTTON", "بستن", WS_TABSTOP | 0x0001, 0, 482, 510, 150, 34, ID_HELP_CLOSE);
        *HELP.lock().unwrap() = Some(Hwnd(hw));
        ShowWindow(hw, SW_SHOW);
        SetForegroundWindow(hw);
    }
}

fn open_full_guide() {
    let Some(cwd) = CWD.get() else { return; };
    let md = cwd.join("docs").join("guide.md");
    let doc = cwd.join("docs").join("معرفی-و-راهنمای-کاربر.docx");
    let target = if md.exists() { md } else { doc };
    if target.exists() {
        let path = wide(&target.to_string_lossy());
        let op = wide("open");
        unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), path.as_ptr(), std::ptr::null(), std::ptr::null(), 1); }
    } else {
        let text = wide(&format!("فایل راهنمای کامل پیدا نشد:\n{}", target.display()));
        let cap = wide("راهنما");
        unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), cap.as_ptr(), 0x40) };
    }
}

fn tray_add(hwnd: HWND) -> bool {
    unsafe {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hwnd = hwnd;
        nid.u_id = 1;
        nid.u_flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.u_callback_message = WM_TRAY;
        nid.h_icon = LoadIconW(std::ptr::null_mut(), 32512 as *const u16);
        let tip: Vec<u16> = "fa-en-dictation — دیکتهٔ فارسی/انگلیسی".encode_utf16().collect();
        for (i, u) in tip.into_iter().take(127).enumerate() { nid.sz_tip[i] = u; }
        Shell_NotifyIconW(NIM_ADD, &mut nid) != 0
    }
}

fn tray_remove(hwnd: HWND) {
    if !TRAY_ADDED.swap(false, Ordering::SeqCst) { return; }
    unsafe {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cb_size = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hwnd = hwnd;
        nid.u_id = 1;
        Shell_NotifyIconW(NIM_DELETE, &mut nid);
    }
}

fn tray_menu(hwnd: HWND) {
    unsafe {
        let menu = CreatePopupMenu();
        if menu.is_null() { return; }
        let open = wide("باز کردن پنجره");
        let exit = wide("خروج");
        AppendMenuW(menu, MF_STRING, ID_TRAY_OPEN as usize, open.as_ptr());
        AppendMenuW(menu, MF_STRING, ID_TRAY_EXIT as usize, exit.as_ptr());
        let mut pt: POINT = std::mem::zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_RETURNCMD, pt.x, pt.y, 0, hwnd, std::ptr::null());
        DestroyMenu(menu);
        if cmd == ID_TRAY_OPEN as i32 {
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        } else if cmd == ID_TRAY_EXIT as i32 {
            on_cancel();
            DestroyWindow(hwnd);
        }
    }
}

fn on_timer() {
    let (Some(shared), Some(main)) = (SHARED.get(), MAIN.get()) else { return; };
    let running = shared.running.load(Ordering::SeqCst);
    // Track the last external foreground window for button-initiated recording.
    let fg = foreground_window();
    let indicator = INDICATOR.get().map(|h| h.0 as isize).unwrap_or(0);
    if fg != 0 && fg != main.0 as isize && fg != indicator {
        shared.last_target.store(fg, Ordering::SeqCst);
    }
    if running {
        let esc_down = unsafe { (GetAsyncKeyState(0x1B) as u16 & 0x8000) != 0 };
        if esc_down {
            on_cancel();
        } else if shared.hotkey_held.load(Ordering::SeqCst) {
            let space_down = unsafe { (GetAsyncKeyState(0x20) as u16 & 0x8000) != 0 };
            if !space_down {
                on_stop();
            }
        }
    }
    refresh();
}

fn refresh() {
    let (Some(ui), Some(shared)) = (UI.get(), SHARED.get()) else { return; };
    let (phase, model, lid, committed, live, error, notice) = {
        let st = shared.status.lock().unwrap();
        (st.phase.clone(), st.model.clone(), st.lid.clone(), st.committed.clone(), st.live.clone(), st.error.clone(), st.notice.clone())
    };
    let running = shared.running.load(Ordering::SeqCst);
    let status_line = if !error.is_empty() {
        format!("وضعیت: {phase} — خطا: {error}")
    } else if !notice.is_empty() {
        format!("وضعیت: {phase} — {notice}")
    } else {
        format!("وضعیت: {phase}")
    };
    let info_line = format!("مدل: {model}   •   زبان: {lid}");
    let text = if live.is_empty() { committed } else { append_committed(&committed, &live) };
    let mut last = ui.last.lock().unwrap();
    unsafe {
        if last.status != status_line {
            set_text(&ui.lbl_status, &status_line);
            last.status = status_line;
        }
        if last.info != info_line {
            set_text(&ui.lbl_info, &info_line);
            last.info = info_line;
        }
        if last.text != text {
            set_text(&ui.edit_text, &text);
            let n = text.encode_utf16().count() as isize;
            SendMessageW(ui.edit_text.0, EM_SETSEL, n as usize, n);
            SendMessageW(ui.edit_text.0, EM_SCROLLCARET, 0, 0);
            last.text = text;
        }
        let show_ind = running;
        if last.indicator != show_ind {
            if let Some(ind) = INDICATOR.get() {
                ShowWindow(ind.0, if show_ind { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
            last.indicator = show_ind;
        }
        let start_enabled = !running && shared.ready.load(Ordering::SeqCst);
        if last.start_enabled != start_enabled {
            EnableWindow(ui.btn_start.0, if start_enabled { 1 } else { 0 });
            EnableWindow(ui.cb_lang.0, if start_enabled { 1 } else { 0 });
            EnableWindow(ui.cb_dev.0, if start_enabled { 1 } else { 0 });
            EnableWindow(ui.cb_insert.0, if start_enabled { 1 } else { 0 });
            EnableWindow(ui.btn_clear.0, if start_enabled { 1 } else { 0 });
            last.start_enabled = start_enabled;
        }
        let stop_enabled = running;
        if last.stop_enabled != stop_enabled {
            EnableWindow(ui.btn_stop.0, if stop_enabled { 1 } else { 0 });
            last.stop_enabled = stop_enabled;
        }
        if last.running != running {
            last.running = running;
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: usize, lp: isize) -> LRESULT {
    match msg {
        WM_COMMAND => {
            let id = (wp & 0xFFFF) as u16;
            let code = ((wp >> 16) & 0xFFFF) as u16;
            if code == 0 || code == 1 {
                match id {
                    ID_START => on_start(),
                    ID_STOP => on_stop(),
                    ID_COPY => on_copy(),
                    ID_CLEAR => on_clear(),
                    ID_HOTWORDS => on_hotwords(),
                    ID_ADDTERM => on_add_term(),
                    ID_HELP => show_help(),
                    ID_HELP_DOC => open_full_guide(),
                    ID_HELP_CLOSE => { unsafe { DestroyWindow(hwnd) }; }
                    ID_BEEP | ID_LANG | ID_DEV | ID_INSERT => on_settings_changed(),
                    ID_AUTOSTART => on_autostart_changed(),
                    _ => {}
                }
            }
            0
        }
        WM_HOTKEY => {
            let shared = SHARED.get();
            let running = shared.map(|s| s.running.load(Ordering::SeqCst)).unwrap_or(false);
            if !running {
                begin_start(true);
            }
            0
        }
        WM_TIMER => {
            on_timer();
            0
        }
        WM_TRAY => {
            let ev = (lp & 0xFFFF) as u32;
            if ev == 0x0202 { // WM_LBUTTONUP
                unsafe { ShowWindow(hwnd, SW_SHOW); SetForegroundWindow(hwnd); }
            } else if ev == 0x0205 { // WM_RBUTTONUP
                tray_menu(hwnd);
            }
            0
        }
        WM_CLOSE => {
            let is_main = MAIN.get().map(|m| m.0 == hwnd).unwrap_or(false);
            if is_main && TRAY_ADDED.load(Ordering::SeqCst) {
                let running = SHARED.get().map(|s| s.running.load(Ordering::SeqCst)).unwrap_or(false);
                if running { on_cancel(); }
                unsafe { ShowWindow(hwnd, SW_HIDE); }
                return 0;
            }
            unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
        }
        WM_DESTROY => {
            let is_main = MAIN.get().map(|m| m.0 == hwnd).unwrap_or(false);
            if is_main {
                if let Some(shared) = SHARED.get() {
                    shared.cancel.store(true, Ordering::SeqCst);
                    shared.running.store(false, Ordering::SeqCst);
                }
                tray_remove(hwnd);
                unsafe { PostQuitMessage(0) };
            } else if let Ok(mut g) = HELP.lock() {
                if g.map(|h| h.0 == hwnd).unwrap_or(false) {
                    *g = None;
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

struct Scaled { s: f64 }
impl Scaled {
    fn v(&self, x: i32) -> i32 { (x as f64 * self.s).round() as i32 }
}

pub(crate) fn run(model_dir: &Path, cwd: &Path) {
    unsafe {
        let cls_name = wide("FaEnDictationGui");
        let mutex_name = wide("Local\\FaEnDictationSingleInstance");
        let _mutex = CreateMutexW(std::ptr::null_mut(), 1, mutex_name.as_ptr());
        if GetLastError() == 183 {
            if let Some(existing) = MAIN.get() {
                ShowWindow(existing.0, SW_SHOW);
                SetForegroundWindow(existing.0);
            }
        }
        let _ = cls_name;
    }

    let fresh_install = is_fresh_install(cwd);
    let mut settings = load_settings(cwd);
    let shared = Arc::new(Shared::new(settings.clone()));
    let _ = SHARED.set(shared.clone());
    let _ = CWD.set(cwd.to_path_buf());

    unsafe {
        SetProcessDPIAware();
        let dpi = GetDpiForSystem();
        let s = (dpi as f64 / 96.0).max(1.0);
        let sc = Scaled { s };
        let inst = GetModuleHandleW(std::ptr::null());

        let class_name = wide("FaEnDictationGui");
        let wc = WNDCLASSEXW {
            cb_size: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            wnd_proc: Some(wndproc),
            cls_extra: 0,
            wnd_extra: 0,
            instance: inst,
            icon: LoadIconW(std::ptr::null_mut(), 32512 as *const u16),
            cursor: LoadCursorW(std::ptr::null_mut(), 32512 as *const u16),
            background: 6 as HBRUSH,
            menu_name: std::ptr::null(),
            class_name: class_name.as_ptr(),
            icon_sm: std::ptr::null_mut(),
        };
        RegisterClassExW(&wc);

        // Single instance: focus the existing window if present.
        let existing = FindWindowW(class_name.as_ptr(), std::ptr::null());
        if !existing.is_null() {
            ShowWindow(existing, SW_SHOW);
            SetForegroundWindow(existing);
            return;
        }
        let first_run_class = wide("FaEnDictationFirstRun");
        let existing_first = FindWindowW(first_run_class.as_ptr(), std::ptr::null());
        if !existing_first.is_null() {
            ShowWindow(existing_first, SW_SHOW);
            SetForegroundWindow(existing_first);
            return;
        }

        let font = CreateFontW(-sc.v(15), 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe UI").as_ptr());
        let font_bold = CreateFontW(-sc.v(15), 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 5, 0, wide("Segoe UI").as_ptr());

        if fresh_install {
            let chosen = show_first_run_choice(inst, s, font as usize, font_bold as usize);
            settings.lang_mode = chosen;
            save_settings(cwd, &settings);
            if let Some(sh) = SHARED.get() {
                *sh.settings.lock().unwrap() = settings.clone();
            }
        }

        let title = wide(&format!("دیکتهٔ فارسی-انگلیسی — TinyASR v{}", env!("CARGO_PKG_VERSION")));
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_VISIBLE;
        // Children are laid out in client coordinates (840x660 logical); size the outer window
        // with AdjustWindowRectEx so the bottom hint row is not clipped by the title bar/frame.
        let mut frame = RECT { left: 0, top: 0, right: sc.v(840), bottom: sc.v(660) };
        let _ = AdjustWindowRectEx(&mut frame, style, 0, 0);
        let frame_w = frame.right - frame.left;
        let frame_h = frame.bottom - frame.top;
        let main = CreateWindowExW(0, class_name.as_ptr(), title.as_ptr(), style, sc.v(70), sc.v(50), frame_w, frame_h, std::ptr::null_mut(), std::ptr::null_mut(), inst, std::ptr::null_mut());
        let _ = MAIN.set(Hwnd(main));
        let _ = SCALE.set(s);
        let _ = FONT.set(font as usize);
        let _ = FONT_BOLD.set(font_bold as usize);
        if let Some(sh) = SHARED.get() {
            sh.main_hwnd.store(main as isize, Ordering::SeqCst);
        }

        // Recording indicator: small, topmost, click-through popup.
        let sw = GetSystemMetrics(0);
        let shgt = GetSystemMetrics(1);
        let ind_class = wide("STATIC");
        let ind_text = wide("● ضبط");
        let ind = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT,
            ind_class.as_ptr(), ind_text.as_ptr(), WS_POPUP,
            sw - sc.v(140), shgt - sc.v(100), sc.v(118), sc.v(38),
            std::ptr::null_mut(), std::ptr::null_mut(), inst, std::ptr::null_mut(),
        );
        let _ = INDICATOR.set(Hwnd(ind));
        SendMessageW(ind, WM_SETFONT, font_bold as usize, 1);

        let mk = |class: &str, text: &str, st: u32, ex: u32, x: i32, y: i32, w: i32, h: i32, id: u16| -> Hwnd {
            child(main, inst, s, font as usize, class, text, st, ex, x, y, w, h, id)
        };

        let _lbl_lang = mk("STATIC", "زبان:", SS_NOPREFIX, WS_EX_RTLREADING, 12, 15, 44, 22, 0);
        let cb_lang = mk("COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP | WS_VSCROLL, 0, 58, 12, 240, 200, ID_LANG);
        let _lbl_dev = mk("STATIC", "میکروفون:", SS_NOPREFIX, WS_EX_RTLREADING, 310, 15, 76, 22, 0);
        let cb_dev = mk("COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP | WS_VSCROLL, 0, 390, 12, 230, 200, ID_DEV);

        let btn_start = mk("BUTTON", "▶ شروع دیکته", WS_TABSTOP | 0x0001, 0, 12, 48, 130, 30, ID_START);
        SendMessageW(btn_start.0, WM_SETFONT, font_bold as usize, 1);
        let btn_stop = mk("BUTTON", "■ توقف", WS_TABSTOP, 0, 150, 48, 80, 30, ID_STOP);
        let lbl_insert = mk("STATIC", "روش درج:", SS_NOPREFIX, WS_EX_RTLREADING, 244, 53, 70, 22, 0);
        let cb_insert = mk("COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP | WS_VSCROLL, 0, 316, 48, 190, 200, ID_INSERT);
        let chk_beep = mk("BUTTON", "بیپ", BS_AUTOCHECKBOX | WS_TABSTOP, 0, 514, 52, 60, 24, ID_BEEP);
        let edit_term = mk("EDIT", "", 0, WS_EX_CLIENTEDGE, 580, 48, 150, 26, ID_TERM);
        SendMessageW(edit_term.0, EM_SETCUEBANNER, 1, wide("افزودن واژه فنی...").as_ptr() as isize);
        let btn_add = mk("BUTTON", "افزودن", WS_TABSTOP, 0, 736, 48, 72, 28, ID_ADDTERM);

        let lbl_status = mk("STATIC", "وضعیت: در حال بارگذاری مدل...", SS_NOPREFIX, WS_EX_RTLREADING, 12, 86, 808, 22, 0);
        SendMessageW(lbl_status.0, WM_SETFONT, font_bold as usize, 1);
        let lbl_info = mk("STATIC", "مدل: —   •   زبان: —", SS_NOPREFIX, WS_EX_RTLREADING, 12, 110, 808, 22, 0);

        let edit_text = mk("EDIT", "", ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY | ES_RIGHT | WS_VSCROLL | WS_TABSTOP, WS_EX_CLIENTEDGE | WS_EX_RTLREADING | WS_EX_LEFTSCROLLBAR, 12, 138, 808, 420, 0);

        let btn_hot = mk("BUTTON", "ویرایش واژه‌های فنی", WS_TABSTOP, 0, 12, 572, 150, 30, ID_HOTWORDS);
        let _btn_copy = mk("BUTTON", "کپی متن", WS_TABSTOP, 0, 172, 572, 96, 30, ID_COPY);
        let btn_clear = mk("BUTTON", "پاک کردن", WS_TABSTOP, 0, 278, 572, 96, 30, ID_CLEAR);
        let _btn_help = mk("BUTTON", "راهنما (F1)", WS_TABSTOP, 0, 384, 572, 100, 30, ID_HELP);
        let chk_autostart = mk("BUTTON", "اجرای خودکار با ویندوز", BS_AUTOCHECKBOX | WS_TABSTOP, 0, 520, 574, 266, 26, ID_AUTOSTART);
        let lbl_hint = mk("STATIC", "نگه داشتن Ctrl+Alt+Space = صحبت • رها کردن = درج • Esc = لغو • بستن پنجره = سینی سیستم", SS_NOPREFIX, WS_EX_RTLREADING, 12, 610, 808, 24, 0);
        let _ = (lbl_insert, btn_hot, btn_add, lbl_hint);

        for opt in LANG_OPTIONS {
            let v = wide(opt);
            SendMessageW(cb_lang.0, CB_ADDSTRING, 0, v.as_ptr() as isize);
        }
        let lang_idx = match settings.lang_mode { LangMode::Auto => 0, LangMode::FaPure => 1, LangMode::FaMixed => 2, LangMode::En => 3 };
        SendMessageW(cb_lang.0, CB_SETCURSEL, lang_idx, 0);

        for opt in INSERT_OPTIONS {
            let v = wide(opt);
            SendMessageW(cb_insert.0, CB_ADDSTRING, 0, v.as_ptr() as isize);
        }
        let ins_idx = match settings.insertion { InsertMode::Paste => 0, InsertMode::Typing => 1, InsertMode::Clipboard => 2 };
        SendMessageW(cb_insert.0, CB_SETCURSEL, ins_idx, 0);
        SendMessageW(chk_beep.0, BM_SETCHECK, if settings.beep { 1 } else { 0 }, 0);
        SendMessageW(chk_autostart.0, BM_SETCHECK, if crate::autostart::is_enabled() { 1 } else { 0 }, 0);

        let host = cpal::default_host();
        let default_dev = host.default_input_device().and_then(|d| d.name().ok()).unwrap_or_default();
        let mut devs: Vec<String> = Vec::new();
        if let Ok(list) = host.input_devices() {
            for d in list {
                if let Ok(n) = d.name() {
                    if !devs.contains(&n) { devs.push(n); }
                }
            }
        }
        for d in &devs {
            let v = wide(d);
            SendMessageW(cb_dev.0, CB_ADDSTRING, 0, v.as_ptr() as isize);
        }
        let wanted = if !settings.device.is_empty() { settings.device.as_str() } else { default_dev.as_str() };
        let dev_idx = devs.iter().position(|d| d == wanted).unwrap_or(0);
        if !devs.is_empty() { SendMessageW(cb_dev.0, CB_SETCURSEL, dev_idx, 0); }

        let ui = Ui {
            lbl_status, lbl_info, edit_text, cb_lang, cb_dev, cb_insert, chk_beep, chk_autostart,
            btn_start, btn_stop, btn_clear, edit_term,
            last: Mutex::new(LastShown {
                status: String::new(), info: String::new(), text: "\u{0}".into(),
                running: false, indicator: true, start_enabled: true, stop_enabled: true,
            }),
        };
        let _ = UI.set(ui);

        let dir = model_dir.to_path_buf();
        let root = cwd.to_path_buf();
        let sh = shared.clone();
        thread::spawn(move || worker(dir, root, sh, settings));

        let hotkey_ok = RegisterHotKey(main, 1, 0x0002 | 0x0001 | 0x4000, 0x20) != 0;
        HOTKEY_OK.store(hotkey_ok, Ordering::SeqCst);
        if !hotkey_ok {
            refresh_status_notice("میانبر Ctrl+Alt+Space ثبت نشد؛ از دکمهٔ شروع/توقف استفاده کنید".into());
        }
        let tray_ok = tray_add(main);
        TRAY_ADDED.store(tray_ok, Ordering::SeqCst);
        SetTimer(main, 1, 30, std::ptr::null_mut());
        ShowWindow(main, SW_SHOW);
        SetForegroundWindow(main);
        UpdateWindow(main);
        refresh();

        let accel = ACCEL { f_virt: 0x01, key: 0x70, cmd: ID_HELP };
        let haccel = CreateAcceleratorTableW(&accel, 1);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if haccel.is_null() || TranslateAcceleratorW(main, haccel, &mut msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if !haccel.is_null() { DestroyAcceleratorTable(haccel); }
        tray_remove(main);
    }
}
