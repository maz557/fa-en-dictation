# راهنمای کاربر — fa-en-dictation v0.2.3 / User guide

## فارسی

### آفلاین و حریم خصوصی
- برنامه کاملاً آفلاین است: هیچ اتصال شبکه‌ای، حساب کاربری، API ابری یا تلمتری ندارد. مدل‌ها داخل ZIP/نصب‌کننده هستند و چیزی در زمان اجرا دانلود نمی‌شود.
- صدا فقط در حافظه برای تشخیص پردازش می‌شود و ذخیره یا ارسال نمی‌شود؛ تنظیمات و فهرست واژگان فایل‌های متنی محلی کنار برنامه‌اند.

### شروع سریع
1. یا نصب‌کنندهٔ per-user (`fa-en-dictation-v0.2.3-win-x64-setup.exe`، بدون دسترسی مدیر) را اجرا کنید، یا ZIP را در یک پوشه استخراج کنید (مثلاً `C:\fa-en-dictation`) و `fa-en-dictation.exe` را اجرا کنید. در پایین پنجره، چک‌باکس «اجرای خودکار با ویندوز» اجرای خودکار در ورود به ویندوز را فعال/غیرفعال می‌کند (HKCU Run؛ بدون دسترسی مدیر).
2. در اولین اجرا (نصب تازه) یک پنجرهٔ انتخاب حالت زبان نمایش داده می‌شود که پیش‌فرض توصیه‌شدهٔ آن «فارسی خالص» است و نمونهٔ خروجی هر حالت را نشان می‌دهد؛ این انتخاب ذخیره می‌شود و بعداً از منوی «زبان» قابل تغییر است. اگر فایل settings.txt از قبل داشته باشید (کاربر قدیمی)، تنظیمات شما حفظ می‌شود و این پنجره نمایش داده نمی‌شود.
   زبان را انتخاب کنید (چهار گزینه):
   - **خودکار (پیش‌فرض):** تشخیص زبان یک‌بار روی صدای ضبط انجام می‌شود؛ اگر فارسی تشخیص داده شود خروجی **فارسی خالص** و اگر انگلیسی تشخیص داده شود **انگلیسی خالص** است.
   - **فارسی خالص (پیش‌فرض زبان فارسی):** همهٔ واژه‌های انگلیسی که می‌شنوید با حروف فارسی نوشته می‌شوند؛ مثلاً Windows ← ویندوز، Python ← پایتون، FastAPI ← فست‌ای‌پی‌آی. ارقام و نشانه‌گذاری حفظ می‌شوند و هیچ حرف لاتینی در خروجی نمی‌ماند. در این حالت hotwords (هم bias و هم شکل‌نمایش لاتین) عمداً اعمال نمی‌شود.
   - **فارسی + کلمات انگلیسی درون‌جمله:** حالت ترکیبی؛ واژه‌های فنی موجود در لغت‌نامهٔ فنی که مدل به فارسی نوشته باشد به شکل لاتین برمی‌گردند (مثلاً ویندوز → Windows، فست‌ای‌پی‌آی → FastAPI، گیت‌هاب → GitHub، ویژوال استودیو کد → Visual Studio Code) و ارقام فارسی به لاتین تبدیل می‌شوند. hotwords فعال است و نگاشت‌های سفارشی شما (مثل `ویندوز | Windows`) اول اعمال می‌شوند. واژه‌های هم‌نگاشت با فارسی روزمره (راست، پول، بین، کش، نود، ورد و…) عمداً تبدیل نمی‌شوند.
   - **انگلیسی خالص.**
   در حالت دستی مدل تشخیص زبان بارگذاری نمی‌شود. اگر `lang=fa` در settings.txt قدیمی دارید، اکنون به فارسی خالص تفسیر می‌شود؛ حالت ترکیبی با انتخاب گزینهٔ آن به‌صورت `lang=fa_mixed` ذخیره می‌شود.
   - **هشدار حالت خودکار (آزمایشی تا پاس شدن G1a):** تشخیص زبان یک‌بار روی صدای ضبط انجام می‌شود و آستانهٔ فعلی ۰٫۶۵ است. در آزمون کوچک ما روی چهار جملهٔ انگلیسیِ فنیِ گفتار مصنوعی، مدل زبان احتمال انگلیسی را ۳۱٪ تا ۵۸٪ داد و در نتیجه مدل فارسی انتخاب شد؛ اکنون خروجی آن «فارسی خالص» (حروف فارسی) است. برای دیکتهٔ انگلیسی خالص، حالت «انگلیسی خالص» را دستی انتخاب کنید. طبق پلن v4.2 و D26، از نسخهٔ v0.2.2 پیش‌فرض نصب تازه «فارسی خالص» است و حالت خودکار تا پاس شدن تست انسانی G1a با برچسب آزمایشی نمایش داده می‌شود.
3. روش درج را انتخاب کنید:
   - **چسباندن (Ctrl+V)** — پیش‌فرض فعلی برای متن بلند/مختلط. کلیپ‌بورد قبلی فقط اگر بین Paste و بازیابی عوض نشده باشد و فقط برای `CF_UNICODETEXT` بازیابی می‌شود؛ تصویر/فایل/قالب غنی ممکن است از دست برود. واژهٔ «atomic» دربارهٔ این مسیر به کار نمی‌رود.
   - **تایپ یونی‌کد** — ارسال کاراکترها با `SendInput` و `KEYEVENTF_UNICODE`.
   - **فقط کلیپ‌بورد** — متن فقط کپی می‌شود و خودتان Ctrl+V می‌زنید.
4. در برنامهٔ مقصد، `Ctrl+Alt+Space` را نگه دارید، صحبت کنید و رها کنید. برای شروع/توقف با دکمه هم می‌توانید از پنجرهٔ برنامه استفاده کنید. `Esc` در حین ضبط، ضبط را لغو می‌کند.
   - **نمایش زنده:** از شروع ضبط، کلمات در پنل به‌صورت زنده اضافه می‌شوند (پیش‌نمایش استریمی) و پس از رها کردن کلید، خروجی نهاییِ دسته‌ای جای پیش‌نمایش را می‌گیرد. در حالت «خودکار» پیش‌نمایش با مدل فارسی و به‌شکل «فارسی خالص» است تا مدل انگلیسی زودهنگام بارگذاری نشود؛ تشخیص زبان و مسیریابی نهایی همان کنونی است (یک‌بار پس از ضبط: فارسی خالص یا انگلیسی خالص). پیش‌نمایش ممکن است روی دستگاه کند کمی عقب بماند یا متنش پیش از اصلاح نهایی متفاوت باشد؛ ملاک، خروجی نهایی است.

### وضعیت‌ها و بازیابی
- وضعیت‌های روشن: میکروفون آماده نیست، در حال بارگذاری مدل، در حال ضبط، در حال پردازش، مقصد تغییر کرد، درج ناموفق.
- اگر مقصد بین شروع و پایان ضبط عوض شود، درج انجام نمی‌شود و متن در پنل می‌ماند.
- در هر شکست درج، متن در پنل باقی می‌ماند؛ دکمهٔ «کپی متن» را بزنید. هیچ fallback خاموش یا درج مجدد خودکاری وجود ندارد.
- **Undo سراسری در v0.2 وجود ندارد.** `Ctrl+Z`/Backspace خودکار حذف نشد چون پنجرهٔ foreground یکسان به معنی فیلد/caret/وضعیت ویرایش یکسان نیست و شمارش کاراکتر با رفتار Backspace روی ZWNJ و یونیکد برابر نیست. مسیر ایمن: لغو قبل از درج + نگه‌داشتن متن در پنل + کپی دستی.

### محدودهٔ آزموده‌شدهٔ v0.2
- Notepad (خط پایه)، Word (انتخاب متن/AutoCorrect)، Chrome (`textarea` و `contenteditable` جدا)، VS Code (ویرایشگر)، Telegram (فیلد پیام).
- ترمینال‌ها و پنجره‌های elevated خارج از محدودهٔ v0.2 هستند؛ از حالت «فقط کلیپ‌بورد» و Paste دستی استفاده کنید.
- ارسال پیام یا اجرای فرمان هرگز بخشی از درج خودکار نیست.
- توجه: درج خودکار فقط وقتی معنا دارد که با میانبر در برنامهٔ مقصد شروع کنید؛ اگر با دکمهٔ پنجره شروع کنید، پنجرهٔ خود برنامه foreground است و متن فقط در پنل می‌ماند.

### واژه‌های فنی
- فایل `hotwords.txt` هر بار در شروع ضبط دوباره خوانده می‌شود.
- هر خط یک واژه؛ قالب اختیاری `واژه | شکل‌نمایش` مثل `fastapi | FastAPI`. اگر واژه‌ای با فهرست پیش‌فرض داخلی هم‌نام باشد، خط شما جای آن را می‌گیرد (بدون حساسیت به بزرگی/کوچکی حروف)؛ هر واژه را فقط یک‌بار بنویسید چون اولین خط معتبر است. وزن هر واژه فعلاً قابل تنظیم نیست؛ boost مشترک `1.3` است (پیش‌فرض tinyasr؛ برای آزمایش از `--boost` در CLI استفاده شد). «Windows» از فهرست پیش‌فرض و نمونه حذف شد چون مدل آن را بدون تقویت هم می‌شناسد؛ اگر خواستید می‌توانید خودتان به `hotwords.txt` اضافه کنید. در حالت «فارسی خالص» hotwords اصلاً اعمال نمی‌شود (نه bias و نه شکل‌نمایش)؛ واژه‌های شناخته‌شده از فرهنگ فارسی‌نویسی و واژه‌های ناشناخته از قاعدهٔ آوانگاری محافظه‌کارانه به حروف فارسی می‌روند.
- کادر «افزودن واژه فنی...» + دکمهٔ «افزودن» واژه را به `hotwords.txt` اضافه می‌کند.

### سینی سیستم و تک‌نمونه
- گزینهٔ «اجرای خودکار با ویندوز» مقدار `FaEnDictation` را در `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` اضافه/حذف می‌کند؛ نصب‌کننده هم در صورت انتخاب تسک اختیاری همین کار را می‌کند و حذف نصب آن را پاک می‌کند.
- بستن پنجره برنامه را به سینی سیستم می‌برد. راست‌کلیک روی آیکن سینی → «خروج» برای بستن کامل.
- فقط یک نمونه از برنامه اجرا می‌شود؛ اجرای دوم پنجرهٔ موجود را نمایش می‌دهد.

## English

### Offline & privacy
- The app is fully offline: no network connection, account, cloud API or telemetry; models are bundled in the ZIP/installer and nothing is downloaded at runtime.
- Audio is processed in memory only and is not saved or transmitted; settings and vocabulary are local plain-text files beside the app.

### Quick start
1. Run the optional per-user installer (`fa-en-dictation-v0.2.3-win-x64-setup.exe`, no admin required) or extract the ZIP and run `fa-en-dictation.exe`. The "اجرای خودکار با ویندوز" checkbox at the bottom of the main window toggles optional autostart via HKCU Run (no administrator rights).
2. On a fresh install, a first-run mode chooser opens with Pure Persian recommended by default and one example output per mode; the choice is saved and can be changed later from the Language menu. Existing users with a settings.txt keep their saved settings and skip this dialog.
   Choose a language mode (four options):
   - **Auto (default):** TinyLID runs once per recording and routes Persian to **Pure Persian** and English to **English-only**.
   - **Pure Persian (default Persian):** the fa model output is transliterated into Persian letters; e.g. Windows → ویندوز, Python → پایتون, FastAPI → فست‌ای‌پی‌آی. Digits and punctuation are preserved and no Latin letters remain. Hotwords (bias and Latin canonical display) are intentionally disabled in this mode.
   - **Persian + inline English:** mixed mode that restores known technical terms from the curated dictionary to canonical Latin (e.g. ویندوز → Windows, فست‌ای‌پی‌آی → FastAPI, گیت‌هاب → GitHub), converts Persian/Arabic-Indic digits to ASCII, and enables hotwords; user hotwords apply first. Ambiguous Persian homographs (راست/پول/بین/کش/نود/ورد/…) are not rewritten.
   - **English-only.**
   Manual modes never load TinyLID. A legacy `lang=fa` value now maps to Pure Persian; selecting the mixed option saves `lang=fa_mixed`.
   - **Auto-mode caveat (experimental until G1a):** TinyLID runs once per recording with a 0.65 threshold. In our small synthetic English screen, p_en was 31–58%, so Auto chose the Persian model; in the current build that path emits Pure Persian transliteration. For English-only dictation, select English-only manually. Per plan v4.2/D26, as of v0.2.2 fresh installs default to Pure Persian through the first-run mode choice; Auto stays labelled experimental until the human routing test G1a passes.
3. Choose insertion mode: Paste (current default candidate for long mixed sentences; best-effort CF_UNICODETEXT save/restore only if clipboard is unchanged), Unicode typing, or Clipboard-only.
4. Hold `Ctrl+Alt+Space` in the target app, speak, release. `Esc` cancels while recording.
   - **Live preview:** words are appended to the panel while recording (streaming preview); on release the final batch-pass text replaces the preview. In Auto mode the preview uses the resident Persian model in pure-Persian form so the English model is not loaded early; final language detection/routing is unchanged (one pass after recording: Pure Persian or English-only). On slow machines the preview may lag or differ from the final text; the final result is authoritative.

### Failure states and recovery
- Explicit statuses: mic not ready, loading model, recording, processing, target changed, insertion failed.
- Focus change between recording start and insertion aborts insertion and keeps text in the panel.
- On any failure text stays in the panel with a Copy button; no silent fallback, no automatic re-insertion.
- No global Undo in v0.2: foreground window equality does not imply same field/caret/edit state, and character counts do not match Backspace behavior for ZWNJ/Unicode. Primary safety is cancel-before-insert + transcript retention + manual Copy.

### Tested environment scope (v0.2)
Notepad, Word, Chrome (`textarea` and `contenteditable` separately), VS Code editor, Telegram message field. Terminals and elevated windows are out of scope (use clipboard-only + manual paste). Never auto-send messages or execute commands.

### Hotwords and tray
- `hotwords.txt` is re-read at each recording start. One term per line; optional `term | canonical` (e.g. `fastapi | FastAPI`). A file entry overrides a built-in default term with the same case-insensitive name; write each term once (the first line wins within a file). Shared boost is 1.3 (tinyasr upstream default); per-term weights are not part of the v0.2 contract. `Windows` was removed from built-in defaults and the example file because the model already recognizes it without biasing; add it to your own `hotwords.txt` if you want it biased. In Pure Persian mode hotwords are ignored by design (no bias, no Latin canonical display).
- Add a term using the "افزودن واژه فنی..." box and "افزودن" button.
- The "اجرای خودکار با ویندوز" checkbox controls `FaEnDictation` in `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`; the installer's optional autostart task uses the same value and the uninstaller removes it.
- Closing the window hides to tray; right-click the tray icon and choose "خروج" to exit. Only one instance runs.
