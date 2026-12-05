use std::io::Read;
use std::sync::mpsc::Sender;

#[derive(Debug)]
pub enum ClaudeMsg {
    Statusline(String),
    Hook(String),
    /// A `PermissionRequest`; the hook waits until `Responder::reply`.
    Permission(String, Responder),
}

/// The held HTTP request of a waiting `shura-hook`.
pub struct Responder(tiny_http::Request);

impl std::fmt::Debug for Responder {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("Responder")
    }
}

impl Responder {
    /// Empty `body` = no decision: Claude Code keeps its own dialog.
    pub fn reply(self, body: &str) {
        let _ = self.0.respond(tiny_http::Response::from_string(body));
    }
}

pub const MAX_BODY: usize = 256 * 1024;

pub fn spawn(port: u16, tx: Sender<ClaudeMsg>) -> std::io::Result<u16> {
    let server = tiny_http::Server::http(("127.0.0.1", port)).map_err(std::io::Error::other)?;
    let bound = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(port);
    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            let kind: Option<fn(String) -> ClaudeMsg> = match (req.method(), req.url()) {
                (tiny_http::Method::Post, "/statusline") => Some(ClaudeMsg::Statusline),
                (tiny_http::Method::Post, "/hook") => Some(ClaudeMsg::Hook),
                (tiny_http::Method::Post, "/permission") => None,
                _ => {
                    let _ = req.respond(tiny_http::Response::empty(404));
                    continue;
                }
            };
            let mut body = String::new();
            let ok = std::io::Read::take(req.as_reader(), MAX_BODY as u64)
                .read_to_string(&mut body)
                .is_ok();
            match kind {
                Some(kind) => {
                    let _ = req.respond(tiny_http::Response::empty(if ok { 204 } else { 400 }));
                    if ok {
                        let _ = tx.send(kind(body));
                    }
                }
                None if ok => {
                    let _ = tx.send(ClaudeMsg::Permission(body, Responder(req)));
                }
                None => {
                    let _ = req.respond(tiny_http::Response::empty(400));
                }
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
        assert!(matches!(rx.recv_timeout(Duration::from_secs(1)).unwrap(), ClaudeMsg::Hook(b) if b == "{\"a\":1}"));
    }

    #[test]
    fn post_statusline_reaches_channel() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        ureq::post(&format!("http://127.0.0.1:{port}/statusline")).send_string("{}").unwrap();
        assert!(matches!(rx.recv_timeout(Duration::from_secs(1)).unwrap(), ClaudeMsg::Statusline(b) if b == "{}"));
    }

    #[test]
    fn permission_is_held_until_reply() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        let h = std::thread::spawn(move || {
            ureq::post(&format!("http://127.0.0.1:{port}/permission")).send_string("{\"x\":1}").unwrap().into_string().unwrap()
        });
        let ClaudeMsg::Permission(body, r) = rx.recv_timeout(Duration::from_secs(1)).unwrap() else { panic!("expected Permission") };
        assert_eq!(body, "{\"x\":1}");
        std::thread::sleep(Duration::from_millis(200));
        assert!(!h.is_finished(), "answered before reply");
        r.reply("decided");
        assert_eq!(h.join().unwrap(), "decided");
    }

    #[test]
    fn hook_answers_while_permission_is_held() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        std::thread::spawn(move || ureq::post(&format!("http://127.0.0.1:{port}/permission")).send_string("{}"));
        let held = rx.recv_timeout(Duration::from_secs(1)).unwrap();
        let r = ureq::post(&format!("http://127.0.0.1:{port}/hook")).send_string("{}").unwrap();
        assert_eq!(r.status(), 204);
        drop(held);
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
