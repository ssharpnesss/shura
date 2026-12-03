use serde::Serialize;
use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Ru,
    En,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::Ru => "ru",
            Lang::En => "en",
        }
    }
}

/// `setting` is `Config.lang`: "ru", "en" or anything else meaning "as in Windows".
pub fn resolve(setting: &str, system_ru: bool) -> Lang {
    match setting {
        "ru" => Lang::Ru,
        "en" => Lang::En,
        _ if system_ru => Lang::Ru,
        _ => Lang::En,
    }
}

pub fn system_is_ru() -> bool {
    const LANG_RUSSIAN: u16 = 0x19;
    (unsafe { windows::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3ff) == LANG_RUSSIAN
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

pub fn set(l: Lang) {
    CURRENT.store(l as u8, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    if CURRENT.load(Ordering::Relaxed) == Lang::En as u8 {
        Lang::En
    } else {
        Lang::Ru
    }
}

pub fn tr(ru: &'static str, en: &'static str) -> &'static str {
    match lang() {
        Lang::Ru => ru,
        Lang::En => en,
    }
}

/// `shura-hook` reads this file to pick the statusline language.
pub fn write_file(dir: &Path, l: Lang) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("lang"), l.code())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_setting_then_system() {
        assert_eq!(resolve("ru", false), Lang::Ru);
        assert_eq!(resolve("en", true), Lang::En);
        assert_eq!(resolve("auto", true), Lang::Ru);
        assert_eq!(resolve("auto", false), Lang::En);
        assert_eq!(resolve("de", false), Lang::En);
    }

    #[test]
    fn lang_file_roundtrip() {
        let dir = std::env::temp_dir().join(format!("shura-test-lang-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write_file(&dir, Lang::En).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("lang")).unwrap(), "en");
        write_file(&dir, Lang::Ru).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("lang")).unwrap(), "ru");
    }
}
