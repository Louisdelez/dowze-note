//! Connexion WebSocket d'un appareil (`/v1/sync`, §5.3–§5.5, §11).
//!
//! Une seule connexion multiplexée par appareil. La tâche de connexion lit les trames, appelle
//! les acteurs de note et pompe les livraisons : fenêtre de 8 livraisons non accusées par note,
//! renvoi à l'identique après 10 s sans `ops.received`, rattrapage depuis la base au-delà de la
//! queue en mémoire, `catch_up_via_rest` au-delà de 5 000 ops.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message as WsMessage, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::Response;
use futures::{SinkExt, StreamExt};
use nb_proto::{DeliveredOp, Envelope, ErrorCode, GoodbyeReason, Message, RevokeReason, SessionLimits};
use tokio::sync::mpsc;
use tokio::time::Instant;
use uuid::Uuid;

use super::hub::{frame, ConnEvent, PushReq, Shared, Subscriber};
use super::wire_err;
use crate::bus::UserEvent;
use crate::util::{from_nb, sign, to_nb, Role};
use crate::AppState;

/// Ops au plus par livraison.
const MAX_OPS_PER_DELIVERY: usize = 512;
/// Octets au plus par livraison.
const MAX_BYTES_PER_DELIVERY: usize = 2 << 20;
/// Taille maximale d'une trame reçue.
pub const MAX_FRAME_BYTES: usize = 8 << 20;

/// Route `GET /v1/sync`.
pub async fn ws_handler(State(st): State<AppState>, ws: WebSocketUpgrade) -> Response {
    ws.max_message_size(MAX_FRAME_BYTES).max_frame_size(MAX_FRAME_BYTES).on_upgrade(move |s| async move {
        st.hub.open_conns.fetch_add(1, Ordering::Relaxed);
        metrics::gauge!("dowze_note_ws_connections").increment(1.0);
        run(st.clone(), s).await;
        metrics::gauge!("dowze_note_ws_connections").decrement(1.0);
        st.hub.open_conns.fetch_sub(1, Ordering::Relaxed);
    })
}

struct Pending {
    from: u64,
    to: u64,
    frame: Vec<u8>,
    sent_at: Instant,
}

struct NoteSub {
    shared: Arc<Shared>,
    role: Role,
    read_only: bool,
    /// Dernier `server_seq` livré (ou connu du client).
    sent: u64,
    pending: BTreeMap<u64, Pending>,
}

struct Conn {
    st: AppState,
    id: u64,
    user: Uuid,
    device: Uuid,
    session: Uuid,
    display_name: String,
    avatar_url: Option<String>,
    out: mpsc::Sender<WsMessage>,
    events_tx: mpsc::Sender<ConnEvent>,
    notes: HashMap<Uuid, NoteSub>,
    next_msg: u64,
    next_delivery: u64,
    library_sent: Option<u64>,
}

impl Conn {
    async fn send(&mut self, reply_to: Option<u64>, body: Message) {
        self.next_msg += 1;
        let _ = self.out.send(WsMessage::Binary(frame(self.next_msg, reply_to, body).into())).await;
    }

    async fn error(&mut self, reply_to: Option<u64>, code: ErrorCode, note: Option<Uuid>) {
        self.send(reply_to, Message::Error { error: wire_err(code), note_id: note.map(to_nb) }).await;
    }

    async fn open_note(&mut self, msg_id: u64, note: Uuid, known_seq: u64) {
        let role = match crate::library::note_role(&self.st.db, self.user, note).await {
            Ok(Some(r)) => r,
            Ok(None) => return self.error(Some(msg_id), ErrorCode::NotFound, Some(note)).await,
            Err(_) => return self.error(Some(msg_id), ErrorCode::ServerBusy, Some(note)).await,
        };
        let sub = Subscriber {
            conn: self.id,
            user: self.user,
            device: self.device,
            display_name: self.display_name.clone(),
            avatar_url: self.avatar_url.clone(),
            role,
            events: self.events_tx.clone(),
        };
        match self.st.hub.open(note, sub, known_seq).await {
            Ok((info, shared)) => {
                let cfg = &self.st.cfg;
                let role = if info.read_only { Role::Viewer } else { info.role };
                self.send(
                    Some(msg_id),
                    Message::NoteOpened {
                        note_id: to_nb(note),
                        replica_id: info.replica_id,
                        role: role.to_proto(),
                        head_seq: info.head_seq,
                        session_limits: SessionLimits { max_live_editors: cfg.max_live_editors, max_live_viewers: cfg.max_live_viewers },
                    },
                )
                .await;
                let sent = if info.catch_up_via_rest {
                    self.error(Some(msg_id), ErrorCode::CatchUpViaRest, Some(note)).await;
                    info.head_seq
                } else {
                    known_seq.min(info.head_seq)
                };
                self.notes.insert(note, NoteSub { shared, role: info.role, read_only: info.read_only, sent, pending: BTreeMap::new() });
                self.pump(note).await;
            }
            Err(e) => {
                let code = match e.code {
                    "not_found" => ErrorCode::NotFound,
                    "note_purged" => ErrorCode::NotePurged,
                    "session_full" => ErrorCode::SessionFull,
                    _ => ErrorCode::ServerBusy,
                };
                if code == ErrorCode::SessionFull {
                    self.send(Some(msg_id), Message::NoteRevoked { note_id: to_nb(note), reason: RevokeReason::SessionFull }).await;
                } else {
                    self.error(Some(msg_id), code, Some(note)).await;
                }
            }
        }
    }

    /// Envoie les livraisons possibles pour une note (fenêtre de flux).
    async fn pump(&mut self, note: Uuid) {
        loop {
            let Some(sub) = self.notes.get(&note) else { return };
            let head = sub.shared.head.load(Ordering::Acquire);
            if sub.pending.len() >= nb_proto::DELIVERY_WINDOW || sub.sent >= head {
                return;
            }
            let from = sub.sent + 1;
            let to = head.min(sub.sent + MAX_OPS_PER_DELIVERY as u64);
            let shared = sub.shared.clone();
            let ops: Vec<DeliveredOp> = match shared.range(from, to) {
                Some(v) => v.iter().filter(|o| o.origin_conn != self.id).map(|o| o.delivered()).collect(),
                None => match super::compact::read_ops(&self.st, note, from - 1, to, MAX_OPS_PER_DELIVERY as i64).await {
                    Ok(v) => v,
                    Err(e) => {
                        tracing::warn!(error = %e, "lecture du journal impossible");
                        return;
                    }
                },
            };
            // Coupe à la taille maximale d'une livraison.
            let mut size = 0usize;
            let mut cut = ops.len();
            for (i, o) in ops.iter().enumerate() {
                size += o.op.bytes.len() + 32;
                if size > MAX_BYTES_PER_DELIVERY && i > 0 {
                    cut = i;
                    break;
                }
            }
            let (ops, to) = if cut < ops.len() {
                let last = ops[cut - 1].server_seq;
                (ops.into_iter().take(cut).collect::<Vec<_>>(), last)
            } else {
                (ops, to)
            };
            let sub = self.notes.get_mut(&note).expect("abonnement");
            sub.sent = to;
            if ops.is_empty() {
                // Plage entièrement composée de nos propres ops (déjà acquittées).
                continue;
            }
            self.next_delivery += 1;
            self.next_msg += 1;
            let delivery_id = self.next_delivery;
            let f = frame(self.next_msg, None, Message::OpsDeliver { note_id: to_nb(note), delivery_id, from_seq: from, to_seq: to, ops });
            sub.pending.insert(delivery_id, Pending { from, to, frame: f.clone(), sent_at: Instant::now() });
            metrics::counter!("dowze_note_deliveries_total").increment(1);
            if self.out.send(WsMessage::Binary(f.into())).await.is_err() {
                return;
            }
        }
    }

    async fn redeliver(&mut self) {
        let now = Instant::now();
        let mut frames = Vec::new();
        for sub in self.notes.values_mut() {
            for p in sub.pending.values_mut() {
                if now.duration_since(p.sent_at) >= Duration::from_millis(nb_proto::REDELIVERY_MS) {
                    p.sent_at = now;
                    frames.push(p.frame.clone());
                }
            }
        }
        for f in frames {
            metrics::counter!("dowze_note_redeliveries_total").increment(1);
            let _ = self.out.send(WsMessage::Binary(f.into())).await;
        }
    }

    async fn library_delta(&mut self) {
        let Some(after) = self.library_sent else { return };
        match crate::library::compute_delta(&self.st.db, self.user, after as i64).await {
            Ok(Some(d)) => {
                if d.to_seq as u64 <= after {
                    return;
                }
                let (upserts, removals) = crate::library::delta_to_proto(&d);
                self.library_sent = Some(d.to_seq as u64);
                self.send(None, Message::LibraryDelta { from_seq: d.from_seq as u64, to_seq: d.to_seq as u64, upserts, removals }).await;
            }
            Ok(None) => {
                if let Ok(seq) = sqlx::query_scalar::<_, i64>("select library_seq from users where user_id = $1").bind(self.user).fetch_one(&self.st.db).await {
                    self.library_sent = Some(seq as u64);
                }
                self.send(None, Message::LibraryResync).await;
            }
            Err(e) => tracing::warn!(error = %e, "delta de bibliothèque impossible"),
        }
    }

    /// Traite une trame du client ; `false` pour fermer.
    async fn on_frame(&mut self, env: Envelope) -> bool {
        let id = env.msg_id;
        match env.body {
            Message::Ping => self.send(Some(id), Message::Pong).await,
            Message::Pong => {}
            Message::NoteOpen { note_id, known_seq, .. } => self.open_note(id, from_nb(note_id), known_seq).await,
            Message::NoteClose { note_id } => {
                let n = from_nb(note_id);
                if self.notes.remove(&n).is_some() {
                    self.st.hub.close(n, self.id).await;
                }
            }
            Message::OpsPush { note_id, batch_id, ops } => {
                let n = from_nb(note_id);
                let Some(sub) = self.notes.get(&n) else {
                    self.error(Some(id), ErrorCode::NotFound, Some(n)).await;
                    return true;
                };
                let role = if sub.read_only { Role::Viewer } else { sub.role };
                let size: usize = ops.iter().map(|o| o.bytes.len()).sum();
                if size > nb_proto::MAX_BATCH_BYTES {
                    self.error(Some(id), ErrorCode::OpTooLarge, Some(n)).await;
                    return true;
                }
                let req = PushReq { conn: self.id, user: self.user, device: Some(self.device), role, replica: None, ops };
                match self.st.hub.push(n, req).await {
                    Ok(out) => {
                        // Nos propres ops acceptées ne nous sont pas relivrées (filtre par connexion
                        // d'origine dans `pump`).
                        self.send(Some(id), Message::OpsResult { note_id, batch_id, results: out.results, head_seq: out.head_seq }).await;
                        self.pump(n).await;
                    }
                    Err(_) => self.error(Some(id), ErrorCode::ServerBusy, Some(n)).await,
                }
            }
            Message::OpsReceived { note_id, delivery_id, up_to_seq } => {
                let n = from_nb(note_id);
                if let Some(sub) = self.notes.get_mut(&n) {
                    sub.pending.remove(&delivery_id);
                    sub.pending.retain(|_, p| p.to > up_to_seq || p.from > up_to_seq);
                }
                self.pump(n).await;
            }
            Message::OpsTransient { note_id, ops } => {
                let n = from_nb(note_id);
                if self.notes.contains_key(&n) {
                    self.st.hub.transient(n, self.id, ops).await;
                }
            }
            Message::PresenceSet { note_id, state } => {
                let n = from_nb(note_id);
                if self.notes.contains_key(&n) {
                    self.st.hub.presence(n, self.id, state).await;
                }
            }
            Message::LibraryWatch { after_seq } => {
                self.library_sent = Some(after_seq);
                self.library_delta().await;
            }
            Message::LibraryMutate { mutations } => match crate::library::apply_mutations(&self.st, self.user, mutations).await {
                Ok((results, seq)) => self.send(Some(id), Message::LibraryMutateResult { results, seq: seq as u64 }).await,
                Err(e) => {
                    let code = if e.code == "invalid_request" { ErrorCode::InvalidRequest } else { ErrorCode::ServerBusy };
                    self.error(Some(id), code, None).await
                }
            },
            Message::Hello { .. } => {
                self.goodbye(GoodbyeReason::ProtocolError).await;
                return false;
            }
            _ => {
                self.error(Some(id), ErrorCode::InvalidRequest, None).await;
            }
        }
        true
    }

    async fn on_event(&mut self, ev: ConnEvent) {
        match ev {
            ConnEvent::Head(n) => self.pump(n).await,
            ConnEvent::Send(m) => self.send(None, m).await,
            ConnEvent::Revoked(n, reason) => {
                self.notes.remove(&n);
                self.send(None, Message::NoteRevoked { note_id: to_nb(n), reason }).await;
            }
            ConnEvent::Role(n, role, read_only) => {
                let head = if let Some(sub) = self.notes.get_mut(&n) {
                    sub.role = role;
                    sub.read_only = read_only;
                    sub.shared.head.load(Ordering::Acquire)
                } else {
                    return;
                };
                let replica = sqlx::query_scalar::<_, i32>("select replica_id from replicas where note_id = $1 and device_id = $2")
                    .bind(n)
                    .bind(self.device)
                    .fetch_optional(&self.st.db)
                    .await
                    .ok()
                    .flatten()
                    .unwrap_or(0) as u16;
                let cfg = &self.st.cfg;
                let limits = SessionLimits { max_live_editors: cfg.max_live_editors, max_live_viewers: cfg.max_live_viewers };
                let r = if read_only { Role::Viewer } else { role };
                self.send(None, Message::NoteOpened { note_id: to_nb(n), replica_id: replica, role: r.to_proto(), head_seq: head, session_limits: limits }).await;
            }
        }
    }

    async fn goodbye(&mut self, reason: GoodbyeReason) {
        let resume = (reason == GoodbyeReason::Draining).then(|| {
            let body = format!("{}.{}.{}", self.user, self.device, self.st.clock.now_ms());
            format!("{body}.{}", sign(&self.st.cfg.signing_secret, &body))
        });
        let reconnect = (reason == GoodbyeReason::Draining).then_some(500);
        self.send(None, Message::Goodbye { reason, resume_token: resume, reconnect_after_ms: reconnect }).await;
    }
}

async fn read_hello(socket: &mut futures::stream::SplitStream<WebSocket>) -> Option<Envelope> {
    let msg = tokio::time::timeout(Duration::from_secs(10), socket.next()).await.ok()??.ok()?;
    match msg {
        WsMessage::Binary(b) => nb_proto::decode(&b).ok(),
        _ => None,
    }
}

async fn run(st: AppState, socket: WebSocket) {
    let (mut sink, mut stream) = socket.split();
    let (out_tx, mut out_rx) = mpsc::channel::<WsMessage>(2048);
    let writer = tokio::spawn(async move {
        while let Some(m) = out_rx.recv().await {
            let close = matches!(m, WsMessage::Close(_));
            if sink.send(m).await.is_err() || close {
                break;
            }
        }
        let _ = sink.close().await;
    });
    let close_with = |out: mpsc::Sender<WsMessage>, reason: GoodbyeReason| async move {
        let f = frame(1, None, Message::Goodbye { reason, resume_token: None, reconnect_after_ms: None });
        let _ = out.send(WsMessage::Binary(f.into())).await;
        let _ = out.send(WsMessage::Close(None)).await;
    };

    // ---- hello
    let Some(hello) = read_hello(&mut stream).await else {
        close_with(out_tx, GoodbyeReason::ProtocolError).await;
        let _ = writer.await;
        return;
    };
    let Message::Hello { protocol, access_token, device_id, client, .. } = hello.body else {
        close_with(out_tx, GoodbyeReason::ProtocolError).await;
        let _ = writer.await;
        return;
    };
    if protocol != nb_proto::PROTOCOL_VERSION {
        close_with(out_tx, GoodbyeReason::ClientOutdated).await;
        let _ = writer.await;
        return;
    }
    if crate::middleware::client_outdated(&st, &client).is_some() {
        close_with(out_tx, GoodbyeReason::ClientOutdated).await;
        let _ = writer.await;
        return;
    }
    let auth = match crate::auth::authenticate(&st, &access_token).await {
        Ok(a) => a,
        Err(_) => {
            close_with(out_tx, GoodbyeReason::AuthExpired).await;
            let _ = writer.await;
            return;
        }
    };
    let device = from_nb(device_id);
    let dev_ok: Option<(Option<i64>,)> = sqlx::query_as("select revoked_at_ms from devices where device_id = $1 and user_id = $2")
        .bind(device)
        .bind(auth.user_id)
        .fetch_optional(&st.db)
        .await
        .ok()
        .flatten();
    if !matches!(dev_ok, Some((None,))) {
        close_with(out_tx, GoodbyeReason::AuthExpired).await;
        let _ = writer.await;
        return;
    }
    let _ = sqlx::query("update devices set last_seen_ms = $2 where device_id = $1").bind(device).bind(st.clock.now_ms()).execute(&st.db).await;
    let profile: (String, Option<String>) = sqlx::query_as("select display_name, avatar_url from users where user_id = $1")
        .bind(auth.user_id)
        .fetch_one(&st.db)
        .await
        .unwrap_or_default();

    let conn_id = st.hub.next_conn_id();
    let (events_tx, mut events_rx) = mpsc::channel::<ConnEvent>(4096);
    let (user_tx, mut user_rx) = mpsc::channel::<UserEvent>(256);
    st.bus.dispatcher().subscribe_user(auth.user_id, conn_id, user_tx);
    let mut drain_rx = st.hub.drain.subscribe();
    let mut c = Conn {
        st: st.clone(),
        id: conn_id,
        user: auth.user_id,
        device,
        session: auth.session_id,
        display_name: profile.0,
        avatar_url: profile.1,
        out: out_tx.clone(),
        events_tx,
        notes: HashMap::new(),
        next_msg: 0,
        next_delivery: 0,
        library_sent: None,
    };
    c.send(
        Some(hello.msg_id),
        Message::Welcome {
            session_id: to_nb(auth.session_id),
            heartbeat_ms: nb_proto::HEARTBEAT_MS,
            max_frame_bytes: MAX_FRAME_BYTES as u64,
            server_time_ms: st.clock.now_ms(),
        },
    )
    .await;

    let mut tick = tokio::time::interval(Duration::from_secs(1));
    let mut last_seen = Instant::now();
    let heartbeat_timeout = Duration::from_millis(nb_proto::HEARTBEAT_MS * nb_proto::MISSED_HEARTBEATS as u64);
    loop {
        tokio::select! {
            m = stream.next() => {
                let Some(Ok(m)) = m else { break };
                last_seen = Instant::now();
                match m {
                    WsMessage::Binary(b) => match nb_proto::decode(&b) {
                        Ok(env) => {
                            if !c.on_frame(env).await {
                                break;
                            }
                        }
                        Err(_) => {
                            c.goodbye(GoodbyeReason::ProtocolError).await;
                            break;
                        }
                    },
                    WsMessage::Close(_) => break,
                    _ => {}
                }
            }
            Some(ev) = events_rx.recv() => c.on_event(ev).await,
            Some(ev) = user_rx.recv() => match ev {
                UserEvent::Library { .. } => c.library_delta().await,
                UserEvent::LibraryResync => c.send(None, Message::LibraryResync).await,
                UserEvent::Entitlements { json } => c.send(None, Message::EntitlementsChanged { json }).await,
                UserEvent::Notify { json } => c.send(None, Message::Notify { json }).await,
                UserEvent::SessionRevoked { session_id } => {
                    if session_id == c.session {
                        c.goodbye(GoodbyeReason::AuthExpired).await;
                        break;
                    }
                }
            },
            _ = tick.tick() => {
                if last_seen.elapsed() > heartbeat_timeout {
                    break;
                }
                c.redeliver().await;
                let notes: Vec<Uuid> = c.notes.keys().copied().collect();
                for n in notes {
                    c.pump(n).await;
                }
            }
            _ = drain_rx.recv() => {
                c.goodbye(GoodbyeReason::Draining).await;
                break;
            }
        }
    }
    let notes: Vec<Uuid> = c.notes.keys().copied().collect();
    for n in notes {
        st.hub.close(n, conn_id).await;
    }
    st.bus.dispatcher().unsubscribe_user(c.user, conn_id);
    let _ = out_tx.send(WsMessage::Close(None)).await;
    drop(c);
    drop(out_tx);
    let _ = writer.await;
}
