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

/// Sends a `PermissionRequest` to shura and waits for the decision.
/// Body of a 200 answer; `""` on any failure, so Claude Code falls back to its own dialog.
pub fn ask(port: u16, body: &str) -> String {
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(100)) else { return String::new() };
    let _ = s.set_write_timeout(Some(Duration::from_millis(300)));
    let _ = s.set_read_timeout(Some(Duration::from_secs(610)));
    let req = format!(
        "POST /permission HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let mut resp = String::new();
    if s.write_all(req.as_bytes()).is_err() || s.read_to_string(&mut resp).is_err() {
        return String::new();
    }
    match resp.split_once("\r\n\r\n") {
        Some((head, rest)) if head.lines().next().is_some_and(|l| l.contains(" 200 ")) => rest.to_string(),
        _ => String::new(),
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
    for (event, matcher, timeout) in HOOK_EVENTS {
        let mut groups: Vec<Value> = v["hooks"][event].as_array().cloned().unwrap_or_default();
        for g in groups.iter_mut() {
            if let Some(hs) = g["hooks"].as_array_mut() {
                hs.retain(|h| !h["command"].as_str().is_some_and(is_ours));
            }
        }
        groups.retain(|g| g["hooks"].as_array().is_some_and(|hs| !hs.is_empty()));
        let mut group = json!({"hooks": [{"type": "command", "command": hook_cmd, "timeout": timeout}]});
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

/// Connected by an older shura that did not register `PermissionRequest` yet.
pub fn needs_upgrade(v: &Value) -> bool {
    let has_permission = v["hooks"]["PermissionRequest"].as_array().is_some_and(|groups| {
        groups.iter().any(|g| g["hooks"].as_array().is_some_and(|hs| hs.iter().any(|h| h["command"].as_str().is_some_and(is_ours))))
    });
    is_connected(v) && !has_permission
}

pub const RESTORE_WINDOW: Duration = Duration::from_secs(10 * 60);

pub fn restore_due(marker_age: Option<Duration>) -> bool {
    marker_age.is_some_and(|a| a < RESTORE_WINDOW)
}

/// (event, matcher, timeout in seconds). `PermissionRequest` waits for a click, up to Claude Code's default 600 s.
const HOOK_EVENTS: [(&str, Option<&str>, u32); 7] = [
    ("UserPromptSubmit", None, 2),
    ("Stop", None, 2),
    ("PreToolUse", None, 2),
    ("PostToolUse", None, 2),
    ("SessionEnd", None, 2),
    ("Notification", Some("permission_prompt"), 2),
    ("PermissionRequest", None, 600),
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
    fn merge_adds_permission_request_with_long_timeout() {
        let v = merge_settings(json!({}), EXE);
        assert_eq!(v["hooks"]["PermissionRequest"][0]["hooks"][0]["timeout"], 600);
        assert_eq!(v["hooks"]["PreToolUse"][0]["hooks"][0]["timeout"], 2);
    }

    #[test]
    fn needs_upgrade_only_for_old_connected_settings() {
        let mut old = merge_settings(json!({}), EXE);
        old["hooks"].as_object_mut().unwrap().remove("PermissionRequest");
        assert!(needs_upgrade(&old));
        assert!(!needs_upgrade(&merge_settings(json!({}), EXE)));
        assert!(!needs_upgrade(&json!({})));
    }

    #[test]
    fn ask_to_dead_port_is_empty_and_fast() {
        let t = Instant::now();
        assert_eq!(ask(1, "{}"), "");
        assert!(t.elapsed() < Duration::from_secs(1));
    }

    /// One-shot server: reads the request, then runs `reply` on the stream.
    fn one_shot(reply: impl FnOnce(std::net::TcpStream) + Send + 'static) -> u16 {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let _ = s.read(&mut [0u8; 4096]);
            reply(s);
        });
        port
    }

    #[test]
    fn ask_returns_body_of_200() {
        let port = one_shot(|mut s| {
            std::thread::sleep(Duration::from_secs(1));
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nallo").unwrap();
        });
        assert_eq!(ask(port, "{}"), "allo");
    }

    #[test]
    fn ask_non_200_is_empty() {
        let port = one_shot(|mut s| s.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 4\r\n\r\nallo").unwrap());
        assert_eq!(ask(port, "{}"), "");
    }

    #[test]
    fn ask_dropped_connection_is_empty() {
        let port = one_shot(drop);
        assert_eq!(ask(port, "{}"), "");
    }

    #[test]
    fn ask_talks_to_tiny_http() {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let port = server.server_addr().to_ip().unwrap().port();
        std::thread::spawn(move || {
            if let Ok(Some(rq)) = server.recv_timeout(Duration::from_secs(5)) {
                let ok = rq.url() == "/permission";
                let _ = rq.respond(tiny_http::Response::from_string(if ok { "allo" } else { "wrong" }));
            }
        });
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || tx.send(ask(port, "{}")));
        assert_eq!(rx.recv_timeout(Duration::from_secs(6)).as_deref(), Ok("allo"));
    }

    #[test]
    fn install_into_empty() {
        let v = merge_settings(json!({}), EXE);
        assert_eq!(v["statusLine"]["type"], "command");
        assert_eq!(v["statusLine"]["command"], format!("\"{EXE}\" statusline"));
        for e in ["UserPromptSubmit", "Stop", "PreToolUse", "PostToolUse", "SessionEnd", "Notification", "PermissionRequest"] {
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
