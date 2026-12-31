//! Mixed Persian + English output layer.
//!
//! The fa model sometimes writes English technical loanwords in Persian letters (for example
//! "ویندوز" or "ایل ون"). In the optional mixed mode we restore known technical terms from the
//! curated dictionary in `translit.rs` to canonical Latin, and convert Persian/Arabic-Indic
//! digits to ASCII. This layer is never used by Pure Persian mode (which must stay Latin-free)
//! and is not used in English-only mode.

use std::sync::OnceLock;

/// English keys whose Persian transliteration is an ordinary Persian word or too ambiguous to
/// rewrite safely in mixed prose (e.g. راست = Rust / right, پول = pull / money, بین = bin / between,
/// کن = can / do). These stay untouched; explicit hotwords can still override them if the user wants.
const EXCLUDED_KEYS: &[&str] = &[
    "window", "word", "edge", "opera", "mac", "bash", "ram", "phone", "rune", "node", "rust",
    "py", "pull", "push", "cache", "bin", "files",
];

/// Extra mixed-only aliases/variants. The phonetic Persian spelling of "eleven" observed from the
/// model is not one word; keep the variants here and avoid touching ordinary Persian number words.
const EXTRA: &[(&str, &str)] = &[
    ("ایل ون", "11"),
    ("ایلون", "11"),
    ("الون", "11"),
];

/// Canonical Latin spellings (brands/acronyms); keys not listed keep their lowercase dictionary key.
const CANONICAL: &[(&str, &str)] = &[
    ("windows", "Windows"),
    ("microsoft", "Microsoft"),
    ("surface", "Surface"),
    ("notepad", "Notepad"),
    ("excel", "Excel"),
    ("powerpoint", "PowerPoint"),
    ("outlook", "Outlook"),
    ("chrome", "Chrome"),
    ("firefox", "Firefox"),
    ("linux", "Linux"),
    ("ubuntu", "Ubuntu"),
    ("fedora", "Fedora"),
    ("debian", "Debian"),
    ("android", "Android"),
    ("iphone", "iPhone"),
    ("ipad", "iPad"),
    ("macos", "macOS"),
    ("ios", "iOS"),
    ("powershell", "PowerShell"),
    ("bluetooth", "Bluetooth"),
    ("wifi", "Wi-Fi"),
    ("usb", "USB"),
    ("hdmi", "HDMI"),
    ("cpu", "CPU"),
    ("gpu", "GPU"),
    ("ssd", "SSD"),
    ("hdd", "HDD"),
    ("google", "Google"),
    ("youtube", "YouTube"),
    ("gmail", "Gmail"),
    ("instagram", "Instagram"),
    ("telegram", "Telegram"),
    ("whatsapp", "WhatsApp"),
    ("facebook", "Facebook"),
    ("twitter", "Twitter"),
    ("chatgpt", "ChatGPT"),
    ("openai", "OpenAI"),
    ("claude", "Claude"),
    ("gemini", "Gemini"),
    ("copilot", "Copilot"),
    ("opencode", "OpenCode"),
    ("ollama", "Ollama"),
    ("shenava", "Shenava"),
    ("github", "GitHub"),
    ("gitlab", "GitLab"),
    ("git", "Git"),
    ("docker", "Docker"),
    ("kubernetes", "Kubernetes"),
    ("postgresql", "PostgreSQL"),
    ("mysql", "MySQL"),
    ("sqlite", "SQLite"),
    ("mongodb", "MongoDB"),
    ("redis", "Redis"),
    ("apache", "Apache"),
    ("python", "Python"),
    ("java", "Java"),
    ("javascript", "JavaScript"),
    ("typescript", "TypeScript"),
    ("nodejs", "Node.js"),
    ("yarn", "Yarn"),
    ("react", "React"),
    ("angular", "Angular"),
    ("vue", "Vue"),
    ("cargo", "Cargo"),
    ("golang", "Go"),
    ("fastapi", "FastAPI"),
    ("api", "API"),
    ("json", "JSON"),
    ("yaml", "YAML"),
    ("xml", "XML"),
    ("html", "HTML"),
    ("css", "CSS"),
    ("http", "HTTP"),
    ("https", "HTTPS"),
    ("ssh", "SSH"),
    ("tcp", "TCP"),
    ("udp", "UDP"),
    ("dns", "DNS"),
    ("vpn", "VPN"),
    ("ip", "IP"),
    ("url", "URL"),
    ("uri", "URI"),
    ("ui", "UI"),
    ("ux", "UX"),
    ("cli", "CLI"),
    ("gui", "GUI"),
    ("ide", "IDE"),
    ("ai", "AI"),
    ("ml", "ML"),
    ("gpt", "GPT"),
    ("js", "JS"),
    ("ts", "TS"),
    ("sql", "SQL"),
    ("vs", "VS"),
    ("visual", "Visual"),
    ("studio", "Studio"),
    ("hugging", "Hugging"),
];

const PHRASE_CANONICAL: &[(&str, &str)] = &[
    ("visual studio code", "Visual Studio Code"),
    ("windows terminal", "Windows Terminal"),
    ("microsoft edge", "Microsoft Edge"),
    ("microsoft word", "Microsoft Word"),
    ("command prompt", "Command Prompt"),
    ("google chrome", "Google Chrome"),
    ("control panel", "Control Panel"),
    ("file explorer", "File Explorer"),
    ("task manager", "Task Manager"),
    ("recycle bin", "Recycle Bin"),
    ("visual studio", "Visual Studio"),
    ("hugging face", "Hugging Face"),
    ("lm studio", "LM Studio"),
    ("vs code", "VS Code"),
    ("fast api", "FastAPI"),
    ("postgres sql", "PostgreSQL"),
    ("postgre sql", "PostgreSQL"),
    ("c plus plus", "C++"),
    ("c sharp", "C#"),
    ("git hub", "GitHub"),
    ("open code", "OpenCode"),
    ("type script", "TypeScript"),
    ("java script", "JavaScript"),
    ("power shell", "PowerShell"),
    ("chat gpt", "ChatGPT"),
    ("open ai", "OpenAI"),
    ("you tube", "YouTube"),
    ("whats app", "WhatsApp"),
    ("wi fi", "Wi-Fi"),
    ("e mail", "email"),
];

fn canonical(key: &'static str) -> &'static str {
    CANONICAL
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, c)| *c)
        .unwrap_or(key)
}

fn canonical_phrase(key: &'static str) -> &'static str {
    PHRASE_CANONICAL
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, c)| *c)
        .unwrap_or(key)
}

fn normalize_key(s: &str) -> Vec<char> {
    s.chars().filter(|c| *c != '\u{200C}').collect()
}

fn entries() -> &'static [(Vec<char>, &'static str)] {
    static ENTRIES: OnceLock<Vec<(Vec<char>, &'static str)>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let mut out: Vec<(Vec<char>, &'static str)> = Vec::new();
        let mut seen: Vec<Vec<char>> = Vec::new();
        let (words, phrases) = crate::translit::technical_vocab();
        for (en, fa) in phrases {
            let key = normalize_key(fa);
            if key.is_empty() || seen.contains(&key) {
                continue;
            }
            seen.push(key.clone());
            out.push((key, canonical_phrase(en)));
        }
        for (en, fa) in words {
            if EXCLUDED_KEYS.contains(en) {
                continue;
            }
            let key = normalize_key(fa);
            if key.is_empty() || seen.contains(&key) {
                continue;
            }
            seen.push(key.clone());
            out.push((key, canonical(en)));
        }
        for (fa, latin) in EXTRA {
            let key = normalize_key(fa);
            if key.is_empty() || seen.contains(&key) {
                continue;
            }
            seen.push(key.clone());
            out.push((key, *latin));
        }
        // Longest keys first so multi-word phrases win over their component words.
        out.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
        out
    })
}

fn is_word_char(c: char) -> bool {
    c.is_alphabetic() || c == '\u{200C}'
}

fn normalize_char(c: char) -> char {
    match c {
        '\u{064A}' => '\u{06CC}', // Arabic yeh -> Persian yeh
        '\u{0643}' => '\u{06A9}', // Arabic kaf -> Persian keheh
        _ => c,
    }
}

/// Match `key` starting at `start` in `chars`, ignoring ZWNJ in the text. Returns the exclusive
/// end index in `chars` on success.
fn match_at(chars: &[char], start: usize, key: &[char]) -> Option<usize> {
    let mut j = start;
    let mut k = 0usize;
    while k < key.len() {
        while j < chars.len() && chars[j] == '\u{200C}' {
            j += 1;
        }
        if j >= chars.len() || normalize_char(chars[j]) != key[k] {
            return None;
        }
        j += 1;
        k += 1;
    }
    Some(j)
}

fn replace_key(text: &str, key: &[char], replacement: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + replacement.len());
    let mut i = 0usize;
    while i < chars.len() {
        let before_ok = i == 0 || !is_word_char(chars[i - 1]);
        if before_ok {
            if let Some(end) = match_at(&chars, i, key) {
                let after_ok = end >= chars.len() || !is_word_char(chars[end]);
                if after_ok {
                    out.push_str(replacement);
                    i = end;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn ascii_digits(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\u{06F0}'..='\u{06F9}' => char::from_u32(c as u32 - 0x06F0 + '0' as u32).unwrap(),
            '\u{0660}'..='\u{0669}' => char::from_u32(c as u32 - 0x0660 + '0' as u32).unwrap(),
            _ => c,
        })
        .collect()
}

/// Restore known Persian-script technical terms to canonical Latin and convert Persian/Arabic-Indic
/// digits to ASCII. Intended for Mixed Persian+English output only.
pub(crate) fn restore_technical_latin(text: &str) -> String {
    let mut cur = ascii_digits(text);
    for (key, latin) in entries() {
        cur = replace_key(&cur, key, latin);
    }
    cur
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_windows_and_eleven_in_user_example() {
        assert_eq!(
            restore_technical_latin("ویندوز ۱۱ را چک کن"),
            "Windows 11 را چک کن"
        );
        assert_eq!(
            restore_technical_latin("ویندوز ایل ون را چک کن."),
            "Windows 11 را چک کن."
        );
        assert_eq!(
            restore_technical_latin("ویندوز ایلون را چک کن"),
            "Windows 11 را چک کن"
        );
    }

    #[test]
    fn restores_technical_terms_phrases_and_zwnj_variants() {
        assert_eq!(
            restore_technical_latin("فست‌ای‌پی‌آی و گیت‌هاب و وای‌فای"),
            "FastAPI و GitHub و Wi-Fi"
        );
        assert_eq!(
            restore_technical_latin("ویژوال استودیو کد را باز کن"),
            "Visual Studio Code را باز کن"
        );
        assert_eq!(
            restore_technical_latin("مایکروسافت ورد و ویندوز ترمینال"),
            "Microsoft Word و Windows Terminal"
        );
        assert_eq!(
            restore_technical_latin("پایتون، داکر، پستگرس‌کیوال، جیسون و ای‌پی‌آی"),
            "Python، Docker، PostgreSQL، JSON و API"
        );
        assert_eq!(
            restore_technical_latin("این ١٤٠٤ و ۱۴۰۴ است"),
            "این 1404 و 1404 است"
        );
    }

    #[test]
    fn does_not_touch_ambiguous_persian_homographs_or_latin() {
        let prose = "این راست است؛ پول را بین دو نفر پوش کن و کش را باز کن، ورد و نود هم بمانند.";
        assert_eq!(restore_technical_latin(prose), prose);
        assert_eq!(restore_technical_latin("Windows 11 API"), "Windows 11 API");
        // Words outside the technical dictionary stay Persian.
        assert_eq!(
            restore_technical_latin("ویندوز را چک کن"),
            "Windows را چک کن"
        );
    }

    #[test]
    fn hotword_mapping_can_override_builtin_mixed_glossary() {
        let hw = vec![crate::hotwords::Hotword {
            term: "ویندوز".into(),
            canonical: Some("Win".into()),
        }];
        assert_eq!(
            crate::textproc::apply_output_layers("ویندوز ۱۱", true, &hw, false, true),
            "Win 11"
        );
    }
}
