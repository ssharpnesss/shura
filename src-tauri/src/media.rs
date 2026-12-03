use crate::i18n::tr;
use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct MediaState {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub art: Option<String>,
    pub position: f64,
    pub duration: f64,
    pub updated: i64,
    pub app: String,
}

impl MediaState {
    pub fn empty() -> Self {
        Self::default()
    }
}

pub fn track_changed(last: &(String, String), new: &MediaState) -> bool {
    !new.title.is_empty() && (last.0 != new.title || last.1 != new.artist)
}

pub fn anchor(prev: Option<bool>, playing: bool, since: i64, updated: i64, now: i64) -> (i64, i64) {
    let since = if playing && prev == Some(false) { now } else { since };
    (since, updated.max(since))
}

pub fn app_name(aumid: &str) -> String {
    let l = aumid.to_lowercase();
    if l.contains("yandex") {
        return if l.contains("music") { tr("Яндекс Музыка", "Yandex Music") } else { tr("Яндекс Браузер", "Yandex Browser") }.into();
    }
    let known = [
        ("spotify", "Spotify"),
        ("msedge", "Edge"),
        ("chrome", "Chrome"),
        ("308046b0af4a39cb", "Firefox"),
        ("firefox", "Firefox"),
        ("telegram", "Telegram"),
        ("opera", "Opera"),
    ];
    if let Some((_, name)) = known.iter().find(|(k, _)| l.contains(k)) {
        return name.to_string();
    }
    let file = aumid.rsplit(['\\', '/']).next().unwrap_or("");
    let stem = if file.to_lowercase().ends_with(".exe") { &file[..file.len() - 4] } else { file };
    let mut c = stem.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

use std::sync::mpsc::{channel, Sender};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    GlobalSystemMediaTransportControlsSessionTimelineProperties as Timeline,
};
use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};

fn read_art(r: &IRandomAccessStreamReference) -> windows::core::Result<String> {
    let stream = r.OpenReadAsync()?.join()?;
    let size = stream.Size()? as u32;
    let reader = DataReader::CreateDataReader(&stream)?;
    reader.LoadAsync(size)?.join()?;
    let mut buf = vec![0u8; size as usize];
    reader.ReadBytes(&mut buf)?;
    let mime = stream.ContentType().map(|s| s.to_string()).unwrap_or_default();
    Ok(data_url(&mime, &buf))
}

pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    use base64::Engine;
    let safe = |m: &&str| !m.is_empty() && m.chars().all(|c| c.is_ascii_alphanumeric() || "/+.-".contains(c));
    let mime = mime.split(',').next().map(str::trim).filter(safe).unwrap_or("image/png");
    format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes))
}

fn read_state(s: &Session, with_art: bool) -> windows::core::Result<MediaState> {
    let p = s.TryGetMediaPropertiesAsync()?.join()?;
    let playing = s.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing;
    let art = if with_art { p.Thumbnail().ok().and_then(|t| read_art(&t).ok()) } else { None };
    let app = s.SourceAppUserModelId().map(|a| app_name(&a.to_string())).unwrap_or_default();
    let (position, duration, updated) = s.GetTimelineProperties().and_then(|t| timeline(&t)).unwrap_or_default();
    Ok(MediaState {
        title: p.Title()?.to_string(),
        artist: p.Artist()?.to_string(),
        playing,
        art,
        position,
        duration,
        updated,
        app,
    })
}

fn timeline(t: &Timeline) -> windows::core::Result<(f64, f64, i64)> {
    let secs = |ticks: i64| ticks as f64 / 1e7;
    let start = t.StartTime()?.Duration;
    let position = secs(t.Position()?.Duration - start);
    let duration = secs(t.EndTime()?.Duration - start);
    let updated = (t.LastUpdatedTime()?.UniversalTime - 116_444_736_000_000_000) / 10_000;
    Ok((position, duration, updated))
}

fn manager() -> windows::core::Result<Manager> {
    Manager::RequestAsync()?.join()
}

pub fn spawn(on_change: impl Fn(MediaState, bool) + Send + 'static) {
    std::thread::spawn(move || {
        let Ok(mgr) = manager() else { return };
        let (tx, rx) = channel::<bool>();
        let poke = |tx: &Sender<bool>, props: bool| {
            let tx = tx.clone();
            move || {
                let _ = tx.send(props);
                Ok(())
            }
        };
        let f = poke(&tx, true);
        let _ = mgr.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| f()));
        let _ = tx.send(true);

        let mut watched: Option<Session> = None;
        let mut last = (String::new(), String::new());
        let mut last_art: Option<String> = None;
        let mut prev_playing: Option<bool> = None;
        let mut since = 0i64;
        while let Ok(props) = rx.recv() {
            let cur = mgr.GetCurrentSession().ok();
            if cur != watched {
                if let Some(s) = &cur {
                    let f = poke(&tx, true);
                    let _ = s.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| f()));
                    let f = poke(&tx, false);
                    let _ = s.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| f()));
                    let f = poke(&tx, false);
                    let _ = s.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| f()));
                }
                watched = cur.clone();
            }
            let Some(s) = &cur else {
                on_change(MediaState::empty(), false);
                continue;
            };
            let Ok(mut st) = read_state(s, false) else { continue };
            let changed = track_changed(&last, &st);
            if props || changed {
                last_art = read_state(s, true).ok().and_then(|x| x.art);
            }
            if changed {
                let tx = tx.clone();
                std::thread::spawn(move || {
                    for ms in [1500, 2500] {
                        std::thread::sleep(std::time::Duration::from_millis(ms));
                        let _ = tx.send(true);
                    }
                });
            }
            st.art = last_art.clone();
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or_default();
            (since, st.updated) = anchor(prev_playing, st.playing, since, st.updated, now);
            prev_playing = Some(st.playing);
            if !st.title.is_empty() {
                last = (st.title.clone(), st.artist.clone());
            }
            on_change(st, changed);
        }
    });
}

pub fn control(cmd: &str) {
    let Ok(s) = manager().and_then(|m| m.GetCurrentSession()) else { return };
    let r = match cmd {
        "toggle" => s.TryTogglePlayPauseAsync(),
        "next" => s.TrySkipNextAsync(),
        "prev" => s.TrySkipPreviousAsync(),
        _ => return,
    };
    if let Ok(op) = r {
        let _ = op.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(t: &str, a: &str) -> MediaState {
        MediaState { title: t.into(), artist: a.into(), ..Default::default() }
    }

    #[test]
    fn empty_is_blank() {
        let e = MediaState::empty();
        assert!(e.title.is_empty() && !e.playing && e.art.is_none());
    }

    #[test]
    fn same_track_is_not_a_change() {
        let last = ("Song".to_string(), "Band".to_string());
        assert!(!track_changed(&last, &m("Song", "Band")));
    }

    #[test]
    fn new_track_is_a_change() {
        let last = ("Song".to_string(), "Band".to_string());
        assert!(track_changed(&last, &m("Other", "Band")));
    }

    #[test]
    fn data_url_uses_first_mime() {
        assert_eq!(data_url("image/jpeg,image/jpe,image/jpg", b"hi"), "data:image/jpeg;base64,aGk=");
        assert_eq!(data_url("", b"hi"), "data:image/png;base64,aGk=");
    }

    #[test]
    fn stopping_is_not_a_change() {
        let last = ("Song".to_string(), "Band".to_string());
        assert!(!track_changed(&last, &MediaState::empty()));
    }

    #[test]
    fn app_name_known() {
        assert_eq!(app_name("Spotify.exe"), "Spotify");
        assert_eq!(app_name("Chrome"), "Chrome");
        assert_eq!(app_name("MSEdge"), "Edge");
        assert_eq!(app_name("308046B0AF4A39CB"), "Firefox");
        assert_eq!(app_name("TelegramDesktop.TelegramDesktop_t4vj0pshhgkwm!Telegram.TelegramDesktop"), "Telegram");
        assert_eq!(app_name("ru.Yandex.Music"), "Яндекс Музыка");
    }

    #[test]
    fn app_name_fallback() {
        assert_eq!(app_name("SomeApp.exe"), "SomeApp");
        assert_eq!(app_name(r"C:\Apps\Foo\foo.exe"), "Foo");
        assert_eq!(app_name(""), "");
    }

    #[test]
    fn resume_after_pause_anchors_to_resume_time() {
        let (since, updated) = anchor(Some(false), true, 0, 1_000, 600_000);
        assert_eq!((since, updated), (600_000, 600_000));
    }

    #[test]
    fn first_sight_and_fresh_snapshot_keep_updated() {
        assert_eq!(anchor(None, true, 0, 1_000, 600_000), (0, 1_000));
        assert_eq!(anchor(Some(true), true, 600_000, 700_000, 710_000), (600_000, 700_000));
        assert_eq!(anchor(Some(true), true, 600_000, 1_000, 710_000), (600_000, 600_000));
    }

    #[test]
    fn data_url_rejects_unsafe_mime() {
        assert_eq!(data_url("image/png\"onerror=x", b"hi"), "data:image/png;base64,aGk=");
        assert_eq!(data_url("image/png')", b"hi"), "data:image/png;base64,aGk=");
        assert_eq!(data_url("image/svg+xml", b"hi"), "data:image/svg+xml;base64,aGk=");
    }
}
