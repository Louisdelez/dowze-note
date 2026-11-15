//! Encre d'entrée de la reconnaissance : traits (points horodatés) avec leur identifiant
//! d'entité, extraits d'une page de `nb-model` ou d'un `nb_ink::Stroke`.

use nb_model::entities::EntityBody;
use nb_model::ids::{EntityId, PageId};
use nb_model::state::NoteState;
use serde::{Deserialize, Serialize};

/// Identifiant d'un trait : l'entité encre du modèle (une encre peut porter plusieurs
/// sous-chemins ; ils gardent le même identifiant).
pub type StrokeId = EntityId;

/// Point d'un trait (pt de page ; `t` en ms, 0 si inconnu).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct InkPoint {
    pub x: f32,
    pub y: f32,
    pub t: f64,
}

/// Boîte englobante (pt de page, y vers le bas).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BBox {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl BBox {
    pub const EMPTY: BBox = BBox { x0: f32::INFINITY, y0: f32::INFINITY, x1: f32::NEG_INFINITY, y1: f32::NEG_INFINITY };

    pub fn new(x0: f32, y0: f32, x1: f32, y1: f32) -> Self {
        BBox { x0, y0, x1, y1 }
    }
    pub fn is_empty(&self) -> bool {
        self.x1 < self.x0 || self.y1 < self.y0
    }
    pub fn width(&self) -> f32 {
        (self.x1 - self.x0).max(0.0)
    }
    pub fn height(&self) -> f32 {
        (self.y1 - self.y0).max(0.0)
    }
    pub fn cx(&self) -> f32 {
        0.5 * (self.x0 + self.x1)
    }
    pub fn cy(&self) -> f32 {
        0.5 * (self.y0 + self.y1)
    }
    pub fn include(&mut self, x: f32, y: f32) {
        self.x0 = self.x0.min(x);
        self.y0 = self.y0.min(y);
        self.x1 = self.x1.max(x);
        self.y1 = self.y1.max(y);
    }
    pub fn union(&self, o: &BBox) -> BBox {
        BBox { x0: self.x0.min(o.x0), y0: self.y0.min(o.y0), x1: self.x1.max(o.x1), y1: self.y1.max(o.y1) }
    }
    pub fn inflate(&self, d: f32) -> BBox {
        BBox { x0: self.x0 - d, y0: self.y0 - d, x1: self.x1 + d, y1: self.y1 + d }
    }
    /// Recouvrement vertical (longueur).
    pub fn v_overlap(&self, o: &BBox) -> f32 {
        (self.y1.min(o.y1) - self.y0.max(o.y0)).max(0.0)
    }
    /// Recouvrement horizontal (longueur).
    pub fn h_overlap(&self, o: &BBox) -> f32 {
        (self.x1.min(o.x1) - self.x0.max(o.x0)).max(0.0)
    }
    /// Rectangle du modèle (`nb_model::values::Rect`).
    pub fn to_rect(&self) -> nb_model::values::Rect {
        nb_model::values::Rect { origin: nb_model::values::Point::new(self.x0, self.y0), size: nb_model::values::Size::new(self.width(), self.height()) }
    }
}

/// Trait à reconnaître.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InkStroke {
    pub id: StrokeId,
    pub points: Vec<InkPoint>,
    /// Largeur du trait (pt), pour le rendu en image.
    pub width: f32,
}

impl InkStroke {
    pub fn new(id: StrokeId, points: Vec<InkPoint>) -> Self {
        InkStroke { id, points, width: 2.0 }
    }

    /// Trait depuis des positions sans horodatage.
    pub fn from_xy(id: StrokeId, xy: &[(f32, f32)]) -> Self {
        InkStroke::new(id, xy.iter().enumerate().map(|(i, &(x, y))| InkPoint { x, y, t: i as f64 * 1000.0 / 240.0 }).collect())
    }

    pub fn bbox(&self) -> BBox {
        let mut b = BBox::EMPTY;
        for p in &self.points {
            b.include(p.x, p.y);
        }
        b
    }

    /// Longueur de la ligne centrale.
    pub fn length(&self) -> f32 {
        self.points.windows(2).map(|w| ((w[1].x - w[0].x).powi(2) + (w[1].y - w[0].y).powi(2)).sqrt()).sum()
    }

    /// Premier horodatage.
    pub fn start_time(&self) -> f64 {
        self.points.first().map_or(0.0, |p| p.t)
    }
}

/// Boîte de plusieurs traits.
pub fn bbox_of<'a>(strokes: impl IntoIterator<Item = &'a InkStroke>) -> BBox {
    let mut b = BBox::EMPTY;
    for s in strokes {
        let sb = s.bbox();
        if !sb.is_empty() {
            b = b.union(&sb);
        }
    }
    b
}

/// Trait `nb-ink` (après `StrokeBuilder::finish` ou décodage) → trait à reconnaître.
pub fn from_ink_stroke(id: StrokeId, s: &nb_ink::Stroke) -> InkStroke {
    let width = s.points.iter().map(|p| p.width).sum::<f32>() / s.points.len().max(1) as f32;
    InkStroke { id, points: s.points.iter().map(|p| InkPoint { x: p.pos.x, y: p.pos.y, t: p.t }).collect(), width: width.max(0.5) }
}

/// Outils dont l'encre est de l'écriture (le surligneur, le ruban et le laser n'en sont pas).
fn is_writing(tool: nb_model::values::Tool) -> bool {
    use nb_model::values::Tool as T;
    matches!(tool, T::Pen | T::Pencil)
}

/// Traits d'écriture vivants d'une page, en coordonnées de page (placements appliqués). Chaque
/// sous-chemin d'une encre devient un trait portant l'identifiant de l'encre.
pub fn page_strokes(state: &NoteState, page: PageId) -> Vec<InkStroke> {
    let c = nb_ink::InkConstants::default();
    let mut out = Vec::new();
    for e in state.live_entities() {
        let (EntityBody::Ink(ink), Some(pl)) = (&e.body, &e.placement) else { continue };
        if pl.page.value != page {
            continue;
        }
        let props = nb_ink::model::ink_props(ink);
        if !is_writing(props.tool) {
            continue;
        }
        let Ok(dec) = nb_ink::model::decode_ink(&props, pl, &c) else { continue };
        for s in &dec.strokes {
            if !s.points.is_empty() {
                out.push(from_ink_stroke(e.id, s));
            }
        }
    }
    out
}

/// Traits des entités `ids` (sélection), toutes pages confondues, en coordonnées de leur page.
pub fn entity_strokes(state: &NoteState, ids: &[EntityId]) -> Vec<(PageId, InkStroke)> {
    let c = nb_ink::InkConstants::default();
    let mut out = Vec::new();
    for id in ids {
        let Some(e) = state.live_entity(*id) else { continue };
        let (EntityBody::Ink(ink), Some(pl)) = (&e.body, &e.placement) else { continue };
        let props = nb_ink::model::ink_props(ink);
        if !is_writing(props.tool) {
            continue;
        }
        let Ok(dec) = nb_ink::model::decode_ink(&props, pl, &c) else { continue };
        for s in &dec.strokes {
            if !s.points.is_empty() {
                out.push((pl.page.value, from_ink_stroke(e.id, s)));
            }
        }
    }
    out
}

/// Empreinte stable d'un ensemble de traits (identifiants et boîtes arrondies au point) : une
/// page dont l'empreinte n'a pas changé n'est pas reconnue à nouveau ; un déplacement change
/// l'empreinte (les boîtes de surlignage doivent suivre).
pub fn signature(strokes: &[InkStroke]) -> u64 {
    let mut keys: Vec<(u32, u16, [i32; 4])> = strokes
        .iter()
        .map(|s| {
            let b = s.bbox();
            (s.id.counter, s.id.site.0, [b.x0.round() as i32, b.y0.round() as i32, b.x1.round() as i32, b.y1.round() as i32])
        })
        .collect();
    keys.sort_unstable();
    keys.dedup();
    // FNV-1a 64 bits.
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for &b in bytes {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    for (c, s, b) in keys {
        eat(&c.to_le_bytes());
        eat(&s.to_le_bytes());
        for v in b {
            eat(&v.to_le_bytes());
        }
    }
    h
}
