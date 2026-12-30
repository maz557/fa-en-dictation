# Validation results — v0.2.0 (2026-12-30)

This report records **what was actually executed** in the build environment, with raw numbers and limitations. It deliberately separates automated checks from pending human/pilot validation. Machine-readable outputs: [hotwords_bias_results.tsv](validation/hotwords_bias_results.tsv), [lid_triage_results.tsv](validation/lid_triage_results.tsv), [bench_output.txt](validation/bench_output.txt), and the manual checklist [PILOT_MATRIX.md](validation/PILOT_MATRIX.md).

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
| Unit tests | **PASS** | 18 passed, 0 failed (`cargo test --release`) |
| Headless CLI smoke | **PASS** | `scripts/smoke-test.ps1` → `SMOKE_OK` |
| GUI startup / ready / single-instance smoke | **PASS** | Final build 3/3 runs, ready in 0.97–1.28 s (0.95–1.28 s across all observed runs); second instance exited 0, first stayed alive |
| Hotword bias (screening) | **POSITIVE SIGNAL — formal G2 not completed** | 4 synthetic English fixtures, 46 reference words; see §5 |
| LID triage (G1) | **INCONCLUSIVE / not passed** | Only 3 local utterances + 4 synthetic TTS utterances; full protocol 24–30 human utterances not met; see §6 |
| Insertion matrix (G3) | **NOT RUN** | Requires human desktop test; checklist in `PILOT_MATRIX.md` |
| Demand interviews (G4) / positioning (G5) | **NOT RUN** | No interviews or message test executed |
| Clean portable extraction | **PASS** | Final ZIP extracted to a fresh temp dir; version/smoke/GUI checks from extracted directory and archive audit passed (§8) |

## 3. Build artifacts and provenance

- Release executable: **2,067,968 bytes** (~2.07 MB decimal / 1.97 MiB), single native exe, no runtime.
- Model bundle (5 files, not committed to git): **82,189,879 bytes** (~82.2 MB decimal / 78.4 MiB).
- Upstream license check (2026-12-30): tinyasr GitHub README and Hugging Face model card state Apache-2.0 **including model files**; upstream changed GPL-3.0-or-later → Apache-2.0 on 2026-12-29 (commit `ded454fb883c967cbb970a866170ada4b7f85fc9`). See `THIRD_PARTY_NOTICES.md`.
- Provenance limitation: the original model download did not pin an upstream commit/tag, and local files are uncompressed while upstream publishes gzip. Local SHA-256 hashes in `THIRD_PARTY_NOTICES.md` identify the exact shipped files.

## 4. Tests and smoke checks

```powershell
cargo test --release
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/smoke-test.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/gui-smoke.ps1
```

Unit tests (18): audio WAV read/reject/resampling (4: `wav_reader_reads_pcm16`, `wav_reader_rejects_garbage`, `resampler_16k_is_passthrough_length`, `resampler_48k_to_16k_about_third`); config legacy parse + save/load roundtrip (2); hotword parse, boundary canonicalization ×2, idempotent add, file-entry override of a built-in term (5); Windows `INPUT` layout + clipboard roundtrip (2); LID default/threshold routing + sticky two-signal rule (2); Persian normalization/ZWNJ + digits (2); GUI transcript append (1).

Smoke test checks: `version`; synthetic `en_tech_1.wav` with bias contains FastAPI, PostgreSQL, GitHub; negative sentence with `--no-hotwords` stays clean; when local (gitignored) samples exist, Persian `fa_0.wav` LID=fa and non-empty transcript + clipboard marker, and `en_0_16k.wav` LID=en. Result: **`SMOKE_OK`**.

GUI smoke (`scripts/gui-smoke.ps1`) polls the real Win32 window until the status label reads «وضعیت: آماده», then launches a second instance and checks it exits. Final build, 3 runs:

| Run | Time to window | Time to ready | Second instance | First instance alive |
|---|---:|---:|---|---|
| 1 | 551 ms | 972 ms | exit 0 | yes |
| 2 | 591 ms | 1004 ms | exit 0 | yes |
| 3 | 880 ms | 1277 ms | exit 0 | yes |

Across this build's 3 runs and earlier runs during the day (different builds of the same code path plus the hotword merge fix), observed startup was roughly 551–880 ms to window and 949–1277 ms to ready.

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
| bias boost 1.5 | 0.0000 (0/46) | 12/12 | 0 |
| bias boost 2.0 | 0.0000 (0/46) | 12/12 | 0 |
| bias boost 3.0 | 0.0000 (0/46) | 12/12 | 0 (note: en_tech_3 produces “Localhost” capitalized) |
| bias 2.0 + canonical list | 0.0000 (0/46) | 12/12 | 0 |

Observed relative WER error reduction vs no-bias: **100%** on this sample (9 → 0 edits), negative sentence unchanged at all boosts. Per-row hypotheses are in `validation/hotwords_bias_results.tsv`. The harness disables built-in default hotwords (`DICTATE_NO_DEFAULT_HOTWORDS=1`) to isolate the tested file's plain vs canonical lists; in normal app use a file entry now overrides a built-in term with the same case-insensitive name (unit-tested), so `fastapi | FastAPI` is not silently ignored.

**Limitations that block a formal G2 claim:** n=4 synthetic sentences from one TTS voice, 46 reference words, 12 terms (not the planned 20-term human screen), no Persian or mixed-language speech, no human manual-correction counts, templated/known term list, all boosts 1.5–3.0 tied, and plain bias vs bias+canonicalization tied. This is a strong **screening signal** for the technical-vocabulary path, not a general accuracy claim or proof of G2.

## 6. LID triage screen (G1: inconclusive)

Protocol reference: plan §8.1. Script: `scripts/validation/run-lid-triage.ps1` writes `validation/lid_triage_results.tsv`. `tinylid` returns `en` probabilities; product Auto chooses `en` only at p ≥ 0.65 (existing baseline), else `fa`.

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
| samples/fa_0.wav (8.52 s) | fa 0.96 | fa | Persian transcript intact: «برای توضیح بیشتر خوب است عرض کنم که من روز گذشته خواسته بودم او را دستگیر کنم.» |
| samples/fa_1.wav (3.28 s) | fa 0.82 | fa | «این اعمال تمرد است.» |
| samples/en_0_16k.wav (5.86 s) | en 0.754 | en | “Mr. Quilter is the apostle of the middle classes, and we are glad to welcome his gospel.” |

(`samples/en_0.wav` has a FLAC header despite its name and is rejected by the WAV reader; it was not used.)

### Outcome and decision

- **Label: INCONCLUSIVE** for the plan §8.1 triage: only 7 utterances total (3 local + 4 synthetic), no speaker labels/diversity, no Persian/English mixed set, no duration buckets, no ordered switch sequences, no sticky evaluation, no confirmation set.
- **Screening warning:** on all 4 synthetic English technical utterances TinyLID leaned English (0.31–0.58) but below the 0.65 Auto threshold, so Auto picked the Persian model and degraded technical terms (auto WER 0.4565 vs 0.1957 with English model). This is why the user guide warns to select English-only manually for English dictation; it is not evidence to lower the threshold without human data.
- **G1 not passed.** Per-utterance routing/sticky policy remains unit-tested but unshipped (code marked gated, not in the UI). Current Auto (one LID pass per recording) remains the baseline. Hotwords are independent and not blocked.

## 7. Quantified size, latency, memory

Final `bench` run on the environment above (raw UTF-8 output in `validation/bench_output.txt`). Timings varied substantially across runs, so treat these as order-of-magnitude local measurements, not a controlled benchmark.

| Metric | Final run | Observed across runs |
|---|---:|---:|
| Exe bytes | 2,067,968 | — |
| Model bundle bytes | 82,189,879 | — |
| FA model load | 375.2 ms | 281–375 ms |
| TinyLID load | 44.9 ms | 45–96 ms |
| EN-FA model lazy load | 258.7 ms | 230–383 ms |
| RSS after FA only | 66.9 MB | 66.6–66.9 MB |
| RSS after FA + EN-FA + LID | 111.1 MB (+44.2 MB, ≈66% higher) | 111.0–111.4 MB |
| Warm transcription, fa_0.wav (8.52 s audio) | 584.3 ms | 395–855 ms |
| Warm transcription, fa_1.wav (3.28 s audio) | 391.1 ms | 160–434 ms |
| Warm transcription, en_0_16k.wav (5.86 s audio) | 300.3 ms | 170–376 ms |
| Warm transcription, synthetic fixtures (3.49–5.84 s audio) | 188.8–379.9 ms | 113–380 ms |
| GUI time-to-window (final 3 runs) | 551–880 ms | 551–880 ms |
| GUI time-to-ready (final 3 runs) | 972–1277 ms | 949–1277 ms |

Key-release-to-insertion latency, actual microphone capture quality, and insertion behavior were **not measured** (no automated mic loopback / human session).

## 8. Clean portable extraction and release audit

**PASS.** Built by `pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/build-release.ps1` as `dist/fa-en-dictation-v0.2.0-win-x64.zip`. Because embedding the ZIP's own hash inside the ZIP would change the hash, the outer ZIP SHA-256 is written next to it in `dist/SHA256SUMS.txt`; every file inside the ZIP is hashed in the inner `SHA256SUMS.txt`.

- **Artifacts:** executable 2,067,968 bytes; model bundle 82,189,879 bytes (5 files); extracted tree ≈ 84.4 MB (≈ 80.5 MiB, 20 files); ZIP ≈ 73.2 MB. (Exact final byte sizes and SHA-256 of the rebuilt ZIP are in `dist/SHA256SUMS.txt`.)
- **Contents:** exe, 5 model files, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`, `CHANGELOG.md`, `hotwords.txt` (the shipped example, not the author's local file), `settings.example.txt`, `docs/guide.md`, `docs/DEVELOPMENT_PLAN.md`, `docs/VALIDATION_RESULTS.md`, and `docs/validation/` (PILOT_MATRIX.md, both result TSVs, bench_output.txt).
- **Archive audit:** no `settings.txt`, personal `hotwords.txt`, `samples/`, `target/`, `.git/`, audio or legacy `.docx` files in the ZIP. Inner file hashes verified 19/19 OK, 0 bad.
- **Clean extraction test:** extracted the ZIP with `Expand-Archive` into a fresh directory under `%TEMP%` and, with the extracted folder as working directory:
  - `scripts/smoke-test.ps1 -Exe <extracted exe> -WorkDir <extracted dir>` → `fa-en-dictation 0.2.0`, `SMOKE_OK`.
  - `scripts/gui-smoke.ps1 -Exe <extracted exe> -WorkDir <extracted dir>` → main window appeared, status reached ready, second instance exited 0 while the first stayed alive, `GUI_SMOKE_OK`.
  - Extracted-tree scan confirmed no forbidden files (20 files total, including inner `SHA256SUMS.txt`).

## 9. Not run / manual and external validation still required

- **G3 insertion matrix (blocking):** Notepad, Word (selection/AutoCorrect), Chrome `textarea`, Chrome `contenteditable`, VS Code editor, Telegram message field × Paste / Unicode typing / Clipboard-only, including ZWNJ, `snake_case`, digits, parentheses, selected-text replacement, focus-change guard, Esc cancel, clipboard guard, failure retention. See `validation/PILOT_MATRIX.md` — **NOT RUN**.
- **Real speech quality:** no human mixed Persian–English benchmark, no WER/CER on real users, no identifier/casing accuracy study.
- **G4 demand interviews (8–10)** and **G5 positioning test:** NOT RUN.
- **LID confirmation (60–90 utterances, 6–8 new speakers):** NOT RUN (only relevant if G1 becomes promising).
- **Fresh clean Windows VM test, installer, code signing:** not done; release is a portable ZIP.
- **Automated tests for GUI injection paths:** `inject.rs` has unit tests for Win32 layout/clipboard and focus checks in code, but end-to-end insertion into third-party apps was not automated.

## 10. Reproduction

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/generate-fixtures.ps1
cargo test --release
cargo build --release
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/smoke-test.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/validation/run-hotwords-bias.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/validation/run-lid-triage.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/gui-smoke.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

Synthetic fixtures require an installed Windows SAPI en-US voice and are gitignored; local `samples/` and `models/` are not committed.
