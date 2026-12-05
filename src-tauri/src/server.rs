use std::io::Read;
use std::sync::mpsc::Sender;

#[derive(Debug)]
pub enum ClaudeMsg {
    Statusline(String),
    Hook(String),
    /// A `PermissionRequest`; the hook waits until `Responder::reply`.
    Permission(String, Responder),
    /// A request from an external module: its id, what it asks, and the held reply.
    Module(String, ModReq, Responder),
}

#[derive(Debug)]
pub enum ModReq {
    Post(String),
    Clicks,
    Delete,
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

    /// A module reply; a `200` body is JSON.
    pub fn status(self, code: u16, body: &str) {
        let mut res = tiny_http::Response::from_string(body).with_status_code(code);
        if code == 200 {
            res.add_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"application/json"[..]).unwrap());
        }
        let _ = self.0.respond(res);
    }
}

pub const MAX_BODY: usize = 256 * 1024;
pub const MODULE_BODY: usize = 16 * 1024;

pub fn spawn(port: u16, tx: Sender<ClaudeMsg>) -> std::io::Result<u16> {
    let server = tiny_http::Server::http(("127.0.0.1", port)).map_err(std::io::Error::other)?;
    let bound = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(port);
    std::thread::spawn(move || {
        for mut req in server.incoming_requests() {
            if req.url().starts_with("/module/") {
                module_request(req, &tx);
                continue;
            }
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

fn refuse(req: tiny_http::Request, code: u16, why: &str) {
    let _ = req.respond(tiny_http::Response::from_string(why).with_status_code(code));
}

/// `/module/<id>` routes. Browsers mark their requests with `Origin` or `Sec-Fetch-*`
/// (even an `<img>` GET), and those are refused; a JSON POST cannot leave a browser
/// for another site without a preflight.
fn module_request(mut req: tiny_http::Request, tx: &Sender<ClaudeMsg>) {
    let browser = req.headers().iter().any(|h| {
        h.field.equiv("Origin") || h.field.as_str().as_str().to_ascii_lowercase().starts_with("sec-fetch-")
    });
    if browser {
        return refuse(req, 403, "requests from web pages are not allowed");
    }
    let path = req.url()["/module/".len()..].split('?').next().unwrap_or_default().to_string();
    let (id, rest) = path.split_once('/').map_or((path.as_str(), None), |(a, b)| (a, Some(b)));
    if !crate::module::valid_id(id) {
        return refuse(req, 400, "module id: a-z, 0-9 and -, up to 32");
    }
    let ask = match (req.method(), rest) {
        (tiny_http::Method::Post, None) => {
            let json = req.headers().iter().any(|h| {
                h.field.equiv("Content-Type")
                    && h.value.as_str().split(';').next().unwrap_or_default().trim().eq_ignore_ascii_case("application/json")
            });
            if !json {
                return refuse(req, 415, "Content-Type must be application/json");
            }
            let mut body = String::new();
            let ok = std::io::Read::take(req.as_reader(), MODULE_BODY as u64 + 1)
                .read_to_string(&mut body)
                .is_ok();
            if !ok || body.len() > MODULE_BODY {
                return refuse(req, 400, "body must be UTF-8 JSON up to 16 KB");
            }
            ModReq::Post(body)
        }
        (tiny_http::Method::Get, Some("clicks")) => ModReq::Clicks,
        (tiny_http::Method::Delete, None) => ModReq::Delete,
        _ => return refuse(req, 404, ""),
    };
    let _ = tx.send(ClaudeMsg::Module(id.to_string(), ask, Responder(req)));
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
    fn code(r: Result<ureq::Response, ureq::Error>) -> u16 {
        match r {
            Ok(r) => r.status(),
            Err(ureq::Error::Status(c, _)) => c,
            Err(e) => panic!("{e}"),
        }
    }

    fn post_mod(port: u16, path: &str) -> ureq::Request {
        ureq::post(&format!("http://127.0.0.1:{port}{path}")).set("Content-Type", "application/json")
    }

    #[test]
    fn module_post_reaches_channel() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        let h = std::thread::spawn(move || post_mod(port, "/module/btc").send_string("{\"title\":\"T\"}").unwrap().into_string().unwrap());
        let ClaudeMsg::Module(id, ModReq::Post(body), r) = rx.recv_timeout(Duration::from_secs(1)).unwrap() else { panic!("expected Module") };
        assert_eq!((id.as_str(), body.as_str()), ("btc", "{\"title\":\"T\"}"));
        r.status(200, "{\"clicks\":[]}");
        assert_eq!(h.join().unwrap(), "{\"clicks\":[]}");
    }

    #[test]
    fn browser_request_is_403() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        assert_eq!(code(post_mod(port, "/module/btc").set("Origin", "https://evil.example").send_string("{}")), 403);
        assert!(rx.recv_timeout(Duration::from_millis(200)).is_err());
    }

    #[test]
    fn module_post_needs_json_type() {
        let (tx, _rx) = channel();
        let port = spawn(0, tx).unwrap();
        let url = format!("http://127.0.0.1:{port}/module/btc");
        assert_eq!(code(ureq::post(&url).set("Content-Type", "text/plain").send_string("{}")), 415);
    }

    #[test]
    fn json_type_with_charset_is_fine() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        let url = format!("http://127.0.0.1:{port}/module/btc");
        std::thread::spawn(move || ureq::post(&url).set("Content-Type", "Application/JSON; charset=utf-8").send_string("{}"));
        assert!(matches!(rx.recv_timeout(Duration::from_secs(1)).unwrap(), ClaudeMsg::Module(..)));
    }

    #[test]
    fn bad_module_id_is_400() {
        let (tx, _rx) = channel();
        let port = spawn(0, tx).unwrap();
        assert_eq!(code(post_mod(port, "/module/BTC").send_string("{}")), 400);
        assert_eq!(code(post_mod(port, "/module/").send_string("{}")), 400);
    }

    #[test]
    fn too_big_body_is_400() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        assert_eq!(code(post_mod(port, "/module/btc").send_string(&"x".repeat(MODULE_BODY + 1))), 400);
        assert!(rx.recv_timeout(Duration::from_millis(200)).is_err());
    }

    #[test]
    fn clicks_and_delete_reach_channel() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        std::thread::spawn(move || ureq::get(&format!("http://127.0.0.1:{port}/module/btc/clicks")).call());
        assert!(matches!(rx.recv_timeout(Duration::from_secs(1)).unwrap(), ClaudeMsg::Module(id, ModReq::Clicks, _) if id == "btc"));
        std::thread::spawn(move || ureq::delete(&format!("http://127.0.0.1:{port}/module/btc")).call());
        assert!(matches!(rx.recv_timeout(Duration::from_secs(1)).unwrap(), ClaudeMsg::Module(id, ModReq::Delete, _) if id == "btc"));
    }

    #[test]
    fn other_module_paths_are_404() {
        let (tx, _rx) = channel();
        let port = spawn(0, tx).unwrap();
        assert_eq!(code(ureq::get(&format!("http://127.0.0.1:{port}/module/btc")).call()), 404);
        assert_eq!(code(post_mod(port, "/module/btc/clicks").send_string("{}")), 404);
    }

    #[test]
    fn browser_get_without_origin_is_403() {
        let (tx, rx) = channel();
        let port = spawn(0, tx).unwrap();
        let url = format!("http://127.0.0.1:{port}/module/btc/clicks");
        let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(2)).build();
        assert_eq!(code(agent.get(&url).set("Sec-Fetch-Mode", "no-cors").call()), 403);
        assert_eq!(code(agent.get(&url).set("Sec-Fetch-Site", "cross-site").call()), 403);
        assert!(rx.recv_timeout(Duration::from_millis(200)).is_err());
    }
}
