//! Primitives de synchronisation : vecteurs de version, acquittements serveur et file d'envoi.
//!
//! Le transport (WebSocket, reprise) relève de `nb-sync` ; ce module ne fait ni E/S ni
//! horloge système.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::{OpId, SiteId};
use crate::op::Op;

/// Avancement d'un site : nombre d'ops appliquées (rang dense) et plus grand compteur de
/// Lamport vu pour ce site.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SiteClock {
    /// Rang de la dernière op appliquée (toutes les ops `1..=seq` du site sont appliquées).
    pub seq: u32,
    /// Compteur de Lamport de cette op.
    pub counter: u32,
}

/// Vecteur de version exact : par site, le préfixe d'ops appliqué.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionVector(pub BTreeMap<SiteId, SiteClock>);

impl VersionVector {
    /// Vecteur vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Rang appliqué pour `site`.
    pub fn seq(&self, site: SiteId) -> u32 {
        self.0.get(&site).map_or(0, |c| c.seq)
    }

    /// Plus grand compteur appliqué pour `site`.
    pub fn counter(&self, site: SiteId) -> u32 {
        self.0.get(&site).map_or(0, |c| c.counter)
    }

    /// Vrai si l'op `(site, seq)` est couverte.
    pub fn includes(&self, site: SiteId, seq: u32) -> bool {
        seq <= self.seq(site)
    }

    /// Vrai si l'op créatrice `id` est appliquée (les ops d'un site étant appliquées dans
    /// l'ordre, c'est le cas dès que le compteur du site l'a atteinte).
    pub fn has_applied(&self, id: OpId) -> bool {
        id.counter == 0 || self.counter(id.site) >= id.counter
    }

    /// Enregistre l'application de l'op suivante du site.
    pub fn advance(&mut self, site: SiteId, seq: u32, counter: u32) {
        let c = self.0.entry(site).or_default();
        debug_assert_eq!(seq, c.seq + 1);
        c.seq = seq;
        c.counter = c.counter.max(counter);
    }

    /// Plus grand compteur de Lamport connu, tous sites confondus.
    pub fn max_counter(&self) -> u32 {
        self.0.values().map(|c| c.counter).max().unwrap_or(0)
    }

    /// Nombre total d'ops couvertes.
    pub fn total(&self) -> u64 {
        self.0.values().map(|c| c.seq as u64).sum()
    }

    /// Vrai si `self` couvre tout ce que couvre `other`.
    pub fn dominates(&self, other: &VersionVector) -> bool {
        other.0.iter().all(|(s, c)| self.seq(*s) >= c.seq)
    }

    /// Sites pour lesquels `other` est en avance, avec la plage de rangs manquante.
    pub fn missing_from(&self, other: &VersionVector) -> Vec<(SiteId, core::ops::RangeInclusive<u32>)> {
        other
            .0
            .iter()
            .filter(|(s, c)| c.seq > self.seq(**s))
            .map(|(s, c)| (*s, self.seq(*s) + 1..=c.seq))
            .collect()
    }
}

/// Erreurs de refus renvoyées par le serveur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NakError {
    /// Site non attribué à ce client.
    InvalidSiteId,
    /// Droits insuffisants.
    PermissionDenied,
    /// Note inexistante.
    NonexistentNote,
    /// Échec d'initialisation côté serveur.
    InitializationError,
    /// Op invalide.
    ValidationError,
    /// Empreinte de note indisponible.
    FingerprintFetchFailed,
    /// Note en lecture seule.
    NoteIsReadonly,
    /// Identifiants invalides.
    InvalidCredentials,
    /// Déconnexion serveur.
    ServerDisconnect,
    /// Téléversement d'asset en cours.
    UploadInProgress,
    /// Serveur en arrêt progressif.
    LameDuckServerShutdown,
}

impl NakError {
    /// Réessai pertinent par défaut pour cette erreur.
    pub fn default_retryable(self) -> bool {
        matches!(
            self,
            NakError::ServerDisconnect
                | NakError::UploadInProgress
                | NakError::LameDuckServerShutdown
                | NakError::FingerprintFetchFailed
                | NakError::InitializationError
        )
    }
}

/// Statut d'acquittement d'une op.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AckStatus {
    /// Acceptée et horodatée.
    Accepted,
    /// Déjà reçue (renvoi après reconnexion).
    Duplicate {
        /// Horodatage serveur de la première réception.
        original_server_time: Option<i64>,
    },
    /// Refusée.
    Rejected {
        /// Motif.
        error: NakError,
        /// Réessayer plus tard a un sens.
        retryable: bool,
        /// Délai de renvoi demandé par le serveur.
        retry_after_ms: Option<u64>,
    },
}

/// Acquittement d'une op par le serveur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpAck {
    /// Op.
    pub id: OpId,
    /// Horodatage serveur.
    pub server_time: Option<i64>,
    /// Rang de l'op dans le journal du serveur (dense par note).
    pub server_seq: Option<u64>,
    /// Statut.
    pub status: AckStatus,
}

/// Effet d'un acquittement sur la file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AckOutcome {
    /// L'op est confirmée (acceptée, ou doublon : succès avec les valeurs d'origine).
    Confirmed {
        /// Horodatage serveur.
        server_time: Option<i64>,
        /// Rang serveur.
        server_seq: Option<u64>,
    },
    /// L'op reste en file et sera renvoyée.
    WillRetry {
        /// Nombre de tentatives déjà faites.
        attempts: u32,
        /// Délai avant renvoi (serveur, sinon exponentiel).
        after_ms: u64,
    },
    /// L'op est abandonnée ; l'application doit en informer l'utilisateur.
    Failed(NakError),
    /// Acquittement d'une op inconnue (déjà traitée).
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum EntryState {
    Queued,
    InFlight,
}

#[derive(Clone, Debug)]
struct Entry {
    op: Op,
    state: EntryState,
    attempts: u32,
}

/// File d'envoi des ops locales, ordonnée par rang (l'ordre FIFO du site est préservé lors des
/// renvois).
#[derive(Clone, Debug)]
pub struct OpQueue {
    entries: BTreeMap<u32, Entry>,
    by_id: BTreeMap<OpId, u32>,
    failed: Vec<(Op, NakError)>,
    /// Nombre maximal de tentatives avant abandon.
    pub max_attempts: u32,
}

impl Default for OpQueue {
    fn default() -> Self {
        OpQueue { entries: BTreeMap::new(), by_id: BTreeMap::new(), failed: Vec::new(), max_attempts: 8 }
    }
}

impl OpQueue {
    /// File vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Ajoute une op locale.
    pub fn push(&mut self, op: Op) {
        self.by_id.insert(op.id, op.seq);
        self.entries.insert(op.seq, Entry { op, state: EntryState::Queued, attempts: 0 });
    }

    /// Nombre d'ops non confirmées.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Vrai si tout est confirmé.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Nombre d'ops envoyées en attente d'acquittement.
    pub fn in_flight(&self) -> usize {
        self.entries.values().filter(|e| e.state == EntryState::InFlight).count()
    }

    /// Prochain lot à envoyer (au plus `max` ops, dans l'ordre), marqué « en vol ».
    pub fn next_batch(&mut self, max: usize) -> Vec<Op> {
        let mut out = Vec::new();
        for e in self.entries.values_mut() {
            if out.len() >= max {
                break;
            }
            if e.state == EntryState::Queued {
                e.state = EntryState::InFlight;
                e.attempts += 1;
                out.push(e.op.clone());
            }
        }
        out
    }

    /// Traite un acquittement.
    pub fn on_ack(&mut self, ack: &OpAck) -> AckOutcome {
        let Some(seq) = self.by_id.get(&ack.id).copied() else {
            return AckOutcome::Unknown;
        };
        match ack.status {
            AckStatus::Accepted | AckStatus::Duplicate { .. } => {
                self.remove(seq);
                let server_time = match ack.status {
                    AckStatus::Duplicate { original_server_time: Some(t) } => Some(t),
                    _ => ack.server_time,
                };
                AckOutcome::Confirmed { server_time, server_seq: ack.server_seq }
            }
            AckStatus::Rejected { error, retryable, retry_after_ms } => {
                let attempts = self.entries[&seq].attempts;
                if retryable && attempts < self.max_attempts {
                    // L'op et toutes les suivantes du site repartent en file (le serveur refuse
                    // les ops qui suivent un trou : `out_of_order`).
                    for e in self.entries.range_mut(seq..).map(|(_, e)| e) {
                        e.state = EntryState::Queued;
                    }
                    let after_ms = retry_after_ms.unwrap_or_else(|| Self::retry_delay_ms(attempts));
                    AckOutcome::WillRetry { attempts, after_ms }
                } else {
                    if let Some(e) = self.remove(seq) {
                        self.failed.push((e.op, error));
                    }
                    AckOutcome::Failed(error)
                }
            }
        }
    }

    fn remove(&mut self, seq: u32) -> Option<Entry> {
        let e = self.entries.remove(&seq)?;
        self.by_id.remove(&e.op.id);
        Some(e)
    }

    /// Connexion perdue : les ops en vol seront renvoyées.
    pub fn on_disconnect(&mut self) {
        for e in self.entries.values_mut() {
            e.state = EntryState::Queued;
        }
    }

    /// Ops abandonnées (à présenter à l'utilisateur), vidées par l'appel.
    pub fn take_failed(&mut self) -> Vec<(Op, NakError)> {
        core::mem::take(&mut self.failed)
    }

    /// Délai conseillé avant la tentative `attempts + 1` : exponentiel de 1 s à 60 s
    /// (`api-serveur.md` §5.5).
    pub fn retry_delay_ms(attempts: u32) -> u64 {
        (1_000u64 << attempts.saturating_sub(1).min(6)).min(60_000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::op::Payload;

    fn op(seq: u32) -> Op {
        Op {
            id: OpId::new(SiteId(1), seq * 10),
            seq,
            client_time: 0,
            server_time: None,
            audio_time: None,
            transient: None,
            payload: Payload::SetMetadata(Default::default()),
        }
    }

    #[test]
    fn version_vector_basics() {
        let mut a = VersionVector::new();
        a.advance(SiteId(1), 1, 5);
        a.advance(SiteId(1), 2, 9);
        let mut b = VersionVector::new();
        b.advance(SiteId(1), 1, 5);
        b.advance(SiteId(2), 1, 3);
        assert!(a.has_applied(OpId::new(SiteId(1), 7)));
        assert!(!a.has_applied(OpId::new(SiteId(2), 1)));
        assert!(!a.dominates(&b));
        assert_eq!(a.missing_from(&b), vec![(SiteId(2), 1..=1)]);
        assert_eq!(b.missing_from(&a), vec![(SiteId(1), 2..=2)]);
        assert_eq!(a.total(), 2);
        assert_eq!(a.max_counter(), 9);
    }

    #[test]
    fn queue_ack_nak_retry_duplicate() {
        let mut q = OpQueue::new();
        for s in 1..=4 {
            q.push(op(s));
        }
        let b = q.next_batch(3);
        assert_eq!(b.iter().map(|o| o.seq).collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(q.in_flight(), 3);
        let ack = |seq: u32, status| OpAck { id: OpId::new(SiteId(1), seq * 10), server_time: Some(100), server_seq: Some(seq as u64), status };
        assert_eq!(q.on_ack(&ack(1, AckStatus::Accepted)), AckOutcome::Confirmed { server_time: Some(100), server_seq: Some(1) });
        assert_eq!(
            q.on_ack(&ack(2, AckStatus::Duplicate { original_server_time: Some(50) })),
            AckOutcome::Confirmed { server_time: Some(50), server_seq: Some(2) }
        );
        assert_eq!(
            q.on_ack(&ack(3, AckStatus::Rejected { error: NakError::ServerDisconnect, retryable: true, retry_after_ms: None })),
            AckOutcome::WillRetry { attempts: 1, after_ms: 1_000 }
        );
        // L'op 3 repasse avant l'op 4.
        let b = q.next_batch(10);
        assert_eq!(b.iter().map(|o| o.seq).collect::<Vec<_>>(), vec![3, 4]);
        assert_eq!(
            q.on_ack(&ack(4, AckStatus::Rejected { error: NakError::NoteIsReadonly, retryable: false, retry_after_ms: None })),
            AckOutcome::Failed(NakError::NoteIsReadonly)
        );
        assert_eq!(q.take_failed().len(), 1);
        q.on_disconnect();
        assert_eq!(q.next_batch(10).len(), 1);
        assert_eq!(q.on_ack(&ack(9, AckStatus::Accepted)), AckOutcome::Unknown);
        assert!(OpQueue::retry_delay_ms(20) <= 60_000);
        assert!(NakError::LameDuckServerShutdown.default_retryable());
    }
}
