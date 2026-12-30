# راهنمای کاربر — fa-en-dictation v0.2.0 / User guide

## فارسی

### شروع سریع
1. فایل ZIP را در یک پوشه استخراج کنید (مثلاً `C:\fa-en-dictation`) و `fa-en-dictation.exe` را اجرا کنید.
2. زبان را انتخاب کنید: «خودکار» (پیش‌فرض)، «فارسی + کلمات انگلیسی درون‌جمله» یا «انگلیسی خالص». در حالت دستی مدل تشخیص زبان بارگذاری نمی‌شود.
   - **هشدار حالت خودکار:** تشخیص زبان یک‌بار روی صدای ضبط انجام می‌شود و آستانهٔ فعلی ۰٫۶۵ است. در آزمون کوچک ما روی چهار جملهٔ انگلیسیِ فنیِ گفتار مصنوعی، مدل زبان احتمال انگلیسی را ۳۱٪ تا ۵۸٪ داد و در نتیجه مدل فارسی انتخاب شد و اصطلاحات فنی خراب شدند. برای دیکتهٔ انگلیسی خالص، حالت «انگلیسی خالص» را دستی انتخاب کنید.
3. روش درج را انتخاب کنید:
   - **چسباندن (Ctrl+V)** — پیش‌فرض فعلی برای متن بلند/مختلط. کلیپ‌بورد قبلی فقط اگر بین Paste و بازیابی عوض نشده باشد و فقط برای `CF_UNICODETEXT` بازیابی می‌شود؛ تصویر/فایل/قالب غنی ممکن است از دست برود. واژهٔ «atomic» دربارهٔ این مسیر به کار نمی‌رود.
   - **تایپ یونی‌کد** — ارسال کاراکترها با `SendInput` و `KEYEVENTF_UNICODE`.
   - **فقط کلیپ‌بورد** — متن فقط کپی می‌شود و خودتان Ctrl+V می‌زنید.
4. در برنامهٔ مقصد، `Ctrl+Alt+Space` را نگه دارید، صحبت کنید و رها کنید. برای شروع/توقف با دکمه هم می‌توانید از پنجرهٔ برنامه استفاده کنید. `Esc` در حین ضبط، ضبط را لغو می‌کند.
   - **نمایش زنده:** از شروع ضبط، کلمات در پنل به‌صورت زنده اضافه می‌شوند (پیش‌نمایش استریمی) و پس از رها کردن کلید، خروجی نهاییِ دسته‌ای جای پیش‌نمایش را می‌گیرد. در حالت «خودکار» پیش‌نمایش با مدل فارسی است تا مدل انگلیسی زودهنگام بارگذاری نشود؛ تشخیص زبان و مسیریابی نهایی همان کنونی است (یک‌بار پس از ضبط). پیش‌نمایش ممکن است روی دستگاه کند کمی عقب بماند یا متنش پیش از اصلاح نهایی متفاوت باشد؛ ملاک، خروجی نهایی است.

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
- هر خط یک واژه؛ قالب اختیاری `واژه | شکل‌نمایش` مثل `fastapi | FastAPI`. اگر واژه‌ای با فهرست پیش‌فرض داخلی هم‌نام باشد، خط شما جای آن را می‌گیرد (بدون حساسیت به بزرگی/کوچکی حروف)؛ هر واژه را فقط یک‌بار بنویسید چون اولین خط معتبر است. وزن هر واژه فعلاً قابل تنظیم نیست؛ boost مشترک `1.3` است (پیش‌فرض tinyasr؛ برای آزمایش از `--boost` در CLI استفاده شد). «Windows» از فهرست پیش‌فرض و نمونه حذف شد چون مدل آن را بدون تقویت هم می‌شناسد؛ اگر خواستید می‌توانید خودتان به `hotwords.txt` اضافه کنید.
- کادر «افزودن واژه فنی...» + دکمهٔ «افزودن» واژه را به `hotwords.txt` اضافه می‌کند.

### سینی سیستم و تک‌نمونه
- بستن پنجره برنامه را به سینی سیستم می‌برد. راست‌کلیک روی آیکن سینی → «خروج» برای بستن کامل.
- فقط یک نمونه از برنامه اجرا می‌شود؛ اجرای دوم پنجرهٔ موجود را نمایش می‌دهد.

## English

### Quick start
1. Extract the ZIP and run `fa-en-dictation.exe`.
2. Choose language mode: Auto (default), Persian + inline English, or English-only. Manual mode never loads TinyLID.
   - **Auto-mode caveat:** TinyLID runs once per recording with a 0.65 threshold. In our small synthetic English screen, p_en was 31–58%, so Auto chose the Persian model and technical terms were badly degraded. For English-only dictation, select English-only manually.
3. Choose insertion mode: Paste (current default candidate for long mixed sentences; best-effort CF_UNICODETEXT save/restore only if clipboard is unchanged), Unicode typing, or Clipboard-only.
4. Hold `Ctrl+Alt+Space` in the target app, speak, release. `Esc` cancels while recording.
   - **Live preview:** words are appended to the panel while recording (streaming preview); on release the final batch-pass text replaces the preview. In Auto mode the preview uses the resident Persian model so the English model is not loaded early; final language detection/routing is unchanged (one pass after recording). On slow machines the preview may lag or differ from the final text; the final result is authoritative.

### Failure states and recovery
- Explicit statuses: mic not ready, loading model, recording, processing, target changed, insertion failed.
- Focus change between recording start and insertion aborts insertion and keeps text in the panel.
- On any failure text stays in the panel with a Copy button; no silent fallback, no automatic re-insertion.
- No global Undo in v0.2: foreground window equality does not imply same field/caret/edit state, and character counts do not match Backspace behavior for ZWNJ/Unicode. Primary safety is cancel-before-insert + transcript retention + manual Copy.

### Tested environment scope (v0.2)
Notepad, Word, Chrome (`textarea` and `contenteditable` separately), VS Code editor, Telegram message field. Terminals and elevated windows are out of scope (use clipboard-only + manual paste). Never auto-send messages or execute commands.

### Hotwords and tray
- `hotwords.txt` is re-read at each recording start. One term per line; optional `term | canonical` (e.g. `fastapi | FastAPI`). A file entry overrides a built-in default term with the same case-insensitive name; write each term once (the first line wins within a file). Shared boost is 1.3 (tinyasr upstream default); per-term weights are not part of the v0.2 contract. `Windows` was removed from built-in defaults and the example file because the model already recognizes it without biasing; add it to your own `hotwords.txt` if you want it biased.
- Add a term using the "افزودن واژه فنی..." box and "افزودن" button.
- Closing the window hides to tray; right-click the tray icon and choose "خروج" to exit. Only one instance runs.
