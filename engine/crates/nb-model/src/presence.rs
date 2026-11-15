//! Ops transitoires : présence des pairs et interactions en cours (aperçus de glisser…).
//!
//! Elles ne sont ni persistées, ni comptées dans le vecteur de version, ni rejouées par
//! l'historique. Elles expirent d'elles-mêmes.

use std::collections::BTreeMap;

use crate::ids::{OpId, SiteId};
use crate::op::{Op, Payload, PresenceInfo};

/// Durée de vie par défaut d'une présence sans nouvelle (ms).
pub const PRESENCE_TIMEOUT_MS: i64 = 30_000;
/// Durée de vie par défaut d'une interaction transitoire sans `timeout` explicite (ms).
pub const TRANSIENT_TIMEOUT_MS: i64 = 10_000;

/// Présence connue d'un pair.
#[derive(Clone, Debug, PartialEq)]
pub struct PeerPresence {
    /// Dernière information.
    pub info: PresenceInfo,
    /// Op qui l'a portée.
    pub op: OpId,
    /// Heure de réception (horloge de l'hôte).
    pub seen_at: i64,
}

#[derive(Clone, Debug)]
struct Interaction {
    ops: Vec<Op>,
    seen_at: i64,
    timeout_ms: i64,
}

/// Suivi des ops transitoires.
#[derive(Clone, Debug, Default)]
pub struct PresenceTracker {
    peers: BTreeMap<SiteId, PeerPresence>,
    interactions: BTreeMap<OpId, Interaction>,
}

impl PresenceTracker {
    /// Suivi vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reçoit une op transitoire à l'instant `now` (ms, horloge de l'hôte).
    pub fn receive(&mut self, op: Op, now: i64) {
        match &op.payload {
            Payload::Presence(info) => {
                let site = op.id.site;
                let newer = self.peers.get(&site).is_none_or(|p| op.id > p.op);
                if newer {
                    self.peers.insert(site, PeerPresence { info: (**info).clone(), op: op.id, seen_at: now });
                }
            }
            Payload::EndTransient { interaction, .. } => {
                self.interactions.remove(interaction);
            }
            _ => {
                let Some(t) = op.transient else { return };
                let timeout_ms = t.timeout_ms.map_or(TRANSIENT_TIMEOUT_MS, i64::from);
                let e = self
                    .interactions
                    .entry(t.interaction)
                    .or_insert(Interaction { ops: Vec::new(), seen_at: now, timeout_ms });
                e.seen_at = now;
                e.timeout_ms = timeout_ms;
                e.ops.push(op);
            }
        }
    }

    /// Retire les présences et interactions expirées.
    pub fn expire(&mut self, now: i64) {
        self.peers.retain(|_, p| now - p.seen_at <= PRESENCE_TIMEOUT_MS);
        self.interactions.retain(|_, i| now - i.seen_at <= i.timeout_ms);
    }

    /// Présences des pairs.
    pub fn peers(&self) -> impl Iterator<Item = (SiteId, &PeerPresence)> {
        self.peers.iter().map(|(s, p)| (*s, p))
    }

    /// Ops transitoires en cours (à dessiner en aperçu par-dessus l'état).
    pub fn transient_ops(&self) -> impl Iterator<Item = &Op> {
        self.interactions.values().flat_map(|i| i.ops.iter())
    }

    /// Nombre d'interactions en cours.
    pub fn interaction_count(&self) -> usize {
        self.interactions.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::op::Transient;

    fn op(site: u16, c: u32, transient: Option<Transient>, payload: Payload) -> Op {
        Op { id: OpId::new(SiteId(site), c), seq: 0, client_time: 0, server_time: None, audio_time: None, transient, payload }
    }

    #[test]
    fn presence_and_interactions() {
        let mut p = PresenceTracker::new();
        p.receive(op(2, 5, None, Payload::Presence(PresenceInfo { recording: true, ..Default::default() }.into())), 0);
        p.receive(op(2, 3, None, Payload::Presence(PresenceInfo::default().into())), 1); // plus ancienne
        assert!(p.peers().next().unwrap().1.info.recording);
        let inter = OpId::new(SiteId(2), 6);
        let t = Some(Transient { interaction: inter, timeout_ms: Some(1000) });
        p.receive(op(2, 6, t, Payload::ModifyPlacements(vec![])), 10);
        p.receive(op(2, 7, t, Payload::ModifyPlacements(vec![])), 20);
        assert_eq!(p.transient_ops().count(), 2);
        p.receive(op(2, 8, None, Payload::EndTransient { interaction: inter, replaced_by: None }), 30);
        assert_eq!(p.interaction_count(), 0);
        p.receive(op(2, 9, Some(Transient { interaction: OpId::new(SiteId(2), 9), timeout_ms: Some(100) }), Payload::ModifyPlacements(vec![])), 40);
        p.expire(200);
        assert_eq!(p.interaction_count(), 0);
        p.expire(40_000);
        assert_eq!(p.peers().count(), 0);
    }
}
