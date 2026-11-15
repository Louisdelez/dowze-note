//! Document du spike : traits validés (encodés comme dans `CreateInk`), annulation, gomme.

use nb_ink::boolean::{erase_exact, Shape};
use nb_ink::eraser::{whole_stroke_hits, EraserPath};
use nb_ink::model::DecodedInk;
use nb_ink::{EncodedStroke, InkConstants, Rect, Stroke};
use nb_render::{decoded_ink_mesh, stroke_mesh, stroke_mesh_lod, Mesh, Renderer};
use std::collections::BTreeMap;

/// Trait stocké : forme encodée (ce qui serait écrit dans l'op) + forme décodée (rendu, gomme).
#[derive(Clone, Debug)]
pub struct StoredStroke {
    pub encoded: EncodedStroke,
    pub stroke: Stroke,
    pub bounds: Rect,
    /// Contour exact après gomme partielle (`EncodedCustomPath`).
    pub custom: Option<Vec<Shape>>,
}

impl StoredStroke {
    /// Maillages complet et simplifié (zooms faibles).
    pub fn meshes(&self, c: &InkConstants) -> (Mesh, Mesh) {
        match &self.custom {
            Some(custom) => {
                let m = decoded_ink_mesh(&DecodedInk { strokes: vec![self.stroke.clone()], custom: Some(custom.clone()), fill: None }, c).mesh;
                (m.clone(), m)
            }
            None => (stroke_mesh(&self.stroke, c).mesh, stroke_mesh_lod(&self.stroke, c, 0.35)),
        }
    }
}

/// Traits retirés (avec leur contenu) et identifiants ajoutés par un geste de gomme.
type EraseAcc = (Vec<(u64, StoredStroke)>, Vec<u64>);

#[derive(Clone, Debug)]
enum Action {
    Add(Vec<u64>),
    /// Gomme : traits retirés (avec leur contenu) et morceaux ajoutés.
    Replace { removed: Vec<(u64, StoredStroke)>, added: Vec<u64> },
}

/// Document.
pub struct Doc {
    pub c: InkConstants,
    pub strokes: BTreeMap<u64, StoredStroke>,
    next_id: u64,
    undo: Vec<Action>,
    redo: Vec<(Action, Vec<(u64, StoredStroke)>)>,
    /// Geste de gomme en cours (fusionné en une seule action d'annulation).
    erase_acc: Option<EraseAcc>,
    pub encoded_bytes: usize,
    /// Gomme de trait entier : traits touchés pendant le geste, montrés à 30 % jusqu'à la levée.
    pub pending_whole: Vec<(u64, StoredStroke, Mesh)>,
    /// Horodatage (ms) de la fin du dernier trait ajouté : regroupement d'annulation.
    last_add_t: Option<f64>,
}

impl Doc {
    pub fn new(c: InkConstants) -> Self {
        Self { c, strokes: BTreeMap::new(), next_id: 1, undo: Vec::new(), redo: Vec::new(), erase_acc: None, encoded_bytes: 0, pending_whole: Vec::new(), last_add_t: None }
    }

    pub fn len(&self) -> usize {
        self.strokes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.strokes.is_empty()
    }

    /// Encode, décode (le rendu montre exactement ce qui est stocké) et téssellise un trait.
    pub fn store(&self, stroke: &Stroke) -> StoredStroke {
        let encoded = EncodedStroke::encode(stroke, &self.c);
        let decoded = encoded.decode(&self.c).unwrap_or_else(|_| stroke.clone());
        let bounds = decoded.bounds();
        StoredStroke { encoded, stroke: decoded, bounds, custom: None }
    }

    /// Morceau de gomme exacte : ligne centrale + contour exact.
    pub fn store_piece(&self, piece: &nb_ink::boolean::ErasedPiece) -> StoredStroke {
        let mut s = self.store(&piece.stroke);
        s.bounds = nb_ink::boolean::shapes_bounds(&piece.shapes).union(&s.bounds);
        s.custom = Some(piece.shapes.clone());
        s
    }

    fn insert(&mut self, r: &mut Renderer, id: u64, s: StoredStroke) {
        let (m, lod) = s.meshes(&self.c);
        r.add_stroke_lod(id, s.stroke.brush.layer(), s.bounds, &m, Some(&lod));
        self.encoded_bytes += s.encoded.path.len();
        self.strokes.insert(id, s);
    }

    fn take(&mut self, r: &mut Renderer, id: u64) -> Option<StoredStroke> {
        let s = self.strokes.remove(&id)?;
        self.encoded_bytes -= s.encoded.path.len();
        r.remove_stroke(id);
        Some(s)
    }

    /// Ajoute un trait terminé (annulable). Les traits commencés moins de 1 s après la fin du
    /// précédent sont annulés ensemble (constantes-rendu §14).
    pub fn add(&mut self, r: &mut Renderer, stroke: &Stroke) -> u64 {
        let id = self.add_raw(r, self.store(stroke));
        let t0 = stroke.points.first().map(|p| p.t).unwrap_or(0.0);
        let t1 = stroke.points.last().map(|p| p.t).unwrap_or(0.0);
        let grouped = self.last_add_t.is_some_and(|t| t0 - t >= 0.0 && t0 - t < self.c.undo_group_ink_ms as f64);
        match self.undo.last_mut() {
            Some(Action::Add(ids)) if grouped => ids.push(id),
            _ => self.undo.push(Action::Add(vec![id])),
        }
        self.last_add_t = Some(t1);
        self.redo.clear();
        id
    }

    /// Ajoute sans historique (chargement, page de stress).
    pub fn add_raw(&mut self, r: &mut Renderer, s: StoredStroke) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.insert(r, id, s);
        id
    }

    pub fn clear(&mut self, r: &mut Renderer) {
        self.strokes.clear();
        self.undo.clear();
        self.redo.clear();
        self.encoded_bytes = 0;
        r.clear_strokes();
    }

    /// Gomme un segment. `partial` : découpe vectorielle ; sinon trait entier (surligneur prioritaire).
    pub fn erase(&mut self, r: &mut Renderer, eraser: &EraserPath, partial: bool) -> usize {
        let area = eraser.bounds();
        let candidates: Vec<u64> = self.strokes.iter().filter(|(_, s)| s.bounds.intersects(&area)).map(|(id, _)| *id).collect();
        if candidates.is_empty() {
            return 0;
        }
        let mut changed = 0;
        self.erase_acc.get_or_insert_with(Default::default);
        let mut removed = Vec::new();
        let mut added_pieces = Vec::new();
        if partial {
            // Gomme exacte : soustraction du contour de la gomme (référence §7).
            for id in candidates {
                let s = &self.strokes[&id];
                if let Some(pieces) = erase_exact(&s.stroke, s.custom.as_deref(), eraser, &self.c) {
                    removed.push(id);
                    added_pieces.extend(pieces);
                }
            }
        } else {
            // Trait entier : aperçu à 30 % jusqu'à la levée, priorité surligneur > ruban > encre.
            let refs: Vec<&Stroke> = candidates.iter().map(|id| &self.strokes[id].stroke).collect();
            for i in whole_stroke_hits(&refs, eraser, true) {
                let id = candidates[i];
                if let Some(s) = self.take(r, id) {
                    let (mut m, _) = s.meshes(&self.c);
                    for v in &mut m.vertices {
                        v.opacity *= 0.3;
                    }
                    self.pending_whole.push((id, s, m));
                    changed += 1;
                }
            }
            return changed;
        }
        for id in removed {
            if let Some(s) = self.take(r, id) {
                changed += 1;
                let acc = self.erase_acc.as_mut().unwrap();
                // Un morceau créé par ce même geste n'a pas besoin d'être restauré.
                if let Some(pos) = acc.1.iter().position(|x| *x == id) {
                    acc.1.remove(pos);
                } else {
                    acc.0.push((id, s));
                }
            }
        }
        for piece in added_pieces {
            let stored = self.store_piece(&piece);
            let id = self.add_raw(r, stored);
            self.erase_acc.as_mut().unwrap().1.push(id);
        }
        changed
    }

    /// Déplace des traits (sélection) : chaque trait est remplacé par sa copie décalée ; une
    /// seule étape d'annulation. Renvoie les nouveaux identifiants.
    pub fn translate(&mut self, r: &mut Renderer, ids: &[u64], d: nb_ink::Vec2) -> Vec<u64> {
        let mut removed = Vec::new();
        let mut added = Vec::new();
        for id in ids {
            if let Some(mut s) = self.take(r, *id) {
                let old = s.clone();
                for p in &mut s.stroke.points {
                    p.pos = p.pos + d;
                }
                if let Some(c) = s.custom.as_mut() {
                    for q in c.iter_mut().flatten().flatten() {
                        *q = *q + d;
                    }
                }
                s.bounds = Rect { min: s.bounds.min + d, max: s.bounds.max + d };
                s.encoded.origin = s.encoded.origin + d;
                added.push(self.add_raw(r, s));
                removed.push((*id, old));
            }
        }
        if !removed.is_empty() {
            self.undo.push(Action::Replace { removed, added: added.clone() });
            self.redo.clear();
        }
        added
    }

    /// Termine le geste de gomme courant (une entrée d'annulation).
    pub fn end_erase(&mut self) {
        self.last_add_t = None;
        if !self.pending_whole.is_empty() {
            let acc = self.erase_acc.get_or_insert_with(Default::default);
            for (id, s, _) in self.pending_whole.drain(..) {
                acc.0.push((id, s));
            }
        }
        if let Some((removed, added)) = self.erase_acc.take() {
            if !removed.is_empty() || !added.is_empty() {
                self.undo.push(Action::Replace { removed, added });
                self.redo.clear();
            }
        }
    }

    pub fn undo(&mut self, r: &mut Renderer) -> bool {
        self.end_erase();
        let Some(a) = self.undo.pop() else { return false };
        match &a {
            Action::Add(ids) => {
                let taken: Vec<_> = ids.iter().filter_map(|id| self.take(r, *id).map(|s| (*id, s))).collect();
                self.redo.push((a, taken));
            }
            Action::Replace { removed, added } => {
                let taken: Vec<_> = added.iter().filter_map(|id| self.take(r, *id).map(|s| (*id, s))).collect();
                for (id, s) in removed.clone() {
                    self.insert(r, id, s);
                }
                self.redo.push((a, taken));
            }
        }
        true
    }

    pub fn redo(&mut self, r: &mut Renderer) -> bool {
        let Some((a, taken)) = self.redo.pop() else { return false };
        match &a {
            Action::Add(_) => {
                for (id, s) in taken {
                    self.insert(r, id, s);
                }
            }
            Action::Replace { removed, .. } => {
                for (id, _) in removed {
                    self.take(r, *id);
                }
                for (id, s) in taken {
                    self.insert(r, id, s);
                }
            }
        }
        self.undo.push(a);
        true
    }
}
