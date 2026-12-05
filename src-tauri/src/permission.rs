//! Permission requests from Claude Code waiting for an answer in the capsule.

use crate::claude::{file_name, pick, short};
use crate::i18n::Lang;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Claude Code's default hook timeout: past it the hook is gone.
pub const ASK_TTL_SECS: i64 = 600;

#[derive(Debug, Clone, Serialize)]
pub struct Ask {
    pub id: u64,
    pub session: String,
    #[serde(skip)]
    pub agent: Option<String>,
    pub tool: String,
    pub detail: String,
    pub always: bool,
    #[serde(skip)]
    pub suggestions: Value,
    #[serde(skip)]
    pub created: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub enum Choice {
    Allow,
    Always,
    Deny,
}

/// `None` for bad JSON and for tools that need more than yes/no.
pub fn parse(body: &str, now: i64) -> Option<Ask> {
    let v: Value = serde_json::from_str(body).ok()?;
    let session = v["session_id"].as_str()?.to_string();
    let tool = v["tool_name"].as_str()?.to_string();
    if matches!(tool.as_str(), "AskUserQuestion" | "ExitPlanMode") {
        return None;
    }
    let input = &v["tool_input"];
    let text = |key: &str| input[key].as_str().map(|s| short(s, 60)).unwrap_or_default();
    let detail = match tool.as_str() {
        "Bash" | "PowerShell" => text("command"),
        "Read" | "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => file_name(input, Lang::En),
        "WebFetch" => text("url"),
        "WebSearch" => text("query"),
        "Grep" | "Glob" => text("pattern"),
        _ => String::new(),
    };
    let suggestions = v["permission_suggestions"].clone();
    Some(Ask {
        id: 0,
        session,
        agent: v["agent_id"].as_str().map(String::from),
        tool,
        detail,
        always: suggestions.as_array().is_some_and(|a| !a.is_empty()),
        suggestions,
        created: now,
    })
}

pub fn decision(choice: Choice, ask: &Ask, lang: Lang) -> String {
    let d = match choice {
        Choice::Allow => json!({"behavior": "allow"}),
        Choice::Always => json!({"behavior": "allow", "updatedPermissions": ask.suggestions}),
        Choice::Deny => json!({"behavior": "deny", "message": pick(lang, "Отклонено в shura", "Denied in shura"), "interrupt": true}),
    };
    json!({"hookSpecificOutput": {"hookEventName": "PermissionRequest", "decision": d}}).to_string()
}

/// Asks waiting for an answer, each with whatever replies to its hook (`R`).
pub struct Pending<R> {
    next: u64,
    items: Vec<(Ask, R)>,
}

impl<R> Default for Pending<R> {
    fn default() -> Self {
        Self { next: 1, items: Vec::new() }
    }
}

impl<R> Pending<R> {
    /// Stores the ask under a new id; older asks of the same agent are returned to be released.
    pub fn add(&mut self, mut ask: Ask, r: R) -> (u64, Vec<R>) {
        let old = self.remove_where(|a| a.session == ask.session && a.agent == ask.agent);
        ask.id = self.next;
        self.next += 1;
        self.items.push((ask, r));
        (self.next - 1, old)
    }

    pub fn take(&mut self, id: u64) -> Option<(Ask, R)> {
        let i = self.items.iter().position(|(a, _)| a.id == id)?;
        Some(self.items.remove(i))
    }

    /// A later event of the same agent means the dialog was answered elsewhere.
    pub fn close_for(&mut self, event: &Value) -> Vec<R> {
        let closing = matches!(
            event["hook_event_name"].as_str(),
            Some("PreToolUse" | "PostToolUse" | "UserPromptSubmit" | "Stop" | "SessionEnd")
        );
        let (Some(session), true) = (event["session_id"].as_str(), closing) else { return Vec::new() };
        // A closed session takes its subagents' asks with it.
        let all = event["hook_event_name"] == "SessionEnd";
        let agent = event["agent_id"].as_str();
        self.remove_where(|a| a.session == session && (all || a.agent.as_deref() == agent))
    }

    pub fn prune(&mut self, now: i64) -> Vec<R> {
        self.remove_where(|a| now - a.created >= ASK_TTL_SECS)
    }

    pub fn drain(&mut self) -> Vec<R> {
        self.items.drain(..).map(|(_, r)| r).collect()
    }

    pub fn has_session(&self, session: &str) -> bool {
        self.items.iter().any(|(a, _)| a.session == session)
    }

    pub fn list(&self) -> Vec<Ask> {
        self.items.iter().map(|(a, _)| a.clone()).collect()
    }

    fn remove_where(&mut self, f: impl Fn(&Ask) -> bool) -> Vec<R> {
        let (gone, keep) = std::mem::take(&mut self.items).into_iter().partition(|(a, _)| f(a));
        self.items = keep;
        gone.into_iter().map(|(_, r)| r).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use serde_json::{json, Value};

    const BASH: &str = r#"{"session_id":"s","hook_event_name":"PermissionRequest","tool_name":"Bash","tool_input":{"command":"mkdir spike-dir"},"permission_suggestions":[{"type":"addRules","rules":[{"toolName":"Bash","ruleContent":"mkdir spike-dir"}],"behavior":"allow","destination":"localSettings"}]}"#;

    fn req(session: &str, agent: Option<&str>) -> Ask {
        let mut v: Value = serde_json::from_str(BASH).unwrap();
        v["session_id"] = json!(session);
        if let Some(a) = agent {
            v["agent_id"] = json!(a);
        }
        parse(&v.to_string(), 0).unwrap()
    }

    fn ev(name: &str, session: &str, agent: Option<&str>) -> Value {
        let mut v = json!({"hook_event_name": name, "session_id": session});
        if let Some(a) = agent {
            v["agent_id"] = json!(a);
        }
        v
    }

    fn decision_of(choice: Choice, lang: Lang) -> Value {
        let v: Value = serde_json::from_str(&decision(choice, &parse(BASH, 0).unwrap(), lang)).unwrap();
        assert_eq!(v["hookSpecificOutput"]["hookEventName"], "PermissionRequest");
        v["hookSpecificOutput"]["decision"].clone()
    }

    #[test]
    fn parse_bash() {
        let a = parse(BASH, 5).unwrap();
        assert_eq!((a.tool.as_str(), a.detail.as_str(), a.always, a.created), ("Bash", "mkdir spike-dir", true, 5));
        assert_eq!(a.session, "s");
        assert_eq!(a.agent, None);
    }

    #[test]
    fn parse_edit_shows_file_name() {
        let a = parse(r#"{"session_id":"s","tool_name":"Edit","tool_input":{"file_path":"C:\\p\\app.tsx"}}"#, 0).unwrap();
        assert_eq!(a.detail, "app.tsx");
    }

    #[test]
    fn parse_skips_question_tools_and_garbage() {
        assert!(parse(r#"{"session_id":"s","tool_name":"AskUserQuestion","tool_input":{}}"#, 0).is_none());
        assert!(parse(r#"{"session_id":"s","tool_name":"ExitPlanMode","tool_input":{}}"#, 0).is_none());
        assert!(parse("nope", 0).is_none());
        assert!(parse(r#"{"tool_name":"Bash"}"#, 0).is_none());
    }

    #[test]
    fn parse_without_suggestions_has_no_always() {
        assert!(!parse(r#"{"session_id":"s","tool_name":"Bash","tool_input":{"command":"x"}}"#, 0).unwrap().always);
        assert!(!parse(r#"{"session_id":"s","tool_name":"Bash","tool_input":{"command":"x"},"permission_suggestions":[]}"#, 0).unwrap().always);
    }

    #[test]
    fn allow_json() {
        assert_eq!(decision_of(Choice::Allow, Lang::En), json!({"behavior": "allow"}));
    }

    #[test]
    fn always_json_carries_suggestions() {
        let d = decision_of(Choice::Always, Lang::En);
        let sent: Value = serde_json::from_str(BASH).unwrap();
        assert_eq!(d["behavior"], "allow");
        assert_eq!(d["updatedPermissions"], sent["permission_suggestions"]);
    }

    #[test]
    fn deny_json() {
        assert_eq!(decision_of(Choice::Deny, Lang::En), json!({"behavior": "deny", "message": "Denied in shura", "interrupt": true}));
        assert_eq!(decision_of(Choice::Deny, Lang::Ru)["message"], "Отклонено в shura");
    }

    #[test]
    fn add_assigns_ids_and_replaces_same_agent() {
        let mut p = Pending::default();
        assert_eq!(p.add(req("s", None), "r1"), (1, vec![]));
        assert_eq!(p.add(req("s", None), "r2"), (2, vec!["r1"]));
        assert_eq!(p.list().iter().map(|a| a.id).collect::<Vec<_>>(), vec![2]);
    }

    #[test]
    fn take_twice_returns_none() {
        let mut p = Pending::default();
        p.add(req("s", None), "r1");
        assert_eq!(p.take(1).map(|(a, r)| (a.id, r)), Some((1, "r1")));
        assert!(p.take(1).is_none());
        assert!(p.take(99).is_none());
    }

    #[test]
    fn closing_events_close_same_agent() {
        let mut p = Pending::default();
        p.add(req("s", None), "r1");
        assert_eq!(p.close_for(&ev("Notification", "s", None)), Vec::<&str>::new());
        assert_eq!(p.close_for(&ev("PostToolUse", "s", None)), vec!["r1"]);
        assert!(p.list().is_empty());
    }

    #[test]
    fn subagent_event_keeps_main_ask() {
        let mut p = Pending::default();
        p.add(req("s", None), "main");
        assert_eq!(p.close_for(&ev("PreToolUse", "s", Some("a1"))), Vec::<&str>::new());
        assert_eq!(p.list().len(), 1);
        p.add(req("s", Some("a1")), "sub");
        assert_eq!(p.close_for(&ev("PostToolUse", "s", Some("a1"))), vec!["sub"]);
        assert_eq!(p.list().len(), 1);
    }

    #[test]
    fn session_end_closes_subagent_asks_too() {
        let mut p = Pending::default();
        p.add(req("s", Some("a1")), "sub");
        p.add(req("t", None), "other");
        assert_eq!(p.close_for(&ev("SessionEnd", "s", None)), vec!["sub"]);
        assert_eq!(p.list().len(), 1);
    }

    #[test]
    fn other_session_event_keeps_ask() {
        let mut p = Pending::default();
        p.add(req("s", None), "r1");
        assert_eq!(p.close_for(&ev("Stop", "t", None)), Vec::<&str>::new());
        assert!(p.has_session("s"));
        assert!(!p.has_session("t"));
    }

    #[test]
    fn prune_drops_asks_older_than_600s() {
        let mut p = Pending::default();
        p.add(req("s", None), "r1");
        assert_eq!(p.prune(599), Vec::<&str>::new());
        assert_eq!(p.prune(600), vec!["r1"]);
    }

    #[test]
    fn drain_returns_all() {
        let mut p = Pending::default();
        p.add(req("s", None), "r1");
        p.add(req("t", None), "r2");
        assert_eq!(p.drain(), vec!["r1", "r2"]);
        assert!(p.list().is_empty());
    }
}
