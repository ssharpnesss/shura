use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

pub const DEFAULT_PORT: u16 = 47821;

pub fn read_port() -> u16 {
    std::env::var_os("APPDATA")
        .and_then(|d| std::fs::read_to_string(Path::new(&d).join("shura").join("config.json")).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["port"].as_u64())
        .and_then(|p| u16::try_from(p).ok())
        .unwrap_or(DEFAULT_PORT)
}

pub fn forward(port: u16, path: &str, body: &str) {
    let connect_timeout = Duration::from_millis(100);
    let timeout = Duration::from_millis(300);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut s) = TcpStream::connect_timeout(&addr, connect_timeout) else { return };
    let _ = s.set_write_timeout(Some(timeout));
    let _ = s.set_read_timeout(Some(timeout));
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    if s.write_all(req.as_bytes()).is_ok() {
        let _ = s.read(&mut [0u8; 64]);
    }
}

pub fn read_lang() -> &'static str {
    let file = std::env::var_os("APPDATA").and_then(|d| std::fs::read_to_string(Path::new(&d).join("shura").join("lang")).ok());
    match file.as_deref().map(str::trim) {
        Some("ru") => "ru",
        _ => "en",
    }
}

pub fn statusline_line(json: &str, lang: &str) -> String {
    let v: Value = serde_json::from_str(json).unwrap_or(Value::Null);
    let mut parts = vec![];
    if let Some(m) = v["model"]["display_name"].as_str() {
        parts.push(m.to_string());
    }
    let labels = if lang == "ru" { ["5ч", "нед"] } else { ["5h", "wk"] };
    for (key, label) in [("five_hour", labels[0]), ("seven_day", labels[1])] {
        if let Some(p) = v["rate_limits"][key]["used_percentage"].as_f64() {
            parts.push(format!("{label} {}%", p.round()));
        }
    }
    if parts.is_empty() {
        "shura".into()
    } else {
        parts.join(" · ")
    }
}

pub fn is_ours(command: &str) -> bool {
    command.contains("shura-hook")
}

pub fn merge_settings(existing: Value, exe: &str) -> Value {
    let mut v = if existing.is_object() { existing } else { json!({}) };
    let status_cmd = format!("\"{exe}\" statusline");
    let hook_cmd = format!("\"{exe}\" hook");

    let foreign_status = v["statusLine"]["command"].as_str().is_some_and(|c| !is_ours(c));
    if !foreign_status {
        v["statusLine"] = json!({"type": "command", "command": status_cmd});
    }

    if !v["hooks"].is_object() {
        v["hooks"] = json!({});
    }
    for (event, matcher) in HOOK_EVENTS {
        let mut groups: Vec<Value> = v["hooks"][event].as_array().cloned().unwrap_or_default();
        for g in groups.iter_mut() {
            if let Some(hs) = g["hooks"].as_array_mut() {
                hs.retain(|h| !h["command"].as_str().is_some_and(is_ours));
            }
        }
        groups.retain(|g| g["hooks"].as_array().is_some_and(|hs| !hs.is_empty()));
        let mut group = json!({"hooks": [{"type": "command", "command": hook_cmd, "timeout": 2}]});
        if let Some(m) = matcher {
            group["matcher"] = json!(m);
        }
        groups.push(group);
        v["hooks"][event] = Value::Array(groups);
    }
    v
}

pub fn remove_settings(existing: Value) -> (Value, bool) {
    let mut v = existing;
    let mut removed = false;
    if v["statusLine"]["command"].as_str().is_some_and(is_ours) {
        v.as_object_mut().unwrap().remove("statusLine");
        removed = true;
    }
    if let Some(hooks) = v.get_mut("hooks").and_then(Value::as_object_mut) {
        for groups in hooks.values_mut() {
            let Some(list) = groups.as_array_mut() else { continue };
            for g in list.iter_mut() {
                if let Some(hs) = g["hooks"].as_array_mut() {
                    let before = hs.len();
                    hs.retain(|h| !h["command"].as_str().is_some_and(is_ours));
                    removed |= hs.len() != before;
                }
            }
            list.retain(|g| !g["hooks"].as_array().is_some_and(|hs| hs.is_empty()));
        }
        hooks.retain(|_, groups| !groups.as_array().is_some_and(|l| l.is_empty()));
        if hooks.is_empty() {
            v.as_object_mut().unwrap().remove("hooks");
        }
    }
    (v, removed)
}

pub fn is_connected(v: &Value) -> bool {
    remove_settings(v.clone()).1
}

pub const RESTORE_WINDOW: Duration = Duration::from_secs(10 * 60);

pub fn restore_due(marker_age: Option<Duration>) -> bool {
    marker_age.is_some_and(|a| a < RESTORE_WINDOW)
}

const HOOK_EVENTS: [(&str, Option<&str>); 6] = [
    ("UserPromptSubmit", None),
    ("Stop", None),
    ("PreToolUse", None),
    ("PostToolUse", None),
    ("SessionEnd", None),
    ("Notification", Some("permission_prompt")),
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::{Duration, Instant};

    const EXE: &str = r"C:\Program Files\shura\shura-hook.exe";

    #[test]
    fn forward_to_dead_port_is_silent() {
        let t = Instant::now();
        forward(1, "/hook", "{}");
        assert!(t.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn statusline_line_formats() {
        let full = r#"{"model":{"display_name":"Opus"},"rate_limits":{"five_hour":{"used_percentage":62.4},"seven_day":{"used_percentage":31}}}"#;
        assert_eq!(statusline_line(full, "ru"), "Opus · 5ч 62% · нед 31%");
        assert_eq!(statusline_line(r#"{"model":{"display_name":"Opus"}}"#, "ru"), "Opus");
        assert_eq!(statusline_line("{}", "ru"), "shura");
        assert_eq!(statusline_line("garbage", "ru"), "shura");
    }

    #[test]
    fn statusline_line_english() {
        let full = r#"{"model":{"display_name":"Opus"},"rate_limits":{"five_hour":{"used_percentage":62.4},"seven_day":{"used_percentage":31}}}"#;
        assert_eq!(statusline_line(full, "en"), "Opus · 5h 62% · wk 31%");
    }

    fn hook_cmds(v: &Value, event: &str) -> Vec<String> {
        v["hooks"][event]
            .as_array()
            .map(|groups| {
                groups
                    .iter()
                    .flat_map(|g| g["hooks"].as_array().cloned().unwrap_or_default())
                    .filter_map(|h| h["command"].as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn install_into_empty() {
        let v = merge_settings(json!({}), EXE);
        assert_eq!(v["statusLine"]["type"], "command");
        assert_eq!(v["statusLine"]["command"], format!("\"{EXE}\" statusline"));
        for e in ["UserPromptSubmit", "Stop", "PreToolUse", "PostToolUse", "SessionEnd", "Notification"] {
            assert_eq!(hook_cmds(&v, e), vec![format!("\"{EXE}\" hook")], "{e}");
        }
        assert_eq!(v["hooks"]["Notification"][0]["matcher"], "permission_prompt");
        assert_eq!(v["hooks"]["Stop"][0]["hooks"][0]["timeout"], 2);
    }

    #[test]
    fn install_keeps_foreign_statusline() {
        let before = json!({
            "model": "opus",
            "statusLine": {"type": "command", "command": "ccstatus"},
            "hooks": {"Stop": [{"hooks": [{"type": "command", "command": "notify.exe"}]}]}
        });
        let v = merge_settings(before, EXE);
        assert_eq!(v["statusLine"]["command"], "ccstatus");
        assert_eq!(v["model"], "opus");
        let stop = hook_cmds(&v, "Stop");
        assert!(stop.contains(&"notify.exe".to_string()));
        assert!(stop.contains(&format!("\"{EXE}\" hook")));
    }

    #[test]
    fn install_replaces_old_shura_path() {
        let old = merge_settings(json!({}), r"C:\old\shura-hook.exe");
        let v = merge_settings(old, EXE);
        assert_eq!(v["statusLine"]["command"], format!("\"{EXE}\" statusline"));
        assert_eq!(hook_cmds(&v, "Stop"), vec![format!("\"{EXE}\" hook")]);
    }

    #[test]
    fn install_is_idempotent() {
        let once = merge_settings(json!({"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "x"}]}]}}), EXE);
        let twice = merge_settings(once.clone(), EXE);
        assert_eq!(once, twice);
    }

    #[test]
    fn uninstall_removes_only_ours() {
        let foreign = json!({"type": "command", "command": "other.exe"});
        let start = json!({"hooks": {"Stop": [{"hooks": [foreign]}]}, "statusLine": {"type": "command", "command": "mine.exe"}});
        let (v, removed) = remove_settings(merge_settings(start, EXE));
        assert!(removed);
        assert_eq!(hook_cmds(&v, "Stop"), vec!["other.exe"]);
        assert_eq!(v["statusLine"]["command"], "mine.exe");
        assert!(v["hooks"].get("PreToolUse").is_none());
    }

    #[test]
    fn uninstall_keeps_foreign_in_mixed_group() {
        let mixed = json!({"hooks": {"Stop": [{"hooks": [
            {"type": "command", "command": format!("\"{EXE}\" hook")},
            {"type": "command", "command": "other.exe"}]}]}});
        let (v, removed) = remove_settings(mixed);
        assert!(removed);
        assert_eq!(hook_cmds(&v, "Stop"), vec!["other.exe"]);
    }

    #[test]
    fn uninstall_drops_empty_hooks_and_our_statusline() {
        let (v, removed) = remove_settings(merge_settings(json!({"model": "opus"}), EXE));
        assert!(removed);
        assert!(v.get("hooks").is_none());
        assert!(v.get("statusLine").is_none());
        assert_eq!(v["model"], "opus");
    }

    #[test]
    fn uninstall_is_idempotent() {
        let (once, _) = remove_settings(merge_settings(json!({}), EXE));
        let (twice, removed) = remove_settings(once.clone());
        assert!(!removed);
        assert_eq!(once, twice);
    }

    #[test]
    fn connected_detects_hooks_or_statusline() {
        assert!(is_connected(&merge_settings(json!({}), EXE)));
        assert!(!is_connected(&json!({})));
        assert!(is_connected(&json!({"statusLine": {"command": format!("\"{EXE}\" statusline")}})));
    }

    #[test]
    fn restore_only_for_fresh_marker() {
        assert!(restore_due(Some(Duration::from_secs(30))));
        assert!(!restore_due(Some(Duration::from_secs(601))));
        assert!(!restore_due(None));
    }
}
