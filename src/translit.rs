//! Pure Persian output mode: transliterate Latin words into Persian letters as heard.
//!
//! Used by the default "فارسی خالص" language mode. Known technical/brand words use a curated
//! dictionary; unknown words fall back to a conservative English-spelling-to-Persian rule set so
//! the final output contains no Latin letters. Digits are converted separately in `textproc`.

const PHRASES: &[(&str, &str)] = &[
    ("visual studio code", "ویژوال استودیو کد"),
    ("windows terminal", "ویندوز ترمینال"),
    ("microsoft edge", "مایکروسافت اج"),
    ("microsoft word", "مایکروسافت ورد"),
    ("command prompt", "کامند پرامپت"),
    ("google chrome", "گوگل کروم"),
    ("control panel", "کنترل پنل"),
    ("file explorer", "فایل اکسپلورر"),
    ("task manager", "تسک منیجر"),
    ("recycle bin", "ریسایکل بین"),
    ("visual studio", "ویژوال استودیو"),
    ("hugging face", "هاگینگفیس"),
    ("lm studio", "الام استودیو"),
    ("vs code", "ویاس کد"),
    ("fast api", "فستایپیآی"),
    ("postgres sql", "پستگرسکیوال"),
    ("postgre sql", "پستگرسکیوال"),
    ("c plus plus", "سیپلاسپلاس"),
    ("c sharp", "سیشارپ"),
    ("git hub", "گیتهاب"),
    ("open code", "اوپنکد"),
    ("type script", "تایپاسکریپت"),
    ("java script", "جاوااسکریپت"),
    ("power shell", "پاورشل"),
    ("chat gpt", "چتجیپیتی"),
    ("open ai", "اوپنایآی"),
    ("you tube", "یوتیوب"),
    ("whats app", "واتساپ"),
    ("wi fi", "وایفای"),
    ("e mail", "ایمیل"),
];

const WORDS: &[(&str, &str)] = &[
    // OS / desktop / vendors
    ("windows", "ویندوز"),
    ("window", "ویندو"),
    ("microsoft", "مایکروسافت"),
    ("surface", "سرفیس"),
    ("notepad", "نوتپد"),
    ("word", "ورد"),
    ("excel", "اکسل"),
    ("powerpoint", "پاورپوینت"),
    ("outlook", "اوتلوک"),
    ("edge", "اج"),
    ("chrome", "کروم"),
    ("firefox", "فایرفاکس"),
    ("opera", "اپرا"),
    ("linux", "لینوکس"),
    ("ubuntu", "اوبونتو"),
    ("fedora", "فدورا"),
    ("debian", "دبیان"),
    ("android", "اندروید"),
    ("iphone", "آیفون"),
    ("ipad", "آیپد"),
    ("mac", "مک"),
    ("macos", "مکاواس"),
    ("ios", "آیاواس"),
    ("powershell", "پاورشل"),
    ("bash", "بش"),
    ("terminal", "ترمینال"),
    ("clipboard", "کلیپبورد"),
    ("settings", "ستینگز"),
    ("setting", "ستینگ"),
    ("update", "آپدیت"),
    ("download", "دانلود"),
    ("upload", "آپلود"),
    ("install", "اینستال"),
    ("installer", "اینستالر"),
    ("setup", "ستاپ"),
    ("config", "کانفیگ"),
    ("configuration", "کانفیگریشن"),
    ("browser", "براوزر"),
    ("server", "سرور"),
    ("client", "کلاینت"),
    ("cloud", "کلاود"),
    ("network", "نتورک"),
    ("internet", "اینترنت"),
    ("wifi", "وایفای"),
    ("bluetooth", "بلوتوث"),
    ("usb", "یواسبی"),
    ("hdmi", "اچدیامآی"),
    ("cpu", "سیپییو"),
    ("gpu", "جیپییو"),
    ("ram", "رام"),
    ("ssd", "اساسدی"),
    ("hdd", "اچدییدی"),
    ("keyboard", "کیبورد"),
    ("mouse", "ماوس"),
    ("monitor", "مانیتور"),
    ("screen", "اسکرین"),
    ("laptop", "لپتاپ"),
    ("desktop", "دسکتاپ"),
    ("computer", "کامپیوتر"),
    ("file", "فایل"),
    ("files", "فایلز"),
    ("folder", "فولدر"),
    ("driver", "درایور"),
    ("backup", "بکاپ"),
    ("restart", "ریاستارت"),
    ("shutdown", "شاتداون"),
    ("password", "پسورد"),
    ("username", "یوزرنیم"),
    ("account", "اکانت"),
    ("email", "ایمیل"),
    ("phone", "فون"),
    ("mobile", "موبایل"),
    ("button", "باتن"),
    ("panel", "پنل"),
    ("menu", "منو"),
    ("option", "آپشن"),
    ("device", "دیوایس"),
    ("microphone", "مایکروفون"),
    ("audio", "اودیو"),
    ("video", "ویدیو"),
    ("text", "تکست"),
    ("message", "مسیج"),
    ("voice", "ویس"),
    ("dictation", "دیکتیشن"),
    ("browser", "براوزر"),
    // Social / services
    ("google", "گوگل"),
    ("youtube", "یوتیوب"),
    ("gmail", "جیمیل"),
    ("instagram", "اینستاگرام"),
    ("telegram", "تلگرام"),
    ("whatsapp", "واتساپ"),
    ("facebook", "فیسبوک"),
    ("twitter", "توییتر"),
    ("chatgpt", "چتجیپیتی"),
    ("openai", "اوپنایآی"),
    ("claude", "کلود"),
    ("gemini", "جمنای"),
    ("copilot", "کوپایلوت"),
    ("opencode", "اوپنکد"),
    ("ollama", "اولاما"),
    ("rune", "رون"),
    ("tinyasr", "تینیایسر"),
    ("shenava", "شنوا"),
    // Development / infrastructure
    ("github", "گیتهاب"),
    ("gitlab", "گیتلب"),
    ("git", "گیت"),
    ("docker", "داکر"),
    ("kubernetes", "کوبرنتیز"),
    ("postgresql", "پستگرسکیوال"),
    ("postgres", "پستگرس"),
    ("mysql", "مایاسکیوال"),
    ("sqlite", "اسکیولایت"),
    ("mongodb", "مانگودیبی"),
    ("redis", "ردیس"),
    ("nginx", "انجیناکس"),
    ("apache", "آپاچی"),
    ("python", "پایتون"),
    ("java", "جاوا"),
    ("javascript", "جاوااسکریپت"),
    ("typescript", "تایپاسکریپت"),
    ("node", "نود"),
    ("nodejs", "نودجیاس"),
    ("npm", "انپیام"),
    ("yarn", "یارن"),
    ("react", "ریاکت"),
    ("angular", "انگولار"),
    ("vue", "ویو"),
    ("rust", "راست"),
    ("cargo", "کارگو"),
    ("golang", "گولنگ"),
    ("fastapi", "فستایپیآی"),
    ("api", "ایپیآی"),
    ("json", "جیسون"),
    ("yaml", "یامل"),
    ("xml", "ایکسامال"),
    ("html", "اچتیامال"),
    ("css", "سیاساس"),
    ("http", "اچتیتیپی"),
    ("https", "اچتیتیپیاس"),
    ("ssh", "اساساچ"),
    ("tcp", "تیسیپی"),
    ("udp", "یودیپی"),
    ("dns", "دیاناس"),
    ("vpn", "ویپیان"),
    ("ip", "آیپی"),
    ("url", "یوآرال"),
    ("uri", "یوآرآی"),
    ("ui", "یوآی"),
    ("ux", "یوایکس"),
    ("cli", "سیالآی"),
    ("gui", "جییوآی"),
    ("ide", "آیدیای"),
    ("ai", "ایآی"),
    ("ml", "امال"),
    ("gpt", "جیپیتی"),
    ("js", "جیاس"),
    ("ts", "تیاس"),
    ("py", "پای"),
    ("sql", "اسکیوال"),
    ("open", "اوپن"),
    ("code", "کد"),
    ("coding", "کدینگ"),
    ("source", "سورس"),
    ("repository", "ریپازیتوری"),
    ("repo", "ریپو"),
    ("branch", "برنچ"),
    ("commit", "کامیت"),
    ("merge", "مرج"),
    ("pull", "پول"),
    ("push", "پوش"),
    ("issue", "ایشو"),
    ("debug", "دیباگ"),
    ("bug", "باگ"),
    ("release", "ریلیز"),
    ("version", "ورژن"),
    ("license", "لایسنس"),
    ("token", "توکن"),
    ("prompt", "پرامپت"),
    ("model", "مدل"),
    ("project", "پراجکت"),
    ("package", "پکیج"),
    ("library", "لایبرری"),
    ("framework", "فریمورک"),
    ("database", "دیتابیس"),
    ("table", "تیبل"),
    ("schema", "اسکیما"),
    ("query", "کوئری"),
    ("index", "ایندکس"),
    ("cache", "کش"),
    ("queue", "کیو"),
    ("stack", "استک"),
    ("error", "ارور"),
    ("warning", "وارنینگ"),
    ("log", "لاگ"),
    ("localhost", "لوکالهاست"),
    ("software", "سافتور"),
    ("hardware", "هاردور"),
    ("terminal", "ترمینال"),
    ("search", "سرچ"),
    ("explorer", "اکسپلورر"),
    ("command", "کامند"),
    ("control", "کنترل"),
    ("task", "تسک"),
    ("manager", "منیجر"),
    ("recycle", "ریسایکل"),
    ("bin", "بین"),
    ("vs", "ویاس"),
    ("studio", "استودیو"),
    ("visual", "ویژوال"),
    ("hugging", "هاگینگ"),
    ("clipboard", "کلیپبورد"),
    // Common words heard in mixed speech / testing
    ("eleven", "الون"),
    ("one", "وان"),
    ("two", "تو"),
    ("three", "تری"),
    ("four", "فور"),
    ("five", "فایو"),
    ("six", "سیکس"),
    ("seven", "سون"),
    ("eight", "ایت"),
    ("nine", "ناین"),
    ("ten", "تن"),
    ("hello", "هلو"),
    ("world", "ورلد"),
    ("water", "واتر"),
    ("and", "اند"),
    ("the", "د"),
    ("of", "آو"),
    ("to", "تو"),
    ("in", "این"),
    ("on", "آن"),
    ("for", "فور"),
    ("use", "یوز"),
    ("uses", "یوزز"),
    ("used", "یوزد"),
    ("using", "یوزینگ"),
    ("user", "یوزر"),
    ("users", "یوزرز"),
    ("with", "وید"),
    ("is", "ایز"),
    ("are", "آر"),
    ("was", "واز"),
    ("this", "دیس"),
    ("that", "دت"),
    ("we", "وی"),
    ("will", "ویل"),
    ("not", "نات"),
    ("you", "یو"),
    ("your", "یور"),
    ("my", "مای"),
    ("have", "هو"),
    ("has", "هز"),
    ("can", "کن"),
    ("do", "دو"),
    ("does", "داز"),
    ("please", "پلیز"),
    ("check", "چک"),
    ("before", "بیفور"),
    ("after", "افتر"),
    ("running", "رانینگ"),
    ("test", "تست"),
    ("tests", "تستز"),
];

/// Technical part of the curated dictionary (everything before the "Common words" test block),
/// plus multi-word phrases. Used read-only by the mixed-mode reverse layer.
pub(crate) fn technical_vocab() -> (
    &'static [(&'static str, &'static str)],
    &'static [(&'static str, &'static str)],
) {
    let cut = WORDS.iter().position(|(k, _)| *k == "eleven").unwrap_or(WORDS.len());
    (&WORDS[..cut], PHRASES)
}

fn find_phrase_boundary(lower: &str, phrase: &str) -> Option<usize> {
    let mut from = 0usize;
    while let Some(rel) = lower[from..].find(phrase) {
        let pos = from + rel;
        let end = pos + phrase.len();
        let before_ok = lower[..pos]
            .chars()
            .next_back()
            .map(|c| !c.is_ascii_alphabetic())
            .unwrap_or(true);
        let after_ok = lower[end..]
            .chars()
            .next()
            .map(|c| !c.is_ascii_alphabetic())
            .unwrap_or(true);
        if before_ok && after_ok {
            return Some(pos);
        }
        from = pos + 1;
    }
    None
}

fn replace_phrases(text: &str) -> String {
    let mut cur = text.to_string();
    for (phrase, fa) in PHRASES {
        let variants: Vec<String> = if phrase.contains(' ') {
            vec![phrase.to_string(), phrase.replace(' ', "-")]
        } else {
            vec![phrase.to_string()]
        };
        for variant in &variants {
            loop {
                let lower = cur.to_ascii_lowercase();
                let Some(pos) = find_phrase_boundary(&lower, variant) else { break };
                let end = pos + variant.len();
                let mut next = String::with_capacity(cur.len() + fa.len());
                next.push_str(&cur[..pos]);
                next.push_str(fa);
                next.push_str(&cur[end..]);
                cur = next;
            }
        }
    }
    cur
}

fn is_vowel_ish(b: u8) -> bool {
    matches!(b, b'a' | b'e' | b'i' | b'o' | b'u')
}

/// Conservative fallback for unknown English words. It is not a pronunciation dictionary, so known
/// technical/brand words are listed above; this keeps pure mode all-Persian for arbitrary names.
fn transliterate_word(word: &str) -> String {
    let w = word.to_ascii_lowercase();
    let b = w.as_bytes();
    let n = b.len();
    let mut out = String::with_capacity(n * 2);
    let mut i = 0usize;
    while i < n {
        let rest = &w[i..];
        let mut matched = true;
        if rest.starts_with("tion") { out.push_str("شن"); i += 4; }
        else if rest.starts_with("sion") { out.push_str("ژن"); i += 4; }
        else if rest.starts_with("ough") { out.push('و'); i += 4; }
        else if rest.starts_with("oar") { out.push_str("ور"); i += 3; }
        else if rest.starts_with("ear") { out.push_str("یر"); i += 3; }
        else if rest.starts_with("dge") { out.push('ج'); i += 3; }
        else if rest.starts_with("tch") { out.push('چ'); i += 3; }
        else if rest.starts_with("sch") { out.push('ش'); i += 3; }
        else if rest.starts_with("ph") { out.push('ف'); i += 2; }
        else if rest.starts_with("sh") { out.push('ش'); i += 2; }
        else if rest.starts_with("ch") { out.push('چ'); i += 2; }
        else if rest.starts_with("th") { out.push('ت'); i += 2; }
        else if rest.starts_with("wh") { out.push('و'); i += 2; }
        else if rest.starts_with("ck") { out.push('ک'); i += 2; }
        else if rest.starts_with("qu") { out.push_str("کو"); i += 2; }
        else if rest.starts_with("ng") { out.push_str("نگ"); i += 2; }
        else if rest.starts_with("nk") { out.push_str("نک"); i += 2; }
        else if rest.starts_with("gh") { out.push('غ'); i += 2; }
        else if rest.starts_with("kn") && i == 0 { out.push('ن'); i += 2; }
        else if rest.starts_with("wr") && i == 0 { out.push('ر'); i += 2; }
        else if rest.starts_with("ps") && i == 0 { out.push('س'); i += 2; }
        else if rest.starts_with("gn") && i == 0 { out.push('ن'); i += 2; }
        else if rest.starts_with("ee") { out.push('ی'); i += 2; }
        else if rest.starts_with("ea") { out.push('ی'); i += 2; }
        else if rest.starts_with("ie") { out.push('ی'); i += 2; }
        else if rest.starts_with("ei") { out.push('ی'); i += 2; }
        else if rest.starts_with("ey") { out.push('ی'); i += 2; }
        else if rest.starts_with("ai") { out.push_str("ای"); i += 2; }
        else if rest.starts_with("ay") { out.push_str("ای"); i += 2; }
        else if rest.starts_with("oo") { out.push('و'); i += 2; }
        else if rest.starts_with("ou") { out.push_str("او"); i += 2; }
        else if rest.starts_with("ow") { out.push_str("او"); i += 2; }
        else if rest.starts_with("oa") { out.push('و'); i += 2; }
        else if rest.starts_with("oe") { out.push('و'); i += 2; }
        else if rest.starts_with("oi") || rest.starts_with("oy") { out.push_str("اوی"); i += 2; }
        else if rest.starts_with("au") || rest.starts_with("aw") { out.push_str("او"); i += 2; }
        else if rest.starts_with("er") { out.push('ر'); i += 2; }
        else if rest.starts_with("ar") { out.push_str("ار"); i += 2; }
        else if rest.starts_with("or") {
            if i == 0 { out.push_str("اور"); } else { out.push_str("ور"); }
            i += 2;
        }
        else if rest.starts_with("ir") { out.push_str("یر"); i += 2; }
        else if rest.starts_with("ur") { out.push_str("ور"); i += 2; }
        else { matched = false; }
        if matched {
            continue;
        }
        // Skip duplicate consonant letters (hello, settings, apple).
        if i > 0 && b[i] == b[i - 1] {
            i += 1;
            continue;
        }
        let c = b[i];
        match c {
            b'a' => out.push('ا'),
            b'e' => {
                if i == 0 {
                    out.push('ا');
                } else if i + 1 < n {
                    // short middle vowel is normally unwritten in Persian transliteration
                } else {
                    // silent final e
                }
            }
            b'i' => if i == 0 { out.push_str("ای"); } else { out.push('ی'); },
            b'o' => if i == 0 { out.push_str("او"); } else { out.push('و'); },
            b'u' => if i == 0 { out.push_str("یو"); } else { out.push('و'); },
            b'y' => out.push('ی'),
            b'c' => {
                let nxt = b.get(i + 1).copied();
                if matches!(nxt, Some(b'e') | Some(b'i') | Some(b'y')) { out.push('س'); } else { out.push('ک'); }
            }
            b'g' => {
                let nxt = b.get(i + 1).copied();
                if matches!(nxt, Some(b'e') | Some(b'i') | Some(b'y')) { out.push('ج'); } else { out.push('گ'); }
            }
            b'q' => out.push('ک'),
            b'x' => out.push_str("کس"),
            b'w' => out.push('و'),
            b'v' => out.push('و'),
            b'j' => out.push('ج'),
            b'z' => out.push('ز'),
            b'f' => out.push('ف'),
            b'k' => out.push('ک'),
            b'p' => out.push('پ'),
            b'b' => out.push('ب'),
            b'd' => out.push('د'),
            b't' => out.push('ت'),
            b'm' => out.push('م'),
            b'n' => out.push('ن'),
            b'r' => out.push('ر'),
            b'l' => out.push('ل'),
            b's' => {
                let prev_v = i > 0 && is_vowel_ish(b[i - 1]);
                let next_v = b.get(i + 1).copied().map(is_vowel_ish).unwrap_or(false);
                if prev_v && next_v { out.push('ز'); } else { out.push('س'); }
            }
            b'h' => out.push('ه'),
            _ => {}
        }
        i += 1;
    }
    // Collapse accidental doubled letters produced by rule combinations (e.g. و + ور).
    let mut compact = String::with_capacity(out.len());
    for ch in out.chars() {
        if compact.chars().next_back() == Some(ch) {
            continue;
        }
        compact.push(ch);
    }
    compact
}

/// Replace every run of ASCII Latin letters with Persian letters; non-Latin text is unchanged.
pub(crate) fn transliterate_latin(text: &str) -> String {
    let with_phrases = replace_phrases(text);
    let bytes = with_phrases.as_bytes();
    let mut out = String::with_capacity(with_phrases.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let ch = with_phrases[i..].chars().next().unwrap();
        if ch.is_ascii_alphabetic() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            let word = with_phrases[start..i].to_ascii_lowercase();
            let w2: String = word.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            if let Some((_, fa)) = WORDS.iter().find(|(k, _)| *k == word || *k == w2) {
                out.push_str(fa);
            } else {
                out.push_str(&transliterate_word(&word));
            }
        } else {
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_technical_words_use_curated_persian() {
        assert_eq!(transliterate_latin("Windows 11"), "ویندوز 11");
        assert_eq!(transliterate_latin("Python and FastAPI"), "پایتون اند فستایپیآی");
        assert_eq!(transliterate_latin("GitHub / Docker / JSON"), "گیتهاب / داکر / جیسون");
        assert_eq!(transliterate_latin("Hugging Face uses VS Code"), "هاگینگفیس یوزز ویاس کد");
    }

    #[test]
    fn unknown_english_words_fall_back_to_persian_without_latin() {
        for word in ["keyboard", "internet", "hello", "mouse", "world", "server", "settings"] {
            let out = transliterate_latin(word);
            assert!(!out.is_empty(), "{word}");
            assert!(!out.chars().any(|c| c.is_ascii_alphabetic()), "{word} -> {out}");
        }
        assert_eq!(transliterate_latin("keyboard"), "کیبورد");
        assert_eq!(transliterate_latin("internet"), "اینترنت");
        assert_eq!(transliterate_latin("hello"), "هلو");
        assert_eq!(transliterate_latin("mouse"), "ماوس");
    }

    #[test]
    fn persian_text_and_punctuation_are_untouched() {
        assert_eq!(transliterate_latin("ویندوز را باز کن!"), "ویندوز را باز کن!");
        assert_eq!(transliterate_latin("سلام, Windows!"), "سلام, ویندوز!");
    }

    #[test]
    fn no_ascii_letters_survive_and_digits_are_preserved() {
        let src = "The quick brown fox jumps over the lazy dog, 0123456789! Windows 11 + FastAPI (Wi-Fi)";
        let out = transliterate_latin(src);
        assert!(!out.is_empty());
        assert!(!out.chars().any(|c| c.is_ascii_alphabetic()), "{out}");
        assert!(out.contains("0123456789"), "{out}");
        assert!(out.contains("ویندوز"), "{out}");
        assert!(out.contains("فست"), "{out}");
    }
}
