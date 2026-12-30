//! Conservative Persian typography cleanup applied to committed output.

/// Normalize Arabic presentation variants to Persian letters and clean spacing.
/// ZWNJ (U+200C) is preserved; no spacing heuristics that could corrupt code identifiers.
pub(crate) fn normalize_persian(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut prev_space = false;
    for c in text.chars() {
        let c = match c {
            '\u{064A}' => '\u{06CC}', // Arabic yeh -> Persian yeh
            '\u{0643}' => '\u{06A9}', // Arabic kaf -> Persian keheh
            '\u{0640}' => continue,    // tatweel
            '\u{0660}'..='\u{0669}' => char::from_u32(c as u32 - 0x0660 + 0x06F0).unwrap(),
            _ => c,
        };
        if c == ' ' {
            if prev_space {
                continue;
            }
            prev_space = true;
        } else {
            prev_space = false;
        }
        out.push(c);
    }
    out.trim().to_string()
}

pub(crate) fn apply_output_layers(text: &str, enabled: bool, hotwords: &[crate::hotwords::Hotword]) -> String {
    let base = if enabled { normalize_persian(text) } else { text.to_string() };
    crate::hotwords::canonicalize(&base, hotwords)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_arabic_letters_and_keeps_zwnj() {
        assert_eq!(normalize_persian("كتاب يكي‌ست  "), "کتاب یکی‌ست");
        assert_eq!(normalize_persian("a  b"), "a b");
    }

    #[test]
    fn converts_arabic_digits_to_persian() {
        assert_eq!(normalize_persian("سال ١٤٠٤"), "سال ۱۴۰۴");
        assert_eq!(normalize_persian("port 8080"), "port 8080");
    }
}
