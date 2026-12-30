//! Technical vocabulary: parsing, context-biasing terms, optional canonical display forms.
//!
//! Format is intentionally small: one term per line, optional "term | canonical".
//! Lines starting with # are comments. Old plain hotwords.txt files keep working.

use std::path::Path;

pub(crate) const DEFAULT_HOTWORDS: &[&str] = &[
    "Python", "OpenCode", "RUNE", "API", "GitHub", "Hugging Face", "JSON", "Rust",
    "tinyasr", "Shenava", "PostgreSQL", "Docker", "Windows", "clipboard", "Copilot",
    "FastAPI", "React", "TypeScript", "Git", "terminal", "localhost",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Hotword {
    pub term: String,
    pub canonical: Option<String>,
}

impl Hotword {
    pub(crate) fn bias_term(&self) -> &str {
        self.canonical.as_deref().unwrap_or(&self.term)
    }
}

pub(crate) fn parse_hotwords(text: &str) -> Vec<Hotword> {
    let mut out: Vec<Hotword> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split('|');
        let term = parts.next().unwrap_or("").trim();
        if term.is_empty() {
            continue;
        }
        let canonical = parts.next().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string);
        let key = term.to_lowercase();
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        out.push(Hotword { term: term.to_string(), canonical });
    }
    out
}

/// Merge file entries into loaded entries. A file entry overrides a built-in entry with the
/// same case-insensitive term, so `fastapi | FastAPI` works even though FastAPI is built in.
fn merge_hotwords(mut out: Vec<Hotword>, extra: Vec<Hotword>) -> Vec<Hotword> {
    for h in extra {
        let key = h.term.to_lowercase();
        if let Some(slot) = out.iter_mut().find(|x| x.term.to_lowercase() == key) {
            *slot = h;
        } else {
            out.push(h);
        }
    }
    out
}

pub(crate) fn load_hotwords(root: &Path) -> Vec<Hotword> {
    let out: Vec<Hotword> = if std::env::var_os("DICTATE_NO_DEFAULT_HOTWORDS").is_some() {
        Vec::new()
    } else {
        DEFAULT_HOTWORDS
            .iter()
            .map(|s| Hotword { term: s.to_string(), canonical: None })
            .collect()
    };
    let path = std::env::var_os("DICTATE_HOTWORDS_FILE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| root.join("hotwords.txt"));
    let extra = std::fs::read_to_string(path)
        .map(|text| parse_hotwords(&text))
        .unwrap_or_default();
    merge_hotwords(out, extra)
}

pub(crate) fn bias_terms(words: &[Hotword]) -> Vec<String> {
    words.iter().map(|h| h.bias_term().to_string()).collect()
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Replace case-insensitive whole-word occurrences of term with its canonical spelling.
pub(crate) fn canonicalize(text: &str, words: &[Hotword]) -> String {
    let mut cur = text.to_string();
    for h in words {
        let Some(canon) = h.canonical.as_deref() else { continue };
        if h.term.eq_ignore_ascii_case(canon) && h.term == canon {
            continue;
        }
        if h.term.is_ascii() {
            let lower = cur.to_ascii_lowercase();
            let needle = h.term.to_ascii_lowercase();
            let nb = needle.as_bytes();
            let mut out = String::with_capacity(cur.len());
            let mut i = 0usize;
            let bytes = lower.as_bytes();
            let mut last = 0usize;
            while i + nb.len() <= bytes.len() {
                if &bytes[i..i + nb.len()] == nb {
                    let before_ok = cur[..i].chars().next_back().map(|c| !is_word_char(c)).unwrap_or(true);
                    let after_idx = i + nb.len();
                    let after_ok = cur[after_idx..].chars().next().map(|c| !is_word_char(c)).unwrap_or(true);
                    if before_ok && after_ok {
                        out.push_str(&cur[last..i]);
                        out.push_str(canon);
                        last = after_idx;
                        i = after_idx;
                        continue;
                    }
                }
                i += 1;
            }
            out.push_str(&cur[last..]);
            cur = out;
        } else {
            cur = cur.replace(&h.term, canon);
        }
    }
    cur
}

/// Append a term to hotwords.txt if it is not already present. Returns true when added.
pub(crate) fn add_term(root: &Path, term: &str) -> Result<bool, String> {
    let term = term.trim();
    if term.is_empty() || term.contains(['\n', '\r', '|']) {
        return Err("واژه نامعتبر است".into());
    }
    let path = root.join("hotwords.txt");
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    if parse_hotwords(&existing).iter().any(|h| h.term.eq_ignore_ascii_case(term)) {
        return Ok(false);
    }
    let mut text = existing;
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(term);
    text.push('\n');
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_and_canonical_and_comments() {
        let h = parse_hotwords("# comment\nGitHub\nfastapi | FastAPI\n\nRust | Rust\n");
        assert_eq!(h.len(), 3);
        assert_eq!(h[0], Hotword { term: "GitHub".into(), canonical: None });
        assert_eq!(h[1], Hotword { term: "fastapi".into(), canonical: Some("FastAPI".into()) });
        assert_eq!(h[1].bias_term(), "FastAPI");
    }

    #[test]
    fn canonicalize_respects_word_boundaries() {
        let h = vec![
            Hotword { term: "api".into(), canonical: Some("API".into()) },
            Hotword { term: "fastapi".into(), canonical: Some("FastAPI".into()) },
        ];
        assert_eq!(canonicalize("this api and fastapi, apis", &h), "this API and FastAPI, apis");
        assert_eq!(canonicalize("apikey and api_key and api-key", &h), "apikey and api_key and API-key");
    }

    #[test]
    fn canonicalize_does_not_touch_persian_surroundings() {
        let h = vec![Hotword { term: "github".into(), canonical: Some("GitHub".into()) }];
        assert_eq!(canonicalize("این github را ببین", &h), "این GitHub را ببین");
    }

    #[test]
    fn add_term_is_idempotent() {
        let dir = std::env::temp_dir().join(format!("fa-en-hw-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(add_term(&dir, "Kubernetes").unwrap());
        assert!(!add_term(&dir, "kubernetes").unwrap());
        let text = std::fs::read_to_string(dir.join("hotwords.txt")).unwrap();
        assert_eq!(parse_hotwords(&text).len(), 1);
        assert!(add_term(&dir, "bad|line").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn file_canonical_overrides_builtin_same_term() {
        let defaults = vec![Hotword { term: "FastAPI".into(), canonical: None }];
        let file = parse_hotwords("fastapi | FASTAPI\n");
        let merged = merge_hotwords(defaults, file);
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].term, "fastapi");
        assert_eq!(merged[0].canonical.as_deref(), Some("FASTAPI"));
        // Within one file the first occurrence still wins.
        let parsed = parse_hotwords("api | API\nAPI\n");
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].canonical.as_deref(), Some("API"));
    }
}
