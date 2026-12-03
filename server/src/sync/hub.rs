//! Acteur par note : seul écrivain du journal d'une note sur ce nœud.
//!
//! * Il valide les ops (§5.5 règle 10), attribue `server_seq` (sans trou) et `server_time_ms`
//!   (non décroissant), enregistre le rang `seq` des ops refusées définitivement en y mettant
//!   une op neutre, et regroupe les écritures des commandes en attente dans **une** transaction
//!   (validation groupée).
//! * Il garde en mémoire la queue récente du journal ([`Shared`]) pour les livraisons et
//!   prévient les connexions abonnées.
//! * Il gère la présence (regroupement 100 ms, inactivité 60 s), les ops transitoires, les
//!   limites de session, les révocations, et déclenche la compaction.
//!
//! Un acteur sans abonné ni commande depuis 60 s se termine ; l'unicité de l'acteur d'une note
//! est garantie par la table [`Hub::notes`] (et, entre nœuds, par le hachage de `note_id`,
//! ADR-010 ; la clé primaire `(note_id, server_seq)` reste le garde-fou).

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, Weak};
use std::time::Duration;

use dashmap::DashMap;
use nb_model::ids::{OpId, SiteId};
use nb_model::op::{Op, Payload};
use nb_proto::{
    DeliveredOp, ErrorCode, Envelope, Message, OpResult, OpStatus, Peer, PresenceState, RevokeReason, WireError, WireOp,
};
use parking_lot::RwLock;
use tokio::sync::{broadcast, mpsc, oneshot};
use uuid::Uuid;

use super::validate::{asset_refs, comment_effect, comment_key, mentions, server_only, CommentEffect, MAX_COMMENT_CHARS};
use super::wire_err;
use crate::bus::{BusEvent, NoteEvent, UserEvent};
use crate::error::{ApiError, ApiResult};
use crate::util::{to_nb, Role};
use crate::{AppInner, AppState};

/// Réplica réservé aux ops du serveur.
pub const SERVER_REPLICA: u16 = u16::MAX;
/// Ops gardées en mémoire par note pour les livraisons.
const RECENT_OPS: usize = 20_000;
/// Délai d'inactivité avant arrêt d'un acteur.
const IDLE_SHUTDOWN: Duration = Duration::from_secs(60);
/// Commandes regroupées au plus dans une transaction.
const MAX_GROUP: usize = 256;

/// Op journalisée.
#[derive(Debug)]
pub struct LoggedOp {
    /// Rang serveur.
    pub server_seq: u64,
    /// Horodatage serveur.
    pub server_time_ms: i64,
    /// Op telle que reçue (identifiant, rang, octets).
    pub op: WireOp,
    /// Connexion d'origine (0 = REST ou serveur).
    pub origin_conn: u64,
}

impl LoggedOp {
    /// Forme livrée.
    pub fn delivered(&self) -> DeliveredOp {
        DeliveredOp { server_seq: self.server_seq, server_time_ms: self.server_time_ms, op: self.op.clone() }
    }
}

/// Queue récente du journal (partagée en lecture avec les connexions).
#[derive(Default)]
pub struct Recent {
    /// Rang serveur de la première op gardée.
    pub first: u64,
    /// Ops `first..`.
    pub ops: VecDeque<Arc<LoggedOp>>,
}

/// État partagé d'une note.
#[derive(Default)]
pub struct Shared {
    /// Dernier `server_seq` validé.
    pub head: AtomicU64,
    /// Queue récente.
    pub recent: RwLock<Recent>,
}

impl Shared {
    /// Ops `from..=to` si elles sont toutes en mémoire.
    pub fn range(&self, from: u64, to: u64) -> Option<Vec<Arc<LoggedOp>>> {
        let r = self.recent.read();
        if r.ops.is_empty() || from < r.first || to >= r.first + r.ops.len() as u64 {
            return None;
        }
        let s = (from - r.first) as usize;
        let e = (to - r.first) as usize;
        Some(r.ops.range(s..=e).cloned().collect())
    }
}

/// Événement envoyé par un acteur à une connexion.
#[derive(Debug)]
pub enum ConnEvent {
    /// La tête du journal a avancé.
    Head(Uuid),
    /// Message prêt à envoyer.
    Send(Message),
    /// Accès retiré : l'abonnement est fermé côté serveur.
    Revoked(Uuid, RevokeReason),
    /// Rôle modifié.
    Role(Uuid, Role, bool),
}

/// Abonné.
#[derive(Clone)]
pub struct Subscriber {
    /// Connexion.
    pub conn: u64,
    /// Utilisateur.
    pub user: Uuid,
    /// Appareil.
    pub device: Uuid,
    /// Nom affiché.
    pub display_name: String,
    /// Avatar.
    pub avatar_url: Option<String>,
    /// Rôle.
    pub role: Role,
    /// Canal vers la connexion.
    pub events: mpsc::Sender<ConnEvent>,
}

/// Réponse à `note.open`.
#[derive(Debug, Clone)]
pub struct OpenInfo {
    /// Réplica.
    pub replica_id: u16,
    /// Rôle (après limites de session).
    pub role: Role,
    /// Lecture seule imposée par les limites.
    pub read_only: bool,
    /// Tête.
    pub head_seq: u64,
    /// Rattrapage à faire par REST.
    pub catch_up_via_rest: bool,
}

/// Demande d'envoi d'ops.
pub struct PushReq {
    /// Connexion (0 = REST).
    pub conn: u64,
    /// Utilisateur.
    pub user: Uuid,
    /// Appareil.
    pub device: Option<Uuid>,
    /// Rôle effectif.
    pub role: Role,
    /// Réplica annoncé (REST) ; sinon celui de l'appareil.
    pub replica: Option<u16>,
    /// Ops.
    pub ops: Vec<WireOp>,
}

/// Résultat d'un envoi.
pub struct PushOutcome {
    /// Résultats par op.
    pub results: Vec<OpResult>,
    /// Tête après validation.
    pub head_seq: u64,
}

enum Cmd {
    Open { sub: Subscriber, known_seq: u64, reply: oneshot::Sender<ApiResult<OpenInfo>> },
    Close { conn: u64 },
    Push { req: PushReq, reply: oneshot::Sender<ApiResult<PushOutcome>> },
    Replica { device: Uuid, user: Uuid, allow_zero: bool, reply: oneshot::Sender<ApiResult<u16>> },
    Transient { conn: u64, ops: Vec<WireOp> },
    Presence { conn: u64, state: PresenceState },
    Event(NoteEvent),
    ServerOps { build: ServerBuild, reply: oneshot::Sender<ApiResult<Vec<(OpId, u64)>>> },
}

/// Construction d'ops du serveur (réplica 65535) sur une note `nb-model` préparée : les ops
/// produites ne peuvent référencer que des entités qu'elles créent (paquets de cartes générés,
/// note importée…).
pub type ServerBuild = Box<dyn FnOnce(&mut nb_model::note::Note) + Send>;

/// Poignée vers l'acteur d'une note.
#[derive(Clone)]
pub struct NoteHandle {
    tx: mpsc::Sender<Cmd>,
    /// État partagé.
    pub shared: Arc<Shared>,
}

/// Registre des acteurs et des connexions de ce nœud.
pub struct Hub {
    app: OnceLock<Weak<AppInner>>,
    notes: DashMap<Uuid, NoteHandle>,
    next_conn: AtomicU64,
    /// Arrêt progressif : diffusé aux connexions.
    pub drain: broadcast::Sender<()>,
    /// Connexions ouvertes.
    pub open_conns: AtomicU64,
}

impl Default for Hub {
    fn default() -> Self {
        Hub { app: OnceLock::new(), notes: DashMap::new(), next_conn: AtomicU64::new(1), drain: broadcast::channel(4).0, open_conns: AtomicU64::new(0) }
    }
}

impl Hub {
    /// Branche l'application (référence faible).
    pub fn set_app(&self, app: Weak<AppInner>) {
        let _ = self.app.set(app);
    }

    fn app(&self) -> ApiResult<AppState> {
        self.app.get().and_then(Weak::upgrade).ok_or_else(|| ApiError::unavailable("arrêt en cours"))
    }

    /// Nouvel identifiant de connexion.
    pub fn next_conn_id(&self) -> u64 {
        self.next_conn.fetch_add(1, Ordering::Relaxed)
    }

    /// Nombre d'acteurs actifs.
    pub fn active_notes(&self) -> usize {
        self.notes.len()
    }

    fn handle(&self, note_id: Uuid) -> ApiResult<NoteHandle> {
        if let Some(h) = self.notes.get(&note_id) {
            if !h.tx.is_closed() {
                return Ok(h.clone());
            }
        }
        let app = self.app()?;
        let mut created = None;
        let h = self
            .notes
            .entry(note_id)
            .and_modify(|h| {
                if h.tx.is_closed() {
                    let (nh, rx) = new_handle();
                    created = Some((nh.clone(), rx));
                    *h = nh;
                }
            })
            .or_insert_with(|| {
                let (nh, rx) = new_handle();
                created = Some((nh.clone(), rx));
                nh
            })
            .clone();
        if let Some((nh, rx)) = created {
            let shared = nh.shared.clone();
            let tx = nh.tx.clone();
            tokio::spawn(async move {
                let mut actor = Actor::new(app, note_id, shared);
                actor.run(rx).await;
                // Retrait de la table seulement si c'est toujours nous.
                actor.app.hub.notes.remove_if(&note_id, |_, h| h.tx.same_channel(&tx));
            });
        }
        Ok(h)
    }

    async fn send(&self, note_id: Uuid, mut make: impl FnMut() -> Cmd) -> ApiResult<NoteHandle> {
        for _ in 0..50 {
            let h = self.handle(note_id)?;
            match h.tx.send(make()).await {
                Ok(()) => return Ok(h),
                // Acteur en cours d'arrêt : on attend qu'il libère la place.
                Err(_) => tokio::time::sleep(Duration::from_millis(5)).await,
            }
        }
        Err(ApiError::unavailable("acteur de note indisponible"))
    }

    /// Ouvre un abonnement.
    pub async fn open(&self, note_id: Uuid, sub: Subscriber, known_seq: u64) -> ApiResult<(OpenInfo, Arc<Shared>)> {
        let mut rx_slot = None;
        let h = self
            .send(note_id, || {
                let (tx, rx) = oneshot::channel();
                rx_slot = Some(rx);
                Cmd::Open { sub: sub.clone(), known_seq, reply: tx }
            })
            .await?;
        let info = rx_slot.expect("réponse").await.map_err(|_| ApiError::unavailable("acteur arrêté"))??;
        Ok((info, h.shared))
    }

    /// Ferme un abonnement.
    pub async fn close(&self, note_id: Uuid, conn: u64) {
        if let Some(h) = self.notes.get(&note_id).map(|h| h.clone()) {
            let _ = h.tx.send(Cmd::Close { conn }).await;
        }
    }

    /// Envoie des ops (WebSocket ou REST).
    pub async fn push(&self, note_id: Uuid, req: PushReq) -> ApiResult<PushOutcome> {
        let mut req = Some(req);
        let mut rx_slot = None;
        self.send(note_id, || {
            let (tx, rx) = oneshot::channel();
            rx_slot = Some(rx);
            Cmd::Push { req: req.take().expect("envoi unique"), reply: tx }
        })
        .await?;
        rx_slot.expect("réponse").await.map_err(|_| ApiError::unavailable("acteur arrêté"))?
    }

    /// Attribue ou retrouve le réplica d'un appareil.
    pub async fn replica(&self, note_id: Uuid, device: Uuid, user: Uuid, allow_zero: bool) -> ApiResult<u16> {
        let mut rx_slot = None;
        self.send(note_id, || {
            let (tx, rx) = oneshot::channel();
            rx_slot = Some(rx);
            Cmd::Replica { device, user, allow_zero, reply: tx }
        })
        .await?;
        rx_slot.expect("réponse").await.map_err(|_| ApiError::unavailable("acteur arrêté"))?
    }

    /// Ajoute des ops du serveur construites par `build` (§13 cartes générées, imports).
    /// Renvoie `(identifiant, server_seq)` de chaque op, après écriture durable.
    pub async fn server_ops(&self, note_id: Uuid, build: impl FnOnce(&mut nb_model::note::Note) + Send + 'static) -> ApiResult<Vec<(OpId, u64)>> {
        let mut build: Option<ServerBuild> = Some(Box::new(build));
        let mut rx_slot = None;
        self.send(note_id, || {
            let (tx, rx) = oneshot::channel();
            rx_slot = Some(rx);
            Cmd::ServerOps { build: build.take().unwrap_or_else(|| Box::new(|_| {})), reply: tx }
        })
        .await?;
        rx_slot.expect("réponse").await.map_err(|_| ApiError::unavailable("acteur arrêté"))?
    }

    /// Ops transitoires.
    pub async fn transient(&self, note_id: Uuid, conn: u64, ops: Vec<WireOp>) {
        if let Some(h) = self.notes.get(&note_id).map(|h| h.clone()) {
            let _ = h.tx.try_send(Cmd::Transient { conn, ops });
        }
    }

    /// Présence.
    pub async fn presence(&self, note_id: Uuid, conn: u64, state: PresenceState) {
        if let Some(h) = self.notes.get(&note_id).map(|h| h.clone()) {
            let _ = h.tx.try_send(Cmd::Presence { conn, state });
        }
    }

    /// Événement de note (bus).
    pub fn event(&self, note_id: Uuid, ev: NoteEvent) {
        // Les événements qui doivent produire une op serveur réveillent l'acteur ; les autres
        // ne concernent que les acteurs actifs.
        let wake = matches!(ev, NoteEvent::AssetAvailable { .. } | NoteEvent::TitleChanged { .. });
        let h = if wake { self.handle(note_id).ok() } else { self.notes.get(&note_id).map(|h| h.clone()) };
        if let Some(h) = h {
            let tx = h.tx.clone();
            tokio::spawn(async move {
                let _ = tx.send(Cmd::Event(ev)).await;
            });
        }
    }

    /// Attend la fin des acteurs (arrêt progressif).
    pub async fn wait_idle(&self, max: Duration) {
        let t0 = tokio::time::Instant::now();
        while self.open_conns.load(Ordering::Relaxed) > 0 && t0.elapsed() < max {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

fn new_handle() -> (NoteHandle, mpsc::Receiver<Cmd>) {
    let (tx, rx) = mpsc::channel(1024);
    (NoteHandle { tx, shared: Arc::new(Shared::default()) }, rx)
}

#[derive(Clone, Debug)]
struct ReplicaState {
    device: Option<Uuid>,
    user: Option<Uuid>,
    last_seq: u32,
    last_counter: u32,
}

struct SubState {
    sub: Subscriber,
    read_only: bool,
    presence: Option<PresenceState>,
    last_presence_ms: i64,
    recent_sets: VecDeque<i64>,
    idle: bool,
    replica: u16,
}

/// Ligne à écrire.
struct StagedOp {
    logged: LoggedOp,
    neutral: bool,
    kind: i16,
    client_time: i64,
    audio_time: Option<i64>,
}

#[derive(Default)]
struct Staged {
    ops: Vec<StagedOp>,
    replicas: HashSet<u16>,
    comment_inserts: Vec<(String, String, Option<Uuid>, String, String)>,
    comment_updates: Vec<(String, Option<String>, Option<Option<i64>>, Option<bool>)>,
    asset_refs: HashSet<String>,
    notifies: Vec<(Uuid, String)>,
}

struct Snapshot {
    head: u64,
    last_time: i64,
    max_counter: u32,
    replicas: HashMap<u16, ReplicaState>,
    comments: HashMap<String, Option<Uuid>>,
    emitted_assets: HashSet<String>,
}

struct Actor {
    app: AppState,
    note_id: Uuid,
    shared: Arc<Shared>,
    exists: bool,
    purged: bool,
    owner: Uuid,
    viewers_can_comment: bool,
    head: u64,
    last_time: i64,
    max_counter: u32,
    replicas: HashMap<u16, ReplicaState>,
    subs: HashMap<u64, SubState>,
    presence_dirty: bool,
    since_snapshot_ops: u64,
    since_snapshot_bytes: u64,
    compacting: Arc<AtomicBool>,
    comments: HashMap<String, Option<Uuid>>,
    comments_loaded: bool,
    available_assets: HashSet<String>,
    emitted_assets: HashSet<String>,
    last_library_touch: i64,
}

impl Actor {
    fn new(app: AppState, note_id: Uuid, shared: Arc<Shared>) -> Self {
        Actor {
            app,
            note_id,
            shared,
            exists: false,
            purged: false,
            owner: Uuid::nil(),
            viewers_can_comment: true,
            head: 0,
            last_time: 0,
            max_counter: 0,
            replicas: HashMap::new(),
            subs: HashMap::new(),
            presence_dirty: false,
            since_snapshot_ops: 0,
            since_snapshot_bytes: 0,
            compacting: Arc::new(AtomicBool::new(false)),
            comments: HashMap::new(),
            comments_loaded: false,
            available_assets: HashSet::new(),
            emitted_assets: HashSet::new(),
            last_library_touch: 0,
        }
    }

    async fn load(&mut self) -> anyhow::Result<()> {
        let row: Option<(Uuid, i64, i64, Option<i64>, bool)> = sqlx::query_as(
            "select owner_id, head_seq, last_server_time_ms, purged_at_ms, viewers_can_comment from notes where note_id = $1",
        )
        .bind(self.note_id)
        .fetch_optional(&self.app.db)
        .await?;
        let Some((owner, head, last_time, purged, vcc)) = row else {
            self.exists = false;
            return Ok(());
        };
        self.exists = true;
        self.owner = owner;
        self.head = head as u64;
        self.last_time = last_time;
        self.purged = purged.is_some();
        self.viewers_can_comment = vcc;
        let reps: Vec<(i32, Option<Uuid>, Option<Uuid>, i64, i64)> =
            sqlx::query_as("select replica_id, device_id, user_id, last_seq, last_counter from replicas where note_id = $1")
                .bind(self.note_id)
                .fetch_all(&self.app.db)
                .await?;
        self.replicas = reps
            .into_iter()
            .map(|(r, d, u, s, c)| (r as u16, ReplicaState { device: d, user: u, last_seq: s as u32, last_counter: c as u32 }))
            .collect();
        self.max_counter = self.replicas.values().map(|r| r.last_counter).max().unwrap_or(0);
        let snap: Option<i64> = sqlx::query_scalar("select max(up_to_seq) from note_snapshots where note_id = $1")
            .bind(self.note_id)
            .fetch_one(&self.app.db)
            .await?;
        self.since_snapshot_ops = self.head - snap.unwrap_or(0) as u64;
        {
            let mut r = self.shared.recent.write();
            r.first = self.head + 1;
            r.ops.clear();
        }
        self.shared.head.store(self.head, Ordering::Release);
        Ok(())
    }

    async fn run(&mut self, mut rx: mpsc::Receiver<Cmd>) {
        if let Err(e) = self.load().await {
            tracing::error!(note = %self.note_id, error = %e, "chargement de la note impossible");
            rx.close();
            while let Ok(cmd) = rx.try_recv() {
                fail_cmd(cmd);
            }
            return;
        }
        let mut tick = tokio::time::interval(Duration::from_millis(100));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut last_activity = tokio::time::Instant::now();
        loop {
            tokio::select! {
                cmd = rx.recv() => {
                    let Some(cmd) = cmd else { break };
                    last_activity = tokio::time::Instant::now();
                    let mut group = vec![cmd];
                    while group.len() < MAX_GROUP {
                        match rx.try_recv() {
                            Ok(c) => group.push(c),
                            Err(_) => break,
                        }
                    }
                    self.process(group).await;
                }
                _ = tick.tick() => {
                    self.presence_tick();
                    if self.subs.is_empty() && last_activity.elapsed() > IDLE_SHUTDOWN {
                        // Arrêt : on ferme le canal puis on traite ce qui reste avant de partir.
                        rx.close();
                        let mut rest = Vec::new();
                        while let Ok(c) = rx.try_recv() {
                            rest.push(c);
                        }
                        if !rest.is_empty() {
                            self.process(rest).await;
                        }
                        break;
                    }
                }
            }
        }
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            head: self.head,
            last_time: self.last_time,
            max_counter: self.max_counter,
            replicas: self.replicas.clone(),
            comments: self.comments.clone(),
            emitted_assets: self.emitted_assets.clone(),
        }
    }

    fn restore(&mut self, s: Snapshot) {
        self.head = s.head;
        self.last_time = s.last_time;
        self.max_counter = s.max_counter;
        self.replicas = s.replicas;
        self.comments = s.comments;
        self.emitted_assets = s.emitted_assets;
    }

    async fn process(&mut self, group: Vec<Cmd>) {
        if !self.exists {
            if let Err(e) = self.load().await {
                tracing::error!(error = %e, "rechargement impossible");
            }
        }
        let snap = self.snapshot();
        let mut staged = Staged::default();
        let mut push_replies: Vec<(oneshot::Sender<ApiResult<PushOutcome>>, Vec<OpResult>, Vec<usize>)> = Vec::new();
        let mut open_replies: Vec<(oneshot::Sender<ApiResult<OpenInfo>>, ApiResult<OpenInfo>)> = Vec::new();
        let mut server_replies: Vec<(oneshot::Sender<ApiResult<Vec<(OpId, u64)>>>, ApiResult<Vec<(OpId, u64)>>)> = Vec::new();
        for cmd in group {
            match cmd {
                Cmd::Push { req, reply } => {
                    let first = staged.ops.len();
                    let r = self.stage_push(req, &mut staged).await;
                    match r {
                        Ok(results) => {
                            let idx: Vec<usize> = (first..staged.ops.len()).collect();
                            push_replies.push((reply, results, idx));
                        }
                        Err(e) => {
                            let _ = reply.send(Err(e));
                        }
                    }
                }
                Cmd::Open { sub, known_seq, reply } => {
                    let r = self.open(sub, known_seq).await;
                    open_replies.push((reply, r));
                }
                Cmd::Close { conn } => self.close(conn),
                Cmd::Replica { device, user, allow_zero, reply } => {
                    let _ = reply.send(self.replica_for(device, user, allow_zero).await);
                }
                Cmd::Transient { conn, ops } => self.transient(conn, ops),
                Cmd::Presence { conn, state } => self.set_presence(conn, state),
                Cmd::Event(ev) => self.event(ev, &mut staged).await,
                Cmd::ServerOps { build, reply } => {
                    let r = self.stage_built(build, &mut staged);
                    server_replies.push((reply, r));
                }
            }
        }
        let committed = if staged.ops.is_empty() && staged.comment_updates.is_empty() {
            Ok(Vec::new())
        } else {
            self.commit(&staged).await
        };
        match committed {
            Ok(touched) => {
                let n = staged.ops.len();
                let mut new_ops = Vec::with_capacity(n);
                let mut bytes = 0u64;
                for s in staged.ops {
                    bytes += s.logged.op.bytes.len() as u64;
                    new_ops.push(Arc::new(s.logged));
                }
                if !new_ops.is_empty() {
                    {
                        let mut r = self.shared.recent.write();
                        if r.ops.is_empty() {
                            r.first = new_ops[0].server_seq;
                        }
                        r.ops.extend(new_ops.iter().cloned());
                        while r.ops.len() > RECENT_OPS {
                            r.ops.pop_front();
                            r.first += 1;
                        }
                    }
                    self.shared.head.store(self.head, Ordering::Release);
                    for s in self.subs.values() {
                        let _ = s.sub.events.try_send(ConnEvent::Head(self.note_id));
                    }
                    metrics::counter!("dowze_note_ops_accepted_total").increment(n as u64);
                }
                self.since_snapshot_ops += n as u64;
                self.since_snapshot_bytes += bytes;
                for (reply, results, _) in push_replies {
                    let _ = reply.send(Ok(PushOutcome { results, head_seq: self.head }));
                }
                for (reply, r) in server_replies {
                    let _ = reply.send(r);
                }
                for (reply, r) in open_replies {
                    let r = r.map(|mut i| {
                        i.head_seq = self.head;
                        i
                    });
                    let _ = reply.send(r);
                }
                // Nouvelles références d'assets : l'op `AssetPersisted` est émise si l'asset est
                // déjà disponible (une seule fois par asset et par note).
                for sha in staged.asset_refs.iter().filter(|s| !self.emitted_assets.contains(*s)) {
                    self.app.hub.event(self.note_id, NoteEvent::AssetAvailable { sha512: sha.clone() });
                }
                crate::library::publish(&self.app, touched).await;
                for (user, json) in staged.notifies {
                    self.app.bus.publish(BusEvent::User { user_id: user, event: UserEvent::Notify { json } }).await;
                }
                self.maybe_compact();
            }
            Err(e) => {
                tracing::error!(note = %self.note_id, error = %e, "écriture du journal impossible");
                self.restore(snap);
                for (reply, mut results, _) in push_replies {
                    for r in results.iter_mut() {
                        if !matches!(r.status, OpStatus::Duplicate { .. }) {
                            r.status = OpStatus::Rejected {
                                error: WireError { code: ErrorCode::ServerBusy, retryable: true, retry_after_ms: Some(1000) },
                                expected_seq: None,
                            };
                        }
                    }
                    let _ = reply.send(Ok(PushOutcome { results, head_seq: self.head }));
                }
                for (reply, r) in open_replies {
                    let _ = reply.send(r);
                }
                for (reply, _) in server_replies {
                    let _ = reply.send(Err(ApiError::unavailable("écriture du journal impossible")));
                }
            }
        }
    }

    async fn commit(&mut self, s: &Staged) -> anyhow::Result<crate::library::Touched> {
        let now = self.app.clock.now_ms();
        let mut tx = self.app.db.begin().await?;
        if !s.ops.is_empty() {
            let mut seqs = Vec::with_capacity(s.ops.len());
            let mut reps = Vec::with_capacity(s.ops.len());
            let mut counters = Vec::with_capacity(s.ops.len());
            let mut rseqs = Vec::with_capacity(s.ops.len());
            let mut ctimes = Vec::with_capacity(s.ops.len());
            let mut stimes = Vec::with_capacity(s.ops.len());
            let mut atimes: Vec<Option<i64>> = Vec::with_capacity(s.ops.len());
            let mut kinds = Vec::with_capacity(s.ops.len());
            let mut neutral = Vec::with_capacity(s.ops.len());
            let mut bodies: Vec<&[u8]> = Vec::with_capacity(s.ops.len());
            let mut size = 0i64;
            for o in &s.ops {
                seqs.push(o.logged.server_seq as i64);
                reps.push(o.logged.op.id.site.0 as i32);
                counters.push(o.logged.op.id.counter as i64);
                rseqs.push(o.logged.op.seq as i64);
                ctimes.push(o.client_time);
                stimes.push(o.logged.server_time_ms);
                atimes.push(o.audio_time);
                kinds.push(o.kind);
                neutral.push(o.neutral);
                bodies.push(&o.logged.op.bytes);
                size += o.logged.op.bytes.len() as i64;
            }
            sqlx::query(
                "insert into note_ops (note_id, server_seq, replica_id, counter, seq, client_time_ms, server_time_ms, audio_time_ms, kind, neutral, body)
                 select $1, * from unnest($2::bigint[], $3::int[], $4::bigint[], $5::bigint[], $6::bigint[], $7::bigint[], $8::bigint[], $9::smallint[], $10::bool[], $11::bytea[])",
            )
            .bind(self.note_id)
            .bind(&seqs)
            .bind(&reps)
            .bind(&counters)
            .bind(&rseqs)
            .bind(&ctimes)
            .bind(&stimes)
            .bind(&atimes)
            .bind(&kinds)
            .bind(&neutral)
            .bind(&bodies)
            .execute(&mut *tx)
            .await?;
            for r in &s.replicas {
                let st = &self.replicas[r];
                sqlx::query(
                    "insert into replicas (note_id, replica_id, device_id, user_id, last_seq, last_counter, created_at_ms) values ($1,$2,$3,$4,$5,$6,$7)
                     on conflict (note_id, replica_id) do update set last_seq = excluded.last_seq, last_counter = excluded.last_counter",
                )
                .bind(self.note_id)
                .bind(*r as i32)
                .bind(st.device)
                .bind(st.user)
                .bind(st.last_seq as i64)
                .bind(st.last_counter as i64)
                .bind(now)
                .execute(&mut *tx)
                .await?;
            }
            sqlx::query("update notes set head_seq = $2, last_server_time_ms = $3, size_bytes = size_bytes + $4 where note_id = $1")
                .bind(self.note_id)
                .bind(self.head as i64)
                .bind(self.last_time)
                .bind(size)
                .execute(&mut *tx)
                .await?;
        }
        for (id, thread, author, text, summary) in &s.comment_inserts {
            sqlx::query(
                "insert into comments (note_id, comment_id, thread_id, author_user_id, text, anchor_summary, created_at_ms) values ($1,$2,$3,$4,$5,$6,$7)
                 on conflict do nothing",
            )
            .bind(self.note_id)
            .bind(id)
            .bind(thread)
            .bind(author)
            .bind(text)
            .bind(summary)
            .bind(now)
            .execute(&mut *tx)
            .await?;
        }
        for (id, text, resolved, deleted) in &s.comment_updates {
            sqlx::query(
                "update comments set text = coalesce($3, text),
                    resolved_at_ms = case when $4 then $5 else resolved_at_ms end,
                    deleted = coalesce($6, deleted)
                 where note_id = $1 and comment_id = $2",
            )
            .bind(self.note_id)
            .bind(id)
            .bind(text)
            .bind(resolved.is_some())
            .bind(resolved.flatten())
            .bind(deleted)
            .execute(&mut *tx)
            .await?;
        }
        for sha in &s.asset_refs {
            sqlx::query("insert into asset_refs (sha512, note_id, created_at_ms) values ($1,$2,$3) on conflict do nothing")
                .bind(sha)
                .bind(self.note_id)
                .bind(now)
                .execute(&mut *tx)
                .await?;
        }
        // Date de modification visible dans la bibliothèque : au plus une fois toutes les 30 s.
        let mut touched = Vec::new();
        if !s.ops.is_empty() && now - self.last_library_touch > 30_000 {
            self.last_library_touch = now;
            sqlx::query("update notes set updated_at_ms = $2 where note_id = $1").bind(self.note_id).bind(now).execute(&mut *tx).await?;
            let aud = crate::library::note_audience(&mut *tx, self.note_id).await?;
            touched = crate::library::touch(&mut tx, now, "note", self.note_id, &aud).await?;
        }
        tx.commit().await?;
        Ok(touched)
    }

    async fn ensure_comments(&mut self) {
        if self.comments_loaded {
            return;
        }
        let rows: Vec<(String, Option<Uuid>)> = sqlx::query_as("select comment_id, author_user_id from comments where note_id = $1")
            .bind(self.note_id)
            .fetch_all(&self.app.db)
            .await
            .unwrap_or_default();
        self.comments = rows.into_iter().collect();
        self.comments_loaded = true;
    }

    async fn asset_available(&mut self, sha: &str) -> bool {
        if self.available_assets.contains(sha) {
            return true;
        }
        let ok: Option<String> = sqlx::query_scalar("select state from assets where sha512 = $1").bind(sha).fetch_optional(&self.app.db).await.ok().flatten();
        let ok = ok.as_deref() == Some("available");
        if ok {
            self.available_assets.insert(sha.to_string());
        }
        ok
    }

    fn reject(code: ErrorCode, retry_after_ms: Option<u64>, expected_seq: Option<u32>) -> OpStatus {
        OpStatus::Rejected { error: WireError { code, retryable: code.default_retryable(), retry_after_ms }, expected_seq }
    }

    fn next_time(&mut self) -> i64 {
        let now = self.app.clock.now_ms();
        self.last_time = self.last_time.max(now);
        self.last_time
    }

    #[allow(clippy::too_many_arguments)]
    fn stage_op(&mut self, staged: &mut Staged, op: WireOp, conn: u64, neutral: bool, kind: i16, client_time: i64, audio_time: Option<i64>) -> (u64, i64) {
        let t = self.next_time();
        self.head += 1;
        let r = self.replicas.get_mut(&op.id.site.0).expect("réplica connu");
        r.last_seq = op.seq;
        r.last_counter = r.last_counter.max(op.id.counter);
        self.max_counter = self.max_counter.max(op.id.counter);
        staged.replicas.insert(op.id.site.0);
        let seq = self.head;
        staged.ops.push(StagedOp { logged: LoggedOp { server_seq: seq, server_time_ms: t, op, origin_conn: conn }, neutral, kind, client_time, audio_time });
        (seq, t)
    }

    fn neutral_bytes(id: OpId, seq: u32, client_time: i64) -> WireOp {
        let op = Op { id, seq, client_time, server_time: None, audio_time: None, transient: None, payload: Payload::Neutralized };
        WireOp::from_op(&op)
    }

    async fn stage_push(&mut self, req: PushReq, staged: &mut Staged) -> ApiResult<Vec<OpResult>> {
        if !self.exists {
            return Err(ApiError::not_found());
        }
        let mut results = Vec::with_capacity(req.ops.len());
        if self.purged {
            for op in &req.ops {
                results.push(OpResult { op_id: op.id, status: Self::reject(ErrorCode::NotePurged, None, None) });
            }
            return Ok(results);
        }
        // Réplica de l'appareil.
        let replica = match (req.replica, req.device) {
            (Some(r), Some(d)) if self.replicas.get(&r).is_some_and(|s| s.device == Some(d)) => Some(r),
            (None, Some(d)) => self.replicas.iter().find(|(_, s)| s.device == Some(d)).map(|(r, _)| *r),
            _ => None,
        };
        let read_only = self.subs.get(&req.conn).is_some_and(|s| s.read_only);
        let role = if read_only { Role::Viewer } else { req.role };
        let mut blocked: Option<u32> = None;
        let mut comment_quota_checked = false;
        for w in req.ops {
            let id = w.id;
            let Some(r) = replica.filter(|r| *r == id.site.0) else {
                results.push(OpResult { op_id: id, status: Self::reject(ErrorCode::Forbidden, None, None) });
                continue;
            };
            let rs = self.replicas[&r].clone();
            let expected = rs.last_seq + 1;
            if w.seq < expected {
                results.push(OpResult { op_id: id, status: self.duplicate(r, &w, staged).await });
                continue;
            }
            if let Some(exp) = blocked {
                results.push(OpResult { op_id: id, status: Self::reject(ErrorCode::OutOfOrder, None, Some(exp)) });
                continue;
            }
            if w.seq > expected {
                blocked = Some(expected);
                results.push(OpResult { op_id: id, status: Self::reject(ErrorCode::OutOfOrder, None, Some(expected)) });
                continue;
            }
            // Rang attendu : validation complète.
            let decoded = if w.bytes.len() > nb_proto::MAX_OP_BYTES { Err(ErrorCode::OpTooLarge) } else { w.to_op().map_err(|_| ErrorCode::InvalidOp) };
            let check = match &decoded {
                Err(c) => Err(*c),
                Ok(op) => self.check_op(op, &rs, role, req.user, staged, &mut comment_quota_checked).await,
            };
            match check {
                Ok(()) => {
                    let op = decoded.expect("validée");
                    let kind = op.payload.kind() as i16;
                    let (ct, at) = (op.client_time, op.audio_time);
                    self.apply_comment_effects(&op, req.user, staged);
                    for sha in asset_refs(&op.payload) {
                        staged.asset_refs.insert(sha);
                    }
                    let (server_seq, server_time_ms) = self.stage_op(staged, w, req.conn, false, kind, ct, at);
                    results.push(OpResult { op_id: id, status: OpStatus::Accepted { server_seq, server_time_ms } });
                }
                Err(code) if code.default_retryable() => {
                    blocked = Some(expected);
                    let retry = if code == ErrorCode::QuotaExceeded { Some(60_000) } else { None };
                    results.push(OpResult { op_id: id, status: Self::reject(code, retry, None) });
                }
                Err(code) => {
                    // Refus définitif : le rang est consommé par une op neutre diffusée aux pairs.
                    let ct = decoded.as_ref().map(|o| o.client_time).unwrap_or_else(|_| self.app.clock.now_ms());
                    let nw = Self::neutral_bytes(id, w.seq, ct);
                    self.stage_op(staged, nw, 0, true, -1, ct, None);
                    metrics::counter!("dowze_note_ops_neutralized_total").increment(1);
                    results.push(OpResult { op_id: id, status: Self::reject(code, None, None) });
                }
            }
        }
        Ok(results)
    }

    async fn duplicate(&mut self, r: u16, w: &WireOp, staged: &Staged) -> OpStatus {
        if let Some(s) = staged.ops.iter().find(|s| s.logged.op.id.site.0 == r && s.logged.op.seq == w.seq) {
            return if s.logged.op.id == w.id && s.neutral {
                Self::reject(ErrorCode::InvalidOp, None, None)
            } else if s.logged.op.id == w.id {
                OpStatus::Duplicate { server_seq: s.logged.server_seq, server_time_ms: s.logged.server_time_ms }
            } else {
                Self::reject(ErrorCode::InvalidOp, None, None)
            };
        }
        let row: Option<(i64, i64, i64, bool)> = sqlx::query_as("select server_seq, server_time_ms, counter, neutral from note_ops where note_id = $1 and replica_id = $2 and seq = $3")
            .bind(self.note_id)
            .bind(r as i32)
            .bind(w.seq as i64)
            .fetch_optional(&self.app.db)
            .await
            .ok()
            .flatten();
        match row {
            // Op refusée définitivement (neutralisée) : le refus est rejoué, jamais un succès.
            Some((_, _, c, true)) if c as u32 == w.id.counter => Self::reject(ErrorCode::InvalidOp, None, None),
            Some((s, t, c, false)) if c as u32 == w.id.counter => OpStatus::Duplicate { server_seq: s as u64, server_time_ms: t },
            Some(_) => Self::reject(ErrorCode::InvalidOp, None, None),
            // Compactée et supprimée après la rétention : l'op est connue, sans valeurs d'origine.
            None => OpStatus::Duplicate { server_seq: 0, server_time_ms: 0 },
        }
    }

    async fn check_op(&mut self, op: &Op, rs: &ReplicaState, role: Role, user: Uuid, _staged: &Staged, quota_checked: &mut bool) -> Result<(), ErrorCode> {
        if op.is_transient() || op.id.counter == 0 || op.id.counter <= rs.last_counter || server_only(op) {
            return Err(ErrorCode::InvalidOp);
        }
        let effect = comment_effect(op);
        let is_comment_op = match &effect {
            CommentEffect::None => false,
            CommentEffect::Create { .. } | CommentEffect::Modify { .. } => true,
            CommentEffect::Delete { delete, revive } => {
                if delete.is_empty() && revive.is_empty() {
                    false
                } else {
                    self.ensure_comments().await;
                    delete.iter().chain(revive.iter()).all(|e| self.comments.contains_key(&comment_key(*e)))
                }
            }
        };
        if !role.can_write() && !(is_comment_op && self.viewers_can_comment) {
            return Err(ErrorCode::NoteReadonly);
        }
        // Causalité : toute op référencée et antérieure doit être connue du serveur.
        let mut deps = Vec::new();
        op.payload.dependencies(&mut deps);
        for d in deps {
            if d >= op.id || d.counter == 0 {
                continue;
            }
            let known = self.replicas.get(&d.site.0).is_some_and(|r| r.last_counter >= d.counter);
            if !known {
                return Err(ErrorCode::InvalidOp);
            }
        }
        if is_comment_op {
            self.ensure_comments().await;
            match &effect {
                CommentEffect::Create { text, .. } => {
                    if text.chars().count() > MAX_COMMENT_CHARS {
                        return Err(ErrorCode::InvalidOp);
                    }
                    if !*quota_checked {
                        *quota_checked = true;
                        let ent = crate::entitlements::load(&self.app, user).await.map_err(|_| ErrorCode::ServerBusy)?;
                        if crate::entitlements::consume(&self.app, &ent, user, "comments", 1).await.is_err() {
                            return Err(ErrorCode::QuotaExceeded);
                        }
                    }
                }
                CommentEffect::Modify { comment, text, resolved, anchor_changed } => {
                    let author = self.comments.get(&comment_key(*comment)).cloned().flatten();
                    let is_author = author == Some(user);
                    if (text.is_some() || *anchor_changed) && !is_author {
                        return Err(ErrorCode::Forbidden);
                    }
                    if text.as_ref().is_some_and(|t| t.chars().count() > MAX_COMMENT_CHARS) {
                        return Err(ErrorCode::InvalidOp);
                    }
                    if resolved.is_some() && !is_author && !role.can_write() {
                        return Err(ErrorCode::Forbidden);
                    }
                }
                CommentEffect::Delete { delete, revive } => {
                    for e in delete.iter().chain(revive.iter()) {
                        let author = self.comments.get(&comment_key(*e)).cloned().flatten();
                        if author != Some(user) && role != Role::Owner {
                            return Err(ErrorCode::Forbidden);
                        }
                    }
                }
                CommentEffect::None => {}
            }
        }
        for sha in asset_refs(&op.payload) {
            if !self.asset_available(&sha).await {
                return Err(ErrorCode::AssetPending);
            }
        }
        Ok(())
    }

    fn apply_comment_effects(&mut self, op: &Op, user: Uuid, staged: &mut Staged) {
        match comment_effect(op) {
            CommentEffect::Create { text, reply_to, anchor_summary } => {
                let key = comment_key(op.id);
                let thread = reply_to.map(comment_key).unwrap_or_else(|| key.clone());
                for m in mentions(&text) {
                    staged.notifies.push((m, serde_json::json!({ "type": "comment_mention", "note_id": self.note_id, "comment_id": key, "by": user }).to_string()));
                }
                self.comments.insert(key.clone(), Some(user));
                staged.comment_inserts.push((key, thread, Some(user), text, anchor_summary));
            }
            CommentEffect::Modify { comment, text, resolved, .. } => {
                let now = self.app.clock.now_ms();
                staged.comment_updates.push((comment_key(comment), text, resolved.map(|r| r.then_some(now)), None));
            }
            CommentEffect::Delete { delete, revive } => {
                for e in delete {
                    let k = comment_key(e);
                    if self.comments.contains_key(&k) {
                        staged.comment_updates.push((k, None, None, Some(true)));
                    }
                }
                for e in revive {
                    let k = comment_key(e);
                    if self.comments.contains_key(&k) {
                        staged.comment_updates.push((k, None, None, Some(false)));
                    }
                }
            }
            CommentEffect::None => {}
        }
    }

    /// Construit des ops serveur sur une note préparée (rang et horloge de Lamport alignés sur
    /// le journal) et les met en attente d'écriture.
    fn stage_built(&mut self, build: ServerBuild, staged: &mut Staged) -> ApiResult<Vec<(OpId, u64)>> {
        if !self.exists {
            return Err(ApiError::not_found());
        }
        if self.purged {
            return Err(ApiError::new(axum::http::StatusCode::GONE, "note_purged", "note purgée"));
        }
        let now = self.app.clock.now_ms();
        let base_seq = self.replicas.get(&SERVER_REPLICA).map_or(0, |r| r.last_seq);
        let mut n = nb_model::note::Note::new(nb_model::note::NoteHeader::default(), SiteId(SERVER_REPLICA));
        n.set_time(now);
        // Amorçage : rangs du réplica serveur déjà consommés, puis horloge au-delà de toutes les
        // ops de la note (ops neutres jamais émises).
        let neutral = |site: u16, seq: u32, counter: u32| Op {
            id: OpId::new(SiteId(site), counter),
            seq,
            client_time: now,
            server_time: None,
            audio_time: None,
            transient: None,
            payload: Payload::Neutralized,
        };
        for i in 1..=base_seq {
            n.receive(neutral(SERVER_REPLICA, i, i));
        }
        if self.max_counter > base_seq {
            n.receive(neutral(SERVER_REPLICA - 1, 1, self.max_counter));
        }
        build(&mut n);
        let ops = n.take_outgoing(usize::MAX);
        let mut out = Vec::with_capacity(ops.len());
        self.replicas.entry(SERVER_REPLICA).or_insert(ReplicaState { device: None, user: None, last_seq: 0, last_counter: 0 });
        for op in ops {
            debug_assert_eq!(op.id.site.0, SERVER_REPLICA);
            let kind = op.payload.kind() as i16;
            let (seq, _) = self.stage_op(staged, WireOp::from_op(&op), 0, false, kind, now, None);
            out.push((op.id, seq));
        }
        Ok(out)
    }

    fn stage_server_op(&mut self, staged: &mut Staged, payload: Payload) {
        let r = self.replicas.entry(SERVER_REPLICA).or_insert(ReplicaState { device: None, user: None, last_seq: 0, last_counter: 0 });
        let seq = r.last_seq + 1;
        let counter = self.max_counter + 1;
        let now = self.app.clock.now_ms();
        let kind = payload.kind() as i16;
        let op = Op { id: OpId::new(SiteId(SERVER_REPLICA), counter), seq, client_time: now, server_time: None, audio_time: None, transient: None, payload };
        self.stage_op(staged, WireOp::from_op(&op), 0, false, kind, now, None);
    }

    async fn replica_for(&mut self, device: Uuid, user: Uuid, allow_zero: bool) -> ApiResult<u16> {
        if !self.exists {
            self.load().await.map_err(ApiError::internal)?;
            if !self.exists {
                return Err(ApiError::not_found());
            }
        }
        if let Some((r, _)) = self.replicas.iter().find(|(_, s)| s.device == Some(device)) {
            return Ok(*r);
        }
        // Le réplica 0 (site créateur d'une note locale) est attribué à l'appareil qui crée la
        // note avec son contenu initial (`POST /v1/notes`), s'il est libre.
        let id = if allow_zero && !self.replicas.contains_key(&0) {
            0
        } else {
            // Jamais dans la plage des sites provisoires des clients (ni au-delà).
            let max = self.replicas.keys().filter(|r| **r < nb_model::ids::SiteId::PROVISIONAL_START).max().copied().unwrap_or(0);
            if max + 1 >= nb_model::ids::SiteId::PROVISIONAL_START {
                return Err(ApiError::conflict("conflict_retry", "plus de réplica disponible"));
            }
            max + 1
        };
        sqlx::query("insert into replicas (note_id, replica_id, device_id, user_id, created_at_ms) values ($1,$2,$3,$4,$5)")
            .bind(self.note_id)
            .bind(id as i32)
            .bind(device)
            .bind(user)
            .bind(self.app.clock.now_ms())
            .execute(&self.app.db)
            .await?;
        self.replicas.insert(id, ReplicaState { device: Some(device), user: Some(user), last_seq: 0, last_counter: 0 });
        Ok(id)
    }

    async fn open(&mut self, sub: Subscriber, known_seq: u64) -> ApiResult<OpenInfo> {
        if !self.exists {
            return Err(ApiError::not_found());
        }
        if self.purged {
            return Err(ApiError::new(axum::http::StatusCode::GONE, "note_purged", "note purgée"));
        }
        let replica = self.replica_for(sub.device, sub.user, false).await?;
        let cfg = &self.app.cfg;
        let others = self.subs.values().filter(|s| s.sub.conn != sub.conn);
        let (mut editors, mut viewers) = (0u32, 0u32);
        for s in others {
            if s.sub.role.can_write() && !s.read_only {
                editors += 1;
            } else {
                viewers += 1;
            }
        }
        let mut read_only = false;
        if sub.role.can_write() && editors >= cfg.max_live_editors {
            read_only = true;
        }
        if (!sub.role.can_write() || read_only) && viewers >= cfg.max_live_viewers {
            return Err(ApiError::new(axum::http::StatusCode::FORBIDDEN, "session_full", "session pleine"));
        }
        let info = OpenInfo {
            replica_id: replica,
            role: sub.role,
            read_only,
            head_seq: self.head,
            catch_up_via_rest: self.head.saturating_sub(known_seq) > nb_proto::CATCH_UP_VIA_REST_OPS,
        };
        self.subs.insert(
            sub.conn,
            SubState { sub, read_only, presence: None, last_presence_ms: self.app.clock.now_ms(), recent_sets: VecDeque::new(), idle: false, replica },
        );
        self.presence_dirty = true;
        Ok(info)
    }

    fn close(&mut self, conn: u64) {
        if let Some(s) = self.subs.remove(&conn) {
            let msg = Message::PresenceLeft { note_id: to_nb(self.note_id), replica_id: s.replica };
            for o in self.subs.values() {
                let _ = o.sub.events.try_send(ConnEvent::Send(msg.clone()));
            }
        }
    }

    fn transient(&mut self, conn: u64, ops: Vec<WireOp>) {
        let Some(s) = self.subs.get(&conn) else { return };
        let replica = s.replica;
        let ops: Vec<WireOp> = ops.into_iter().filter(|o| o.id.site.0 == replica && o.seq == 0 && o.bytes.len() <= 64 * 1024).collect();
        if ops.is_empty() {
            return;
        }
        let msg = Message::OpsTransient { note_id: to_nb(self.note_id), ops };
        for (c, o) in &self.subs {
            if *c != conn {
                let _ = o.sub.events.try_send(ConnEvent::Send(msg.clone()));
            }
        }
    }

    fn set_presence(&mut self, conn: u64, state: PresenceState) {
        let now = self.app.clock.now_ms();
        let Some(s) = self.subs.get_mut(&conn) else { return };
        while s.recent_sets.front().is_some_and(|t| now - *t > 1000) {
            s.recent_sets.pop_front();
        }
        if s.recent_sets.len() >= 10 {
            return; // au plus 10 par seconde
        }
        s.recent_sets.push_back(now);
        s.presence = Some(state);
        s.last_presence_ms = now;
        s.idle = false;
        self.presence_dirty = true;
    }

    fn presence_tick(&mut self) {
        let now = self.app.clock.now_ms();
        for s in self.subs.values_mut() {
            let idle = now - s.last_presence_ms > 60_000;
            if idle != s.idle {
                s.idle = idle;
                self.presence_dirty = true;
            }
        }
        if !self.presence_dirty || self.subs.is_empty() {
            return;
        }
        self.presence_dirty = false;
        let peers: Vec<Peer> = self
            .subs
            .values()
            .map(|s| Peer {
                replica_id: s.replica,
                user_id: to_nb(s.sub.user),
                display_name: s.sub.display_name.clone(),
                avatar_url: s.sub.avatar_url.clone(),
                color: s.presence.as_ref().and_then(|p| p.color).unwrap_or_else(|| color_for(s.sub.user)),
                role: if s.read_only { Role::Viewer.to_proto() } else { s.sub.role.to_proto() },
                state: s.presence.clone().unwrap_or_default(),
                idle: s.idle,
            })
            .collect();
        let msg = Message::PresencePeers { note_id: to_nb(self.note_id), peers };
        for s in self.subs.values() {
            let _ = s.sub.events.try_send(ConnEvent::Send(msg.clone()));
        }
    }

    async fn event(&mut self, ev: NoteEvent, staged: &mut Staged) {
        match ev {
            NoteEvent::Purged => {
                self.purged = true;
                for (_, s) in self.subs.drain() {
                    let _ = s.sub.events.try_send(ConnEvent::Revoked(self.note_id, RevokeReason::NotePurged));
                }
            }
            NoteEvent::AccessChanged { user_id } => {
                if let Ok(Some(vcc)) = sqlx::query_scalar::<_, bool>("select viewers_can_comment from notes where note_id = $1")
                    .bind(self.note_id)
                    .fetch_optional(&self.app.db)
                    .await
                {
                    self.viewers_can_comment = vcc;
                }
                let conns: Vec<u64> = self.subs.iter().filter(|(_, s)| user_id.is_none_or(|u| u == s.sub.user)).map(|(c, _)| *c).collect();
                for c in conns {
                    let user = self.subs[&c].sub.user;
                    let role = crate::library::note_role(&self.app.db, user, self.note_id).await.ok().flatten();
                    match role {
                        None => {
                            if let Some(s) = self.subs.remove(&c) {
                                let _ = s.sub.events.try_send(ConnEvent::Revoked(self.note_id, RevokeReason::AccessRemoved));
                            }
                            self.presence_dirty = true;
                        }
                        Some(r) => {
                            let s = self.subs.get_mut(&c).expect("abonné");
                            if s.sub.role != r {
                                s.sub.role = r;
                                let _ = s.sub.events.try_send(ConnEvent::Role(self.note_id, r, s.read_only));
                                self.presence_dirty = true;
                            }
                        }
                    }
                }
            }
            NoteEvent::AssetAvailable { sha512 } => {
                if !self.exists || self.purged {
                    return;
                }
                self.available_assets.insert(sha512.clone());
                // Une seule op `AssetPersisted` par (asset, note), si la note le référence.
                let referenced: bool = sqlx::query_scalar("select exists(select 1 from asset_refs where sha512 = $1 and note_id = $2)")
                    .bind(&sha512)
                    .bind(self.note_id)
                    .fetch_one(&self.app.db)
                    .await
                    .unwrap_or(false);
                let hash = parse_hash(&sha512);
                let already = staged.ops.iter().any(|s| s.logged.op.to_op().is_ok_and(|o| matches!(o.payload, Payload::AssetPersisted { hash: h } if Some(h) == hash)));
                if referenced && !already && !self.asset_op_emitted(&sha512).await {
                    if let Some(hash) = hash {
                        self.emitted_assets.insert(sha512.clone());
                        self.stage_server_op(staged, Payload::AssetPersisted { hash });
                    }
                }
            }
            NoteEvent::TitleChanged { title } => {
                if !self.exists || self.purged {
                    return;
                }
                let patch = nb_model::entities::MetadataPatch { title: Some(title), ..Default::default() };
                self.stage_server_op(staged, Payload::SetMetadata(Box::new(patch)));
            }
        }
    }

    async fn asset_op_emitted(&mut self, sha: &str) -> bool {
        if self.emitted_assets.contains(sha) {
            return true;
        }
        let Some(hash) = parse_hash(sha) else { return true };
        let rows: Vec<Vec<u8>> = sqlx::query_scalar("select body from note_ops where note_id = $1 and replica_id = $2 and kind = $3")
            .bind(self.note_id)
            .bind(SERVER_REPLICA as i32)
            .bind(nb_model::op::PayloadKind::AssetPersisted as i16)
            .fetch_all(&self.app.db)
            .await
            .unwrap_or_default();
        let done = rows.iter().filter_map(|b| nb_model::codec::decode_op(b).ok()).any(|o| matches!(o.payload, Payload::AssetPersisted { hash: h } if h == hash));
        if done {
            self.emitted_assets.insert(sha.to_string());
        }
        done
    }

    fn maybe_compact(&mut self) {
        let cfg = &self.app.cfg;
        if (self.since_snapshot_ops < cfg.snapshot_every_ops && self.since_snapshot_bytes < cfg.snapshot_every_bytes)
            || self.compacting.swap(true, Ordering::AcqRel)
        {
            return;
        }
        let (app, note, upto, flag) = (self.app.clone(), self.note_id, self.head, self.compacting.clone());
        self.since_snapshot_ops = 0;
        self.since_snapshot_bytes = 0;
        tokio::spawn(async move {
            if let Err(e) = super::compact::snapshot_note(&app, note, upto).await {
                tracing::warn!(note = %note, error = %e, "compaction impossible");
            }
            flag.store(false, Ordering::Release);
        });
    }
}

/// Décode un SHA-512 hexadécimal.
pub fn parse_hash(sha: &str) -> Option<nb_model::ids::AssetHash> {
    let b = hex::decode(sha).ok()?;
    let arr: [u8; 64] = b.try_into().ok()?;
    Some(nb_model::ids::AssetHash::from_bytes(&arr))
}

fn color_for(u: Uuid) -> u32 {
    const PALETTE: [u32; 8] = [0x2f6fdbff, 0xd9480fff, 0x2b8a3eff, 0xae3ec9ff, 0xf08c00ff, 0x0c8599ff, 0xc2255cff, 0x5f3dc4ff];
    PALETTE[(u.as_u128() % PALETTE.len() as u128) as usize]
}

fn fail_cmd(cmd: Cmd) {
    match cmd {
        Cmd::Open { reply, .. } => {
            let _ = reply.send(Err(ApiError::unavailable("note indisponible")));
        }
        Cmd::Push { reply, .. } => {
            let _ = reply.send(Err(ApiError::unavailable("note indisponible")));
        }
        Cmd::Replica { reply, .. } => {
            let _ = reply.send(Err(ApiError::unavailable("note indisponible")));
        }
        _ => {}
    }
}

/// Encodage d'une enveloppe sortante.
pub fn frame(msg_id: u64, reply_to: Option<u64>, body: Message) -> Vec<u8> {
    nb_proto::encode(&Envelope { msg_id, reply_to, body })
}

/// Code texte d'une erreur de fil (journaux).
pub fn wire(code: ErrorCode) -> WireError {
    wire_err(code)
}
