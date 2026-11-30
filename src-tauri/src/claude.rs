use serde::Serialize;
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

pub fn parse_statusline(_json: &str) -> Option<Limits> {
    unimplemented!()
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

    pub fn check(&mut self, _l: &Limits) -> bool {
        unimplemented!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum SessionStatus {
    Working,
    WaitingUser,
    WaitingPermission,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Session {
    pub id: String,
    pub cwd: String,
    pub status: SessionStatus,
    pub started: i64,
    pub last_event: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PeekReason {
    SessionDone(String),
    SessionPermission(String),
    Limit,
    Track,
}

pub const SESSION_TIMEOUT_SECS: i64 = 30 * 60;

#[derive(Default)]
pub struct Sessions {
    map: HashMap<String, Session>,
}

impl Sessions {
    pub fn apply(&mut self, _json: &str, _now: i64) -> Option<PeekReason> {
        unimplemented!()
    }

    pub fn prune(&mut self, _now: i64) {
        unimplemented!()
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
