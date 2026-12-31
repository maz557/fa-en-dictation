mod audio;
mod autostart;
mod config;
mod gui;
mod hotwords;
mod inject;
mod lid;
mod mixed;
mod textproc;
mod translit;

use std::io::Write;
use std::path::Path;
use std::sync::mpsc;
use std::time::Instant;

use tinyasr::{Event, Models, Options, Session, Transcription, Word};

pub(crate) use audio::{Resampler, SAMPLE_RATE, read_wav, to_mono};
pub(crate) use hotwords::{Hotword, bias_terms, load_hotwords};
pub(crate) use inject::{set_clipboard_text, insert_text, foreground_window};
pub(crate) use lid::detect_lang;
pub(crate) use textproc::apply_output_layers;

/// Shared context-bias boost for all hotwords. Lowered from 2.0 to the upstream tinyasr
/// default (1.3): screening showed 2.0 turned unrelated short speech ("water") into "windows",
/// while 1.3 kept it clean and preserved term hits.
pub(crate) const HOTWORD_BOOST: f32 = tinyasr::DEFAULT_CONTEXT_SCORE;

pub(crate) fn join_words(ws: &[Word]) -> String {
    let mut s = String::new();
    for (i, w) in ws.iter().enumerate() {
        if i > 0 && !w.join {
            s.push(' ');
        }
        s.push_str(&w.text);
    }
    s
}

pub(crate) fn model_dir(cwd: &Path) -> std::path::PathBuf {
    if cwd.join("models").join("fa.tzf").exists() {
        cwd.join("models")
    } else {
        cwd.to_path_buf()
    }
}

/// Project root: current dir if it has models/, else walk up from the executable path.
pub(crate) fn app_root() -> std::path::PathBuf {
    let cwd = std::env::current_dir().unwrap_or_default();
    let has_models = |d: &Path| d.join("models").join("fa.tzf").exists();
    if has_models(&cwd) {
        return cwd;
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut d = exe.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        for _ in 0..5 {
            if has_models(&d) {
                return d;
            }
            if !d.pop() {
                break;
            }
        }
    }
    cwd
}

pub(crate) fn load_fa(dir: &Path) -> Result<Models, String> {
    let vad = dir.join("silero_vad.onnx");
    let mut fa = Models::load_file(dir.join("fa.tzf"), &vad)?;
    let para = dir.join("tinypar.tpar");
    if para.exists() {
        fa.set_para_file(Some(&para))?;
    }
    fa.set_threads(4);
    Ok(fa)
}

pub(crate) fn load_en(dir: &Path) -> Result<Models, String> {
    let vad = dir.join("silero_vad.onnx");
    let en_path = dir.join("en-fa.tzf");
    if !en_path.exists() {
        return Err("en-fa.tzf not found in models/".into());
    }
    let mut en = Models::load_file(en_path, &vad)?;
    en.set_threads(4);
    Ok(en)
}

pub(crate) fn load_lid(dir: &Path) -> Result<tinyasr::lid::Model, String> {
    let vad = std::fs::read(dir.join("silero_vad.onnx")).map_err(|e| format!("silero_vad.onnx: {e}"))?;
    let mut lid = tinyasr::lid::Model::from_file(dir.join("tinylid.bin"))?;
    lid.set_vad(&vad)?;
    Ok(lid)
}

pub(crate) fn open_models(dir: &Path) -> Result<((Models, Models), tinyasr::lid::Model), String> {
    let lid = load_lid(dir)?;
    let fa = load_fa(dir)?;
    let en = load_en(dir)?;
    Ok(((fa, en), lid))
}

pub(crate) fn choose_lang(lid: &tinyasr::lid::Model, audio: &[f32]) -> String {
    let (lang, label) = detect_lang(lid, audio);
    println!("[LID] {label} -> {}", if lang == "en" { "مدل en-fa، زبان en" } else { "مدل fa (کلمات انگلیسی داخل جمله)" });
    lang
}

/// Transcribe a complete utterance with one model. Returns final text (possibly empty).
pub(crate) fn transcribe_utterance(
    model: &mut Models,
    lang: &str,
    audio: &[f32],
    words: &[Hotword],
    boost: f32,
    text_layer: bool,
    pure_persian: bool,
    mixed_persian: bool,
) -> Result<String, String> {
    let mut tr = Transcription::new(model, lang, tinyasr::DEFAULT_BEAM)?;
    // Pure Persian mode deliberately ignores hotwords: Latin bias/canonical forms would push
    // the model toward Latin output, and the transliteration layer owns the final spelling.
    if !pure_persian && !words.is_empty() && boost > 0.0 {
        let terms = bias_terms(words);
        let refs: Vec<&str> = terms.iter().map(|s| s.as_str()).collect();
        tr.set_context_phrases(&refs, boost);
    }
    tr.push(audio);
    tr.finish();
    let mut parts: Vec<String> = Vec::new();
    for ws in tr {
        let line = join_words(&ws);
        if !line.trim().is_empty() {
            parts.push(line);
        }
    }
    let raw = parts.join("\n");
    Ok(apply_output_layers(&raw, text_layer, words, pure_persian, mixed_persian))
}

fn parse_file_flags(args: &[String]) -> Result<(Option<String>, bool, f32, bool), String> {
    let mut lang: Option<String> = None;
    let mut no_hotwords = false;
    let mut boost = HOTWORD_BOOST;
    let mut text_layer = true;
    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--lang" => {
                let v = args.get(i + 1).ok_or("--lang needs fa|fa_mixed|en|auto")?;
                if v == "fa" || v == "fa_mixed" || v == "en" { lang = Some(v.clone()); } else { lang = None; }
                i += 2;
            }
            "--no-hotwords" => { no_hotwords = true; i += 1; }
            "--no-text-layer" => { text_layer = false; i += 1; }
            "--boost" => {
                let v = args.get(i + 1).ok_or("--boost needs a number")?;
                boost = v.parse::<f32>().map_err(|_| "invalid --boost")?;
                i += 2;
            }
            _ => return Err(format!("unknown option: {}", args[i])),
        }
    }
    Ok((lang, no_hotwords, boost, text_layer))
}

fn run_file(path: &str, dir: &Path, root: &Path, flags: &[String]) -> Result<(), String> {
    let (lang_override, no_hotwords, boost, text_layer) = parse_file_flags(flags)?;
    let audio = read_wav(path)?;
    println!("[audio] {:.2} ثانیه، 16 kHz mono", audio.len() as f64 / SAMPLE_RATE as f64);
    let ((mut fa, mut en), lid) = open_models(dir)?;
    let lang = match lang_override.as_deref() {
        Some(l) => { println!("[LID] دستی: {l}"); l.to_string() }
        None => choose_lang(&lid, &audio),
    };
    let pure_persian = lang == "fa";
    let mixed_persian = lang == "fa_mixed";
    let words = if no_hotwords { Vec::new() } else { load_hotwords(root) };
    let (model, code) = if lang == "en" { (&mut en, "en") } else { (&mut fa, "fa") };
    let text = transcribe_utterance(model, code, &audio, &words, boost, text_layer, pure_persian, mixed_persian)?;
    if !text.trim().is_empty() {
        println!("{text}");
        let _ = set_clipboard_text(&text);
        println!("[clipboard] متن کپی شد");
    } else {
        println!("[empty] متنی تشخیص داده نشد");
    }
    Ok(())
}

fn run_live(dir: &Path, root: &Path) -> Result<(), String> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let ((mut fa, mut en), lid) = open_models(dir)?;
    let host = cpal::default_host();
    let device = host.default_input_device().ok_or("میکروفونی یافت نشد")?;
    let cfg = device.default_input_config().map_err(|e| e.to_string())?;
    println!("[mic] {} | {} Hz | {} ch | {:?}", device.name().unwrap_or_default(), cfg.sample_rate().0, cfg.channels(), cfg.sample_format());

    let (tx, rx) = mpsc::channel::<Vec<f32>>();
    let (fmt, rate, ch) = (cfg.sample_format(), cfg.sample_rate().0, cfg.channels() as usize);
    let err_fn = |e| eprintln!("[mic error] {e}");
    let stream = match fmt {
        cpal::SampleFormat::F32 => device.build_input_stream(&cfg.clone().into(), move |data: &[f32], _| tx.send(to_mono(data, ch)).unwrap_or(()), err_fn, None),
        cpal::SampleFormat::I16 => device.build_input_stream(&cfg.clone().into(), move |data: &[i16], _| tx.send(to_mono(data, ch)).unwrap_or(()), err_fn, None),
        cpal::SampleFormat::U16 => device.build_input_stream(&cfg.clone().into(), move |data: &[u16], _| tx.send(to_mono(data, ch)).unwrap_or(()), err_fn, None),
        cpal::SampleFormat::I32 => device.build_input_stream(&cfg.clone().into(), move |data: &[i32], _| tx.send(to_mono(data, ch)).unwrap_or(()), err_fn, None),
        cpal::SampleFormat::F64 => device.build_input_stream(&cfg.clone().into(), move |data: &[f64], _| tx.send(to_mono(data, ch)).unwrap_or(()), err_fn, None),
        other => return Err(format!("فرمت میکروفون پشتیبانی نشد: {other}")),
    }.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;

    let mut rs = Resampler::new(rate);
    let mut warm = Vec::new();
    let need = 3 * SAMPLE_RATE as usize;
    println!("[ready] صحبت کن... (هر جمله خودکار کپی می‌شود، Ctrl+C برای خروج)");
    while warm.len() < need {
        let chunk = rx.recv().map_err(|e| e.to_string())?;
        warm.extend(rs.push(&chunk));
    }
    let lang = choose_lang(&lid, &warm);
    let (model, code) = if lang == "en" { (&mut en, "en") } else { (&mut fa, "fa") };
    let mut sess = Session::new(model, code, Options { low_cpu: true, ..Default::default() })?;
    let hw = load_hotwords(root);
    let terms = bias_terms(&hw);
    let refs: Vec<&str> = terms.iter().map(|s| s.as_str()).collect();
    let pure_persian = code == "fa";
    if !pure_persian && !refs.is_empty() { sess.set_context_phrases(&refs, HOTWORD_BOOST); }

    let mut full = String::new();
    let publish = |full: &str| {
        let text = apply_output_layers(full, true, &hw, pure_persian, false);
        if !text.is_empty() {
            println!("{text}");
            let _ = set_clipboard_text(&text);
        }
    };
    for ev in sess.push(&warm) {
        if let Event::Commit(words) = ev {
            let line = join_words(&words);
            if !line.trim().is_empty() {
                if !full.is_empty() { full.push(' '); }
                full.push_str(&line);
                publish(&full);
            }
        }
    }
    for chunk in rx {
        let pcm = rs.push(&chunk);
        for ev in sess.push(&pcm) {
            if let Event::Commit(words) = ev {
                let line = join_words(&words);
                if !line.trim().is_empty() {
                    if !full.is_empty() { full.push(' '); }
                    full.push_str(&line);
                    publish(&full);
                }
            }
        }
        let _ = std::io::stdout().flush();
    }
    Ok(())
}

#[cfg(windows)]
fn process_rss_mb() -> f64 {
    #[repr(C)]
    struct PMC {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }
    #[link(name = "psapi")]
    unsafe extern "system" {
        fn GetProcessMemoryInfo(process: *mut std::ffi::c_void, counters: *mut PMC, cb: u32) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
    }
    let mut c = PMC { cb: std::mem::size_of::<PMC>() as u32, page_fault_count: 0, peak_working_set_size: 0, working_set_size: 0, quota_peak_paged_pool_usage: 0, quota_paged_pool_usage: 0, quota_peak_non_paged_pool_usage: 0, quota_non_paged_pool_usage: 0, pagefile_usage: 0, peak_pagefile_usage: 0 };
    unsafe {
        if GetProcessMemoryInfo(GetCurrentProcess(), &mut c, c.cb) != 0 {
            c.working_set_size as f64 / (1024.0 * 1024.0)
        } else { 0.0 }
    }
}

#[cfg(not(windows))]
fn process_rss_mb() -> f64 { 0.0 }

fn run_bench(dir: &Path, root: &Path) -> Result<(), String> {
    let t0 = Instant::now();
    let lid = load_lid(dir)?;
    let lid_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let t1 = Instant::now();
    let mut fa = load_fa(dir)?;
    let fa_ms = t1.elapsed().as_secs_f64() * 1000.0;
    let rss_after_fa = process_rss_mb();
    let t2 = Instant::now();
    let mut en = load_en(dir)?;
    let en_ms = t2.elapsed().as_secs_f64() * 1000.0;
    let rss_after_en = process_rss_mb();
    let exe = std::env::current_exe().ok().and_then(|p| std::fs::metadata(p).ok()).map(|m| m.len()).unwrap_or(0);
    println!("exe_bytes={exe}");
    println!("fa_load_ms={fa_ms:.1}");
    println!("lid_load_ms={lid_ms:.1}");
    println!("en_load_ms={en_ms:.1}");
    println!("rss_after_fa_mb={rss_after_fa:.1}");
    println!("rss_after_en_mb={rss_after_en:.1}");
    let hw = load_hotwords(root);
    let case = |name: &str, lang: &str, model: &mut Models, with_lid: bool| -> Result<(), String> {
        let path = root.join("samples").join(name);
        if !path.exists() { return Ok(()); }
        let p = path.to_string_lossy().to_string();
        match read_wav(&p) {
            Ok(audio) => {
                let t = Instant::now();
                let text = transcribe_utterance(model, lang, &audio, &hw, HOTWORD_BOOST, true, false, false)?;
                let ms = t.elapsed().as_secs_f64() * 1000.0;
                println!("file.{name}.audio_s={:.2}", audio.len() as f64 / SAMPLE_RATE as f64);
                println!("file.{name}.transcribe_ms={ms:.1}");
                println!("file.{name}.text={text}");
                if with_lid {
                    if let Some((l, p)) = lid.detect(&audio, &["fa", "en"]) {
                        println!("file.{name}.lid={l}:{p:.3}");
                    }
                }
            }
            Err(e) => println!("file.{name}.error={e}"),
        }
        Ok(())
    };
    case("fa_0.wav", "fa", &mut fa, false)?;
    case("fa_1.wav", "fa", &mut fa, true)?;
    case("en_0_16k.wav", "en", &mut en, true)?;

    // Public synthetic fixtures (generated by scripts/generate-fixtures.ps1). Warm-path timings.
    let fixtures = root.join("fixtures").join("bench");
    if let Ok(entries) = std::fs::read_dir(&fixtures) {
        let mut wavs: Vec<std::path::PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().map(|e| e == "wav").unwrap_or(false))
            .collect();
        wavs.sort();
        for path in wavs {
            let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
            let Some(audio) = read_wav(&path.to_string_lossy()).ok() else { continue };
            let t = Instant::now();
            let text = transcribe_utterance(&mut en, "en", &audio, &[], 0.0, true, false, false)?;
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            println!("fixture.{name}.audio_s={:.2}", audio.len() as f64 / SAMPLE_RATE as f64);
            println!("fixture.{name}.transcribe_ms={ms:.1}");
            println!("fixture.{name}.text={text}");
            if let Some((l, p)) = lid.detect(&audio, &["fa", "en"]) {
                println!("fixture.{name}.lid={l}:{p:.3}");
            }
        }
    }
    Ok(())
}

fn run_stream_file(path: &str, dir: &Path, root: &Path, lang: &str, low_cpu: bool, boost: f32) -> Result<(), String> {
    let audio = read_wav(path)?;
    println!("[audio] {:.2} s", audio.len() as f64 / SAMPLE_RATE as f64);
    let t0 = Instant::now();
    let is_en = lang == "en";
    let pure = lang == "fa";
    let mixed = lang == "fa_mixed";
    let model = if is_en { load_en(dir)? } else { load_fa(dir)? };
    let model_code = if is_en { "en" } else { "fa" };
    println!("[load] {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0);
    let hw = load_hotwords(root);
    let mut sess = Session::new(&model, model_code, Options { low_cpu, ..Default::default() })?;
    let terms = bias_terms(&hw);
    let refs: Vec<&str> = terms.iter().map(|s| s.as_str()).collect();
    if !pure && !refs.is_empty() && boost > 0.0 { sess.set_context_phrases(&refs, boost); }
    let chunk = SAMPLE_RATE as usize / 20;
    let t1 = Instant::now();
    let mut committed = String::new();
    let mut partial = String::new();
    let mut last_partial = String::new();
    let apply_events = |evs: Vec<Event>, committed: &mut String, partial: &mut String, last_partial: &mut String| {
        for ev in evs {
            match ev {
                Event::Commit(ws) => {
                    let l = join_words(&ws);
                    if !l.trim().is_empty() {
                        if !committed.is_empty() { committed.push(' '); }
                        committed.push_str(&l);
                        let shown = apply_output_layers(&l, true, &hw, pure, mixed);
                        println!("[{:6.0}ms] COMMIT: {}", t1.elapsed().as_secs_f64() * 1000.0, shown);
                    }
                }
                Event::Partial { open, tail } => {
                    let mut ws = open;
                    ws.extend(tail);
                    let l = join_words(&ws);
                    if *partial != l {
                        *partial = l.clone();
                        if !l.is_empty() {
                            *last_partial = l.clone();
                            let shown = apply_output_layers(&l, true, &hw, pure, mixed);
                            println!("[{:6.0}ms] PARTIAL: {}", t1.elapsed().as_secs_f64() * 1000.0, shown);
                        }
                    }
                }
                Event::Replace(ws) => {
                    println!("[{:6.0}ms] REPLACE: {}", t1.elapsed().as_secs_f64() * 1000.0, join_words(&ws));
                }
                Event::Eou { at, p } => {
                    println!("[{:6.0}ms] EOU at={:.2} p={:.2}", t1.elapsed().as_secs_f64() * 1000.0, at, p);
                }
            }
        }
    };
    let mut max_push_ms = 0.0f64;
    for (i, part) in audio.chunks(chunk).enumerate() {
        let push_t = Instant::now();
        let evs = sess.push(part);
        apply_events(evs, &mut committed, &mut partial, &mut last_partial);
        let push_ms = push_t.elapsed().as_secs_f64() * 1000.0;
        if push_ms > max_push_ms { max_push_ms = push_ms; }
        if push_ms > 80.0 { println!("  slow push {:.1} ms at {:.2}s", push_ms, (i + 1) as f64 * chunk as f64 / SAMPLE_RATE as f64); }
    }
    let evs = sess.finish();
    apply_events(evs, &mut committed, &mut partial, &mut last_partial);
    let total_ms = t1.elapsed().as_secs_f64() * 1000.0;
    let audio_s = audio.len() as f64 / SAMPLE_RATE as f64;
    println!("[done] wall={:.1}ms audio={:.2}s rtf={:.3} max_push_ms={:.1}", total_ms, audio_s, total_ms / 1000.0 / audio_s, max_push_ms);
    println!("[committed] {}", apply_output_layers(&committed, true, &hw, pure, mixed));
    println!("[last-partial] {}", apply_output_layers(&last_partial, true, &hw, pure, mixed));
    Ok(())
}

fn print_help() {
    println!("fa-en-dictation v{}", env!("CARGO_PKG_VERSION"));
    println!("usage:");
    println!("  dictate gui                      launch the Windows GUI (default)");
    println!("  dictate live                     live microphone dictation to clipboard");
    println!("  dictate file <wav> [--lang fa|fa_mixed|en] [--no-hotwords] [--boost N] [--no-text-layer]");
    println!("  dictate stream <wav> [fa|fa_mixed|en] [low|full] [boost]   (dev: time streaming Session preview)");
    println!("  dictate lang <wav>               run language identification");
    println!("  dictate bench                    measure load times, RSS, sample transcription");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let root = app_root();
    let _ = std::env::set_current_dir(&root);
    let dir = model_dir(&root);
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("gui");
    let result = match mode {
        "gui" => {
            gui::run(&dir, &root);
            Ok(())
        }
        "live" => run_live(&dir, &root),
        "file" => match args.get(2) {
            Some(p) => run_file(p, &dir, &root, &args[3..]),
            None => Err("استفاده: dictate file <path.wav>".into()),
        },
        "lang" => match args.get(2) {
            Some(p) => read_wav(p).and_then(|a| {
                let lid = load_lid(&dir)?;
                println!("{}", choose_lang(&lid, &a));
                Ok(())
            }),
            None => Err("استفاده: dictate lang <path.wav>".into()),
        },
        "stream" => match args.get(2) {
            Some(p) => {
                let lang = args.get(3).map(|s| s.as_str()).unwrap_or("en");
                let low_cpu = args.get(4).map(|s| s == "low").unwrap_or(true);
                let boost = args.get(5).and_then(|s| s.parse::<f32>().ok()).unwrap_or(HOTWORD_BOOST);
                run_stream_file(p, &dir, &root, lang, low_cpu, boost)
            }
            None => Err("استفاده: dictate stream <path.wav> [fa|fa_mixed|en] [low|full] [boost]".into()),
        },
        "bench" => run_bench(&dir, &root),
        "help" | "--help" | "-h" => { print_help(); Ok(()) }
        "version" | "--version" => { println!("fa-en-dictation {}", env!("CARGO_PKG_VERSION")); Ok(()) }
        _ => Err("استفاده: dictate [gui | live | file <wav> | lang <wav> | bench | help]".into()),
    };
    if let Err(e) = result {
        eprintln!("[خطا] {e}");
        std::process::exit(1);
    }
}
