#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Pt,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LangPref {
    Auto,
    Pt,
    En,
}

impl LangPref {
    pub fn from_str(s: &str) -> Self {
        match s {
            "pt" => LangPref::Pt,
            "en" => LangPref::En,
            _ => LangPref::Auto,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            LangPref::Auto => "auto",
            LangPref::Pt => "pt",
            LangPref::En => "en",
        }
    }

    pub fn resolve(self) -> Lang {
        match self {
            LangPref::Pt => Lang::Pt,
            LangPref::En => Lang::En,
            LangPref::Auto => detect_windows_lang(),
        }
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

/// Detects the Windows UI language automatically.
/// Primary language ID 0x16 = LANG_PORTUGUESE -> Lang::Pt; all other locales -> Lang::En.
pub fn detect_windows_lang() -> Lang {
    #[cfg(windows)]
    {
        let lang_id = unsafe { GetUserDefaultUILanguage() };
        let primary = lang_id & 0x03FF;
        if primary == 0x16 {
            Lang::Pt
        } else {
            Lang::En
        }
    }
    #[cfg(not(windows))]
    {
        Lang::En
    }
}

#[inline]
pub fn tr(lang: Lang, pt: &'static str, en: &'static str) -> &'static str {
    match lang {
        Lang::Pt => pt,
        Lang::En => en,
    }
}
