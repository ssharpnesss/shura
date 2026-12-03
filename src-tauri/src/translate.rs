use crate::i18n::{tr, Lang};
use std::time::Duration;

const MAX: usize = 5000;

/// Mostly-Cyrillic text is taken as Russian and goes to English whatever the UI language.
/// `None`: translate into the UI language and check what Google detected.
pub fn first_target(text: &str) -> Option<&'static str> {
    let cyr = text.chars().filter(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё')).count();
    let lat = text.chars().filter(|c| c.is_ascii_alphabetic()).count();
    (cyr > lat).then_some("en")
}

pub fn other(code: &str) -> &'static str {
    if code == "ru" { "en" } else { "ru" }
}

pub fn parse(v: &serde_json::Value) -> Option<String> {
    let first = v.get(0)?;
    let out = first.as_str().or_else(|| first.get(0)?.as_str())?;
    (!out.is_empty()).then(|| out.to_string())
}

/// Source language Google detected: `[["Hallo", "de"]]` → `de`.
pub fn detected(v: &serde_json::Value) -> Option<String> {
    v.get(0)?.get(1)?.as_str().map(String::from)
}

fn request(text: &str, tl: &str) -> Result<serde_json::Value, String> {
    let bad = || tr("Переводчик вернул непонятный ответ", "The translator sent an unexpected reply").to_string();
    ureq::post("https://clients5.google.com/translate_a/t")
        .query("client", "dict-chrome-ex")
        .query("sl", "auto")
        .query("tl", tl)
        .timeout(Duration::from_secs(10))
        .send_form(&[("q", text)])
        .map_err(|_| tr("Нет связи с переводчиком", "Can't reach the translator").to_string())?
        .into_json()
        .map_err(|_| bad())
}

/// Into the UI language; text already in the UI language goes to the other one.
pub fn translate(text: &str, ui: Lang) -> Result<String, String> {
    if text.chars().count() > MAX {
        return Err(tr("Слишком длинный текст", "Text is too long").into());
    }
    let bad = || tr("Переводчик вернул непонятный ответ", "The translator sent an unexpected reply").to_string();
    if let Some(tl) = first_target(text) {
        return parse(&request(text, tl)?).ok_or_else(bad);
    }
    let tl = ui.code();
    let v = request(text, tl)?;
    if detected(&v).as_deref() == Some(tl) {
        return parse(&request(text, other(tl))?).ok_or_else(bad);
    }
    parse(&v).ok_or_else(bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_target_rule() {
        assert_eq!(first_target("Привет, мир"), Some("en"));
        assert_eq!(first_target("hello"), None);
        assert_eq!(first_target("ab вг"), None);
    }

    #[test]
    fn detected_reads_source_lang() {
        assert_eq!(detected(&serde_json::json!([["Hallo", "de"]])).as_deref(), Some("de"));
        assert_eq!(detected(&serde_json::json!(["Hello"])), None);
    }

    #[test]
    fn other_swaps_ru_en() {
        assert_eq!(other("ru"), "en");
        assert_eq!(other("en"), "ru");
    }

    #[test]
    fn parse_reads_translation() {
        assert_eq!(parse(&serde_json::json!([["Hello.
World", "ru"]])).as_deref(), Some("Hello.
World"));
        assert_eq!(parse(&serde_json::json!(["Hello"])).as_deref(), Some("Hello"));
        assert_eq!(parse(&serde_json::json!({})), None);
        assert_eq!(parse(&serde_json::json!([[""]])), None);
    }

    #[test]
    fn too_long_fails_offline() {
        assert!(translate(&"а".repeat(5001), Lang::Ru).is_err());
    }
}
