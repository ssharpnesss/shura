use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

pub const DEFAULT_PORT: u16 = 47821;

/// Port from `%APPDATA%\shura\config.json`, or the default.
pub fn read_port() -> u16 {
    std::env::var_os("APPDATA")
        .and_then(|d| std::fs::read_to_string(Path::new(&d).join("shura").join("config.json")).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["port"].as_u64())
        .and_then(|p| u16::try_from(p).ok())
        .unwrap_or(DEFAULT_PORT)
}

/// POST `body` to `127.0.0.1:port{path}`. Never fails, never blocks longer than ~300 ms.
pub fn forward(port: u16, path: &str, body: &str) {
    // Local connect is sub-millisecond when shura listens; Windows takes ~1 s to refuse otherwise.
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

/// Short line for the Claude Code status bar.
pub fn statusline_line(json: &str) -> String {
    let v: Value = serde_json::from_str(json).unwrap_or(Value::Null);
    let mut parts = vec![];
    if let Some(m) = v["model"]["display_name"].as_str() {
        parts.push(m.to_string());
    }
    for (key, label) in [("five_hour", "5ч"), ("seven_day", "нед")] {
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

/// True if `command` is one of ours.
pub fn is_ours(command: &str) -> bool {
    command.contains("shura-hook")
}

/// Merge shura's statusLine and hooks into Claude Code settings.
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
        // Drop our old entries (any path), keep everything else.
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
        assert_eq!(statusline_line(full), "Opus · 5ч 62% · нед 31%");
        assert_eq!(statusline_line(r#"{"model":{"display_name":"Opus"}}"#), "Opus");
        assert_eq!(statusline_line("{}"), "shura");
        assert_eq!(statusline_line("garbage"), "shura");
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
}
