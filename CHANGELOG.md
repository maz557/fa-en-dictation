# Changelog

## 0.2.3 (2026-12-31)

- **Offline-first positioning emphasis:** README (Persian/English) and the GitHub About description/topics explicitly lead with **100% offline/local execution, bundled TinyASR models, no internet, no account, no cloud API, no telemetry, no data leaving the PC** as a core advantage, in addition to the pure/mixed technical differentiation.
- **Optional per-user installer (Inno Setup):** `fa-en-dictation-v0.2.3-win-x64-setup.exe` installs under `%LOCALAPPDATA%\Programs\fa-en-dictation` with no admin rights (PrivilegesRequired=lowest), Start Menu shortcut, optional desktop shortcut, optional "Start when I sign in" task writing `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\FaEnDictation`, optional launch after install, and uninstaller that removes the Run value. Installer source in `installer\fa-en-dictation.iss`, build script `scripts\build-installer.ps1`; excludes personal `settings.txt` and refuses to build if stage contains it. Portable ZIP remains primary.
- **In-app optional autostart:** new checkbox «اجرای خودکار با ویندوز» in the main window toggles the same HKCU Run value via `src/autostart.rs` (native advapi32, no admin, no service/task); initial state read from registry; errors revert checkbox and show notice.
- **README visuals:** real v0.2.3 UI screenshots added at the top (`docs/assets/first-run.png`, `docs/assets/main-window.png`); no fake demo GIFs — real-mic GIF remains a human pilot task. Plan v4.2 updated with D31 and Appendix C (public-repo advisor scorecard response: 65/100 rank 7/9, surface-only limitation, actions).
- **Tests/verification:** 35 unit tests pass (new autostart command-line test); CLI/GUI smokes pass; installer silent-install test → installed app smoke/GUI; extracted ZIP audit; first-run dialog and autostart checkbox tested. Exe bytes and installer/ZIP hashes updated on release.

## 0.2.2 (2026-12-31)

- **D26 Auto-default safety fix (plan v4.2):** fresh installs now default to **Pure Persian** and show a first-run mode chooser with one example output per mode (Pure: «ویندوز ۱۱ را چک کن», Mixed: «Windows 11 را چک کن», English: "Check Windows 11."); Auto is labelled experimental until the human routing test G1a passes. Existing saved settings (including `lang=auto`, `fa_pure`, `fa_mixed`, `en`) are preserved and bypass the dialog. Closing the first-run dialog saves Pure Persian. `Settings::default()` and unknown/missing settings now fall back to `fa_pure`; `settings.example.txt` updated.
- **Tests/verification:** 34 unit tests pass (new config fresh-install default test and first-run choice mapping test); CLI smoke and GUI smoke pass; fresh-install flow verified to write `lang=fa_pure` (and choosing Mixed writes `lang=fa_mixed`); existing-settings flow verified unchanged (`gui_first_run_clicked=false`); `scripts/gui-smoke.ps1` now clicks the first-run Continue button (control ID 305) when present. Exe 2,177,024 bytes; portable ZIP rebuilt.
- **Docs:** plan v4.2 alignment, README/guide first-run and Auto-experimental wording, validation/pilot-matrix status updated (G1a human test still NOT RUN).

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
- Validation artifacts: 26 unit tests, CLI smoke, GUI startup/single-instance smoke, hotword bias screen (synthetic, including 1.3), LID triage screen (inconclusive), benchmark output, manual pilot checklist. Full human insertion matrix G3, demand/retention G0, positioning G4 and footprint G5 (third-party reproducibility) remain manual/pending per plan v4.2.
- Fix: version set to 0.2.0; en-fa.tzf required (no silent fallback to fa.tzf); build-release audits and ships plan/validation docs.
- Fix: a hotwords.txt entry now overrides a built-in default term with the same case-insensitive name (so canonical mappings such as `fastapi | FastAPI` work in normal use); example hotword list de-duplicated.

## 0.1.0 (initial baseline)

- Initial local Windows dictation prototype: Win32 GUI, clipboard output, fa/en-fa/TinyLID, hotwords.txt, Persian Word guide.
