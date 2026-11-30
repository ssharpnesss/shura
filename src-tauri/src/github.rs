use serde::Serialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Calendar {
    pub total: u32,
    /// Columns of 7 days, oldest first; each value is a level 0..=4.
    pub weeks: Vec<Vec<u8>>,
    pub current_streak: u32,
    pub longest_streak: u32,
    pub login: String,
    pub avatar_url: String,
}

pub const GH_MISSING: &str = "gh не найден или не залогинен";

/// Days are `(YYYY-MM-DD, count)` sorted oldest first. Returns `(current, longest)`.
pub fn streaks(days: &[(String, u32)], today: &str) -> (u32, u32) {
    let (mut longest, mut run) = (0, 0);
    for (_, c) in days {
        run = if *c > 0 { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    // Current streak ends today, or yesterday if today has nothing yet.
    let mut rev = days.iter().rev().peekable();
    if rev.peek().is_some_and(|(d, c)| d == today && *c == 0) {
        rev.next();
    }
    let current = rev.take_while(|(_, c)| *c > 0).count() as u32;
    (current, longest)
}

fn level(s: &str) -> u8 {
    match s {
        "FIRST_QUARTILE" => 1,
        "SECOND_QUARTILE" => 2,
        "THIRD_QUARTILE" => 3,
        "FOURTH_QUARTILE" => 4,
        _ => 0,
    }
}

/// Parses a GraphQL response for either `user(login:)` or `viewer`.
pub fn parse(json: &str, today: &str) -> Option<Calendar> {
    let v: Value = serde_json::from_str(json).ok()?;
    let data = &v["data"];
    let owner = if data["user"].is_object() { &data["user"] } else { &data["viewer"] };
    let cal = &owner["contributionsCollection"]["contributionCalendar"];
    let mut weeks = vec![];
    let mut days = vec![];
    for w in cal["weeks"].as_array()? {
        let mut col = vec![];
        for d in w["contributionDays"].as_array()? {
            col.push(level(d["contributionLevel"].as_str().unwrap_or("")));
            days.push((
                d["date"].as_str().unwrap_or("").to_string(),
                d["contributionCount"].as_u64().unwrap_or(0) as u32,
            ));
        }
        weeks.push(col);
    }
    let (current_streak, longest_streak) = streaks(&days, today);
    Some(Calendar {
        total: cal["totalContributions"].as_u64()? as u32,
        weeks,
        current_streak,
        longest_streak,
        login: owner["login"].as_str().unwrap_or_default().to_string(),
        avatar_url: owner["avatarUrl"].as_str().unwrap_or_default().to_string(),
    })
}

const CAL: &str = "login avatarUrl(size:64) contributionsCollection{contributionCalendar{totalContributions weeks{contributionDays{date contributionCount contributionLevel}}}}";

/// `token` returns a GitHub token or None when `gh` is missing / logged out.
pub fn fetch_with(
    token: impl Fn() -> Option<String>,
    login: Option<&str>,
    today: &str,
) -> Result<Calendar, String> {
    let token = token().ok_or_else(|| GH_MISSING.to_string())?;
    let query = match login {
        Some(l) => json!({"query": format!("query($l:String!){{user(login:$l){{{CAL}}}}}"), "variables": {"l": l}}),
        None => json!({"query": format!("query{{viewer{{{CAL}}}}}")}),
    };
    let body = ureq::post("https://api.github.com/graphql")
        .timeout(std::time::Duration::from_secs(15))
        .set("Authorization", &format!("bearer {token}"))
        .set("User-Agent", "shura")
        .send_json(query)
        .map_err(|_| crate::weather::NO_NETWORK.to_string())?
        .into_string()
        .map_err(|_| crate::weather::NO_NETWORK.to_string())?;
    parse(&body, today).ok_or_else(|| "GitHub: неожиданный ответ".to_string())
}

/// Token from the logged-in GitHub CLI. Kept in memory only.
pub fn gh_token() -> Option<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = std::process::Command::new("gh")
        .args(["auth", "token"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let t = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (out.status.success() && !t.is_empty()).then_some(t)
}

pub fn fetch(login: Option<&str>) -> Result<Calendar, String> {
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    fetch_with(gh_token, login, &today)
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
    fn parse_login_and_avatar() {
        let j = r#"{"data":{"viewer":{"login":"ssharpnesss","avatarUrl":"https://avatars.githubusercontent.com/u/1?v=4","contributionsCollection":{"contributionCalendar":{"totalContributions":0,"weeks":[]}}}}}"#;
        let c = parse(j, "2026-11-30").unwrap();
        assert_eq!(c.login, "ssharpnesss");
        assert_eq!(c.avatar_url, "https://avatars.githubusercontent.com/u/1?v=4");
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
        let c = Calendar { total: 1, weeks: vec![], current_streak: 0, longest_streak: 0, login: "x".into(), avatar_url: String::new() };
        let mut p = Polled::default();
        p.update(Ok(c.clone()));
        p.update(Err(GH_MISSING.to_string()));
        assert_eq!(p.value, Some(c));
        assert!(p.error.is_some());
    }
}
