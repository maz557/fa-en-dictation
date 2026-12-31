# v0.2.0 manual insertion & recovery pilot matrix

Status: **NOT RUN in this build environment** (no automated microphone loopback / human dictation session).
All rows below are pending a human desktop test on a clean Windows machine. Do not mark G3 as passed until this matrix is completed. Gate names follow plan v4.2: G0 demand/retention (segmented Pure vs Mixed), G1a shipped-Auto human routing safety (mandatory), G1b per-utterance routing/fusion experiment, G3 insertion, G4 positioning, G5 footprint honesty (old docs: G4 demand → G0; G5 positioning → G4; old G1 → G1b).

## Rules

- Test in this order: Notepad (baseline) → Word (selection/AutoCorrect) → Chrome `textarea` → Chrome `contenteditable` → VS Code editor → Telegram message field.
- Terminals and elevated windows are out of scope; verify only that no automatic insertion happens there and clipboard-only + manual paste works.
- Log per app and per insertion method (Paste / Unicode typing / Clipboard-only): attempts, passes, failures.
- **Pre-registered sampling targets (plan v4.2 §9.3):** Paste 60 attempts total (10 per declared destination), Unicode typing 15 attempts total (sampled across destinations), Clipboard-only 5 attempts total. Report numerator/denominator per surface and method; do not average away a blocking error.
- Check stored **logical character order** (select-all + copy into a plain editor; do not judge only by visual RTL rendering).
- Blocking error = insertion into wrong destination, damage to prior text, or clipboard loss that is not disclosed/recoverable. One blocking error fails the gate.
- Never include personal audio/transcripts in the public repo; use synthetic or consented text.

## Cases (per destination × method)

| # | Case | Input example | Expected | Result | Notes / evidence |
|---|---|---|---|---|---|
| 1 | Persian plain | سلام، این یک آزمایش است. | Exact logical text, no lost chars | NOT RUN | |
| 2 | ZWNJ / half-space | می‌خواهم برنامه‌نویسی کنم | ZWNJ preserved (`می‌خواهم`, `برنامه‌نویسی`) | NOT RUN | |
| 3 | Persian + snake_case | فایل `config_loader.py` را باز کن | Identifier unchanged, logical order correct | NOT RUN | |
| 4 | Digits | نسخه ۲.۰.۱ روی پورت 8080 | Persian/ASCII digits preserved | NOT RUN | |
| 5 | Parentheses / mixed punctuation | تابع `parse_input()` را صدا بزن (فوری) | Parentheses and mixed direction intact | NOT RUN | |
| 6 | Selected-text replacement | Select "OLD" then dictate | Selection replaced, no leftover/duplicate text | NOT RUN | |
| 7 | Long mixed sentence | > 25 words, Persian + English terms | Complete, no truncation, acceptable latency | NOT RUN | |
| 8 | Word AutoCorrect / smart quotes | mixed text with `'` or `--` | Record actual app modifications; no hidden damage | NOT RUN | |
| 9 | Focus change guard | Start recording, switch app before completion | No insertion; text retained in panel; notice shown | NOT RUN | |
| 10 | Esc cancel while recording | Press Esc before release | No insertion; previous panel text retained | NOT RUN | |
| 11 | Esc cancel before insertion completes | Press Esc during processing | No insertion; new text retained in panel | NOT RUN | |
| 12 | Insertion failure recovery | Lock clipboard or block target | Explicit failure notice; text in panel; Copy button works | NOT RUN | |
| 13 | Clipboard guard | Put fresh marker on clipboard before restore window passes | New marker not overwritten by restore | NOT RUN | |
| 14 | Clipboard rich content | Copy image/file, then Paste mode | Document whether non-text formats are lost (known limitation) | NOT RUN | |
| 15 | Hotword add + reload | Add term in panel, record sentence containing it | hotwords.txt updated; new term biased next recording | NOT RUN | |
| 16 | Manual language modes | Auto / fa / en on same sentences | Manual modes skip TinyLID and use expected model | NOT RUN | |
| 17 | Tray + single instance | Close window; relaunch exe; tray exit | Hides to tray; second launch focuses first; tray exit quits | PARTIAL: scripted startup/single-instance smoke only, tray menu manual | |
| 18 | Clipboard-only mode | Record in any app | Text copied only; no keystrokes sent; manual Ctrl+V works | NOT RUN | |

## Scripted checks for v0.2.3 (not a substitute for human G3)

- First-run mode chooser on fresh install (no settings.txt): PASS via GUI smoke — dialog auto-clicked, `settings.txt` written with `lang=fa_pure`; choosing Mixed radio writes `lang=fa_mixed`; existing settings skip dialog and remain byte-identical.
- Autostart toggle in main window: PASS via scripted click (HKCU Run `FaEnDictation` added then removed).
- Per-user Inno Setup installer: silent install with optional autostart task, installed-app CLI/GUI smoke and uninstaller registry cleanup verified; installer excludes `settings.txt`; see VALIDATION_RESULTS §7.
- Human G3/G1a/G0/G4 remain NOT RUN.

## Summary table (fill after pilot)

| Destination | Paste attempts/pass (target 10) | Typing attempts/pass (15 total sampled) | Clipboard-only (5 total) | Blocking errors | Decision |
|---|---:|---:|---:|---:|---|
| Notepad | 0/0 | 0/0 | — | — | pending |
| Word | 0/0 | 0/0 | — | — | pending |
| Chrome textarea | 0/0 | 0/0 | — | — | pending |
| Chrome contenteditable | 0/0 | 0/0 | — | — | pending |
| VS Code editor | 0/0 | 0/0 | — | — | pending |
| Telegram message field | 0/0 | 0/0 | — | — | pending |
| **Total** | **0/60** | **0/15** | **0/5** | — | **pending** |

## G0 / G4 / G5 status

- **G1a (shipped-Auto human routing safety, ≥3 speakers, per-category counts, pre-registered misroute ceiling): NOT RUN.** Auto remains experimental (D26); v0.2.2 shipped fresh-install default Pure Persian + first-run mode choice (existing settings preserved), but the human routing test still has to be executed.
- G0 (demand & retention, 8–10 interviews + 5-user pilot with week-two unprompted return, segmented Pure vs Mixed): **NOT RUN**.
- G4 (positioning/message test): **NOT RUN**.
- G5 (footprint honesty / third-party reproducible benchmark): **LOCAL ONLY** — local bench recorded; published `scripts/bench.ps1` and third-party rerun pending.
- G6/G7/G8 (project vocabulary / identifier grammar / correction flywheel): **NOT STARTED** — v0.3 scope after timeboxed spikes.
- Pilot exit criteria (ZIP-to-first-insertion, ≥3/5 would reuse, etc.): **NOT RUN**.
