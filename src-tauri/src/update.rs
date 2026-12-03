use std::time::Duration;

use serde::Serialize;

use crate::i18n::tr;

pub const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);

/// What the island shows about an available update.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct UpdateUi {
    pub version: String,
    pub busy: bool,
    pub error: Option<String>,
}

/// True the first time a version is seen in this run.
pub fn first_sight(seen: &mut Option<String>, version: &str) -> bool {
    if seen.as_deref() == Some(version) {
        return false;
    }
    *seen = Some(version.to_string());
    true
}

pub fn tray_text(version: &str) -> String {
    format!("{} {version}", tr("Обновить до", "Update to"))
}

/// Marks the update as installing; false when there is none or it is already installing.
pub fn begin(u: &mut Option<UpdateUi>) -> bool {
    match u {
        Some(x) if !x.busy => {
            x.busy = true;
            x.error = None;
            true
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_sight_once_per_version() {
        let mut seen = None;
        assert!(first_sight(&mut seen, "0.2.0"));
        assert!(!first_sight(&mut seen, "0.2.0"));
        assert!(first_sight(&mut seen, "0.3.0"));
    }

    #[test]
    fn tray_text_has_version() {
        assert!(tray_text("0.2.0").contains("0.2.0"));
    }

    #[test]
    fn begin_refuses_when_busy_or_absent() {
        let mut none = None;
        assert!(!begin(&mut none));
        let mut busy = Some(UpdateUi { version: "0.2.0".into(), busy: true, error: None });
        assert!(!begin(&mut busy));
        let mut idle = Some(UpdateUi { version: "0.2.0".into(), busy: false, error: Some("x".into()) });
        assert!(begin(&mut idle));
        assert_eq!(idle, Some(UpdateUi { version: "0.2.0".into(), busy: true, error: None }));
    }
}
