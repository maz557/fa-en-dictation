//! Language identification wrapper and routing policy.
//!
//! Production baseline keeps the existing once-per-session Auto mode (threshold 0.65).
//! The per-utterance routing policy below is implemented and unit-tested but not enabled
//! in the UI: the validation sprint outcome is "inconclusive" with the available samples.

use crate::SAMPLE_RATE;

pub(crate) const BASELINE_EN_THRESHOLD: f32 = 0.65;
#[allow(dead_code)] // gated policy, kept for the Phase 2B experiment; not wired into the UI
pub(crate) const ROUTING_EN_THRESHOLD: f32 = 0.75;

/// Returns (language code, human-readable label) for a block of audio.
pub(crate) fn detect_lang(lid: &tinyasr::lid::Model, audio: &[f32]) -> (String, String) {
    detect_lang_with_threshold(lid, audio, BASELINE_EN_THRESHOLD)
}

pub(crate) fn detect_lang_with_threshold(lid: &tinyasr::lid::Model, audio: &[f32], threshold: f32) -> (String, String) {
    let slice = &audio[..audio.len().min(30 * SAMPLE_RATE as usize)];
    match lid.detect(slice, &["fa", "en"]) {
        Some((lang, p)) if lang == "en" && p >= threshold => {
            ("en".into(), format!("en ({:.0}%)", p * 100.0))
        }
        Some((lang, p)) => ("fa".into(), format!("{} ({:.0}%)", lang, p * 100.0)),
        None => ("fa".into(), "نامشخص".into()),
    }
}

/// Gated per-utterance rule: route to the English model only at high confidence.
#[allow(dead_code)]
pub(crate) fn route_language(p_en: Option<f32>) -> &'static str {
    match p_en {
        Some(p) if p >= ROUTING_EN_THRESHOLD => "en",
        _ => "fa",
    }
}

/// Sticky routing prior: requires two consecutive high-confidence English signals to switch
/// to English, and returns to Persian on any non-English signal.
#[allow(dead_code)]
pub(crate) struct StickyRouter {
    pub lang: &'static str,
    pub streak_en: u8,
}

#[allow(dead_code)]
impl StickyRouter {
    pub(crate) fn new() -> Self {
        Self { lang: "fa", streak_en: 0 }
    }

    pub(crate) fn update(&mut self, p_en: Option<f32>) -> &'static str {
        match p_en {
            Some(p) if p >= ROUTING_EN_THRESHOLD => {
                self.streak_en = self.streak_en.saturating_add(1);
                if self.streak_en >= 2 {
                    self.lang = "en";
                }
            }
            _ => {
                self.streak_en = 0;
                self.lang = "fa";
            }
        }
        self.lang
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routing_defaults_to_persian() {
        assert_eq!(route_language(None), "fa");
        assert_eq!(route_language(Some(0.1)), "fa");
        assert_eq!(route_language(Some(0.74)), "fa");
        assert_eq!(route_language(Some(0.75)), "en");
        assert_eq!(route_language(Some(0.99)), "en");
    }

    #[test]
    fn sticky_requires_two_signals_and_falls_back() {
        let mut r = StickyRouter::new();
        assert_eq!(r.update(Some(0.9)), "fa");
        assert_eq!(r.update(Some(0.9)), "en");
        assert_eq!(r.update(Some(0.9)), "en");
        assert_eq!(r.update(Some(0.2)), "fa");
    }
}
