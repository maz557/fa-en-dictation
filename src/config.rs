//! Persistent user settings (settings.txt, plain key=value text).

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum LangMode {
    Auto,
    /// Persian-only: every Latin word is transliterated to Persian letters (default Persian).
    FaPure,
    /// Persian with inline English words kept in Latin script (optional mixed Persian mode).
    FaMixed,
    En,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum InsertMode {
    Paste,
    Typing,
    Clipboard,
}

#[derive(Clone, Debug)]
pub(crate) struct Settings {
    pub lang_mode: LangMode,
    pub device: String,
    /// Kept for backwards compatibility with older settings files.
    pub autocopy: bool,
    pub insertion: InsertMode,
    pub beep: bool,
    pub text_layer: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            // D26 (plan v4.2): fresh installs default to Pure Persian; Auto is experimental
            // until the human G1a routing test passes. Existing saved settings are preserved.
            lang_mode: LangMode::FaPure,
            device: String::new(),
            autocopy: false,
            insertion: InsertMode::Paste,
            beep: true,
            text_layer: true,
        }
    }
}

pub(crate) fn settings_path(root: &Path) -> PathBuf {
    root.join("settings.txt")
}

/// True when the app has no saved settings yet (fresh install / first run).
pub(crate) fn is_fresh_install(root: &Path) -> bool {
    !settings_path(root).exists()
}

pub(crate) fn parse_settings(text: &str) -> Settings {
    let mut s = Settings::default();
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            let v = v.trim();
            match k.trim() {
                "lang" => {
                    // "fa" was the only Persian mode in older builds; it now means the default
                    // Persian mode (pure). Mixed mode must be selected explicitly.
                    s.lang_mode = match v.to_ascii_lowercase().as_str() {
                        "fa" | "fa_pure" | "fa-pure" | "pure" => LangMode::FaPure,
                        "fa_mixed" | "fa-mixed" | "fa+en" | "fa_en" | "fa-en" | "mixed" => LangMode::FaMixed,
                        "en" => LangMode::En,
                        "auto" => LangMode::Auto,
                        _ => LangMode::FaPure,
                    };
                }
                "device" => s.device = v.to_string(),
                "autocopy" => s.autocopy = v != "0",
                "insert" => {
                    s.insertion = match v {
                        "typing" | "type" => InsertMode::Typing,
                        "clipboard" | "copy" => InsertMode::Clipboard,
                        _ => InsertMode::Paste,
                    };
                }
                "beep" => s.beep = v != "0",
                "text_layer" => s.text_layer = v != "0",
                _ => {}
            }
        }
    }
    s
}

pub(crate) fn load_settings(root: &Path) -> Settings {
    std::fs::read_to_string(settings_path(root))
        .map(|t| parse_settings(&t))
        .unwrap_or_default()
}

pub(crate) fn save_settings(root: &Path, s: &Settings) {
    let lang = match s.lang_mode {
        LangMode::Auto => "auto",
        LangMode::FaPure => "fa_pure",
        LangMode::FaMixed => "fa_mixed",
        LangMode::En => "en",
    };
    let insertion = match s.insertion {
        InsertMode::Paste => "paste",
        InsertMode::Typing => "typing",
        InsertMode::Clipboard => "clipboard",
    };
    let text = format!(
        "lang={lang}\ndevice={}\ninsert={insertion}\nbeep={}\ntext_layer={}\n",
        s.device.replace(['\r', '\n'], " "),
        if s.beep { 1 } else { 0 },
        if s.text_layer { 1 } else { 0 },
    );
    let _ = std::fs::write(settings_path(root), text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_legacy_and_new_keys() {
        let s = parse_settings("lang=en\ndevice=Micro\nautocopy=1\ninsert=typing\nbeep=0\ntext_layer=0\n");
        assert_eq!(s.lang_mode, LangMode::En);
        assert_eq!(s.device, "Micro");
        assert!(s.autocopy);
        assert_eq!(s.insertion, InsertMode::Typing);
        assert!(!s.beep);
        assert!(!s.text_layer);
    }

    #[test]
    fn legacy_fa_maps_to_pure_and_mixed_is_explicit() {
        assert_eq!(parse_settings("lang=fa\n").lang_mode, LangMode::FaPure);
        assert_eq!(parse_settings("lang=fa_pure\n").lang_mode, LangMode::FaPure);
        assert_eq!(parse_settings("lang=fa_mixed\n").lang_mode, LangMode::FaMixed);
        assert_eq!(parse_settings("lang=en\n").lang_mode, LangMode::En);
        assert_eq!(parse_settings("lang=auto\n").lang_mode, LangMode::Auto);
        assert_eq!(parse_settings("lang=unknown\n").lang_mode, LangMode::FaPure);
        assert_eq!(parse_settings("").lang_mode, LangMode::FaPure);
    }

    #[test]
    fn fresh_install_defaults_to_pure_and_exists_check_tracks_save() {
        assert_eq!(Settings::default().lang_mode, LangMode::FaPure);
        let dir = std::env::temp_dir().join(format!("fa-en-cfg-fresh-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(is_fresh_install(&dir));
        save_settings(&dir, &Settings::default());
        assert!(!is_fresh_install(&dir));
        assert_eq!(load_settings(&dir).lang_mode, LangMode::FaPure);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn roundtrip_save_load() {
        let dir = std::env::temp_dir().join(format!("fa-en-cfg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let s = Settings { lang_mode: LangMode::FaMixed, device: "Dev".into(), autocopy: false, insertion: InsertMode::Clipboard, beep: false, text_layer: true };
        save_settings(&dir, &s);
        let got = load_settings(&dir);
        assert_eq!(got.lang_mode, LangMode::FaMixed);
        assert_eq!(got.device, "Dev");
        assert_eq!(got.insertion, InsertMode::Clipboard);
        assert!(!got.beep);
        let s2 = Settings { lang_mode: LangMode::FaPure, ..s };
        save_settings(&dir, &s2);
        assert_eq!(load_settings(&dir).lang_mode, LangMode::FaPure);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
