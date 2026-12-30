# Changelog

## 0.2.0 (2026-12-30)

- Native Win32 GUI kept; modules split into audio, config, hotwords, lid, inject, textproc, gui.
- Hold-to-talk hotkey using RegisterHotKey + GetAsyncKeyState polling (no global keyboard hook).
- Recording indicator overlay, beep toggle, Esc cancel, focus-change guard before and during insertion.
- Insertion modes: clipboard paste with best-effort guarded restore, Unicode SendInput typing, clipboard-only. Declared pilot environment scope: Notepad, Word, Chrome (textarea/contenteditable), VS Code editor, Telegram message field; terminals/elevated windows out of scope. Manual matrix pending.
- Failure states and text recovery: transcript kept in panel + Copy button on any failure; no silent fallback, no global Undo.
- Lazy model loading: fa resident; en-fa lazily loaded; manual mode skips tinylid; mic stream ready before recording with 200 ms pre-roll; start blocked until ready.
- Auto mode status shows raw LID label and chosen language; Auto caveat documented (synthetic English screen misrouted 4/4 at p_en 0.31–0.58).
- Simple technical vocabulary: one term per line, optional "term | canonical", add-from-text box, auto-reload each recording; shared boost 2.0.
- Tray icon, single instance, settings example, Apache-2.0 LICENSE, third-party notices, README, guide, CHANGELOG, CI workflow, release script.
- Validation artifacts: 18 unit tests, CLI smoke, GUI startup/single-instance smoke, hotword bias screen (synthetic), LID triage screen (inconclusive), benchmark output, manual pilot checklist. Full human insertion matrix G3 and interviews G4/G5 remain manual/pending.
- Fix: version set to 0.2.0; en-fa.tzf required (no silent fallback to fa.tzf); build-release audits and ships plan/validation docs.
- Fix: a hotwords.txt entry now overrides a built-in default term with the same case-insensitive name (so canonical mappings such as `fastapi | FastAPI` work in normal use); example hotword list de-duplicated.

## 0.1.0 (initial baseline)

- Initial local Windows dictation prototype: Win32 GUI, clipboard output, fa/en-fa/TinyLID, hotwords.txt, Persian Word guide.
