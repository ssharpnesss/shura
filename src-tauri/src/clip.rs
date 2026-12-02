use std::time::Duration;

pub const KEEP: usize = 10;
const MAX_LEN: usize = 20_000;

pub fn push(list: &mut Vec<String>, text: String) -> bool {
    if text.trim().is_empty() || text.chars().count() > MAX_LEN {
        return false;
    }
    if list.first() == Some(&text) {
        return false;
    }
    list.retain(|x| x != &text);
    list.insert(0, text);
    list.truncate(KEEP);
    true
}

fn private() -> bool {
    use clipboard_win::{is_format_avail, register_format};
    ["ExcludeClipboardContentFromMonitorProcessing", "Clipboard Viewer Ignore", "CanIncludeInClipboardHistory"]
        .iter()
        .filter_map(|n| register_format(n))
        .any(|f| is_format_avail(f.get()))
}

fn read() -> Option<String> {
    let _c = clipboard_win::Clipboard::new_attempts(5).ok()?;
    if private() {
        return None;
    }
    clipboard_win::get::<String, _>(clipboard_win::Unicode).ok()
}

pub fn copy(text: &str) -> Result<(), String> {
    clipboard_win::set_clipboard_string(text).map_err(|e| e.to_string())
}

pub fn spawn(on_change: impl Fn(String) + Send + 'static) {
    std::thread::spawn(move || {
        let mut seq = clipboard_win::seq_num();
        loop {
            std::thread::sleep(Duration::from_millis(500));
            let now = clipboard_win::seq_num();
            if now == seq {
                continue;
            }
            seq = now;
            if let Some(t) = read() {
                on_change(t);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newest_first_without_duplicates() {
        let mut l = vec![];
        assert!(push(&mut l, "a".into()));
        assert!(push(&mut l, "b".into()));
        assert!(push(&mut l, "a".into()));
        assert_eq!(l, vec!["a", "b"]);
        assert!(!push(&mut l, "a".into()));
    }

    #[test]
    fn skips_blank_and_caps_size() {
        let mut l = vec![];
        assert!(!push(&mut l, "  \n".into()));
        for i in 0..15 {
            push(&mut l, i.to_string());
        }
        assert_eq!(l.len(), KEEP);
        assert_eq!(l[0], "14");
    }
}
