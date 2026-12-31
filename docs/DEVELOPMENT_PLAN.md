# fa-en-dictation — Product & Development Plan

**Status:** v4.2 — coherence, Auto-mode safety, and dual-script vocabulary revision (31 Dec 2026)
**Date:** 31 December 2026
**Product:** Windows desktop dictation app for Persian ↔ English, fully offline, built on TinyASR
**Supersedes:** v4.1 (30 Dec 2026). v4.1 superseded v3 and incorporated the advisor v4 compounding-advantage rewrite; v4.2 resolves the issues found in the v4.1 review (Appendix B).
**Repository:** public GitHub repository https://github.com/maz557/fa-en-dictation (branch `main`). **v0.2.3 is the current public pilot release** (portable ZIP + optional per-user installer in Releases; v0.2.3 = v0.2.2 + per-user installer/autostart/screenshots), verified on 31 Dec 2026. Publication is therefore **done**; what remains pending is human validation (G1a/G0/G3/G4), a clean-Windows VM test, and third-party benchmark rerun (G5).

**Revision history:** v1 (initial draft) → v1.1 (editorial pass) → v2 (advisor review round 1) → v3 (advisor review round 2 + v0.2 pilot fixes) → v4 (advisor rewrite: compounding advantage strategy) → v4.1 (v4 adapted to the implemented workspace) → **v4.2 (this document: review fixes — one center of gravity, Auto-mode safety, dual-script vocabulary, split v0.3)**

**What changed in v4.2, in one paragraph:** v4.1 was strategically right but had two centers of gravity: the innovation thesis targeted mixed Persian–English technical dictation, while the default Auto path delivers Pure Persian output in which the headline vocabulary and grammar features are disabled or undefined. v4.2 resolves this with **dual-script vocabulary**: every personal term carries a Latin canonical form for Mixed/English modes and an approved Persian display form for Pure Persian, so project vocabulary (A1) and correction learning (A3) compound in **both** scripts instead of only in the optional mixed mode. It also treats the shipped Auto mode as a safety issue in its own right — the synthetic screen misrouted 4/4 English fixtures to Persian, so Auto may not remain an unqualified fresh-install default until a human routing test passes (new sub-gate G1a, decision D26); the fresh-install default becomes Pure Persian with an explicit first-run mode choice, existing user settings preserved. G0 now measures Pure and Mixed users as separate segments with a pre-registered rule for choosing the primary segment. v0.3 is split into **v0.3.0 (A1 + A3 minimum)** and **v0.3.1 (A2 identifier grammar, after real pilot samples)**; the benchmark (A4) gains a Pure Persian segment, consent/licensing rules, and no longer blocks a release. The G3 insertion matrix gets explicit attempt denominators, A1 extraction precision gets an operational definition, residual secret risk in allowlisted files is stated honestly, and an opt-in local pilot-stats export replaces the measurement blindness that no-telemetry would otherwise cause. Finally, v4.2 corrects v4.1's internal contradictions: the repository and v0.2.1 pilot release **are** public, the ZIP download is ~73.2 MB (not ~85 MB), and Auto is the current shipped default mode whose Persian output is Pure Persian — two different facts that v4.1 blurred.

**Contents:** 1 Executive Summary · 2 Product Snapshot · 3 Competitive Landscape · 4 What Is and Is Not a Moat · 5 Competitive Advantage Strategy · 6 The Three Innovation Bets (specifications) · 7 Roadmap · 8 Prioritization & Non-Goals · 9 Validation Plan & Gates · 10 Architecture Notes · 11 Decisions Log & Open Questions · 12 Risks · 13 Success Metrics · 14 Timeline · 15 Immediate Next Actions · Appendix A: Sources · Appendix B: Change Log

---

## 1. Executive Summary

### Positioning statement

> *"Offline Persian dictation for technical text containing English terms — in Pure Persian script (no Latin letters) or as mixed Persian–English sentences with tool names, identifiers and acronyms — with fewer manual corrections. It learns your project's vocabulary from your own files in both scripts, understands spoken identifiers, and remembers the corrections you approve. A ~2.2 MB native Win32 executable with no runtime (~73 MB portable ZIP including the ~82 MB model bundle), fully air-gappable."*

### What success means for the user

The win condition is **not** how often the app detects the right language, and not raw WER. It is **how many fewer times the user has to correct tool names, identifiers, acronyms, and casing** — and how many seconds that saves per dictation. Small package size and offline operation are reasons to try the product. **Reduced manual correction is the reason to come back. A vocabulary that already knows the user's project is the reason to stay.**

### The problem with the current market

TinyASR made small, accurate, on-device Persian/English ASR accessible to everyone. A wave of Persian/English offline dictation apps appeared in Nov–Dec 2026 (VoxaLocal, dictor-fa, Walkie, nevisa, SayTo, and others). Model accuracy is now a commodity. Every competitor can ship insertion at cursor, a hotkey, a history list, and a hotword file. Differentiation must therefore come from something that **accumulates**: personal data the user has built up, habits formed around a workflow, and public authority over how this niche is measured. Features alone will be copied; accumulated personal vocabulary and trust will not be copied as easily.

### Our thesis

Existing competitors optimize for "general offline dictation". None owns the specific job of a **Persian-speaking developer or technical writer dictating mixed Persian–English text with code identifiers, tool names, and acronyms**. We will win it with one reliable path and three compounding bets, delivered in order of risk and value:

1. **One reliable pilot path (shipped in the public v0.2.1 pilot; human validation next):** record (with mic-ready check) → indicator → cancel → keep first utterance → insert into a **published list of tested destinations**, with clear failure states and text retention (manual Copy) when insertion fails or is unconfirmed. No global Undo promises. This is table stakes, not a moat — but without it nothing else matters. Four language modes ship: Auto, Pure Persian (no Latin letters), Persian + inline English, and English-only. **Terminology, used consistently in v4.2:** Auto is the currently shipped default *mode*; Pure Persian is the Persian *output* Auto produces and the default Persian mode. v4.2 changes the fresh-install default (D26) because Auto's language routing is unproven on human speech.
2. **Project-aware automatic vocabulary, in both scripts (the headline innovation):** the user points the app at a project folder; the app extracts identifiers, package names, tool names, and acronyms from local files — fully offline — ranks them, proposes a Persian display form for each, and after user review feeds them into ASR context biasing, Latin canonical casing (Mixed/English), and the personal transliteration dictionary (Pure Persian). Nobody maintains a hand-written hotword list. Everybody has a project folder. This turns personalization from a chore into a one-click demo — in whichever script the user writes.
3. **Spoken-identifier grammar:** deterministic, predictable conversion of spoken forms into written identifiers — snake_case, camelCase, PascalCase, kebab-case, dotted paths, file paths, version numbers, and canonical acronym casing (API, JSON, SQL). ASR alone cannot solve this; a small, transparent rule layer can.
4. **Transparent correction flywheel:** when the user fixes a term, one click (or one keystroke) approves adding it — with its Latin canonical form and/or its approved Persian spelling — to their personal vocabulary. A correction made in Pure Persian teaches the Persian spelling; a correction made in Mixed mode teaches both forms. No background clipboard monitoring, no silent learning. Each approved correction makes the next dictation better and raises the cost of switching to a competitor that starts from zero.

Supporting asset:

5. **A public benchmark for mixed Persian–English technical dictation**, scored primarily by **manual corrections required**, not only WER. Whoever defines how this niche is measured earns the community's reference point, upstream attention, and a permanent reason for competitors' users to check our numbers.

Optional, gated, and explicitly **not** part of the core promise:

6. **Utterance-level language routing and/or dual-hypothesis fusion** — only if experiments prove a material reduction in corrections on mixed text (Section 9.1). Routing mainly helps purely English sentences; the wedge is mixed text, which stays with the `fa` model either way.

### What this plan deliberately stops claiming

- A ~2.2 MB executable is not a moat when the portable ZIP download is ~73.2 MB and a competitor ships a single ~36 MB exe. Report sizes honestly; do not lead with exe size.
- A hand-maintained hotword file is not a moat. It is a mechanism. The moat is where the vocabulary comes from and how it grows.
- Pure Persian transliteration is a valuable UX default and a quality feature, but the built-in dictionary is deterministic and copyable; it is foundation, not a moat. What can compound is the **personal** layer on top of it: project-derived and correction-approved Persian spellings (dual-script vocabulary, Section 6). Do not claim competitors lack a pure-Persian output mode without checking their actual output first.
- Reliability is not a moat. It is the price of entry — and the foundation of trust.
- Air-gapped enterprise is not a second audience for a solo part-time project. It is an opportunistic path if an organization arrives with a concrete need (Section 7, Phase 3).

### What is still open

See Section 11.2. The largest open question is demand and retention: do Persian-speaking technical users dictate often enough, and return in week two without being reminded? That gate (G0) now sits above all feature gates.

---

## 2. Current Product Snapshot (public v0.2.3 pilot, 31 Dec 2026)

> This table records what exists in the **public v0.2.3 pilot release**. Facts below were checked against the public repository README on 31 Dec 2026; anything not publicly verifiable is marked as local/manual. v0.2.3 = v0.2.2 + optional per-user Inno Setup installer (no admin; optional autostart via HKCU Run), in-app autostart checkbox, real UI screenshots in README; D26 fresh default Pure Persian + first-run chooser, Auto labelled experimental, existing settings preserved.

| Area | Current state |
|---|---|
| Language / stack | Rust (edition 2024), one external dependency (`cpal`), raw Win32 FFI GUI (no GUI toolkit), ~3.3k lines in `src/` (excluding vendored tinyasr) |
| ASR engine | Vendored `tinyasr` (Apache-2.0, upstream dkaraush/tinyasr), CPU-only, INT4 Zipformer models |
| Models | `fa.tzf` (40.1 MB; Persian with inline English), `en-fa.tzf` (34.6 MB; English), `tinylid.bin` (4.4 MB; 78-language LID), `silero_vad.onnx` (2.2 MB), `tinypar.tpar` (0.8 MB). Total **82,189,879 bytes** (≈ 82.2 MB decimal / 78.4 MiB); models not committed |
| Binary size | Release exe **2,183,168 bytes** (~2.18 MB decimal / 2.08 MiB); portable ZIP ≈ 73.2 MB; extracted tree ≈ 84.7 MB (22 files incl. docs/assets); exact ZIP size/SHA-256 in the Release / `dist/SHA256SUMS.txt` |
| Modes | GUI (default), `live`, `file <wav>`, `stream <wav>` (dev preview timing), `lang <wav>`, `bench` |
| Language handling | **Four modes:** Auto (default; TinyLID runs once per recording, p_en ≥ 0.65 → English-only else Pure Persian), **Pure Persian** (default Persian output: fa model + `src/translit.rs` Latin→Persian transliteration, no Latin letters, digits/punctuation preserved, hotword bias/canonical disabled), **Persian + inline English** (mixed mode: curated Persian-script glossary restored to canonical Latin via `src/mixed.rs`, ASCII digits, hotwords enabled, ambiguous homographs untouched), English-only. Legacy `lang=fa` maps to `fa_pure`; mixed is `lang=fa_mixed`. **Auto routing is shipped but unproven on human speech:** the synthetic screen misrouted 4/4 English fixtures to Persian (p_en 0.31–0.58 < 0.65; Auto WER 0.4565 vs always-en 0.1957). Per-utterance routing (X1) is unshipped. See D26/G1a |
| Hotwords | `hotwords.txt` one term per line, optional `term | canonical`; file entry overrides built-in same case-insensitive key; first line wins within a file; shared boost **1.3** (tinyasr upstream default). `Windows` removed from built-in defaults/example. Pure Persian ignores hotwords by design. No project vocabulary or correction learning yet |
| Live preview | Shipped: streaming tinyasr `Session` appends partial words while recording; Auto and Pure Persian previews use pure-Persian transliteration; final batch full-context pass on release is authoritative. Real-mic preview/latency still manual |
| Insertion & safety | Implemented: hold-to-talk `Ctrl+Alt+Space` (RegisterHotKey + GetAsyncKeyState polling, no global hook), button start/stop, Esc cancel, recording indicator overlay, optional beep, focus-change guard before/during insertion, Paste (best-effort guarded clipboard restore), Unicode typing, Clipboard-only, failure states, read-only transcript panel + Copy/Clear, tray + single instance, lazy `en-fa` loading, mic pre-roll, DPI-aware window with fixed bottom hint. **Manual G3 insertion matrix not yet run** |
| GUI | Native Win32 Persian RTL UI, microphone picker, settings persisted to `settings.txt`, help window, full guide |
| Tests / artifacts | **35 unit tests pass** (incl. mixed-glossary, D26 first-run and autostart tests); CLI smoke and GUI startup/single-instance smoke pass; installer silent-install plus installed-app smoke; extracted-ZIP audit pass; synthetic hotword screen (bias 1.3 WER 0, 12/12 terms; negative clean) and LID screen (inconclusive, Auto misrouting) recorded. Timings are single-machine and variable: GUI startup-to-ready 1488 ms (existing settings) / 2242 ms (fresh first-run dialog) in v0.2.3 tests (837–2242 ms observed) — **first-run above the ≤1.5 s target**; RSS 67.2 MB manual / 111.8 MB both models+LID. **Human G0/G3/G4 and formal human G2/G6/G7/G8 not run** |
| Packaging | **Published:** public GitHub repository (`main`), v0.2.0–v0.2.3 Releases with portable ZIP + per-user installer + SHA-256, Apache-2.0 LICENSE, THIRD_PARTY_NOTICES with per-file model hashes, bilingual README, guide, CHANGELOG, CI workflow, `scripts/build-release.ps1`, audited portable ZIP; `dist/`, `models/`, `samples/`, personal `settings.txt`/`hotwords.txt` are gitignored. Authorship/AI-assistance and TinyASR model provenance are disclosed in the README. **Clean-Windows VM test not yet run** |
| Gaps | No project-aware vocabulary (A1), spoken-identifier grammar (A2), correction flywheel/editable transcript (A3), or public corrections benchmark (A4); no formal human validation for G0/G3/G4; Auto routing unproven on human speech; startup-to-ready above target in final local runs; no installer/code signing |

**Known evidence caveat:** the 12/12 hotword screen is synthetic (4 TTS sentences, 46 reference words). The real-mic repeated-"Windows" case was not reproduced synthetically; shipped mitigation is boost 1.3 + `Windows` removed from defaults, pending user retest. Pure-Persian transliteration is deterministic but approximate for unseen words; real Persian speech with English loanwords needs a human microphone retest. Synthetic results are a screen, not a claim.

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

### Read of the landscape

- The "offline Persian–English dictation on Windows" slot is crowded. Several competitors already ship installers, direct insertion, auto language handling, history, and polished READMEs. Catching up is necessary and insufficient.
- **Copy-time test:** for every claimed advantage, ask how long a competent competitor needs to copy it. Insertion, hotkey modes, history, replacement rules, a hotword file, a Persian normalizer, and a small binary are all copyable in days to a few weeks. None of them, alone, is a strategy.
- What competitors do **not** have today, and cannot copy instantly because it depends on the individual user:
  1. A vocabulary derived automatically from the user's own project files.
  2. A personal correction history that has already taught the app this user's terms and canonical forms.
  3. A spoken-identifier grammar tuned for Persian speakers dictating code-adjacent text.
  4. A public, correction-based benchmark that defines quality for this niche.
- General-purpose Handy is the biggest threat for undifferentiated users; we do not compete head-on with it. TinyASR upstream is both dependency and distribution channel: an upstream example/showcase is worth more than another feature.

---

## 4. What Is and Is Not a Moat

v3 listed six moats (M1–M6). v4 reclassifies them honestly. A moat must pass at least one of four tests: **(a)** it accumulates per-user data or habit, **(b)** it creates switching cost, **(c)** it owns a distribution or authority position, or **(d)** it rests on an asset competitors cannot obtain quickly. Everything else is table stakes or marketing — still worth doing, but not a strategy.

| v3 item | v4 classification | Reasoning |
|---|---|---|
| M1 Utterance-level bilingual routing | Optional experiment | Helps mainly pure-English utterances; the wedge is mixed text, which the `fa` model already handles with inline English. nevisa already switches language mid-recording. Copyable. |
| M2 Technical vocabulary (manual hotword file) | Mechanism, not moat | `set_context_phrases` is an upstream TinyASR feature. A one-term-per-line file is copyable in days and most users will not maintain it. It becomes a moat only when the vocabulary is generated from the user's project and grown by approved corrections. |
| M3 Provably tiny footprint | Marketing multiplier | Users experience the ~73.2 MB ZIP download, not the 2.17 MB exe. dictor-fa's single ~36 MB exe is arguably the better user-facing story. Report three sizes honestly; do not lead with exe size. |
| M4 Reliable pilot path & recovery | Table stakes / trust foundation | Insertion, cancel, indicator, failure states, and text retention are the price of entry. Doing them exceptionally well builds trust, which compounds — but the features themselves are copyable. |
| M5 Persian text quality layer | Table stakes, cheap quality win | VoxaLocal already ships a Persian typography normalizer. Our Pure Persian transliteration layer is a strong default and copyable quality win, not a structural moat. |
| M6 Simplicity & trust | Trust foundation | Offline, no telemetry, plain-text config, portable, checksums, Apache-2.0. Required for adoption; differentiates against cloud/AI-polish hybrids, not against the offline field. |

**Conclusion:** v3's plan, executed perfectly, produces a good product in a crowded field with no structural reason to win. v4 therefore moves the deferred compounding capabilities to the center and treats v3's moats as the foundation they actually are. As of v4.2, the v0.2.x pilot foundation, live preview, four language modes, and mixed-mode glossary are built and public; the remaining strategic gap is the compounding layer (A1–A4), now dual-script.

---

## 5. Competitive Advantage Strategy

### 5.1 The advantage stack

| Layer | What it is | Why it is defensible | Status (v4.2) |
|---|---|---|---|
| **A1 Project-aware automatic vocabulary (dual-script)** | User selects a project folder; app extracts and ranks identifiers, package/tool names, and acronyms from local files, fully offline, proposes a Persian display form per term, and after review feeds ASR biasing + Latin canonical casing (Mixed/English) + personal transliteration dictionary (Pure Persian) | Personal to each user's codebase **and** script preference; zero-maintenance personalization; switching means losing a vocabulary that already knows your project in both scripts; demo-able in 30 seconds | **Not built.** Core bet for **v0.3.0**, gated by G2/G6; timeboxed spike next |
| **A2 Spoken-identifier grammar** | Deterministic conversion of spoken forms to snake_case / camelCase / PascalCase / kebab-case / dotted and file paths / versions / canonical acronym casing | Solves a problem ASR structurally cannot; tuned to Persian speakers dictating identifiers; predictable and testable; every rule earned from real correction samples | **Not built.** Core bet for **v0.3.1**, after pilot samples exist; gated by G7. Active only in Mixed/English modes; disabled in Pure Persian to keep its no-Latin guarantee |
| **A3 Transparent correction flywheel (dual-script)** | One-click/keystroke approval turns a user's fix into a personal vocabulary entry with Latin canonical form and/or approved Persian spelling; visible, editable, exportable plain-text store | Accumulates per-user data and habit in whichever script the user writes; the app measurably improves for that user; a competitor starts from zero. Transparency (no clipboard monitoring, no silent learning) is a trust differentiator | **Not built.** Core bet for **v0.3.0** (minimum: editable transcript + "Remember this term"); gated by G8. Explicit approval only |
| **A4 Public correction-based benchmark** | Open corpus + scoring script with **two segments — Mixed and Pure Persian**; primary metric = manual corrections; secondary = WER/CER, term accuracy, false insertions, latency, sizes | Authority and distribution asset; defines quality for the niche in both scripts; upstream/community reference point; hard to copy retroactively | **Not built.** Harness + protocol with v0.3.0; public corpus when consent/licensing is complete; **never blocks a release** |
| **F1 Reliable pilot path** (foundation) | Mic-ready check, indicator, cancel-before-insert, focus-change abort, tested-environment insertion matrix, text retention + Copy, explicit failure states | Trust foundation; "never loses your text; never types into the wrong window" | **Shipped in public v0.2.2 pilot**; manual insertion matrix G3 still pending, so reliability is implemented but not yet human-validated |
| **F2 Persian text quality** (foundation) | ZWNJ/half-space normalization, digit policy, spacing, punctuation; toggleable; plus default **Pure Persian** Latin→Persian transliteration layer | Cheap, noticeable quality; parity with VoxaLocal's normalizer; Pure Persian is a copyable UX default, not a moat | **Shipped in v0.2.2:** `normalize_persian` + `src/translit.rs` (curated dictionary + fallback, no Latin output) + `src/mixed.rs` glossary restoration; spacing/punctuation polish and real-mic acceptance pending |
| **F3 Simplicity & trust** (foundation) | Offline, no telemetry, plain-text config/vocabulary, portable, reproducible build, checksums, Apache-2.0, per-file model provenance, disclosed AI assistance | Adoption requirement; required if an air-gapped organization ever arrives | **Shipped publicly in v0.2.2** (repo, Releases, README/LICENSE/THIRD_PARTY_NOTICES/CI/audited ZIP); clean-Windows VM test and third-party rerun (G5) pending |
| **X1 Language routing / fusion** (experiment) | Per-utterance routing (`tinylid`) or parallel `fa` + `en-fa` decoding with hypothesis selection by vocabulary/identifier score | Only an advantage if it materially reduces corrections on **mixed** text; otherwise complexity without payoff | **Unproven:** small LID screen was inconclusive (Auto misrouted 4/4 synthetic English TTS to fa). Hard-timeboxed; G1b must show a material mixed-text effect. Shipped Auto safety is G1a/D26 |

**One center of gravity (v4.2): dual-script vocabulary.** v4.1's unresolved tension was that the default Persian output (Pure Persian) disabled the very features meant to differentiate the product. v4.2 resolves it by making the personal vocabulary dual-script. Each entry can carry: recognized/spoken forms, a **Latin canonical form** (used in Mixed/English), and an **approved Persian display form** (used in Pure Persian) — e.g. `GitHub | گیت‌هاب`, `FastAPI | فست‌ای‌پی‌آی`. Project scanning proposes both forms for review; correction approval in Pure Persian teaches the Persian spelling, in Mixed mode it teaches both. Pure Persian output still contains no ASCII Latin letters, and A2 identifier grammar remains Mixed/English-only because its output is Latin identifiers. The result is one compounding asset serving both segments, instead of a mixed-mode feature set bolted onto a pure-mode default. G0 measures the Pure and Mixed segments separately and decides, by a pre-registered rule (Section 9.5), which segment is primary for positioning and roadmap weight; until then, neither segment is silently assumed to be the product.

**Auto-mode safety (v4.2, D26):** Auto is shipped and currently the default mode, but its routing is unproven on human speech and failed the synthetic English screen 4/4. An unproven router may not be the unqualified fresh-install default. Shipped in v0.2.2 as a defect/safety fix to the frozen pilot: fresh installs default to **Pure Persian** with a first-run mode choice showing example outputs in Pure, Mixed, and English, Auto is labeled experimental, and existing users' saved settings are preserved. Auto returns as a recommended default only if the human routing test (G1a) passes.

### 5.2 Delivery order

1. **Validate the now-safe public pilot:** v0.2.2 Auto-default fix (D26) is shipped; run the human G1a routing test, basic G3 insertion checks with explicit denominators (Section 9.3), and clean-Windows VM ZIP test. Fix real defects only; no feature expansion.
2. **Validate demand by segment:** G0 interviews and pilot with Pure and Mixed users measured separately; G4 message test per segment; G2 human bias screen; real-mic Pure Persian and repeated-Windows retests.
3. **Spike A1 first (2–3 dev-days):** dual-script project-vocabulary extractor on 3–5 real repositories; falsify against hand-written hotwords (G6) and measure extraction precision with the operational definition in Section 9.2. A2 grammar design waits for real pilot identifier samples; do not invent spoken marker forms in advance.
4. **Ship v0.3.0:** A1 dual-script project vocabulary + A3 minimum (editable transcript + "Remember this term" + origin-tagged dual-script store merged with `hotwords.txt`) + benchmark harness/protocol. This is the first release with a defensible advantage story.
5. **Ship v0.3.1:** A2 identifier grammar (Mixed/English) once pilot samples define its marker forms (G7); publish the A4 corpus when consent/licensing is complete.
6. **X1 per-utterance routing/fusion only if G1b passes** with a material mixed-text effect. G1a (shipped Auto safety) is separate and mandatory.
7. **Deferred/backlog:** global Undo (per-destination verified only), per-term weights, per-app profiles, latch/hands-free, autostart, installer as main-path requirement, filesystem watching, cross-platform, AI polish, history/SQLite, snippets, voice commands beyond identifier grammar, cloud vocabulary sync.

### 5.3 Positioning discipline

- For the v0.2.x public pilot: lead honestly with **Pure Persian output + optional mixed Persian/English + safe insertion/no lost text**, warn that Auto is experimental until G1a passes, and do not claim it is already personalized. Do not claim Pure Persian output is unique to this app without checking competitors' actual output.
- For v0.3.0+: lead with a **correction outcome on a real sentence in the primary segment's script** (decided by G0), ideally a GIF: dictate a Persian sentence containing a project term; show it inserted correctly — as `GitHub` in Mixed mode or «گیت‌هاب» in Pure Persian — because the app read the project folder.
- Never claim "insertion anywhere". Publish the tested-environment matrix.
- Never claim exe size without ZIP and extracted sizes beside it; never lead with exe size.
- Never claim vocabulary accuracy from synthetic audio. Report numerator/denominator, speaker count, microphone conditions, and false insertions.
- Never claim Pure Persian transliteration is a full pronunciation dictionary; state that known technical/brand terms use a curated list and unknown words use an approximate fallback, and report real-mic acceptance.

---

## 6. The Three Innovation Bets — Specifications

Each bet is specified tightly enough to prototype and falsify. None requires cloud, telemetry, or a model change. A1/A3 are **v0.3.0 targets**, A2 is **v0.3.1**, A4's harness is v0.3.0 with corpus publication decoupled from releases. None of these changes the frozen v0.2.x pilot except the D26 Auto-default safety fix.

### 6.1 A1 — Project-aware dual-script automatic vocabulary

**User experience**

1. User clicks "Add project folder" (or drags a folder onto the window) and picks a local directory. No account, no upload, no network.
2. The app scans a bounded set of text files, extracts candidate terms, proposes a **Persian display form** for each (from the curated transliteration dictionary where known, otherwise the fallback rule), and shows a review list: Latin canonical form, proposed Persian form, source file, frequency. The user can uncheck anything and edit either form. Nothing is applied silently, and no proposed Persian spelling is treated as approved until the user accepts it.
3. Approved terms join the dual-script personal vocabulary (plain text, user-editable, exportable) and are used for ASR context biasing at the shared boost (default 1.3), Latin canonical casing in Mixed/English modes, and the personal transliteration dictionary in Pure Persian mode.
4. Re-scanning is manual or on explicit refresh. The app does not watch the filesystem in the background in v0.x.

**Extraction rules (v1)**

- Sources, in priority order: manifest files (`Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`, `*.csproj`, `composer.json`, `Gemfile`, `pom.xml`, `build.gradle`), `README*`, then source files with a conservative extension allowlist. Respect `.gitignore` where practical; always skip `target/`, `node_modules/`, `.git/`, lockfiles (`Cargo.lock`, `package-lock.json`, `yarn.lock`, `pnpm-lock.yaml`), generated/minified files, binaries, symlinks, and files above a size cap.
- **Secret/credential exclusion:** never read `.env*`, `*.pem`, `*.key`, `*.p12`, `id_rsa*`, `id_ed25519*`, `.npmrc`, `.pypirc`, `.netrc`, `credentials*`, `secrets*`, keychain files, or credential directories. Candidate filtering drops URL/hash/token/base64-looking strings; the scan reads only allowlisted text extensions and never logs or stores file contents. Bounded by max files (e.g. 2,000, traversed manifest-first so the cap cannot starve the highest-value sources), per-file cap (e.g. 512 KB), total scan byte/time cap, and skip hidden/credential dirs and directory junctions. **Residual risk, stated honestly:** an allowlisted Markdown/JSON/text file can still contain a pasted secret. Exclusion lists reduce but do not eliminate this risk; therefore token-like candidates are quarantined out of the review list by default, the review screen warns that terms will be stored in plain text, and the vocabulary file is gitignored by default in any project it is copied into. The README must not claim scanning is inherently safe.
- Candidates: identifiers in snake_case / camelCase / PascalCase, dotted names, package and tool names, ALL-CAPS acronyms of length 2–8, and hyphenated names. Split compound identifiers into component words as secondary candidates (e.g., `user_id` also yields "user" — usually too common to bias; ranking decides).
- Ranking: frequency × distinctiveness. Penalize dictionary-common English words and very short tokens. Cap the applied list (initial cap: top 150 terms) because over-biasing causes false insertions; the cap itself is an experiment variable (Section 9.2: 50/150/400).
- Latin canonical form is preserved exactly as found in the project (`PostgreSQL`, `snake_case`, `Cargo.toml`). Where multiple casings exist, the most frequent wins and the review UI shows the conflict. The proposed Persian form is a suggestion for review, never silently authoritative; identifiers containing separators (`snake_case`, paths) get a Persian form only if the user supplies one, since transliterating them is usually unwanted.
- Privacy: scanning is local and read-only. The review list shows exactly what will be stored. The stored vocabulary is a plain-text file the user can inspect, edit, delete, or carry to another machine. No file contents beyond extracted terms are retained. No network.
- **Pure Persian interaction (dual-script):** approved Persian display forms extend the personal transliteration dictionary, so project terms are written in Pure Persian with the user's approved spelling. Dictated Pure Persian output never contains Latin letters. Whether project-term **biasing** also helps recognition in Pure Persian is a separate experiment (Section 9.2); the display-form benefit does not depend on it.

**Failure modes to design against**

- Over-biasing: project terms hallucinated into unrelated sentences. Mitigated by the cap, the shared boost ceiling (default 1.3), negative-sentence testing (including Pure Persian), and one-click removal from review and correction UI.
- Stale vocabulary after a project changes: manual refresh with a diff view (added/removed terms), never silent replacement.
- Sensitive names: a term list can reveal internal project names in both scripts. It stays on the user's machine in plain text; README states this plainly; secret files are excluded and residual risk in allowlisted files is disclosed; vocabulary sync/cloud is a non-goal.
- Scanning too much: bounded caps/timeouts prevent a huge monorepo from freezing the app.

**Why this is the headline:** it converts the weakest part of v3 (a hand-maintained list nobody will maintain) into the strongest demo and the main switching cost, using only local files and the existing TinyASR context-biasing mechanism.

### 6.2 A2 — Spoken-identifier grammar

**Principle:** deterministic, transparent, and conservative. The grammar only fires on explicit spoken markers or unambiguous vocabulary matches. When in doubt, output the plain transcription. Every transformation must be explainable in one sentence and covered by a regression test.

**Rule families (v1, ordered by expected value)**

1. **Canonical casing from vocabulary:** a recognized term is always written in its canonical form (`postgresql` → `PostgreSQL`, `json` → `JSON` when the vocabulary says so). Cheapest rule, probably highest value.
2. **Explicit case markers:** spoken markers (Persian and English forms finalized from pilot samples — equivalents of "snake case …", "camel case …", "Pascal case …", "kebab case …") apply the named casing to following identifier words until a natural boundary.
3. **Separator words:** spoken equivalents of "underscore", "dash/hyphen", "dot", "slash", "backslash", "colon" inside an identifier context join adjacent words (`user underscore id` → `user_id`; `src slash main dot rs` → `src/main.rs`).
4. **Version and number forms:** spoken version patterns normalized to `1.2.3` style when context is a version; Persian/Latin digit policy follows F2.
5. **Acronym handling:** vocabulary acronyms keep canonical casing; spelled-out letter sequences are joined only when they match a vocabulary acronym, never guessed freely.

**Mode boundaries:** A2 is active only in **Persian + inline English** and **English-only** modes. In **Pure Persian** it is disabled so the default Persian output keeps its no-Latin guarantee; users wanting Latin identifiers switch to the mixed mode. A regression test asserts pure-mode output still contains no ASCII letters even when vocabulary and grammar are configured.

**Boundaries**

- No free-form "code dictation". The grammar serves identifiers inside Persian technical prose, comments, commit messages, and documentation — not dictating whole programs.
- No silent rewriting of ordinary Persian words. A transformation that fires on normal prose is a blocking bug, measured by the negative-sentence set (target: zero false firing).
- Rules are frozen before scoring experiments, versioned, listed in README so users can predict behavior, and re-run against the full regression set on every change.

### 6.3 A3 — Transparent correction flywheel

**User experience**

1. After insertion (or in the transcript panel), the user can select a corrected term in the now-editable transcript and press one keystroke / click "Remember this term".
2. The app proposes the entry in the script the user just corrected: in Pure Persian, recognized form → approved Persian spelling (with an optional Latin canonical form the user may add); in Mixed/English, recognized form → Latin canonical form plus a proposed Persian form. The user confirms or edits. Nothing is learned without this approval.
3. The entry joins the same dual-script plain-text personal vocabulary as A1 terms, marked with origin (project / correction / manual). It applies from the next dictation: Persian spelling in Pure Persian, biasing + Latin canonical casing in Mixed/English.
4. The vocabulary window shows every entry, its origin, and how often it has fired; any entry can be deleted. Export/import is copying a text file.

**Data model and compatibility (dual-script, v4.2)**

- The store must stay backward compatible with existing `hotwords.txt` lines (`term` or `term | canonical`); the dual-script extension (Latin canonical + Persian display form + origin) is designed in the A3 spike as additional optional fields or a sidecar plain-text file; no database. Fire counts, if kept, live in a sidecar file written atomically, never by rewriting the user's vocabulary file on every dictation. Parser tests must cover old files, entries with only one script form, duplicate keys, and precedence (`manual`/`correction` overrides `project` overrides built-in; first occurrence within one source).
- Existing UI "add term" remains; new entries are explicit. No silent changes to user vocabulary on updates.
- Pure Persian output keeps its no-Latin rule: the approved Persian spelling is what Pure Persian emits; the Latin form is stored for Mixed/English use and never leaks into pure output (regression-tested).

**Explicit non-goals**

- No background clipboard monitoring. No reading other apps' documents. No silent diffing of what the user typed after insertion. Learning happens only on the explicit approval action, inside our own UI.
- No per-term weights until vendored TinyASR support is verified and experiments show the shared boost is the limiting factor.
- No cloud sync of vocabulary. Portability is a file the user controls.

**Why it compounds:** each approval is a small investment by the user that pays back on every later dictation and is lost if they switch. Combined with A1's instant project vocabulary, the app is useful on day one and better on day thirty — the retention shape v3 lacked. G8 tests whether users actually approve terms before we build more automation.

### 6.4 A4 — Public benchmark (supporting asset)

- **Corpus, two segments:** **Mixed segment:** 20–30 mixed Persian–English technical sentences. **Pure Persian segment:** 15–20 Persian sentences containing common English loanwords/technical names, scored against approved Persian spellings. Plus **10 negative** Persian-prose/near-miss sentences shared by both. Recorded by **≥3 speakers** (author + pilot volunteers); expand toward 30–50 mixed sentences as consented contributions arrive. No personal content or secrets. **Consent and licensing are part of the protocol, not an afterthought:** each speaker gives explicit written consent covering redistribution of their voice recordings under a named license (chosen before recording starts), may withdraw before publication, and is told recordings are identifiable voice data; metadata is minimized (native level, microphone/noise; no names, no voiceprints, no biometric use). Corpus publication never blocks a product release.
- **Primary metric (frozen rubric):** count of discrete manual correction actions required to reach the pre-registered reference text, classified as term / identifier / casing / punctuation / other (Pure segment adds transliteration-spelling corrections); on a subset also measure seconds-to-accept or edit time. Reference texts — including which Persian spellings count as correct — and the rubric are frozen before scoring; where two Persian spellings are both acceptable, both are listed in the reference so the benchmark does not punish legitimate variation.
- **Secondary:** WER/CER with absolute error counts, term accuracy numerator/denominator, false insertions, separated latencies (p50/p95), three sizes (exe/ZIP/extracted), RSS — all on named hardware.
- **Reproducible script:** `scripts/bench.ps1` so anyone, including competitors, can run it; report sample sizes and conditions; small samples find blockers and large effects, not population rates; README says so. Version the protocol so later corpus changes remain comparable.
- **Negative set:** required, including the "water"→"windows" near-miss class and ordinary Persian prose for identifier grammar.
- Results are reported with sample sizes and conditions; a benchmark claimed in public is versioned and reproducible by a third party.

### 6.5 X1 — Language routing / dual-hypothesis fusion (experiment only)

**Two separate gates.** **G1a (shipped Auto safety, mandatory):** the already-shipped Auto mode routes once per recording; its synthetic screen misrouted 4/4 English fixtures to Persian. G1a is a human-speech routing test that decides whether Auto may be a recommended default (D26). **G1b (X1 routing/fusion, optional):** per-utterance routing or dual-hypothesis fusion ships only on a material mixed-text effect. Failing G1b closes X1; failing G1a changes the default mode. The two must not be conflated, as they were in v4.1.

- **Routing:** per VAD/EOU segment, `tinylid` decides `fa` vs `en-fa` (conservative threshold, default `fa`, sticky prior only if ordered-sequence tests show benefit).
- **Fusion:** for ambiguous segments, decode with both models and select the hypothesis with the better vocabulary/identifier score. More novel and better matched to mixed text, but costs latency and complexity.

Either ships only if it materially reduces corrections on **mixed** text versus always-`fa` and versus current Auto, without regressing short Persian utterances. An improvement confined to purely English sentences does not justify shipping, because that is not the wedge. In Pure Persian mode the fallback stays pure-Persian transliteration; X1 must not introduce Latin output into that mode. Hard timebox: inconclusive means stop, not keep tuning.

---

## 7. Roadmap

Estimates assume one developer working part-time with AI assistance. "Dev-days" are focused working days. The v0.2 pilot path is **already implemented and public (v0.2.1)**; remaining work is, in order: pilot safety fix + human validation, then the compounding layer split across **v0.3.0 (A1 + A3 minimum)** and **v0.3.1 (A2)**, with A4 decoupled from release dates.

### Phase 0 — Publishable Baseline (done; public v0.2.1 pilot)

**Completed and public:**
- Public GitHub repository https://github.com/maz557/fa-en-dictation (`main`) with v0.2.0 and **v0.2.1** Releases (portable ZIP + SHA-256); `.gitignore` excludes `target/`, `dist/`, `models/`, `samples/`, personal `settings.txt`/`hotwords.txt`, generated WAVs.
- Apache-2.0 LICENSE, THIRD_PARTY_NOTICES with per-file model provenance/hashes, bilingual README (including authorship/AI-assistance disclosure and the Auto-mode warning), guide, CHANGELOG, CI workflow, `scripts/build-release.ps1`, portable ZIP audited (22 files, no personal settings/samples/audio), extracted-ZIP smoke + GUI smoke pass.
- Models not committed; model bundle ships inside the release ZIP.

**Remaining:**
- **v0.2.2 pilot safety fix (D26): SHIPPED** — fresh-install default Pure Persian + first-run mode choice with examples; Auto labeled experimental until G1a passes; existing settings preserved.
- Fresh clean-Windows VM test of the portable ZIP (not done).
- Keep README status honest that G0/G3/G4 and formal human gates are not yet run; keep release assets/README in sync with future changes.

### Phase 0.5 — Validation & A1 Spike (next; weeks 1–2; timeboxed; one spike at a time)

**Goal:** falsify the riskiest assumptions before expanding scope.

| Activity | Gate | Status / next step |
|---|---|---|
| Demand & retention probe, **segmented Pure vs Mixed**: 8–10 interviews (aim ≥4 whose primary output is Pure Persian, ≥4 Mixed) with weekly technical writers; recruit 5 pilot users with week-two follow-up; record mode used per task | **G0** | **NOT RUN** — top priority |
| Insertion matrix with explicit denominators (Section 9.3): Paste full matrix, typing sampled, clipboard-only spot-checked; logical order, focus/cancel/clipboard/failure, duplicate-retry/device-switch/sleep-resume | **G3** | **NOT RUN** — manual checklist in `docs/validation/PILOT_MATRIX.md`, to be updated with denominators |
| Positioning/message test with real sample; pure-Persian vs mixed value; correction outcome | **G4** | **NOT RUN** |
| Footprint honesty: reproducible benchmark script + named hardwares numbers | **G5** | Local bench recorded; third-party reproducibility/README numbers pending |
| Hotword bias experiment: no-bias vs bias vs bias+canonicalization; boosts 1.0/1.3/1.6/2.0; negative sentences; manual corrections | **G2** | Synthetic screen positive at 1.3 (WER 0, 12/12 terms); formal human 20-term screen **NOT RUN** |
| Pure-Persian real-mic retest: Persian speech with English loanwords, Windows probes, Auto misroute path; verify no Latin letters and natural spelling | F2 | CLI spot checks pass; real-mic human test **NOT RUN** |
| A1 dual-script project-vocabulary spike (2–3 dev-days): extractor on 3–5 real repos, top-150 precision by operational definition, proposed Persian forms reviewed by a native speaker, biasing + display-form effect vs no-bias and hand-written list, negative sentences in both scripts | **G6** | **NOT RUN** — first spike |
| A2 identifier-grammar sample collection: gather real identifier dictation samples and natural spoken marker forms from pilot users; spike only after samples exist | **G7** | **NOT RUN** — deliberately after pilot samples; v0.3.1 |
| **G1a shipped-Auto human routing test:** human Persian, English, and mixed utterances through current Auto; decide default-mode policy (D26) | **G1a** | **NOT RUN** — mandatory before pilot recruitment |
| X1 per-utterance routing/fusion triage (2–3 dev-days hard timebox) | **G1b** | Only if it can show a material mixed-text effect; inconclusive → close |

**Important:** The v0.2.x pilot is frozen except defect/safety fixes (D26) and is not blocked on spikes. Gates are independent (Section 9.5): G1b failing does not block A1–A3; A1 failing does not block the pilot path or A2/A3; G0 failure overrides feature expansion. G1a is not optional: it governs the shipped default mode.

### Phase 1 — v0.2.x Public Pilot (shipped v0.2.1; frozen except safety/defect fixes)

**Goal:** one complete trustworthy pilot path. **Implemented and public in v0.2.3:** hold-to-talk `Ctrl+Alt+Space` (polling, no global hook), button start/stop, Esc cancel, recording indicator + beep, mic-ready check + 200 ms pre-roll, lazy `en-fa`, manual modes skip LID, live preview (streaming Session; batch final authoritative), three insertion modes with guarded clipboard restore and focus-change guard, failure states, read-only transcript + Copy/Clear, tray + single instance, four language modes, mixed-mode glossary, hotword boost 1.3 + canonical pairs, window sizing fix, 35 unit tests, per-user installer + autostart checkbox, CLI/GUI smokes, audited portable ZIP/installer.

**Remaining before calling the pilot validated:**
- **v0.2.2 safety fix (D26) is shipped;** human G1a routing test and manual checks remain.
- Manual G3 matrix (with denominators) and segmented G0/G4; fix only real defects found (duplicate-insertion guard, device-switch/sleep-resume robustness, multi-monitor/DPI indicator checks).
- Clean-Windows VM ZIP test; real-mic tests (preview latency, Pure Persian loanwords, repeated-Windows retest, G1a human Auto routing).
- **Deviation from v4 (D25):** v4 placed "editable transcript + Remember this term (A3 minimum)" inside Phase 1/v0.2. Because the v0.2.x pilot is already built and public, v4.2 keeps it frozen (no new UI features before validation, D26 safety fix excepted) and moves A3 minimum into **v0.3.0**. G8 is measured in the v0.3.0 pilot, not v0.2.x.

**Releases:** v0.2.1 and v0.2.2 public pilot (done). Headline: "One reliable pilot path, Pure Persian or mixed, never loses your text — Auto experimental until human-validated."

### Phase 2 — Differentiation, split into v0.3.0 and v0.3.1 (independent streams, independently gated)

**Why split (v4.2):** v4.1 put A1 + A2 + A3 + A4 + remaining F2 into one v0.3.0 for a solo part-time developer, including two new Win32 UI surfaces (scan review, vocabulary window) and a corpus-recruitment effort. That scope would slip or ship thin. **v0.3.0 = A1 dual-script project vocabulary + A3 minimum** (the compounding core, both scripts). **v0.3.1 = A2 identifier grammar**, designed from real pilot samples. **A4 harness/protocol rides along; corpus publication is decoupled** and never blocks a release.

#### Phase 2A — Project-Aware Dual-Script Vocabulary (A1; gate G6; v0.3.0)

| Priority | Work item | Acceptance criteria |
|---|---|---|
| P0 | Folder picker + bounded scanner (manifests → README → allowlisted sources; skip `target/`, `node_modules/`, `.git/`, lockfiles, binaries, symlinks, oversize files; exclude secret/credential files such as `.env*`, keys, `secrets*`; respect `.gitignore` where practical) | Scan of typical repo completes in seconds; no file contents retained beyond terms; secret exclusion tested |
| P0 | Candidate extraction + ranking + cap (initial top 150; experiment caps 50/150/400) + review UI (Latin canonical, proposed Persian form editable, source, frequency; uncheck to exclude; token-like candidates quarantined) | Precision@150 by operational definition (Section 9.2) on 3–5 real repos; proposed Persian forms native-reviewed; nothing applied without review |
| P0 | Apply approved terms: biasing (shared boost 1.3) + Latin canonical casing in Mixed/English; approved Persian forms extend the personal transliteration dictionary in Pure Persian; manual refresh with added/removed diff in both scripts | Correction reduction vs no-vocab and vs hand-written list on recorded project sentences **in each segment**; false insertions on negative sentences within ceiling; pure-mode ASCII test passes |
| P1 | Vocabulary window (minimum): origin tags, both script forms, delete, plain-text export/import backward compatible with `hotwords.txt`. Fire counts deferred until usage proves value | User can inspect, edit, carry vocabulary as plain text; no database |

#### Phase 2B — Spoken-Identifier Grammar (A2; gate G7; v0.3.1, after pilot samples)

| Priority | Work item | Acceptance criteria |
|---|---|---|
| P0 | Canonical casing from vocabulary (Mixed/English only; pure mode disabled) | Recognized terms written canonically; regression set passes; pure mode still no Latin |
| P0 | Separator words (underscore / dash / dot / slash / backslash / colon) in identifier context | `user_id`, `src/main.rs` style cases pass; zero false firing on ordinary Persian prose negative set |
| P1 | Explicit case markers (snake/camel/Pascal/kebab) with forms finalized from pilot samples | Marker cases pass; boundary behavior documented and predictable |
| P1 | Version-number normalization; acronym casing from vocabulary only | No guessed acronym joining; digit policy consistent with F2 |

#### Phase 2C — Correction Flywheel, Dual-Script (A3; gate G8; minimum in v0.3.0)

| Priority | Work item | Acceptance criteria |
|---|---|---|
| P0 | Editable transcript + "Remember this term" (approval in ≤2 actions; Pure correction teaches Persian spelling, Mixed correction teaches Latin canonical + proposed Persian form) + add-from-text | Approved term applies from next dictation in the relevant script; no learning without approval; entry visible/deletable; pure-mode no-Latin rule preserved |
| P1 | Origin-tagged dual-script plain-text store merged with `hotwords.txt`; precedence/dedupe rules; "remove harmful term" one-action affordance. Fire counts in sidecar only if G8 shows value | Backward-compatible parser tests incl. single-script entries; user can prune term in one action |
| P2 | Suggested terms from repeated manual corrections **within our own panel only** | Suggestions require approval; no clipboard or external-app monitoring ever |

#### Phase 2D — Language Routing / Fusion (X1; gate G1b, only if triage + confirmation pass)

Per-utterance routing (p_en ≥ 0.75 → `en-fa`, else `fa`; sticky prior only if validated on ordered sequences) **or** dual-hypothesis fusion for ambiguous segments, whichever confirmation supports. Ships only on a material mixed-text correction reduction without short-Persian regression and without introducing Latin into Pure Persian. If inconclusive/rejected: keep `fa` + manual English/pure default; close it; do not block 2A–2C.

#### Shared Phase 2 items

| Priority | Work item | Acceptance criteria |
|---|---|---|
| P1 | Persian text quality remaining (F2): spacing/punctuation polish; Pure Persian transliteration dictionary expansion from pilot feedback; optional toggle | 20-sentence Persian regression set passes; pure-mode ASCII test passes; no change when disabled |
| P1 | Public benchmark (A4): `scripts/bench.ps1` + frozen two-segment protocol (Mixed + Pure Persian) with v0.3.0; consented/licensed corpus (20–30 mixed + 15–20 pure + 10 negative from ≥3 speakers) published when ready, **not a release blocker** | Script reproducible by a third party; sample sizes/conditions/consent terms reported; README table only once corpus exists |
| P2 | Text snippets / replacement rules only if trivial and demanded; no AI | Optional |

**Releases:** **v0.3.0** — headline "It already knows your project's vocabulary — in both scripts" (A1 + A3 minimum + benchmark harness). **v0.3.1** — A2 identifier grammar from pilot samples. X1 mentioned only if G1b passed. Estimates: v0.3.0 ~3–5 weeks part-time after the A1 spike; v0.3.1 ~2–3 weeks after samples exist. Do not start full v0.3.0 UI before the A1 spike and G0/G3 feedback.

### Phase 3 — Pilot, Launch & Adoption (after pilot evidence; ~5–8 dev-days + ongoing)

1. **Small pilot first** with Persian-speaking developers/technical writers who write mixed technical text weekly; scheduled week-two follow-up measures unprompted return (G0). Turn a real pilot sample into the intro post: a GIF of a mixed sentence with a project identifier inserted correctly in VS Code or Word beats any feature list.
2. Bilingual README + GitHub Release + portable ZIP + SHA256 + demo GIF; post in TinyASR community/discussions and `awesome-Persian-Speech`; Persian developer communities. Publish the benchmark (A4) as its own post once reproducible.
3. Propose upstream tinyasr example/showcase after a repeatable release; keep vendored pin + notices.
4. `winget` only once package/install path is stable.
5. **Code signing only on a real blocker** (pilot/enterprise blocked, AV false positives hurting adoption) — not on stars.
6. Inno Setup per-user installer (portable stays primary), tested on a clean machine; full CI/CD on tag; Issue/PR templates; CHANGELOG; optional ARM64.
7. **Air-gapped/enterprise: opportunistic only.** If an organization arrives, the pack is: full ZIP, component & license list with per-file provenance, SBOM, release SHA256, offline install/uninstall guide (including silent install), data-flow statement (no network, vocabulary stays local in plain text), no-network test result, and a signing conversation. "No admin install" ≠ "allowed on corporate PC"; approach via IT/endpoint management. Do not build enterprise features speculatively.
8. Enable GitHub Sponsors (zero cost); no revenue model — community/portfolio project. If A1/A3 create real retention, revisit sustainability explicitly rather than drifting into support obligations.

**Release:** v1.0.0.

### Phase 4 — Optional Backlog (post-validation only, v0.4+)

- Per-destination verified Undo (only where behavior is verified); global Undo remains out.
- Per-term weights (after verifying vendored tinyasr support), per-app profiles, destination-aware formatting presets (VS Code comment vs Word formal vs Telegram informal) — only on observed demand.
- Latch/hands-free, autostart, auto-stop on silence, voice commands beyond identifier grammar, history/export, snippets, auto-update, ARM64, tray refinements.
- Project-vocabulary watching/refresh automation, multiple project profiles — only if single-folder A1 proves retention value.
- Cross-platform only on genuine issue demand (native ports, not Tauri).

---

## 8. Prioritization & Explicit Non-Goals

| | **Low effort** | **High effort** |
|---|---|---|
| **High impact** | Pilot validation (G3/G0), polish/defect fixes, canonical casing, README/demo, small benchmark corpus | Project-aware vocabulary (A1); identifier grammar (A2); correction flywheel (A3); public benchmark (A4); language routing/fusion (X1, gated); installer/signing when blocked |
| **Low impact** | Single instance/tray polish, optional auto-stop, snippets | **Non-goals / deferred:** cross-platform/Tauri, AI polish, mobile, history/SQLite, cloud, vocabulary sync, plugin ecosystem, background clipboard monitoring, global Undo, per-app profiles/weights early, latch/hands-free/autostart early, speculative enterprise features, filesystem watching |

**Already shipped in public v0.2.2 (do not rebuild):** pilot insertion path (Paste/typing/clipboard, focus guard, failure retention + Copy), cancel, indicator, polling hotkey, lazy load + mic ready buffer, live preview, four language modes (Auto/Pure/Mixed/English), mixed-mode glossary, hotword 1.3 + canonical pairs, tray + single instance, window layout fix. **D26 pilot safety fix shipped in v0.2.2 + v0.2.3 distribution polish:** fresh-install default Pure Persian + first-run mode choice; Auto labelled experimental; existing settings preserved; optional per-user Inno Setup installer and in-app autostart checkbox (HKCU Run); README screenshots.

**Do NOT build before pilot evidence:** hands-free latch, autostart, installer, per-app profiles, per-term weights, global Undo, download-on-first-run, cross-platform, enterprise packaging, filesystem watching, silent correction learning.
**Focus protection:** mobile apps, Tauri/Electron rewrite, multi-GB models, cloud APIs/AI polishing, live captions, heavy history/export, plugin ecosystem, free-form code dictation.
**Innovation discipline:** every new feature proposal must state which advantage layer it strengthens (A1–A4, F1–F3, X1) and its copy-time. A feature that strengthens no layer and copies in a week is backlog by default, however fun it is to build.
**Pure-Persian discipline:** any change touching output layers, vocabulary, grammar, or X1 must keep the default Pure Persian mode free of ASCII letters and must pass the pure-mode regression tests.

---

## 9. Validation Plan & Gates

**Gate numbering note:** this plan uses **G0–G8**, with G1 split in v4.2 into **G1a** (shipped Auto safety, mandatory) and **G1b** (optional per-utterance routing/fusion). Earlier repository docs used v3 numbering where G4 meant demand interviews and G5 meant positioning. Mapping: old G4 (demand) → **G0**; old G5 (positioning) → **G4**; **G5** now means footprint-honesty/reproducible measurement; G2 (bias mechanism) and G3 (insertion) keep their meanings; G1 is split into G1a/G1b in v4.2; G6 (project vocabulary), G7 (identifier grammar), G8 (flywheel) are new. README, VALIDATION_RESULTS.md, CHANGELOG and PILOT_MATRIX are updated to the new labels.

**Measurement principles (apply to every experiment):**

- Primary metric is **manual corrections** (count, type, and seconds), not WER alone. Report WER/CER with absolute error counts and absolute/relative deltas.
- Freeze normalization, scoring, grammar, and canonicalization rules **before** scoring. Score identifier accuracy and casing separately.
- Always include **negative sentences** (target terms not spoken; ordinary Persian prose for the grammar; near-miss words like "water"/"windows") to measure false insertions and false firing. A feature that reduces corrections but invents terms has failed.
- Report numerator/denominator, speaker count, microphone/noise conditions. Synthetic audio is a screen, never a claim. Small samples find blockers and large effects; they do not estimate population rates.
- Paired comparisons on the same audio wherever possible (same recording, different settings), which gives small samples far more power.
- **Pure Persian regression:** every test involving vocabulary, grammar, or output layers also checks that Pure Persian output and live preview contain no ASCII Latin letters (digits/punctuation allowed) and that mixed/English modes are unchanged unless explicitly configured.
- **Segmented reporting:** every user-facing result is reported separately for Pure-primary and Mixed-primary users. Averages across segments are not decision evidence.
- **No-telemetry measurement:** the app sends nothing. Pilot measurement uses an **opt-in local stats export**: the user can generate a plain-text summary (mode usage counts, correction approvals, insertion failures by destination, app version) and choose to send it to the maintainer. Nothing is exported or transmitted without that explicit action; the export contents are shown before saving.

### 9.1 Language Routing: G1a Shipped-Auto Safety & G1b X1 Triage

**G1a — shipped Auto safety (mandatory, before pilot recruitment):** record human utterances (≥3 speakers; Persian-only, English-only, mixed; short and long) and run current Auto routing on them. Report routing accuracy per category with numerator/denominator, especially English→Persian misroutes, which produce Pure Persian transliteration of English speech — the worst failure mode. **Decision rule:** Auto may be restored as a recommended/fresh-install default only if English misrouting is rare on human speech (pre-register the ceiling before recording; suggested: ≤1 in 20 English utterances and zero in long English utterances) and Persian routing is not degraded. Until G1a passes, D26 applies: fresh-install default Pure Persian, first-run mode choice, Auto labeled experimental. Threshold retuning on the same human set must be confirmed on held-out utterances, not the tuning set.

**G1b — X1 per-utterance routing/fusion triage (optional):**

**Triage (2–3 dev-days, hard timebox):**

- **Test set:** 24–30 utterances from ≥2–3 speakers: Persian-only, English-only, mixed (fa sentence + English terms), technical vocabulary; record speaker, category, duration bucket (<1.5 s, 1.5–3 s, >3 s), microphone/noise condition, plus **ordered language-switch sequences** for sticky testing.
- **Variants:** (A) always `fa`; (B) always `en-fa`; (C) `tinylid` threshold routing; (D) C + sticky prior on ordered sequences; (E) current product Auto; (F) dual-hypothesis fusion on ambiguous segments, if spike budget allows.
- **Primary metric for mixed speech:** corrections and term/identifier quality — not "language chosen correctly". Also report routing accuracy per bucket and latency overhead (p50/p95).
- **Pre-registered bar:** material improvement on **mixed** text vs both always-`fa` and current Auto (experiment goal: ≥10% relative correction/WER improvement), with short-Persian and mixed regressions checked separately from the mean. Improvement confined to pure-English utterances does not pass.
- **Outcome label:** **promising / inconclusive / rejected** — not binary pass/fail. The current small screen is **inconclusive/misrouting** (4 synthetic English technical fixtures detected en at p_en 0.31–0.58, Auto chose fa).
- **If promising:** confirmation test (~60–90 utterances, 6–8 new speakers, varied microphones) before shipping. A small effect will not be reliable at this size; only a large effect justifies X1. If inconclusive/rejected: keep manual Pure/Mixed/English selection with Auto experimental per D26; **do not block A1–A3**. In Pure Persian mode the fa fallback must remain Latin-free.

### 9.2 Vocabulary & Bias Experiments (A1/A3, gate G2/G6)

- **States (measured separately):** (1) no vocabulary; (2) hand-written hotword list; (3) project-extracted vocabulary (capped, reviewed); (4) project vocabulary + canonical casing; (5) state 4 + correction-flywheel entries accumulated over a simulated week of use.
- **Boost values:** 1.0 / **1.3 (shipped default)** / 1.6 / 2.0 on the same audio. `set_context_phrases` exposes a shared weight only; per-term weights require verifying vendored tinyasr support before promising anything. 3.0 is excluded: 1.5 already produced a false insertion in screening.
- **Cap experiment:** applied-list caps of 50 / 150 / 400 terms, measuring correction reduction against false-insertion rate. The cap is a product decision with data, not a guess.
- **Extraction quality — operational definition:** precision@150 = (candidates a reviewer judges *worth recognizing/canonicalizing when dictated*) ÷ 150. A candidate is **not** correct if it is a common English word needing no bias, a junk token (hash/fragment/generated name), a secret-like string, or a term the project owner would never dictate. Two reviewers judge independently (author + one pilot user or second native speaker); report both judgments and agreement rate, per repository type, on 3–5 real repositories including this project. Proposed Persian forms are judged separately: acceptable spelling / needs edit / wrong. Secret-exclusion test confirms no `.env`/key/credential file contributes terms, and quarantined token-like candidates are counted and inspected.
- **Negative sentences:** sentences where target terms are not spoken, including near-miss words (the "water"→"windows" failure class) and Pure Persian prose negative set.
- **Pure Persian states (test separately):** (a) dual-script display forms only (personal transliteration dictionary, no bias change); (b) display forms + project-term biasing. Require zero ASCII Latin letters in final output and no prose regression in both. If (b) fails, Pure Persian keeps bias disabled and still benefits from (a) — A1 must not be Mixed-only by construction.
- **Metrics:** term accuracy numerator/denominator; manual correction count and seconds; false-insertion count with a pre-registered ceiling; relative error reduction vs no-vocabulary baseline.
- **Kill/redesign criteria:** <30% error reduction on the 20-term screen, or false insertions above ceiling at every boost/cap combination → redesign the vocabulary approach before building full UI. If project-extracted vocabulary does not beat a hand-written list on correction reduction, A1's premise fails and must be rethought, not polished.

### 9.3 Insertion Test Matrix (F1, gate G3)

- **Order:** Notepad (baseline) → Word (selection behavior, AutoCorrect, paragraph direction) → Chrome (`textarea` and `contenteditable` separately, including a React-controlled field) → VS Code editor (auto-closing brackets, indentation) → Telegram message field (multi-line; never auto-send). VS Code terminal is out of pilot scope with manual Copy; elevated windows also out of scope.
- **Cases:** ZWNJ/half-space, Persian + `snake_case`, digits, parentheses, replacement of selected text, long mixed sentence, identifier-grammar output (`user_id`, `src/main.rs`), Pure Persian output with English loanwords transliterated.
- **Check:** stored **logical character order** (not only visual); focus or field change between recording start and completion must stop insertion and keep text in panel; retry must never duplicate insertion; clipboard guard; Esc cancel; device switch/disconnect; sleep/resume; no auto-send / no command execution.
- **Blocking errors:** insertion into wrong destination, damage to prior text, clipboard loss, duplicate insertion → blocking. An average across apps cannot compensate for total failure in one declared destination.
- **Attempt denominators (v4.2, so the 90% rule means something):** Paste (the default candidate) runs the full matrix: 6 surfaces (Notepad, Word, Chrome textarea, Chrome contenteditable, VS Code editor, Telegram) × 10 dictations each (5 core cases × 2 repetitions, mixed and Pure cases included) = **60 attempts**. Unicode typing is sampled: 3 surfaces (Notepad, Word, VS Code) × 5 = **15 attempts**. Clipboard-only is spot-checked: **5 attempts** (text retained + manual paste). Success is reported per surface as numerator/denominator; the ≥90% bar applies per surface for Paste. Any blocking error fails G3 regardless of percentages.
- **Report:** attempts and results per app and per method. Current build: code implemented, public v0.2.1, local smokes pass; **matrix NOT RUN**.

### 9.4 Identifier Grammar, Correction Flywheel & Benchmark Tests (A2/A3/A4, gates G7/G8)

- **A2:** recorded identifier sentences (snake/camel/Pascal/kebab, paths, versions, acronyms) scored for exact identifier accuracy; ordinary Persian prose negative set scored for false firing (target: zero). Rules frozen before scoring; every rule change re-runs the full regression set. Pure Persian mode must remain Latin-free with grammar configured.
- **A3:** in the v0.3.0 pilot, measure approvals per user per week **by segment** (Pure approvals teach Persian spellings; Mixed approvals teach both forms), percentage of approved terms that later fire correctly in each script, false insertions attributable to flywheel entries, and whether correction count declines across sessions for the same user. Use the opt-in local stats export plus pilot interviews; no telemetry. If users never approve terms, the flywheel premise fails regardless of implementation quality — investigate friction before adding automation; never add silent learning.
- **A4 benchmark protocol:** pre-register reference texts (both segments, acceptable Persian spelling variants listed), edit-category rubric (term/identifier/casing/transliteration-spelling/punctuation/other), manual-corrections count (and time on subset), speaker consent/license terms, negative set, and scoring script. Initial corpus of 20–30 mixed + 15–20 pure + 10 negative from ≥3 speakers is enough to publish a versioned benchmark; expand with contributions. Corpus publication is decoupled from product releases. Report sample sizes and conditions; third-party rerun is the reproducibility test (G5).

### 9.5 Hypothesis & Gates

| Gate | Hypothesis | Cheap test | Decision rule |
|---|---|---|---|
| **G0 Demand & retention (segmented)** | Persian technical users — Pure-primary, Mixed-primary, or both — have the pain often enough to return unprompted | 8–10 interviews (aim ≥4 per segment) with failure samples; 5-user pilot (≥2 per segment if recruitable) with scheduled week-two follow-up; mode-per-task recorded | <4/10 report real recurring pain → reframe wedge. No week-two return → fix retention/value before new features. **Primary-segment rule (pre-registered):** the segment with more week-two returners and lower corrections per dictation becomes primary for positioning/roadmap; a tie keeps dual positioning with dual-script vocabulary as the shared core |
| **G1a (shipped Auto safety)** | Current Auto routing is safe enough on human speech to be a recommended default | Human routing test 9.1 (≥3 speakers, per-category numerator/denominator) | English misrouting above pre-registered ceiling → D26 stays: fresh-install default Pure Persian, Auto experimental. Pass → Auto may return as recommended default |
| G1b (X1 routing/fusion) | Per-utterance routing or fusion materially reduces corrections on mixed text vs always-`fa` and current Auto | Triage 9.1 (promising → confirmation 60–90 utterances / 6–8 new speakers) | Rejected/inconclusive/pure-English-only gain → do not ship X1; A1–A3 unaffected |
| G2 (bias mechanism) | Context bias + canonical casing reduces manual corrections without unacceptable false insertions | Experiment 9.2 (20-term screen, boosts 1.0–2.0, negative sentences) | <30% error reduction or false insertions above ceiling → redesign vocabulary approach |
| G3 (insertion) | Tested-environment insertion is reliable for mixed fa/en | Matrix 9.3 | Any blocking error, or <90% success in a declared target → fix before Phase 2 claims |
| G4 (positioning) | "Fewer corrections + knows your project" resonates more than size/offline messaging | Pilot + message test with real-sample GIF | No resonance → adjust messaging and demo, not core bets, unless G0 also fails |
| G5 (footprint honesty) | Separated size/latency numbers are credible and reproducible | Benchmark script on named hardware; third-party rerun | Numbers not reproducible → fix measurement before publishing |
| **G6 (project dual-script vocabulary)** | Automatically extracted project vocabulary beats no vocabulary **and** a hand-written list on correction reduction, in at least the primary segment and without harming the other | Spike + experiment 9.2 states 1–4 in both scripts; precision@150 by operational definition; Persian-form acceptability judged | Does not beat hand-written list in either segment → A1 premise fails; rethink before full UI. Wins in one segment only → ship for that segment, keep the other segment's path unchanged |
| **G7 (identifier grammar)** | Deterministic grammar raises exact identifier accuracy without firing on ordinary prose | Test 9.4 | Any false firing on prose negative set → tighten rules; no identifier gain → cut rule families |
| **G8 (correction flywheel)** | Users approve corrections and correction count declines across sessions | v0.3.0 pilot measurement 9.4, by segment | Near-zero approvals → investigate friction/value; do not add silent learning as a workaround |

**Gate independence (critical):** G1b rejection does not block G2/G6/G7/G8. G6 failure does not block G7/G8. G0 failure overrides feature expansion: without recurring demand and week-two return, feature gates are moot. G1a is the exception: it governs the shipped default mode and precedes pilot recruitment.
**Current gate status (31 Dec 2026):** G1a not run (synthetic screen misrouted 4/4 English; D26 applies), G1b inconclusive, G2 positive synthetic screen only, G3/G0/G4 not run, G5 local bench recorded/third-party pending, G6/G7/G8 not started. Automated tests 32 pass; smokes pass; public v0.2.1 ZIP audit passes; clean-Windows VM test pending.

### 9.6 Pilot Exit Criteria

- From ZIP to first correct insertion unassisted — report as counts (e.g., 4/5 or 5/5) with time and failure cause. Five users find blockers; they do not estimate a 90% rate.
- No blocking insertion errors in declared target apps.
- User can cancel/recover text after failure; transcript is never lost.
- Term corrections reduced vs baseline (numerator/denominator reported), including with project vocabulary where applicable (v0.3.0 pilot, per segment).
- At least 3 of 5 pilot participants use it again for a real task in week two **without being reminded**, reported **by segment**, and can name where they still correct manually.
- Pure-primary users confirm output is acceptable and contains no Latin letters for their Persian speech with common English loanwords; Mixed-primary users confirm Latin terms/identifiers survive correctly. Mode confusion (wrong mode for the task) is counted as a pilot finding, not user error.

---

## 10. Architecture Notes

**Current + planned module layout**

```
src/
  main.rs            CLI dispatch (gui | live | file | stream | lang | bench) + shared transcription helper
  config.rs          settings.txt load/save (auto | fa_pure | fa_mixed | en), app_root, model_dir
  audio.rs           Resampler, WAV reader, mic capture (cpal), mono conversion
  lid.rs             tinylid wrapper, baseline threshold, gated routing policy (unit-tested, unshipped)
  hotwords.rs        parsing, bias terms, canonicalization, add_term
  textproc.rs        Persian typography normalization + output-layer dispatch
  translit.rs        Pure Persian Latin-to-Persian transliteration (curated dictionary + fallback)
  inject.rs          clipboard get/set/guard, paste, Unicode typing, focus guard
  gui.rs             Win32 GUI, worker (lazy models, mic pre-roll, live streaming preview, batch final,
                     insertion/failure recovery, tray, indicator, four language modes)
  --- planned for v0.3 ---
  vocab.rs           dual-script personal vocabulary store (plain text, origin-tagged,
                     Latin canonical + Persian display form, backward compatible
                     with hotwords.txt), biasing list, casing/transliteration maps
  project_vocab.rs   folder scan (secret-file exclusion, bounds, token quarantine),
                     candidate extraction, ranking, Persian-form proposal, review diff (A1)
  grammar.rs         spoken-identifier grammar rules + regression fixtures (A2, v0.3.1)
  pilot_stats.rs     opt-in local stats summary export (no telemetry, user-initiated)
```

**Key design decisions**

- **Stay native Win32 + minimal deps** (currently only `cpal`); no GUI toolkit so the tiny-binary story holds. Cross-platform only on verified demand.
- **Model residency & latency:** `fa` resident; `en-fa` lazy; manual modes skip `tinylid`; microphone stream ready before recording with 200 ms pre-roll; live preview is UX-only, batch full-context pass is final text. Measured v0.2.3 local baseline (single machine, variable): exe 2,183,168 bytes; FA load 282–941 ms, TinyLID 45–130 ms, EN-FA lazy load 230–891 ms across runs; RSS 67.2 MB manual / 111.8 MB both+LID; GUI startup-to-ready 1488 ms (existing settings) / 2242 ms (fresh first-run dialog) — above the ≤1.5 s target on fresh first run, to be investigated.
- **Four language modes / Pure Persian:** Auto routes once per recording to Pure Persian or English; Pure Persian is the default Persian output (fa model + `translit.rs`, no Latin letters, digits/punctuation preserved, hotword bias/canonical currently disabled); Mixed mode restores curated Persian-script glossary terms to canonical Latin (`src/mixed.rs`), uses ASCII digits and hotwords; English-only uses en-fa. Legacy `lang=fa` maps to pure. Pure output regex test (no ASCII alphabetic) is mandatory for any output-layer change. **Default-mode policy (D26):** fresh installs default to Pure Persian with a first-run mode choice (example output per mode, Auto labeled experimental) until G1a passes; existing settings are never silently changed.
- **Vocabulary store (planned):** one dual-script plain-text store, backward compatible with `term` and `term | canonical`; entries may carry Latin canonical form, Persian display form, and origin; human-readable, diffable, exportable by copying the file; no database; precedence/dedupe explicit and tested. Fire counts, if kept, go in an atomically-written sidecar, never by rewriting the vocabulary file per dictation.
- **Project scan safety:** read-only, local, bounded (extension allowlist, file/byte/time caps, skip `target/`/`node_modules/`/`.git/`/lockfiles/binaries/symlinks), respect `.gitignore` where practical, **exclude secret/credential files** (`.env*`, keys, credentials/secrets, keychains), review-before-apply, manual refresh with diff. No filesystem watching in v0.x. No file contents retained beyond extracted terms. No network.
- **Grammar safety:** deterministic, explicit-marker or vocabulary-match only, frozen before scoring, regression-tested; active only in Mixed/English modes (disabled in Pure Persian to keep no-Latin guarantee); false firing on ordinary prose is a blocking bug; no free-form code dictation.
- **Correction learning:** explicit approval only inside our own UI. **No background clipboard monitoring, no reading other apps' documents, no silent learning — permanently, not just in v0.x.** This is a trust commitment, not a missing feature. Editable transcript + Remember-this-term planned for v0.3.0, dual-script from the start.
- **Pilot measurement without telemetry:** opt-in, user-initiated local stats export (mode counts, approvals, insertion failures by destination, version), contents shown before saving, transmitted only if the user sends the file. No background collection, no identifiers.
- **Insertion pipeline:** Paste first candidate for long mixed sentences, Unicode typing and Clipboard-only available; best-effort `CF_UNICODETEXT` restore only if clipboard unchanged; rich formats may be lost (documented); failure/uncertainty → transcript retained + Copy + visible notice; no silent fallback/auto re-insertion; focus-change guard before/during insertion; target change aborts; no auto-send/command execution; terminals/elevated out of scope with manual Copy. Duplicate-insertion retry guard is a pilot validation item.
- **Failure detection & recovery:** explicit status states (mic not ready, loading model, recording, processing, target changed, insertion failed, etc.); transcript always retained; cancel before insertion via Esc/Stop is primary safety path. No global Undo (same foreground window ≠ same field/caret/edit state; ZWNJ/Unicode mismatch; Ctrl+Z can revert unrelated edits). Per-destination verified undo only later.
- **Hotkeys & AV heuristics:** `RegisterHotKey` + `GetAsyncKeyState` polling (no global hook); unsigned exe + synthetic input is a classic AV false-positive pattern — README/guide explain behavior; signing only on a real blocker.
- **Recording indicator:** implemented small click-through always-on-top overlay + optional beep; multi-monitor/mixed-DPI and sleep/resume manual test pending.
- **Language policy:** shipped Auto governed by G1a/D26; per-utterance routing/fusion (X1) only if G1b passes; conservative thresholds; default/fallback `fa`; pure fallback in Pure Persian; per-session override; status line reports chosen language. Dual-hypothesis fusion allowed only within hard timebox.
- **Testing:** headless CLI (`file`, `lang`) with WAV fixtures, CLI smoke, GUI startup/single-instance smoke, unit tests for resampler/WAV/hotword parser/config/LID policy/normalization/transliteration/live-preview/clipboard guard; planned regression sets for vocabulary extraction/parser, grammar prose-negative set, pure-mode no-Latin invariant, corrections rubric. Manual matrix G3 is definition of done; synthetic results are screens.
- **Metrics definitions:** sizes = exe, ZIP, extracted folder (three numbers always together); latency = ready-to-record, model-ready, key-release-to-insertion (p50/p95); runs = cold, first-English-model-load, warm; all on named hardware.
- **Licensing:** own code Apache-2.0; keep `vendor/tinyasr/LICENSE`; `THIRD_PARTY_NOTICES.md` with per-file model provenance (source URL + SHA256) and notices: tinyasr/models Apache-2.0, Silero VAD MIT, YODAS v3 CC-BY 3.0.

---

## 11. Decisions Log & Open Questions

### 11.1 Decisions locked

Carried from v3/v4/v4.1 where still valid, revised where v4.2 changes the decision:

| # | Decision |
|---|---|
| D1 *(split in v4.2)* | **G1a:** shipped Auto routing safety is mandatory human validation, not an experiment. **G1b:** per-utterance routing/fusion (X1) is an optional experiment, hard-timeboxed (2–3 dev-days); confirmation (60–90 utterances, 6–8 new speakers) only if promising; **must materially help mixed text**. Inconclusive G1b means stop and close X1. |
| D2 *(revised in v4/v4.2)* | Correction learning is core, not v0.4. Because the v0.2.x pilot is already built, public, and frozen, the minimum "editable transcript + Remember this term" ships in **v0.3.0** (not retrofitted into v0.2.x), dual-script from the start. Explicit approval only; no clipboard monitoring, ever. |
| D3 | **No global Undo** (Backspace/`Ctrl+Z` unreliable across RTL/ZWNJ/Unicode/field state). Primary safety = cancel before insertion + transcript retention + Copy button; per-destination verified undo only later. Recording indicator remains P0. |
| D4 | Compare typing and clipboard paste in pilot; paste first candidate for long mixed sentences, not locked default; **no "atomic" claim**; restore clipboard only if unchanged; failure → keep text + Copy; no silent fallback/auto re-insertion/duplicate insertion; focus/field change aborts; terminals/elevated out of pilot scope. Implemented locally; manual G3 pending. |
| D5 | Prefer `RegisterHotKey` + `GetAsyncKeyState` polling; avoid global `WH_KEYBOARD_LL`; AV false-positive risk documented. Implemented locally. |
| D6 | Buffer microphone audio from keydown only when mic stream is ready; separate ready-to-record vs model-ready; `fa` resident, `en-fa` lazy, manual mode skips `tinylid`; survive sleep/resume and device switch. Implemented locally; device-switch/sleep tests pending manual validation. |
| D7 | All experiments: frozen normalization/scoring/grammar rules; identifier/casing accuracy separately; primary metric = manual corrections (count/type/seconds); negative sentences mandatory; numerator/denominator and conditions always reported; synthetic audio is a screen, never a claim. |
| D8 | Stay native Win32; no Tauri/cross-platform without real demand. |
| D9 | License: **Apache-2.0**; per-file model provenance verified from original source (URL + SHA256) in THIRD_PARTY_NOTICES. Done locally. |
| D10 *(revised in v4)* | Air-gapped/enterprise is **opportunistic only**, not a second audience. No speculative enterprise features. If an organization arrives: ZIP + component/license list + SBOM + hashes + offline install/uninstall guide + data-flow statement + no-network test; "no admin install ≠ corporate permission"; signing discussed with IT. |
| D11 | Community/portfolio project; GitHub Sponsors only; no revenue model. Revisit explicitly if retention (G0/G8) proves real; do not drift into unpaid support obligations. |
| D12 | Pilot-first: small pilot with Persian devs/technical writers who write mixed text weekly → real sample as intro post/GIF → TinyASR community + awesome-Persian-Speech → Persian dev groups → winget when stable → code signing only on a real blocker. |
| D13 | Contribute upstream tinyasr example/showcase after repeatable release; keep vendored pin + notices. |
| D14 | **Gates are independent:** G1b (routing/fusion) does not block vocabulary, grammar, flywheel, or Phase 1; G6/G7/G8 do not block each other. **G0 (demand/retention, segmented) overrides feature expansion:** if users do not return in week two, fix value/retention before features. G1a is the exception to independence: it governs the shipped default mode and precedes pilot recruitment. |
| D15 | Publish a tested-environment matrix instead of "insertion anywhere"; v0.2 narrowed to one complete pilot path; defer latch/hands-free, autostart, installer, per-app profiles, auto-stop, snippets, tray additions until observed need (tray/single-instance already shipped). |
| D16 | Failure detection & recovery without text loss is a base need: explicit states + "text ready, copy manually" path prioritized over crash reporting/auto-update/elevated support. Implemented locally. |
| D17 *(revised in v4.2)* | Vocabulary contract: dual-script plain-text entries (Latin canonical + approved Persian display form + origin), backward compatible with one-term-per-line `hotwords.txt` and `term | canonical`. **Shipped shared boost 1.3**; experiment set 1.0/1.3/1.6/2.0 (3.0 excluded); applied-list cap is an experiment variable (50/150/400). Per-term weights require verifying vendored tinyasr support; per-app profiles deferred. Pure Persian emits approved Persian forms and never Latin; project-vocab bias in pure mode only after pure negative tests. |
| D18 | Metrics reporting: users as counts with time/failure cause; insertion per app and method; blocking errors defined (wrong destination, text damage, clipboard loss, duplicate insertion); vocabulary numerator/denominator + corrections + false insertions; sizes (exe/ZIP/extracted) and latency (ready-to-record/model-ready/key-release-to-insertion, p50/p95; cold/first-English-load/warm) separately on named hardware; stars/downloads are reach, not product value; pilot follow-up measures unprompted week-two return. |
| D19 *(new in v4)* | **Advantage strategy:** compounding assets over features. Headline bets are project-aware automatic vocabulary (A1), spoken-identifier grammar (A2), and transparent correction flywheel (A3), supported by a public correction-based benchmark (A4). Every feature proposal states its advantage layer and copy-time. |
| D20 *(new in v4)* | **Project scan trust rules:** local, read-only, bounded, review-before-apply, manual refresh with diff, no filesystem watching in v0.x, no retention of file contents beyond extracted terms, vocabulary stored as inspectable plain text. |
| D21 *(new in v4)* | **Grammar trust rules:** deterministic, explicit-marker or vocabulary-match only, documented, regression-tested; false firing on ordinary Persian prose is a blocking bug; no free-form code dictation. |
| D22 *(new in v4)* | **Honest footprint:** never lead with exe size; always report exe/ZIP/extracted together. Reliability and size are foundation/marketing, not claimed moats. |
| D23 *(revised in v4.2)* | **Four modes, precise terms:** Auto is the currently shipped default *mode* (TinyLID routes Persian→Pure Persian output, English→English-only); Pure Persian is the default Persian *output* (no ASCII Latin letters, digits/punctuation preserved, hotword bias/canonical disabled); Persian+inline English is the mixed mode (glossary restoration + hotwords); English-only. Legacy `lang=fa`→`fa_pure`; mixed is `fa_mixed`. A2 grammar and Latin canonical display are disabled in Pure Persian; approved Persian display forms (dual-script vocabulary) are how A1/A3 serve Pure Persian; every output-layer change keeps a pure-mode no-ASCII regression test. Fresh-install default policy is D26. |
| D24 *(new in v4.1, extended in v4.2)* | **Secret-file exclusion + residual-risk honesty for project scan:** never read `.env*`, `*.pem`, `*.key`, `*.p12`, SSH keys, `.npmrc`, `.pypirc`, `.netrc`, `credentials*`, `secrets*`, keychains, or credential dirs; skip lockfiles/generated/minified/binary/symlink/junction/oversize files; quarantine URL/hash/token/base64-looking candidates; enforce file/byte/time caps; disclose that allowlisted files can still contain pasted secrets; vocabulary gitignored by default. |
| D25 *(revised in v4.2)* | **v0.2.x public pilot frozen:** v0.2.2 is public (v0.2.1 + D26 Auto-default safety fix); do not expand it before initial G0/G3 feedback except real defect/safety fixes. A1/A3 minimum are v0.3.0, A2 is v0.3.1, A4 corpus publication is decoupled from releases. |
| D26 *(new in v4.2; implemented in v0.2.2)* | **Auto may not be the unqualified fresh-install default until G1a passes.** Synthetic screen misrouted 4/4 English fixtures to Persian. Shipped in v0.2.2: fresh installs default to Pure Persian with a first-run mode choice showing example outputs; Auto labeled experimental; existing users' settings preserved. Auto returns as recommended default only on G1a human-speech pass. |
| D27 *(new in v4.2)* | **Dual-script vocabulary is the shared core.** Every personal term may carry Latin canonical form + approved Persian display form + origin. Project scan proposes both forms for review; Pure corrections teach Persian spelling, Mixed corrections teach both. This replaces v4.1's model where A1/A3 value was largely Mixed-only. |
| D28 *(new in v4.2)* | **v0.3 is split:** v0.3.0 = A1 + A3 minimum + benchmark harness; v0.3.1 = A2 from pilot samples; A4 corpus publishes when consent/licensing completes and never blocks a release. Fire-count/vocabulary-window polish waits for G8 evidence. |
| D29 *(new in v4.2)* | **G0 is segmented with a pre-registered primary-segment rule** (week-two return + corrections per dictation, Pure vs Mixed). Positioning and roadmap weight follow the result; until then dual positioning is explicit, not accidental. |
| D30 *(new in v4.2)* | **Pilot measurement without telemetry:** opt-in, user-initiated local stats export only; contents shown before saving; no background collection or identifiers. |
| D31 *(new, public-scorecard response, 31 Dec 2026)* | **Distribution polish moved earlier without diluting the wedge:** per-user Inno Setup installer (no admin; optional autostart via HKCU Run; optional desktop icon; uninstall removes Run value) and in-app optional autostart shipped in v0.2.3; real UI screenshots added to README; no fake demo GIFs (real-mic GIF remains a human task); G3/G0 human validation and v0.3.0 dual-script vocabulary/flywheel remain top priorities; competitor checklist features (translation, AI polish, history/SRT, mobile, cloud) are not adopted. |

### 11.2 Remaining questions for validation / next-round advisors

1. **Demand (G0, segmented):** How often do Persian-speaking developers/technical writers dictate, in which script (Pure vs Mixed), for which recurring weekly job, in which destination app? Which segment returns in week two with fewer corrections — and therefore becomes primary (D29)?
2. **Project vocabulary (G6):** Which file types and ranking signals give the best top-150 precision across Rust/JS/Python/Go/C# repos? What cap and boost maximize correction reduction before false insertions rise? Does bias in Pure Persian help or hurt?
3. **Identifier grammar (G7):** What spoken marker forms do Persian speakers naturally use for snake/camel/Pascal/kebab, underscore, dot, slash? Which collide with ordinary Persian prose? Confirm mixed/English-only gating.
4. **Correction flywheel (G8):** What approval interaction gets used in real flow — keystroke, click, or post-insertion prompt — without interrupting dictation? How should origin/fire-count metadata stay human-readable in plain text while preserving `hotwords.txt` compatibility?
5. **Routing/fusion (G1b):** Is there any material mixed-text effect at all, or should X1 be closed after triage to protect focus?
6. **Insertion:** Expected failure modes in Word (AutoCorrect/selection/direction), Chrome contenteditable (including React-controlled fields), VS Code editor (auto-closing brackets), Telegram multi-line? Is declared pilot scope right, and how painful is terminal exclusion for the wedge user? Any duplicate-insertion risk on retry in current code?
7. **Scope:** Is the v4.2 split (v0.3.0 A1+A3 minimum, v0.3.1 A2, A4 decoupled) small enough per release for a solo part-time developer? What else would you cut from v0.3.0?
8. **Pilot recruitment:** Which channels reach Persian technical writers who already feel this pain weekly, and what incentive keeps week-two follow-up honest?
9. **Benchmark (A4):** Is a 20–30 mixed + 10 negative corpus from 3 speakers a credible v0.3 seed, and what consent/privacy metadata is sufficient?
10. **Pure Persian acceptance:** Which transliterations (e.g., FastAPI → فست‌ای‌پی‌آی, GitHub → گیت‌هاب) feel natural to Persian technical users, how should unseen names be handled, and do users accept/edit proposed Persian forms during project-vocabulary review?
11. **Auto default (G1a/D26):** On human speech, how often does current Auto misroute English to Pure Persian and Persian to English, per duration bucket — and does first-run mode choice eliminate mode confusion in the pilot?

---

## 12. Risks & Mitigations

| Risk | Likelihood | Mitigation |
|---|---|---|
| **Demand/retention failure:** users like demo but do not dictate weekly or return in week two | Medium–High | G0 above all gates; recruit weekly mixed-text writers; scheduled week-two follow-up; fix value/retention before features; run G0 now before more building |
| **Competitor copies headline features** (project vocabulary, grammar, pure mode) within weeks | High | Advantage rests on accumulated personal vocabulary, correction history, habit, benchmark authority — not feature secrecy. Ship flywheel early so users accumulate value; pure mode treated as copyable foundation |
| **Scope creep overtakes pilot validation** (adding A1–A3 before G0/G3 evidence, v0.2.x churn) | High | v0.2.x frozen except D26 safety fix (D25); A1 spike timeboxed, A2 after samples; v0.3 split (D28); fix real defects only in v0.2.x |
| **Two centers of gravity:** Pure default vs Mixed innovation thesis; default users never see the differentiators | High | Dual-script vocabulary (D27) makes A1/A3 compound in both scripts; segmented G0 with pre-registered primary-segment rule (D29); first-run mode choice with examples |
| **Shipped Auto misroutes English to Pure Persian** (synthetic screen 4/4) and destroys pilot trust | Medium–High | D26 fresh-install default change + Auto labeled experimental; G1a human routing test before Auto is recommended again; README warning already published |
| **Pure Persian transliteration quality / unseen words** (approximate fallback, unnatural spelling, hidden Latin leakage) | Medium | Curated technical dictionary + conservative fallback; mandatory no-ASCII tests for final and preview; canonical Latin suppressed in pure mode; real-mic acceptance test and pilot feedback; document approximation |
| **A2/A1 breaks Pure Persian no-Latin guarantee** | Medium | Mode gating (A2 mixed/English only; A1 canonical not emitted in pure); regression scan of output/preview; pure negative tests before enabling bias; gate G7 |
| Project vocabulary over-biases / hallucinates terms into unrelated text | Medium | Cap experiment (50/150/400), boost ceiling (default 1.3), review-before-apply, negative-sentence ceiling, one-click removal, fire counts; pure-mode negative set |
| Project scan reads secrets / extracts junk or sensitive names | Medium | Explicit secret/credential exclusion (D24), extension allowlist, caps, token-like candidate quarantine, no content retention, local-only plain-text store, review list with sources and plain-text warning, vocabulary gitignored by default, README discloses residual risk in allowlisted files; secret-exclusion test |
| Identifier grammar fires on ordinary Persian prose and corrupts normal text | Medium | Explicit markers/vocab matches only, prose negative set with zero-firing bar, frozen rules, full regression on every change, disabled in pure mode |
| Correction flywheel friction: users never approve terms | Medium | One-action approval in v0.3.0; G8 measures approvals before building automation; never substitute silent learning |
| Upstream tinyasr API/model changes break vendor copy | Medium | Pin vendor version; smoke tests; track upstream; contribute showcase upstream |
| Insertion fails or behaves inconsistently across apps (AutoCorrect, selection, contenteditable, Electron) | High | Published tested matrix; pilot compares typing vs paste; logical-order verification; keep text + Copy; duplicate guard; terminals/elevated out of scope |
| Clipboard paste loses rich formats / clipboard-manager interference / async read by target | Medium | Best-effort save/restore only if clipboard unchanged; never overwrite new clipboard content; document losses; Copy button; test with Win+V/Ditto if available |
| Wrong-target insertion / prior-text damage / clipboard loss / duplicate insertion | Medium | Focus/field-change guard aborts; duplicate-insertion guard; blocking-error definition; no global Undo; cancel-before-insert + retention; test matrix |
| Hotword false insertion / over-biasing ("water"→"windows" class) | Medium | Boost 1.3 default, experiment set capped at 2.0, negative sentences, numerator/denominator + false-insertion ceiling, canonicalization measured separately |
| Short-utterance LID misrouting / inconclusive triage consumes focus | Medium | Hard timebox, conservative threshold, default Pure Persian, mixed-text materiality bar, promising/inconclusive/rejected labels, confirmation only on large effect, manual override; X1 closed if inconclusive |
| **AV/Defender false positives** (unsigned exe + synthetic input) | Medium | Avoid LL hook (RegisterHotKey + polling); transparent source/README; signing triggered by real blocker |
| First utterance lost / mic not ready / device switch / sleep-resume | Medium | Mic-ready state, buffer from keydown only when stream ready, visible not-ready status, device-switch/sleep-resume test matrix |
| SmartScreen warnings on unsigned exe | High | Portable ZIP + SHA256 + README note; signing only after real blocker |
| 82 MB models make repo/clones heavy; exe-size messaging misleads | High | Models only in Releases; publish exe/ZIP/extracted honestly; lead with correction outcomes, not size |
| Crowded market → low visibility | High | Sharp positioning in the primary segment's script (dual-script project vocabulary + fewer corrections), pilot real-sample GIF, public benchmark, targeted communities, upstream showcase |
| Benchmark corpus recruitment/consent is slow or biased | Medium | Seed two segments (20–30 mixed + 15–20 pure + 10 negative) from ≥3 speakers with explicit redistribution consent/license and withdrawal terms; minimize metadata; expand with contributions; version protocol; corpus never blocks a release |
| Solo part-time burnout / support obligations without revenue | Medium | Honest timelines, split v0.3 releases (D28), opportunistic-only enterprise, Sponsors-only model revisited explicitly if retention proves real (D11), timeboxed spikes, one spike at a time |

---

## 13. Success Metrics

**Pilot / product (v0.2 baseline → v0.3)**

- **Demand & retention (G0, by segment):** interview pain counts with failure samples per segment; pilot week-two unprompted return (target: ≥3/5 overall, reported per segment) and named remaining manual corrections; mode-per-task and mode-confusion counts.
- **Onboarding:** ZIP to first correct insertion unassisted — counts (4/5, 5/5) with time and failure reason.
- **Insertion:** attempts/results per app and method; **zero blocking errors** (wrong destination, prior-text damage, clipboard loss, duplicate insertion).
- **Recovery:** cancel before insertion works; transcript retained + Copy after any failure; no lost text across matrix, including device switch and sleep/resume.
- **Recording indicator:** visible in all declared target apps, multi-monitor/mixed-DPI included.
- **Pure Persian output:** zero ASCII Latin letters in final output/preview on pure test set; human acceptance of transliteration for common technical loanwords; mixed/English modes unaffected.
- **Vocabulary (A1/A3, v0.3.0):** term accuracy numerator/denominator per segment; correction count and seconds vs no-vocabulary and hand-written-list baselines per segment; false insertions on negative sentences vs ceiling (both scripts); precision@150 by operational definition per repo; proposed Persian-form acceptability rate; approvals per user per week by segment; percentage of approved terms later firing correctly in each script; correction trend across sessions.
- **Grammar (A2, v0.3):** exact identifier accuracy on recorded identifier set; false firing on ordinary-prose negative set (target zero); pure-mode disabled invariant passes.
- **Routing/fusion (X1, if pursued):** promising/inconclusive/rejected; per-bucket routing accuracy; WER/CER + error counts/deltas; short-Persian and mixed results separately; latency p50/p95 overhead; pure fallback remains Latin-free.
- **Latency (named hardware):** ready-to-record ≤1.5 s target; model-ready; key-release-to-insertion p50/p95; cold/first-English-load/warm. Current v0.2.3 local measurements are variable: GUI startup-to-ready 1488 ms (existing settings) / 2242 ms (fresh first-run dialog) in final tests (837–2242 ms observed) — first-run above target and to be investigated; warm transcription of an 8.52 s Persian sample 395–1265 ms across runs.
- **Sizes (three numbers together):** current exe 2,183,168 bytes (~2.18 MB), ZIP ≈73.2 MB, extracted ≈84.6 MB; plus optional per-user setup.exe; never lead with exe size.
- **Memory:** manual-mode RSS ≤150 MB target and ≥30% lower than both-models-loaded baseline. Current measured: 67.0 MB manual vs 111.4 MB both models+LID.
- **Current automated baseline (public v0.2.3):** 35 unit tests pass; CLI/GUI smoke pass; synthetic hotword screen WER 0 at bias 1.3 with 12/12 terms and clean negative; LID screen inconclusive with Auto misrouting 4/4 synthetic English; these are screens, not human gates.

**Adoption / community (reach & participation, not product value)**

- Realistic 30★ / strong 100★ in first 3 months; ≥100 downloads/month; ≥5 external issues; ≥3 external contributions; ≥3 upstream/community mentions; benchmark cited or run by at least one third party — tracked separately from user-value metrics.

---

## 14. Timeline Summary

| Release / milestone | Window | Headline / status |
|---|---|---|
| v0.2.1 public pilot | **Done (public, 31 Dec 2026)** | Pilot path + live preview + four language modes + mixed glossary + hotwords 1.3 + 32 tests + audited portable ZIP in GitHub Releases |
| v0.2.2 pilot safety fix | **Done (public, 31 Dec 2026)** | Fresh-install default Pure Persian + first-run mode choice with examples; Auto experimental until G1a (D26); existing settings preserved; 34 tests |
| v0.2.3 distribution polish | **Done (public, 31 Dec 2026)** | Optional per-user Inno Setup installer + app autostart checkbox (HKCU Run) + real UI screenshots; 35 tests; portable ZIP remains primary |
| Immediate validation (Phase 0.5) | Weeks 1–2, parallel, timeboxed | G1a human Auto test + segmented G0 + G3 matrix with denominators + G4 per segment + clean-Windows VM test + pure-mic/Windows retest + G2 human screen + A1 dual-script spike |
| v0.3.0 | ~3–5 weeks part-time after A1 spike | "It already knows your project's vocabulary — in both scripts": A1 dual-script project vocabulary + A3 minimum + benchmark harness/protocol |
| v0.3.1 | ~2–3 weeks after pilot identifier samples | A2 identifier grammar (Mixed/English) from real samples (G7); A4 corpus published when consent/licensing completes |
| v1.0.0 | After pilot evidence in the primary segment | Pilot-first launch: README/GIF in primary segment's script + benchmark post + communities; installer/winget/signing per real blockers; enterprise opportunistic only |
| v0.4.0 (optional) | Post-validation | Per-destination verified Undo, per-term weights/profiles if demanded, destination presets, latch/autostart, voice commands |

*Timelines are part-time estimates, not commitments. One spike at a time; validation results can reorder or cancel later phases.*

---

## 15. Immediate Next Actions

In this order. One spike at a time; do not parallelize beyond validation interviews.

1. **v0.2.2 Auto-default safety fix (D26) — DONE/SHIPPED:** fresh installs default to Pure Persian with a first-run mode choice showing example Pure/Mixed/English outputs; Auto labelled experimental; existing settings preserved; README/guide updated.
2. **Run G1a and basic G3 before recruiting pilot users:** human Auto routing test (≥3 speakers, per-category counts, pre-registered misroute ceiling); insertion matrix with denominators (Paste 60 attempts across 6 surfaces, typing 15, clipboard-only 5); clean-Windows VM ZIP test. Fix only real defects.
3. **Run segmented G0/G4:** 8–10 interviews (aim ≥4 Pure-primary, ≥4 Mixed-primary) with failure samples; recruit 5 pilot users with week-two follow-up scheduled now; record mode per task and mode confusion; apply the pre-registered primary-segment rule (D29) to the results.
4. **Spike A1 dual-script vocabulary (2–3 dev-days):** extractor on 3–5 real repos; precision@150 by operational definition with two reviewers; proposed Persian forms native-reviewed for acceptability; secret-exclusion and token-quarantine checks; correction effect vs no-vocab and hand-written list in both scripts with negative sentences. Decide G6 before building full UI.
5. **Collect A2 samples during the pilot, build later:** record how users naturally speak identifiers and case markers; A2 design (v0.3.1) starts from those samples, not from invented marker forms.
6. **Define v0.3.0 scope tightly:** A1 review/apply + dual-script store + editable transcript/Remember-this-term + opt-in local pilot-stats export + benchmark harness/protocol. Fire counts and vocabulary-window polish wait for G8 evidence.
7. **Prepare the A4 corpus properly:** consent text with named redistribution license and withdrawal terms, two-segment sentence sets with acceptable Persian spelling variants, frozen rubric. Publish when ready; never block a release on it.
8. **Record evidence and revisit:** append G1a/G0/G3/G6 results to Section 11 and update gate status; let the primary-segment result set positioning and roadmap weight. Pilot first, then launch in the primary segment's script.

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

## Appendix B — Change Log v3 → v4

**Why v4 exists:** v3 optimized for risk reduction. Its six moats were mostly table stakes, marketing, or copyable features, and its only compounding capability was deferred. v4 keeps v3's execution discipline and rebuilds the advantage strategy around assets that accumulate per user.

- **Moats reclassified (Section 4):** M1 routing → optional experiment; M2 manual hotwords → mechanism, not moat; M3 footprint → marketing multiplier; M4 reliability, M5 Persian text quality, M6 simplicity/trust → foundation. Added the copy-time test and four moat tests (accumulation, switching cost, distribution/authority, unobtainable asset).
- **New advantage stack (Section 5):** A1 project-aware automatic vocabulary, A2 spoken-identifier grammar, A3 transparent correction flywheel, A4 public correction-based benchmark; F1–F3 foundation; X1 routing/fusion as gated experiment.
- **Innovation bets specified (Section 6):** extraction/ranking/cap/review rules and privacy bounds for A1; deterministic rule families and zero-false-firing bar for A2; explicit-approval-only flywheel with permanent no-clipboard-monitoring commitment for A3; corrections-first benchmark for A4; fusion added as an X1 variant.
- **Correction learning promoted:** from v0.4 backlog to Phase 1 minimum (editable transcript + Remember-this-term) and Phase 2C core (D2 revised).
- **Language routing demoted:** must materially help **mixed** text to ship; pure-English gains do not pass G1 (D1 revised).
- **Boost corrected everywhere:** shipped shared boost is **1.3**, not 2.0; experiment set 1.0/1.3/1.6/2.0, 3.0 excluded; applied-list cap (50/150/400) added as an experiment variable (D17 revised). "Windows" remains excluded from built-in/example hotwords.
- **Live preview recorded** in the snapshot as shipped UX (batch pass remains final text), along with the window-sizing fix from v3's pilot appendix.
- **Enterprise demoted:** air-gapped/enterprise from second audience to opportunistic-only, with SBOM/silent-install/data-flow pack defined for if an organization arrives (D10 revised).
- **Demand/retention gate added:** G0 sits above feature gates; pilot exit now requires unprompted week-two return by ≥3/5 (D14 revised). New gates G6 (project vocabulary must beat hand-written list), G7 (grammar), G8 (flywheel approvals).
- **v0.2 narrowed further and re-estimated honestly:** tray and broad refactor deferred; estimate raised from 7–9 to 10–14 dev-days (3–5 weeks part-time). Phase 2/v0.3 and timeline adjusted accordingly.
- **Failure matrix expanded:** mic permission/device switch, model missing/corrupt, hotkey conflict, sleep/resume, multi-monitor/mixed-DPI overlay, clipboard managers, duplicate insertion on retry, silence-only and very long dictation, field change within the same window.
- **Positioning discipline added:** lead with correction outcomes on real mixed sentences; never lead with exe size; never claim synthetic-audio accuracy; tested-matrix instead of "insertion anywhere" (D19–D22).
- **Preserved from v3 unchanged in substance:** wedge positioning and win condition; independent gates; no global Undo; tested-environment insertion matrix and clipboard rules; polling hotkey; lazy loading + mic-ready buffering; per-file model provenance; Apache-2.0; pilot-first launch; upstream showcase; explicit non-goals; metrics honesty (counts, numerator/denominator, separated sizes/latencies).



### v4 → v4.1 (local adaptation and corrections, 30 Dec 2026)

- **Stale snapshot corrected:** v4 described the pre-v0.2 workspace (no insertion/cancel/indicator/tray/tests/docs/git repo, 1.98 MB exe). (Correction in v4.2: v4's shipped boost was 1.3 throughout its body; 2.0 appeared only as an experiment value. v4.1's claim otherwise was wrong.) v4.1 records the actual local v0.2.0 RC: isolated git repo, four language modes with Pure Persian default, live preview, insertion/cancel/failure-recovery implementation, hotword boost 1.3, 26 tests, audited local portable ZIP, exe 2,147,328 bytes; human G0/G3/G4 and formal G2/G6/G7/G8 still not run.
- **Pure Persian default integrated:** v4 did not know about the new pure Persian default mode. v4.1 defines its interaction with the innovation bets: pure output stays free of ASCII Latin letters; A2 identifier grammar is active only in Mixed/English; canonical Latin display is suppressed/transliterated in pure; A1 bias in pure only if pure negative tests pass; every output-layer change keeps a no-ASCII regression test.
- **v0.2.0 frozen; A3 minimum moved to v0.3.0 (D25):** because the v0.2 pilot build and ZIP already exist, v4.1 does not retrofit editable transcript/Remember-this-term into v0.2 before validation; A3 minimum is the first v0.3 feature alongside A1/A2/A4. This protects validation schedule and avoids untested UI expansion.
- **Gate numbering clarified:** G0 demand/retention; G1 routing/fusion; G2 bias mechanism; G3 insertion; G4 positioning (old G5); G5 footprint honesty (new); G6 project vocabulary; G7 identifier grammar; G8 flywheel. README/VALIDATION_RESULTS/PILOT_MATRIX/CHANGELOG are aligned.
- **Project scan safety strengthened:** explicit secret/credential file exclusions (`.env*`, keys, credentials/secrets, keychains, lockfiles, generated/minified/binary/symlink limits) and candidate filtering, in addition to review-before-apply and local plain-text storage.
- **Benchmark made realistically seedable:** initial corpus 20–30 mixed + 10 negative from ≥3 consenting speakers (expand to 30–50), frozen manual-corrections rubric, reproducible script; corpus size does not block v0.3 release.
- **Roadmap/timeline adapted:** Phase 0 and Phase 1 implementation marked done locally; next work is validation + timeboxed A1/A2 spikes; v0.3 estimated ~4–6 weeks part-time after spikes; v0.2 GitHub publication after basic manual G3 + clean-Windows test.
- **Risks/decisions added:** D23 pure Persian + four modes, D24 secret-file exclusion, D25 frozen v0.2/A3 in v0.3; new risks for transliteration quality, pure-mode leakage, validation scope creep, and benchmark recruitment.
- **Preserved from v4 in substance:** compounding advantage strategy A1–A4, honest moat reclassification, G0 overrides-features and independent gates, corrections-first metrics with negative sentences/frozen rules, routing/fusion demoted to hard-timeboxed experiment, opportunistic-only enterprise, no silent learning/clipboard monitoring, native Win32/offline/plain-text commitments, pilot-first launch.

### v4.1 → v4.2 (review fixes, 31 Dec 2026)

**Why v4.2 exists:** the v4.1 review verdict was "approve with conditions": strategy right, but two centers of gravity, a shipped-but-unproven Auto default, internal status contradictions, and an oversized single v0.3 release.

- **One center of gravity — dual-script vocabulary (D27):** personal terms carry Latin canonical form + approved Persian display form + origin. Project scan proposes both forms for review; Pure corrections teach Persian spelling, Mixed corrections teach both. A1/A3 now compound in Pure Persian as well as Mixed, instead of being largely Mixed-only while Pure is the default Persian output.
- **Auto-mode safety (D26, G1a):** shipped Auto misrouted 4/4 synthetic English fixtures to Persian. G1 is split into G1a (shipped Auto safety, mandatory human test, pre-registered misroute ceiling) and G1b (optional per-utterance routing/fusion). Fresh installs default to Pure Persian with first-run mode choice; Auto labeled experimental until G1a passes; existing settings preserved. Terminology fixed throughout: Auto = default *mode* (currently), Pure Persian = default Persian *output*.
- **Segmented G0 with primary-segment rule (D29):** Pure-primary and Mixed-primary users interviewed, piloted, and reported separately; pre-registered rule decides primary segment for positioning/roadmap.
- **v0.3 split (D28):** v0.3.0 = A1 + A3 minimum + benchmark harness; v0.3.1 = A2 from real pilot samples; A4 corpus decoupled from releases; fire counts/vocabulary-window polish deferred pending G8.
- **Status contradictions corrected against the public repository (verified 31 Dec 2026):** repo and releases are public; current release is **v0.2.1** (mixed-mode glossary fix, `src/mixed.rs`), 32 unit tests, exe 2,170,368 bytes, ZIP ≈73.2 MB (not ~85 MB), startup-to-ready 1613–1842 ms in final local runs (above the ≤1.5 s target, flagged rather than averaged away). All "publication pending / push to GitHub" text removed.
- **Measurable gates:** G3 gets explicit attempt denominators (Paste 60, typing 15, clipboard-only 5; per-surface numerator/denominator); A1 precision@150 gets an operational definition with two reviewers and separate Persian-form acceptability; benchmark gains a Pure Persian segment with acceptable-spelling variants.
- **Benchmark consent/licensing:** explicit written consent, named redistribution license chosen before recording, withdrawal before publication, minimized metadata, no voiceprints/biometric use.
- **Scan residual risk disclosed:** allowlisted files can still contain pasted secrets; token-like candidates quarantined, review warning, vocabulary gitignored by default, no claim that scanning is inherently safe.
- **Measurement without telemetry (D30):** opt-in, user-initiated local pilot-stats export; contents shown before saving; nothing transmitted automatically.
- **Preserved from v4.1 in substance:** compounding advantage strategy A1–A4, honest moat reclassification, independent gates with G0 overriding feature expansion, corrections-first metrics with negative sentences and frozen rules, routing/fusion demoted to hard-timeboxed experiment, opportunistic-only enterprise, no silent learning/clipboard monitoring, native Win32/offline/plain-text commitments, pilot-first launch, secret-file exclusion, frozen v0.2.x pilot except safety/defect fixes.

*End of v4.2.*

### v4.2 -> workspace implementation note (31 Dec 2026)

- **v0.2.2 shipped (D26):** fresh installs default to Pure Persian and show a first-run mode chooser with Pure/Mixed/English examples; Auto is labelled experimental; existing settings (including `lang=auto`) are preserved and skip the dialog; closing the dialog saves Pure Persian; `Settings::default()` and missing/unknown settings fall back to `fa_pure`. 34 unit tests pass; fresh-install, mixed-selection and existing-settings flows were exercised via GUI smoke; GitHub release v0.2.2 published (portable ZIP + SHA-256).
- **Still pending after v0.2.2:** human G1a Auto routing test, G3 insertion matrix with denominators, segmented G0/G4, formal human G2, clean-Windows VM test, third-party benchmark rerun (G5), and all v0.3.0/v0.3.1 work (A1–A4).
- **Adopted plan changes:** dual-script vocabulary (D27) as shared core, Auto safety (D26), G1a/G1b split, segmented G0 (D29), split v0.3.0/v0.3.1 (D28), benchmark consent/Pure segment, opt-in local stats export (D30), residual scan-risk disclosure.
- **v0.2.3 distribution polish shipped (D31, 31 Dec 2026):** optional per-user Inno Setup installer (no admin; optional autostart HKCU Run; desktop shortcut; uninstall cleanup) + in-app autostart checkbox + actual first-run/main UI screenshots in README (device name redacted; no fake GIF). 35 tests pass; installer silent-install verified; public release v0.2.3 includes ZIP and setup exe. Human G3/G0/G4/G1a and v0.3.0 dual-script vocabulary remain pending.

---

## Appendix C - Public-repository advisor scorecard (31 Dec 2026) and response

**External evaluation (public surface only):** based on README/Releases/public repository state, without installing the apps or testing shared human audio; raw ASR accuracy was not scored because no common human benchmark exists yet. The advisor scored fa-en-dictation **65/100**, rank **7 of 9** direct Persian/English projects (1 star at that time), and noted that excluding the community/traction dimension the product/idea scores **63/85 (rank 5)**.

| Dimension | Score | Advisor note |
|---|---:|---|
| Product completeness & features | 15 / 25 | No installer/autostart/hands-free/history/macOS-Linux; competitors ship more surface area |
| Persian & mixed technical differentiation | **17 / 20** | Highest among direct peers: Pure Persian + Mixed glossary restoration + hotword bias (boost 1.3) + canonical casing |
| UX, installation & platforms | 8 / 15 | Auto unproven; no installer; Windows-only |
| Engineering, tests, docs & transparency | 14 / 15 | 32 tests (at evaluation time), numeric results, explicit unrun human gates, model provenance, AI-assistance disclosure |
| User acquisition & community | 2 / 15 | New repository, 1 star, few commits/releases; main gap vs peers |
| Trust, privacy & licensing | 9 / 10 | Apache-2.0, exposure/attribution, offline/no telemetry |
| **Total** | **65 / 100** | Product/idea stronger than distribution/visibility |

**Critical assessment of the evaluation:**
- It is a **surface/reachability snapshot**, not a product-quality verdict: no app was installed and no shared human audio benchmark was run; star counts and project age dominate the acquisition dimension; sub-scores are subjective and noisy. The useful signal is directional: differentiation/engineering are strong, while distribution/installation and evidence remain weak.
- Its quick-win list is partly **stale**: Auto-default fix + first-run mode choice (D26, plan v4.2) had already shipped in v0.2.2 before this note was written (it cites 32 tests/two releases; v0.2.2 has 34 tests/three releases).
- Its claim about "no installer/autostart" is actionable and low-risk; its human-validation and v0.3.0 recommendations match our plan v4.2. We should **not** chase competitor feature checklists (translation, AI polish, history/SRT export, mobile, cloud); they dilute the technical-vocabulary/correction wedge and cannot be credibly validated for a solo part-time project.

**Advisor quick wins and our response:**

| Advisor quick win | Approx. points | Status / action |
|---|---|---|
| Auto default + first-run choice per v4.2 | +2-3 | **Already shipped in v0.2.2** (D26): fresh default Pure Persian, first-run chooser with examples, Auto labelled experimental, existing settings preserved |
| Run G3 and G0 and publish human results | +3 | **Pending — cannot be fabricated by AI.** Manual matrix G3 and segmented G0/G4 need human sessions; checklists/denominators updated in docs/validation/PILOT_MATRIX.md |
| Real GIF of mixed/Pure Persian dictation at README top | +2 | **Partially done honestly:** actual v0.2.3 UI screenshots added (first-run chooser + main window); a real-microphone GIF still requires a human recording session and is not faked |
| Per-user installer + optional autostart | +2-3 | **Shipped in v0.2.3:** Inno Setup per-user installer (no admin, optional autostart in HKCU Run, optional desktop shortcut, uninstall removes Run value) + in-app autostart checkbox; portable ZIP remains primary; unsigned binaries still trigger SmartScreen |
| Dual-script project vocabulary + correction flywheel in v0.3.0 (if it reduces manual corrections) | +5-7 | **Remains the next major milestone** (plan v4.2 D27/D28): v0.3.0 = A1 dual-script project vocabulary + A3 minimum (editable transcript + Remember this term) + opt-in local stats + two-segment benchmark harness; v0.3.1 = A2 identifier grammar from pilot samples |

**Offline-first positioning emphasis (owner feedback, 31 Dec 2026):** the public README and GitHub About/description lead with **100% offline/local execution — bundled TinyASR models, no internet, no account, no cloud API, no telemetry, no data leaves the PC** as a core advantage, alongside the pure/mixed technical differentiation. This is a truthful strength of the current architecture (no network dependencies) and a key contrast with cloud/AI-polish hybrids.

**Expected trajectory:** with v0.2.2 and v0.2.3 shipped, the advisor's +4-6 points from those two items are largely realized; entry into the top three realistically requires the human validation evidence (G1a/G3/G0/G4) and v0.3.0 dual-script vocabulary/flywheel actually reducing corrections, plus a real-mic demo. Versioning note: v0.2.3 is a distribution-polish patch (installer/autostart/screenshots), not the v0.3.0 differentiation release reserved in plan v4.2.
