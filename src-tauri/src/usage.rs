use crate::i18n::tr;

use crate::claude::{Limits, Window};
use serde_json::Value;

pub fn no_token() -> String {
    tr("Нет входа в Claude Code", "Not signed in to Claude Code").into()
}
pub fn expired() -> String {
    tr("Токен Claude устарел, открой Claude Code", "Claude token expired, open Claude Code").into()
}

pub fn token_from(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    let t = v["claudeAiOauth"]["accessToken"].as_str()?;
    (!t.is_empty()).then(|| t.to_string())
}

fn window(v: &Value) -> Option<Window> {
    Some(Window {
        used_percentage: v.get("utilization")?.as_f64()?,
        resets_at: v["resets_at"]
            .as_str()
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
            .map(|d| d.timestamp())
            .unwrap_or(0),
    })
}

pub fn parse_usage(json: &str) -> Option<Limits> {
    let v: Value = serde_json::from_str(json).ok()?;
    Some(Limits { five_hour: window(&v["five_hour"]), seven_day: window(&v["seven_day"]) })
}

fn credentials_path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("USERPROFILE")?;
    Some(std::path::PathBuf::from(home).join(".claude").join(".credentials.json"))
}

pub fn fetch() -> Result<Limits, String> {
    let text = credentials_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .ok_or_else(no_token)?;
    let token = token_from(&text).ok_or_else(no_token)?;
    let resp = ureq::get("https://api.anthropic.com/api/oauth/usage")
        .timeout(std::time::Duration::from_secs(15))
        .set("Authorization", &format!("Bearer {token}"))
        .set("anthropic-beta", "oauth-2025-04-20")
        .set("User-Agent", "shura")
        .call();
    let body = match resp {
        Ok(r) => r.into_string().map_err(|_| crate::weather::no_network())?,
        Err(ureq::Error::Status(401 | 403, _)) => return Err(expired()),
        Err(ureq::Error::Status(code, _)) => return Err(format!("{} {code}", tr("Anthropic ответил", "Anthropic replied"))),
        Err(_) => return Err(crate::weather::no_network()),
    };
    parse_usage(&body).ok_or_else(|| tr("Лимиты: неожиданный ответ", "Limits: unexpected reply").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_found() {
        let j = r#"{"claudeAiOauth":{"accessToken":"sk-ant-oat01-abc","refreshToken":"x","expiresAt":1}}"#;
        assert_eq!(token_from(j).as_deref(), Some("sk-ant-oat01-abc"));
    }

    #[test]
    fn token_missing() {
        assert_eq!(token_from("{}"), None);
        assert_eq!(token_from(r#"{"claudeAiOauth":{"accessToken":""}}"#), None);
        assert_eq!(token_from("nope"), None);
    }

    #[test]
    fn usage_both_windows() {
        let j = r#"{"five_hour":{"utilization":62.0,"resets_at":"2025-11-30T22:00:00+00:00"},"seven_day":{"utilization":31.5,"resets_at":"2025-12-04T09:00:00Z"},"seven_day_opus":null}"#;
        let l = parse_usage(j).unwrap();
        assert_eq!(l.five_hour, Some(Window { used_percentage: 62.0, resets_at: 1764540000 }));
        assert_eq!(l.seven_day.unwrap().used_percentage, 31.5);
    }

    #[test]
    fn usage_nulls() {
        let l = parse_usage(r#"{"five_hour":null,"seven_day":{"utilization":3,"resets_at":null}}"#).unwrap();
        assert_eq!(l.five_hour, None);
        assert_eq!(l.seven_day, Some(Window { used_percentage: 3.0, resets_at: 0 }));
        assert_eq!(parse_usage("<html>"), None);
    }
}
