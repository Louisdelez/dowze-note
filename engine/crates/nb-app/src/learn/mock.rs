//! Faux serveur IA en mémoire (HTTP/1.1 sur `std::net`) : tâches Learn avec flux SSE, étude,
//! chat avec appels d'outils, droits et quotas, consentement MCP, import YouTube, conversion
//! Office. Il reprend les formes de `docs/specs/api-serveur.md` §13 (et du serveur `server/`,
//! fournisseur de démonstration) pour les tests de `nb-app` et les captures de la coquille.
//!
//! Scénarios du chat (texte du message) : « ouvre » → outil `open_note` (exécuté par le client),
//! « crée » → `create_note` (serveur, après accord), « cherche » → `search_notes` automatique,
//! « lent » → réponse lente (annulation), sinon réponse en flux avec citation.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{json, Value};

#[derive(Default)]
struct Job {
    kind: String,
    note: Option<String>,
    result: Option<Value>,
    error: Option<Value>,
    deltas: Vec<String>,
}

#[derive(Default)]
struct Thread {
    scope: String,
    note: Option<String>,
    title: String,
    turns: Vec<(String, Value)>,
    /// Appels d'outils en attente : (id, nom, exécutant).
    pending: Vec<(String, String, String)>,
}

/// État du faux serveur (modifiable par les tests).
pub struct MockState {
    /// Jeton attendu (vide : tout jeton accepté).
    pub token: String,
    /// Plafond du compteur `ai_actions` (`None` : illimité).
    pub quota_limit: Option<i64>,
    /// Actions consommées.
    pub quota_used: i64,
    /// Transcription présente (sinon « Finish my notes » échoue en `transcript_missing`).
    pub transcript: bool,
    /// Notes trop courtes pour un quiz ou des cartes (`input_too_short`).
    pub short_notes: bool,
    /// Le modèle refuse (`not_enough_context`).
    pub refuse: bool,
    /// LibreOffice présent (conversion Office).
    pub conversion: bool,
    /// Requêtes reçues (« MÉTHODE chemin »).
    pub requests: Vec<String>,
    /// Corps JSON reçus, par chemin.
    pub bodies: Vec<(String, Value)>,
    jobs: BTreeMap<String, Job>,
    threads: BTreeMap<String, Thread>,
    next: u64,
    revoked: Vec<String>,
    /// Signalements reçus (`chat:<fil>:<tour>` ou `job:<tâche>`).
    pub reports: Vec<String>,
    /// Plafond de signalements (`429 rate_limited` au-delà).
    pub report_limit: Option<usize>,
}

impl Default for MockState {
    fn default() -> Self {
        MockState {
            token: String::new(),
            quota_limit: Some(20),
            quota_used: 3,
            transcript: true,
            short_notes: false,
            refuse: false,
            conversion: true,
            requests: Vec::new(),
            bodies: Vec::new(),
            jobs: BTreeMap::new(),
            threads: BTreeMap::new(),
            next: 1,
            revoked: Vec::new(),
            reports: Vec::new(),
            report_limit: None,
        }
    }
}

impl MockState {
    fn id(&mut self, prefix: &str) -> String {
        self.next += 1;
        format!("{prefix}{:08}-0000-7000-8000-000000000000", self.next)
    }
}

/// Faux serveur lancé sur `127.0.0.1` (port libre).
pub struct MockLearnServer {
    /// URL de base (`http://127.0.0.1:port`).
    pub url: String,
    /// État partagé.
    pub state: Arc<Mutex<MockState>>,
    stop: Arc<AtomicBool>,
    addr: std::net::SocketAddr,
}

impl MockLearnServer {
    /// Démarre le serveur.
    pub fn start() -> MockLearnServer {
        let listener = TcpListener::bind("127.0.0.1:0").expect("faux serveur IA");
        let addr = listener.local_addr().expect("adresse");
        let state = Arc::new(Mutex::new(MockState::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let (st, sp) = (state.clone(), stop.clone());
        std::thread::Builder::new()
            .name("dowze-note-learn-mock".into())
            .spawn(move || {
                for conn in listener.incoming() {
                    if sp.load(Ordering::SeqCst) {
                        break;
                    }
                    let Ok(conn) = conn else { continue };
                    let st = st.clone();
                    let _ = std::thread::Builder::new().name("dowze-note-learn-mock-conn".into()).spawn(move || serve(conn, &st));
                }
            })
            .expect("fil du faux serveur");
        MockLearnServer { url: format!("http://{addr}"), state, stop, addr }
    }

    /// Modifie l'état.
    pub fn with<R>(&self, f: impl FnOnce(&mut MockState) -> R) -> R {
        f(&mut self.state.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// Requêtes reçues.
    pub fn requests(&self) -> Vec<String> {
        self.with(|s| s.requests.clone())
    }
}

impl Drop for MockLearnServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect_timeout(&self.addr, Duration::from_millis(200));
    }
}

enum Resp {
    Json(u16, Value),
    Empty(u16),
    Bytes(u16, &'static str, Vec<u8>),
    Sse(Vec<(String, Value)>, u64),
}

fn err(status: u16, code: &str, details: Value) -> Resp {
    Resp::Json(status, json!({ "error": { "code": code, "message": code, "retryable": status == 503 || status == 429, "retry_after_ms": null, "details": details } }))
}

fn serve(conn: TcpStream, state: &Arc<Mutex<MockState>>) {
    let _ = conn.set_read_timeout(Some(Duration::from_secs(10)));
    let Ok(write) = conn.try_clone() else { return };
    let mut r = BufReader::new(conn);
    let mut line = String::new();
    if r.read_line(&mut line).is_err() {
        return;
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("/").to_string();
    let mut len = 0usize;
    let mut auth = String::new();
    loop {
        line.clear();
        if r.read_line(&mut line).is_err() {
            return;
        }
        let l = line.trim_end();
        if l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            match k.trim().to_ascii_lowercase().as_str() {
                "content-length" => len = v.trim().parse().unwrap_or(0),
                "authorization" => auth = v.trim().to_string(),
                _ => {}
            }
        }
    }
    let mut body = vec![0u8; len];
    if len > 0 && r.read_exact(&mut body).is_err() {
        return;
    }
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target.clone(), String::new()),
    };
    let resp = {
        let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
        st.requests.push(format!("{method} {path}"));
        if !st.token.is_empty() && auth != format!("Bearer {}", st.token) {
            err(401, "unauthenticated", json!({}))
        } else {
            let json: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
            if !json.is_null() {
                st.bodies.push((path.clone(), json.clone()));
            }
            route(&mut st, &method, &path, &query, json, &body)
        }
    };
    write_resp(write, resp);
}

fn write_resp(mut w: TcpStream, resp: Resp) {
    let reason = |s: u16| match s {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        _ => "Status",
    };
    match resp {
        Resp::Json(s, v) => {
            let b = v.to_string();
            let _ = write!(w, "HTTP/1.1 {s} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}", reason(s), b.len());
        }
        Resp::Empty(s) => {
            let _ = write!(w, "HTTP/1.1 {s} {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", reason(s));
        }
        Resp::Bytes(s, ct, b) => {
            let _ = write!(w, "HTTP/1.1 {s} {}\r\nContent-Type: {ct}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", reason(s), b.len());
            let _ = w.write_all(&b);
        }
        Resp::Sse(events, delay) => {
            let _ = write!(w, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n");
            let mut chunk = |s: &str| -> bool { write!(w, "{:x}\r\n{s}\r\n", s.len()).and_then(|_| w.flush()).is_ok() };
            if !chunk(": ouverture\n\n") {
                return;
            }
            for (i, (ev, data)) in events.iter().enumerate() {
                if delay > 0 {
                    std::thread::sleep(Duration::from_millis(delay));
                }
                if !chunk(&format!("id: {}\nevent: {ev}\ndata: {data}\n\n", i + 1)) {
                    return;
                }
            }
            let _ = write!(w, "0\r\n\r\n");
        }
    }
}

fn job_result(st: &MockState, kind: &str, note: &Option<String>, opts: &Value) -> Result<(Value, Vec<String>), &'static str> {
    if st.refuse {
        return Err("not_enough_context");
    }
    let count = opts["count"].as_u64().unwrap_or(match kind {
        "quiz" => 5,
        "flashcards" => 6,
        _ => 3,
    }) as usize;
    let words = ["mitochondrie", "photosynthèse", "chlorophylle", "respiration", "membrane", "cytoplasme"];
    match kind {
        "summary" => {
            let md = "## Résumé\n\nLa cellule produit son énergie dans les **mitochondries** ; la photosynthèse a lieu dans les *chloroplastes*.";
            let deltas = md.split_inclusive(' ').collect::<Vec<_>>().chunks(6).map(|c| c.concat()).collect();
            Ok((json!({ "summary_markdown": md, "key_points": ["Respiration cellulaire", "Rôle de la chlorophylle"], "action_items": ["Relire le chapitre 3"] }), deltas))
        }
        "key_points" | "action_items" => Ok((json!({ "text": "- Respiration cellulaire\n- Photosynthèse" }), vec!["- Respiration cellulaire\n".into(), "- Photosynthèse".into()])),
        "quiz" | "flashcards" | "fill_in_blanks" if st.short_notes => Err("input_too_short"),
        "quiz" => Ok((
            json!({ "questions": (0..count).map(|i| json!({
                "question_id": format!("q{}", i + 1),
                "question": format!("Que désigne « {} » ?", words[i % words.len()]),
                "choices": [words[i % words.len()], words[(i + 1) % words.len()], words[(i + 2) % words.len()], "aucune de ces réponses"],
                "answer_index": 0, "explanation": format!("« {} » est défini dans la note.", words[i % words.len()]), "difficulty": "medium" })).collect::<Vec<_>>() }),
            Vec::new(),
        )),
        "flashcards" => {
            let mut v = json!({ "deck_name": "Biologie cellulaire", "cards": (0..count).map(|i| json!({ "front": words[i % words.len()], "back": format!("Définition de {}", words[i % words.len()]) })).collect::<Vec<_>>() });
            if note.is_some() && opts["add_to_note"].as_bool().unwrap_or(true) {
                v["deck_id"] = json!("65535:41");
            }
            Ok((v, Vec::new()))
        }
        "finish_notes" if !st.transcript => Err("transcript_missing"),
        "finish_notes" => {
            let md = "# Notes complétées\n\n**La cellule et son énergie**\n\nLe professeur a précisé que la respiration cellulaire produit l'ATP.";
            Ok((json!({ "markdown": md }), vec![md.to_string()]))
        }
        "youtube_import" => Ok((json!({ "note_id": "0190f0aa-0000-7000-8000-00000000cafe", "title": "Cours de biologie (YouTube)", "source": "captions" }), Vec::new())),
        _ => Ok((json!({ "text": "ok" }), Vec::new())),
    }
}

fn consume(st: &mut MockState) -> Option<Resp> {
    if let Some(l) = st.quota_limit {
        if st.quota_used >= l {
            return Some(err(403, "quota_exceeded", json!({ "counter": "ai_actions", "resets_at_ms": 1_800_000_000_000i64 })));
        }
    }
    st.quota_used += 1;
    None
}

fn sse(ev: &str, v: Value) -> (String, Value) {
    (ev.to_string(), v)
}

fn chat_turn(st: &mut MockState, tid: &str, b: &Value) -> Resp {
    let Some(t) = st.threads.get(tid) else { return err(404, "not_found", json!({})) };
    let next = t.turns.len() as i64;
    if b["turn_index"].as_i64() != Some(next) {
        return err(409, "turn_conflict", json!({ "expected_turn_index": next }));
    }
    let role = b["role"].as_str().unwrap_or("");
    if role == "user" {
        if b["attachments"].as_array().map_or(0, Vec::len) > 4 {
            return err(400, "invalid_request", json!({}));
        }
        if let Some(r) = consume(st) {
            return r;
        }
    }
    let t = st.threads.get_mut(tid).expect("fil");
    let text = b["text"].as_str().unwrap_or("").to_lowercase();
    let mut events = Vec::new();
    let mut delay = 15;
    match role {
        "user" => {
            if t.turns.is_empty() {
                t.title = b["text"].as_str().unwrap_or("").chars().take(60).collect();
            }
            t.turns.push(("user".into(), json!({ "text": b["text"], "attachments": b["attachments"], "context": b["context"] })));
            let att = b["attachments"].as_array().map_or(0, Vec::len);
            if text.contains("ouvre") {
                let call = format!("toolu_{}", t.turns.len());
                events.push(sse("delta", json!({ "text": "Je peux ouvrir la note « Cellule » pour vous." })));
                events.push(sse("tool_call", json!({ "tool_call_id": call, "tool": "open_note", "args": { "note_id": "0190f0aa-0000-7000-8000-0000000000aa" }, "executor": "client", "needs_approval": true })));
                t.turns.push(("assistant".into(), json!({ "blocks": [{ "type": "text", "text": "Je peux ouvrir la note « Cellule » pour vous." }, { "type": "tool_use", "id": call, "name": "open_note", "input": { "note_id": "0190f0aa-0000-7000-8000-0000000000aa" } }] })));
                t.pending.push((call.clone(), "open_note".into(), "client".into()));
                events.push(sse("done", json!({ "stop_reason": "tool_call", "pending": [call], "next_turn_index": t.turns.len() })));
            } else if text.contains("crée") || text.contains("cree") {
                let call = format!("toolu_{}", t.turns.len());
                events.push(sse("tool_call", json!({ "tool_call_id": call, "tool": "create_note", "args": { "title": "Plan de révision", "content": "- Chapitre 1" }, "executor": "server", "needs_approval": true })));
                t.turns.push(("assistant".into(), json!({ "blocks": [{ "type": "tool_use", "id": call, "name": "create_note", "input": { "title": "Plan de révision" } }] })));
                t.pending.push((call.clone(), "create_note".into(), "server".into()));
                events.push(sse("done", json!({ "stop_reason": "tool_call", "pending": [call], "next_turn_index": t.turns.len() })));
            } else {
                if text.contains("cherche") {
                    events.push(sse("tool_result", json!({ "tool_call_id": "toolu_auto", "tool": "search_notes", "is_error": false })));
                    events.push(sse("citation", json!({ "note_id": "0190f0aa-0000-7000-8000-0000000000aa" })));
                }
                if text.contains("lent") {
                    delay = 400;
                }
                let answer = if att > 0 {
                    format!("J'ai bien reçu {att} image(s). D'après vos notes, la mitochondrie produit l'énergie de la cellule.")
                } else {
                    "D'après vos notes, la mitochondrie produit l'énergie de la cellule sous forme d'ATP.".to_string()
                };
                for w in answer.split_inclusive(' ').collect::<Vec<_>>().chunks(3) {
                    events.push(sse("delta", json!({ "text": w.concat() })));
                }
                t.turns.push(("assistant".into(), json!({ "blocks": [{ "type": "text", "text": answer }] })));
                if let Some(n) = &t.note {
                    events.push(sse("citation", json!({ "note_id": n })));
                }
                events.push(sse("done", json!({ "stop_reason": "end_turn", "next_turn_index": t.turns.len() })));
            }
        }
        "tool_result" => {
            let call = b["tool_call_id"].as_str().unwrap_or("").to_string();
            let Some(pos) = t.pending.iter().position(|p| p.0 == call) else { return err(409, "turn_conflict", json!({})) };
            let (_, name, executor) = t.pending.remove(pos);
            let approved = b["approved"].as_bool().unwrap_or(false);
            if approved && executor == "client" && b["text"].as_str().is_none() {
                return err(400, "invalid_request", json!({}));
            }
            t.turns.push(("tool_result".into(), json!({ "tool_call_id": call, "tool": name, "approved": approved, "text": b["text"], "is_error": !approved })));
            events.push(sse("tool_result", json!({ "tool_call_id": call, "approved": approved, "is_error": !approved })));
            let answer = match (approved, name.as_str()) {
                (true, "create_note") => "La note « Plan de révision » est créée.",
                (true, _) => "C'est fait : la note est ouverte.",
                (false, _) => "Entendu, je ne fais rien.",
            };
            events.push(sse("delta", json!({ "text": answer })));
            t.turns.push(("assistant".into(), json!({ "blocks": [{ "type": "text", "text": answer }] })));
            events.push(sse("done", json!({ "stop_reason": "end_turn", "next_turn_index": t.turns.len() })));
        }
        _ => return err(400, "invalid_request", json!({})),
    }
    Resp::Sse(events, delay)
}

fn route(st: &mut MockState, method: &str, path: &str, query: &str, b: Value, raw: &[u8]) -> Resp {
    let seg: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    match (method, seg.as_slice()) {
        ("GET", ["v1", "me", "entitlements"]) => Resp::Json(
            200,
            json!({ "plan": "study", "plan_source": "store", "capabilities": { "ai_summaries": true, "ai_study": true, "ai_chat": true, "youtube_import": true, "transcription": true },
                "limits": { "max_notes": 1000 },
                "counters": [{ "key": "ai_actions", "used": st.quota_used, "limit": st.quota_limit, "window": "monthly", "resets_at_ms": 1_800_000_000_000i64 },
                             { "key": "ai_question_uploads", "used": 1, "limit": 50, "window": "monthly", "resets_at_ms": 1_800_000_000_000i64 }] }),
        ),
        ("GET", ["v1", "conversions", "capabilities"]) => Resp::Json(200, json!({ "available": st.conversion, "formats": ["doc", "docx", "odt", "rtf", "ppt", "pptx", "odp", "xls", "xlsx", "ods", "csv"] })),
        ("GET", ["v1", "chat", "library-index"]) => Resp::Json(200, json!({ "state": "ready", "indexed_notes": 12 })),
        ("POST", ["v1", "ai", "jobs"]) => {
            let kind = b["kind"].as_str().unwrap_or("").to_string();
            if let Some(r) = consume(st) {
                return r;
            }
            let note = b["sources"][0]["ref"].as_str().map(String::from);
            let id = st.id("10b");
            let mut job = Job { kind: kind.clone(), note: note.clone(), ..Default::default() };
            match job_result(st, &kind, &note, &b["options"]) {
                Ok((v, d)) => {
                    job.result = Some(v);
                    job.deltas = d;
                }
                Err(code) => job.error = Some(json!({ "code": code, "retryable": false })),
            }
            st.jobs.insert(id.clone(), job);
            Resp::Json(202, json!({ "job_id": id, "state": "queued" }))
        }
        ("POST", ["v1", "youtube", "imports"]) => {
            if let Some(r) = consume(st) {
                return r;
            }
            let id = st.id("10b");
            let (v, _) = job_result(st, "youtube_import", &None, &Value::Null).unwrap_or_default();
            st.jobs.insert(id.clone(), Job { kind: "youtube_import".into(), result: Some(v), ..Default::default() });
            Resp::Json(202, json!({ "job_id": id, "state": "queued" }))
        }
        ("GET", ["v1", "ai", "jobs", id, "events"]) => {
            let Some(j) = st.jobs.get(*id) else { return err(404, "not_found", json!({})) };
            let mut ev = vec![sse("state", json!({ "state": "queued" })), sse("state", json!({ "state": "running" }))];
            for d in &j.deltas {
                ev.push(sse("delta", json!({ "text": d })));
            }
            match (&j.result, &j.error) {
                (_, Some(e)) => {
                    ev.push(sse("error", e.clone()));
                    ev.push(sse("state", json!({ "state": "failed" })));
                }
                (Some(r), None) => {
                    ev.push(sse("result", r.clone()));
                    ev.push(sse("state", json!({ "state": "succeeded" })));
                }
                _ => {}
            }
            Resp::Sse(ev, 10)
        }
        ("GET", ["v1", "ai", "jobs", id]) => match st.jobs.get(*id) {
            Some(j) => Resp::Json(200, json!({ "job_id": id, "kind": j.kind, "state": if j.error.is_some() { "failed" } else { "succeeded" }, "result": j.result, "error": j.error })),
            None => err(404, "not_found", json!({})),
        },
        ("DELETE", ["v1", "ai", "jobs", _]) => Resp::Empty(204),
        ("GET", ["v1", "study", "notes", note]) => {
            let mut out = json!({ "note_id": note });
            for (id, j) in &st.jobs {
                if j.note.as_deref() == Some(*note) && j.result.is_some() {
                    out[&j.kind] = json!({ "job_id": id, "result": j.result, "updated_at_ms": 1 });
                }
            }
            Resp::Json(200, out)
        }
        ("POST", ["v1", "study", "sessions"]) => {
            let id = st.id("5e5");
            Resp::Json(201, json!({ "session_id": id, "state": "active" }))
        }
        ("PATCH", ["v1", "study", "sessions", id]) => Resp::Json(200, json!({ "session_id": id, "state": b["state"].as_str().unwrap_or("active"), "answered": b["answers"].as_array().map_or(0, Vec::len), "correct": 0 })),
        ("POST", ["v1", "study", "questions", qid, "explain"]) => {
            if let Some(r) = consume(st) {
                return r;
            }
            Resp::Json(200, json!({ "question_id": qid, "explanation": format!("La bonne réponse est « {} » : c'est la définition donnée dans la note.", b["correct_answer"].as_str().unwrap_or("")) }))
        }
        ("GET", ["v1", "chat", "threads"]) => Resp::Json(
            200,
            json!({ "items": st.threads.iter().rev().map(|(id, t)| json!({ "thread_id": id, "title": t.title, "scope": t.scope, "note_id": t.note, "turns": t.turns.len(), "updated_at_ms": 1 })).collect::<Vec<_>>() }),
        ),
        ("POST", ["v1", "chat", "threads"]) => {
            let id = st.id("c4a");
            st.threads.insert(id.clone(), Thread { scope: b["scope"].as_str().unwrap_or("library").into(), note: b["note_id"].as_str().map(String::from), ..Default::default() });
            Resp::Json(201, json!({ "thread_id": id }))
        }
        ("GET", ["v1", "chat", "threads", id]) => match st.threads.get(*id) {
            Some(t) => Resp::Json(
                200,
                json!({ "thread_id": id, "title": t.title, "scope": t.scope, "note_id": t.note, "active": false,
                    "turns": t.turns.iter().enumerate().map(|(i, (r, c))| json!({ "turn_index": i, "role": r, "content": c, "created_at_ms": 1 })).collect::<Vec<_>>() }),
            ),
            None => err(404, "not_found", json!({})),
        },
        ("DELETE", ["v1", "chat", "threads", id]) => {
            st.threads.remove(*id);
            Resp::Empty(204)
        }
        ("POST", ["v1", "chat", "threads", _, "cancel"]) => Resp::Empty(204),
        ("POST", ["v1", "chat", "threads", _, "attachments"]) => {
            if raw.len() > 20 << 20 {
                return err(413, "asset_too_large", json!({}));
            }
            Resp::Json(200, json!({ "sha512": nb_store::sha512(raw).to_string() }))
        }
        ("POST", ["v1", "chat", "threads", id, "turns"]) => {
            let id = id.to_string();
            chat_turn(st, &id, &b)
        }
        ("POST", ["v1", "mcp", "oauth", "consent"]) => {
            let approve = b["approve"].as_bool().unwrap_or(false);
            let redirect = if approve { "http://127.0.0.1:9/callback?code=code-de-test&state=s" } else { "http://127.0.0.1:9/callback?error=access_denied&state=s" };
            Resp::Json(200, json!({ "redirect": redirect }))
        }
        ("POST", ["v1", "ai", "reports"]) => {
            const REASONS: [&str; 8] = ["inaccurate", "harmful", "offensive", "sexual", "self_harm", "privacy", "copyright", "other"];
            if !REASONS.contains(&b["reason"].as_str().unwrap_or("")) {
                return err(400, "invalid_request", json!({ "field": "reason" }));
            }
            let key = match b["target"].as_str() {
                Some("chat") => {
                    let tid = b["thread_id"].as_str().unwrap_or("");
                    let Some(t) = st.threads.get(tid) else { return err(404, "not_found", json!({})) };
                    let i = b["turn_index"].as_i64().unwrap_or(-1);
                    if i < 0 || t.turns.get(i as usize).is_none_or(|(r, _)| r != "assistant") {
                        return err(404, "not_found", json!({ "detail": "tour de l'assistant introuvable" }));
                    }
                    format!("chat:{tid}:{i}")
                }
                Some("job") => {
                    let id = b["job_id"].as_str().unwrap_or("");
                    if !st.jobs.contains_key(id) {
                        return err(404, "not_found", json!({}));
                    }
                    format!("job:{id}")
                }
                _ => return err(400, "invalid_request", json!({ "field": "target" })),
            };
            if st.reports.contains(&key) {
                return Resp::Json(200, json!({ "report_id": key, "already_reported": true }));
            }
            if st.report_limit.is_some_and(|l| st.reports.len() >= l) {
                return err(429, "rate_limited", json!({}));
            }
            st.reports.push(key.clone());
            Resp::Json(201, json!({ "report_id": key }))
        }
        ("GET", ["v1", "me", "connected-apps"]) => {
            let all = [("a9a00000-0000-7000-8000-000000000001", "Assistant de bureau", "notes.read transcripts.read")];
            Resp::Json(
                200,
                json!({ "items": all.iter().filter(|a| !st.revoked.iter().any(|r| r == a.0)).map(|a| json!({ "app_id": a.0, "name": a.1, "scopes": a.2, "created_at_ms": 1_700_000_000_000i64, "last_used_ms": null })).collect::<Vec<_>>() }),
            )
        }
        ("DELETE", ["v1", "me", "connected-apps", id]) => {
            st.revoked.push(id.to_string());
            Resp::Empty(204)
        }
        ("POST", ["v1", "assets", "prepare"]) => Resp::Json(200, json!({ "state": "pending" })),
        ("PUT", ["v1", "assets", _]) => Resp::Json(200, json!({ "state": "available" })),
        ("POST", ["v1", "conversions"]) => {
            if !st.conversion {
                return err(503, "converter_unavailable", json!({}));
            }
            let id = st.id("c0f");
            Resp::Json(202, json!({ "job_id": id, "state": "queued" }))
        }
        ("GET", ["v1", "conversions", id]) => Resp::Json(200, json!({ "job_id": id, "state": "succeeded", "result": { "pdf_sha512": "ab".repeat(64) }, "error": null })),
        ("GET", ["v1", "assets", _]) if query.contains("direct=true") => {
            let pdf = crate::templates::template_pdf("points", crate::types::PageSize::A4, false, crate::types::Color(0x1d8582ff)).unwrap_or_default();
            Resp::Bytes(200, "application/pdf", pdf)
        }
        _ => err(404, "not_found", json!({ "path": path })),
    }
}
