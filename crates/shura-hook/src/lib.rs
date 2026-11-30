use serde_json::Value;

pub const DEFAULT_PORT: u16 = 47821;

/// Port from `%APPDATA%\shura\config.json`, or the default.
pub fn read_port() -> u16 {
    unimplemented!()
}

/// POST `body` to `127.0.0.1:port{path}`. Never fails, never blocks longer than ~300 ms.
pub fn forward(_port: u16, _path: &str, _body: &str) {
    unimplemented!()
}

/// Short line for the Claude Code status bar.
pub fn statusline_line(_json: &str) -> String {
    unimplemented!()
}

/// True if `command` is one of ours.
pub fn is_ours(command: &str) -> bool {
    command.contains("shura-hook")
}

/// Merge shura's statusLine and hooks into Claude Code settings.
pub fn merge_settings(_existing: Value, _exe: &str) -> Value {
    unimplemented!()
}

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
        for e in ["UserPromptSubmit", "Stop", "PostToolUse", "SessionEnd", "Notification"] {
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
