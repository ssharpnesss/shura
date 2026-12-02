use serde::Serialize;
use std::path::PathBuf;
use std::time::Duration;

pub const KEEP: usize = 10;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Note {
    pub id: i64,
    pub app: String,
    pub title: String,
    pub body: String,
    pub time: i64,
}

pub fn db_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|d| PathBuf::from(d).join(r"Microsoft\Windows\Notifications\wpndatabase.db"))
}

pub fn texts(payload: &str) -> Vec<String> {
    let mut out = vec![];
    let mut rest = payload;
    while let Some(i) = rest.find("<text") {
        rest = &rest[i + 5..];
        if !rest.starts_with(['>', ' ', '/']) {
            continue;
        }
        let Some(gt) = rest.find('>') else { break };
        if rest[..gt].ends_with('/') {
            rest = &rest[gt + 1..];
            continue;
        }
        rest = &rest[gt + 1..];
        let Some(end) = rest.find("</text>") else { break };
        let t = unescape(rest[..end].trim());
        if !t.is_empty() {
            out.push(t);
        }
        rest = &rest[end..];
    }
    out
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

pub fn filetime_to_unix(ft: i64) -> i64 {
    ft / 10_000_000 - 11_644_473_600
}

pub fn app_label(aumid: &str) -> String {
    let l = aumid.to_lowercase();
    for (k, v) in [("telegram", "Telegram"), ("discord", "Discord"), ("whatsapp", "WhatsApp"), ("slack", "Slack")] {
        if l.contains(k) {
            return v.into();
        }
    }
    let head = aumid.split('!').next().unwrap_or(aumid);
    let head = head.split('_').next().unwrap_or(head);
    head.rsplit(['.', '\\']).next().unwrap_or(head).to_string()
}

pub fn wanted(aumid: &str, apps: &[String]) -> bool {
    let l = aumid.to_lowercase();
    apps.is_empty() || apps.iter().any(|a| !a.trim().is_empty() && l.contains(&a.trim().to_lowercase()))
}

pub fn to_note(id: i64, aumid: &str, payload: &str, arrival: i64) -> Option<Note> {
    let mut t = texts(payload).into_iter();
    let title = t.next()?;
    let body = t.collect::<Vec<_>>().join("\n");
    Some(Note { id, app: app_label(aumid), title, body, time: filetime_to_unix(arrival) })
}

fn open() -> rusqlite::Result<rusqlite::Connection> {
    use rusqlite::OpenFlags;
    let p = db_path().ok_or(rusqlite::Error::InvalidPath("LOCALAPPDATA".into()))?;
    let c = rusqlite::Connection::open_with_flags(p, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    c.busy_timeout(Duration::from_millis(500))?;
    Ok(c)
}

const QUERY: &str = "SELECT n.Id, h.PrimaryId, n.Payload, n.ArrivalTime FROM Notification n \
    JOIN NotificationHandler h ON h.RecordId = n.HandlerId \
    WHERE n.Type = 'toast' AND n.Id > ?1 ORDER BY n.Id";

fn fetch(c: &rusqlite::Connection, after: i64) -> rusqlite::Result<Vec<(i64, String, String, i64)>> {
    let mut st = c.prepare_cached(QUERY)?;
    let rows = st.query_map([after], |r| {
        let payload: Vec<u8> = r.get::<_, Vec<u8>>(2).or_else(|_| r.get::<_, String>(2).map(String::into_bytes))?;
        Ok((r.get(0)?, r.get(1)?, String::from_utf8_lossy(&payload).into_owned(), r.get(3)?))
    })?;
    rows.collect()
}

pub fn spawn(apps: impl Fn() -> Vec<String> + Send + 'static, on_new: impl Fn(Vec<Note>) + Send + 'static) {
    std::thread::spawn(move || {
        let mut conn = None;
        let mut last: Option<i64> = None;
        loop {
            std::thread::sleep(Duration::from_secs(2));
            if conn.is_none() {
                conn = open().ok();
            }
            let Some(c) = conn.as_ref() else { continue };
            if last.is_none() {
                last = c.query_row("SELECT IFNULL(MAX(Id), 0) FROM Notification", [], |r| r.get(0)).ok();
                continue;
            }
            match fetch(c, last.unwrap()) {
                Ok(rows) => {
                    if let Some(r) = rows.last() {
                        last = Some(r.0);
                    }
                    let want = apps();
                    let notes: Vec<Note> = rows
                        .iter()
                        .filter(|r| wanted(&r.1, &want))
                        .filter_map(|r| to_note(r.0, &r.1, &r.2, r.3))
                        .collect();
                    if !notes.is_empty() {
                        on_new(notes);
                    }
                }
                Err(e) => {
                    eprintln!("shura: уведомления: {e}");
                    conn = None;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const TG: &str = r#"<toast launch="x"><visual><binding template="ToastGeneric"><text hint-maxLines="1">Паша &amp; Co</text><text>привет &lt;3</text><text/><image src="a"/></binding></visual></toast>"#;

    #[test]
    fn texts_from_payload() {
        assert_eq!(texts(TG), vec!["Паша & Co", "привет <3"]);
        assert!(texts("<toast><textual>no</textual></toast>").is_empty());
    }

    #[test]
    fn note_from_row() {
        let n = to_note(5, "TelegramDesktop.TelegramDesktop.Store_t4vj0pshhgkwm!Telegram.TelegramDesktop.Store", TG, 134406843918598441).unwrap();
        assert_eq!(n.app, "Telegram");
        assert_eq!(n.title, "Паша & Co");
        assert_eq!(n.body, "привет <3");
        assert_eq!(n.time, 1_796_210_791);
        assert_eq!(to_note(1, "x", "<toast/>", 0), None);
    }

    #[test]
    fn filter_by_app() {
        let apps = vec!["telegram".to_string(), "discord".to_string()];
        assert!(wanted("com.squirrel.Discord.Discord", &apps));
        assert!(!wanted("com.nvidia.nvapp", &apps));
        assert!(wanted("com.nvidia.nvapp", &[]));
    }

    #[test]
    fn labels() {
        assert_eq!(app_label("com.nvidia.nvapp"), "nvapp");
        assert_eq!(app_label("Microsoft.ScreenSketch_8wekyb3d8bbwe!App"), "ScreenSketch");
    }
}
