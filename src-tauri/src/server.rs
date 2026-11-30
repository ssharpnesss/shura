use std::sync::mpsc::Sender;

#[derive(Debug, Clone, PartialEq)]
pub enum ClaudeMsg {
    Statusline(String),
    Hook(String),
}

pub const MAX_BODY: usize = 256 * 1024;

/// Bind `127.0.0.1:port` (0 = random) and serve in a background thread. Returns the bound port.
pub fn spawn(_port: u16, _tx: Sender<ClaudeMsg>) -> std::io::Result<u16> {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn post_hook_reaches_channel() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        let r = ureq::post(&format!("http://127.0.0.1:{port}/hook")).send_string("{\"a\":1}").unwrap();
        assert_eq!(r.status(), 204);
        assert_eq!(rx.recv_timeout(Duration::from_secs(1)).unwrap(), ClaudeMsg::Hook("{\"a\":1}".into()));
    }

    #[test]
    fn post_statusline_reaches_channel() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        ureq::post(&format!("http://127.0.0.1:{port}/statusline")).send_string("{}").unwrap();
        assert_eq!(rx.recv_timeout(Duration::from_secs(1)).unwrap(), ClaudeMsg::Statusline("{}".into()));
    }

    #[test]
    fn get_root_is_404() {
        let (tx, _rx) = channel();
        let port = spawn(0, tx).unwrap();
        match ureq::get(&format!("http://127.0.0.1:{port}/")).call() {
            Err(ureq::Error::Status(code, _)) => assert_eq!(code, 404),
            other => panic!("expected 404, got {other:?}"),
        }
    }
}
