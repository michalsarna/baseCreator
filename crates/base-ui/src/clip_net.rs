//! Network access for the clipart gallery: searching the Iconify service and downloading pictures.
//! Requests run on background threads; answers arrive through a channel. Only http(s) addresses are used and
//! every answer is size-limited. The service refuses more than some sixty requests in a few minutes, so the thumbnails of one icon set are
//! asked for together, and when it asks for a pause nothing is sent until that is over.
use base_core::clipart::iconify::{self, Hit};
use std::io::Read;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const MAX_JSON: u64 = 1_000_000;
const MAX_SVG: u64 = 1_000_000;
const MAX_SET: u64 = 8_000_000;

pub enum Req {
    Search { query: String },
    /// Pictures of one icon set, in one request.
    Set { prefix: String, names: Vec<String> },
    /// Fetch one picture; `key` identifies it in the answer.
    Fetch { key: String, url: String },
}

pub enum Reply {
    Hits { query: String, result: Result<Vec<Hit>, NetError> },
    /// The pictures asked for with [`Req::Set`]; one that the set does not have is missing.
    Set { prefix: String, names: Vec<String>, result: Result<Vec<(String, Vec<u8>)>, NetError> },
    Svg { key: String, result: Result<Vec<u8>, NetError> },
}

/// Why a request came to nothing.
#[derive(Clone, Debug, PartialEq)]
pub enum NetError {
    /// The service had too many requests and wants none until then.
    Pause(Instant),
    Other(String),
}

impl std::fmt::Display for NetError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            NetError::Pause(_) => write!(f, "http status: 429"),
            NetError::Other(e) => write!(f, "{e}"),
        }
    }
}

impl From<String> for NetError {
    fn from(e: String) -> NetError {
        NetError::Other(e)
    }
}

/// The pause when the service does not say how long, and the longest one that is believed (seconds).
const PAUSE: (u64, u64) = (60, 900);

pub struct ClipNet {
    tx: Sender<Req>,
    pub rx: Receiver<Reply>,
    base: String,
}

fn get(agent: &ureq::Agent, url: &str, max: u64) -> Result<Vec<u8>, NetError> {
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("only http and https addresses are supported".to_string().into());
    }
    let resp = agent.get(url).call().map_err(|e| e.to_string())?;
    let status = resp.status();
    if status.as_u16() == 429 {
        let secs = resp.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse().ok()).unwrap_or(PAUSE.0);
        return Err(NetError::Pause(Instant::now() + Duration::from_secs(secs.clamp(1, PAUSE.1))));
    }
    if !status.is_success() {
        return Err(format!("http status: {}", status.as_u16()).into());
    }
    let mut buf = Vec::new();
    resp.into_body().into_reader().take(max + 1).read_to_end(&mut buf).map_err(|e| e.to_string())?;
    if buf.len() as u64 > max {
        return Err("the answer is too large".to_string().into());
    }
    Ok(buf)
}

impl ClipNet {
    /// Start the workers. `base` is the Iconify address (a test can point it at a local server).
    pub fn spawn(ctx: egui::Context, base: &str) -> ClipNet {
        let (tx, rx_req) = channel::<Req>();
        let (tx_rep, rx) = channel::<Reply>();
        let rx_req = Arc::new(Mutex::new(rx_req));
        // Until when the service wants no requests; the workers share it, so what is still in the queue is not sent either.
        let pause: Arc<Mutex<Option<Instant>>> = Arc::default();
        for _ in 0..3 {
            let (rx_req, tx_rep, ctx, base, pause) = (rx_req.clone(), tx_rep.clone(), ctx.clone(), base.to_string(), pause.clone());
            std::thread::spawn(move || {
                let agent = ureq::Agent::from(ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(6))).timeout_recv_response(Some(Duration::from_secs(10))).timeout_recv_body(Some(Duration::from_secs(30))).user_agent("LightCreator").http_status_as_error(false).build());
                // A request to the service, unless it wants a pause.
                let ask = |url: &str, max: u64| {
                    if let Some(until) = pause.lock().ok().and_then(|p| *p).filter(|t| *t > Instant::now()) {
                        return Err(NetError::Pause(until));
                    }
                    let r = get(&agent, url, max);
                    if let (Err(NetError::Pause(until)), Ok(mut p)) = (&r, pause.lock()) {
                        *p = Some(*until);
                    }
                    r
                };
                loop {
                    let req = match rx_req.lock() {
                        Ok(r) => r.recv(),
                        Err(_) => return,
                    };
                    let Ok(req) = req else { return };
                    let reply = match req {
                        Req::Search { query } => {
                            let result = ask(&iconify::search_url(&base, &query, 64), MAX_JSON).and_then(|b| Ok(iconify::parse_search(&String::from_utf8_lossy(&b))?));
                            Reply::Hits { query, result }
                        }
                        Req::Set { prefix, names } => {
                            let result = ask(&iconify::set_url(&base, &prefix, &names), MAX_SET).and_then(|b| Ok(iconify::parse_set(&String::from_utf8_lossy(&b), &names)?));
                            Reply::Set { prefix, names, result }
                        }
                        // Any address, so not the pause of the service.
                        Req::Fetch { key, url } => Reply::Svg { key, result: get(&agent, &url, MAX_SVG) },
                    };
                    if tx_rep.send(reply).is_err() {
                        return;
                    }
                    ctx.request_repaint();
                }
            });
        }
        ClipNet { tx, rx, base: base.to_string() }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn send(&self, r: Req) {
        let _ = self.tx.send(r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;

    const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M2,2L22,2L22,22Z"/></svg>"##;

    fn serve_forever(listener: TcpListener) {
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut s) = stream else { continue };
                std::thread::spawn(move || {
                    let mut buf = [0u8; 2048];
                    let n = s.read(&mut buf).unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]).to_string();
                    let line = req.lines().next().unwrap_or("").to_string();
                    let (status, ctype, body) = if line.contains("/search?query=cat") {
                        ("200 OK", "application/json", r#"{"icons":["mdi:cat"],"total":1,"collections":{"mdi":{"name":"Material Design Icons","author":{"name":"Pictogrammers"},"license":{"title":"Apache 2.0","spdx":"Apache-2.0"}}}}"#.to_string())
                    } else if line.contains("/mdi/cat.svg") {
                        ("200 OK", "image/svg+xml", SVG.to_string())
                    } else if line.contains("/mdi.json?icons=cat,gone ") {
                        ("200 OK", "application/json", r#"{"prefix":"mdi","width":24,"height":24,"icons":{"cat":{"body":"<path d=\"M2,2L22,2L22,22Z\"/>"}},"not_found":["gone"]}"#.to_string())
                    } else if line.contains("/busy.json") {
                        ("429 Too Many Requests\r\nRetry-After: 2", "text/plain", "slow down".to_string())
                    } else if line.contains("/huge.svg") {
                        ("200 OK", "image/svg+xml", "x".repeat(1_100_000))
                    } else {
                        ("404 Not Found", "text/plain", "nope".to_string())
                    };
                    let _ = write!(s, "HTTP/1.0 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\n\r\n{body}", body.len());
                });
            }
        });
    }

    #[test]
    fn searches_and_downloads_from_a_local_server() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        serve_forever(listener);
        let net = ClipNet::spawn(egui::Context::default(), &base);
        net.send(Req::Search { query: "cat".into() });
        let hits = match net.rx.recv_timeout(Duration::from_secs(5)).expect("search answer") {
            Reply::Hits { result, .. } => result.expect("hits"),
            _ => panic!("unexpected reply"),
        };
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].license_spdx, "Apache-2.0");
        net.send(Req::Fetch { key: hits[0].key(), url: hits[0].svg_url(net.base()) });
        match net.rx.recv_timeout(Duration::from_secs(5)).expect("svg answer") {
            Reply::Svg { key, result } => {
                assert_eq!(key, "mdi:cat");
                let svg = String::from_utf8(result.expect("bytes")).unwrap();
                assert!(base_core::clipart::normalize_svg(&svg).is_ok());
            }
            _ => panic!("unexpected reply"),
        }
        // Several pictures of a set at once; what it does not have is left out.
        let names = vec!["cat".to_string(), "gone".to_string()];
        net.send(Req::Set { prefix: "mdi".into(), names: names.clone() });
        match net.rx.recv_timeout(Duration::from_secs(5)).expect("set answer") {
            Reply::Set { prefix, names: asked, result } => {
                let got = result.expect("pictures");
                assert!(prefix == "mdi" && asked == names && got.len() == 1 && got[0].0 == "cat");
                assert!(base_core::clipart::normalize_svg(&String::from_utf8(got[0].1.clone()).unwrap()).is_ok());
            }
            _ => panic!("unexpected reply"),
        }
        // Failures are reported, not hidden: missing page, oversize answer, wrong scheme.
        for url in [format!("{base}/missing.svg"), format!("{base}/huge.svg"), "ftp://example.org/x.svg".to_string()] {
            net.send(Req::Fetch { key: url.clone(), url });
            match net.rx.recv_timeout(Duration::from_secs(5)).expect("answer") {
                Reply::Svg { result, .. } => assert!(result.is_err()),
                _ => panic!("unexpected reply"),
            }
        }
    }

    /// The service wants a pause: it is told with its end, and nothing is sent until then.
    #[test]
    fn a_pause_the_service_asks_for_is_kept() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://127.0.0.1:{}", listener.local_addr().unwrap().port());
        serve_forever(listener);
        let net = ClipNet::spawn(egui::Context::default(), &base);
        let set = |prefix: &str, names: &[&str]| net.send(Req::Set { prefix: prefix.into(), names: names.iter().map(|n| n.to_string()).collect() });
        let answer = || match net.rx.recv_timeout(Duration::from_secs(5)).expect("answer") {
            Reply::Set { result, .. } => result,
            _ => panic!("unexpected reply"),
        };
        set("busy", &["a"]);
        let Err(NetError::Pause(until)) = answer() else { panic!("a pause") };
        let left = until - Instant::now();
        assert!(left > Duration::from_millis(500) && left <= Duration::from_secs(2), "{left:?}");
        set("mdi", &["cat", "gone"]);
        assert_eq!(answer(), Err(NetError::Pause(until)), "not sent");
        std::thread::sleep(until.saturating_duration_since(Instant::now()) + Duration::from_millis(20));
        set("mdi", &["cat", "gone"]);
        assert_eq!(answer().map(|v| v.len()), Ok(1));
    }

    /// Against the real Iconify service: `cargo test -p base-ui -- --ignored real_network` (needs the internet).
    #[test]
    #[ignore = "uses the internet"]
    fn real_network_iconify_search_and_download() {
        let net = ClipNet::spawn(egui::Context::default(), iconify::API);
        net.send(Req::Search { query: "cat".into() });
        let hits = match net.rx.recv_timeout(Duration::from_secs(20)).expect("search answer") {
            Reply::Hits { result, .. } => result.expect("hits"),
            _ => panic!("unexpected reply"),
        };
        assert!(!hits.is_empty());
        net.send(Req::Fetch { key: hits[0].key(), url: hits[0].svg_url(net.base()) });
        match net.rx.recv_timeout(Duration::from_secs(20)).expect("svg answer") {
            Reply::Svg { result, .. } => assert!(base_core::clipart::normalize_svg(&String::from_utf8(result.expect("bytes")).unwrap()).is_ok()),
            _ => panic!("unexpected reply"),
        }
    }
}
