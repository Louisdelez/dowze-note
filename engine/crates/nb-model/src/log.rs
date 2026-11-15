//! Journal des ops appliquées, dans l'ordre d'application (ordre causal).

use std::collections::BTreeMap;

use crate::ids::{OpId, SiteId};
use crate::op::Op;
use crate::sync::VersionVector;

#[derive(Clone, Debug, Default)]
struct SiteLog {
    /// Rang de la première op du site présente dans le journal.
    first_seq: u32,
    /// Position dans `ops` de chaque op du site, par rang croissant.
    positions: Vec<u32>,
}

/// Les ops demandées ne sont plus dans le journal (compactées) : le pair doit repartir d'un
/// instantané.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NeedSnapshot;

impl core::fmt::Display for NeedSnapshot {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("ops compactées : instantané nécessaire")
    }
}

impl std::error::Error for NeedSnapshot {}

/// Journal d'ops.
#[derive(Clone, Debug, Default)]
pub struct OpLog {
    ops: Vec<Op>,
    sites: BTreeMap<SiteId, SiteLog>,
}

impl OpLog {
    /// Journal vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Nombre d'ops.
    pub fn len(&self) -> usize {
        self.ops.len()
    }

    /// Vrai si vide.
    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }

    /// Ops dans l'ordre d'application.
    pub fn iter(&self) -> core::slice::Iter<'_, Op> {
        self.ops.iter()
    }

    /// Ajoute une op appliquée (les ops d'un site arrivent par rang croissant).
    pub fn push(&mut self, op: Op) {
        let pos = self.ops.len() as u32;
        let s = self.sites.entry(op.id.site).or_default();
        if s.positions.is_empty() {
            s.first_seq = op.seq;
        }
        debug_assert_eq!(op.seq, s.first_seq + s.positions.len() as u32);
        s.positions.push(pos);
        self.ops.push(op);
    }

    /// Op par identifiant.
    pub fn get(&self, id: OpId) -> Option<&Op> {
        let i = self.find(id)?;
        Some(&self.ops[i])
    }

    fn find(&self, id: OpId) -> Option<usize> {
        let s = self.sites.get(&id.site)?;
        // Les compteurs d'un site croissent avec le rang.
        let k = s.positions.binary_search_by(|p| self.ops[*p as usize].id.counter.cmp(&id.counter)).ok()?;
        Some(s.positions[k] as usize)
    }

    /// Neutralise une op (refus définitif du serveur) : sa charge devient
    /// [`Payload::Neutralized`](crate::op::Payload::Neutralized), son rang est conservé.
    pub fn neutralize(&mut self, id: OpId) -> bool {
        match self.find(id) {
            Some(i) => {
                self.ops[i].payload = crate::op::Payload::Neutralized;
                true
            }
            None => false,
        }
    }

    /// Fixe l'horodatage serveur d'une op (acquittement).
    pub fn set_server_time(&mut self, id: OpId, t: i64) -> bool {
        match self.find(id) {
            Some(i) => {
                self.ops[i].server_time = Some(t);
                true
            }
            None => false,
        }
    }

    /// Ops absentes du vecteur `vv`, dans un ordre causal. `base` est le vecteur de version de
    /// la base compactée (les ops qu'il couvre ne sont plus dans le journal).
    pub fn missing_since(&self, vv: &VersionVector, base: &VersionVector) -> Result<Vec<&Op>, NeedSnapshot> {
        for (site, c) in &base.0 {
            if vv.seq(*site) < c.seq {
                return Err(NeedSnapshot);
            }
        }
        let mut idx: Vec<u32> = Vec::new();
        for (site, s) in &self.sites {
            let from = vv.seq(*site) + 1;
            if from < s.first_seq {
                return Err(NeedSnapshot);
            }
            let skip = (from - s.first_seq) as usize;
            idx.extend(s.positions.iter().skip(skip));
        }
        idx.sort_unstable();
        Ok(idx.into_iter().map(|i| &self.ops[i as usize]).collect())
    }

    /// Retire et renvoie les `n` premières ops (compaction).
    pub fn drain_prefix(&mut self, n: usize) -> Vec<Op> {
        let n = n.min(self.ops.len());
        let drained: Vec<Op> = self.ops.drain(..n).collect();
        let rest = core::mem::take(&mut self.ops);
        self.sites.clear();
        for op in rest {
            self.push(op);
        }
        drained
    }
}

/// Prépare des ops venues d'un autre format (fichier `.ntb`, journal serveur) pour
/// [`Engine`](crate::engine::Engine) : écarte les ops transitoires, trie par identifiant (les
/// ops d'un fichier ne sont pas en ordre de rejeu), garde une seule copie par identifiant (de
/// préférence celle qui porte un horodatage serveur) et attribue les rangs denses par site
/// (`seq`), déduits de l'ordre des compteurs.
pub fn normalize_foreign_ops(mut ops: Vec<Op>) -> Vec<Op> {
    ops.retain(|op| !op.is_transient());
    // À identifiant égal, la copie avec horodatage serveur passe en premier.
    ops.sort_by(|a, b| a.id.cmp(&b.id).then(b.server_time.is_some().cmp(&a.server_time.is_some())));
    ops.dedup_by(|later, first| later.id == first.id);
    let mut next: BTreeMap<SiteId, u32> = BTreeMap::new();
    for op in &mut ops {
        let seq = next.entry(op.id.site).or_insert(0);
        *seq += 1;
        op.seq = *seq;
    }
    ops
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::op::Payload;

    fn op(site: u16, c: u32, server_time: Option<i64>) -> Op {
        Op {
            id: OpId::new(SiteId(site), c),
            seq: 0,
            client_time: 0,
            server_time,
            audio_time: None,
            transient: None,
            payload: Payload::SetMetadata(Default::default()),
        }
    }

    #[test]
    fn normalize_sorts_dedupes_and_numbers() {
        let ops = vec![op(3, 28, Some(1)), op(0, 1, None), op(0, 1, Some(5)), op(0, 4, None), op(3, 2, None)];
        let n = normalize_foreign_ops(ops);
        let ids: Vec<(u16, u32, u32, Option<i64>)> = n.iter().map(|o| (o.id.site.0, o.id.counter, o.seq, o.server_time)).collect();
        assert_eq!(ids, vec![(0, 1, 1, Some(5)), (3, 2, 1, None), (0, 4, 2, None), (3, 28, 2, Some(1))]);
    }
}
