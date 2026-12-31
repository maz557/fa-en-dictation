# fa-en-dictation

**100% offline Persian–English dictation for technical work on Windows** — Pure Persian or mixed Persian/English sentences with tool names, identifiers and acronyms, aiming for **fewer manual corrections**.

**Runs entirely on your PC — no internet connection, no account, no cloud API, no telemetry, no data leaves the machine.** Native Win32 executable (~2.18 MB) with the complete TinyASR model bundle (~82 MB) included in the release archive; after download it works air-gapped with no runtime and no background network calls. Built on vendored [tinyasr](https://github.com/dkaraush/tinyasr) (Apache-2.0).

> Status: **v0.2.3 public pilot release — https://github.com/maz557/fa-en-dictation** (portable ZIP and optional per-user installer in [Releases](https://github.com/maz557/fa-en-dictation/releases/tag/v0.2.3)). v0.2.3 adds an optional per-user installer and autostart plus real UI screenshots on top of v0.2.2 (D26 fresh-install default Pure Persian + first-run mode chooser, Auto experimental, existing settings preserved). This is a narrow, honest pilot build: one hold-to-talk recording path, declared insertion environment scope, failure recovery, simple technical vocabulary, and explicit out-of-scope items. Automated checks pass (35 unit tests, CLI smoke, GUI startup/single-instance smoke including first-run dialog, installer silent-install check); **human insertion matrix G3, demand/retention gate G0 and positioning gate G4 are not yet run** (gate names follow plan v4.2; footprint-honesty G5 is local-only pending third-party rerun; Auto-mode human safety test G1a is not yet run) — see [docs/VALIDATION_RESULTS.md](docs/VALIDATION_RESULTS.md) and [docs/DEVELOPMENT_PLAN.md](docs/DEVELOPMENT_PLAN.md).

### Offline & privacy by design

- **No network code path:** the application has no HTTP/cloud client, analytics or telemetry dependencies; it links only `cpal` (audio I/O) and vendored TinyASR. It never signs in, syncs, or uploads anything.
- **Models ship with the release:** `fa.tzf`, `en-fa.tzf`, `tinylid.bin`, `silero_vad.onnx`, `tinypar.tpar` are bundled inside the portable ZIP and the per-user installer; nothing is downloaded at runtime or on first use. Disconnect the network and dictation still works.
- **Local data only:** audio is processed in memory and is not saved or transmitted; settings and vocabulary are plain-text local files in the app folder. No telemetry or crash uploader exists.

### Screenshots (actual UI)

<p>
  <img src="docs/assets/first-run.png" width="470" alt="First-run mode chooser with Pure Persian, Mixed, English and experimental Auto">
  <img src="docs/assets/main-window.png" width="470" alt="Main window of fa-en-dictation">
</p>

*Actual fa-en-dictation windows on Windows 11 (150% display scale): the fresh-install mode chooser with example outputs, and the main window. A real-microphone demo GIF is not fabricated; recording one is part of the pending human pilot validation.*

---

## Authorship, AI assistance & language-model source

- **Human role — design, direction & testing:** **maz557** (https://github.com/maz557) defined the product requirements and scope, made the design decisions, directed the work, and performed the testing/validation recorded in this repository.
- **Coding / implementation:** the source code and technical documentation were written by an **AI coding agent (OpenCode)** working under maz557's direction and review. This is an AI-assisted project, not hand-written code by the human maintainer.
- **Language model source:** the speech recognition engine and weights are **TinyASR** — engine source https://github.com/dkaraush/tinyasr and model files https://github.com/dkaraush/tinyasr/tree/main/models / https://huggingface.co/TelegramMessenger/TinyASR/tree/main/models (Apache-2.0). Voice activity detection uses **Silero VAD** https://github.com/snakers4/silero-vad (MIT). Training-data attribution: YODAS v3 (CC BY 3.0). Model files (~82 MB) are **not committed** to this repository; per-file SHA-256 hashes, licenses, and provenance notes are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). The portable ZIP attached to the v0.2.1 Release (and earlier v0.2.0) includes the model bundle.

---

## فارسی (خلاصه)

**دیکتهٔ ۱۰۰٪ آفلاین فارسی برای متن فنی حاوی اصطلاحات انگلیسی** — سبک، بومی ویندوز، بدون runtime و بدون ارسال داده به اینترنت.

- **کاملاً آفلاین و خصوصی (مزیت اصلی):** همهٔ تشخیص گفتار روی همان رایانه با مدل‌های TinyASR همراه بسته انجام می‌شود؛ برنامه هیچ کد/سرویس شبکه، حساب کاربری، API ابری یا تلمتری ندارد و هیچ داده‌ای از دستگاه خارج نمی‌شود. همهٔ مدل‌ها (~۸۲ مگابایت) داخل ZIP پرتابل و نصب‌کننده هستند و در زمان اجرا چیزی دانلود نمی‌شود؛ می‌توانید اینترنت را قطع کنید و دیکته بگیرید. صدا فقط در حافظه پردازش می‌شود و ذخیره یا ارسال نمی‌شود؛ تنظیمات و واژگان فایل‌های متنی محلی‌اند.

- **نصب‌کنندهٔ per-user و اجرای خودکار اختیاری (v0.2.3):** نصب‌کنندهٔ Inno Setup بدون دسترسی مدیر در `%LOCALAPPDATA%\Programs\fa-en-dictation` نصب می‌کند و میان‌بر منوی شروع (و اختیاری دسکتاپ)، تسک اختیاری «اجرای خودکار با ویندوز» (مقدار `FaEnDictation` در HKCU Run) و حذف‌کننده دارد؛ چک‌باکس «اجرای خودکار با ویندوز» در پایین پنجرهٔ برنامه همان مقدار را تغییر می‌دهد. ZIP پرتابل همچنان مسیر اصلی است؛ فایل‌های اجرایی امضانشده ممکن است هشدار SmartScreen بدهند.
- **نقش‌ها و منبع مدل:** طراحی محصول، تعیین نیازمندی‌ها، تصمیم‌های طراحی، نظارت و تست: **maz557** (https://github.com/maz557). کدنویسی و پیاده‌سازی: **هوش مصنوعی (OpenCode)** زیر نظر و بازبینی ایشان. موتور و مدل‌های زبانی: **TinyASR** (https://github.com/dkaraush/tinyasr و مدل‌ها از https://huggingface.co/TelegramMessenger/TinyASR — مجوز Apache-2.0)؛ تشخیص فعالیت صوتی با **Silero VAD** (https://github.com/snakers4/silero-vad — مجوز MIT)؛ YODAS v3 (CC BY 3.0). فایل‌های مدل در گیت commit نمی‌شوند؛ مجوزها، منبع و SHA-256 هر فایل در THIRD_PARTY_NOTICES.md آمده است.

- **چهار حالت زبان:** «خودکار» (**آزمایشی**؛ TinyLID یا «فارسی خالص» یا «انگلیسی خالص» را انتخاب می‌کند)، «فارسی خالص» (پیش‌فرض نصب تازه و پیش‌فرض زبان فارسی: هر واژهٔ انگلیسی شنیده‌شده با حروف فارسی نوشته می‌شود؛ مثلاً Windows ← ویندوز)، «فارسی + انگلیسی درون‌جمله» (حالت ترکیبی: واژه‌های فنی موجود در لغت‌نامهٔ فنی مثل «ویندوز → Windows»، «فست‌ای‌پی‌آی → FastAPI» و «گیت‌هاب → GitHub» به شکل لاتین برمی‌گردند، ارقام فارسی به لاتین تبدیل می‌شوند و hotwords فعال است) و «انگلیسی خالص». در «فارسی خالص» بایاس/شکل‌نمایش لاتین hotwords اعمال نمی‌شود و خروجی هیچ حرف لاتینی ندارد.
- نگه داشتن `Ctrl+Alt+Space` برای صحبت، رها کردن برای درج در برنامهٔ مقصد؛ `Esc` برای لغو.
- سه روش درج: چسباندن (Ctrl+V با بازیابی محدود کلیپ‌بورد)، تایپ یونیکد، فقط کلیپ‌بورد.
- در صورت تغییر مقصد یا شکست درج، متن در پنل می‌ماند و دکمهٔ «کپی متن» در دسترس است؛ هیچ fallback خاموش یا درج مجدد خودکار وجود ندارد.
- **Undo سراسری در v0.2 وجود ندارد**؛ مسیر ایمن «لغو قبل از درج + نگه‌داشتن متن + کپی دستی» است.
- محدودهٔ هدف اعلام‌شده (نیازمند آزمون دستی): Notepad، Word، Chrome (textarea/contenteditable)، VS Code (ویرایشگر)، Telegram (فیلد پیام). ترمینال و پنجره‌های elevated خارج از محدوده‌اند. **ماتریس دستی درج هنوز اجرا نشده است.**
- واژه‌های فنی: `hotwords.txt` یک واژه در هر خط، اختیاری `واژه | شکل‌نمایش`؛ افزودن از برنامه و بازخوانی خودکار در شروع هر ضبط. boost مشترک ۱٫۳ (پیش‌فرض tinyasr؛ پس از مشاهدهٔ بیش‌تقویتی از ۲٫۰ کم شد). «Windows» از فهرست پیش‌فرض/نمونه حذف شد چون مدل آن را بدون تقویت هم می‌شناسد. در حالت «فارسی خالص» hotwords (هم bias و هم شکل‌نمایش) عمداً اعمال نمی‌شود؛ واژه‌های شناخته‌شده با فرهنگ واژگان فارسی‌نویسی و قاعدهٔ محافظه‌کارانه به حروف فارسی برگردانده می‌شوند.
- **نمایش زندهٔ متن هنگام ضبط:** کلمات در حین صحبت در پنل اضافه می‌شوند (Session استریمی tinyasr) و پس از رها کردن کلید، خروجی نهاییِ مسیر دسته‌ایِ آزموده‌شده جایگزین می‌شود. در حالت «خودکار»، پیش‌نمایش با مدل فارسیِ مقیم و به‌شکل «فارسی خالص» است و تشخیص زبان/مسیریابی نهایی همچنان یک‌بار پس از پایان ضبط انجام می‌شود (فارسی خالص یا انگلیسی خالص).
- مدل `fa` همیشه resident؛ `en-fa` فقط در صورت نیاز بارگذاری می‌شود؛ حالت دستی `tinylid` را بارگذاری نمی‌کند. جریان میکروفون قبل از ضبط آماده است و ۲۰۰ms پیش‌بافر دارد.
- **هشدار حالت خودکار (آزمایشی تا پاس شدن G1a):** تشخیص زبان یک‌بار روی صدای ضبط با آستانهٔ ۰٫۶۵ انجام می‌شود. در آزمون کوچک ما روی ۴ جملهٔ انگلیسی فنیِ گفتار مصنوعی، احتمال تشخیص انگلیسی ۳۱٪–۵۸٪ بود و هر ۴ مورد به مدل فارسی مسیریابی شدند (WER خودکار ۰٫۴۵۶۵ در برابر ۰٫۱۹۵۷ با مدل انگلیسی). برای انگلیسی خالص، حالت «انگلیسی خالص» را دستی انتخاب کنید. در حالت خودکار اگر مدل زبان فارسی را انتخاب کند، خروجی «فارسی خالص» (حروف فارسی) است. طبق پلن v4.2/D26، از نسخهٔ v0.2.2 در نصب تازه یک پنجرهٔ انتخاب حالت در اولین اجرا نمایش داده می‌شود که پیش‌فرض توصیه‌شدهٔ آن «فارسی خالص» است و نمونهٔ خروجی هر حالت را نشان می‌دهد؛ Auto با برچسب آزمایشی می‌ماند و تنظیمات فعلی کاربران قدیمی دست‌نخورده حفظ می‌شود.
- مسیریابی خودکار LID برای هر گفته در v0.2 **عرضه نشده** چون اعتبارسنجی با نمونه‌های موجود «inconclusive» بود؛ حالت Auto فعلی حفظ شده است.
- بستن پنجره → سینی سیستم؛ راست‌کلیک → خروج. فقط یک نمونه اجرا می‌شود.

- **نقشهٔ راه (پلن v4.2، gated و هنوز ساخته نشده):** اصلاح ایمنی v0.2.2 (پیش‌فرض نصب تازه «فارسی خالص» + انتخاب حالت در اولین اجرا + برچسب آزمایشی Auto، D26/G1a) منتشر شد؛ گام بعدی اعتبارسنجی انسانی G1a/G3/G0/G4 است. سپس **v0.3.0** شامل واژگان پروژه‌محور **دوطرفه (dual-script)** (لاتین canonical + شکل نمایشی فارسی تأییدشده برای فارسی خالص؛ اسکن آفلاین با حذف فایل‌های حساس و قرنطینهٔ توکن‌ها، بازبینی کاربر)، حداقل چرخهٔ اصلاح شفاف (پنل قابل‌ویرایش + «این واژه را به خاطر بسپار» با تأیید صریح و بدون پایش کلیپ‌بورد) و هارنس بنچمارک دو بخشی (ترکیبی + فارسی خالص)؛ و **v0.3.1** برای دستور زبان شناسه‌های گفتاری بر اساس نمونه‌های واقعی پایلوت (فقط حالت ترکیبی/انگلیسی، غیرفعال در فارسی خالص). بنچمارک عمومی (A4) با رضایت‌نامه و مجوز بازتوزیع، هرگز مانع انتشار نمی‌شود. اولویت اول: اعتبارسنجی انسانی G1a، G3، G0 و G4 (تفکیک‌شده برای کاربران فارسی‌خالص و ترکیبی).

راهنمای کامل: [docs/guide.md](docs/guide.md)

---

## English

### Why this exists

Small on-device Persian/English ASR is now a commodity. The job we own is narrower: **a Persian-speaking developer or technical writer dictating mixed Persian–English text with tool names, identifiers and acronyms**. Package size and offline operation are reasons to try it; **fewer manual corrections** is the reason to keep it.

### What v0.2.3 includes

- **One reliable recording path:** hold `Ctrl+Alt+Space` (RegisterHotKey + GetAsyncKeyState polling — no global low-level keyboard hook), release to transcribe and insert. Buttons and `Esc` cancel are also available; start is blocked until model and microphone are ready.
- **Recording indicator:** small topmost, click-through popup shown while recording; optional beep.
- **Insertion modes:** clipboard paste (default candidate; best-effort `CF_UNICODETEXT` save/restore only if clipboard is unchanged, never overwrites new clipboard content), Unicode `SendInput` typing, clipboard-only. Non-text clipboard formats may be lost in Paste mode; use clipboard-only if that matters.
- **Failure detection & recovery:** explicit statuses (mic not ready, loading model, recording, processing, target changed, insertion failed), focus-change guard before and during insertion, transcript always kept in panel + Copy button. No silent fallback, no automatic re-insertion, no auto-send/command execution.
- **No global Undo:** foreground window equality does not imply same field/caret/edit state, and character counts do not match Backspace behavior across ZWNJ/Unicode. Per-destination verified undo is backlog only.
- **Language modes — pure Persian is the default Persian and fresh-install default:** four choices: **Auto** (experimental until the human G1a routing test passes — see the Auto caveat below; TinyLID routes once per utterance to pure Persian or English-only; existing saved `lang=auto` settings are preserved, but fresh installs choose a mode in the first-run dialog), **Pure Persian** (default Persian: the fa model output is transliterated into Persian letters, e.g. Windows → ویندوز, Python → پایتون, FastAPI → فست‌ای‌پی‌آی; digits/punctuation are preserved and no Latin letters remain; hotword bias and Latin canonicalization are intentionally disabled in this mode), **Persian + inline English** (optional mixed mode: restores technical terms from the curated dictionary in Persian-script form back to canonical Latin — e.g. ویندوز → Windows, فست‌ای‌پی‌آی → FastAPI, گیت‌هاب → GitHub — converts Persian/Arabic-Indic digits to ASCII, and enables hotwords; ambiguous Persian homographs such as راست/پول/بین are deliberately not rewritten; source in `src/mixed.rs`), and **English-only**. Legacy `lang=fa` settings map to pure Persian; mixed mode is stored as `lang=fa_mixed`. Known technical/brand words use a curated dictionary and unknown words fall back to a conservative spelling rule set (`src/translit.rs`).
- **Live preview while recording:** a streaming tinyasr `Session` shows words in the panel as you speak; on key release the final text still comes from the validated batch full-context pass (and replaces the preview). Auto mode previews with the resident Persian model in pure Persian form; final TinyLID routing is still one pass after recording and routes Persian to pure Persian and English to English-only. Streaming preview costs extra CPU and may lag on slow machines; the final result is not taken from the preview.
- **Mixed-mode technical glossary:** in Persian + inline English mode, Persian-script technical terms already present in the curated dictionary are restored to canonical Latin in final text and live preview (e.g. ویندوز → Windows, فست‌ای‌پی‌آی → FastAPI); Persian/Arabic-Indic digits become ASCII; common Persian homographs (راست/پول/بین/کش/نود/…) and stopwords stay untouched; user hotwords are applied first and can override the built-in mapping. Pure Persian stays Latin-free.
- **Simple technical vocabulary:** shared context boost 1.3 (tinyasr upstream default; lowered from 2.0 after over-biasing was observed), one term per line, optional `term | canonical` (e.g. `fastapi | FastAPI`), add-from-text box, re-read on every recording. A `hotwords.txt` entry overrides a built-in term with the same case-insensitive name; within one file the first line wins. `Windows` was removed from built-in defaults and the example file because the model already recognizes it without biasing; add it to your own `hotwords.txt` if you want it biased. Hotwords (bias and canonical display) are intentionally disabled in Pure Persian mode. No per-term weights contract, no per-app profiles yet.
- **Lazy loading & latency:** `fa` resident; `en-fa` lazy-loaded on first English utterance; manual mode skips `tinylid`; mic stream open before recording with 200 ms pre-roll.
- **Optional per-user installer + autostart (v0.2.3):** Inno Setup installer installs under `%LOCALAPPDATA%\Programs\fa-en-dictation` with no admin rights, creates Start Menu (and optional desktop) shortcuts, offers an optional "Start fa-en-dictation when I sign in" task writing `FaEnDictation` to `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, and removes it on uninstall. The main window has an "اجرای خودکار با ویندوز" checkbox toggling the same value. Portable ZIP remains primary; unsigned binaries may trigger SmartScreen.
- **Tray + single instance**, settings persisted to `settings.txt` (see `settings.example.txt`), portable ZIP, checksums, Apache-2.0 LICENSE, third-party notices.

### Planned next (plan v4.2 roadmap — not built yet)

1. **Validation first (v0.2.2/v0.2.3 shipped D26 + installer):** human Auto routing test G1a (before pilot recruitment), insertion matrix G3 with explicit attempt denominators, clean-Windows VM test, segmented demand/retention G0 and positioning G4 (Pure-primary vs Mixed-primary), formal human G2 bias screen, and real-mic Pure Persian/mixed retests.
2. **v0.3.0 differentiation:** **dual-script project-aware vocabulary** (A1: local offline scan with secret-file exclusions and token quarantine, review UI proposing Latin canonical + Persian display forms, approved terms feed biasing, Mixed/English canonical casing, and the personal Pure Persian transliteration dictionary), **A3 minimum** (editable transcript + "Remember this term", explicit approval only, no clipboard monitoring, plain-text dual-script vocabulary backward compatible with `hotwords.txt`), **opt-in local pilot-stats export** (no telemetry), and the **two-segment benchmark harness/protocol** (Mixed + Pure Persian, with consent/licensing); A1 is gated by G6 and A3 by G8.
3. **v0.3.1:** **spoken-identifier grammar** (A2: snake_case, camelCase, paths, versions and canonical acronyms — active in mixed Persian+English and English modes only, disabled in Pure Persian), designed from real pilot identifier samples (G7).
4. **X1 routing/fusion** only if the optional per-utterance experiment G1b shows a material mixed-text effect; inconclusive means close it. Pure Persian default remains free of Latin letters throughout.

### Explicitly out of scope / not shipped in v0.2.1

- Terminals and elevated windows (use clipboard-only + manual paste).
- Global Undo, hands-free latch, autostart, installer, per-app profiles, per-term weights, auto-stop on silence, snippets, learn-from-corrections, auto-update.
- Per-utterance LID routing: the full triage (24–30 human utterances, ≥2–3 speakers) was **not completed → inconclusive**; a screening run on 4 synthetic English sentences showed Auto misrouting all four to the Persian model (p_en 0.31–0.58 < 0.65). Per-utterance routing/sticky logic is unit-tested but gated and unshipped. Existing Auto mode (one LID pass per recording) is kept as baseline.
- Cross-platform builds (native Win32 only).

### Tested environment scope (declared for pilot)

Targets: **Notepad** (baseline), **Word** (selection/AutoCorrect), **Chrome** (`textarea` and `contenteditable` separately), **VS Code editor**, **Telegram message field**. Mixed cases include ZWNJ, Persian + `snake_case`, digits, parentheses, selected-text replacement, long mixed sentence; logical character order must be checked with a human test script. **This matrix has not been executed yet**; the checklist is [docs/validation/PILOT_MATRIX.md](docs/validation/PILOT_MATRIX.md). See [docs/VALIDATION_RESULTS.md](docs/VALIDATION_RESULTS.md) for what was actually executed and what remains manual.

### Quantified results (this build, 2026-12-30; synthetic fixtures + local samples)

| Metric | Result |
|---|---|
| Exe size | 2,183,168 bytes (~2.18 MB decimal / 2.08 MiB) |
| Model bundle | 82,189,879 bytes (~82.2 MB decimal / 78.4 MiB; 5 files, checksums in THIRD_PARTY_NOTICES.md) |
| Portable release | ~73.2 MB ZIP / ~84.7 MB extracted (22 files); exact final byte sizes and ZIP SHA-256 are in `dist/SHA256SUMS.txt`; clean-extraction audit in VALIDATION_RESULTS.md §8 |
| FA model load | 905 ms (final run; 282–941 ms across runs) |
| TinyLID load | 130 ms (final run; 45–130 ms across runs) |
| EN-FA lazy load | 759 ms (final run; 230–891 ms across runs) |
| RSS after FA (manual mode) | 67.2 MB |
| RSS after both models + LID | 111.8 MB (+44.6 MB, ≈66% higher than manual baseline) |
| Warm transcription, 8.52 s Persian sample | 1149 ms (final run; 395–1265 ms across runs) |
| Warm transcription, synthetic English fixtures | 346–511 ms (final run; 113–514 ms across runs) |
| GUI startup to ready status | 1488 ms existing-settings / 2242 ms fresh first-run in final tests (949–2242 ms across observed runs; warm OS cache) |
| Unit tests | 35 passed, 0 failed |
| Mixed-mode glossary | 6 tests: Windows/11 user examples, ZWNJ/phrase variants, ambiguous Persian homographs untouched, hotword override, pure-mode isolation, live preview |
| Auto-default safety (D26 / v0.2.2) | fresh install shows first-run mode chooser and writes `lang=fa_pure` by default; choosing mixed radio writes `lang=fa_mixed`; existing saved settings are preserved; **35/35 tests pass** |
| Hotword bias screen (4 synthetic English fixtures, 46 words) | no-bias WER 0.1957 (9/46 edits; 7/12 term hits; 1 false insertion) → bias 1.3/1.5/2.0/3.0 and bias+canonical WER 0.0 (12/12 hits; negative sentence clean). Separate probe with "Windows" in hotwords: boost 2.0/1.5 turned "water" into "windows"; boost 1.3 kept "water". Shipped default boost is 1.3. Small TTS-only screen; formal G2 not completed |
| LID screen (G1b) | 4/4 synthetic English detected as en (p 0.31–0.58) but Auto chose fa; Auto/always-fa WER 0.4565 vs always-en 0.1957; outcome **inconclusive**, G1b not passed. Auto now emits pure-Persian transliteration on its fa path; shipped Auto human routing safety (G1a) is **NOT RUN** and Auto remains experimental (D26) |

Timings are single-machine local measurements and varied noticeably between runs; they are not a controlled benchmark.

### Build & test

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/generate-fixtures.ps1   # needs Windows SAPI en-US voice
cargo test --release
cargo build --release
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/smoke-test.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/validation/run-hotwords-bias.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/validation/run-lid-triage.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/gui-smoke.ps1
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/build-release.ps1
```

Models are not committed (`models/`, ~82 MB). Place `fa.tzf`, `en-fa.tzf`, `tinylid.bin`, `silero_vad.onnx`, `tinypar.tpar` in `models/` to run. Synthetic fixture WAVs are generated locally and gitignored (not redistributed). The release ZIP built by the script contains the exe + models + docs + notices and is audited to exclude `settings.txt`, `samples/`, `target/`, audio files, legacy Word guide and `.git/`.

CLI modes:

```
fa-en-dictation.exe gui
fa-en-dictation.exe live
fa-en-dictation.exe file <wav> [--lang fa|fa_mixed|en] [--no-hotwords] [--boost N] [--no-text-layer]
fa-en-dictation.exe lang <wav>
fa-en-dictation.exe bench
fa-en-dictation.exe stream <wav> [fa|fa_mixed|en] [low|full] [boost]   # dev: time streaming preview events
```

### Architecture

```
src/
  main.rs       CLI dispatch (gui | live | file | lang | bench | stream) and shared transcription helper
  audio.rs      Resampler, WAV reader, cpal mono conversion
  config.rs     settings.txt load/save (lang: auto|fa_pure|fa_mixed|en, device, insert, beep, text_layer)
  hotwords.rs   parsing, bias terms, canonicalization, add_term
  lid.rs        TinyLID wrapper, baseline threshold, gated routing policy (unit-tested, not shipped)
  textproc.rs   conservative Persian typography normalization + output-layer dispatch
  translit.rs   pure-Persian Latin-to-Persian transliteration (curated dictionary + fallback)
  mixed.rs      mixed-mode Persian-to-Latin technical glossary + ASCII digits (ambiguous homographs excluded)
  inject.rs     clipboard get/set/guard, paste, Unicode typing, focus guard
  gui.rs        Win32 GUI, worker (lazy models, mic pre-roll, live streaming preview, batch final), tray, indicator
scripts/
  build-release.ps1, smoke-test.ps1, gui-smoke.ps1, generate-fixtures.ps1
  validation/run-hotwords-bias.ps1, validation/run-lid-triage.ps1
docs/
  DEVELOPMENT_PLAN.md, VALIDATION_RESULTS.md, guide.md
  validation/PILOT_MATRIX.md, validation/*.tsv, validation/bench_output.txt
```

Licensing and model provenance: see [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Upstream license (Apache-2.0, including model files) was verified on 2026-12-30; the original local model download did not pin an upstream commit/tag, and local SHA-256 hashes identify the exact shipped uncompressed files.

Development plan: [docs/DEVELOPMENT_PLAN.md](docs/DEVELOPMENT_PLAN.md) · Validation report: [docs/VALIDATION_RESULTS.md](docs/VALIDATION_RESULTS.md) · User guide: [docs/guide.md](docs/guide.md)
