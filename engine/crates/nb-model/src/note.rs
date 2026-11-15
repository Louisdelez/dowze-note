//! Réplique complète d'une note pour un site : horloge locale, réception des ops distantes,
//! journal, annulation, présence, file d'envoi, instantanés et historique.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::codec::{self, CodecError, ContentKind};
use crate::engine::{Delivery, Engine};
use crate::ids::{OpId, SiteId, Uuid};
use crate::log::{NeedSnapshot, OpLog};
use crate::op::{Op, Payload, Transient};
use crate::presence::PresenceTracker;
use crate::state::NoteState;
use crate::sync::{AckOutcome, OpAck, OpQueue, VersionVector};
use crate::undo::{self, Stack, UndoManager};

/// Version du schéma des ops (enregistrée dans les instantanés).
pub const SCHEMA_VERSION: u16 = 1;

/// En-tête d'une note.
#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct NoteHeader {
    /// Identifiant de la note.
    pub note_id: Uuid,
    /// Création (ms epoch).
    pub created_at: i64,
    /// Créateur (identifiant utilisateur texte).
    pub creator: Option<String>,
    /// Identifiant de la note iOS d'origine (notes migrées).
    pub legacy_note_id: Option<Uuid>,
    /// Version du schéma des ops.
    pub schema: u16,
}

/// Instantané : état matérialisé + vecteur de version + ops reçues non encore applicables.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    /// En-tête.
    pub header: NoteHeader,
    /// État.
    pub state: NoteState,
    /// Ops couvertes.
    pub clock: VersionVector,
    /// Horodatage de la dernière op couverte (ms epoch).
    pub time: i64,
    /// Ops en attente de dépendances.
    pub pending: Vec<Op>,
}

#[derive(Serialize)]
struct SnapshotRef<'a> {
    header: &'a NoteHeader,
    state: &'a NoteState,
    clock: &'a VersionVector,
    time: i64,
    pending: Vec<&'a Op>,
}

impl Snapshot {
    /// Décode un instantané.
    pub fn decode(bytes: &[u8]) -> Result<Snapshot, CodecError> {
        codec::unwrap(ContentKind::Snapshot, bytes)
    }
}

/// Règles de découpage de l'historique en versions (`api-serveur.md` §9).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SessionRules {
    /// Pause qui ouvre une nouvelle version (ms).
    pub idle_gap_ms: i64,
    /// Durée maximale d'une version (ms).
    pub max_duration_ms: i64,
    /// Part du texte de la note dont l'effacement provoque une coupure avant l'op.
    pub mass_delete_ratio: f64,
}

impl Default for SessionRules {
    /// 10 min sans op, 30 min au plus, coupure avant un effacement de 90 % du texte.
    fn default() -> Self {
        SessionRules { idle_gap_ms: 10 * 60_000, max_duration_ms: 30 * 60_000, mass_delete_ratio: 0.9 }
    }
}

/// Version de l'historique (session d'édition).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistorySession {
    /// Horodatage de la première op.
    pub start: i64,
    /// Horodatage de la dernière op.
    pub end: i64,
    /// Nombre d'ops.
    pub op_count: usize,
    /// Dernière op (identifiant de version ; voir [`Note::state_through`]).
    pub last_op: OpId,
    /// Sites auteurs.
    pub sites: Vec<SiteId>,
}

/// Erreur d'historique.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryError {
    /// L'instant demandé précède la base compactée.
    Compacted {
        /// Plus ancien instant reconstructible.
        earliest: i64,
    },
    /// Base illisible.
    Codec(String),
}

impl core::fmt::Display for HistoryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            HistoryError::Compacted { earliest } => write!(f, "historique compacté avant {earliest}"),
            HistoryError::Codec(e) => write!(f, "base d'historique illisible : {e}"),
        }
    }
}

impl std::error::Error for HistoryError {}

/// Base d'historique : état compacté (encodé) et ops qu'il couvre.
#[derive(Clone, Debug, Default)]
struct HistoryBase {
    /// État encodé (`None` = note vide).
    bytes: Option<Vec<u8>>,
    clock: VersionVector,
    /// Horodatage de la dernière op couverte.
    time: i64,
}

/// Réplique d'une note pour un site.
#[derive(Clone, Debug)]
pub struct Note {
    header: NoteHeader,
    site: SiteId,
    lamport: u32,
    engine: Engine,
    log: OpLog,
    base: HistoryBase,
    latest_time: i64,
    undo: UndoManager,
    presence: PresenceTracker,
    outbox: OpQueue,
    now: i64,
    audio_time: Option<i64>,
    applied_buf: Vec<Op>,
    rejected: BTreeSet<OpId>,
    /// Ops émises par l'annulation / le rétablissement de ce site (voir
    /// [`undo::retain_owned_by`]).
    restorers: BTreeSet<OpId>,
}

impl Note {
    /// Nouvelle note vide pour le site `site`.
    pub fn new(header: NoteHeader, site: SiteId) -> Self {
        Note {
            header,
            site,
            lamport: 0,
            engine: Engine::new(),
            log: OpLog::new(),
            base: HistoryBase { time: i64::MIN, ..Default::default() },
            latest_time: i64::MIN,
            undo: UndoManager::new(),
            presence: PresenceTracker::new(),
            outbox: OpQueue::new(),
            now: 0,
            audio_time: None,
            applied_buf: Vec::new(),
            rejected: BTreeSet::new(),
            restorers: BTreeSet::new(),
        }
    }

    /// En-tête.
    pub fn header(&self) -> &NoteHeader {
        &self.header
    }

    /// Site local.
    pub fn site(&self) -> SiteId {
        self.site
    }

    /// État matérialisé (pour le rendu).
    pub fn state(&self) -> &NoteState {
        self.engine.state()
    }

    /// Vecteur de version.
    pub fn version(&self) -> &VersionVector {
        self.engine.clock()
    }

    /// Journal des ops depuis la base.
    pub fn log(&self) -> &OpLog {
        &self.log
    }

    /// Ops reçues en attente de dépendances.
    pub fn pending_len(&self) -> usize {
        self.engine.pending_len()
    }

    /// Présence des pairs et interactions transitoires.
    pub fn presence(&self) -> &PresenceTracker {
        &self.presence
    }

    /// Pile d'annulation.
    pub fn undo_manager(&mut self) -> &mut UndoManager {
        &mut self.undo
    }

    /// Fixe l'heure de l'hôte (ms epoch) utilisée pour horodater les ops locales ; expire les
    /// présences périmées.
    pub fn set_time(&mut self, now_ms: i64) {
        self.now = now_ms;
        self.presence.expire(now_ms);
    }

    /// Fixe la position de l'enregistrement audio en cours (`None` hors enregistrement).
    pub fn set_audio_time(&mut self, t: Option<i64>) {
        self.audio_time = t;
    }

    /// Position de l'enregistrement audio en cours, utilisée pour horodater les ops locales.
    pub fn audio_time(&self) -> Option<i64> {
        self.audio_time
    }

    fn next_id(&mut self) -> OpId {
        self.lamport = self.lamport.max(self.engine.clock().max_counter()) + 1;
        OpId::new(self.site, self.lamport)
    }

    fn make_op(&mut self, payload: Payload) -> Op {
        let id = self.next_id();
        Op {
            id,
            seq: self.engine.clock().seq(self.site) + 1,
            client_time: self.now,
            server_time: None,
            audio_time: self.audio_time,
            transient: None,
            payload,
        }
    }

    fn integrate(&mut self, op: Op) -> Delivery {
        self.lamport = self.lamport.max(op.id.counter);
        if op.is_transient() {
            self.presence.receive(op, self.now);
            return Delivery::Transient;
        }
        let mut applied = core::mem::take(&mut self.applied_buf);
        let d = self.engine.receive(op, &mut applied);
        for op in applied.drain(..) {
            self.latest_time = self.latest_time.max(op.time());
            self.log.push(op);
        }
        self.applied_buf = applied;
        d
    }

    fn commit_inner(&mut self, payload: Payload) -> (OpId, Vec<undo::InverseStep>) {
        let op = self.make_op(payload);
        let inverse = undo::inverse_of(self.engine.state(), &op);
        (self.publish(op), inverse)
    }

    /// File d'envoi puis application d'une op locale déjà construite.
    fn publish(&mut self, op: Op) -> OpId {
        let id = op.id;
        self.outbox.push(op.clone());
        let d = self.integrate(op);
        debug_assert!(matches!(d, Delivery::Applied(_)), "op locale non applicable : {d:?}");
        id
    }

    /// Émet une op locale : l'applique, la journalise, la met dans la file d'envoi et
    /// enregistre son inverse pour l'annulation.
    pub fn commit(&mut self, payload: Payload) -> OpId {
        let (id, inverse) = self.commit_inner(payload);
        self.undo.record(inverse);
        id
    }

    /// Émet une op locale **sans entrée d'annulation** (arrivée d'un enregistrement audio, ops
    /// produites par le système) : même identifiant, rang, horodatages et file d'envoi que
    /// [`Note::commit`], mais les piles d'annulation et de rétablissement ne sont pas touchées.
    /// Une annulation ultérieure d'une autre op reste sûre : les inverses sont gardés par l'op
    /// d'origine et ne défont jamais celle-ci.
    pub fn commit_untracked(&mut self, payload: Payload) -> OpId {
        let op = self.make_op(payload);
        self.publish(op)
    }

    /// Émet plusieurs ops annulables en une seule étape.
    pub fn commit_group(&mut self, payloads: impl IntoIterator<Item = Payload>) -> Vec<OpId> {
        self.undo.begin_group();
        let ids = payloads.into_iter().map(|p| self.commit(p)).collect();
        self.undo.end_group();
        ids
    }

    /// Construit une op transitoire (aperçu, présence) à diffuser telle quelle ; elle n'est ni
    /// appliquée à l'état ni journalisée.
    pub fn make_transient(&mut self, payload: Payload, interaction: Option<Transient>) -> Op {
        let id = self.next_id();
        Op {
            id,
            seq: 0,
            client_time: self.now,
            server_time: None,
            audio_time: self.audio_time,
            transient: interaction,
            payload,
        }
    }

    /// Reçoit une op distante (n'importe quel ordre, doublons tolérés).
    pub fn receive(&mut self, op: Op) -> Delivery {
        self.integrate(op)
    }

    /// Reçoit un lot d'ops distantes.
    pub fn receive_all(&mut self, ops: impl IntoIterator<Item = Op>) {
        for op in ops {
            self.integrate(op);
        }
    }

    // ------------------------------------------------------------------ annulation

    fn run_inverse(&mut self, from: Stack, to: Stack) -> Vec<OpId> {
        while let Some(group) = self.undo.pop(from) {
            let mut emitted = Vec::new();
            let mut new_group = Vec::new();
            for st in group.into_iter().rev() {
                let restorers = &self.restorers;
                let Some(payload) =
                    undo::retain_owned_by(self.engine.state(), st.payload, st.owner, &|op| restorers.contains(&op))
                else {
                    continue;
                };
                let (id, inverse) = self.commit_inner(payload);
                self.restorers.insert(id);
                emitted.push(id);
                new_group.extend(inverse);
            }
            if !emitted.is_empty() {
                self.undo.push(to, new_group);
                return emitted;
            }
            // Rien à restaurer dans ce groupe (tout a été réécrit par d'autres) : on passe au
            // suivant.
        }
        Vec::new()
    }

    /// Annule le dernier groupe local encore effectif. Renvoie les ops émises.
    pub fn undo(&mut self) -> Vec<OpId> {
        self.run_inverse(Stack::Undo, Stack::Redo)
    }

    /// Rétablit le dernier groupe annulé. Renvoie les ops émises.
    pub fn redo(&mut self) -> Vec<OpId> {
        self.run_inverse(Stack::Redo, Stack::Undo)
    }

    /// Vrai si une annulation est possible.
    pub fn can_undo(&self) -> bool {
        self.undo.can_undo()
    }

    /// Vrai si un rétablissement est possible.
    pub fn can_redo(&self) -> bool {
        self.undo.can_redo()
    }

    // ------------------------------------------------------------------ synchronisation

    /// Ops que le pair de vecteur `vv` n'a pas, en ordre causal (les ops refusées y figurent
    /// neutralisées, pour que la suite des rangs reste continue).
    pub fn ops_since(&self, vv: &VersionVector) -> Result<Vec<&Op>, NeedSnapshot> {
        self.log.missing_since(vv, &self.base.clock)
    }

    /// Ops locales refusées définitivement par le serveur (retirées de l'état).
    pub fn rejected_ops(&self) -> &BTreeSet<OpId> {
        &self.rejected
    }

    fn live_log(&self) -> impl Iterator<Item = &Op> {
        self.log.iter()
    }

    /// Prochain lot d'ops locales à envoyer.
    pub fn take_outgoing(&mut self, max: usize) -> Vec<Op> {
        self.outbox.next_batch(max)
    }

    /// File d'envoi.
    pub fn outbox(&mut self) -> &mut OpQueue {
        &mut self.outbox
    }

    /// Traite un acquittement serveur (`api-serveur.md` §5.5) :
    ///
    /// * acceptée ou doublon : l'horodatage serveur est reporté dans le journal ;
    /// * refus réessayable : l'op (et les suivantes) reste en file ;
    /// * refus définitif : l'op est **neutralisée** dans le journal (charge
    ///   [`Payload::Neutralized`], même identifiant, même rang) et l'état est reconstruit sans
    ///   elle ; les ops qui en dépendaient perdent leurs références et sont ignorées. La suite
    ///   des rangs du site reste continue pour les pairs.
    pub fn on_ack(&mut self, ack: &OpAck) -> AckOutcome {
        let out = self.outbox.on_ack(ack);
        match out {
            AckOutcome::Confirmed { server_time: Some(t), .. } => {
                self.log.set_server_time(ack.id, t);
            }
            AckOutcome::Failed(_) => {
                self.rejected.insert(ack.id);
                self.log.neutralize(ack.id);
                if let Ok(mut state) = self.base_state() {
                    for op in self.log.iter() {
                        state.apply(op);
                    }
                    self.engine.replace_state(state);
                }
            }
            _ => {}
        }
        out
    }

    // ------------------------------------------------------------------ instantanés

    /// Encode un instantané de l'état courant.
    pub fn snapshot_bytes(&self) -> Vec<u8> {
        let r = SnapshotRef {
            header: &self.header,
            state: self.engine.state(),
            clock: self.engine.clock(),
            time: self.latest_time,
            pending: self.engine.pending_ops().collect(),
        };
        codec::wrap(ContentKind::Snapshot, &r)
    }

    /// Recharge une note depuis un instantané, puis applique la queue du journal (`tail` :
    /// ops stockées après l'instantané ; les ops déjà couvertes sont ignorées). L'historique
    /// en mémoire commence à l'instantané.
    pub fn from_snapshot(site: SiteId, bytes: &[u8], tail: impl IntoIterator<Item = Op>) -> Result<Note, CodecError> {
        let snap = Snapshot::decode(bytes)?;
        let mut note = Note::new(snap.header, site);
        note.base = HistoryBase { bytes: Some(bytes.to_vec()), clock: snap.clock.clone(), time: snap.time };
        note.latest_time = snap.time;
        note.lamport = snap.clock.max_counter();
        note.engine = Engine::from_parts(snap.state, snap.clock);
        note.receive_all(snap.pending);
        note.receive_all(tail);
        Ok(note)
    }

    // ------------------------------------------------------------------ historique

    fn base_state(&self) -> Result<NoteState, HistoryError> {
        match &self.base.bytes {
            None => Ok(NoteState::new()),
            Some(b) => Snapshot::decode(b).map(|s| s.state).map_err(|e| HistoryError::Codec(e.to_string())),
        }
    }

    /// Plus ancien instant reconstructible.
    pub fn history_start(&self) -> i64 {
        self.base.time
    }

    /// État de la note à l'instant `t` (ms epoch, horodatage serveur si connu) : base +
    /// ops du journal d'horodatage ≤ `t`.
    pub fn state_at(&self, t: i64) -> Result<NoteState, HistoryError> {
        if t < self.base.time {
            return Err(HistoryError::Compacted { earliest: self.base.time });
        }
        let mut s = self.base_state()?;
        for op in self.live_log().filter(|op| op.time() <= t) {
            s.apply(op);
        }
        Ok(s)
    }

    /// État juste après l'op `last` (dans l'ordre du journal) : contenu d'une version de
    /// l'historique, identifiée par sa dernière op.
    pub fn state_through(&self, last: OpId) -> Result<NoteState, HistoryError> {
        let mut s = self.base_state()?;
        for op in self.live_log() {
            s.apply(op);
            if op.id == last {
                break;
            }
        }
        Ok(s)
    }

    /// Découpe le journal en versions (sessions d'édition) selon `rules` : nouvelle version
    /// après une pause, durée maximale, et coupure **avant** une op qui efface au moins
    /// `mass_delete_ratio` du texte de la note. Les ops transitoires ne sont pas journalisées
    /// et ne comptent donc pas.
    pub fn history_sessions(&self, rules: &SessionRules) -> Result<Vec<HistorySession>, HistoryError> {
        let mut state = self.base_state()?;
        let mut out: Vec<HistorySession> = Vec::new();
        for op in self.live_log() {
            let t = op.time();
            let mass_delete = match &op.payload {
                Payload::RemoveText { field, chars } => {
                    let total: usize = state.texts.values().map(|x| x.len()).sum();
                    let removed = state
                        .text(*field)
                        .map_or(0, |x| chars.iter().filter(|c| x.chars.is_live(**c)).count());
                    total > 0 && removed as f64 >= rules.mass_delete_ratio * total as f64
                }
                _ => false,
            };
            let start_new = match out.last() {
                None => true,
                Some(s) => {
                    mass_delete || t - s.end > rules.idle_gap_ms || t - s.start > rules.max_duration_ms
                }
            };
            if start_new {
                out.push(HistorySession { start: t, end: t, op_count: 0, last_op: op.id, sites: Vec::new() });
            }
            let s = out.last_mut().expect("session ouverte");
            s.end = s.end.max(t);
            s.op_count += 1;
            s.last_op = op.id;
            if !s.sites.contains(&op.id.site) {
                s.sites.push(op.id.site);
            }
            state.apply(op);
        }
        Ok(out)
    }

    /// État de la note à l'instant `t` de l'horloge audio (relecture) : les ops dont le temps
    /// audio (`audio_time`, sinon `client_time`) est postérieur à `t` sont ignorées.
    pub fn state_at_audio_time(&self, t: i64) -> Result<NoteState, HistoryError> {
        let mut s = self.base_state()?;
        for op in self.live_log().filter(|op| op.audio_clock() <= t) {
            s.apply(op);
        }
        Ok(s)
    }

    /// Instants distincts du journal (pour une frise de versions).
    pub fn history_times(&self) -> Vec<i64> {
        let mut v: Vec<i64> = self.log.iter().map(Op::time).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Compacte le journal : le plus long préfixe d'ops d'horodatage < `before` est intégré à
    /// la base d'historique (fenêtre de 90 jours par exemple). Renvoie le nombre d'ops
    /// intégrées. L'état courant ne change pas.
    pub fn compact(&mut self, before: i64) -> Result<usize, HistoryError> {
        let n = self.log.iter().take_while(|op| op.time() < before).count();
        if n == 0 {
            return Ok(0);
        }
        let mut state = self.base_state()?;
        let mut clock = self.base.clock.clone();
        let mut time = self.base.time;
        for op in self.log.drain_prefix(n) {
            state.apply(&op);
            clock.advance(op.id.site, op.seq, op.id.counter);
            time = time.max(op.time());
        }
        let r = SnapshotRef { header: &self.header, state: &state, clock: &clock, time, pending: Vec::new() };
        self.base = HistoryBase { bytes: Some(codec::wrap(ContentKind::Snapshot, &r)), clock, time };
        Ok(n)
    }
}
