use std::io::Read;
use std::sync::mpsc::Sender;

#[derive(Debug, Clone, PartialEq)]
pub enum ClaudeMsg {
    Statusline(String),
    Hook(String),
}

pub const MAX_BODY: usize = 256 * 1024;

/// Bind `127.0.0.1:port` (0 = random) and serve in a background thread. Returns the bound port.
pub fn spawn(port: u16, tx: Sender<ClaudeMsg>) -> std::io::Result<u16> {
    let server = tiny_http::Server::http(("127.0.0.1", port)).map_err(std::io::Error::other)?;
    let bound = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(port);
    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let kind: Option<fn(String) -> ClaudeMsg> = match (req.method(), req.url()) {
                (tiny_http::Method::Post, "/statusline") => Some(ClaudeMsg::Statusline),
                (tiny_http::Method::Post, "/hook") => Some(ClaudeMsg::Hook),
                _ => None,
            };
            let Some(kind) = kind else {
                let _ = req.respond(tiny_http::Response::empty(404));
                continue;
            };
            let mut body = String::new();
            let ok = std::io::Read::take(req.as_reader(), MAX_BODY as u64)
                .read_to_string(&mut body)
                .is_ok();
            let _ = req.respond(tiny_http::Response::empty(if ok { 204 } else { 400 }));
            if ok {
                let _ = tx.send(kind(body));
            }
        }
    });
    Ok(bound)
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
