use std::time::Duration;

const MAX: usize = 5000;

pub fn target(text: &str) -> &'static str {
    let cyr = text.chars().filter(|c| matches!(c, 'а'..='я' | 'А'..='Я' | 'ё' | 'Ё')).count();
    let lat = text.chars().filter(|c| c.is_ascii_alphabetic()).count();
    if cyr > lat {
        "en"
    } else {
        "ru"
    }
}

pub fn parse(v: &serde_json::Value) -> Option<String> {
    let first = v.get(0)?;
    let out = first.as_str().or_else(|| first.get(0)?.as_str())?;
    (!out.is_empty()).then(|| out.to_string())
}

pub fn translate(text: &str) -> Result<String, String> {
    if text.chars().count() > MAX {
        return Err("Слишком длинный текст".into());
    }
    let v: serde_json::Value = ureq::post("https://clients5.google.com/translate_a/t")
        .query("client", "dict-chrome-ex")
        .query("sl", "auto")
        .query("tl", target(text))
        .timeout(Duration::from_secs(10))
        .send_form(&[("q", text)])
        .map_err(|_| "Нет связи с переводчиком".to_string())?
        .into_json()
        .map_err(|_| "Переводчик вернул непонятный ответ".to_string())?;
    parse(&v).ok_or("Переводчик вернул непонятный ответ".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_by_script() {
        assert_eq!(target("Привет, мир"), "en");
        assert_eq!(target("hello"), "ru");
        assert_eq!(target("git commit -m фикс"), "ru");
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
        assert_eq!(translate(&"а".repeat(5001)), Err("Слишком длинный текст".to_string()));
    }
}
