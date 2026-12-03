use std::time::Duration;

use serde::Serialize;

use crate::i18n::tr;

pub const CHECK_EVERY: Duration = Duration::from_secs(6 * 60 * 60);
/// At Windows logon the network is often not up yet.
pub const RETRY_AFTER_FAIL: Duration = Duration::from_secs(10 * 60);
pub const CHECK_TIMEOUT: Duration = Duration::from_secs(30);
/// Covers the whole download: reqwest counts the body too.
pub const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(10 * 60);

pub fn next_check(ok: bool) -> Duration {
    if ok {
        CHECK_EVERY
    } else {
        RETRY_AFTER_FAIL
    }
}

/// Installing or failed: the island must show the card, wherever the click came from.
pub fn needs_peek(u: &Option<UpdateUi>) -> bool {
    matches!(u, Some(x) if x.busy || x.error.is_some())
}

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
    fn failed_check_retries_soon() {
        assert_eq!(next_check(true), CHECK_EVERY);
        assert!(next_check(false) <= Duration::from_secs(15 * 60));
    }

    #[test]
    fn peek_while_installing_or_failed() {
        assert!(!needs_peek(&None));
        let idle = UpdateUi { version: "0.2.0".into(), busy: false, error: None };
        assert!(!needs_peek(&Some(idle.clone())));
        assert!(needs_peek(&Some(UpdateUi { busy: true, ..idle.clone() })));
        assert!(needs_peek(&Some(UpdateUi { error: Some("x".into()), ..idle })));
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
