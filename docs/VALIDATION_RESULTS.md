# Validation results — v0.2.3 (v0.2.0 baseline 2026-12-30; mixed-mode fix v0.2.1; D26 Auto-default fix v0.2.2; per-user installer + autostart + screenshots v0.2.3, 2026-12-31)

This report records **what was actually executed** in the build environment, with raw numbers and limitations. Gate names follow development plan v4.2: G0 demand/retention (segmented Pure vs Mixed), **G1a shipped-Auto human routing safety (mandatory, not yet run)**, **G1b per-utterance routing/fusion experiment (formerly G1)**, G2 bias mechanism, G3 insertion, G4 positioning, G5 footprint honesty, G6 project vocabulary, G7 identifier grammar, G8 flywheel (earlier docs called demand G4 and positioning G5; mapping: old G4 → G0, old G5 → G4; old G1 → G1b). It deliberately separates automated checks from pending human/pilot validation. Machine-readable outputs: [hotwords_bias_results.tsv](validation/hotwords_bias_results.tsv), [lid_triage_results.tsv](validation/lid_triage_results.tsv), [bench_output.txt](validation/bench_output.txt), and the manual checklist [PILOT_MATRIX.md](validation/PILOT_MATRIX.md).

## 1. Environment

| Item | Value |
|---|---|
| OS | Windows 11 Pro 10.0.26300 (build 26300) |
| CPU | 11th Gen Intel Core i7-1185G7 @ 3.00 GHz (4 cores / 8 threads) |
| RAM | 15.8 GB |
| Toolchain | rustc 1.90.0 (1159e78c4 2025-09-14), cargo 1.90.0, PowerShell 7.6.11 |
| Build | `cargo build --release`, version 0.2.0 |

## 2. Status summary

| Area | Status | Evidence |
|---|---|---|
| Unit tests | **PASS** | 35 passed, 0 failed (`cargo test --release`) |
| Headless CLI smoke | **PASS** | `scripts/smoke-test.ps1` → `SMOKE_OK` |
| GUI startup / ready / single-instance smoke | **PASS** | v0.2.2 fresh-install run 1.42 s to window / 2.24 s to ready with first-run dialog click; existing-settings run 1.02 s / 1.49 s; second instance exited 0, first stayed alive; earlier v0.2.1 runs 1.61–1.84 s ready |
| Hotword bias (screening) | **POSITIVE SIGNAL — formal G2 not completed** | 4 synthetic English fixtures, 46 reference words; see §5 |
| Per-user installer & autostart (v0.2.3) | **PASS (scripted)** | Silent install with optional autostart task, installed-app smoke/GUI, registry cleanup on uninstall and in-app toggle verified; see §7; unsigned binary/installer SmartScreen caveat remains |
| Auto-mode safety (G1a) | **HUMAN TEST NOT RUN; D26 fix shipped in v0.2.2** | Shipped Auto synthetic screen misrouted 4/4 English fixtures to Persian; v0.2.2 fresh installs default to Pure Persian with first-run mode chooser, Auto labelled experimental, existing settings preserved; human G1a routing test still pending; see §6 |
| LID triage / X1 (G1b) | **INCONCLUSIVE / not passed** | Only 3 local utterances + 4 synthetic TTS utterances; full protocol 24–30 human utterances not met; see §6 |
| Insertion matrix (G3) | **NOT RUN** | Requires human desktop test; checklist in `PILOT_MATRIX.md` |
| Demand/retention (G0) / positioning (G4) | **NOT RUN** | No interviews or message test executed (old labels: G4 demand, G5 positioning) |
| Footprint honesty (G5) | **LOCAL ONLY** | Local bench recorded; third-party reproducibility/README benchmark script pending |
| Innovation gates (G6 project vocabulary / G7 grammar / G8 flywheel) | **NOT STARTED** | Planned in v0.3.0 (A1 dual-script + A3 minimum) and v0.3.1 (A2 grammar) after timeboxed spikes (plan v4.2 §7/§9) |
| Clean portable extraction | **PASS** | Final ZIP extracted to a fresh temp dir; version/smoke/GUI checks from extracted directory and archive audit passed (§8) |

## 3. Build artifacts and provenance

- Release executable: **2,183,168 bytes** (~2.18 MB decimal / 2.08 MiB), single native exe, no runtime.
- Model bundle (5 files, not committed to git): **82,189,879 bytes** (~82.2 MB decimal / 78.4 MiB).
- Upstream license check (2026-12-30): tinyasr GitHub README and Hugging Face model card state Apache-2.0 **including model files**; upstream changed GPL-3.0-or-later → Apache-2.0 on 2026-12-29 (commit `ded454fb883c967cbb970a866170ada4b7f85fc9`). See `THIRD_PARTY_NOTICES.md`.
- Provenance limitation: the original model download did not pin an upstream commit/tag, and local files are uncompressed while upstream publishes gzip. Local SHA-256 hashes in `THIRD_PARTY_NOTICES.md` identify the exact shipped files.

## 4. Tests and smoke checks

```powershell
cargo test --release
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/smoke-test.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/gui-smoke.ps1
```

Unit tests (35): audio WAV read/reject/resampling (4: `wav_reader_reads_pcm16`, `wav_reader_rejects_garbage`, `resampler_16k_is_passthrough_length`, `resampler_48k_to_16k_about_third`); config legacy parse + save/load roundtrip + legacy `fa`→pure vs explicit `fa_mixed` mapping + fresh-install default Pure Persian / settings-exists check (4); hotword parse, boundary canonicalization ×2, idempotent add, file-entry override of a built-in term (5); Windows `INPUT` layout + clipboard roundtrip (2); LID default/threshold routing + sticky two-signal rule (2); Persian normalization/ZWNJ + digits + pure-Persian layer ignoring Latin canonical + mixed layer restoring technical Latin/digits (4); Latin→Persian transliteration known terms, fallback without ASCII, untouched Persian/punctuation, no-ASCII/digits property (4); mixed-mode glossary Windows/11 user examples, ZWNJ/phrase variants, ambiguous homographs/Latin untouched, hotword override (4); GUI transcript append, live-preview commit/partial/canonicalization, pure-Persian live preview, mixed-mode live preview, first-run choice mapping (5); autostart registry command-line quoting (1).

Smoke test checks: `version`; synthetic `en_tech_1.wav` with bias contains FastAPI, PostgreSQL, GitHub; negative sentence with `--no-hotwords` stays clean; when local (gitignored) samples exist, a local Persian sample yields LID=fa and non-empty transcript + clipboard marker, and a local English sample yields LID=en. Result: **`SMOKE_OK`**.

GUI smoke (`scripts/gui-smoke.ps1`) polls the real Win32 window until the status label reads «وضعیت: آماده» (auto-clicking the first-run Continue button control ID 305 when present), then launches a second instance and checks it exits. v0.2.2 verification runs:

| Scenario | Time to window | Time to ready | First-run clicked | Second instance | First instance alive |
|---|---:|---:|---|---|---|
| Fresh install (no settings.txt) | 1420 ms | 2242 ms | yes → `lang=fa_pure` saved | exit 0 | yes |
| Existing settings (preserved) | 1023 ms | 1488 ms | no | exit 0 | yes |

Across the day (different builds of the same code path plus hotword merge, live-preview/window-layout, pure-Persian, mixed-glossary and D26 fixes), observed startup was roughly 489–1420 ms to window and 837–2242 ms to ready (fresh first-run dialog adds an extra modal step); timings vary noticeably with machine load and are not a controlled benchmark.

Notes: warm OS file cache, one machine; “ready” means window shown, FA model loaded, microphone stream opened and status refreshed — not a disk-cold boot measurement. The tray menu and actual dictation are manual (see `PILOT_MATRIX.md`).

## 5. Hotword bias experiment (screening only)

Protocol reference: plan §8.2. Script: `scripts/validation/run-hotwords-bias.ps1`. Fixtures are synthetic English sentences spoken by the installed Windows SAPI en-US voice (`scripts/generate-fixtures.ps1`), evaluated with forced `--lang en`; 12 target terms appear across 3 technical sentences plus 1 negative control sentence (12 words, 0 target terms); 46 reference words total. WER normalization: lowercase, strip punctuation, whitespace tokenization.

| Fixture | Ref words | No-bias errors / WER | No-bias term hits | No-bias hypothesis | Bias 2.0 errors / WER | Bias 2.0 term hits |
|---|---:|---:|---:|---|---:|---:|
| en_tech_1.wav | 11 | 4 / 0.3636 | 2/4 | We deployed the fast API service with post SQL and Docker on GitHub. | 0 / 0 | 4/4 |
| en_tech_2.wav | 12 | 3 / 0.2500 | 3/5 | The TypeScript client calls the GitHub API and uses JSONNYAML. | 0 / 0 | 5/5 |
| en_tech_3.wav | 11 | 2 / 0.1818 | 2/3 | Please check open code and Copilot on localhost before running the tests. | 0 / 0 | 3/3 |
| en_negative.wav | 12 | 0 / 0 | 0/0 | The weather is nice today and we will walk in the park. | 0 / 0 | 0/0 |

| State | WER (edits/words) | Term hits | False insertions |
|---|---:|---:|---:|
| no-bias | 0.1957 (9/46) | 7/12 | 1 (standalone “API” inside “fast API” on en_tech_1) |
| bias boost 1.3 (shipped) | 0.0000 (0/46) | 12/12 | 0 |
| bias boost 1.5 | 0.0000 (0/46) | 12/12 | 0 |
| bias boost 2.0 | 0.0000 (0/46) | 12/12 | 0 |
| bias boost 3.0 | 0.0000 (0/46) | 12/12 | 0 (note: en_tech_3 produces “Localhost” capitalized) |
| bias 1.3 + canonical list | 0.0000 (0/46) | 12/12 | 0 |
| bias 2.0 + canonical list | 0.0000 (0/46) | 12/12 | 0 |

Observed relative WER error reduction vs no-bias: **100%** on this sample (9 → 0 edits), negative sentence unchanged at all boosts. Per-row hypotheses are in `validation/hotwords_bias_results.tsv`. The harness disables built-in default hotwords (`DICTATE_NO_DEFAULT_HOTWORDS=1`) to isolate the tested file's plain vs canonical lists; in normal app use a file entry now overrides a built-in term with the same case-insensitive name (unit-tested), so `fastapi | FastAPI` is not silently ignored.

**Over-biasing probe and shipped mitigation (30 Dec 2026):** the user reported repeated “Windows” in real English dictation. Synthetic probes with the previous default hotwords could not reproduce the repetition, but an isolated probe with `Windows` in the hotword list found over-biasing on a truncated 1.5 s negative phrase (`en_neg_first1_5s.wav`, human/TTS concatenation, not a formal fixture): boost 2.0 and 1.5 produced “The weather is nice today and windows.”, while boost 1.3 kept “The weather is nice today and water.” (also clean at 1.0/0.5/0). With `Windows` in the list, synthetic Windows sentences still decoded normally at all tested boosts (“Windows 11.”, “I installed Windows on this computer.”). **Action taken:** shipped shared boost lowered from 2.0 to the tinyasr upstream default **1.3**, and `Windows` removed from built-in `DEFAULT_HOTWORDS` and `hotwords.example.txt` (the models decode it correctly at boost 0). The real-mic repeated-Windows event was not reproduced or root-caused; both mitigations are evidence-supported but user retest with real microphone is required.

**Limitations that block a formal G2 claim:** n=4 synthetic sentences from one TTS voice, 46 reference words, 12 terms (not the planned 20-term human screen), no Persian or mixed-language speech, no human manual-correction counts, templated/known term list, all boosts 1.3–3.0 tied, and plain bias vs bias+canonicalization tied. This is a strong **screening signal** for the technical-vocabulary path, not a general accuracy claim or proof of G2.

## 6. LID triage screen (G1b: inconclusive) and shipped Auto safety (G1a: not run)

Protocol reference: plan §9.1. Script: `scripts/validation/run-lid-triage.ps1` writes `validation/lid_triage_results.tsv`. `tinylid` returns `en` probabilities; product Auto chooses `en` only at p ≥ 0.65 (existing baseline), else `fa`.

### Synthetic English fixtures (forced no hotwords, no text layer)

| File | Raw TinyLID | Auto chosen | Auto WER | Always-fa WER | Always-en WER |
|---|---|---:|---:|---:|---:|
| en_tech_1.wav | en 0.45 | fa | 0.3636 | 0.3636 | 0.3636 |
| en_tech_2.wav | en 0.58 | fa | 0.9167 | 0.9167 | 0.2500 |
| en_tech_3.wav | en 0.33 | fa | 0.5455 | 0.5455 | 0.1818 |
| en_negative.wav | en 0.31 | fa | 0 | 0 | 0 |
| **Aggregate** | **en on 4/4, p = 0.31–0.58** | **fa 4/4** | **0.4565 (21/46)** | **0.4565** | **0.1957 (9/46)** |

### Local recordings (gitignored, not shipped)

| File | Raw TinyLID | Chosen language | Result |
|---|---|---:|---|
| local Persian sample 1 (8.52 s, gitignored) | fa 0.96 | fa | non-empty Persian transcript (omitted — local sample not redistributed) |
| local Persian sample 2 (3.28 s, gitignored) | fa 0.82 | fa | non-empty Persian transcript (omitted — local sample not redistributed) |
| local English sample (5.86 s, gitignored) | en 0.754 | en | non-empty English transcript (omitted — local sample not redistributed) |

(Local sample files and their transcripts are deliberately excluded from the public repository; only LID labels/confidences and latency measurements are reported.)

### Outcome and decision

- **Label: INCONCLUSIVE** for the plan §8.1 triage: only 7 utterances total (3 local + 4 synthetic), no speaker labels/diversity, no Persian/English mixed set, no duration buckets, no ordered switch sequences, no sticky evaluation, no confirmation set.
- **Screening warning:** on all 4 synthetic English technical utterances TinyLID leaned English (0.31–0.58) but below the 0.65 Auto threshold, so Auto picked the Persian model and degraded technical terms (auto WER 0.4565 vs 0.1957 with English model). This is why the user guide warns to select English-only manually for English dictation; it is not evidence to lower the threshold without human data.
- **G1b not passed (inconclusive).** Per-utterance routing/sticky policy remains unit-tested but unshipped (code marked gated, not in the UI). Current Auto (one LID pass per recording) remains the baseline; note that the table/text above was recorded before the pure-Persian default was added, so rerunning the script now makes Auto's chosen-`fa` path emit pure-Persian transliteration while the script pins the always-`fa` comparison column to `--lang fa_mixed` for raw WER comparability. TinyLID probabilities/chosen language are unchanged. Hotwords are independent and not blocked.
- **G1a (shipped Auto safety, mandatory) is NOT RUN.** The same synthetic evidence that Auto misroutes English to Persian is why plan v4.2 (D26) treats Auto as experimental, requires a human Persian/English/mixed routing test (≥3 speakers, per-category counts, pre-registered misroute ceiling) before pilot recruitment/Auto recommendation, and schedules v0.2.2 to make fresh installs default to Pure Persian with a first-run mode choice (existing settings preserved). This is not yet implemented in v0.2.1.

## 7. Quantified size, latency, memory

Final `bench` run on the environment above (UTF-8 output in `validation/bench_output.txt`; transcripts of local gitignored samples are omitted from the public artifact). Timings varied substantially across runs, so treat these as order-of-magnitude local measurements, not a controlled benchmark.

| Metric | Final run | Observed across runs |
|---|---:|---:|
| Exe bytes | 2,183,168 | — |
| Model bundle bytes | 82,189,879 | — |
| FA model load | 904.5 ms | 282–941 ms |
| TinyLID load | 130.4 ms | 45–130 ms |
| EN-FA model lazy load | 758.6 ms | 230–891 ms |
| RSS after FA only | 67.2 MB | 66.6–67.2 MB |
| RSS after FA + EN-FA + LID | 111.8 MB (+44.6 MB, ≈66% higher) | 111.0–111.8 MB |
| Warm transcription, local Persian sample 1 (8.52 s audio) | 1148.9 ms | 395–1265 ms |
| Warm transcription, local Persian sample 2 (3.28 s audio) | 518.4 ms | 160–551 ms |
| Warm transcription, local English sample (5.86 s audio) | 558.6 ms | 170–559 ms |
| Warm transcription, synthetic fixtures (3.49–5.84 s audio) | 346.1–510.9 ms | 113–514 ms |
| GUI time-to-window (v0.2.2 runs) | 1023–1420 ms | 489–1420 ms |
| GUI time-to-ready (v0.2.2 runs) | 1488–2242 ms | 837–2242 ms |

Key-release-to-insertion latency, actual microphone capture quality, and insertion behavior were **not measured** (no automated mic loopback / human session).

### UX fixes verification (window hint, live preview, repeated-Windows mitigation)

- **Window hint layout:** main window outer size is now derived from the 840×660 logical client area with `AdjustWindowRectEx`. On the final build measured in the test environment (150% display scale): outer window 1282×1046 at (105,75), client area **1260×990** (= 840×660 × 1.5), bottom hint control at screen y 1035–1071 while window bottom is 1121 — fully inside with a 50 px margin. Screenshot inspection confirmed the complete hint text is visible. Before the fix, the outer window was 1260×990 physical for an 840×660 logical request, leaving a client height of only ~621 logical px (non-client caption/frame consumed ~39 logical px), which clipped the hint row at logical y 612–634.
- **Live preview:** `PreviewText` unit test covers commit/partial merge and hotword canonicalization. Dev command `fa-en-dictation.exe stream <wav> [fa|en] [low|full] [boost]` times the same streaming `Session` used for the GUI preview (low CPU). On the final build, 5.43 s English technical fixture `en_tech_1.wav`: low mode wall **1801.5 ms** (RTF 0.331, max push 183.5 ms; earlier run 1109.6 ms/RTF 0.204), full mode 2311.5 ms (RTF 0.425); partial events updated before the final commit and matched the reference sentence after commit. On a local 8.52 s Persian sample (gitignored): low mode wall **6964.8 ms** (RTF 0.817, max push 524.8 ms) — the preview keeps up on this machine but can lag/stall noticeably. The GUI worker drops the preview session before the batch pass; the batch pass remains the authoritative final text. Real-microphone GUI preview and release-to-insert latency were not automated and remain manual checks.
- **Repeated "Windows" mitigation:** see §5. Shipped boost 1.3 + `Windows` removed from built-in/example hotwords; user must retest with their real microphone and remove any local `Windows` line from their own `hotwords.txt` if they want the full mitigation.
- **Per-user installer & autostart verification (v0.2.3, 31 Dec 2026):** silent install `setup.exe /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- /NOICONS /TASKS=autostart /DIR=<temp>` exited 0; installed exe present, no `settings.txt` installed, 24 files installed; HKCU Run value `FaEnDictation` pointed to the installed exe; installed app CLI smoke `SMOKE_OK`; installed app GUI smoke clicked first-run dialog and reached ready (`gui_first_run_clicked=True`, window 1063 ms, ready 1819 ms); uninstaller exited 0 and removed the Run value. In-app autostart checkbox toggled the same registry value on/off in a scripted test. Installer refuses to build if the stage contains `settings.txt`.
- **Per-user installer, autostart & screenshots (v0.2.3, 31 Dec 2026):** Inno Setup script `installer/fa-en-dictation.iss` + `scripts/build-installer.ps1` build a per-user installer (PrivilegesRequired=lowest; `%LOCALAPPDATA%\Programs\fa-en-dictation`; optional desktop icon, optional autostart HKCU Run value `FaEnDictation`, uninstall removes value; excludes personal `settings.txt`; build aborts if stage contains it). In-app checkbox «اجرای خودکار با ویندوز» toggles the same registry value via `src/autostart.rs`; scripted toggle test verified the value is written and removed. Actual UI screenshots captured to `docs/assets/first-run.png` and `docs/assets/main-window.png` (microphone device name redacted in the public screenshot; no fake demo GIF). Silent-install + smoke test recorded above.
- **Auto-default safety / D26 (v0.2.2, 31 Dec 2026):** fresh installs show a first-run mode chooser with examples (Pure/Mixed/English) defaulting to **Pure Persian**; `Settings::default()` and missing/unknown settings fall back to `fa_pure`; Auto is labelled experimental; existing saved settings (including `lang=auto`) are preserved and skip the dialog. Verified: fresh stage without `settings.txt` → dialog auto-clicked → `settings.txt` written with `lang=fa_pure`; choosing the Mixed radio (control ID 302) → `lang=fa_mixed` saved; with existing settings `gui_first_run_clicked=false` and file byte-identical. 34 unit tests pass (new config fresh-install default test + GUI choice mapping test); GUI smoke handles the first-run Continue control ID 305. Human G1a routing test remains NOT RUN.
- **Mixed-mode technical glossary (v0.2.1, 31 Dec 2026):** in Persian+inline-English mode, Persian-script technical terms from the curated dictionary are restored to canonical Latin (`src/mixed.rs`: ویندوز→Windows, فست‌ای‌پی‌آی→FastAPI, گیت‌هاب→GitHub, phrase forms like ویژوال استودیو کد→Visual Studio Code), Persian/Arabic-Indic digits become ASCII, ZWNJ variants are matched, user hotwords apply first and can override built-ins, and ambiguous Persian homographs (راست/پول/بین/کش/نود/ورد/…) plus Latin text are untouched. Unit tests include the user examples «ویندوز ۱۱ را چک کن»→«Windows 11 را چک کن» and «ویندوز ایل ون را چک کن.»→«Windows 11 را چک کن.»، plus pure-mode isolation and live-preview test. Real-microphone retest of mixed mode remains manual. Note: 32 unit tests passed at v0.2.1 (34 now pass at v0.2.2); CLI and GUI smoke tests pass.
- **Pure Persian default mode (30 Dec 2026):** four language options implemented — Auto (routes Persian→Pure Persian, English→English), Pure Persian (default Persian, transliteration layer, no Latin letters), Persian + inline English (optional mixed mode with hotwords), English-only. Automated verification at v0.2.0–v0.2.3: 35 unit tests now pass (26 at v0.2.0 baseline, 32 at v0.2.1; including transliteration dictionary/fallback/no-ASCII/digits, pure layer ignoring Latin canonical, pure preview, legacy `lang=fa`→`fa_pure` config); CLI smoke passes on final build. CLI spot checks on the final build: a local Persian sample (gitignored) with `--lang fa --no-hotwords` (pure) produced the same Persian transcript as `--lang fa_mixed`; synthetic `win_3.wav --lang fa` produced «ای اینستالد ویندوز آن دیس کامپیوتر.» (Persian letters, no Latin) while `--lang fa_mixed` produced "I installed windows on this computer."; forced `fixtures/bench/en_tech_1.wav --lang fa` produced an all-Persian transliteration with no ASCII letters. Note pure mode disables hotword bias/canonicalization by design, and its curated dictionary/fallback is approximate for unseen words; real Persian speech with English loanwords still needs a human microphone retest.

## 8. Clean portable extraction and release audit

**PASS.** Built by `pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/build-release.ps1` as `dist/fa-en-dictation-v0.2.3-win-x64.zip`, and the optional Inno Setup per-user installer as `dist/fa-en-dictation-v0.2.3-win-x64-setup.exe`. Because embedding the ZIP's own hash inside the ZIP would change the hash, the outer ZIP SHA-256 is written next to it in `dist/SHA256SUMS.txt`; every file inside the ZIP is hashed in the inner `SHA256SUMS.txt`.

- **Artifacts:** executable 2,183,168 bytes; model bundle 82,189,879 bytes (5 files); extracted tree **≈ 84.7 MB** (≈ 80.8 MiB, **22 files**, including the two README screenshots; exact hashes in `dist/SHA256SUMS.txt`); ZIP ≈ 73.2 MB; optional per-user installer `fa-en-dictation-v0.2.3-win-x64-setup.exe` attached to the Release (exact hashes in `dist/SHA256SUMS.txt`). (Exact final byte sizes and SHA-256 of the rebuilt ZIP are in `dist/SHA256SUMS.txt`.)
- **Contents:** exe, 5 model files, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`, `CHANGELOG.md`, `hotwords.txt` (the shipped example, not the author's local file), `settings.example.txt`, `docs/guide.md`, `docs/DEVELOPMENT_PLAN.md`, `docs/VALIDATION_RESULTS.md`, `docs/assets/first-run.png`, `docs/assets/main-window.png`, and `docs/validation/` (PILOT_MATRIX.md, both result TSVs, bench_output.txt).
- **Archive audit:** no `settings.txt`, personal `hotwords.txt`, `samples/`, `target/`, `.git/`, audio or legacy `.docx` files in the ZIP. Inner file hashes verified **21/21 OK, 0 bad**; personal-text scan 0 hits. The per-user installer was built from the clean stage (build aborts if `settings.txt` is present), installed silently with optional autostart, ran installed-app smoke/GUI, and the uninstaller removed the HKCU Run value.
- **Clean extraction test:** extracted the ZIP with `Expand-Archive` into a fresh directory under `%TEMP%` and, with the extracted folder as working directory (22 files, ≈ 84.7 MB):
  - `scripts/smoke-test.ps1 -Exe <extracted exe> -WorkDir <extracted dir>` → `fa-en-dictation 0.2.0`, `SMOKE_OK`.
  - `scripts/gui-smoke.ps1 -Exe <extracted exe> -WorkDir <extracted dir>` → main window appeared, status reached ready, second instance exited 0 while the first stayed alive, `GUI_SMOKE_OK`.
  - Extracted-tree scan confirmed no forbidden files (20 files total, including inner `SHA256SUMS.txt`).

## 9. Not run / manual and external validation still required

- **G1a shipped-Auto human routing safety:** NOT RUN. Human Persian/English/mixed utterances through current Auto (≥3 speakers; per-category counts; English→Persian misroutes emphasized); mandatory before pilot recruitment and before Auto can be recommended as default again. D26 fresh-install default Pure Persian + first-run mode choice + Auto experimental label shipped in v0.2.2.
- **G3 insertion matrix (blocking):** Notepad, Word (selection/AutoCorrect), Chrome `textarea`, Chrome `contenteditable`, VS Code editor, Telegram message field × Paste (60 attempts) / Unicode typing (15) / Clipboard-only (5) per plan v4.2 §9.3, including ZWNJ, `snake_case`, digits, parentheses, selected-text replacement, focus-change guard, Esc cancel, clipboard guard, failure retention; report numerator/denominator per surface. See `validation/PILOT_MATRIX.md` — **NOT RUN**.
- **Real speech quality:** no human mixed Persian–English benchmark, no WER/CER on real users, no identifier/casing accuracy study.
- **G0 demand/retention interviews (8–10 + week-two follow-up, segmented Pure vs Mixed with pre-registered primary-segment rule)** and **G4 positioning test (per segment):** NOT RUN. **G5 footprint honesty:** local numbers exist; third-party reproducible benchmark script not yet published. **G6/G7/G8 innovation gates:** not started (v0.3.0/v0.3.1 scope).
- **G1b confirmation (60–90 utterances, 6–8 new speakers):** NOT RUN (only relevant if G1b per-utterance routing becomes promising; G1a is separate and mandatory).
- **Fresh clean Windows VM test, installer, code signing:** not done; release is a portable ZIP.
- **Automated tests for GUI injection paths:** `inject.rs` has unit tests for Win32 layout/clipboard and focus checks in code, but end-to-end insertion into third-party apps was not automated.
- **Real-microphone GUI live preview and repeated-"Windows" retest:** streaming Session events were tested on WAV files (`stream` subcommand) and preview text merging is unit-tested, but real-mic GUI preview, release-to-insertion latency with preview active, and the reported repeated-Windows scenario need a human microphone retest. Window layout was measured at 150% display scale only.
- **Pure Persian mode with real Persian speech:** pure-mode transliteration was exercised on CLI with local Persian samples and synthetic English/Windows probes; a human microphone test of Persian speech containing English loanwords (checking natural spelling, approval of curated transliterations, and the absence of Latin letters) has not been performed. Auto misrouting English to the fa path now emits pure-Persian transliteration, so the earlier English-only Auto caveat still applies.
- **Existing local hotwords files:** the rebuilt release `hotwords.txt` and `hotwords.example.txt` no longer include `Windows`, but any user-edited local `hotwords.txt` that still contains `Windows` keeps it as a hotword (now at boost 1.3).

## 10. Reproduction

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/generate-fixtures.ps1
cargo test --release
cargo build --release
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/smoke-test.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/validation/run-hotwords-bias.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/validation/run-lid-triage.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/gui-smoke.ps1
.\target\release\fa-en-dictation.exe file <your-local-persian-sample.wav> --lang fa --no-hotwords
.\target\release\fa-en-dictation.exe stream fixtures\bench\en_tech_1.wav en low 1.3
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

Synthetic fixtures require an installed Windows SAPI en-US voice and are gitignored; local `samples/` and `models/` are not committed.
