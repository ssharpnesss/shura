use crate::i18n::{lang, tr, Lang};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MaxMode {
    Normal,
    Thin,
    Hide,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub city: String,
    pub github_login: Option<String>,
    pub port: u16,
    pub limit_threshold: f64,
    pub peek_seconds: u64,
    pub show_over: Vec<String>,
    pub hide_in_fullscreen: bool,
    pub left: Vec<String>,
    pub right: Vec<String>,
    pub cards: Vec<String>,
    pub maximized_mode: MaxMode,
    pub maximized_apps: Vec<String>,
    pub lang: String,
    pub translator: bool,
    pub monitor_off: bool,
    pub shelf_actions: bool,
    pub permission_buttons: bool,
    pub clock: Clock,
    pub modules: Vec<ModuleEntry>,
    pub place: Option<Place>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClockStyle {
    Plain,
    Flip,
    Led,
    Seg,
}

/// How the clock looks in its pod and card.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Clock {
    pub style: ClockStyle,
    /// `#rrggbb`
    pub color: String,
    pub h12: bool,
}

impl Default for Clock {
    fn default() -> Self {
        Self { style: ClockStyle::Plain, color: "#ffffff".into(), h12: false }
    }
}

/// Coordinates of `city`, remembered so weather does not need the geocoder every time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    pub city: String,
    pub lat: f64,
    pub lon: f64,
}

pub const WIDGETS: [&str; 13] = [
    "sessions", "limits", "music", "github", "weather", "clock", "volume", "mic", "shelf", "clipboard", "timer", "system",
    "network",
];
pub const PER_SIDE: usize = 3;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleEntry {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub forgotten: bool,
    /// Never opens the capsule, even when the card asks to peek.
    #[serde(default)]
    pub quiet: bool,
}

#[derive(Debug, PartialEq)]
pub enum Reg {
    Same,
    Changed,
    Full,
}

pub const MAX_MODULES: usize = 32;

/// The module list belongs to the backend. `form.modules` is what the settings form saw;
/// a module that registered after that keeps its card on, since the form never showed it.
pub fn keep_modules(form: &mut Config, cur: &Config) {
    for m in cur.modules.iter().filter(|m| !m.forgotten) {
        let card = format!("mod:{}", m.id);
        let unseen = !form.modules.iter().any(|f| f.id == m.id && !f.forgotten);
        if unseen && cur.cards.contains(&card) && !form.cards.contains(&card) {
            form.cards.push(card);
        }
    }
    form.modules = cur.modules.clone();
}

impl Default for Config {
    fn default() -> Self {
        Self {
            city: "Moscow".into(),
            github_login: None,
            port: 47821,
            limit_threshold: 80.0,
            peek_seconds: 4,
            show_over: ["Code.exe", "Cursor.exe", "WindowsTerminal.exe"].map(String::from).to_vec(),
            hide_in_fullscreen: true,
            left: vec!["volume".into()],
            right: vec!["system".into()],
            cards: WIDGETS.map(String::from).to_vec(),
            maximized_mode: MaxMode::Thin,
            maximized_apps: ["chrome.exe", "msedge.exe", "firefox.exe", "browser.exe", "opera.exe"].map(String::from).to_vec(),
            lang: "auto".into(),
            translator: true,
            monitor_off: true,
            shelf_actions: true,
            permission_buttons: true,
            clock: Clock::default(),
            modules: Vec::new(),
            place: None,
        }
    }
}

pub fn dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("shura")
}

pub fn default_path() -> PathBuf {
    dir().join("config.json")
}

pub fn load_or_create(path: &Path) -> Config {
    match std::fs::read_to_string(path) {
        Ok(text) => {
            let mut c: Config = serde_json::from_str(&text).unwrap_or_default();
            c.clean();
            c
        }
        Err(_) => {
            let c = Config::default();
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(path, serde_json::to_string_pretty(&c).unwrap());
            c
        }
    }
}

impl Config {
    /// Remembers a module on its first POST and turns its card on; a forgotten one comes back off.
    pub fn register(&mut self, id: &str, title: &str) -> Reg {
        if let Some(m) = self.modules.iter_mut().find(|m| m.id == id) {
            if !m.forgotten && m.title == title {
                return Reg::Same;
            }
            m.forgotten = false;
            m.title = title.into();
            return Reg::Changed;
        }
        if self.modules.len() >= MAX_MODULES {
            return Reg::Full;
        }
        self.modules.push(ModuleEntry { id: id.into(), title: title.into(), forgotten: false, quiet: false });
        self.cards.push(format!("mod:{id}"));
        Reg::Changed
    }

    pub fn forget(&mut self, id: &str) -> bool {
        let Some(m) = self.modules.iter_mut().find(|m| m.id == id) else { return false };
        m.forgotten = true;
        let card = format!("mod:{id}");
        for list in [&mut self.left, &mut self.right, &mut self.cards] {
            list.retain(|w| *w != card);
        }
        true
    }

    pub fn set_quiet(&mut self, id: &str, quiet: bool) -> bool {
        let Some(m) = self.modules.iter_mut().find(|m| m.id == id) else { return false };
        m.quiet = quiet;
        true
    }

    /// The module may open the capsule.
    pub fn peeks(&self, id: &str) -> bool {
        self.modules.iter().any(|m| m.id == id && !m.quiet)
    }

    /// The card is on in the main capsule or in a side pod.
    pub fn shows(&self, card: &str) -> bool {
        [&self.left, &self.right, &self.cards].iter().any(|l| l.iter().any(|w| w == card))
    }

    fn known(&self, w: &str) -> bool {
        WIDGETS.contains(&w)
            || w.strip_prefix("mod:").is_some_and(|id| self.modules.iter().any(|m| m.id == id && !m.forgotten))
    }

    pub fn coords(&self) -> Option<(f64, f64)> {
        self.place.as_ref().filter(|p| p.city == self.city.trim()).map(|p| (p.lat, p.lon))
    }

    pub fn clean(&mut self) {
        let me = self.clone();
        for side in [&mut self.left, &mut self.right, &mut self.cards] {
            side.retain(|w| me.known(w));
        }
        if self.cards.is_empty() {
            self.cards = WIDGETS.map(String::from).to_vec();
        }
        if !["auto", "ru", "en"].contains(&self.lang.as_str()) {
            self.lang = "auto".into();
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.city.trim().is_empty() {
            return Err(tr("Укажи город", "Enter a city").into());
        }
        if !(1.0..=100.0).contains(&self.limit_threshold) {
            return Err(tr("Порог лимита: от 1 до 100 %", "Limit warning: 1 to 100 %").into());
        }
        if !(1..=60).contains(&self.peek_seconds) {
            return Err(tr("Показ уведомления: от 1 до 60 секунд", "Notification time: 1 to 60 seconds").into());
        }
        if self.port < 1024 {
            return Err(tr("Порт: от 1024 до 65535", "Port: 1024 to 65535").into());
        }
        for side in [&self.left, &self.right] {
            if side.len() > PER_SIDE {
                return Err(match lang() {
                    Lang::Ru => format!("С каждой стороны не больше {PER_SIDE} капсул"),
                    Lang::En => format!("At most {PER_SIDE} capsules per side"),
                });
            }
        }
        let hex = self.clock.color.strip_prefix('#').filter(|h| h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()));
        if hex.is_none() {
            return Err(tr("Цвет часов: #rrggbb", "Clock color: #rrggbb").into());
        }
        if self.cards.is_empty() {
            return Err(tr("Оставь хотя бы одну карточку", "Keep at least one card").into());
        }
        for list in [&self.left, &self.right, &self.cards] {
            if let Some(w) = list.iter().find(|w| !self.known(w)) {
                return Err(format!("{}: {w}", tr("Неизвестный виджет", "Unknown widget")));
            }
        }
        Ok(())
    }
}

pub fn save(path: &Path, c: &Config) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, serde_json::to_string_pretty(c).unwrap()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_then_load_roundtrip() {
        let p = tmp("save");
        let c = Config { city: "Казань".into(), github_login: Some("octocat".into()), ..Config::default() };
        save(&p, &c).unwrap();
        assert_eq!(load_or_create(&p), c);
    }

    #[test]
    fn validate_ranges() {
        assert!(Config::default().validate().is_ok());
        assert!(Config { right: vec!["clock".into()], ..Config::default() }.validate().is_ok());
        let bad = |f: fn(&mut Config)| {
            let mut c = Config::default();
            f(&mut c);
            c.validate().is_err()
        };
        assert!(bad(|c| c.city = "  ".into()));
        assert!(bad(|c| c.limit_threshold = 0.0));
        assert!(bad(|c| c.limit_threshold = 101.0));
        assert!(bad(|c| c.peek_seconds = 0));
        assert!(bad(|c| c.peek_seconds = 61));
        assert!(bad(|c| c.port = 80));
        assert!(bad(|c| c.left = vec!["nope".into()]));
        assert!(bad(|c| c.right = vec!["timer".into(); 4]));
        assert!(bad(|c| c.cards = vec![]));
        assert!(bad(|c| c.cards = vec!["nope".into()]));
        assert_eq!(Config::default().cards.len(), WIDGETS.len());
    }

    fn tmp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("shura-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("config.json")
    }

    #[test]
    fn missing_file_creates_defaults() {
        let p = tmp("missing");
        let c = load_or_create(&p);
        assert_eq!(c, Config::default());
        assert_eq!(c.port, 47821);
        assert_eq!(c.limit_threshold, 80.0);
        assert_eq!(c.peek_seconds, 4);
        assert!(c.show_over.contains(&"Code.exe".to_string()));
        assert!(c.hide_in_fullscreen);
        assert!(p.exists());
    }

    #[test]
    fn old_config_keeps_hiding_on() {
        let p = tmp("old");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, r#"{"city":"Kazan","show_over":[]}"#).unwrap();
        assert!(load_or_create(&p).hide_in_fullscreen);
    }

    #[test]
    fn maximized_mode_defaults_to_thin() {
        assert_eq!(Config::default().maximized_mode, MaxMode::Thin);
        assert!(Config::default().maximized_apps.contains(&"chrome.exe".to_string()));
        let p = tmp("maxmode");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, r#"{"city":"Kazan","maximized_mode":"hide"}"#).unwrap();
        assert_eq!(load_or_create(&p).maximized_mode, MaxMode::Hide);
    }

    #[test]
    fn old_config_drops_notify() {
        let p = tmp("notify");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, r#"{"city":"Kazan","left":["notify","volume"],"cards":["notify","music"],"notify_apps":["telegram"]}"#).unwrap();
        let c = load_or_create(&p);
        assert_eq!(c.left, vec!["volume".to_string()]);
        assert_eq!(c.cards, vec!["music".to_string()]);
        std::fs::write(&p, r#"{"city":"Kazan","cards":["notify"]}"#).unwrap();
        assert_eq!(load_or_create(&p).cards.len(), WIDGETS.len());
        assert!(c.validate().is_ok());
    }

    #[test]
    fn partial_json_fills_defaults() {
        let p = tmp("partial");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, r#"{"city":"Kazan"}"#).unwrap();
        let c = load_or_create(&p);
        assert_eq!(c.city, "Kazan");
        assert_eq!(c.port, 47821);
    }

    #[test]
    fn broken_json_returns_defaults_without_overwrite() {
        let p = tmp("broken");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "{oops").unwrap();
        let c = load_or_create(&p);
        assert_eq!(c, Config::default());
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "{oops");
    }

    #[test]
    fn old_config_gets_new_defaults() {
        let c: Config = serde_json::from_str(r#"{"city":"Moscow"}"#).unwrap();
        assert!(c.translator && c.monitor_off && c.shelf_actions);
        assert_eq!(c.lang, "auto");
    }

    #[test]
    fn permission_buttons_default_on() {
        assert!(Config::default().permission_buttons);
        let old: Config = serde_json::from_str(r#"{"city":"Magas"}"#).unwrap();
        assert!(old.permission_buttons);
    }

    #[test]
    fn clock_defaults_and_json() {
        let old: Config = serde_json::from_str(r#"{"city":"Magas"}"#).unwrap();
        assert_eq!(old.clock, Clock { style: ClockStyle::Plain, color: "#ffffff".into(), h12: false });
        let c: Config = serde_json::from_str(r##"{"clock":{"style":"led","color":"#ff3b30","h12":true}}"##).unwrap();
        assert_eq!(c.clock, Clock { style: ClockStyle::Led, color: "#ff3b30".into(), h12: true });
        assert_eq!(serde_json::to_value(&c.clock).unwrap()["style"], "led");
    }

    #[test]
    fn clock_color_must_be_hex() {
        let with = |color: &str| Config { clock: Clock { color: color.into(), ..Clock::default() }, ..Config::default() };
        assert!(with("#A1b2C3").validate().is_ok());
        for bad in ["", "red", "#fff", "#12345g", "ff3b30", "#ff3b301"] {
            assert!(with(bad).validate().is_err(), "{bad}");
        }
    }

    #[test]
    fn coords_only_for_current_city() {
        let place = Some(Place { city: "Magas".into(), lat: 43.2, lon: 44.7 });
        let c = Config { city: "Magas".into(), place: place.clone(), ..Config::default() };
        assert_eq!(c.coords(), Some((43.2, 44.7)));
        assert_eq!(Config { city: "Kazan".into(), place, ..Config::default() }.coords(), None);
        assert_eq!(Config::default().coords(), None);
    }

    #[test]
    fn place_survives_save_and_old_config_has_none() {
        let p = tmp("place");
        let c = Config { city: "Magas".into(), place: Some(Place { city: "Magas".into(), lat: 43.2, lon: 44.7 }), ..Config::default() };
        save(&p, &c).unwrap();
        assert_eq!(load_or_create(&p), c);
        let old: Config = serde_json::from_str(r#"{"city":"Magas"}"#).unwrap();
        assert_eq!(old.place, None);
    }

    #[test]
    fn clean_resets_unknown_lang() {
        let mut c = Config { lang: "de".into(), ..Config::default() };
        c.clean();
        assert_eq!(c.lang, "auto");
    }
    #[test]
    fn register_adds_module_and_card() {
        let mut c = Config::default();
        assert_eq!(c.register("x", "X"), Reg::Changed);
        assert_eq!(c.modules, vec![ModuleEntry { id: "x".into(), title: "X".into(), forgotten: false, quiet: false }]);
        assert!(c.cards.contains(&"mod:x".to_string()));
        assert_eq!(c.register("x", "X"), Reg::Same);
        assert_eq!(c.register("x", "Y"), Reg::Changed);
        assert_eq!(c.modules[0].title, "Y");
        assert_eq!(c.cards.iter().filter(|w| *w == "mod:x").count(), 1);
    }

    #[test]
    fn register_limit_is_32() {
        let mut c = Config::default();
        for i in 0..32 {
            assert_eq!(c.register(&format!("m{i}"), "M"), Reg::Changed);
        }
        assert_eq!(c.register("m32", "M"), Reg::Full);
        assert_eq!(c.register("m0", "M"), Reg::Same);
    }

    #[test]
    fn forgotten_module_comes_back_disabled() {
        let mut c = Config { right: vec!["mod:x".into()], ..Config::default() };
        c.register("x", "X");
        assert!(c.shows("mod:x"));
        assert!(c.forget("x"));
        assert!(!c.shows("mod:x"));
        assert!(c.modules[0].forgotten);
        assert_eq!(c.register("x", "X"), Reg::Changed);
        assert!(!c.modules[0].forgotten);
        assert!(!c.shows("mod:x"));
        assert!(!c.forget("nope"));
    }

    #[test]
    fn validate_accepts_known_module_cards() {
        let mut c = Config::default();
        c.register("x", "X");
        assert!(Config { cards: vec!["mod:x".into()], ..c.clone() }.validate().is_ok());
        assert!(Config { left: vec!["mod:x".into()], ..c.clone() }.validate().is_ok());
        assert!(Config { cards: vec!["mod:y".into()], ..c.clone() }.validate().is_err());
        c.forget("x");
        assert!(Config { cards: vec!["mod:x".into()], ..c.clone() }.validate().is_err());
    }

    #[test]
    fn load_keeps_module_cards() {
        let p = tmp("mods");
        let mut c = Config::default();
        c.register("x", "X");
        save(&p, &c).unwrap();
        assert!(load_or_create(&p).cards.contains(&"mod:x".to_string()));
    }

    #[test]
    fn quiet_module_does_not_peek() {
        let mut c = Config::default();
        c.register("x", "X");
        assert!(c.peeks("x"));
        assert!(c.set_quiet("x", true));
        assert!(!c.peeks("x"));
        assert_eq!(c.register("x", "Y"), Reg::Changed);
        assert!(!c.peeks("x"));
        assert!(c.set_quiet("x", false));
        assert!(c.peeks("x"));
        assert!(!c.set_quiet("nope", true));
        let old: ModuleEntry = serde_json::from_str(r#"{"id":"x","title":"X"}"#).unwrap();
        assert!(!old.quiet);
    }

    #[test]
    fn old_config_without_modules_loads() {
        let c: Config = serde_json::from_str(r#"{"city":"Kazan"}"#).unwrap();
        assert!(c.modules.is_empty());
    }

    #[test]
    fn save_keeps_modules_from_backend() {
        let mut cur = Config::default();
        cur.register("x", "X");
        let mut form = Config { cards: vec!["mod:x".into()], ..Config::default() };
        keep_modules(&mut form, &cur);
        assert_eq!(form.modules, cur.modules);
        assert!(form.validate().is_ok());
    }

    #[test]
    fn save_keeps_new_module_card_switched_on() {
        let form = Config::default();
        let mut cur = form.clone();
        cur.register("x", "X");
        let mut form = Config { city: "Kazan".into(), ..form };
        keep_modules(&mut form, &cur);
        assert!(form.cards.contains(&"mod:x".to_string()));
    }

    #[test]
    fn save_respects_unchecked_known_module() {
        let mut cur = Config::default();
        cur.register("x", "X");
        let mut form = Config { modules: cur.modules.clone(), ..Config::default() };
        keep_modules(&mut form, &cur);
        assert!(!form.cards.contains(&"mod:x".to_string()));
    }
}
