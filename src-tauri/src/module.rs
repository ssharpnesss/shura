//! External modules: a local program POSTs a card, shura draws it and queues button clicks.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Card {
    pub title: String,
    pub icon: Option<String>,
    pub pill: Option<String>,
    pub value: Option<String>,
    pub sub: Option<String>,
    pub progress: Option<f64>,
    pub rows: Vec<(String, String)>,
    pub buttons: Vec<Button>,
    pub peek: bool,
    pub ttl: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Button {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Click {
    pub button: String,
    pub at: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct View {
    pub id: String,
    pub card: Option<Card>,
    pub at: i64,
    pub pressed: Vec<String>,
}

pub fn valid_id(s: &str) -> bool {
    (1..=32).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn fits(name: &str, v: &str, max: usize) -> Result<(), String> {
    match v.chars().count() {
        n if n > max => Err(format!("{name}: at most {max} characters")),
        _ => Ok(()),
    }
}

fn fits_opt(name: &str, v: &Option<String>, max: usize) -> Result<(), String> {
    v.as_deref().map_or(Ok(()), |v| fits(name, v, max))
}

/// Reads and checks a card. Unknown fields are ignored so newer modules work with older shura.
pub fn parse(body: &str) -> Result<Card, String> {
    let c: Card = serde_json::from_str(body).map_err(|e| format!("bad JSON: {e}"))?;
    if c.title.is_empty() {
        return Err("title is required".into());
    }
    fits("title", &c.title, 40)?;
    fits_opt("icon", &c.icon, 4)?;
    fits_opt("pill", &c.pill, 40)?;
    fits_opt("value", &c.value, 40)?;
    fits_opt("sub", &c.sub, 80)?;
    if c.progress.is_some_and(|p| !(0.0..=1.0).contains(&p)) {
        return Err("progress: 0 to 1".into());
    }
    if c.rows.len() > 8 {
        return Err("rows: at most 8".into());
    }
    for (k, v) in &c.rows {
        fits("rows", k, 40)?;
        fits("rows", v, 40)?;
    }
    if c.buttons.len() > 4 {
        return Err("buttons: at most 4".into());
    }
    for b in &c.buttons {
        if !valid_id(&b.id) {
            return Err("button id: a-z, 0-9 and -, up to 32".into());
        }
        if b.label.is_empty() {
            return Err("button label is required".into());
        }
        fits("button label", &b.label, 20)?;
    }
    if c.ttl.is_some_and(|t| t < 10) {
        return Err("ttl: at least 10 seconds".into());
    }
    Ok(c)
}

const MAX_CLICKS: usize = 16;
const PEEK_GAP: i64 = 30;

#[derive(Default)]
struct Entry {
    card: Option<Card>,
    at: i64,
    clicks: VecDeque<Click>,
    pressed: Vec<String>,
    last_peek: Option<i64>,
}

/// Cards and click queues of modules heard from since start. Memory only.
#[derive(Default)]
pub struct Mods {
    all: HashMap<String, Entry>,
}

impl Mods {
    /// Replaces the card. True when it asks to peek and the last peek was long enough ago.
    pub fn set(&mut self, id: &str, card: Card, now: i64) -> bool {
        let e = self.all.entry(id.to_string()).or_default();
        let peek = card.peek && e.last_peek.is_none_or(|t| now - t >= PEEK_GAP);
        if peek {
            e.last_peek = Some(now);
        }
        e.card = Some(card);
        e.at = now;
        e.pressed.clear();
        peek
    }

    pub fn take_clicks(&mut self, id: &str) -> Vec<Click> {
        self.all.get_mut(id).map(|e| e.clicks.drain(..).collect()).unwrap_or_default()
    }

    /// Queues a click on a button the current card has.
    pub fn click(&mut self, id: &str, button: &str, now: i64) -> bool {
        let Some(e) = self.all.get_mut(id) else { return false };
        if !e.card.as_ref().is_some_and(|c| c.buttons.iter().any(|b| b.id == button)) {
            return false;
        }
        if e.clicks.len() == MAX_CLICKS {
            e.clicks.pop_front();
        }
        e.clicks.push_back(Click { button: button.into(), at: now });
        if !e.pressed.iter().any(|p| p == button) {
            e.pressed.push(button.into());
        }
        true
    }

    pub fn hide(&mut self, id: &str) {
        if let Some(e) = self.all.get_mut(id) {
            e.card = None;
        }
    }

    pub fn forget(&mut self, id: &str) {
        self.all.remove(id);
    }

    pub fn views(&self) -> Vec<View> {
        let mut v: Vec<View> = self
            .all
            .iter()
            .map(|(id, e)| View { id: id.clone(), card: e.card.clone(), at: e.at, pressed: e.pressed.clone() })
            .collect();
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(buttons: &[&str], peek: bool) -> Card {
        Card {
            title: "T".into(),
            buttons: buttons.iter().map(|b| Button { id: b.to_string(), label: b.to_string() }).collect(),
            peek,
            ..Card::default()
        }
    }

    #[test]
    fn parse_minimal_and_full() {
        assert_eq!(parse(r#"{"title":"T"}"#).unwrap().title, "T");
        let c = parse(
            r#"{"title":"Биржа","icon":"₿","pill":"97 000","value":"$97 012","sub":"+2.1%","progress":0.62,
                "rows":[["ETH","$3 400"],["SOL","$210"]],"buttons":[{"id":"off","label":"Выкл"}],"peek":true,"ttl":60}"#,
        )
        .unwrap();
        assert_eq!(c.icon.as_deref(), Some("₿"));
        assert_eq!(c.progress, Some(0.62));
        assert_eq!(c.rows[1], ("SOL".into(), "$210".into()));
        assert_eq!(c.buttons[0].id, "off");
        assert!(c.peek);
        assert_eq!(c.ttl, Some(60));
    }

    #[test]
    fn parse_ignores_unknown_fields() {
        assert!(parse(r#"{"title":"T","color":"red"}"#).is_ok());
    }

    #[test]
    fn parse_rejects_bad_input() {
        let long = "x".repeat(41);
        let rows9 = format!("[{}]", vec![r#"["a","b"]"#; 9].join(","));
        let btn5 = format!("[{}]", vec![r#"{"id":"a","label":"A"}"#; 5].join(","));
        for body in [
            "{}".to_string(),
            r#"{"title":""}"#.to_string(),
            format!(r#"{{"title":"{long}"}}"#),
            format!(r#"{{"title":"T","rows":{rows9}}}"#),
            format!(r#"{{"title":"T","buttons":{btn5}}}"#),
            r#"{"title":"T","buttons":[{"id":"A B","label":"x"}]}"#.to_string(),
            r#"{"title":"T","progress":1.5}"#.to_string(),
            r#"{"title":"T","ttl":5}"#.to_string(),
            "not json".to_string(),
        ] {
            assert!(parse(&body).is_err(), "{body}");
        }
    }

    #[test]
    fn id_rule() {
        assert!(valid_id("btc") && valid_id("a-1"));
        for bad in ["", "BTC", "a_b", &"a".repeat(33)] {
            assert!(!valid_id(bad), "{bad}");
        }
    }

    #[test]
    fn clicks_drain_in_order() {
        let mut m = Mods::default();
        m.set("x", card(&["a", "b"], false), 0);
        assert!(m.click("x", "a", 1) && m.click("x", "b", 2));
        let got: Vec<String> = m.take_clicks("x").into_iter().map(|c| c.button).collect();
        assert_eq!(got, ["a", "b"]);
        assert!(m.take_clicks("x").is_empty());
    }

    #[test]
    fn click_queue_keeps_last_16() {
        let mut m = Mods::default();
        m.set("x", card(&["a"], false), 0);
        for t in 1..=20 {
            m.click("x", "a", t);
        }
        let got = m.take_clicks("x");
        assert_eq!(got.len(), 16);
        assert_eq!(got[0].at, 5);
    }

    #[test]
    fn click_on_unknown_button_is_ignored() {
        let mut m = Mods::default();
        m.set("x", card(&["a"], false), 0);
        assert!(!m.click("x", "zzz", 1));
        assert!(!m.click("nope", "a", 1));
        assert!(m.take_clicks("x").is_empty());
    }

    #[test]
    fn set_clears_pressed() {
        let mut m = Mods::default();
        m.set("x", card(&["a"], false), 0);
        m.click("x", "a", 1);
        assert_eq!(m.views()[0].pressed, ["a"]);
        m.set("x", card(&["a"], false), 2);
        assert!(m.views()[0].pressed.is_empty());
    }

    #[test]
    fn peek_at_most_every_30s() {
        let mut m = Mods::default();
        assert!(m.set("x", card(&[], true), 0));
        assert!(!m.set("x", card(&[], true), 10));
        assert!(m.set("x", card(&[], true), 30));
        assert!(!m.set("x", card(&[], false), 100));
    }

    #[test]
    fn hide_drops_card_keeps_module() {
        let mut m = Mods::default();
        m.set("x", card(&[], false), 0);
        m.hide("x");
        assert_eq!(m.views().len(), 1);
        assert!(m.views()[0].card.is_none());
        m.forget("x");
        assert!(m.views().is_empty());
    }
}
