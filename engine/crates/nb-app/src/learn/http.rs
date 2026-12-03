//! Transport HTTP natif de l'IA (fonction `learn`) : HTTP/1.1 sur `std::net`, un fil par
//! requête, réponses JSON entières ou flux SSE décodés au fil de l'eau (`Transfer-Encoding:
//! chunked` compris). Aucune dépendance : le serveur de développement est en `http://` (comme la
//! synchronisation en `ws://`) ; une adresse `https://` répond par une erreur explicite.
//!
//! Les événements arrivent dans une file lue par [`LearnTransport::poll`] (fil de l'interface).

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::{HttpEvent, HttpRequest, LearnTransport};

struct Live {
    cancelled: AtomicBool,
    stream: Mutex<Option<TcpStream>>,
}

/// Transport par fils (bureau, iOS, Android, tests).
pub struct HttpThreadTransport {
    next: u64,
    tx: Sender<(u64, HttpEvent)>,
    rx: Receiver<(u64, HttpEvent)>,
    live: HashMap<u64, Arc<Live>>,
}

impl Default for HttpThreadTransport {
    fn default() -> Self {
        let (tx, rx) = channel();
        HttpThreadTransport { next: 1, tx, rx, live: HashMap::new() }
    }
}

impl LearnTransport for HttpThreadTransport {
    fn start(&mut self, req: HttpRequest) -> u64 {
        let id = self.next;
        self.next += 1;
        let live = Arc::new(Live { cancelled: AtomicBool::new(false), stream: Mutex::new(None) });
        self.live.insert(id, live.clone());
        let tx = self.tx.clone();
        let spawned = std::thread::Builder::new().name("dowze-note-learn-http".into()).spawn(move || {
            let ev = run(&req, &live, &tx, id);
            if !live.cancelled.load(Ordering::SeqCst) {
                if let Some(ev) = ev {
                    let _ = tx.send((id, ev));
                }
            }
        });
        if spawned.is_err() {
            let _ = self.tx.send((id, HttpEvent::Failed("fil de requête impossible".into())));
        }
        id
    }

    fn poll(&mut self) -> Vec<(u64, HttpEvent)> {
        let out: Vec<(u64, HttpEvent)> = self.rx.try_iter().filter(|(id, _)| self.live.get(id).is_some_and(|l| !l.cancelled.load(Ordering::SeqCst))).collect();
        for (id, ev) in &out {
            if ev.is_final() {
                self.live.remove(id);
            }
        }
        out
    }

    fn cancel(&mut self, id: u64) {
        if let Some(l) = self.live.remove(&id) {
            l.cancelled.store(true, Ordering::SeqCst);
            if let Ok(g) = l.stream.lock() {
                if let Some(s) = g.as_ref() {
                    let _ = s.shutdown(Shutdown::Both);
                }
            }
        }
    }
}

/// Adresse décomposée (`http://hôte:port/chemin`).
pub(crate) struct Target {
    pub host: String,
    pub port: u16,
    pub path: String,
}

pub(crate) fn parse_url(url: &str) -> Result<Target, String> {
    if url.starts_with("https://") {
        return Err("connexion chiffrée (https) non prise en charge par ce client : utilisez un serveur http:// ou un mandataire local".into());
    }
    let rest = url.strip_prefix("http://").ok_or_else(|| format!("adresse invalide : {url}"))?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if !h.is_empty() => (h.to_string(), p.parse::<u16>().map_err(|_| format!("port invalide : {p}"))?),
        _ => (hostport.to_string(), 80),
    };
    if host.is_empty() {
        return Err(format!("adresse invalide : {url}"));
    }
    Ok(Target { host, port, path: path.to_string() })
}

fn run(req: &HttpRequest, live: &Live, tx: &Sender<(u64, HttpEvent)>, id: u64) -> Option<HttpEvent> {
    let t = match parse_url(&req.url) {
        Ok(t) => t,
        Err(e) => return Some(HttpEvent::Failed(e)),
    };
    let addr = match (t.host.as_str(), t.port).to_socket_addrs().ok().and_then(|mut a| a.next()) {
        Some(a) => a,
        None => return Some(HttpEvent::Failed(format!("hôte introuvable : {}", t.host))),
    };
    let mut stream = match TcpStream::connect_timeout(&addr, Duration::from_secs(10)) {
        Ok(s) => s,
        Err(e) => return Some(HttpEvent::Failed(format!("connexion impossible : {e}"))),
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(if req.sse { 120 } else { 60 })));
    let _ = stream.set_nodelay(true);
    if let (Ok(mut g), Ok(c)) = (live.stream.lock(), stream.try_clone()) {
        *g = Some(c);
    }
    if live.cancelled.load(Ordering::SeqCst) {
        return None;
    }
    let body = req.body.as_deref().unwrap_or(&[]);
    let mut head = format!("{} {} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\nAccept-Encoding: identity\r\n", req.method, t.path, t.host, t.port);
    if req.sse {
        head.push_str("Accept: text/event-stream\r\n");
    }
    if req.body.is_some() || matches!(req.method.as_str(), "POST" | "PUT" | "PATCH") {
        head.push_str(&format!("Content-Length: {}\r\n", body.len()));
    }
    for (k, v) in &req.headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    if stream.write_all(head.as_bytes()).and_then(|_| stream.write_all(body)).and_then(|_| stream.flush()).is_err() {
        return Some(HttpEvent::Failed("envoi de la requête impossible".into()));
    }
    let mut r = BufReader::new(stream);
    let mut line = String::new();
    if r.read_line(&mut line).is_err() || line.is_empty() {
        return Some(HttpEvent::Failed("réponse vide".into()));
    }
    let status: u16 = line.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut chunked = false;
    let mut length: Option<usize> = None;
    let mut event_stream = false;
    loop {
        line.clear();
        if r.read_line(&mut line).is_err() {
            return Some(HttpEvent::Failed("en-têtes illisibles".into()));
        }
        let l = line.trim_end();
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
            match k.as_str() {
                "transfer-encoding" => chunked = v.to_ascii_lowercase().contains("chunked"),
                "content-length" => length = v.parse().ok(),
                "content-type" => event_stream = v.contains("text/event-stream"),
                _ => {}
            }
        }
    }
    let mut body_reader: Box<dyn Read> = if chunked {
        Box::new(Chunked { inner: r, left: 0, done: false })
    } else if let Some(n) = length {
        Box::new(r.take(n as u64))
    } else {
        Box::new(r)
    };
    if req.sse && event_stream && (200..300).contains(&status) {
        let _ = tx.send((id, HttpEvent::SseOpen { status }));
        let mut br = BufReader::new(body_reader);
        let mut parser = SseParser::default();
        let mut buf = String::new();
        loop {
            if live.cancelled.load(Ordering::SeqCst) {
                return None;
            }
            buf.clear();
            match br.read_line(&mut buf) {
                Ok(0) => break,
                Ok(_) => {
                    if let Some(ev) = parser.line(&buf) {
                        if tx.send((id, ev)).is_err() {
                            return None;
                        }
                    }
                }
                Err(_) => {
                    return Some(HttpEvent::Failed("flux interrompu".into()));
                }
            }
        }
        if let Some(ev) = parser.line("\n") {
            let _ = tx.send((id, ev));
        }
        return Some(HttpEvent::SseEnd);
    }
    let mut out = Vec::new();
    if body_reader.read_to_end(&mut out).is_err() && out.is_empty() && status == 0 {
        return Some(HttpEvent::Failed("réponse illisible".into()));
    }
    Some(HttpEvent::Response { status, body: out })
}

/// Corps `Transfer-Encoding: chunked`.
struct Chunked<R: BufRead> {
    inner: R,
    left: usize,
    done: bool,
}

impl<R: BufRead> Read for Chunked<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.done {
            return Ok(0);
        }
        if self.left == 0 {
            let mut line = String::new();
            // Fin du morceau précédent (CRLF) puis taille du suivant.
            loop {
                line.clear();
                if self.inner.read_line(&mut line)? == 0 {
                    self.done = true;
                    return Ok(0);
                }
                if !line.trim().is_empty() {
                    break;
                }
            }
            let size = usize::from_str_radix(line.trim().split(';').next().unwrap_or("0").trim(), 16).unwrap_or(0);
            if size == 0 {
                self.done = true;
                return Ok(0);
            }
            self.left = size;
        }
        let n = buf.len().min(self.left);
        let got = self.inner.read(&mut buf[..n])?;
        if got == 0 {
            self.done = true;
        }
        self.left -= got;
        Ok(got)
    }
}

/// Analyseur SSE ligne à ligne (`event:`, `data:`, `id:`, commentaires).
#[derive(Default)]
pub(crate) struct SseParser {
    event: String,
    data: Vec<String>,
    id: Option<String>,
}

impl SseParser {
    pub(crate) fn line(&mut self, raw: &str) -> Option<HttpEvent> {
        let l = raw.trim_end_matches(['\n', '\r']);
        if l.is_empty() {
            if self.data.is_empty() && self.event.is_empty() {
                return None;
            }
            let ev = HttpEvent::Sse { event: if self.event.is_empty() { "message".into() } else { std::mem::take(&mut self.event) }, data: self.data.join("\n"), id: self.id.take() };
            self.event.clear();
            self.data.clear();
            return Some(ev);
        }
        if l.starts_with(':') {
            return None;
        }
        let (k, v) = match l.split_once(':') {
            Some((k, v)) => (k, v.strip_prefix(' ').unwrap_or(v)),
            None => (l, ""),
        };
        match k {
            "event" => self.event = v.to_string(),
            "data" => self.data.push(v.to_string()),
            "id" => self.id = Some(v.to_string()),
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_and_sse_parsing() {
        let t = parse_url("http://127.0.0.1:8080/v1/ai/jobs").unwrap();
        assert_eq!((t.host.as_str(), t.port, t.path.as_str()), ("127.0.0.1", 8080, "/v1/ai/jobs"));
        assert!(parse_url("https://exemple.fr").is_err());
        let mut p = SseParser::default();
        assert!(p.line(": keep-alive\n").is_none());
        assert!(p.line("id: 3\n").is_none());
        assert!(p.line("event: delta\n").is_none());
        assert!(p.line("data: {\"text\":\"a\"}\n").is_none());
        match p.line("\n") {
            Some(HttpEvent::Sse { event, data, id }) => {
                assert_eq!(event, "delta");
                assert_eq!(data, "{\"text\":\"a\"}");
                assert_eq!(id.as_deref(), Some("3"));
            }
            other => panic!("{other:?}"),
        }
    }
}
