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

pub(crate) fn apply_output_layers(
    text: &str,
    enabled: bool,
    hotwords: &[crate::hotwords::Hotword],
    pure_persian: bool,
    mixed_persian: bool,
) -> String {
    let base = if enabled { normalize_persian(text) } else { text.to_string() };
    if pure_persian {
        crate::translit::transliterate_latin(&base)
    } else {
        let canon = crate::hotwords::canonicalize(&base, hotwords);
        if mixed_persian {
            crate::mixed::restore_technical_latin(&canon)
        } else {
            canon
        }
    }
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

    #[test]
    fn pure_persian_layer_transliterates_and_ignores_latin_canonical() {
        let hw = vec![crate::hotwords::Hotword { term: "windows".into(), canonical: Some("Windows".into()) }];
        assert_eq!(apply_output_layers("ویندوز Windows", true, &hw, true, false), "ویندوز ویندوز");
        assert_eq!(apply_output_layers("این windows است", true, &hw, false, false), "این Windows است");
    }

    #[test]
    fn mixed_persian_layer_restores_technical_latin_and_digits() {
        let hw = Vec::new();
        assert_eq!(
            apply_output_layers("ویندوز ۱۱ را چک کن", true, &hw, false, true),
            "Windows 11 را چک کن"
        );
        // Pure Persian must stay Latin-free even with the mixed layer configured.
        assert_eq!(
            apply_output_layers("ویندوز ۱۱", true, &hw, true, false),
            "ویندوز ۱۱"
        );
    }
}
