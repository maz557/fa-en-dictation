# Changelog

## 0.2.1 (2026-12-31)

- **Mixed-mode technical glossary fix:** "Persian + inline English" now restores Persian-script technical loanwords from the curated dictionary back to canonical Latin (e.g. ویندوز → Windows, فست‌ای‌پی‌آی → FastAPI, گیت‌هاب → GitHub, ویژوال استودیو کد → Visual Studio Code), converts Persian/Arabic-Indic digits to ASCII, and keeps hotwords active (user hotword mappings apply first and can override built-ins). Ambiguous Persian homographs (راست/پول/بین/کش/نود/ورد/…) are excluded so ordinary prose is not corrupted. Pure Persian remains Latin-free; English-only is unchanged. Implemented in `src/mixed.rs` over the technical half of `translit.rs`; 6 new tests (32 total pass), version bumped to 0.2.1, release asset rebuilt.
- **Additional test/measurement update:** 32 unit tests total; CLI/GUI smokes and extracted-ZIP audit rerun; exe 2,170,368 bytes.

## 0.2.0 (2026-12-30)

- **Pure Persian is the default Persian language mode** (new "فارسی خالص" option): the fa model output is transliterated into Persian letters with a curated technical/brand dictionary plus a conservative fallback (`src/translit.rs`), e.g. Windows → ویندوز, Python → پایتون, FastAPI → فست‌ای‌پی‌آی; digits and punctuation are preserved and no Latin letters remain. Hotword bias and Latin canonicalization are intentionally disabled in this mode.
- **Four language choices:** Auto (default; TinyLID routes once per recording to pure Persian or English-only), Pure Persian (default Persian), Persian + inline English words (optional auxiliary mixed mode, old behavior with hotwords), English-only. Existing `lang=fa` settings map to `fa_pure`; mixed mode is saved as `lang=fa_mixed`. Live preview in Auto/Pure Persian uses pure-Persian transliteration; final batch pass stays authoritative.
- Native Win32 GUI kept; modules split into audio, config, hotwords, lid, inject, textproc, translit, gui.
- Hold-to-talk hotkey using RegisterHotKey + GetAsyncKeyState polling (no global keyboard hook).
- Recording indicator overlay, beep toggle, Esc cancel, focus-change guard before and during insertion.
- Insertion modes: clipboard paste with best-effort guarded restore, Unicode SendInput typing, clipboard-only. Declared pilot environment scope: Notepad, Word, Chrome (textarea/contenteditable), VS Code editor, Telegram message field; terminals/elevated windows out of scope. Manual matrix pending.
- Failure states and text recovery: transcript kept in panel + Copy button on any failure; no silent fallback, no global Undo.
- Lazy model loading: fa resident; en-fa lazily loaded; manual mode skips tinylid; mic stream ready before recording with 200 ms pre-roll; start blocked until ready.
- Auto mode status shows raw LID label and chosen language; Auto caveat documented (synthetic English screen misrouted 4/4 at p_en 0.31–0.58).
- Simple technical vocabulary: one term per line, optional "term | canonical", add-from-text box, auto-reload each recording; shared boost 1.3 (tinyasr upstream default; lowered from 2.0 after over-biasing was observed), and "Windows" removed from built-in defaults/example because the model already recognizes it without bias.
- Live preview while recording: streaming tinyasr Session appends partial words to the panel; final text still comes from the validated batch pass on release. Auto mode previews with the resident Persian model; final TinyLID routing is unchanged.
- Fix: bottom hint line clipped by the window frame; outer window size now computed with AdjustWindowRectEx from the 840x660 logical client layout, and the hint text shortened.
- Tray icon, single instance, settings example, Apache-2.0 LICENSE, third-party notices, README, guide, CHANGELOG, CI workflow, release script.
- Validation artifacts: 26 unit tests, CLI smoke, GUI startup/single-instance smoke, hotword bias screen (synthetic, including 1.3), LID triage screen (inconclusive), benchmark output, manual pilot checklist. Full human insertion matrix G3, demand/retention G0, positioning G4 and footprint G5 (third-party reproducibility) remain manual/pending per plan v4.1.
- Fix: version set to 0.2.0; en-fa.tzf required (no silent fallback to fa.tzf); build-release audits and ships plan/validation docs.
- Fix: a hotwords.txt entry now overrides a built-in default term with the same case-insensitive name (so canonical mappings such as `fastapi | FastAPI` work in normal use); example hotword list de-duplicated.

## 0.1.0 (initial baseline)

- Initial local Windows dictation prototype: Win32 GUI, clipboard output, fa/en-fa/TinyLID, hotwords.txt, Persian Word guide.
