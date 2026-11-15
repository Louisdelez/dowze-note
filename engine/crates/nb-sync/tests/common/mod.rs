//! Serveur de test en mémoire qui applique les règles de `api-serveur.md` §5.5.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use nb_model::ids::{OpId, SiteId, Uuid};
use nb_model::op::{Op, Payload};
use nb_model::prelude::*;
use nb_proto::*;
use nb_store::{MemStore, Store, UploadState};
use nb_sync::{Output, SyncClient, SyncConfig, SyncEvent};

#[derive(Default)]
pub struct ServerNote {
    pub log: Vec<DeliveredOp>,
    pub by_id: BTreeMap<OpId, (u64, i64)>,
    pub expected: BTreeMap<u16, u32>,
    pub replicas: BTreeMap<Uuid, u16>,
    pub subscribers: BTreeSet<usize>,
}

#[derive(Default)]
pub struct FakeServer {
    pub notes: BTreeMap<NoteId, ServerNote>,
    pub devices: BTreeMap<usize, Uuid>,
    pub time: i64,
    next_msg: u64,
    next_delivery: u64,
    /// Ops à refuser définitivement.
    pub reject: BTreeSet<OpId>,
    /// Ops à refuser une fois (réessayable).
    pub retry_once: BTreeMap<OpId, Option<u64>>,
    /// Résultats perdus (le serveur accepte mais la réponse n'arrive pas).
    pub drop_results: bool,
    pub catch_up_threshold: u64,
    pub mutations: BTreeSet<Uuid>,
    pub reject_mutation: BTreeSet<Uuid>,
    pub retry_mutation_once: BTreeSet<Uuid>,
    pub received_acks: Vec<(usize, NoteId, u64)>,
    pub library_seq: u64,
}

impl FakeServer {
    pub fn new() -> Self {
        FakeServer { catch_up_threshold: CATCH_UP_VIA_REST_OPS, time: 1_000, ..Default::default() }
    }

    fn env(&mut self, body: Message) -> Vec<u8> {
        self.next_msg += 1;
        encode(&Envelope { msg_id: self.next_msg, reply_to: None, body })
    }

    pub fn disconnect(&mut self, conn: usize) {
        for n in self.notes.values_mut() {
            n.subscribers.remove(&conn);
        }
    }

    pub fn log_chunk(&self, note: NoteId, after: u64) -> LogChunk {
        let n = &self.notes[&note];
        let ops: Vec<DeliveredOp> = n.log.iter().filter(|d| d.server_seq > after).cloned().collect();
        LogChunk { note_id: note, from_seq: after + 1, to_seq: n.log.len() as u64, head_seq: n.log.len() as u64, ops, snapshot: None }
    }

    fn append(&mut self, note: NoteId, op: WireOp) -> DeliveredOp {
        self.time += 1;
        let n = self.notes.entry(note).or_default();
        let server_seq = n.log.len() as u64 + 1;
        n.by_id.insert(op.id, (server_seq, self.time));
        n.expected.insert(op.id.site.0, op.seq + 1);
        let d = DeliveredOp { server_seq, server_time_ms: self.time, op };
        n.log.push(d.clone());
        d
    }

    /// Traite une trame du client `conn` ; renvoie les trames pour chaque connexion.
    pub fn handle(&mut self, conn: usize, bytes: &[u8]) -> Vec<(usize, Vec<u8>)> {
        let env = decode(bytes).expect("trame client valide");
        let mut out = Vec::new();
        match env.body {
            Message::Hello { device_id, .. } => {
                self.devices.insert(conn, device_id);
                let w = self.env(Message::Welcome { session_id: Uuid(conn as u128), heartbeat_ms: 25_000, max_frame_bytes: 8 << 20, server_time_ms: self.time });
                out.push((conn, w));
            }
            Message::Ping => {
                let p = self.env(Message::Pong);
                out.push((conn, p));
            }
            Message::NoteOpen { note_id, known_seq, .. } => {
                let device = self.devices[&conn];
                let n = self.notes.entry(note_id).or_default();
                let next = n.replicas.len() as u16 + 1;
                let replica = *n.replicas.entry(device).or_insert(next);
                n.subscribers.insert(conn);
                let head = n.log.len() as u64;
                let missing: Vec<DeliveredOp> = n.log.iter().filter(|d| d.server_seq > known_seq).cloned().collect();
                let opened = self.env(Message::NoteOpened {
                    note_id,
                    replica_id: replica,
                    role: Role::Owner,
                    head_seq: head,
                    session_limits: SessionLimits { max_live_editors: 50, max_live_viewers: 200 },
                });
                out.push((conn, opened));
                if head - known_seq.min(head) > self.catch_up_threshold {
                    let e = self.env(Message::Error { error: WireError { code: ErrorCode::CatchUpViaRest, retryable: true, retry_after_ms: None }, note_id: Some(note_id) });
                    out.push((conn, e));
                } else if !missing.is_empty() {
                    self.next_delivery += 1;
                    let d = self.next_delivery;
                    let m = self.env(Message::OpsDeliver { note_id, delivery_id: d, from_seq: known_seq + 1, to_seq: head, ops: missing });
                    out.push((conn, m));
                }
            }
            Message::NoteClose { note_id } => {
                if let Some(n) = self.notes.get_mut(&note_id) {
                    n.subscribers.remove(&conn);
                }
            }
            Message::OpsPush { note_id, batch_id, ops } => {
                let mut results = Vec::new();
                let mut delivered = Vec::new();
                let mut stop = false;
                for w in ops {
                    let n = self.notes.entry(note_id).or_default();
                    if let Some((s, t)) = n.by_id.get(&w.id).copied() {
                        results.push(OpResult { op_id: w.id, status: OpStatus::Duplicate { server_seq: s, server_time_ms: t } });
                        continue;
                    }
                    let expected = n.expected.get(&w.id.site.0).copied().unwrap_or(1);
                    if stop || w.seq != expected {
                        stop = true;
                        results.push(OpResult {
                            op_id: w.id,
                            status: OpStatus::Rejected { error: WireError { code: ErrorCode::OutOfOrder, retryable: true, retry_after_ms: Some(0) }, expected_seq: Some(expected) },
                        });
                        continue;
                    }
                    if let Some(after) = self.retry_once.remove(&w.id) {
                        stop = true;
                        results.push(OpResult {
                            op_id: w.id,
                            status: OpStatus::Rejected { error: WireError { code: ErrorCode::ServerBusy, retryable: true, retry_after_ms: after }, expected_seq: None },
                        });
                        continue;
                    }
                    if self.reject.contains(&w.id) {
                        // Règle 3 : rang consommé, op neutre diffusée aux pairs.
                        let mut op = w.to_op().unwrap();
                        op.payload = Payload::Neutralized;
                        let d = self.append(note_id, WireOp::from_op(&op));
                        let n = self.notes.get_mut(&note_id).unwrap();
                        n.by_id.remove(&w.id);
                        let _ = d;
                        delivered.push(n.log.last().unwrap().clone());
                        results.push(OpResult {
                            op_id: w.id,
                            status: OpStatus::Rejected { error: WireError { code: ErrorCode::InvalidOp, retryable: false, retry_after_ms: None }, expected_seq: None },
                        });
                        continue;
                    }
                    let d = self.append(note_id, w.clone());
                    results.push(OpResult { op_id: w.id, status: OpStatus::Accepted { server_seq: d.server_seq, server_time_ms: d.server_time_ms } });
                    delivered.push(d);
                }
                let head = self.notes[&note_id].log.len() as u64;
                if !self.drop_results {
                    let r = self.env(Message::OpsResult { note_id, batch_id, results, head_seq: head });
                    out.push((conn, r));
                }
                if !delivered.is_empty() {
                    let subs: Vec<usize> = self.notes[&note_id].subscribers.iter().copied().filter(|c| *c != conn).collect();
                    for c in subs {
                        self.next_delivery += 1;
                        let d = self.next_delivery;
                        let m = self.env(Message::OpsDeliver {
                            note_id,
                            delivery_id: d,
                            from_seq: delivered[0].server_seq,
                            to_seq: delivered.last().unwrap().server_seq,
                            ops: delivered.clone(),
                        });
                        out.push((c, m));
                    }
                }
            }
            Message::OpsReceived { note_id, up_to_seq, .. } => self.received_acks.push((conn, note_id, up_to_seq)),
            Message::OpsTransient { note_id, ops } => {
                let subs: Vec<usize> = self.notes.get(&note_id).map(|n| n.subscribers.iter().copied().filter(|c| *c != conn).collect()).unwrap_or_default();
                for c in subs {
                    let m = self.env(Message::OpsTransient { note_id, ops: ops.clone() });
                    out.push((c, m));
                }
            }
            Message::PresenceSet { note_id, state } => {
                let subs: Vec<usize> = self.notes.get(&note_id).map(|n| n.subscribers.iter().copied().filter(|c| *c != conn).collect()).unwrap_or_default();
                for c in subs {
                    let peers = vec![Peer { replica_id: 1, user_id: Uuid(7), display_name: "Ada".into(), avatar_url: None, color: 0xff0000ff, role: Role::Editor, state: state.clone(), idle: false }];
                    let m = self.env(Message::PresencePeers { note_id, peers });
                    out.push((c, m));
                }
            }
            Message::LibraryWatch { after_seq } => {
                // Bibliothèque minimale : l'espace privé du compte (séquence 1 au moins).
                self.library_seq = self.library_seq.max(1);
                if after_seq < self.library_seq {
                    let upserts = vec![LibraryItem::Workspace { workspace_id: PRIVATE_WS, private: true, name: "Privé".into() }];
                    let m = self.env(Message::LibraryDelta { from_seq: after_seq + 1, to_seq: self.library_seq, upserts, removals: Vec::new() });
                    out.push((conn, m));
                }
            }
            Message::LibraryMutate { mutations } => {
                let mut results = Vec::new();
                for m in mutations {
                    let status = if self.reject_mutation.contains(&m.mutation_id) {
                        MutationStatus::Rejected(WireError { code: ErrorCode::Forbidden, retryable: false, retry_after_ms: None })
                    } else if self.retry_mutation_once.remove(&m.mutation_id) {
                        MutationStatus::Rejected(WireError { code: ErrorCode::ConflictRetry, retryable: true, retry_after_ms: Some(2_000) })
                    } else if !self.mutations.insert(m.mutation_id) {
                        MutationStatus::AlreadyApplied
                    } else {
                        self.library_seq += 1;
                        MutationStatus::Applied
                    };
                    results.push(MutationResult { mutation_id: m.mutation_id, status });
                }
                let r = self.env(Message::LibraryMutateResult { results, seq: self.library_seq });
                out.push((conn, r));
            }
            _ => {}
        }
        out
    }
}

/// Espace privé du compte de test côté serveur.
pub const PRIVATE_WS: Uuid = Uuid(0xAAAA_0000);

/// Un appareil : client, stockage, note en mémoire.
pub struct Device {
    pub conn: usize,
    pub client: SyncClient,
    pub store: MemStore,
    pub note: Option<Note>,
    pub note_id: NoteId,
    pub events: Vec<SyncEvent>,
    pub online: bool,
    pub now: i64,
}

impl Device {
    pub fn new(conn: usize, note_id: NoteId) -> Self {
        let cfg = SyncConfig::new(Uuid(1000 + conn as u128), "test/0.1 (1)", "jeton");
        Device { conn, client: SyncClient::new(cfg), store: MemStore::new(), note: None, note_id, events: Vec::new(), online: false, now: 1_000 }
    }

    /// Écrit les ops locales de la note dans le stockage (journal) puis pousse.
    pub fn commit(&mut self, f: impl FnOnce(&mut Note)) -> Vec<Vec<u8>> {
        let note = self.note.as_mut().expect("note ouverte");
        f(note);
        let ops = note.take_outgoing(usize::MAX);
        self.store.append_ops(self.note_id, &ops, UploadState::Pending).unwrap();
        let out = self.client.flush(self.now, &mut self.store).unwrap();
        self.process(out)
    }

    /// Traite des sorties : renvoie les trames, applique les événements à la note.
    pub fn process(&mut self, outs: Vec<Output>) -> Vec<Vec<u8>> {
        let mut frames = Vec::new();
        for o in outs {
            match o {
                Output::Send(b) => frames.push(b),
                Output::Close => {
                    if std::env::var("NB_SYNC_DEBUG").is_ok() {
                        eprintln!("fermeture appareil {} à {}", self.conn, self.now);
                    }
                    self.online = false
                }
                Output::Event(e) => {
                    match &e {
                        SyncEvent::NoteOpened { replica, note, .. } if self.note.is_none() && *note == self.note_id => {
                            let mut n = self.store.open_note(self.note_id, SiteId(*replica)).unwrap();
                            n.set_time(self.now);
                            self.note = Some(n);
                        }
                        SyncEvent::Resited { replica, note, .. } if *note == self.note_id => {
                            let mut n = self.store.open_note(self.note_id, SiteId(*replica)).unwrap();
                            n.set_time(self.now);
                            self.note = Some(n);
                        }
                        SyncEvent::SnapshotLoaded { .. } => {
                            // Base remplacée : rouvrir depuis le stockage.
                            let site = self.note.as_ref().map(|n| n.site()).unwrap_or(SiteId(self.conn as u16 + 1));
                            let mut n = self.store.open_note(self.note_id, site).unwrap();
                            n.set_time(self.now);
                            self.note = Some(n);
                        }
                        SyncEvent::RemoteOps { ops, .. } => {
                            if let Some(n) = self.note.as_mut() {
                                n.receive_all(ops.clone());
                            }
                        }
                        SyncEvent::Acks { acks, .. } => {
                            if let Some(n) = self.note.as_mut() {
                                for a in acks {
                                    n.on_ack(a);
                                }
                            }
                        }
                        SyncEvent::Transient { ops, .. } => {
                            if let Some(n) = self.note.as_mut() {
                                for op in ops {
                                    n.receive(op.clone());
                                }
                            }
                        }
                        _ => {}
                    }
                    self.events.push(e);
                }
            }
        }
        frames
    }
}

/// Réseau synchrone : achemine les trames jusqu'au repos.
pub struct Net {
    pub server: FakeServer,
    pub devices: Vec<Device>,
}

impl Net {
    pub fn new(n: usize, note_id: NoteId) -> Self {
        Net { server: FakeServer::new(), devices: (0..n).map(|i| Device::new(i, note_id)).collect() }
    }

    pub fn connect(&mut self, i: usize) {
        let d = &mut self.devices[i];
        d.online = true;
        let out = d.client.on_connected(d.now);
        let mut frames = d.process(out);
        let o = d.client.open_note(d.note_id, &d.store).unwrap();
        frames.extend(d.process(o));
        self.deliver(i, frames);
    }

    pub fn disconnect(&mut self, i: usize) {
        let d = &mut self.devices[i];
        d.online = false;
        d.client.on_disconnected(d.now);
        self.server.disconnect(i);
    }

    /// Envoie les trames de `from` au serveur, puis les réponses, jusqu'au repos.
    pub fn deliver(&mut self, from: usize, frames: Vec<Vec<u8>>) {
        let mut queue: Vec<(usize, Vec<u8>)> = frames.into_iter().map(|f| (from, f)).collect();
        while !queue.is_empty() {
            let (c, f) = queue.remove(0);
            if !self.devices[c].online {
                continue;
            }
            for (to, frame) in self.server.handle(c, &f) {
                let d = &mut self.devices[to];
                if !d.online {
                    continue;
                }
                let out = d.client.on_frame(&frame, d.now, &mut d.store).unwrap();
                let replies = d.process(out);
                queue.extend(replies.into_iter().map(|r| (to, r)));
            }
        }
    }

    pub fn commit(&mut self, i: usize, f: impl FnOnce(&mut Note)) {
        let frames = self.devices[i].commit(f);
        if self.devices[i].online {
            self.deliver(i, frames);
        }
    }

    pub fn tick(&mut self, i: usize, now: i64) {
        let d = &mut self.devices[i];
        d.now = now;
        let out = d.client.tick(now, &mut d.store).unwrap();
        let frames = d.process(out);
        self.deliver(i, frames);
    }

    /// État de référence : rejeu du journal du serveur.
    pub fn server_state(&self, note: NoteId) -> NoteState {
        let mut n = Note::new(NoteHeader::default(), SiteId(9999));
        let ops: Vec<Op> = self.server.notes[&note].log.iter().map(|d| d.to_op().unwrap()).collect();
        n.receive_all(ops);
        n.state().clone()
    }
}
