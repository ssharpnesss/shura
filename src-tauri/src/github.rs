use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Calendar {
    pub total: u32,
    /// Columns of 7 days, oldest first; each value is a level 0..=4.
    pub weeks: Vec<Vec<u8>>,
    pub current_streak: u32,
    pub longest_streak: u32,
}

pub const GH_MISSING: &str = "gh не найден или не залогинен";

/// Days are `(YYYY-MM-DD, count)` sorted oldest first. Returns `(current, longest)`.
pub fn streaks(_days: &[(String, u32)], _today: &str) -> (u32, u32) {
    unimplemented!()
}

pub fn parse(_json: &str, _today: &str) -> Option<Calendar> {
    unimplemented!()
}

/// `token` returns a GitHub token or None when `gh` is missing / logged out.
pub fn fetch_with(
    _token: impl Fn() -> Option<String>,
    _login: Option<&str>,
    _today: &str,
) -> Result<Calendar, String> {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weather::Polled;

    fn days(v: &[(&str, u32)]) -> Vec<(String, u32)> {
        v.iter().map(|(d, c)| (d.to_string(), *c)).collect()
    }

    #[test]
    fn streak_counts_from_yesterday_when_today_zero() {
        let d = days(&[("2026-11-27", 0), ("2026-11-28", 2), ("2026-11-29", 1), ("2026-11-30", 0)]);
        assert_eq!(streaks(&d, "2026-11-30").0, 2);
    }

    #[test]
    fn streak_includes_today() {
        let d = days(&[("2026-11-28", 0), ("2026-11-29", 1), ("2026-11-30", 3)]);
        assert_eq!(streaks(&d, "2026-11-30").0, 2);
    }

    #[test]
    fn streak_zero_when_yesterday_and_today_empty() {
        let d = days(&[("2026-11-28", 5), ("2026-11-29", 0), ("2026-11-30", 0)]);
        assert_eq!(streaks(&d, "2026-11-30").0, 0);
    }

    #[test]
    fn longest_streak() {
        let d = days(&[("a", 1), ("b", 1), ("c", 1), ("d", 0), ("e", 1), ("f", 1)]);
        assert_eq!(streaks(&d, "f").1, 3);
    }

    #[test]
    fn parse_levels() {
        let j = r#"{"data":{"user":{"contributionsCollection":{"contributionCalendar":{"totalContributions":7,"weeks":[
            {"contributionDays":[{"date":"2026-11-28","contributionCount":0,"contributionLevel":"NONE"},{"date":"2026-11-29","contributionCount":3,"contributionLevel":"SECOND_QUARTILE"}]},
            {"contributionDays":[{"date":"2026-11-30","contributionCount":4,"contributionLevel":"FOURTH_QUARTILE"}]}
        ]}}}}}"#;
        let c = parse(j, "2026-11-30").unwrap();
        assert_eq!(c.total, 7);
        assert_eq!(c.weeks, vec![vec![0, 2], vec![4]]);
        assert_eq!(c.current_streak, 2);
        assert_eq!(c.longest_streak, 2);
    }

    #[test]
    fn parse_viewer_shape() {
        let j = r#"{"data":{"viewer":{"contributionsCollection":{"contributionCalendar":{"totalContributions":1,"weeks":[{"contributionDays":[{"date":"2026-11-30","contributionCount":1,"contributionLevel":"FIRST_QUARTILE"}]}]}}}}}"#;
        assert_eq!(parse(j, "2026-11-30").unwrap().weeks, vec![vec![1]]);
    }

    #[test]
    fn gh_missing_gives_error_text() {
        assert_eq!(fetch_with(|| None, None, "2026-11-30"), Err(GH_MISSING.to_string()));
    }

    #[test]
    fn github_error_keeps_last_value() {
        let c = Calendar { total: 1, weeks: vec![], current_streak: 0, longest_streak: 0 };
        let mut p = Polled::default();
        p.update(Ok(c.clone()));
        p.update(Err(GH_MISSING.to_string()));
        assert_eq!(p.value, Some(c));
        assert!(p.error.is_some());
    }
}
