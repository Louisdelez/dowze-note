//! Cœur de réplication : livraison causale, déduplication et mise en attente des ops reçues
//! hors ordre.
//!
//! Règles :
//!
//! 1. **FIFO par site** : l'op de rang `seq` d'un site n'est appliquée qu'après celle de rang
//!    `seq - 1` (les rangs sont denses, le vecteur de version est donc exact).
//! 2. **Dépendances explicites** : une op qui référence un objet créé par une autre op
//!    (`Payload::dependencies`) attend que celle-ci soit appliquée.
//! 3. **Doublons** : une op déjà couverte par le vecteur de version, ou déjà en attente, est
//!    ignorée.
//!
//! Comme toutes les écritures sont commutatives une fois leurs dépendances satisfaites (LWW,
//! RGA, ensembles), n'importe quel ordre de livraison converge vers le même état.

use std::collections::BTreeMap;

use crate::ids::{OpId, SiteId};
use crate::op::Op;
use crate::state::NoteState;
use crate::sync::VersionVector;

/// Résultat de la réception d'une op.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    /// Appliquée, avec `n` ops en attente débloquées en plus (`n` ≥ 0).
    Applied(usize),
    /// Déjà reçue.
    Duplicate,
    /// Mise en attente (dépendance ou op précédente du site manquante).
    Pending,
    /// Op transitoire : à traiter par la présence, pas par l'état.
    Transient,
    /// Op mal formée (rang nul).
    Invalid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum WaitKey {
    /// Attend l'op de rang donné du site.
    Seq(SiteId, u32),
    /// Attend que le compteur du site atteigne la valeur.
    Counter(SiteId, u32),
}

/// Réplique de l'état : état matérialisé + vecteur de version + ops en attente.
#[derive(Clone, Debug, Default)]
pub struct Engine {
    pub(crate) state: NoteState,
    pub(crate) clock: VersionVector,
    pending: BTreeMap<(SiteId, u32), Op>,
    waiters: BTreeMap<WaitKey, Vec<(SiteId, u32)>>,
    deps_buf: Vec<OpId>,
}

impl Engine {
    /// Réplique vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Réplique initialisée depuis un état et son vecteur de version.
    pub fn from_parts(state: NoteState, clock: VersionVector) -> Self {
        Engine { state, clock, ..Default::default() }
    }

    /// État matérialisé.
    pub fn state(&self) -> &NoteState {
        &self.state
    }

    /// Remplace l'état matérialisé (reconstruction après refus d'une op) ; le vecteur de version
    /// et les ops en attente sont conservés.
    pub fn replace_state(&mut self, mut state: NoteState) {
        state.rebuild_indexes();
        self.state = state;
    }

    /// Vecteur de version.
    pub fn clock(&self) -> &VersionVector {
        &self.clock
    }

    /// Nombre d'ops en attente.
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    /// Ops en attente.
    pub fn pending_ops(&self) -> impl Iterator<Item = &Op> {
        self.pending.values()
    }

    fn blocker(&mut self, op: &Op) -> Option<WaitKey> {
        let site = op.id.site;
        if op.seq != self.clock.seq(site) + 1 {
            return Some(WaitKey::Seq(site, op.seq - 1));
        }
        self.deps_buf.clear();
        op.payload.dependencies(&mut self.deps_buf);
        for d in &self.deps_buf {
            // Une dépendance non antérieure (au sens de Lamport) est causalement impossible :
            // on ne l'attend pas, la référence sera ignorée à l'application.
            if *d >= op.id {
                continue;
            }
            if !self.clock.has_applied(*d) {
                return Some(WaitKey::Counter(d.site, d.counter));
            }
        }
        None
    }

    /// Reçoit une op. Les ops appliquées (celle-ci et celles qu'elle débloque) sont ajoutées à
    /// `applied`, dans l'ordre d'application (qui est un ordre causal).
    pub fn receive(&mut self, op: Op, applied: &mut Vec<Op>) -> Delivery {
        if op.is_transient() {
            return Delivery::Transient;
        }
        if op.seq == 0 {
            return Delivery::Invalid;
        }
        let key = (op.id.site, op.seq);
        if self.clock.includes(op.id.site, op.seq) || self.pending.contains_key(&key) {
            return Delivery::Duplicate;
        }
        if let Some(w) = self.blocker(&op) {
            self.waiters.entry(w).or_default().push(key);
            self.pending.insert(key, op);
            return Delivery::Pending;
        }
        let before = applied.len();
        self.apply_ready(op, applied);
        Delivery::Applied(applied.len() - before - 1)
    }

    fn apply_ready(&mut self, op: Op, applied: &mut Vec<Op>) {
        let mut work = vec![op];
        while let Some(op) = work.pop() {
            self.state.apply(&op);
            let (site, seq, counter) = (op.id.site, op.seq, op.id.counter);
            self.clock.advance(site, seq, counter);
            applied.push(op);
            // Réveille les ops qui attendaient celle-ci.
            let mut woken: Vec<(SiteId, u32)> = Vec::new();
            if let Some(v) = self.waiters.remove(&WaitKey::Seq(site, seq)) {
                woken.extend(v);
            }
            let keys: Vec<WaitKey> = self
                .waiters
                .range(WaitKey::Counter(site, 0)..=WaitKey::Counter(site, counter))
                .map(|(k, _)| *k)
                .collect();
            for k in keys {
                woken.extend(self.waiters.remove(&k).unwrap_or_default());
            }
            // Ordre déterministe : rangs croissants par site, empilés à l'envers.
            woken.sort_unstable();
            woken.dedup();
            for key in woken.into_iter().rev() {
                let Some(next) = self.pending.remove(&key) else { continue };
                match self.blocker(&next) {
                    Some(w) => {
                        self.waiters.entry(w).or_default().push(key);
                        self.pending.insert(key, next);
                    }
                    None => work.push(next),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::PageProps;
    use crate::op::Payload;
    use crate::values::*;

    fn mk(site: u16, seq: u32, counter: u32, payload: Payload) -> Op {
        Op {
            id: OpId::new(SiteId(site), counter),
            seq,
            client_time: 0,
            server_time: None,
            audio_time: None,
            transient: None,
            payload,
        }
    }

    #[test]
    fn out_of_order_and_duplicates() {
        let p1 = mk(1, 1, 1, Payload::CreatePages { after: None, count: 1, props: PageProps::default().into() });
        let page = p1.id.item(0);
        let p2 = mk(2, 1, 2, Payload::ModifyPages { pages: vec![page], patch: crate::entities::PagePatch { bookmarked: Some(true), ..Default::default() }.into(), move_to: None });
        let p3 = mk(2, 2, 3, Payload::SetMetadata(crate::entities::MetadataPatch { layout: Some(LayoutMode::Whiteboard), ..Default::default() }.into()));

        let mut e = Engine::new();
        let mut out = Vec::new();
        assert_eq!(e.receive(p3.clone(), &mut out), Delivery::Pending); // attend (s2, 1)
        assert_eq!(e.receive(p2.clone(), &mut out), Delivery::Pending); // attend la page
        assert_eq!(e.receive(p2.clone(), &mut out), Delivery::Duplicate);
        assert_eq!(e.pending_len(), 2);
        assert_eq!(e.receive(p1.clone(), &mut out), Delivery::Applied(2));
        assert_eq!(out.len(), 3);
        assert_eq!(e.pending_len(), 0);
        assert!(e.state().page_props[&page].bookmarked.value);
        assert_eq!(e.state().metadata.layout.value, LayoutMode::Whiteboard);
        assert_eq!(e.receive(p1, &mut out), Delivery::Duplicate);
    }
}
