# fa-en-dictation — Product & Development Plan

**Status:** Final v3 — consolidated after third advisor review (30 Dec 2026)
**Date:** 30 December 2026
**Product:** Windows desktop dictation app for Persian ↔ English, fully offline, built on TinyASR
**Repo path (pre-publication):** local workspace, not yet a standalone git repository

**Revision history:** v1 (initial draft) → v1.1 (editorial pass + Immediate Next Actions) → v2 (integrated advisor review round 1) → **v3 (this document; integrates round-2 advisor feedback — see Appendix B)**

**Contents:** 1 Executive Summary · 2 Product Snapshot · 3 Competitive Landscape · 4 Gaps to Close · 5 Moats · 6 Roadmap · 7 Prioritization & Non-Goals · 8 Validation Plan · 9 Architecture Notes · 10 Decisions Log & Remaining Questions · 11 Risks · 12 Success Metrics · 13 Timeline · 14 Immediate Next Actions · Appendix A: Sources · Appendix B: Change Log & Advisor Feedback Disposition

---

## 1. Executive Summary

**Positioning statement**

> *"Offline Persian dictation for technical text containing English terms: mixed Persian–English sentences with tool names, identifiers and acronyms — with fewer manual corrections. A ~2 MB native Win32 executable with no runtime (~82 MB model bundle), ready in ~1 s, fully air-gappable."*

**What success means for the user**

The win condition is **not** how often the app detects the right language; it is **how many fewer times the user has to correct tool names, identifiers, or acronyms**. Small package size and offline operation are reasons to try the product; **reduced manual correction is the reason to come back**.

**Second audience:** air-gapped / locked-down organizational PCs (offline by design, portable, no installer/admin required in portable mode). Reached via IT / endpoint management, not via public launch alone.

**The problem with the current market**

TinyASR (7.6k★ in ~7 weeks) made small, accurate, on-device Persian/English ASR accessible to everyone. A wave of Persian/English offline dictation apps appeared in Nov–Dec 2026 (VoxaLocal, dictor-fa, Walkie, nevisa, SayTo, and others). Model accuracy is now a commodity; differentiation must come from **bilingual workflow quality, vocabulary personalization, footprint, and reliable integration**.

**Our thesis**

Existing competitors optimize for "general offline dictation". None owns the specific job of a **Persian-speaking developer or technical writer dictating mixed Persian–English text with code identifiers, tool names, and acronyms**. We will win it with four pillars, **delivered in order of risk and value**:

1. **One reliable pilot path (build first):** record (with mic-ready check) → indicator → cancel → keep first utterance → insert into a **published list of tested destinations**, with clear failure states and text retention (manual Copy) when insertion fails or is unconfirmed. No global Undo promises.
2. **Simple technical vocabulary (independent differentiator):** ASR context biasing with one shared boost (2.0), one-term-per-line list, add-from-text, auto-reload; canonical rewriting only if real samples require it. **Not gated by language routing.**
3. **Utterance-level language routing (gated, optional):** a week-1 triage spike, then — only if promising — a confirmation test (60–90 utterances, 6–8 new speakers) before shipping. If inconclusive or rejected: keep simple `fa` + manual English, do not block Hotwords.
4. **Provably tiny footprint (marketing multiplier):** measured, reproducible benchmarks; three separate sizes (exe, ZIP, extracted) and separated latency numbers.

**What is still open for feedback** — see Section 10.2.

---

## 2. Current Product Snapshot

| Area | Current state |
|---|---|
| Language / stack | Rust (edition 2024), one external dependency (`cpal`), raw Win32 FFI GUI (no GUI toolkit), ~1,200 LOC |
| ASR engine | Vendored `tinyasr` (Apache-2.0, upstream: dkaraush/tinyasr), CPU-only, INT4 Zipformer models |
| Models | `fa.tzf` (40.1 MB; Persian with inline English), `en-fa.tzf` (34.6 MB; pure English), `tinylid.bin` (4.4 MB; 78-language LID), `silero_vad.onnx` (2.2 MB), `tinypar.tpar` (0.8 MB). Total ≈ 82 MB (~78 MiB) |
| Binary size | Release exe ≈ 1.98 MB (ZIP and extracted-folder sizes to be measured separately) |
| Modes | `gui`, `live`, `file <wav>`, `lang <wav>` |
| Language handling | Auto: 3-second warm-up; `tinylid` runs once per session on up to 30 s of audio; English only if p_en ≥ 0.65, otherwise Persian. Manual: fa / en |
| Hotwords | `hotwords.txt` (one term per line) applied via `set_context_phrases(terms, 2.0)` |
| Output | Committed sentences shown in a read-only transcript box and copied to clipboard (auto-copy optional) |
| GUI | Win32 native, Persian RTL UI, DPI-aware, microphone picker, settings persisted to `settings.txt`, help window + Persian Word guide |
| Gaps | **No insertion at cursor**; no failure/recovery states; no recording indicator; no cancel; no hold-to-talk; no tray/icon/single-instance; both models always loaded; LID only once per session; no README/LICENSE/.gitignore/tests/CI/installer; `target/` (115 MB) present; personal `settings.txt` device name; `samples/` are personal recordings |
| Repository | Not a git repo yet (workspace is inside a parent git repo — must be isolated before publishing) |

---

## 3. Competitive Landscape

Snapshot as of 30 December 2026 (star counts move fast in this niche):

| Project | ★ | Stack / Platform | Key capabilities | License |
|---|---:|---|---|---|
| **Handy** | 44.3k | Rust/Tauri, cross-platform | General offline dictation, extensible (incumbent) | MIT |
| **VoiceInk** | 7.5k | Swift, macOS | Voice-to-text alternative to paid apps | Source-available |
| **TinyASR** (engine) | 7.6k | Rust + WASM | ASR library + Apache-2.0 models (our dependency) | Apache-2.0 |
| **VoxaLocal** | 66 | Tauri, Win/mac/Linux | TinyASR Zipformer2 + Silero VAD; global push-to-talk modal; audio file transcription (OGG/MP3/WAV/FLAC/M4A); SQLite history; SRT/TXT/JSON export; Persian typography normalizer; installers with bundled models | GPL-3.0 |
| **dictor-fa** | 44 | Rust, Win (+ macOS fork) | `en-fa` model embedded in a single ~36 MB exe; hold key → paste at caret; installer; SHA256; project site | GPL-3.0 |
| **SayTo** | 22 | C# WPF, Win | Vosk; live text; types at caret; auto-stop on silence; modern bilingual UI; portable; on-demand model download | MIT |
| **choghok** | 17 | Android + Windows | 73 languages; live captions; dictation; Word/PDF export | GPL-3.0 |
| **Walkie** | 12 | Rust, Win + macOS | Hold-to-talk + double-press hands-free; auto LID; history; word replacement/snippets; optional AI polish; signed macOS build | GPL-3.0 |
| **cloudict** | 9 | C# Avalonia, Win/Linux/mac | 18 languages; punctuation; voice commands; Persian/English UI; offline or Google | — |
| **MH-Speech-to-Text** | 8 | Python/Whisper, Win | Hold Ctrl+Q → types at cursor | MIT |
| **sayra** | 7 | Rust+Tauri, Win/mac/Linux | Multilingual local dictation, hold hotkey | GPL-3.0 |
| **nevisa** | 4 | Rust/TinyASR, Win/Linux/mac | Types into focused field; auto language can switch mid-recording; configurable pause; multi-format file transcription; portable | GPL-3.0 |

**Read of the landscape**

- The "offline Persian–English dictation on Windows" slot is crowded; several competitors ship installers, direct insertion, auto language handling and polished READMEs.
- Differentiators that remain unclaimed:
  1. **Real ASR context biasing exposed as a user feature** (competitors have post-hoc replacement rules; none exposes TinyASR's `set_context_phrases` as a first-class vocabulary system with measured reduction in manual corrections).
  2. **Per-utterance fa/en routing** (nevisa switches language mid-recording, but no one advertises accuracy-driven routing for mixed technical speech) — unproven; treat as optional gated enhancement.
  3. **Extreme footprint as a measurable claim** (most TinyASR apps are Tauri/Electron-scale packages; we are a ~2 MB native Win32 binary + ~82 MB models).
  4. **Failure-safe pilot UX**: tested-environment matrix, explicit failure states, text retention + manual Copy, focus-change abort, air-gapped deployment.
- General-purpose Handy is the biggest threat for undifferentiated users; we should not compete head-on with it.

---

## 4. Competitive Gaps to Close (Table Stakes)

Ordered by user impact:

1. **Safe insertion at cursor in a published tested-environment matrix** — Notepad (baseline), Word (selection/AutoCorrect), Chrome (textarea and contenteditable separately), VS Code editor, Telegram message field. Typing and clipboard paste compared; paste is the first candidate to test for long mixed sentences, not a locked default. **No "atomic" claim**; clipboard save/restore is best-effort and only restored if unchanged; if failure/uncertain, keep text in the panel with a Copy button — no silent fallback or automatic re-insertion. Focus change between recording start and completion aborts insertion and keeps the text. Never auto-send messages or execute commands. Terminals and elevated windows are **out of pilot scope** (manual Copy path provided). Full matrix details in Section 8.3.
2. **Failure detection & recovery without losing text** — user must see whether the mic is ready, hotkey registered, model loading, target changed, or insertion unconfirmed. Explicit states + "text is ready, copy manually" path. **Cancel before insertion** (Esc while recording/processing) and transcript retention are the primary safety commitments; **no global Undo** based on Backspace/`Ctrl+Z` in v0.2 (same foreground window ≠ same field/caret/edit state; char counts ≠ Backspace behavior with ZWNJ/Unicode; see Section 6/Phase 4 for per-destination verified undo later).
3. **Recording indicator** — always-visible small overlay (red dot/level) + optional beep; mic-ready state visible.
4. **Prebuilt downloads** — portable ZIP tested from a clean Windows machine; installer later only when needed.
5. **Repo hygiene & documentation** — README (fa/en) with screenshots/GIF, Apache-2.0 LICENSE, THIRD_PARTY_NOTICES with **per-file model provenance verified from the original source** (URL + checksum for `fa.tzf`, `en-fa.tzf`, `tinylid.bin`, `tinypar.tpar`, `silero_vad.onnx`), `.gitignore`, standalone git repo, benchmarks.
6. **Minimal dictation flow** — one primary recording mode chosen by pilot (hold-to-talk with `RegisterHotKey` + `GetAsyncKeyState` polling; no global low-level hook by default), Esc cancel, tray/single instance minimal. Latch/hands-free, autostart, installer, per-app profiles deferred until need is observed.
7. **Performance defaults** — `fa` resident, `en-fa` lazy; manual mode loads only the selected model and skips `tinylid`; capture microphone stream **ready before/at keydown** and buffer PCM so the first utterance is never lost ("from keydown" is only meaningful when the mic stream is ready). Separate "ready to record", "model ready", and "key release to insertion" latency numbers.
8. **Engineering quality** — split modules, unit + smoke tests, CI, check `RegisterHotKey` errors, remove panics on normal paths, logging option.

---

## 5. Competitive Advantage Strategy (Moats)

| # | Moat | What it is | Why it is defensible / valuable | Current status |
|---|---|---|---|---|
| M1 | **Utterance-level bilingual routing** *(gated, optional)* | Run `tinylid` per VAD/EOU segment; route Persian → `fa`, clearly English → `en-fa`, ambiguous → `fa`. Sticky prior/hysteresis only if validated on ordered sequences. **Not part of the core promise unless proven.** | Optional quality enhancement for mixing; must beat both fixed `fa` and current Auto baseline in text/term quality before shipping. | Only once per session (first 3 s); unproven. |
| M2 | **Technical vocabulary engine (simple, independent gate)** | One term per line with the existing shared boost `2.0`; add-from-text UI + single shared list + auto-reload; optional `term \| canonical` only if real samples show output rewriting is needed. Per-term weights and per-app profiles deferred until verified/demanded. | Directly targets the user's win condition (fewer corrections of tool names/identifiers/acronyms); uses TinyASR's `context` feature rivals barely expose; backward compatible with `hotwords.txt`. Independent of LID outcome. | Basic `hotwords.txt` with fixed boost 2.0. |
| M3 | **Provably tiny footprint** | Native Win32 exe, no runtime, lazy residency; report **three sizes** (exe, ZIP download, extracted folder) and separated latency/performance numbers (cold start, first English model load, warm run, ready-to-record vs model-ready vs key-release-to-insertion) on named hardware. | Concrete, verifiable story (~2 MB exe, ~82 MB models, no runtime, air-gapped) vs. Tauri/Electron/Whisper competitors. | Not measured or documented yet. |
| M4 | **Reliable pilot dictation path & recovery** | Recording with mic-ready check, indicator, cancel-before-insert, focus-change abort, tested-environment insertion matrix, text retention + Copy button, failure states; one primary recording mode via polling hotkey. | Table-stakes parity turned into a trust story: "never loses your text; never types into the wrong window." | Missing. |
| M5 | **Persian text quality layer** | ZWNJ/half-space normalization, Persian/Latin digit policy, spacing, punctuation, canonical casing from hotwords (only when needed), optional toggle. | Noticeable quality win in Persian output; cheap; competitors mostly ignore it. | Missing. |
| M6 | **Simplicity & trust** | Offline, no telemetry, plain-text config/hotwords, portable, reproducible build, checksums, open source (Apache-2.0), clear third-party attribution, air-gapped deployment pack. | Community trust; required for air-gapped adoption; differentiates from AI-polish/cloud hybrids. | Mostly true already; undocumented. |

**Strategic bet & delivery order (v3):**

1. **M4 pilot path + failure recovery first** — required regardless of LID/Hotwords outcome.
2. **M2 simple vocabulary** — independent gate; ship if test promising even if M1 is rejected.
3. **M1 routing** — optional; triage (week 1) → confirmation (60–90 utterances, 6–8 new speakers) before shipping.
4. **M3 + M6** — honest numbers and trust multipliers.
5. **Deferred/backlog:** per-term weights, per-app profiles, canonical rewrite format beyond `term | canonical`, global Undo (per-destination verified only), learn-from-corrections (v0.4), latch/hands-free, autostart.

---

## 6. Roadmap

Estimates assume one developer working part-time with AI assistance. "Dev-days" are focused working days.

### Phase 0 — Publishable Baseline (1–2 days)

**Goal:** a clean v0.1.0 preview ZIP that is honest about being early and safe to share.

- Isolate repo: `git init` inside project folder (must not inherit parent git repo), add `.gitignore` (`/target`, `settings.txt`, etc.); audit **actually staged files**.
- Remove `target/`; remove personal `settings.txt` (ship `settings.example.txt`); decide on `samples/` (keep only if consent/ownership is clear; add README note).
- **ZIP audit:** inspect the release ZIP contents for personal settings, sample audio, build artifacts before publishing; test the full ZIP on a clean Windows machine.
- **Model provenance/licensing:** verify redistribution license for **each model file from its original source** (not only the upstream README), record source URL + SHA256 in `THIRD_PARTY_NOTICES.md` + Apache-2.0 LICENSE for own code; keep `vendor/tinyasr/LICENSE`.
- Bilingual `README.md` (fa/en): what it is, screenshot, quick start, tested/unsupported environments, hotwords, model table, roadmap; move Word guide to `docs/guide.md`.
- Do **not** commit models (82 MB); attach a portable ZIP (~85 MB) + `SHA256SUMS.txt` to GitHub Releases via `scripts/build-release.ps1`.
- Minimal GitHub Actions: Windows `cargo build --release` + headless CLI smoke test on sample WAVs (`file`, `lang`).

**Exit criteria:** repo clean; ZIP contents audited; clean-Windows test passes; a stranger can download the ZIP and dictate within 2 minutes; licenses verified per file.

---

### Phase 0.5 — Validation Sprint (week 1; 2–3 dev-days, timeboxed; runs in parallel with Phase 0/1)

**Goal:** resolve the riskiest assumptions before Phase 2 investment. Full protocols in Section 8.

1. **LID triage spike (2–3 days, hard timebox; details 8.1):** 24–30 utterances, ≥2–3 speakers, duration buckets + ordered language-switch sequences; baselines include current product Auto mode. Record outcome as **promising / inconclusive / rejected** — not binary pass/fail. If promising → confirmation test (60–90 utterances, 6–8 new speakers) before shipping LID. If inconclusive → keep simple `fa` + manual English; **do not block Hotwords**.
2. **Hotwords bias experiment (8.2):** no-bias vs bias vs bias+canonicalization, shared boost values on the same audio, plus negative sentences (terms not spoken) to detect false insertions; metric = fewer manual corrections.
3. **Insertion dry-run (8.3):** typing vs clipboard paste on Notepad, Word, Chrome (textarea/contenteditable), VS Code editor, Telegram message field; verify logical character order; logger/notes per app.
4. **User interviews (8–10 Persian-speaking devs/writers):** record actual counts and concrete failure samples (not just interest). If < 4/10 report the pain → reframe positioning.

**Important:** Phase 1 is *not* blocked on this sprint. Phase 2A (Hotwords) and Phase 2B (LID) have **independent gates**.

---

### Phase 1 — v0.2 Pilot Path (narrow, reliable; ~7–9 dev-days, ~2–3 weeks part-time)

**Goal:** one complete, trustworthy pilot path: start → record → cancel/complete → insert in declared destinations → recover text on failure. **Everything else waits for observed need.**

| Priority | Work item | Technical notes | Acceptance criteria |
|---|---|---|---|
| P0 | **Insertion in tested-environment matrix** | Compare typing (`SendInput` + `KEYEVENTF_UNICODE`) and clipboard paste (`Ctrl+V` simulation) during pilot; ship the default chosen by pilot data (paste is first candidate for long mixed sentences, not assumed). Clipboard save/restore is best-effort: restore only if clipboard unchanged since our paste; never overwrite user's new clipboard content; document rich-format loss. On failure/uncertainty: keep transcript in panel, show Copy button + clear notice — **no silent fallback, no automatic re-insertion**. Focus change between recording start and completion aborts insertion and retains text. No auto-send / no command execution. Terminals & elevated windows out of scope with manual-copy guidance. | Matrix apps (per Section 8.3): mixed fa/en sentences, ZWNJ, `snake_case`, digits, parentheses, selected-text replacement pass in tested apps; logical character order verified; zero blocking errors (wrong destination, prior text damage, clipboard loss) |
| P0 | **Failure detection & text recovery** | Explicit states: mic not ready, hotkey not registered, model loading, target changed, insertion unconfirmed; transcript retained in panel + Copy button; **cancel before insertion** via Esc/Stop while recording or processing | User always knows state; cancelling or failing never loses text; no crash |
| P0 | **Recording indicator** | Small always-on-top click-through overlay (dot/level) + optional beep; visible while recording; mic-ready state shown | Indicator visible across target apps; optional beep toggles |
| P0 | **One primary recording mode** | Choose by pilot: hold-to-talk candidate default (Ctrl+Alt+Space) via `RegisterHotKey` + `GetAsyncKeyState` polling; no global `WH_KEYBOARD_LL` by default; toggle available via config only if pilot needs it. Latch/hands-free deferred | Primary mode works reliably; hotkey persisted; no hook installed by default |
| P1 | **Lazy load + audio buffering + ready states** | `fa` resident, `en-fa` lazy; manual mode single model + no `tinylid`; ensure mic stream is ready before/at keydown and buffer PCM so first utterance is never lost; separate "ready to record" vs "model ready" states | First utterance intact in hold-to-talk test immediately after launch; manual-mode RSS ≥ 30% lower; ready-to-record ≤ 1.5 s on reference machine |
| P1 | **Tray + single instance (minimal)** | `Shell_NotifyIconW`, named mutex; closing window hides to tray or stays as configured | Single instance; app doesn't lose recording on window close |
| P1 | **Robustness** | Handle mic disconnect, device errors, hotkey conflicts; user-visible error text; no panics on normal paths | No crash across test matrix |
| P2 | **Refactor** | Split into `audio.rs`, `asr.rs`, `lid.rs`, `hotwords.rs`, `inject.rs`, `platform/win.rs`, `config.rs`; unit tests for resampler/WAV/hotwords parsing + headless smoke test | `cargo test` green in CI |

**Deferred from v0.2 (until pilot shows need):** global Undo, hands-free latch, autostart, installer, per-app profiles, auto-stop on silence, snippets.

**Release:** v0.2.0 — portable ZIP + installer can slip to Phase 3.

---

### Phase 2 — Differentiation (split into independent streams; gated separately)

#### Phase 2A — Technical Vocabulary (independent gate G2; do not block on LID)

| Priority | Work item | Technical notes | Acceptance criteria |
|---|---|---|---|
| P0 | **Simple hotwords bias** | Keep one term per line + shared boost `2.0`; verify behavior with limited boost values (e.g., 1.5 / 2.0 / 3.0) on same audio; negative-sentence false-insertion test; ship if promising | Term accuracy + fewer manual corrections vs no-bias baseline; false insertions reported (numerator/denominator) |
| P1 | **Add-from-text UI + reload** | "Add selected word/term from transcript/text" + single shared list + auto-reload on file change; backward compatible with plain `hotwords.txt` | New term appears after reload; old file still works |
| P1 | **Optional `term \| canonical`** | Only if real samples show output rewriting needed; no per-term weights contract until verified against vendored tinyasr | Canonical casing applied; plain lines unaffected |
| P2 | **Per-app profiles / per-term weights** | Deferred until observed need and verified API support | Backlog only |

#### Phase 2B — Language Routing (independent gate G1; only if triage + confirmation pass)

| Priority | Work item | Technical notes | Acceptance criteria |
|---|---|---|---|
| P0 | **Per-utterance routing (if G1 passes)** | For each VAD/EOU segment call `tinylid.detect(segment, ["fa","en"])`; rule: p_en ≥ 0.75 → `en-fa`, else `fa`; add sticky prior/hysteresis only if validation on ordered sequences shows benefit. `fa` resident, `en-fa` lazy; hotwords apply to both. If G1 inconclusive/rejected: keep manual + optional auto-at-start; **do not ship routing** | Triage outcome recorded; if promising: confirmation set (60–90 utterances, 6–8 new speakers) passes pre-registered criteria; report per-bucket and mixed-text quality |

#### Shared Phase 2 items (independent)

| Priority | Work item | Technical notes | Acceptance criteria |
|---|---|---|---|
| P1 | **Persian text quality layer** | ZWNJ/half-space normalization, digit policy, spacing, punctuation; canonical casing from hotwords; toggleable; rules frozen before scoring experiments | 20-sentence Persian regression set passes; no change when disabled |
| P1 | **Public benchmark** | Reproducible corpus + script: 30–50 sentences; report WER/CER + error counts + absolute deltas, costs: exe/ZIP/extracted sizes, RSS, separated latencies (ready-to-record, model-ready, key-release-to-insertion; cold, first-English-load, warm on named hardware) | Table in README + `scripts/bench.ps1` |
| P2 | **Text snippets / replacement rules** | Only if trivial and demanded; no AI | Optional |

**Excluded from this phase:** learn-from-corrections diff loop (v0.4), global Undo, per-app profiles, latch/hands-free/autostart/installer as main-path requirements.

**Release:** v0.3.0 — headline "fewer corrections for technical terms" regardless of LID outcome; LID mentioned only if G1 passed.

---

### Phase 3 — Pilot, Launch & Adoption (after pilot evidence; ~5–8 dev-days + ongoing)

**Sequence (per review):**

1. **Small pilot first** with Persian-speaking developers/technical writers; turn the real sample into the intro post. A GIF showing a mixed sentence with a tool name inserted in VS Code or Word is more convincing than showing recording modes.
2. Bilingual README + GitHub Release + portable ZIP + SHA256 + demo GIF; post in TinyASR community/discussions and `awesome-Persian-Speech`; Persian developer communities.
3. Propose upstream tinyasr example/showcase after a repeatable release; keep vendored pin + notices.
4. `winget` only once package/install path is stable.
5. **Code signing only on a real blocker** (e.g., pilot/enterprise blocked) — not on stars.

**Also:**
- Inno Setup per-user installer (portable stays primary); tested on clean machine.
- Full CI/CD: build, tests, release workflow on tag; Issue/PR templates; CHANGELOG; optional ARM64.
- **Enterprise/air-gapped pack:** full ZIP, component & license list (per-file provenance), release SHA256, offline install guide, result of test on a no-network machine. **Note: "no admin install" ≠ "allowed on corporate PC."** Approach IT/endpoint management directly; prepare for unsigned-binary policy questions.
- Enable GitHub Sponsors (zero cost); no revenue model — community/portfolio project.

**Release:** v1.0.0.

---

### Phase 4 — Optional Backlog (post-validation only, v0.4+)

- **Learn-from-corrections** (v0.4): user-approved suggestions from an editable in-app transcript diff; **no background clipboard monitoring**.
- **Per-destination verified Undo** (only where a destination has verified behavior), global Undo remains out of v0.x.
- Per-term weights (after verifying vendored tinyasr support), per-app profiles, `term | weight | canonical` contract only if validated.
- Latch/hands-free, autostart, auto-stop on silence, voice commands, history/export, snippets, auto-update, ARM64.
- Cross-platform only on genuine issue demand (native ports, not Tauri).

---

## 7. Prioritization & Explicit Non-Goals

| | **Low effort** | **High effort** |
|---|---|---|
| **High impact** | Pilot insertion path + tested matrix; failure states + text retention + Copy button; cancel; recording indicator; polling hotkey; lazy load + audio buffer + ready states; README/LICENSE/Release/CI; benchmark script | Simple Hotwords (gated by G2, independent); LID routing (gated by G1 + confirmation); installer/signing; Persian text layer + public benchmark |
| **Low impact** | Tray/single instance; optional auto-stop; help polish; snippets | **Non-goals / deferred:** cross-platform/Tauri, AI polish, mobile, history/SQLite, cloud, plugin ecosystem, background clipboard monitoring, global Undo in v0.2, per-app profiles/weights, latch/hands-free/autostart early, learn-loop in v0.x |

**Do NOT build before pilot evidence:** hands-free latch, autostart, installer, per-app profiles, per-term weights, global Undo, download-on-first-run, cross-platform.
**Focus protection:** mobile apps, Tauri/Electron rewrite, multi-GB models, cloud APIs/AI polishing, live captions, heavy history/export, plugin ecosystem.

---

## 8. Validation Plan

### 8.1 LID Routing Triage & Confirmation Protocol

**Triage (week 1, 2–3 dev-days, hard timebox):**

- **Test set:** 24–30 utterances from ≥2–3 speakers: Persian-only, English-only, mixed (fa sentence + English terms), technical vocabulary; record speaker, category, duration bucket (<1.5 s, 1.5–3 s, >3 s), plus **ordered language-switch sequences** for sticky testing (shuffled independent utterances don't reflect sticky behavior).
- **Variants:** (A) always `fa`; (B) always `en-fa`; (C) `tinylid` threshold routing (p_en ≥ 0.75 → en-fa else fa); (D) C + sticky prior/hysteresis on ordered sequences; **(E) current product Auto mode** (compare whether the change actually improves on today's behavior).
- **Freeze rules before scoring:** Persian/English normalization and scoring rules fixed in advance; score **identifier accuracy and casing separately**; for mixed speech the primary metric is **text quality and term accuracy**, not "language chosen correctly". Also report WER/CER, error counts, absolute deltas, routing accuracy per bucket, latency overhead.
- **Pre-registered goal:** ≥ 10% relative WER improvement vs always-`fa` (experiment goal, not guarantee); check short-Persian and mixed-text regressions separately from the mean.
- **Record outcome label:** **promising / inconclusive / rejected** — not binary pass/fail.
- **If promising:** before shipping LID, run a **confirmation test: ~60–90 utterances from 6–8 new speakers** (practical suggestion, not statistical guarantee). If inconclusive or rejected: keep simple `fa` + manual English selection; **do not block Hotwords**.

### 8.2 Hotwords Bias Experiment Protocol

- **States (measured separately):** (1) no bias; (2) bias with shared boost; (3) bias + canonicalization (if applicable).
- **Boost values:** compare a limited set (e.g., 1.5, 2.0, 3.0) on the same audio; `set_context_phrases(terms, 2.0)` exposes a shared weight only — per-term weight support must be verified on vendored tinyasr before promising anything.
- **Negative sentences:** include sentences where target terms are NOT spoken to detect wrong insertion/hallucinated terms.
- **Metrics:** numerator/denominator term accuracy; manual correction count; false-insertion count; relative error reduction vs no-bias baseline. Value criterion = fewer corrections, not merely more terms appearing.
- **Kill criterion:** < 30% error reduction on 20-term screen → redesign vocabulary approach/x UX.

### 8.3 Insertion Test Matrix (pilot)

- **Order:** Notepad (baseline) → Word (selection behavior, AutoCorrect) → Chrome (`textarea` and `contenteditable` separately) → VS Code editor → Telegram message field (multi-line). VS Code terminal is a separate target and **out of pilot scope** with manual Copy; elevated windows also out of scope for pilot.
- **Cases:** ZWNJ/half-space, Persian + `snake_case`, digits, parentheses, replacement of selected text, long mixed sentence.
- **Check:** stored **logical character order** (not only visual); focus change between recording start and completion must **stop insertion** and keep text in panel; no auto-send messages / no executing commands.
- **Blocking errors:** insertion into wrong destination, damage to prior text, clipboard loss → blocking (average across apps cannot compensate for total failure in one destination).
- **Report:** attempts and results per app and per method (typing vs paste).

### 8.4 Hypothesis & Gates

| Gate | Hypothesis | Cheap test | Decision rule |
|---|---|---|---|
| G1 (LID) | Per-utterance routing improves mixed technical dictation over always-`fa` and current Auto | Triage 8.1 (promising → confirmation 60–90 utterances / 6–8 new speakers) | Rejected/inconclusive → demote M1 (manual/auto-at-start only); promising → confirmation must pass pre-registered criteria |
| G2 (Hotwords) | Context bias + simple workflow reduces manual corrections of technical terms | Bias experiment 8.2 (20-term screen) | < 30% error reduction → redesign; otherwise proceed independent of G1 |
| G3 (Insertion) | Tested-environment insertion is reliable for mixed fa/en | Matrix 8.3 | Blocking error or < 90% in a declared target → fix before Phase 2 |
| G4 (Demand) | Persian technical users have the pain | 8–10 interviews; record actual counts + failure samples | < 4/10 report pain → reframe wedge |
| G5 (Positioning) | Footprint/offline + reduced corrections resonates | Pilot + message test ("~2 MB exe, ~82 MB models, no runtime, air-gapped") | No resonance → adjust messaging, not the product |

**Gate independence (critical):** G1 rejection/inconclusive does **not** block G2 or Phase 1. G2 failure does **not** block G1 if its own evidence passes. Phase 1 always proceeds.

### 8.5 Pilot Exit Criteria

- From ZIP to first correct insertion unassisted (record as 4/5 or 5/5 with time and failure cause — 5 users find blockers, not estimate a 90% rate).
- No blocking insertion errors in declared target apps.
- User can cancel/recover text after failure; transcript is never lost.
- Term corrections reduced vs baseline (numerator/denominator reported).
- At least 3 of pilot participants say they would use it again for a real task next week.

---

## 9. Technical Architecture Notes

**Proposed module layout**

```
src/
  main.rs            CLI dispatch (gui | live | file | lang)
  config.rs          settings.txt load/save, app_root, model_dir
  audio.rs           Resampler, WAV reader, mic capture (cpal), input ring buffer,
                     mic-ready state
  asr.rs             model loading (lazy), sessions, event handling
  lid.rs             tinylid wrapper + routing policy (only if G1 passes)
  hotwords.rs        parsing (one term per line; optional term | canonical), add-from-text, reload
  textproc.rs        Persian typography normalization, post-processing (Phase 2)
  inject.rs          insertion modes (SendInput Unicode / clipboard paste with best-effort restore),
                     focus-change guard, failure states, no global Undo, Copy from panel
  platform/win.rs    raw FFI bindings (user32/kernel32/shell32/gdi32),
                     RegisterHotKey + GetAsyncKeyState polling, optional short-lived hook, tray, overlay
  ui.rs / ui/        Win32 GUI, transcript panel, Copy button, settings, help
```

**Key design decisions (settled in v3 review)**

- **Stay native Win32 + minimal deps** (currently only `cpal`); no GUI toolkit so tiny-binary claim holds. Cross-platform only on verified demand.
- **Model residency & latency:** `fa` resident (~120 MB RAM per TinyASR docs; measure actual RSS); `en-fa` lazy; manual mode skips `tinylid`. Microphone stream must be ready before/at keydown; PCM buffered from keydown so a lazy-loaded model never loses the first utterance. Separate "ready to record" from "model ready".
- **Insertion pipeline:** typing and clipboard-paste modes compared in pilot; paste is first candidate for long mixed sentences, not locked default; **no "atomic" claim**. Clipboard paste saves/restores `CF_UNICODETEXT` only as best-effort, and **only if clipboard is unchanged since our paste** — never overwrite user's new clipboard content; rich formats/images/file lists can be lost and are documented; target app may read clipboard asynchronously. On failure/uncertainty: keep text in panel + Copy button + visible notice; **no silent fallback, no automatic re-insertion**. Focus change between recording start and completion aborts insertion and retains text. No auto-send/command execution. Terminals and elevated windows out of pilot scope (manual Copy path documented).
- **Failure detection & recovery:** explicit status states (mic not ready, hotkey not registered, model loading, target changed, insertion unconfirmed); transcript always retained in panel + Copy button; **cancel before insertion** (Esc/Stop) is the primary safety path. **No global Undo** based on Backspace/`Ctrl+Z` in v0.x (same foreground window ≠ same field/caret/edit state; char count ≠ Backspace behavior with ZWNJ/Unicode; `Ctrl+Z` with window check can still revert another edit). Per-destination verified undo only later if a destination's behavior can be verified.
- **Hotkeys & AV heuristics:** `RegisterHotKey` + `GetAsyncKeyState` polling default; avoid global `WH_KEYBOARD_LL`; if hook unavoidable, install only while recording and document. Unsigned exe + synthetic input is classic AV false-positive pattern — README explains behavior transparently; signing triggered by real blocker.
- **Recording indicator:** small click-through always-on-top overlay + optional beep.
- **Hotwords format:** first version one term per line + shared boost 2.0; optional `term | canonical` only if samples require rewriting; no per-term weight contract until verified on vendored tinyasr; no per-app profiles until observed need; add-from-text + single shared list + auto-reload.
- **No background clipboard monitoring.** Learned corrections (v0.4) only via user-approved suggestions in editable in-app transcript.
- **LID routing policy:** only if G1 passes; conservative thresholds; default/fallback `fa`; sticky prior/hysteresis only if validated on ordered sequences; per-session override; status line reports chosen language.
- **Testing:** headless CLI (`file`, `lang`) for CI smoke tests with WAV fixtures; unit tests for resampler, WAV reader, hotwords parser, clipboard guard logic; mixed-sentence manual matrix (8.3) as definition of done.
- **Metrics definitions:** sizes = exe, ZIP, extracted folder (three numbers); latency = ready-to-record, model-ready, key-release-to-insertion; runs = cold, first-English-model-load, warm; all on named hardware.
- **Licensing:** own code **Apache-2.0**; keep `vendor/tinyasr/LICENSE`; `THIRD_PARTY_NOTICES.md` with per-file model provenance (source URL + SHA256) and notices: tinyasr/models Apache-2.0, Silero VAD MIT, YODAS v3 CC-BY 3.0.

---

## 10. Decisions Log & Remaining Questions

### 10.1 Decisions locked after advisor reviews

| # | Decision |
|---|---|
| D1 | Run LID triage spike in week 1 (2–3 days timeboxed) in parallel with Phase 0/1; outcome recorded as promising/inconclusive/rejected; confirmation test (60–90 utterances, 6–8 new speakers) required before shipping LID. |
| D2 | Defer learn-from-corrections to v0.4; first vocabulary UI limited to one-term-per-line + shared boost 2.0 + add-from-text + reload; optional `term | canonical` only if samples require. |
| D3 *(revised in v3)* | **No global Undo in v0.2** (Backspace/Ctrl+Z unreliable across RTL/ZWNJ/Unicode/field state). Primary safety = cancel before insertion + transcript retention + Copy button; per-destination verified undo only later. Recording indicator remains P0. |
| D4 *(refined in v3)* | Compare typing and clipboard paste in pilot; paste first candidate for long mixed sentences, not locked default; **no "atomic" claim**; restore clipboard only if unchanged; failure → keep text + Copy button; no silent fallback/auto re-insertion; focus-change aborts insertion; terminals/elevated windows out of pilot scope. |
| D5 | Prefer `RegisterHotKey` + `GetAsyncKeyState` polling; avoid global `WH_KEYBOARD_LL`; add AV false-positive risk. |
| D6 | Buffer microphone audio from keydown only when mic stream is ready; separate ready-to-record vs model-ready; `fa` resident, `en-fa` lazy, manual mode skips `tinylid`. |
| D7 | LID triage includes current Auto baseline, ordered language-switch sequences, frozen normalization/scoring rules, identifier/casing accuracy separately; primary metric for mixed = text/term quality and fewer manual corrections. |
| D8 | Stay native Win32; no Tauri/cross-platform without real demand. |
| D9 | License: **Apache-2.0**; per-file model provenance verified from original source (URL + SHA256) in THIRD_PARTY_NOTICES. |
| D10 | Add air-gapped/enterprise as second audience, approached via IT/endpoint management with artifact pack (ZIP, component/license list, hash, offline guide, no-network test); honest size claims (exe/ZIP/extracted, ~82 MB models); "no admin install ≠ corporate permission". |
| D11 | Community/portfolio project; GitHub Sponsors only; no revenue model. |
| D12 | Pilot-first: small pilot with Persian devs/writers → real sample as intro post/GIF → TinyASR community + awesome-Persian-Speech → Persian dev groups → winget when package stable → code signing only on a real blocker. |
| D13 | Contribute upstream tinyasr example/showcase after repeatable release; keep vendored pin + notices. |
| D14 *(fixed in v3)* | **Gates are independent:** G1 (LID) rejection/inconclusive does not block Hotwords (G2) or Phase 1; G2 failure does not block G1 if its own evidence passes. Phase 1 parity proceeds regardless. |
| D15 *(new)* | Publish tested-environment matrix instead of "insertion anywhere"; v0.2 scope narrowed to one complete pilot path; defer latch/hands-free, autostart, installer, per-app profiles, auto-stop, snippets until observed need. |
| D16 *(new)* | Underestimated base need: failure detection & recovery without text loss — explicit states + "text ready, copy manually" path prioritized over crash reporting/auto-update/elevated support. |
| D17 *(new)* | Hotwords contract for first version: one term per line + shared boost 2.0 (compare limited boost values 1.5/2.0/3.0); measure no-bias vs bias vs bias+canonicalization, include negative sentences; per-term weights require verifying vendored tinyasr support; per-app profiles deferred until observed need. |
| D18 *(new)* | Metrics reporting: users as counts (4/5 or 5/5 with time/failure cause); insertion attempts/results per app & method; blocking errors (wrong destination, text damage, clipboard loss) defined; hotwords numerator/denominator + manual corrections + false insertions; sizes (exe/ZIP/extracted) and latency (ready-to-record/model-ready/key-release-to-insertion; cold/first-English-load/warm) reported separately on named hardware; stars/downloads/PR are reach metrics, not product value; pilot follow-up asks who returned next week and where still corrected manually. |

### 10.2 Remaining questions for validation / next-round advisors

1. Is the triage sample (24–30 utterances) plus confirmation (60–90 utterances, 6–8 new speakers) the right practical balance for deciding LID? Adjust criteria?
2. Hotwords: which shared boost values and canonicalization rules should be tested first? Should `term | canonical` be published only after the experiment?
3. Insertion: expected failure modes in Word (AutoCorrect/selection), Chrome contenteditable, VS Code editor, Telegram multi-line? Is the declared pilot scope (Notepad, Word, Chrome, VS Code editor, Telegram; terminals/elevated out) right?
4. For a solo part-time developer, is the narrowed v0.2 pilot path small enough? What else would you cut until pilot evidence?
5. Which pilot recruit criteria and channels for Persian devs/technical writers? What enterprise endpoint/IT packaging artifacts are typically required?
6. Are the independent gates G1–G5 and pilot exit criteria adequate? What would you add?
7. Any missing failure-recovery scenario (mic ready, focus change, insertion unconfirmed, clipboard changed)?

---

## 11. Risks & Mitigations

| Risk | Likelihood | Mitigation |
|---|---|---|
| Upstream tinyasr API/model changes break vendor copy | Medium | Pin vendor version; smoke tests; track upstream; contribute showcase upstream |
| Insertion fails or behaves inconsistently across apps (AutoCorrect, selection, contenteditable, terminals, Electron) | High | Published tested matrix; pilot compare typing vs paste; validate logical character order with mixed cases; keep text + Copy button; terminals/elevated out of scope with guidance |
| Clipboard paste loses rich formats / clipboard manager interference / async read by target | Medium | Best-effort save/restore only if clipboard unchanged; never overwrite new clipboard content; document losses (images/file lists/rich formats); keep Copy button; test with Win+V/Ditto if available |
| Wrong-target insertion / prior text damage / clipboard loss | Medium | Focus-change guard aborts insertion; blocking-error definition; no global Undo; cancel-before-insert and text retention; test matrix |
| Hotword false insertion / over-biasing | Medium | Negative-sentence test; limited boost values; numerator/denominator + false-insertion metrics; canonicalization separate measurement |
| Short-utterance LID misrouting / inconclusive triage | Medium | Duration buckets; conservative threshold; default `fa`; sticky tested only on ordered sequences; outcome labels promising/inconclusive/rejected; confirmation test; manual override |
| **AV/Defender false positives** (unsigned exe + synthetic input [+ hook]) | Medium | Avoid LL hook (RegisterHotKey + polling); transparent source/README; minimal hook if unavoidable; signing triggered by real blocker |
| First utterance lost / mic not ready | Medium | Mic-ready state check; buffer from keydown only when stream ready; visible "not ready" status; test hold-to-talk immediately after start |
| SmartScreen warnings on unsigned exe | High | Portable ZIP + SHA256 + README note; signing only after real blocker |
| 82 MB models make repo/clones heavy | High | Models only in Releases; download-on-first-run later only if needed; publish exe/ZIP/extracted sizes honestly |
| Crowded market → low visibility | High | Sharp positioning (fewer manual corrections for technical terms); pilot real-sample content; benchmark numbers; targeted communities; upstream showcase |
| Scope creep (cross-platform, AI, mobile, early latch/autostart/profiles/Undo/learn-loop) | High | Explicit non-goals; narrowed v0.2 pilot path; independent gates; decisions log D1–D18 |

---

## 12. Success Metrics

**Pilot / product (v0.2–v0.3)**
- **Onboarding:** from ZIP to first correct insertion unassisted — report as `4/5` or `5/5` with time and failure reason (5 users find blockers; not a 90% rate estimate).
- **Insertion:** attempts and results reported **per app and per method** (typing vs paste); **zero blocking errors** (insertion into wrong destination, damage to prior text, clipboard loss); average success cannot compensate for total failure in one declared destination.
- **Recovery:** user can cancel before insertion; transcript retained in panel + Copy button after any failure/unconfirmed insertion; no lost text across test matrix.
- **Recording indicator:** visible in all declared target apps while recording.
- **Hotwords:** numerator/denominator term accuracy; relative error reduction vs no-bias baseline (numerator/denominator); manual correction count; false-insertion count on negative sentences. 20-term list is a screening test, not a general claim.
- **LID:** outcome labels (promising/inconclusive/rejected); report routing accuracy per bucket, WER/CER + error counts + absolute/relative deltas; short Persian and mixed text analyzed separately; confirmation set (60–90 utterances, 6–8 new speakers) only if promising.
- **Latency (named hardware, separate numbers):** ready-to-record ≤ 1.5 s target; model-ready; key-release-to-insertion; runs = cold / first English model load / warm.
- **Sizes (three separate numbers):** exe (~2 MB), ZIP download (~85 MB expected), extracted folder.
- **Memory:** manual-mode RSS ≤ 150 MB target and ≥ 30% lower than both-models-loaded baseline (verify against TinyASR baseline).
- **Pilot retention:** volunteer follow-up — who returned next week for a real task, and in which destination they still had to correct manually.

**Adoption / community (reach & participation, not product value)**
- Realistic 30★ / strong 100★ in first 3 months; ≥ 100 downloads/month; ≥ 5 external issues; ≥ 3 external contributions; ≥ 3 upstream/community mentions — tracked separately from the user-value metrics above.

---

## 13. Timeline Summary

| Release / milestone | Window | Headline |
|---|---|---|
| v0.1.0 | 1–2 days | "Clean, downloadable preview" (repo/ZIP audit + per-file model provenance + README + Releases + clean-Windows ZIP test) |
| Validation sprint (Phase 0.5) | Week 1, 2–3 dev-days (parallel) | LID triage (promising/inconclusive/rejected) + hotword bias experiment + insertion dry-run + interviews |
| v0.2.0 | ~2–3 weeks part-time | "One reliable pilot path" (declared tested targets, failure states + retain text/Copy, cancel, indicator, polling hotkey, lazy load + mic-ready buffer; no global Undo) |
| LID confirmation (if promising) | ~1 week | 60–90 utterances, 6–8 new speakers before shipping routing |
| v0.3.0 | ~3–4 weeks later | "Fewer corrections for technical terms" (Hotwords independent gate; LID only if G1 passes; benchmark + Persian text layer) |
| v1.0.0 | ~1–2 weeks later | Pilot-first launch: portable ZIP + README/GIF + communities; installer/winget/signing per real blockers; enterprise pack via IT |
| v0.4.0 (optional) | Post-validation | Learn-from-corrections, per-destination verified Undo, per-term weights/profiles if demanded, voice commands |

---

## 14. Immediate Next Actions

1. **Ship Phase 0 first (1–2 days):** isolate git repo, audit actually staged files and ZIP contents for personal settings/audio, verify per-file model provenance & licenses from original sources, add Apache-2.0 LICENSE + THIRD_PARTY_NOTICES, bilingual README, test full ZIP on clean Windows, publish v0.1.0 preview + `SHA256SUMS.txt`.
2. **Run validation sprint in parallel this week (Phase 0.5):** freeze normalization/scoring rules; run LID triage with current Auto baseline + ordered language sequences; record promising/inconclusive/rejected; run hotword bias experiment (no-bias / bias / bias+canonicalization, limited boosts, negative sentences); insertion dry-run in order Notepad → Word → Chrome (textarea/contenteditable) → VS Code editor → Telegram message field; 8–10 interviews with actual failure samples.
3. **Start v0.2 narrow pilot path immediately** (does not wait for LID): one primary recording mode via polling hotkey, mic-ready check + audio buffer, indicator, cancel-before-insert, focus-change abort, tested-environment insertion, failure states + text retention + Copy button; no global Undo, no latch/autostart/installer/profiles yet.
4. **Keep gates independent:** rejecting/inconclusive G1 (LID) does not block G2 (Hotwords) or Phase 1; G2 failure does not block G1; if LID promising, confirmation test (60–90 utterances, 6–8 speakers) before shipping.
5. **Pilot first, then launch:** small pilot with Persian-speaking devs/technical writers → real sample as intro post/GIF → TinyASR community + awesome-Persian-Speech + Persian dev groups → winget when stable → signing only on a real blocker; enterprise via IT/endpoint management with the artifact pack (ZIP, component/license list, hash, offline guide, no-network test result).
6. **Record evidence outcomes** in this document (append result notes to Section 10) before the next advisor round.

---

## Appendix A — Sources

- TinyASR: https://github.com/dkaraush/tinyasr (Apache-2.0; models Apache-2.0; Silero VAD MIT; YODAS v3 CC-BY 3.0)
- VoxaLocal: https://github.com/amirrezamortazavifard/VoxaLocal
- dictor-fa: https://github.com/Nassami1/dictor-fa
- SayTo: https://github.com/CycleSeeker/SayTo
- choghok: https://github.com/ohmydevops/choghok
- Walkie: https://github.com/Recoba86/Walkie
- cloudict: https://github.com/farshad-zamani/cloudict
- MH-Speech-to-Text: https://github.com/mhajloo/MH-Speech-to-Text
- sayra: https://github.com/Aryan-mor/sayra
- nevisa: https://github.com/mrebrahimi16/nevisa
- Handy: https://github.com/cjpais/Handy
- VoiceInk: https://github.com/Beingpax/VoiceInk

---

## Appendix B — Change Log & Advisor Feedback Disposition

### v1 → v1.1 (editorial pass / advisor #2 edits)
- Added Contents list; updated TinyASR stars to 7.6k; M3 note "exe only — models ship separately"; fixed priority matrix; simplified LID rule; noted Phase 2 refactor split; added Section 14 Immediate Next Actions.

### v1.1 → v2 (round-1 advisor review)
- Validation moved early (Phase 0.5); moat priority reordered; simple Hotwords first; learn-from-corrections deferred to v0.4; dual-mode insertion; polling hotkey instead of LL hook; lazy-load audio buffering; LID duration buckets/sticky prior; honest size messaging; air-gapped second audience; Apache-2.0; Sponsors only; launch order; upstream showcase; expanded risks and metrics.

### v2 → v3 (round-2 advisor review — this revision)
- **Gates decoupled:** new independent gates G1 (LID) and G2 (Hotwords) + G3–G5; split Phase 2 into 2A (technical vocabulary, independent) and 2B (language routing, gated). Fixed contradiction in Sections 5/6/8/14 and rewrote D14: rejecting M1 does not stop M2; inconclusive LID → keep simple fa + manual English, proceed with Hotwords.
- **Global Undo removed from v0.2** (D3 revised): Backspace/`Ctrl+Z` based Undo unreliable across window/field/caret, RTL/ZWNJ/Unicode and prior edits. Replaced with **cancel before insertion + transcript retention + Copy button**; per-destination verified Undo only later (Phase 4).
- **Tested-environment matrix replaces "insertion anywhere"** (D15): Notepad, Word (selection/AutoCorrect), Chrome textarea & contenteditable separately, VS Code editor, Telegram message field; terminals and elevated windows out of pilot scope with manual Copy path; verify logical character order; include ZWNJ, Persian+`snake_case`, digits, parentheses, selected-text replacement; focus change aborts insertion; no auto-send/command execution; no silent fallback/auto re-insertion.
- **Clipboard paste wording corrected** (D4 refined): paste is first candidate for long mixed sentences, not locked default; word "atomic" removed; best-effort restore only if clipboard unchanged; never overwrite new clipboard content; document loss of rich formats/images/file lists.
- **Hotwords first contract simplified** (D17): one term per line + shared boost 2.0; compare limited boost values; no `term | weight | canonical` contract now; optional `term | canonical` only if samples require; per-term weights require verifying vendored tinyasr; per-app profiles deferred until observed need; experiment includes negative sentences and measures manual corrections/false insertions.
- **LID protocol refined:** added current Auto baseline; 24–30 utterance triage with promising/inconclusive/rejected labels; confirmation test 60–90 utterances / 6–8 new speakers before shipping if promising; ordered language-switch sequences for sticky; freeze normalization/scoring rules; mixed primary metric = text/term quality + identifier/casing accuracy; report error counts and absolute deltas; short-Persian/mixed regressions checked separately; inconclusive → keep fa + manual English, no Hotwords block.
- **Failure detection & recovery elevated** (D16): explicit states + "text ready, copy manually" path prioritized over crash reporting/auto-update/elevated support.
- **v0.2 narrowed** to one complete pilot path: one primary recording mode, indicator, cancel, first-utterance retention, reliable insertion in declared targets; latch/hands-free, autostart, installer, per-app profiles, auto-stop, snippets deferred until observed need; "from keydown" tied to mic stream ready.
- **Phase 0 strengthened:** staged/ZIP audit for personal settings & sample audio; per-file model provenance/license verification (source URL + SHA256); test full ZIP on clean Windows.
- **Pilot-first distribution & enterprise path:** pilot with Persian devs/writers → real-sample GIF/post → upstream example after repeatable release → Persian communities → winget when stable → signing only on real blocker; enterprise via IT/endpoint management with artifact pack (ZIP, component/license list, hash, offline guide, no-network test); "no admin install ≠ corporate permission".
- **Metrics rewritten** (D18): counts instead of percentages for 5-user onboarding; per-app/per-method insertion reporting; blocking errors defined; hotwords numerator/denominator + manual corrections + false insertions; separated sizes (exe/ZIP/extracted) and latency (ready-to-record/model-ready/key-release-to-insertion; cold/first-English-load/warm on named hardware); reach metrics separated; volunteer pilot retention follow-up.
- **Validation section expanded:** 8.1 LID triage/confirmation, 8.2 hotword experiment, 8.3 insertion matrix, 8.4 gates table (independent), 8.5 pilot exit criteria; new Section 10.1 D15–D18 decisions; risks updated (wrong-target, clipboard rich-format loss, hotword false insertion, mic-ready/first-utterance, AV false positives); roadmap/timeline/immediate actions aligned.

### v3 → v0.2 pilot fixes (30 Dec 2026 — implemented after user feedback; does not change gates)

- **Hotword boost amended (supersedes 2.0 in D17/M2/§8.2 for the shipped pilot):** shipped shared boost is **1.3** (tinyasr upstream `DEFAULT_CONTEXT_SCORE`), matching the revised §8.2 comparison set (1.3/1.5/2.0/3.0). Screening with a file containing `Windows` showed boost 2.0 and 1.5 turned a truncated negative sentence's "water" into "windows", while 1.3 kept "water" and still hit 12/12 synthetic technical terms in the G2 screen (`docs/VALIDATION_RESULTS.md` §5).
- **Windows removed from built-in/example hotwords:** the models already recognize "Windows" without biasing (synthetic probes decoded "Windows 11.", "I installed Windows on this computer." at boost 0 and with bias). The user's real-mic repeated-Windows case was not reproduced synthetically; both mitigations (lower boost + no default "Windows") are shipped, and users may still add `Windows` to their own `hotwords.txt`.
- **Live preview while recording:** GUI manual Fa/En modes stream audio into a tinyasr `Session` to append partial words to the panel; on release, the validated batch full-context pass still produces the final text. Auto previews with the resident Persian model and keeps final TinyLID routing unchanged (one pass after recording). Streaming preview is UX-only and is not an additional validation gate.
- **Bottom hint visibility:** main window outer size now computed with `AdjustWindowRectEx` from the 840×660 logical client layout, so the bottom hint row is no longer clipped by the title bar/frame; hint text shortened.

### Pure Persian default and language choices (30 Dec 2026 - implemented after user feedback; does not change gates)

- **Four language modes:** Auto (default; TinyLID still makes one pass per recording and now routes Persian to Pure Persian and English to English-only), **Pure Persian** (default Persian, e.g. Windows -> ویندوز with no Latin letters, digits/punctuation kept), **Persian + inline English** (optional auxiliary mixed mode with the old Latin-term behavior and active hotwords), and **English-only**. Legacy `lang=fa` settings now map to `fa_pure`; mixed mode is saved explicitly as `lang=fa_mixed`.
- **Pure Persian output layer:** the fa model output passes through a new deterministic transliteration module (`src/translit.rs`: curated technical/brand dictionary + conservative English-spelling fallback). Hotword bias and Latin canonicalization are disabled in this mode because they could push the model toward Latin output; the transliteration layer owns spelling. This is a UX/typing mode, not a new accuracy gate; real-mic Persian speech with English loanwords still requires human retest.
- **Preview consistency:** manual Pure Persian and Auto previews apply the same pure-Persian layer; the final batch pass on release remains authoritative and in Auto still decides Persian (pure) vs English. Mixed and English modes keep the existing text layer and hotword behavior.
- **Tests:** unit tests now 26 (added transliteration dictionary/fallback/no-ASCII property, pure output layer ignoring canonical hotwords, pure live-preview transliteration, config legacy fa -> pure vs explicit mixed); CLI smoke/GUI smoke and release audit rerun.
