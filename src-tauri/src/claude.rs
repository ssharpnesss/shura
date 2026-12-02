use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Window {
    pub used_percentage: f64,
    pub resets_at: i64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Limits {
    pub five_hour: Option<Window>,
    pub seven_day: Option<Window>,
}

fn parse_window(v: &Value) -> Option<Window> {
    let used_percentage = v.get("used_percentage")?.as_f64()?;
    let resets_at = match v.get("resets_at") {
        Some(Value::Number(n)) => n.as_i64().unwrap_or(0),
        Some(Value::String(s)) => chrono::DateTime::parse_from_rfc3339(s)
            .map(|d| d.timestamp())
            .unwrap_or(0),
        _ => 0,
    };
    Some(Window { used_percentage, resets_at })
}

pub fn parse_statusline(json: &str) -> Option<Limits> {
    let v: Value = serde_json::from_str(json).ok()?;
    let rl = &v["rate_limits"];
    Some(Limits {
        five_hour: parse_window(&rl["five_hour"]),
        seven_day: parse_window(&rl["seven_day"]),
    })
}

pub struct LimitAlert {
    pub threshold: f64,
    armed5: bool,
    armed7: bool,
}

impl LimitAlert {
    pub fn new(threshold: f64) -> Self {
        Self { threshold, armed5: true, armed7: true }
    }

    pub fn check(&mut self, l: &Limits) -> bool {
        let t = self.threshold;
        let step = |w: &Option<Window>, armed: &mut bool| match w {
            Some(w) if w.used_percentage >= t => std::mem::replace(armed, false),
            Some(_) => {
                *armed = true;
                false
            }
            None => false,
        };
        let a = step(&l.five_hour, &mut self.armed5);
        let b = step(&l.seven_day, &mut self.armed7);
        a || b
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum SessionStatus {
    Working,
    WaitingUser,
    WaitingPermission,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum ActKind {
    Thinking,
    Reading,
    Editing,
    Running,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Last {
    pub text: String,
    pub meta: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Session {
    pub id: String,
    pub cwd: String,
    pub status: SessionStatus,
    pub started: i64,
    pub last_event: i64,
    pub kind: ActKind,
    pub action: String,
    pub last: Option<Last>,
    pub title: Option<String>,
    #[serde(skip)]
    transcript: Option<String>,
    #[serde(skip)]
    title_due: bool,
}

pub const TITLE_TAIL: u64 = 2 * 1024 * 1024;

pub fn title_from(tail: &str) -> Option<String> {
    let (mut custom, mut ai) = (None, None);
    for line in tail.lines().filter(|l| l.contains("-title\"")) {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        match v["type"].as_str() {
            Some("custom-title") => custom = v["customTitle"].as_str().map(String::from).or(custom),
            Some("ai-title") => ai = v["aiTitle"].as_str().map(String::from).or(ai),
            _ => {}
        }
    }
    custom.or(ai).filter(|t| !t.trim().is_empty())
}

fn read_tail(path: &str) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(TITLE_TAIL))).ok()?;
    let mut buf = vec![];
    f.read_to_end(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

pub fn lines_ru(n: u64) -> String {
    let word = match (n % 10, n % 100) {
        (_, 11..=14) => "строк",
        (1, _) => "строка",
        (2..=4, _) => "строки",
        _ => "строк",
    };
    format!("{n} {word}")
}

const THINKING: &str = "Думает";

fn file_name(input: &Value) -> String {
    let p = input["file_path"].as_str().or(input["notebook_path"].as_str()).unwrap_or("файл");
    p.rsplit(['\\', '/']).next().unwrap_or(p).to_string()
}

fn doing(tool: &str, input: &Value) -> (ActKind, String) {
    match tool {
        "Read" => (ActKind::Reading, format!("Читает {}", file_name(input))),
        "Grep" | "Glob" => (ActKind::Reading, "Ищет в коде".into()),
        "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => (ActKind::Editing, format!("Правит {}", file_name(input))),
        "Bash" | "PowerShell" => (ActKind::Running, "Выполняет команду".into()),
        "WebFetch" | "WebSearch" => (ActKind::Reading, "Ищет в сети".into()),
        "Task" | "Agent" => (ActKind::Running, "Работает с агентом".into()),
        _ => (ActKind::Other, tool.to_string()),
    }
}

fn short(s: &str, max: usize) -> String {
    let s = s.lines().next().unwrap_or("").trim();
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max - 1).collect::<String>())
    }
}

fn done(tool: &str, input: &Value, response: &Value) -> Last {
    let (text, meta) = match tool {
        "Read" => {
            let n = response["file"]["numLines"].as_u64().or_else(|| {
                response["file"]["content"].as_str().map(|c| c.lines().count() as u64)
            });
            (format!("Прочитал {}", file_name(input)), n.map(lines_ru))
        }
        "Edit" | "MultiEdit" | "NotebookEdit" => (format!("Изменил {}", file_name(input)), None),
        "Write" => (format!("Записал {}", file_name(input)), None),
        "Bash" | "PowerShell" => ("Выполнил команду".into(), input["command"].as_str().map(|c| short(c, 40))),
        "Grep" | "Glob" => ("Поиск".into(), input["pattern"].as_str().map(|p| short(p, 40))),
        "WebFetch" | "WebSearch" => ("Посмотрел в сети".into(), None),
        _ => (tool.to_string(), None),
    };
    Last { text, meta }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PeekReason {
    SessionDone(String),
    SessionPermission(String),
    Limit,
    Track,
    Heat,
}

pub const SESSION_TIMEOUT_SECS: i64 = 30 * 60;

#[derive(Default)]
pub struct Sessions {
    map: HashMap<String, Session>,
}

impl Sessions {
    pub fn apply(&mut self, json: &str, now: i64) -> Option<PeekReason> {
        let v: Value = serde_json::from_str(json).ok()?;
        let id = v["session_id"].as_str()?.to_string();
        let event = v["hook_event_name"].as_str()?;
        let (status, peek) = match event {
            "UserPromptSubmit" | "PreToolUse" | "PostToolUse" => (SessionStatus::Working, None),
            "Stop" => (SessionStatus::WaitingUser, Some(PeekReason::SessionDone(id.clone()))),
            "Notification" if v["notification_type"] == "permission_prompt" => (
                SessionStatus::WaitingPermission,
                Some(PeekReason::SessionPermission(id.clone())),
            ),
            "SessionEnd" => {
                self.map.remove(&id);
                return None;
            }
            _ => return None,
        };
        let cwd = v["cwd"].as_str().unwrap_or_default().to_string();
        let s = self.map.entry(id.clone()).or_insert_with(|| Session {
            id,
            cwd: cwd.clone(),
            status,
            started: now,
            last_event: now,
            kind: ActKind::Thinking,
            action: THINKING.into(),
            last: None,
            title: None,
            transcript: None,
            title_due: true,
        });
        s.status = status;
        s.last_event = now;
        if !cwd.is_empty() {
            s.cwd = cwd;
        }
        if let Some(t) = v["transcript_path"].as_str() {
            s.transcript = Some(t.to_string());
        }
        if matches!(event, "UserPromptSubmit" | "Stop") {
            s.title_due = true;
        }
        let tool = v["tool_name"].as_str().unwrap_or_default();
        match event {
            "UserPromptSubmit" => {
                (s.kind, s.action, s.last) = (ActKind::Thinking, THINKING.into(), None);
            }
            "PreToolUse" => (s.kind, s.action) = doing(tool, &v["tool_input"]),
            "PostToolUse" => {
                (s.kind, s.action) = (ActKind::Thinking, THINKING.into());
                s.last = Some(done(tool, &v["tool_input"], &v["tool_response"]));
            }
            _ => {}
        }
        peek
    }

    pub fn refresh_due(&mut self) {
        for s in self.map.values_mut().filter(|s| s.title_due) {
            s.title_due = false;
            if let Some(t) = s.transcript.as_deref().and_then(read_tail).as_deref().and_then(title_from) {
                s.title = Some(t);
            }
        }
    }

    pub fn prune(&mut self, now: i64) {
        self.map.retain(|_, s| now - s.last_event < SESSION_TIMEOUT_SECS);
    }

    pub fn get(&self, id: &str) -> Option<&Session> {
        self.map.get(id)
    }

    pub fn list(&self) -> Vec<Session> {
        let mut v: Vec<Session> = self.map.values().cloned().collect();
        v.sort_by_key(|s| s.started);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win(p: f64) -> Limits {
        Limits { five_hour: Some(Window { used_percentage: p, resets_at: 0 }), seven_day: None }
    }

    fn ev(name: &str, id: &str, extra: &str) -> String {
        format!(r#"{{"hook_event_name":"{name}","session_id":"{id}","cwd":"C:\\proj"{extra}}}"#)
    }

    #[test]
    fn title_prefers_custom_then_last_ai() {
        let t = "garbage\"}\n{\"type\":\"ai-title\",\"aiTitle\":\"Старое\"}\n{\"type\":\"ai-title\",\"aiTitle\":\"Новое\"}\n";
        assert_eq!(title_from(t).as_deref(), Some("Новое"));
        let t2 = format!("{t}{{\"type\":\"custom-title\",\"customTitle\":\"Моё\"}}\n{{\"type\":\"ai-title\",\"aiTitle\":\"Ещё\"}}\n");
        assert_eq!(title_from(&t2).as_deref(), Some("Моё"));
        assert_eq!(title_from("{\"type\":\"user\"}\n"), None);
    }

    #[test]
    fn refresh_reads_tail_and_keeps_old() {
        let dir = std::env::temp_dir().join(format!("shura-title-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("s.jsonl");
        let pad = "x".repeat(3 * 1024 * 1024);
        std::fs::write(&f, format!("{{\"type\":\"ai-title\",\"aiTitle\":\"Далеко\"}}\n{pad}\n{{\"type\":\"ai-title\",\"aiTitle\":\"Близко\"}}\n")).unwrap();
        let mut s = Sessions::default();
        let path = f.to_string_lossy().replace('\\', "\\\\");
        s.apply(&ev("UserPromptSubmit", "a", &format!(r#","transcript_path":"{path}""#)), 0);
        s.refresh_due();
        assert_eq!(s.get("a").unwrap().title.as_deref(), Some("Близко"));
        std::fs::write(&f, "{\"type\":\"user\"}\n").unwrap();
        s.apply(&ev("Stop", "a", ""), 1);
        s.refresh_due();
        assert_eq!(s.get("a").unwrap().title.as_deref(), Some("Близко"));
        s.apply(&ev("PreToolUse", "a", r#","tool_name":"Read""#), 2);
        std::fs::write(&f, "{\"type\":\"ai-title\",\"aiTitle\":\"Не читалось\"}\n").unwrap();
        s.refresh_due();
        assert_eq!(s.get("a").unwrap().title.as_deref(), Some("Близко"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn limits_both_windows() {
        let l = parse_statusline(r#"{"rate_limits":{"five_hour":{"used_percentage":62.5,"resets_at":1764540000},"seven_day":{"used_percentage":31,"resets_at":1764900000}}}"#).unwrap();
        assert_eq!(l.five_hour, Some(Window { used_percentage: 62.5, resets_at: 1764540000 }));
        assert_eq!(l.seven_day.unwrap().used_percentage, 31.0);
    }

    #[test]
    fn limits_iso_reset_time() {
        let l = parse_statusline(r#"{"rate_limits":{"five_hour":{"used_percentage":1,"resets_at":"2025-11-30T22:00:00Z"}}}"#).unwrap();
        assert_eq!(l.five_hour.unwrap().resets_at, 1764540000);
    }

    #[test]
    fn limits_missing_windows() {
        let l = parse_statusline(r#"{"rate_limits":{"seven_day":{"used_percentage":5,"resets_at":1}}}"#).unwrap();
        assert_eq!(l.five_hour, None);
        assert!(l.seven_day.is_some());
        assert_eq!(parse_statusline("{}"), Some(Limits::default()));
        assert_eq!(parse_statusline("not json"), None);
    }

    #[test]
    fn alert_fires_once_on_crossing() {
        let mut a = LimitAlert::new(80.0);
        assert!(!a.check(&win(79.0)));
        assert!(a.check(&win(81.0)));
        assert!(!a.check(&win(85.0)));
        assert!(!a.check(&win(50.0)));
        assert!(a.check(&win(90.0)));
    }

    #[test]
    fn stop_marks_waiting_and_peeks() {
        let mut s = Sessions::default();
        assert_eq!(s.apply(&ev("UserPromptSubmit", "a", ""), 100), None);
        assert_eq!(s.get("a").unwrap().status, SessionStatus::Working);
        assert_eq!(s.apply(&ev("Stop", "a", ""), 200), Some(PeekReason::SessionDone("a".into())));
        let a = s.get("a").unwrap();
        assert_eq!(a.status, SessionStatus::WaitingUser);
        assert_eq!(a.started, 100);
        assert_eq!(a.last_event, 200);
        assert_eq!(a.cwd, "C:\\proj");
    }

    #[test]
    fn idle_notification_ignored() {
        let mut s = Sessions::default();
        s.apply(&ev("Stop", "a", ""), 100);
        let r = s.apply(&ev("Notification", "a", r#","notification_type":"idle_prompt""#), 160);
        assert_eq!(r, None);
        assert_eq!(s.get("a").unwrap().status, SessionStatus::WaitingUser);
    }

    #[test]
    fn permission_then_posttool_back_to_working() {
        let mut s = Sessions::default();
        s.apply(&ev("UserPromptSubmit", "a", ""), 1);
        let r = s.apply(&ev("Notification", "a", r#","notification_type":"permission_prompt""#), 2);
        assert_eq!(r, Some(PeekReason::SessionPermission("a".into())));
        assert_eq!(s.get("a").unwrap().status, SessionStatus::WaitingPermission);
        s.apply(&ev("PostToolUse", "a", ""), 3);
        assert_eq!(s.get("a").unwrap().status, SessionStatus::Working);
    }

    #[test]
    fn prompt_starts_thinking() {
        let mut s = Sessions::default();
        s.apply(&ev("UserPromptSubmit", "a", ""), 1);
        let a = s.get("a").unwrap();
        assert_eq!(a.kind, ActKind::Thinking);
        assert_eq!(a.action, "Думает");
        assert_eq!(a.last, None);
    }

    #[test]
    fn pretool_read_shows_file() {
        let mut s = Sessions::default();
        s.apply(&ev("PreToolUse", "a", r#","tool_name":"Read","tool_input":{"file_path":"C:\\proj\\app-sidebar.tsx"}"#), 1);
        let a = s.get("a").unwrap();
        assert_eq!(a.kind, ActKind::Reading);
        assert_eq!(a.action, "Читает app-sidebar.tsx");
        assert_eq!(a.status, SessionStatus::Working);
    }

    #[test]
    fn posttool_read_records_lines() {
        let mut s = Sessions::default();
        s.apply(&ev("PostToolUse", "a", r#","tool_name":"Read","tool_input":{"file_path":"/p/app-sidebar.tsx"},"tool_response":{"type":"text","file":{"numLines":219}}"#), 1);
        let a = s.get("a").unwrap();
        assert_eq!(a.kind, ActKind::Thinking);
        assert_eq!(a.action, "Думает");
        assert_eq!(a.last, Some(Last { text: "Прочитал app-sidebar.tsx".into(), meta: Some("219 строк".into()) }));
    }

    #[test]
    fn tool_kinds() {
        let mut s = Sessions::default();
        let pre = |tool: &str, input: &str| ev("PreToolUse", "a", &format!(r#","tool_name":"{tool}","tool_input":{input}"#));
        s.apply(&pre("Edit", r#"{"file_path":"/p/main.ts"}"#), 1);
        assert_eq!((s.get("a").unwrap().kind, s.get("a").unwrap().action.as_str()), (ActKind::Editing, "Правит main.ts"));
        s.apply(&pre("Bash", r#"{"command":"cargo test"}"#), 2);
        assert_eq!((s.get("a").unwrap().kind, s.get("a").unwrap().action.as_str()), (ActKind::Running, "Выполняет команду"));
        s.apply(&pre("Grep", r#"{"pattern":"foo"}"#), 3);
        assert_eq!((s.get("a").unwrap().kind, s.get("a").unwrap().action.as_str()), (ActKind::Reading, "Ищет в коде"));
        s.apply(&pre("mcp__x__y", "{}"), 4);
        assert_eq!((s.get("a").unwrap().kind, s.get("a").unwrap().action.as_str()), (ActKind::Other, "mcp__x__y"));
    }

    #[test]
    fn posttool_bash_records_command() {
        let mut s = Sessions::default();
        s.apply(&ev("PostToolUse", "a", r#","tool_name":"Bash","tool_input":{"command":"cargo test --workspace -q"}"#), 1);
        assert_eq!(
            s.get("a").unwrap().last,
            Some(Last { text: "Выполнил команду".into(), meta: Some("cargo test --workspace -q".into()) })
        );
    }

    #[test]
    fn lines_plural() {
        assert_eq!(lines_ru(1), "1 строка");
        assert_eq!(lines_ru(3), "3 строки");
        assert_eq!(lines_ru(5), "5 строк");
        assert_eq!(lines_ru(11), "11 строк");
        assert_eq!(lines_ru(21), "21 строка");
        assert_eq!(lines_ru(219), "219 строк");
    }

    #[test]
    fn session_end_removes() {
        let mut s = Sessions::default();
        s.apply(&ev("UserPromptSubmit", "a", ""), 1);
        s.apply(&ev("SessionEnd", "a", ""), 2);
        assert!(s.get("a").is_none());
    }

    #[test]
    fn prune_after_30_min() {
        let mut s = Sessions::default();
        s.apply(&ev("UserPromptSubmit", "old", ""), 0);
        s.apply(&ev("UserPromptSubmit", "new", ""), 2);
        s.prune(1801);
        assert!(s.get("old").is_none());
        assert!(s.get("new").is_some());
    }
}
