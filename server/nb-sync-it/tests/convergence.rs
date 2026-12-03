//! Convergence multi-clients avec de **vrais clients `nb-sync`** (automate `SyncClient` +
//! `nb-store` en mémoire) sur WebSocket face au serveur : 3 appareils de 3 comptes éditent la
//! même note au hasard, avec déconnexions, doublons et ops hors ordre injectés par une seconde
//! connexion brute, et refus définitifs (commentaires trop longs). À la fin, chaque réplique
//! `nb-model` doit avoir exactement l'état que le serveur reconstruit depuis son journal.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use dowze_note_nb_sync_it::*;
use futures::{SinkExt, StreamExt};
use nb_model::op::BODY_TEXT;
use nb_model::prelude::*;
use nb_proto::{Message, OpStatus, WireOp};
use nb_store::{MemStore, Store, UploadState};
use nb_sync::{Output, SyncClient, SyncConfig, SyncEvent};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use tokio_tungstenite::tungstenite::Message as Ws;

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64
}

fn pick<T: Copy>(v: &[T], r: &mut StdRng) -> Option<T> {
    (!v.is_empty()).then(|| v[r.gen_range(0..v.len())])
}

/// Édition aléatoire valide au regard de l'état local (sous-ensemble du générateur de
/// `nb-model/tests/convergence.rs`).
fn random_edit(n: &mut Note, r: &mut StdRng) -> bool {
    let s = n.state();
    let pages: Vec<PageId> = s.pages().map(|p| p.id).collect();
    let mut fields: Vec<EntityId> = s.live_entities().map(|e| e.id).filter(|id| s.text(*id).is_some()).collect();
    fields.push(BODY_TEXT);
    let placed: Vec<EntityId> = s.live_entities().filter(|e| e.placement.is_some()).map(|e| e.id).collect();
    let Some(page) = pick(&pages, r) else {
        n.append_page();
        return false;
    };
    match r.gen_range(0..12) {
        0 => {
            n.append_page();
        }
        1 => {
            n.create_text_block(page, Point::new(10.0, r.gen_range(0.0..600.0)));
        }
        2 => {
            n.create_ink(page, Point::new(r.gen_range(0.0..500.0), r.gen_range(0.0..700.0)), InkProps::default());
        }
        3..=6 => {
            let f = pick(&fields, r).unwrap();
            let words = ["a", "bc", "def", "\n", "ghij", "é", "日本"];
            let len = n.state().text(f).map_or(0, |t| t.len());
            n.insert_text(f, r.gen_range(0..=len), words[r.gen_range(0..words.len())]);
        }
        7 => {
            let f = pick(&fields, r).unwrap();
            let len = n.state().text(f).map_or(0, |t| t.len());
            if len > 0 {
                let s0 = r.gen_range(0..len);
                n.delete_text(f, s0..(s0 + r.gen_range(1..4)).min(len));
            }
        }
        8 => {
            if let Some(e) = pick(&placed, r) {
                n.translate(&[e], r.gen_range(-20.0..20.0), 1.0);
            }
        }
        9 => {
            if let Some(e) = pick(&placed, r) {
                n.set_deleted(vec![DeleteTarget::Entity(e)], r.gen_bool(0.5));
            }
        }
        10 => {
            if let Some(e) = pick(&placed, r) {
                n.commit(Payload::CreateComment(Box::new(CommentProps { anchor: CommentAnchor::Entities(vec![e]), text: "ok".into(), resolved: false })));
            }
        }
        _ => {
            // Refus définitif attendu : commentaire de plus de 256 caractères.
            n.commit(Payload::CreateComment(Box::new(CommentProps { anchor: CommentAnchor::Entities(vec![]), text: "z".repeat(300), resolved: false })));
            return true;
        }
    }
    false
}

#[derive(Default, Debug)]
struct Stats {
    edits: usize,
    invalid: usize,
    disconnects: usize,
    duplicates_ok: usize,
    out_of_order_ok: usize,
    rejected: usize,
    remote_ops: usize,
}

type WsStream = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

struct Device {
    user: User,
    client: SyncClient,
    store: MemStore,
    note: Option<Note>,
    note_id: nb_model::ids::Uuid,
    ws: Option<WsStream>,
    rng: StdRng,
    stats: Stats,
    sent_ops: Vec<Op>,
}

impl Device {
    async fn handle(&mut self, outs: Vec<Output>) {
        let mut queue = outs;
        while !queue.is_empty() {
            let mut next = Vec::new();
            for o in queue {
                match o {
                    Output::Send(b) => {
                        if let Some(ws) = &mut self.ws {
                            if ws.send(Ws::Binary(b.into())).await.is_err() {
                                self.disconnect();
                            }
                        }
                    }
                    Output::Close => self.disconnect(),
                    Output::Event(e) => next.extend(self.on_event(e)),
                }
            }
            queue = next;
        }
    }

    fn on_event(&mut self, e: SyncEvent) -> Vec<Output> {
        match e {
            SyncEvent::NoteOpened { replica, .. } => {
                if self.note.is_none() {
                    self.note = Some(Note::new(NoteHeader { note_id: self.note_id, ..Default::default() }, SiteId(replica)));
                }
            }
            SyncEvent::RemoteOps { ops, .. } => {
                self.stats.remote_ops += ops.len();
                if let Some(n) = &mut self.note {
                    n.receive_all(ops);
                }
            }
            SyncEvent::Acks { acks, .. } => {
                for a in acks {
                    if matches!(a.status, AckStatus::Rejected { retryable: false, .. }) {
                        self.stats.rejected += 1;
                    }
                    if let Some(n) = &mut self.note {
                        n.on_ack(&a);
                    }
                }
            }
            SyncEvent::Error(e) => panic!("erreur de synchronisation : {e}"),
            _ => {}
        }
        Vec::new()
    }

    fn disconnect(&mut self) {
        if self.ws.take().is_some() {
            self.client.on_disconnected(now_ms());
        }
    }

    async fn connect_if_due(&mut self) {
        if self.ws.is_some() {
            return;
        }
        let Some(at) = self.client.reconnect_at() else { return };
        if now_ms() < at {
            return;
        }
        let (ws, _) = tokio_tungstenite::connect_async(format!("ws://{}/v1/sync", self.user.addr)).await.unwrap();
        self.ws = Some(ws);
        let outs = self.client.on_connected(now_ms());
        self.handle(outs).await;
    }

    async fn edit(&mut self) {
        let Some(n) = &mut self.note else { return };
        n.set_time(now_ms());
        for _ in 0..self.rng.gen_range(1..4) {
            if random_edit(n, &mut self.rng) {
                self.stats.invalid += 1;
            }
            self.stats.edits += 1;
        }
        let ops = n.take_outgoing(usize::MAX);
        self.sent_ops.extend(ops.iter().cloned());
        self.store.append_ops(self.note_id, &ops, UploadState::Pending).unwrap();
        let outs = self.client.flush(now_ms(), &mut self.store).unwrap();
        self.handle(outs).await;
    }

    /// Injections par une seconde connexion du même appareil : renvoi d'ops déjà poussées
    /// (doublons) et ops au-delà du rang attendu (`out_of_order`).
    async fn inject(&mut self, raw: &mut RawWs) {
        if self.sent_ops.len() < 3 {
            return;
        }
        let k = self.rng.gen_range(0..self.sent_ops.len() - 1);
        let acked = self.store.pending_ops(self.note_id).unwrap();
        let op = self.sent_ops[k].clone();
        let pending = acked.iter().any(|p| p.id == op.id);
        raw.send(Message::OpsPush { note_id: self.note_id, batch_id: k as u64, ops: vec![WireOp::from_op(&op)] }).await;
        let r = raw.wait_for(|m| matches!(m, Message::OpsResult { batch_id, .. } if *batch_id == k as u64)).await;
        let Message::OpsResult { results, .. } = r.body else { unreachable!() };
        match &results[0].status {
            OpStatus::Duplicate { .. } => self.stats.duplicates_ok += 1,
            // L'op n'avait pas encore été acceptée : soit elle l'est maintenant (acquittée
            // ensuite pour le client par doublon), soit elle arrive avant ses prédécesseurs.
            OpStatus::Accepted { .. } => assert!(pending, "op acceptée deux fois"),
            OpStatus::Rejected { error, .. } if error.code == nb_proto::ErrorCode::OutOfOrder => self.stats.out_of_order_ok += 1,
            OpStatus::Rejected { error, .. } => assert!(!error.retryable || pending, "{error:?}"),
        }
        // Rang très en avant : toujours `out_of_order`, rien n'est consommé.
        let mut far = op.clone();
        far.seq += 10_000;
        far.id.counter += 10_000;
        raw.send(Message::OpsPush { note_id: self.note_id, batch_id: 1_000_000 + k as u64, ops: vec![WireOp::from_op(&far)] }).await;
        let r = raw.wait_for(|m| matches!(m, Message::OpsResult { batch_id, .. } if *batch_id == 1_000_000 + k as u64)).await;
        let Message::OpsResult { results, .. } = r.body else { unreachable!() };
        assert!(matches!(&results[0].status, OpStatus::Rejected { error, .. } if error.code == nb_proto::ErrorCode::OutOfOrder));
        self.stats.out_of_order_ok += 1;
    }
}

async fn run_device(mut d: Device, stop: Arc<AtomicBool>, srv: Arc<Server>, note: uuid::Uuid) -> (Note, Stats) {
    let mut raw: Option<RawWs> = None;
    let mut ticker = tokio::time::interval(Duration::from_millis(50));
    let mut quiet_since: Option<tokio::time::Instant> = None;
    let deadline = tokio::time::Instant::now() + Duration::from_secs(120);
    loop {
        assert!(tokio::time::Instant::now() < deadline, "pas de convergence en 120 s : {:?}", d.stats);
        d.connect_if_due().await;
        let frame = match &mut d.ws {
            Some(ws) => tokio::time::timeout(Duration::from_millis(20), ws.next()).await.ok(),
            None => {
                tokio::time::sleep(Duration::from_millis(20)).await;
                None
            }
        };
        match frame {
            Some(Some(Ok(Ws::Binary(b)))) => {
                let outs = d.client.on_frame(&b, now_ms(), &mut d.store).unwrap();
                d.handle(outs).await;
                continue;
            }
            Some(Some(Ok(Ws::Close(_)))) | Some(None) | Some(Some(Err(_))) => d.disconnect(),
            _ => {}
        }
        ticker.tick().await;
        let outs = d.client.tick(now_ms(), &mut d.store).unwrap();
        d.handle(outs).await;
        if !stop.load(Ordering::Relaxed) {
            if d.note.is_some() && d.ws.is_some() {
                let x: f64 = d.rng.gen();
                if x < 0.03 {
                    d.stats.disconnects += 1;
                    d.disconnect();
                } else if x < 0.07 {
                    if raw.is_none() {
                        let mut c = d.user.raw().await;
                        c.send(Message::NoteOpen { note_id: nb(note), replica_id: None, known_seq: u64::MAX, known_op_count: 0 }).await;
                        c.wait_for(|m| matches!(m, Message::NoteOpened { .. })).await;
                        raw = Some(c);
                    }
                    let mut r = raw.take().unwrap();
                    d.inject(&mut r).await;
                    raw = Some(r);
                } else {
                    d.edit().await;
                }
            }
            continue;
        }
        // Phase de calme : tout est acquitté et la tête du serveur est atteinte.
        let head = srv.count("select head_seq from notes where note_id = $1::text::uuid", note).await;
        let done = d.ws.is_some()
            && d.store.pending_ops(d.note_id).unwrap().is_empty()
            && d.client.known_seq(d.note_id) == head as u64
            && d.note.as_mut().is_some_and(|n| n.outbox().is_empty());
        match (done, quiet_since) {
            (true, None) => quiet_since = Some(tokio::time::Instant::now()),
            (true, Some(t)) if t.elapsed() > Duration::from_millis(500) => break,
            (false, _) => quiet_since = None,
            _ => {}
        }
    }
    if let Some(r) = raw {
        r.close().await;
    }
    (d.note.unwrap(), d.stats)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn three_nb_sync_clients_converge_with_server_log() {
    // Compaction fréquente pour couvrir aussi la base instantanée + queue.
    let srv = Arc::new(Server::start(&[("DOWZE_NOTE_SNAPSHOT_EVERY_OPS", "300")]).await);
    let users = [srv.user("a@example.com").await, srv.user("b@example.com").await, srv.user("c@example.com").await];
    for u in &users {
        srv.set_plan(u.user_id, "study").await; // quotas de commentaires plus larges
    }
    let note = users[0].create_note("Convergence").await;
    users[0].share(note, "b@example.com", "editor").await;
    users[0].share(note, "c@example.com", "editor").await;
    let stop = Arc::new(AtomicBool::new(false));
    let mut tasks = Vec::new();
    for (i, u) in users.iter().enumerate() {
        let mut client = SyncClient::new(SyncConfig::new(nb(u.device_id), "it/1.0.0 (1)", u.access.clone()));
        let store = MemStore::new();
        let outs = client.open_note(nb(note), &store).unwrap();
        assert!(outs.iter().all(|o| !matches!(o, Output::Send(_))));
        let d = Device {
            user: u.clone(),
            client,
            store,
            note: None,
            note_id: nb(note),
            ws: None,
            rng: StdRng::seed_from_u64(0xE5C0 + i as u64),
            stats: Stats::default(),
            sent_ops: Vec::new(),
        };
        tasks.push(tokio::spawn(run_device(d, stop.clone(), srv.clone(), note)));
    }
    let secs: u64 = std::env::var("DOWZE_NOTE_CONVERGENCE_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(10);
    tokio::time::sleep(Duration::from_secs(secs)).await;
    stop.store(true, Ordering::Relaxed);
    let mut results = Vec::new();
    for t in tasks {
        results.push(t.await.unwrap());
    }
    let head = srv.count("select head_seq from notes where note_id = $1::text::uuid", note).await;
    let neutral = srv.count("select count(*) from note_ops where note_id = $1::text::uuid and neutral", note).await;
    let snapshots = srv.count("select count(*) from note_snapshots where note_id = $1::text::uuid", note).await;
    // Le serveur matérialise la note depuis son journal (dernier instantané + queue).
    let r = users[0].req(reqwest::Method::GET, &format!("/v1/notes/{note}/snapshot")).send().await.unwrap();
    assert_eq!(r.status(), 200);
    assert_eq!(r.headers()["dowze-note-up-to-seq"].to_str().unwrap(), head.to_string());
    let server_snapshot = Snapshot::decode(&r.bytes().await.unwrap()).unwrap();
    // Et depuis le journal complet (REST), rejoué par un nouveau client.
    let mut replay = Note::new(NoteHeader::default(), SiteId(9_999));
    let mut after = 0;
    loop {
        let r = users[0].req(reqwest::Method::GET, &format!("/v1/notes/{note}/log?after_seq={after}")).send().await.unwrap();
        let chunk: nb_proto::LogChunk = nb_proto::decode_value(&r.bytes().await.unwrap()).unwrap();
        for o in &chunk.ops {
            replay.receive(o.to_op().unwrap());
        }
        after = chunk.to_seq;
        if after >= chunk.head_seq || chunk.ops.is_empty() {
            break;
        }
    }
    assert_eq!(after, head as u64);
    assert_eq!(replay.state(), &server_snapshot.state, "instantané serveur ≠ rejeu du journal");
    let mut total = Stats::default();
    for (i, (n, s)) in results.iter().enumerate() {
        assert_eq!(n.state(), &server_snapshot.state, "la réplique {i} diverge du journal serveur ({s:?})");
        total.edits += s.edits;
        total.invalid += s.invalid;
        total.disconnects += s.disconnects;
        total.duplicates_ok += s.duplicates_ok;
        total.out_of_order_ok += s.out_of_order_ok;
        total.rejected += s.rejected;
        total.remote_ops += s.remote_ops;
    }
    println!("convergence : head_seq={head}, ops neutres={neutral}, instantanés={snapshots}, {total:?}");
    assert!(head > 300, "trop peu d'ops ({head})");
    assert!(neutral > 0 && total.rejected > 0, "aucun refus définitif exercé");
    assert!(total.disconnects > 0 && total.duplicates_ok > 0 && total.out_of_order_ok > 0, "{total:?}");
    assert!(total.rejected >= neutral as usize, "chaque op neutre du journal est un refus vu par son client");
    assert!(snapshots > 0);
}
