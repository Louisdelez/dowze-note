//! Client de synchronisation **sans E/S** (`docs/specs/api-serveur.md` §4.3, §5, §11).
//!
//! Le client ne fait ni réseau ni horloge : l'hôte lui passe les trames reçues, les
//! connexions / déconnexions et l'heure (`tick`) ; il renvoie des [`Output`] (trames à envoyer,
//! fermeture, événements pour l'application). La file d'envoi est celle de `nb-store` (ops
//! `Pending`), qui sert aussi de journal d'écriture anticipée ; les ops livrées sont écrites
//! durablement **avant** l'accusé `ops.received`.

use std::collections::{BTreeMap, BTreeSet};

use nb_model::ids::{OpId, Uuid};
use nb_model::op::Op;
use nb_model::sync::{AckStatus, NakError, OpAck};
use nb_proto::*;
use nb_store::{Mutation, OpReceipt, Store, StoreError, UploadState};

/// Configuration.
#[derive(Clone, Debug)]
pub struct SyncConfig {
    /// Appareil.
    pub device_id: Uuid,
    /// `<plateforme>/<version> (<build>)`.
    pub client: String,
    /// Jeton d'accès.
    pub access_token: String,
    /// Ops au plus par lot `ops.push`.
    pub max_batch_ops: usize,
    /// Octets au plus par lot.
    pub max_batch_bytes: usize,
    /// Graine du générateur de gigue (déterminisme des tests).
    pub jitter_seed: u64,
}

impl SyncConfig {
    /// Configuration par défaut.
    pub fn new(device_id: Uuid, client: impl Into<String>, access_token: impl Into<String>) -> Self {
        SyncConfig {
            device_id,
            client: client.into(),
            access_token: access_token.into(),
            max_batch_ops: 500,
            max_batch_bytes: MAX_BATCH_BYTES,
            jitter_seed: device_id.0 as u64 | 1,
        }
    }
}

/// Événement pour l'application.
#[derive(Clone, Debug, PartialEq)]
pub enum SyncEvent {
    /// Session ouverte (`welcome` reçu).
    Connected,
    /// Abonnement à une note ouvert.
    NoteOpened {
        /// Note.
        note: NoteId,
        /// Réplica attribué (site des ops locales).
        replica: ReplicaId,
        /// Rôle.
        role: Role,
    },
    /// Ops distantes, **déjà écrites durablement** : à passer à `Note::receive_all`.
    RemoteOps {
        /// Note.
        note: NoteId,
        /// Ops.
        ops: Vec<Op>,
    },
    /// Acquittements à passer à `Note::on_ack` (acceptée, doublon, refus définitif).
    Acks {
        /// Note.
        note: NoteId,
        /// Acquittements.
        acks: Vec<OpAck>,
    },
    /// Ops transitoires d'un pair : à passer à `Note::receive`.
    Transient {
        /// Note.
        note: NoteId,
        /// Ops.
        ops: Vec<Op>,
    },
    /// Pairs présents.
    Peers {
        /// Note.
        note: NoteId,
        /// Pairs.
        peers: Vec<Peer>,
    },
    /// Un pair est parti.
    PeerLeft {
        /// Note.
        note: NoteId,
        /// Réplica.
        replica: ReplicaId,
    },
    /// Accès retiré : passer la note en lecture seule ou la fermer.
    NoteRevoked {
        /// Note.
        note: NoteId,
        /// Motif.
        reason: RevokeReason,
    },
    /// Rattrapage à faire par `GET /v1/notes/{id}/log?after_seq=known_seq`, puis
    /// [`SyncClient::apply_log_chunk`].
    CatchUpViaRest {
        /// Note.
        note: NoteId,
        /// Dernier `server_seq` connu.
        known_seq: u64,
    },
    /// Delta de bibliothèque appliqué au curseur ; contenu à intégrer par l'application.
    LibraryDelta {
        /// Ajouts.
        upserts: Vec<LibraryItem>,
        /// Suppressions.
        removals: Vec<LibraryRemoval>,
    },
    /// La bibliothèque doit être relue entièrement (`GET /v1/library`).
    LibraryResync,
    /// Mutation refusée définitivement (retirée de la file).
    MutationRejected {
        /// Mutation.
        mutation: Uuid,
        /// Erreur.
        error: WireError,
    },
    /// Jeton expiré : appeler [`SyncClient::set_access_token`] puis reconnecter.
    AuthExpired,
    /// Client trop ancien : ne plus se reconnecter.
    ClientOutdated,
    /// Erreur serveur ou locale non fatale.
    Error(String),
    /// Ops écrites sous un site provisoire (avant l'attribution du réplica) réécrites sur le
    /// réplica dans le stockage : rouvrir la note depuis le stockage avec `SiteId(replica)`.
    Resited {
        /// Note.
        note: NoteId,
        /// Réplica.
        replica: ReplicaId,
        /// Ops réécrites.
        count: usize,
    },
    /// Erreur du serveur propre à une note (accès, note inconnue, surcharge…) : effacée par
    /// l'application dès qu'une opération de cette note réussit (`NoteOpened`, ops, acquittements).
    NoteError {
        /// Note.
        note: NoteId,
        /// Code.
        code: ErrorCode,
    },
    /// Droits du compte changés (`entitlements.changed`, contenu JSON de §3).
    EntitlementsChanged {
        /// JSON.
        json: String,
    },
    /// Notification du serveur (`notify` : `calendar_changed`, invitation, demande d'accès,
    /// mention dans un commentaire…), JSON avec un champ `type`.
    Notify {
        /// JSON.
        json: String,
    },
    /// Un instantané serveur est devenu la base locale de la note (rattrapage REST après
    /// suppression du début du journal) : rouvrir la note depuis le stockage.
    SnapshotLoaded {
        /// Note.
        note: NoteId,
        /// Dernier `server_seq` couvert.
        up_to_seq: u64,
    },
}

/// Action pour l'hôte.
#[derive(Clone, Debug, PartialEq)]
pub enum Output {
    /// Trame binaire à envoyer.
    Send(Vec<u8>),
    /// Fermer la connexion (battements manqués, protocole).
    Close,
    /// Événement.
    Event(SyncEvent),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Conn {
    Offline,
    Handshaking,
    Ready,
}

#[derive(Clone, Debug, Default)]
struct NoteSync {
    replica: Option<ReplicaId>,
    role: Option<Role>,
    opened: bool,
    revoked: bool,
    known_seq: u64,
    seen_above: BTreeSet<u64>,
    next_batch: u64,
    in_flight: BTreeMap<u64, Vec<OpId>>,
    in_flight_since: i64,
    retry_at: Option<i64>,
    retry_attempts: u32,
    resend_from: Option<u32>,
    /// Ouverte par le client lui-même pour envoyer des ops en attente d'une note que
    /// l'application n'a pas ouverte (copie, import, restauration…) ; refermée une fois vide.
    background: bool,
}

/// Client de synchronisation.
pub struct SyncClient {
    cfg: SyncConfig,
    conn: Conn,
    next_msg: u64,
    notes: BTreeMap<NoteId, NoteSync>,
    last_rx: i64,
    last_ping: i64,
    heartbeat_ms: u64,
    connected_at: i64,
    attempt: u32,
    reconnect_at: Option<i64>,
    no_reconnect: bool,
    resume_token: Option<String>,
    rng: u64,
    mutations_in_flight: BTreeSet<Uuid>,
    /// `library.resync` reçu : l'hôte doit lire `GET /v1/library` puis appeler
    /// [`SyncClient::apply_library_snapshot`].
    library_resync: bool,
    /// Dernière recherche des notes non ouvertes ayant des ops en attente.
    background_scan_at: i64,
    mutation_retry_at: Option<i64>,
    mutation_attempts: u32,
    presence_pending: BTreeMap<NoteId, PresenceState>,
    presence_last: BTreeMap<NoteId, i64>,
}

/// Délai au-delà duquel un lot sans résultat est renvoyé (ms).
pub const IN_FLIGHT_TIMEOUT_MS: i64 = 30_000;
/// Période de recherche des notes non ouvertes ayant des ops à envoyer.
pub const BACKGROUND_SCAN_MS: i64 = 2_000;

fn known_key(note: NoteId) -> String {
    format!("sync/{note}/known_seq")
}

fn replica_key(note: NoteId) -> String {
    format!("sync/{note}/replica")
}

/// Installe l'instantané serveur comme instantané local : il remplace l'instantané local (même
/// `covered`, si bien que toutes les ops stockées après restent en queue et que celles qu'il
/// couvre déjà sont ignorées à l'ouverture), seulement s'il le domine.
fn adopt_snapshot(note: NoteId, snap: &LogSnapshot, store: &mut dyn Store) -> Result<Result<(), String>, StoreError> {
    let server = match nb_model::note::Snapshot::decode(&snap.bytes) {
        Ok(s) => s,
        Err(e) => return Ok(Err(format!("instantané serveur illisible : {e}"))),
    };
    let local = store.latest_snapshot(note)?;
    if let Some(l) = &local {
        match nb_model::note::Snapshot::decode(&l.bytes) {
            Ok(ls) if server.clock.dominates(&ls.clock) => {}
            _ => return Ok(Err(format!("instantané serveur de {note} ignoré : il ne couvre pas l'instantané local"))),
        }
    }
    let covered = local.as_ref().map_or(0, |l| l.covered);
    let created_at = local.as_ref().map_or(server.time, |l| l.created_at.max(server.time));
    store.put_snapshot(note, &nb_store::SnapshotRecord { covered, created_at, bytes: snap.bytes.clone() }, 2)?;
    Ok(Ok(()))
}

/// Réécrit sur le réplica `replica` les ops en attente d'envoi portées par un autre site (site
/// provisoire de l'application, avant la première ouverture en ligne). Renvoie le nombre d'ops
/// réécrites.
///
/// `first` : le réplica vient d'être attribué (premier `note.opened` de l'appareil pour cette
/// note), donc aucune op en attente n'a jamais été envoyée. Toutes sont alors réécrites, y
/// compris celles qui portent par coïncidence le site du réplica (journal copié d'une autre
/// note) : sinon leur ordre de rang ne suivrait plus la causalité.
fn resite_pending(note: NoteId, replica: ReplicaId, first: bool, store: &mut dyn Store) -> Result<usize, String> {
    let s = |e: StoreError| e.to_string();
    let pending = store.pending_ops(note).map_err(s)?;
    if !pending.iter().any(|o| o.id.site.0 != replica) {
        return Ok(0);
    }
    let mut sites: Vec<nb_model::ids::SiteId> = pending.iter().map(|o| o.id.site).filter(|x| first || x.0 != replica).collect();
    sites.sort();
    sites.dedup();
    if sites.is_empty() {
        return Ok(0);
    }
    // Compteur et rang maximaux connus (journal stocké et instantané local).
    let all: Vec<Op> = store.ops_after(note, 0).map_err(s)?.into_iter().map(|x| x.op).collect();
    let snap = store.latest_snapshot(note).map_err(s)?.and_then(|r| nb_model::note::Snapshot::decode(&r.bytes).ok());
    let to = nb_model::ids::SiteId(replica);
    let max_counter = all.iter().map(|o| o.id.counter).max().unwrap_or(0).max(snap.as_ref().map_or(0, |x| x.clock.max_counter()));
    // Rang de départ : celui des ops du réplica qui ne sont pas réécrites.
    let rewritten = |o: &Op| sites.contains(&o.id.site) && pending.iter().any(|p| p.id == o.id);
    let last_seq = all.iter().filter(|o| o.id.site == to && !rewritten(o)).map(|o| o.seq).max().unwrap_or(0);
    let last_seq = if first { last_seq } else { last_seq.max(snap.as_ref().map_or(0, |x| x.clock.seq(to))) };
    // Tous les sites ensemble, dans l'ordre de Lamport (journal copié d'une note dupliquée :
    // plusieurs sites dont les ops dépendent les unes des autres).
    let r = nb_model::resite::resite_sites(&pending, &sites, to, max_counter, last_seq).map_err(|e| e.to_string())?;
    let changes: Vec<(nb_model::ids::OpId, Op)> = r.map.iter().map(|(old, new)| (*old, r.ops.iter().find(|o| o.id == *new).cloned().expect("op réécrite"))).collect();
    store.rewrite_pending_ops(note, &changes).map_err(s)
}

/// Vrai si une mutation `note.create` de `note` attend encore dans la file.
fn creation_pending(note: NoteId, store: &dyn Store) -> Result<bool, StoreError> {
    Ok(store.pending_mutations()?.iter().any(|m| {
        m.kind == "note.create" && postcard::from_bytes::<LibraryMutation>(&m.payload).is_ok_and(|lm| matches!(lm.kind, MutationKind::NoteCreate { note_id, .. } if note_id == note))
    }))
}

fn backoff(attempt: u32, base: u64, cap: u64) -> u64 {
    (base << attempt.min(16)).min(cap)
}

impl SyncClient {
    /// Nouveau client, hors ligne.
    pub fn new(cfg: SyncConfig) -> Self {
        let rng = cfg.jitter_seed | 1;
        SyncClient {
            cfg,
            conn: Conn::Offline,
            next_msg: 1,
            notes: BTreeMap::new(),
            last_rx: 0,
            last_ping: 0,
            heartbeat_ms: HEARTBEAT_MS,
            connected_at: 0,
            attempt: 0,
            reconnect_at: Some(0),
            no_reconnect: false,
            resume_token: None,
            rng,
            mutations_in_flight: BTreeSet::new(),
            library_resync: false,
            background_scan_at: i64::MIN,
            mutation_retry_at: None,
            mutation_attempts: 0,
            presence_pending: BTreeMap::new(),
            presence_last: BTreeMap::new(),
        }
    }

    /// Change le jeton d'accès (après rafraîchissement).
    pub fn set_access_token(&mut self, token: impl Into<String>) {
        self.cfg.access_token = token.into();
        self.no_reconnect = false;
    }

    /// Vrai si la session est ouverte.
    pub fn is_ready(&self) -> bool {
        self.conn == Conn::Ready
    }

    /// Instant de la prochaine tentative de connexion (`None` : connecté ou abandon).
    pub fn reconnect_at(&self) -> Option<i64> {
        if self.no_reconnect || self.conn != Conn::Offline {
            None
        } else {
            self.reconnect_at
        }
    }

    /// Dernier `server_seq` écrit durablement pour une note.
    pub fn known_seq(&self, note: NoteId) -> u64 {
        self.notes.get(&note).map_or(0, |n| n.known_seq)
    }

    /// Réplica attribué pour une note.
    pub fn replica(&self, note: NoteId) -> Option<ReplicaId> {
        self.notes.get(&note).and_then(|n| n.replica)
    }

    fn jitter(&mut self, ms: u64) -> u64 {
        // xorshift ; gigue ±20 %.
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        let f = 0.8 + (self.rng % 401) as f64 / 1000.0;
        (ms as f64 * f) as u64
    }

    fn frame(&mut self, body: Message, reply_to: Option<u64>) -> Output {
        let msg_id = self.next_msg;
        self.next_msg += 1;
        Output::Send(encode(&Envelope { msg_id, reply_to, body }))
    }

    // ------------------------------------------------------------------ connexion

    /// La connexion WebSocket est établie : envoie `hello`.
    pub fn on_connected(&mut self, now: i64) -> Vec<Output> {
        self.conn = Conn::Handshaking;
        self.last_rx = now;
        self.connected_at = now;
        self.reconnect_at = None;
        self.next_msg = 1;
        for n in self.notes.values_mut() {
            n.opened = false;
            n.in_flight.clear();
            n.next_batch = 0;
        }
        self.mutations_in_flight.clear();
        let hello = Message::Hello {
            protocol: PROTOCOL_VERSION,
            access_token: self.cfg.access_token.clone(),
            device_id: self.cfg.device_id,
            client: self.cfg.client.clone(),
            resume_token: self.resume_token.take(),
        };
        vec![self.frame(hello, None)]
    }

    /// La connexion est perdue : programme la reconnexion (0,5 s → 30 s, ±20 %, remise à
    /// zéro après 60 s de connexion stable). La file reste dans le stockage.
    pub fn on_disconnected(&mut self, now: i64) {
        if self.conn == Conn::Ready && now - self.connected_at >= 60_000 {
            self.attempt = 0;
        }
        self.conn = Conn::Offline;
        for n in self.notes.values_mut() {
            n.opened = false;
            n.in_flight.clear();
        }
        self.mutations_in_flight.clear();
        if self.reconnect_at.is_none() {
            let d = self.jitter(backoff(self.attempt, 500, 30_000));
            self.attempt += 1;
            self.reconnect_at = Some(now + d as i64);
        }
    }

    /// Ouvre (ou garde ouverte) la synchronisation d'une note.
    pub fn open_note(&mut self, note: NoteId, store: &dyn Store) -> Result<Vec<Output>, StoreError> {
        let known = store.setting(&known_key(note))?.and_then(|b| b.try_into().ok()).map(u64::from_le_bytes).unwrap_or(0);
        let replica = store.setting(&replica_key(note))?.and_then(|b| b.try_into().ok()).map(u16::from_le_bytes);
        let e = self.notes.entry(note).or_default();
        let already = e.opened;
        e.background = false;
        if already {
            return Ok(Vec::new());
        }
        if e.known_seq < known {
            e.known_seq = known;
        }
        if e.replica.is_none() {
            e.replica = replica;
        }
        Ok(if self.conn == Conn::Ready { self.send_open(note, store)? } else { Vec::new() })
    }

    /// Ferme la synchronisation d'une note.
    pub fn close_note(&mut self, note: NoteId) -> Vec<Output> {
        let was_open = self.notes.remove(&note).is_some_and(|n| n.opened);
        if was_open && self.conn == Conn::Ready {
            vec![self.frame(Message::NoteClose { note_id: note }, None)]
        } else {
            Vec::new()
        }
    }

    fn send_open(&mut self, note: NoteId, store: &dyn Store) -> Result<Vec<Output>, StoreError> {
        // Note créée localement dont la `note.create` n'est pas encore appliquée : le serveur ne
        // la connaît pas, l'ouverture attend le résultat de la mutation (renvoyée alors).
        if creation_pending(note, store)? {
            return Ok(Vec::new());
        }
        let count = store.tail_size(note, 0)?.0;
        let n = self.notes.get(&note).cloned().unwrap_or_default();
        Ok(vec![self.frame(Message::NoteOpen { note_id: note, replica_id: n.replica, known_seq: n.known_seq, known_op_count: count }, None)])
    }

    /// Notes non ouvertes par l'application qui ont des ops en attente : abonnées en arrière-plan
    /// le temps de les envoyer. La synchronisation ne dépend donc pas des notes ouvertes.
    fn adopt_pending_notes(&mut self, now: i64, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        let mut out = Vec::new();
        if self.conn != Conn::Ready || store.library_state()?.sequence_id == 0 {
            return Ok(out);
        }
        self.background_scan_at = now;
        for note in store.notes_with_pending_ops()? {
            if self.notes.contains_key(&note) {
                continue;
            }
            out.extend(self.open_note(note, store)?);
            if let Some(n) = self.notes.get_mut(&note) {
                n.background = true;
            }
        }
        Ok(out)
    }

    /// Note d'arrière-plan entièrement envoyée : désabonnement.
    fn release_if_done(&mut self, note: NoteId, store: &dyn Store) -> Result<Vec<Output>, StoreError> {
        let done = self.notes.get(&note).is_some_and(|n| n.background && n.opened && n.in_flight.is_empty());
        if done && store.pending_ops(note)?.is_empty() {
            return Ok(self.close_note(note));
        }
        Ok(Vec::new())
    }

    /// Lève l'attente avant renvoi d'une note (un asset vient d'être téléversé : les ops refusées
    /// avec `asset_pending` peuvent repartir tout de suite).
    pub fn retry_now(&mut self, note: NoteId, now: i64, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        if let Some(n) = self.notes.get_mut(&note) {
            n.retry_at = None;
            n.retry_attempts = 0;
        }
        self.push_note(note, now, store)
    }

    /// Notes abonnées en arrière-plan (diagnostic, tests).
    pub fn background_notes(&self) -> Vec<NoteId> {
        self.notes.iter().filter(|(_, n)| n.background).map(|(k, _)| *k).collect()
    }

    /// Avance l'horloge : battements, renvois programmés, présence regroupée.
    pub fn tick(&mut self, now: i64, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        let mut out = Vec::new();
        if self.conn == Conn::Offline {
            return Ok(out);
        }
        let hb = self.heartbeat_ms as i64;
        if now - self.last_rx > hb * MISSED_HEARTBEATS as i64 {
            out.push(Output::Close);
            self.on_disconnected(now);
            return Ok(out);
        }
        if self.conn != Conn::Ready {
            return Ok(out);
        }
        if now - self.last_ping >= hb {
            self.last_ping = now;
            out.push(self.frame(Message::Ping, None));
        }
        let pending: Vec<(NoteId, PresenceState)> = self
            .presence_pending
            .iter()
            .filter(|(n, _)| now - self.presence_last.get(*n).copied().unwrap_or(i64::MIN / 2) >= 100)
            .map(|(n, s)| (*n, s.clone()))
            .collect();
        for (n, s) in pending {
            self.presence_pending.remove(&n);
            self.presence_last.insert(n, now);
            out.push(self.frame(Message::PresenceSet { note_id: n, state: s }, None));
        }
        // Résultat jamais reçu (trame perdue sans coupure) : on renvoie ; le serveur répondra
        // « doublon » pour ce qu'il a déjà.
        for n in self.notes.values_mut() {
            if !n.in_flight.is_empty() && now - n.in_flight_since > IN_FLIGHT_TIMEOUT_MS {
                n.in_flight.clear();
            }
        }
        if now.saturating_sub(self.background_scan_at) >= BACKGROUND_SCAN_MS {
            out.extend(self.adopt_pending_notes(now, store)?);
        }
        out.extend(self.flush(now, store)?);
        Ok(out)
    }

    // ------------------------------------------------------------------ envoi

    /// Pousse les ops locales en attente (à appeler après chaque `append_ops` local) et les
    /// mutations de bibliothèque.
    pub fn flush(&mut self, now: i64, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        let mut out = Vec::new();
        if self.conn != Conn::Ready {
            return Ok(out);
        }
        let notes: Vec<NoteId> = self.notes.keys().copied().collect();
        for note in notes {
            out.extend(self.push_note(note, now, store)?);
        }
        out.extend(self.push_mutations(now, store)?);
        Ok(out)
    }

    fn push_note(&mut self, note: NoteId, now: i64, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        let Some(n) = self.notes.get(&note) else { return Ok(Vec::new()) };
        let can_write = matches!(n.role, Some(Role::Editor | Role::Owner));
        if !n.opened || n.revoked || !can_write || n.retry_at.is_some_and(|t| now < t) || !n.in_flight.is_empty() {
            return Ok(Vec::new());
        }
        let Some(replica) = n.replica else { return Ok(Vec::new()) };
        let mut ops: Vec<Op> = match n.resend_from {
            // Après `out_of_order` : renvoyer toutes les ops du réplica à partir du rang attendu
            // (le serveur répondra « doublon » pour celles qu'il a déjà).
            Some(from) => store.ops_after(note, 0)?.into_iter().map(|s| s.op).filter(|o| o.id.site.0 == replica && o.seq >= from).collect(),
            None => store.pending_ops(note)?.into_iter().filter(|o| o.id.site.0 == replica).collect(),
        };
        ops.sort_by_key(|o| o.seq);
        ops.truncate(self.cfg.max_batch_ops * 8);
        if ops.is_empty() {
            return Ok(Vec::new());
        }
        let wire: Vec<WireOp> = ops.iter().map(WireOp::from_op).collect();
        let mut out = Vec::new();
        for batch in split_batches(wire, self.cfg.max_batch_bytes) {
            for chunk in batch.chunks(self.cfg.max_batch_ops) {
                let n = self.notes.get_mut(&note).expect("note présente");
                n.next_batch += 1;
                let batch_id = n.next_batch;
                n.in_flight.insert(batch_id, chunk.iter().map(|o| o.id).collect());
                n.in_flight_since = now;
                out.push(self.frame(Message::OpsPush { note_id: note, batch_id, ops: chunk.to_vec() }, None));
            }
        }
        if let Some(n) = self.notes.get_mut(&note) {
            n.resend_from = None;
        }
        Ok(out)
    }

    /// Envoie des ops transitoires (perdues hors ligne, jamais stockées).
    pub fn send_transient(&mut self, note: NoteId, ops: &[Op]) -> Vec<Output> {
        if self.conn != Conn::Ready || !self.notes.get(&note).is_some_and(|n| n.opened) {
            return Vec::new();
        }
        let ops = ops.iter().filter(|o| o.is_transient()).map(WireOp::from_op).collect();
        vec![self.frame(Message::OpsTransient { note_id: note, ops }, None)]
    }

    /// Met à jour la présence locale (envoyée au plus toutes les 100 ms, la dernière gagne).
    pub fn set_presence(&mut self, note: NoteId, state: PresenceState, now: i64) -> Vec<Output> {
        let last = self.presence_last.get(&note).copied().unwrap_or(i64::MIN / 2);
        if self.conn == Conn::Ready && now - last >= 100 {
            self.presence_last.insert(note, now);
            self.presence_pending.remove(&note);
            vec![self.frame(Message::PresenceSet { note_id: note, state }, None)]
        } else {
            self.presence_pending.insert(note, state);
            Vec::new()
        }
    }

    // ------------------------------------------------------------------ bibliothèque

    /// Met une mutation de bibliothèque en file (clé d'idempotence fournie par l'hôte) et
    /// l'envoie si possible.
    pub fn enqueue_mutation(&mut self, m: LibraryMutation, now: i64, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        let payload = postcard::to_allocvec(&m).map_err(|e| StoreError::Corrupt(e.to_string()))?;
        store.enqueue_mutation(&Mutation { key: m.mutation_id, timestamp: m.issued_at_ms, kind: m.kind.name().into(), payload })?;
        self.push_mutations(now, store)
    }

    fn push_mutations(&mut self, now: i64, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        if self.conn != Conn::Ready || !self.mutations_in_flight.is_empty() || self.mutation_retry_at.is_some_and(|t| now < t) {
            return Ok(Vec::new());
        }
        // Rien avant la première synchronisation de la bibliothèque : l'espace privé local doit
        // d'abord prendre l'identifiant de celui du serveur (les mutations en file sont réécrites).
        if store.library_state()?.sequence_id == 0 || self.library_resync {
            return Ok(Vec::new());
        }
        let mut list = Vec::new();
        for m in store.pending_mutations()?.into_iter().take(MAX_MUTATIONS_PER_BATCH) {
            match postcard::from_bytes::<LibraryMutation>(&m.payload) {
                Ok(lm) => {
                    self.mutations_in_flight.insert(lm.mutation_id);
                    list.push(lm);
                }
                Err(_) => store.remove_mutations(&[m.key])?,
            }
        }
        if list.is_empty() {
            return Ok(Vec::new());
        }
        Ok(vec![self.frame(Message::LibraryMutate { mutations: list }, None)])
    }

    /// Vrai quand la bibliothèque doit être relue entièrement (`GET /v1/library`), puis passée à
    /// [`SyncClient::apply_library_snapshot`].
    pub fn library_resync_needed(&self) -> bool {
        self.library_resync
    }

    /// Intègre l'état complet de la bibliothèque (corps JSON de `GET /v1/library`) : écritures,
    /// retraits, séquence, puis reprise des deltas (`library.watch`) et des mutations en file.
    pub fn apply_library_snapshot(&mut self, json: &[u8], now: i64, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        let (seq, items) = match crate::library::parse_library_json(json) {
            Ok(x) => x,
            Err(e) => return Ok(vec![Output::Event(SyncEvent::Error(format!("bibliothèque illisible : {e}")))]),
        };
        crate::library::apply_full(store, &items, now)?;
        let mut lib = store.library_state()?;
        lib.sequence_id = seq;
        store.set_library_state(&lib)?;
        self.library_resync = false;
        let mut out = vec![Output::Event(SyncEvent::LibraryDelta { upserts: items, removals: Vec::new() })];
        if self.conn == Conn::Ready {
            out.push(self.frame(Message::LibraryWatch { after_seq: seq }, None));
            out.extend(self.push_mutations(now, store)?);
        }
        Ok(out)
    }

    /// Intègre un morceau de journal obtenu par REST (`GET /log`), puis rouvre la note.
    ///
    /// Si le morceau porte un instantané (début du journal supprimé côté serveur), il devient
    /// l'instantané local de la note — à condition de couvrir l'instantané local existant, sinon
    /// des ops locales seraient perdues (erreur signalée) — et `SyncEvent::SnapshotLoaded`
    /// demande à l'application de rouvrir la note depuis le stockage.
    pub fn apply_log_chunk(&mut self, chunk: &LogChunk, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        let mut out = Vec::new();
        let note = chunk.note_id;
        if !self.remote_ready(note, store, &mut out)? {
            return Ok(out);
        }
        if let Some(snap) = chunk.snapshot.as_ref().filter(|s| s.up_to_seq > self.known_seq(note)) {
            match adopt_snapshot(note, snap, store)? {
                Ok(()) => {
                    let n = self.notes.entry(note).or_default();
                    n.known_seq = snap.up_to_seq;
                    n.seen_above.retain(|s| *s > snap.up_to_seq);
                    store.set_setting(&known_key(note), &snap.up_to_seq.to_le_bytes())?;
                    out.push(Output::Event(SyncEvent::SnapshotLoaded { note, up_to_seq: snap.up_to_seq }));
                }
                Err(why) => out.push(Output::Event(SyncEvent::Error(why))),
            }
        }
        self.store_delivered(chunk.note_id, &chunk.ops, store, &mut out)?;
        if self.conn == Conn::Ready {
            out.extend(self.send_open(chunk.note_id, store)?);
        }
        Ok(out)
    }

    fn mark_seen(&mut self, note: NoteId, seqs: impl IntoIterator<Item = u64>, store: &mut dyn Store) -> Result<(), StoreError> {
        let Some(n) = self.notes.get_mut(&note) else { return Ok(()) };
        let before = n.known_seq;
        for s in seqs {
            if s > n.known_seq {
                n.seen_above.insert(s);
            }
        }
        while n.seen_above.remove(&(n.known_seq + 1)) {
            n.known_seq += 1;
        }
        if n.known_seq != before {
            store.set_setting(&known_key(note), &n.known_seq.to_le_bytes())?;
        }
        Ok(())
    }

    /// Vrai si les ops distantes de `note` peuvent être écrites : aucune op locale n'attend plus
    /// son réplica. Les ops d'un site provisoire sont réécrites sur le réplica s'il est connu ;
    /// sinon l'écriture est différée (une op distante pourrait sinon partager l'identifiant d'une
    /// op locale jamais envoyée et l'une des deux serait perdue).
    fn remote_ready(&mut self, note: NoteId, store: &mut dyn Store, out: &mut Vec<Output>) -> Result<bool, StoreError> {
        let replica = self.notes.get(&note).and_then(|n| n.replica);
        if !store.pending_ops(note)?.iter().any(|o| Some(o.id.site.0) != replica) {
            return Ok(true);
        }
        let Some(r) = replica else {
            out.push(Output::Event(SyncEvent::Error(format!("{note} : réplica pas encore attribué, ops distantes différées"))));
            return Ok(false);
        };
        match resite_pending(note, r, false, store) {
            Ok(0) => Ok(true),
            Ok(count) => {
                out.push(Output::Event(SyncEvent::Resited { note, replica: r, count }));
                Ok(true)
            }
            Err(e) => {
                out.push(Output::Event(SyncEvent::Error(e)));
                Ok(false)
            }
        }
    }

    fn store_delivered(&mut self, note: NoteId, ops: &[DeliveredOp], store: &mut dyn Store, out: &mut Vec<Output>) -> Result<bool, StoreError> {
        if !self.remote_ready(note, store, out)? {
            return Ok(false);
        }
        let mut decoded = Vec::with_capacity(ops.len());
        let mut receipts = Vec::with_capacity(ops.len());
        for d in ops {
            if d.op.id.site.is_provisional() {
                // Jamais émis par un client conforme : refusé plutôt que confondu avec une op locale.
                out.push(Output::Event(SyncEvent::Error(format!("op livrée sous un site provisoire : {}", d.op.id))));
                continue;
            }
            match d.to_op() {
                Ok(op) => {
                    receipts.push(OpReceipt { id: op.id, server_seq: Some(d.server_seq), server_time: Some(d.server_time_ms) });
                    decoded.push(op);
                }
                Err(e) => out.push(Output::Event(SyncEvent::Error(format!("op livrée illisible : {e}")))),
            }
        }
        // Écriture durable avant tout accusé.
        store.append_ops(note, &decoded, UploadState::Uploaded)?;
        store.mark_uploaded(note, &receipts)?;
        self.mark_seen(note, ops.iter().map(|d| d.server_seq), store)?;
        if !decoded.is_empty() {
            out.push(Output::Event(SyncEvent::RemoteOps { note, ops: decoded }));
        }
        Ok(true)
    }

    // ------------------------------------------------------------------ réception

    /// Traite une trame reçue.
    pub fn on_frame(&mut self, bytes: &[u8], now: i64, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        self.last_rx = now;
        let env = match decode(bytes) {
            Ok(e) => e,
            Err(e) => return Ok(vec![Output::Event(SyncEvent::Error(e.to_string()))]),
        };
        let mut out = Vec::new();
        match env.body {
            Message::Welcome { heartbeat_ms, .. } => {
                self.conn = Conn::Ready;
                self.heartbeat_ms = heartbeat_ms.max(1_000);
                self.last_ping = now;
                out.push(Output::Event(SyncEvent::Connected));
                let after = store.library_state()?.sequence_id;
                out.push(self.frame(Message::LibraryWatch { after_seq: after }, None));
                let notes: Vec<NoteId> = self.notes.keys().copied().collect();
                for n in notes {
                    out.extend(self.send_open(n, store)?);
                }
                out.extend(self.push_mutations(now, store)?);
            }
            Message::Goodbye { reason, resume_token, reconnect_after_ms } => {
                out.push(Output::Close);
                self.resume_token = resume_token;
                self.on_disconnected(now);
                match reason {
                    GoodbyeReason::AuthExpired => {
                        self.no_reconnect = true;
                        out.push(Output::Event(SyncEvent::AuthExpired));
                    }
                    GoodbyeReason::ClientOutdated => {
                        self.no_reconnect = true;
                        out.push(Output::Event(SyncEvent::ClientOutdated));
                    }
                    _ => {
                        if let Some(d) = reconnect_after_ms {
                            self.reconnect_at = Some(now + d as i64);
                        }
                    }
                }
            }
            Message::Ping => out.push(self.frame(Message::Pong, Some(env.msg_id))),
            Message::Pong => {}
            Message::Error { error, note_id } => match (error.code, note_id) {
                (ErrorCode::CatchUpViaRest, Some(note)) => {
                    out.push(Output::Event(SyncEvent::CatchUpViaRest { note, known_seq: self.known_seq(note) }));
                }
                (ErrorCode::Unauthenticated, _) => {
                    self.no_reconnect = true;
                    out.push(Output::Close);
                    self.on_disconnected(now);
                    out.push(Output::Event(SyncEvent::AuthExpired));
                }
                (code, Some(note)) => out.push(Output::Event(SyncEvent::NoteError { note, code })),
                (code, None) => out.push(Output::Event(SyncEvent::Error(format!("{code:?}")))),
            },
            Message::NoteOpened { note_id, replica_id, role, .. } => {
                let first = store.setting(&replica_key(note_id))?.is_none();
                store.set_setting(&replica_key(note_id), &replica_id.to_le_bytes())?;
                let n = self.notes.entry(note_id).or_default();
                n.opened = true;
                n.revoked = false;
                n.replica = Some(replica_id);
                n.role = Some(role);
                // Ops écrites avant l'attribution du réplica (site provisoire) : réécrites sur le
                // réplica avant tout envoi, puis l'application rouvre la note (`Resited`).
                let resited = resite_pending(note_id, replica_id, first, store);
                out.push(Output::Event(SyncEvent::NoteOpened { note: note_id, replica: replica_id, role }));
                match resited {
                    Ok(0) => {}
                    Ok(count) => out.push(Output::Event(SyncEvent::Resited { note: note_id, replica: replica_id, count })),
                    Err(e) => out.push(Output::Event(SyncEvent::Error(e))),
                }
                out.extend(self.push_note(note_id, now, store)?);
            }
            Message::NoteRevoked { note_id, reason } => {
                if let Some(n) = self.notes.get_mut(&note_id) {
                    n.revoked = true;
                    n.opened = false;
                    n.in_flight.clear();
                }
                out.push(Output::Event(SyncEvent::NoteRevoked { note: note_id, reason }));
            }
            Message::OpsResult { note_id, batch_id, results, .. } => {
                out.extend(self.on_ops_result(note_id, batch_id, results, now, store)?);
            }
            Message::OpsDeliver { note_id, delivery_id, to_seq, ops, .. } => {
                // Non écrites (réplica en attente) : pas d'accusé, le serveur relivrera.
                if self.store_delivered(note_id, &ops, store, &mut out)? {
                    out.push(self.frame(Message::OpsReceived { note_id, delivery_id, up_to_seq: to_seq }, Some(env.msg_id)));
                }
            }
            Message::OpsTransient { note_id, ops } => {
                let ops: Vec<Op> = ops.iter().filter_map(|w| w.to_op().ok()).collect();
                out.push(Output::Event(SyncEvent::Transient { note: note_id, ops }));
            }
            Message::PresencePeers { note_id, peers } => out.push(Output::Event(SyncEvent::Peers { note: note_id, peers })),
            Message::PresenceLeft { note_id, replica_id } => out.push(Output::Event(SyncEvent::PeerLeft { note: note_id, replica: replica_id })),
            Message::LibraryDelta { from_seq, to_seq, upserts, removals } => {
                let seq = store.library_state()?.sequence_id;
                if from_seq > seq + 1 && to_seq > seq {
                    // Trou dans la séquence : relecture complète.
                    self.library_resync = true;
                    out.push(Output::Event(SyncEvent::LibraryResync));
                } else if to_seq > seq {
                    crate::library::apply_delta(store, &upserts, &removals, now)?;
                    let mut lib = store.library_state()?;
                    lib.sequence_id = to_seq;
                    store.set_library_state(&lib)?;
                    out.push(Output::Event(SyncEvent::LibraryDelta { upserts, removals }));
                    out.extend(self.push_mutations(now, store)?);
                }
            }
            Message::LibraryResync => {
                self.library_resync = true;
                out.push(Output::Event(SyncEvent::LibraryResync));
            }
            Message::LibraryMutateResult { results, .. } => {
                let mut done = Vec::new();
                let mut retry = false;
                for r in results {
                    self.mutations_in_flight.remove(&r.mutation_id);
                    match r.status {
                        MutationStatus::Applied | MutationStatus::AlreadyApplied => done.push(r.mutation_id),
                        MutationStatus::Rejected(e) if !e.retryable => {
                            done.push(r.mutation_id);
                            out.push(Output::Event(SyncEvent::MutationRejected { mutation: r.mutation_id, error: e }));
                        }
                        MutationStatus::Rejected(e) => {
                            retry = true;
                            let d = e.retry_after_ms.unwrap_or_else(|| backoff(self.mutation_attempts, 1_000, 60_000));
                            self.mutation_retry_at = Some(now + d as i64);
                        }
                    }
                }
                self.mutations_in_flight.clear();
                store.remove_mutations(&done)?;
                // Une note créée localement n'existait pas encore côté serveur à son ouverture :
                // la rouvrir maintenant que `note.create` est appliquée.
                if !done.is_empty() {
                    let closed: Vec<NoteId> = self.notes.iter().filter(|(_, n)| !n.opened && !n.revoked).map(|(k, _)| *k).collect();
                    for n in closed {
                        out.extend(self.send_open(n, store)?);
                    }
                }
                if retry {
                    self.mutation_attempts += 1;
                } else {
                    self.mutation_attempts = 0;
                    self.mutation_retry_at = None;
                    out.extend(self.push_mutations(now, store)?);
                }
            }
            Message::EntitlementsChanged { json } => out.push(Output::Event(SyncEvent::EntitlementsChanged { json })),
            Message::Notify { json } => out.push(Output::Event(SyncEvent::Notify { json })),
            other => out.push(Output::Event(SyncEvent::Error(format!("message inattendu : {other:?}")))),
        }
        Ok(out)
    }

    fn on_ops_result(&mut self, note: NoteId, batch_id: u64, results: Vec<OpResult>, now: i64, store: &mut dyn Store) -> Result<Vec<Output>, StoreError> {
        let mut out = Vec::new();
        let mut receipts = Vec::new();
        let mut acks = Vec::new();
        let mut seqs = Vec::new();
        let mut retry: Option<(Option<u64>, Option<u32>)> = None;
        for r in results {
            match r.status {
                OpStatus::Accepted { server_seq, server_time_ms } | OpStatus::Duplicate { server_seq, server_time_ms } => {
                    receipts.push(OpReceipt { id: r.op_id, server_seq: Some(server_seq), server_time: Some(server_time_ms) });
                    acks.push(OpAck { id: r.op_id, server_time: Some(server_time_ms), server_seq: Some(server_seq), status: AckStatus::Accepted });
                    seqs.push(server_seq);
                }
                OpStatus::Rejected { error, .. } if !error.retryable => {
                    // Règle 3 : retirée de la file, remplacée par une op neutre.
                    store.neutralize_op(note, r.op_id)?;
                    acks.push(OpAck {
                        id: r.op_id,
                        server_time: None,
                        server_seq: None,
                        status: AckStatus::Rejected { error: nak_of(error.code), retryable: false, retry_after_ms: None },
                    });
                }
                OpStatus::Rejected { error, expected_seq } => {
                    if retry.is_none() {
                        retry = Some((error.retry_after_ms, expected_seq));
                    }
                }
            }
        }
        store.mark_uploaded(note, &receipts)?;
        self.mark_seen(note, seqs, store)?;
        if !acks.is_empty() {
            out.push(Output::Event(SyncEvent::Acks { note, acks }));
        }
        let Some(n) = self.notes.get_mut(&note) else { return Ok(out) };
        n.in_flight.remove(&batch_id);
        match retry {
            Some((after, expected)) => {
                // Règles 4 et 5 : le reste du lot et les lots suivants repartiront ensemble.
                n.in_flight.clear();
                let d = after.unwrap_or_else(|| backoff(n.retry_attempts, 1_000, 60_000));
                n.retry_attempts += 1;
                n.retry_at = Some(now + d as i64);
                if let Some(e) = expected {
                    n.resend_from = Some(e);
                }
            }
            None => {
                n.retry_attempts = 0;
                n.retry_at = None;
                if n.in_flight.is_empty() {
                    out.extend(self.push_note(note, now, store)?);
                }
            }
        }
        out.extend(self.release_if_done(note, store)?);
        Ok(out)
    }
}

fn nak_of(code: ErrorCode) -> NakError {
    match code {
        ErrorCode::Forbidden => NakError::PermissionDenied,
        ErrorCode::NoteReadonly => NakError::NoteIsReadonly,
        ErrorCode::NotePurged | ErrorCode::NotFound => NakError::NonexistentNote,
        ErrorCode::Unauthenticated | ErrorCode::InvalidCredentials => NakError::InvalidCredentials,
        _ => NakError::ValidationError,
    }
}
