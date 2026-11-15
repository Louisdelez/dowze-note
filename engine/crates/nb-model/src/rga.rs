//! Séquence répliquée RGA (Replicated Growable Array) avec pierres tombales, résurrection et
//! déplacement.
//!
//! Utilisée pour le texte riche (caractères), l'ordre des pages et les axes des tableaux.
//!
//! * **Insertion** : un élément est inséré après une ancre (ou au début). Parmi les éléments
//!   concurrents insérés après la même ancre, le plus grand identifiant vient en premier. Grâce à
//!   la propriété de Lamport (un élément a toujours un identifiant supérieur à son ancre), la
//!   règle d'intégration se réduit à : « à partir de l'ancre, sauter les éléments
//!   d'identifiant supérieur ».
//! * **Suppression / résurrection** : jamais d'effacement physique ; chaque élément porte un
//!   registre LWW `deleted`.
//! * **Déplacement** : un déplacement insère un nouvel emplacement (slot) qui *pointe* vers
//!   l'élément ; la position courante de l'élément est un registre LWW. L'ancien emplacement
//!   devient invisible. Deux déplacements concurrents : le plus récent gagne, l'élément n'est
//!   jamais dupliqué.
//!
//! Représentation : liste chaînée de blocs (≤ 128 emplacements) + index `id → bloc`, ce qui
//! donne une intégration en O(taille de bloc) et un accès par position visible en
//! O(n / 128 + 128).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::{FxHashMap, ItemId, OpId};
use crate::lww::Reg;

const CHUNK_MAX: usize = 128;
const NONE: u32 = u32::MAX;

/// Erreur d'intégration dans une séquence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeqError {
    /// L'ancre n'existe pas (op appliquée hors ordre causal).
    MissingAnchor(ItemId),
    /// L'élément visé n'existe pas.
    MissingElement(ItemId),
    /// L'emplacement visé n'appartient pas à l'élément.
    ForeignSlot(ItemId),
}

impl core::fmt::Display for SeqError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SeqError::MissingAnchor(id) => write!(f, "ancre absente {id}"),
            SeqError::MissingElement(id) => write!(f, "élément absent {id}"),
            SeqError::ForeignSlot(id) => write!(f, "emplacement {id} étranger à l'élément"),
        }
    }
}

impl std::error::Error for SeqError {}

#[derive(Clone, Debug)]
enum SlotKind<T> {
    Home { value: T, deleted: Reg<bool> },
    Moved { elem: ItemId },
}

#[derive(Clone, Debug)]
struct Slot<T> {
    id: ItemId,
    kind: SlotKind<T>,
}

#[derive(Clone, Debug)]
struct Chunk<T> {
    slots: Vec<Slot<T>>,
    next: u32,
    visible: u32,
}

/// Emplacement vu lors d'un parcours complet (pierres tombales comprises).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotInfo {
    /// Identifiant de l'emplacement.
    pub slot: ItemId,
    /// Élément logé (égal à `slot` sauf pour un emplacement de déplacement).
    pub elem: ItemId,
    /// L'emplacement est visible.
    pub visible: bool,
}

/// Séquence RGA générique.
#[derive(Clone, Debug)]
pub struct Rga<T> {
    chunks: Vec<Chunk<T>>,
    head: u32,
    index: FxHashMap<ItemId, u32>,
    moves: BTreeMap<ItemId, Reg<ItemId>>,
    visible: usize,
}

impl<T> Default for Rga<T> {
    fn default() -> Self {
        Rga {
            chunks: vec![Chunk { slots: Vec::new(), next: NONE, visible: 0 }],
            head: 0,
            index: FxHashMap::default(),
            moves: BTreeMap::new(),
            visible: 0,
        }
    }
}

impl<T: Clone> Rga<T> {
    /// Séquence vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Nombre d'éléments visibles.
    pub fn len(&self) -> usize {
        self.visible
    }

    /// Vrai si aucun élément n'est visible.
    pub fn is_empty(&self) -> bool {
        self.visible == 0
    }

    /// Nombre total d'emplacements (pierres tombales et emplacements de déplacement compris).
    pub fn slot_count(&self) -> usize {
        self.index.len()
    }

    fn locate(&self, id: ItemId) -> Option<(u32, usize)> {
        let c = *self.index.get(&id)?;
        let pos = self.chunks[c as usize].slots.iter().position(|s| s.id == id)?;
        Some((c, pos))
    }

    fn slot(&self, id: ItemId) -> Option<&Slot<T>> {
        let (c, p) = self.locate(id)?;
        Some(&self.chunks[c as usize].slots[p])
    }

    fn home_mut(&mut self, elem: ItemId) -> Option<(&mut T, &mut Reg<bool>)> {
        let (c, p) = self.locate(elem)?;
        match &mut self.chunks[c as usize].slots[p].kind {
            SlotKind::Home { value, deleted } => Some((value, deleted)),
            SlotKind::Moved { .. } => None,
        }
    }

    /// Vrai si l'élément `elem` a été inséré (même supprimé).
    pub fn contains(&self, elem: ItemId) -> bool {
        matches!(self.slot(elem), Some(Slot { kind: SlotKind::Home { .. }, .. }))
    }

    /// Valeur de l'élément (même supprimé).
    pub fn get(&self, elem: ItemId) -> Option<&T> {
        match &self.slot(elem)?.kind {
            SlotKind::Home { value, .. } => Some(value),
            SlotKind::Moved { .. } => None,
        }
    }

    /// Registre de suppression de l'élément.
    pub fn deleted(&self, elem: ItemId) -> Option<&Reg<bool>> {
        match &self.slot(elem)?.kind {
            SlotKind::Home { deleted, .. } => Some(deleted),
            SlotKind::Moved { .. } => None,
        }
    }

    /// Vrai si l'élément existe et n'est pas supprimé.
    pub fn is_live(&self, elem: ItemId) -> bool {
        self.deleted(elem).is_some_and(|d| !d.value)
    }

    /// Emplacement courant de l'élément et op qui l'a fixé.
    pub fn position(&self, elem: ItemId) -> Reg<ItemId> {
        self.moves.get(&elem).cloned().unwrap_or(Reg::new(elem, elem.op))
    }

    fn current_slot(&self, elem: ItemId) -> ItemId {
        self.moves.get(&elem).map_or(elem, |r| r.value)
    }

    fn slot_visible(&self, slot: &Slot<T>) -> bool {
        match &slot.kind {
            SlotKind::Home { deleted, .. } => !deleted.value && self.current_slot(slot.id) == slot.id,
            SlotKind::Moved { elem } => {
                self.current_slot(*elem) == slot.id && self.is_live(*elem)
            }
        }
    }

    fn slot_id_visible(&self, id: ItemId) -> bool {
        self.slot(id).is_some_and(|s| self.slot_visible(s))
    }

    fn adjust_visible(&mut self, slot_id: ItemId, before: bool) {
        let after = self.slot_id_visible(slot_id);
        if before == after {
            return;
        }
        let c = self.index[&slot_id] as usize;
        if after {
            self.chunks[c].visible += 1;
            self.visible += 1;
        } else {
            self.chunks[c].visible -= 1;
            self.visible -= 1;
        }
    }

    /// Insère `values` après l'emplacement `after` (`None` = début). Les éléments reçoivent les
    /// identifiants `first`, `first + 1`… (même op, rangs consécutifs). Idempotent.
    pub fn insert(
        &mut self,
        after: Option<ItemId>,
        first: ItemId,
        values: impl IntoIterator<Item = T>,
    ) -> Result<bool, SeqError> {
        if self.index.contains_key(&first) {
            return Ok(false);
        }
        let slots: Vec<Slot<T>> = values
            .into_iter()
            .enumerate()
            .map(|(i, value)| Slot {
                id: ItemId::new(first.op, first.index + i as u32),
                kind: SlotKind::Home { value, deleted: Reg::new(false, first.op) },
            })
            .collect();
        if slots.is_empty() {
            return Ok(false);
        }
        let n = slots.len() as u32;
        let (c, p) = self.integration_point(after, first)?;
        self.place(c, p, slots, n);
        Ok(true)
    }

    fn integration_point(&self, after: Option<ItemId>, new_id: ItemId) -> Result<(u32, usize), SeqError> {
        let (mut c, mut p) = match after {
            None => (self.head, 0),
            Some(a) => {
                let (c, p) = self.locate(a).ok_or(SeqError::MissingAnchor(a))?;
                (c, p + 1)
            }
        };
        loop {
            let chunk = &self.chunks[c as usize];
            if p < chunk.slots.len() {
                if chunk.slots[p].id > new_id {
                    p += 1;
                } else {
                    break;
                }
            } else if chunk.next != NONE {
                c = chunk.next;
                p = 0;
            } else {
                break;
            }
        }
        Ok((c, p))
    }

    fn place(&mut self, c: u32, p: usize, slots: Vec<Slot<T>>, visible_new: u32) {
        for s in &slots {
            self.index.insert(s.id, c);
        }
        let chunk = &mut self.chunks[c as usize];
        chunk.slots.splice(p..p, slots);
        chunk.visible += visible_new;
        self.visible += visible_new as usize;
        if chunk.slots.len() > CHUNK_MAX {
            self.split(c);
        }
    }

    fn split(&mut self, c: u32) {
        // Découpe en blocs de CHUNK_MAX / 2 en une passe (insertion d'une longue chaîne).
        let per = CHUNK_MAX / 2;
        let vis: Vec<bool> = self.chunks[c as usize].slots.iter().map(|s| self.slot_visible(s)).collect();
        let mut all = core::mem::take(&mut self.chunks[c as usize].slots).into_iter();
        let mut vis_iter = vis.into_iter();
        let first: Vec<Slot<T>> = all.by_ref().take(per).collect();
        let first_vis = vis_iter.by_ref().take(per).filter(|v| *v).count() as u32;
        let old_next = self.chunks[c as usize].next;
        self.chunks[c as usize].slots = first;
        self.chunks[c as usize].visible = first_vis;
        let mut prev = c;
        loop {
            let piece: Vec<Slot<T>> = all.by_ref().take(per).collect();
            if piece.is_empty() {
                break;
            }
            let v = vis_iter.by_ref().take(per).filter(|v| *v).count() as u32;
            let idx = self.chunks.len() as u32;
            for s in &piece {
                self.index.insert(s.id, idx);
            }
            self.chunks.push(Chunk { slots: piece, next: NONE, visible: v });
            self.chunks[prev as usize].next = idx;
            prev = idx;
        }
        self.chunks[prev as usize].next = old_next;
    }

    /// Supprime (`true`) ou ressuscite (`false`) un élément, en LWW sur `stamp`.
    pub fn set_deleted(&mut self, elem: ItemId, deleted: bool, stamp: OpId) -> Result<bool, SeqError> {
        let cur = self.current_slot(elem);
        let before = self.slot_id_visible(cur);
        let (_, reg) = self.home_mut(elem).ok_or(SeqError::MissingElement(elem))?;
        let changed = reg.set(deleted, stamp);
        if changed {
            self.adjust_visible(cur, before);
        }
        Ok(changed)
    }

    /// Déplace `elem` après l'emplacement `after`, dans un nouvel emplacement `slot`
    /// (identifiant issu de l'op de déplacement). LWW sur `slot.op`.
    pub fn move_elem(&mut self, elem: ItemId, after: Option<ItemId>, slot: ItemId) -> Result<bool, SeqError> {
        if !self.contains(elem) {
            return Err(SeqError::MissingElement(elem));
        }
        if !self.index.contains_key(&slot) {
            let (c, p) = self.integration_point(after, slot)?;
            self.place(c, p, vec![Slot { id: slot, kind: SlotKind::Moved { elem } }], 0);
        }
        self.set_position(elem, slot, slot.op)
    }

    /// Remet `elem` dans un de ses emplacements existants (annulation d'un déplacement).
    pub fn restore_slot(&mut self, elem: ItemId, slot: ItemId, stamp: OpId) -> Result<bool, SeqError> {
        match self.slot(slot) {
            Some(Slot { kind: SlotKind::Home { .. }, id }) if *id == elem => {}
            Some(Slot { kind: SlotKind::Moved { elem: e }, .. }) if *e == elem => {}
            Some(_) => return Err(SeqError::ForeignSlot(slot)),
            None => return Err(SeqError::MissingElement(slot)),
        }
        self.set_position(elem, slot, stamp)
    }

    fn set_position(&mut self, elem: ItemId, slot: ItemId, stamp: OpId) -> Result<bool, SeqError> {
        let mut reg = self.position(elem);
        let old_slot = reg.value;
        if !reg.set(slot, stamp) {
            return Ok(false);
        }
        let old_vis = self.slot_id_visible(old_slot);
        let new_vis = self.slot_id_visible(slot);
        self.moves.insert(elem, reg);
        self.adjust_visible(old_slot, old_vis);
        self.adjust_visible(slot, new_vis);
        Ok(true)
    }

    fn chunk_iter(&self) -> impl Iterator<Item = &Chunk<T>> {
        let mut c = self.head;
        core::iter::from_fn(move || {
            if c == NONE {
                return None;
            }
            let chunk = &self.chunks[c as usize];
            c = chunk.next;
            Some(chunk)
        })
    }

    /// Parcourt tous les emplacements dans l'ordre (pierres tombales comprises).
    pub fn slots(&self) -> impl Iterator<Item = SlotInfo> + '_ {
        self.chunk_iter().flat_map(|c| c.slots.iter()).map(move |s| SlotInfo {
            slot: s.id,
            elem: match s.kind {
                SlotKind::Home { .. } => s.id,
                SlotKind::Moved { elem } => elem,
            },
            visible: self.slot_visible(s),
        })
    }

    /// Parcourt les éléments visibles dans l'ordre.
    pub fn iter(&self) -> impl Iterator<Item = (ItemId, &T)> + '_ {
        self.chunk_iter()
            .filter(|c| c.visible > 0)
            .flat_map(|c| c.slots.iter())
            .filter_map(move |s| {
                if !self.slot_visible(s) {
                    return None;
                }
                match &s.kind {
                    SlotKind::Home { value, .. } => Some((s.id, value)),
                    SlotKind::Moved { elem } => self.get(*elem).map(|v| (*elem, v)),
                }
            })
    }

    /// Identifiants des éléments visibles dans l'ordre.
    pub fn ids(&self) -> impl Iterator<Item = ItemId> + '_ {
        self.iter().map(|(id, _)| id)
    }

    /// Élément visible au rang `index`.
    pub fn nth(&self, index: usize) -> Option<ItemId> {
        let mut remaining = index;
        for chunk in self.chunk_iter() {
            let v = chunk.visible as usize;
            if remaining >= v {
                remaining -= v;
                continue;
            }
            for s in &chunk.slots {
                if self.slot_visible(s) {
                    if remaining == 0 {
                        return Some(match s.kind {
                            SlotKind::Home { .. } => s.id,
                            SlotKind::Moved { elem } => elem,
                        });
                    }
                    remaining -= 1;
                }
            }
        }
        None
    }

    /// Emplacement courant de l'élément visible au rang `index` (ancre pour une insertion après).
    pub fn nth_slot(&self, index: usize) -> Option<ItemId> {
        self.nth(index).map(|e| self.current_slot(e))
    }

    /// Rang visible de l'élément (s'il est visible).
    pub fn index_of(&self, elem: ItemId) -> Option<usize> {
        let slot = self.current_slot(elem);
        if !self.slot_id_visible(slot) {
            return None;
        }
        let target = *self.index.get(&slot)?;
        let mut acc = 0usize;
        let mut c = self.head;
        while c != NONE {
            let chunk = &self.chunks[c as usize];
            if c == target {
                for s in &chunk.slots {
                    if s.id == slot {
                        return Some(acc);
                    }
                    if self.slot_visible(s) {
                        acc += 1;
                    }
                }
                return None;
            }
            acc += chunk.visible as usize;
            c = chunk.next;
        }
        None
    }

    /// Élément logé dans un emplacement (lui-même pour un emplacement d'origine).
    pub fn elem_of_slot(&self, slot: ItemId) -> Option<ItemId> {
        match &self.slot(slot)?.kind {
            SlotKind::Home { .. } => Some(slot),
            SlotKind::Moved { elem } => Some(*elem),
        }
    }

    /// Emplacement courant d'un élément.
    pub fn slot_of(&self, elem: ItemId) -> ItemId {
        self.current_slot(elem)
    }

    /// Dernier emplacement de la séquence (pour insérer à la fin).
    pub fn last_slot(&self) -> Option<ItemId> {
        let mut last = None;
        for chunk in self.chunk_iter() {
            if let Some(s) = chunk.slots.last() {
                last = Some(s.id);
            }
        }
        last
    }

    /// Emplacement visible qui précède `elem` (ancre pour remettre un élément à sa place).
    pub fn visible_predecessor(&self, elem: ItemId) -> Option<ItemId> {
        let i = self.index_of(elem)?;
        if i == 0 {
            None
        } else {
            self.nth_slot(i - 1)
        }
    }
}

/// Représentation à plat (sérialisation, comparaison).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RgaRepr<T> {
    slots: Vec<FlatSlot<T>>,
    moves: Vec<(ItemId, Reg<ItemId>)>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
enum FlatSlot<T> {
    /// Élément jamais supprimé ni ressuscité (le cas courant, sans registre explicite).
    Live(ItemId, T),
    /// Élément dont le registre de suppression a été écrit.
    Stamped(ItemId, T, Reg<bool>),
    /// Emplacement de déplacement.
    Moved(ItemId, ItemId),
}

impl<T: Clone> From<&Rga<T>> for RgaRepr<T> {
    fn from(r: &Rga<T>) -> Self {
        let slots = r
            .chunk_iter()
            .flat_map(|c| c.slots.iter())
            .map(|s| match &s.kind {
                SlotKind::Home { value, deleted } => {
                    if !deleted.value && deleted.stamp == s.id.op {
                        FlatSlot::Live(s.id, value.clone())
                    } else {
                        FlatSlot::Stamped(s.id, value.clone(), deleted.clone())
                    }
                }
                SlotKind::Moved { elem } => FlatSlot::Moved(s.id, *elem),
            })
            .collect();
        RgaRepr { slots, moves: r.moves.iter().map(|(k, v)| (*k, v.clone())).collect() }
    }
}

impl<T: Clone> From<RgaRepr<T>> for Rga<T> {
    fn from(repr: RgaRepr<T>) -> Self {
        let mut rga = Rga::<T> { chunks: Vec::new(), moves: repr.moves.into_iter().collect(), ..Default::default() };
        let mut slots: Vec<Slot<T>> = repr
            .slots
            .into_iter()
            .map(|f| match f {
                FlatSlot::Live(id, value) => Slot { id, kind: SlotKind::Home { value, deleted: Reg::new(false, id.op) } },
                FlatSlot::Stamped(id, value, deleted) => Slot { id, kind: SlotKind::Home { value, deleted } },
                FlatSlot::Moved(id, elem) => Slot { id, kind: SlotKind::Moved { elem } },
            })
            .collect();
        // Blocs à moitié pleins : laisse de la place aux insertions futures.
        let per = CHUNK_MAX / 2;
        let mut chunks = Vec::new();
        while !slots.is_empty() {
            let rest = slots.split_off(slots.len().min(per));
            chunks.push(core::mem::replace(&mut slots, rest));
        }
        if chunks.is_empty() {
            chunks.push(Vec::new());
        }
        let n = chunks.len();
        for (i, s) in chunks.into_iter().enumerate() {
            for slot in &s {
                rga.index.insert(slot.id, i as u32);
            }
            rga.chunks.push(Chunk { slots: s, next: if i + 1 < n { (i + 1) as u32 } else { NONE }, visible: 0 });
        }
        rga.head = 0;
        let mut total = 0;
        for i in 0..rga.chunks.len() {
            let v = rga.chunks[i].slots.iter().filter(|s| rga.slot_visible(s)).count();
            rga.chunks[i].visible = v as u32;
            total += v;
        }
        rga.visible = total;
        rga
    }
}

impl<T: Clone + PartialEq> PartialEq for Rga<T> {
    fn eq(&self, other: &Self) -> bool {
        RgaRepr::from(self) == RgaRepr::from(other)
    }
}

impl<T: Clone + Serialize> Serialize for Rga<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        RgaRepr::from(self).serialize(s)
    }
}

impl<'de, T: Clone + Deserialize<'de>> Deserialize<'de> for Rga<T> {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        RgaRepr::<T>::deserialize(d).map(Rga::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::SiteId;

    fn op(site: u16, c: u32) -> OpId {
        OpId::new(SiteId(site), c)
    }

    fn text(r: &Rga<char>) -> String {
        r.iter().map(|(_, c)| *c).collect()
    }

    #[test]
    fn insert_string_and_concurrent_siblings() {
        let mut r = Rga::new();
        r.insert(None, op(1, 1).item(0), "ac".chars()).unwrap();
        let a = op(1, 1).item(0);
        // Deux insertions concurrentes après « a » : la plus récente (plus grand id) d'abord.
        r.insert(Some(a), op(2, 2).item(0), "X".chars()).unwrap();
        r.insert(Some(a), op(3, 2).item(0), "Y".chars()).unwrap();
        assert_eq!(text(&r), "aYXc");
        // Ordre d'arrivée inverse → même résultat.
        let mut r2 = Rga::new();
        r2.insert(None, op(1, 1).item(0), "ac".chars()).unwrap();
        r2.insert(Some(a), op(3, 2).item(0), "Y".chars()).unwrap();
        r2.insert(Some(a), op(2, 2).item(0), "X".chars()).unwrap();
        assert_eq!(r, r2);
    }

    #[test]
    fn no_interleaving_of_concurrent_runs() {
        // Deux sites tapent chacun un mot au même endroit : les mots ne s'entremêlent pas.
        let mut r = Rga::new();
        r.insert(None, op(1, 1).item(0), "|".chars()).unwrap();
        let anchor = op(1, 1).item(0);
        let mut prev = anchor;
        for (i, ch) in "abc".chars().enumerate() {
            let id = op(1, 2 + i as u32).item(0);
            r.insert(Some(prev), id, [ch]).unwrap();
            prev = id;
        }
        let mut prev = anchor;
        for (i, ch) in "XYZ".chars().enumerate() {
            let id = op(2, 2 + i as u32).item(0);
            r.insert(Some(prev), id, [ch]).unwrap();
            prev = id;
        }
        let t = text(&r);
        assert!(t == "|XYZabc" || t == "|abcXYZ", "{t}");
    }

    #[test]
    fn delete_revive_lww() {
        let mut r = Rga::new();
        r.insert(None, op(1, 1).item(0), "abc".chars()).unwrap();
        let b = op(1, 1).item(1);
        r.set_deleted(b, true, op(2, 5)).unwrap();
        assert_eq!(text(&r), "ac");
        // Une résurrection plus ancienne perd.
        assert!(!r.set_deleted(b, false, op(1, 4)).unwrap());
        assert_eq!(text(&r), "ac");
        r.set_deleted(b, false, op(1, 6)).unwrap();
        assert_eq!(text(&r), "abc");
        assert_eq!(r.len(), 3);
    }

    #[test]
    fn move_lww_and_restore() {
        let mut r: Rga<char> = Rga::new();
        r.insert(None, op(1, 1).item(0), "abcd".chars()).unwrap();
        let a = op(1, 1).item(0);
        let d = op(1, 1).item(3);
        // Déplace « a » après « d ».
        r.move_elem(a, Some(d), op(1, 2).item(0)).unwrap();
        assert_eq!(text(&r), "bcda");
        // Déplacement concurrent plus ancien de « a » au début (arrive après) : perd.
        r.move_elem(a, None, op(0, 2).item(0)).unwrap();
        assert_eq!(text(&r), "bcda");
        assert_eq!(r.len(), 4);
        // Restauration de l'emplacement d'origine.
        r.restore_slot(a, a, op(1, 3)).unwrap();
        assert_eq!(text(&r), "abcd");
        assert_eq!(r.index_of(a), Some(0));
        assert!(r.restore_slot(a, op(1, 1).item(1), op(1, 4)).is_err());
    }

    #[test]
    fn large_sequence_chunks_and_positions() {
        let mut r = Rga::new();
        let mut prev = None;
        for i in 0..1000u32 {
            let id = op(1, i + 1).item(0);
            r.insert(prev, id, [i]).unwrap();
            prev = Some(id);
        }
        assert_eq!(r.len(), 1000);
        assert_eq!(r.nth(777), Some(op(1, 778).item(0)));
        assert_eq!(r.index_of(op(1, 500).item(0)), Some(499));
        for i in (0..1000u32).step_by(2) {
            r.set_deleted(op(1, i + 1).item(0), true, op(2, 2000)).unwrap();
        }
        assert_eq!(r.len(), 500);
        assert_eq!(r.nth(0), Some(op(1, 2).item(0)));
        let repr = RgaRepr::from(&r);
        let back = Rga::from(repr);
        assert_eq!(back, r);
        assert_eq!(back.len(), 500);
        assert_eq!(back.index_of(op(1, 1000).item(0)), Some(499));
    }

    #[test]
    fn missing_anchor_is_error() {
        let mut r: Rga<char> = Rga::new();
        assert_eq!(
            r.insert(Some(op(9, 9).item(0)), op(1, 10).item(0), ['x']),
            Err(SeqError::MissingAnchor(op(9, 9).item(0)))
        );
        // Idempotence.
        r.insert(None, op(1, 1).item(0), ['a']).unwrap();
        assert!(!r.insert(None, op(1, 1).item(0), ['a']).unwrap());
        assert_eq!(r.len(), 1);
    }
}
