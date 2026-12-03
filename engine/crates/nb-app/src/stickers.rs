//! Autocollants personnels : la sélection (traits, formes) enregistrée sous un nom, puis posée
//! d'un geste dans n'importe quelle note.
//!
//! Le carnet est persisté dans les réglages du stockage (clé `dowzeNote.stickers`, JSON) : il suit
//! la bibliothèque (sauvegarde, synchronisation). Chaque autocollant garde ses entités avec des
//! origines relatives au coin haut-gauche de sa boîte ; la vignette est fournie par la coquille
//! (rendu GPU, voir `CanvasView::begin_thumbnail`).

use nb_ink::Vec2;
use nb_model::entities::{EntityBody, PlacementState};
use nb_model::ids::EntityId;
use nb_model::values::Point;
use serde::{Deserialize, Serialize};

use crate::store::{LibraryStore, StoreResult};
use crate::EditorController;

/// Clé du carnet dans les réglages.
pub const SETTING_KEY: &str = "dowzeNote.stickers";
/// Nombre maximal d'autocollants.
pub const MAX_STICKERS: usize = 200;

/// Autocollant.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sticker {
    pub id: String,
    pub name: String,
    /// Création (ms depuis l'époque Unix).
    pub created: i64,
    /// Taille (pt).
    pub size: (f32, f32),
    /// Entités, origines relatives au coin haut-gauche de l'autocollant.
    pub payload: Vec<(PlacementState, EntityBody)>,
    /// Vignette PNG (rendue par la coquille).
    #[serde(default)]
    pub thumb_png: Option<Vec<u8>>,
}

/// Carnet d'autocollants (le plus récent d'abord).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StickerBook {
    stickers: Vec<Sticker>,
}

impl StickerBook {
    /// Lit le carnet dans le stockage (vide s'il n'existe pas ou est illisible).
    pub fn load(store: &dyn LibraryStore) -> Self {
        let stickers = store.setting(SETTING_KEY).ok().flatten().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        StickerBook { stickers }
    }

    /// Écrit le carnet.
    pub fn save(&self, store: &dyn LibraryStore) -> StoreResult<()> {
        let bytes = serde_json::to_vec(&self.stickers).unwrap_or_default();
        store.set_setting(SETTING_KEY, &bytes)
    }

    pub fn list(&self) -> &[Sticker] {
        &self.stickers
    }

    pub fn get(&self, id: &str) -> Option<&Sticker> {
        self.stickers.iter().find(|s| s.id == id)
    }

    /// Enregistre la sélection de l'éditeur sous `name` (`None` si rien d'enregistrable).
    pub fn save_selection(&mut self, ed: &EditorController, name: &str) -> Option<Sticker> {
        let state = ed.note.state();
        let bounds = ed.selection_bounds()?;
        let mut payload = Vec::new();
        for id in &ed.selection {
            let Some(e) = state.live_entity(*id) else { continue };
            if !matches!(e.body, EntityBody::Ink(_) | EntityBody::Shape(_)) {
                continue;
            }
            let Some(mut pl) = e.placement.clone() else { continue };
            let Some(page) = ed.pages.iter().find(|p| p.id == pl.page.value) else { continue };
            let o = pl.origin.value;
            pl.origin.value = Point::new(page.rect.min.x + o.x - bounds.min.x, page.rect.min.y + o.y - bounds.min.y);
            payload.push((pl, e.body.clone()));
        }
        if payload.is_empty() {
            return None;
        }
        let name: String = name.trim().chars().take(60).collect();
        let s = Sticker {
            id: crate::types::id_of(crate::types::new_uuid()),
            name: if name.is_empty() { format!("Autocollant {}", self.stickers.len() + 1) } else { name },
            created: crate::now_ms(),
            size: (bounds.width(), bounds.height()),
            payload,
            thumb_png: None,
        };
        self.stickers.insert(0, s.clone());
        self.stickers.truncate(MAX_STICKERS);
        Some(s)
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let n = self.stickers.len();
        self.stickers.retain(|s| s.id != id);
        self.stickers.len() != n
    }

    pub fn rename(&mut self, id: &str, name: &str) -> bool {
        match self.stickers.iter_mut().find(|s| s.id == id) {
            Some(s) => {
                s.name = name.trim().chars().take(60).collect();
                true
            }
            None => false,
        }
    }

    /// Vignette rendue par la coquille.
    pub fn set_thumbnail(&mut self, id: &str, png: Vec<u8>) -> bool {
        match self.stickers.iter_mut().find(|s| s.id == id) {
            Some(s) => {
                s.thumb_png = Some(png);
                true
            }
            None => false,
        }
    }

    /// Pose l'autocollant `id`, centré en `at` (pt de document) ou au centre de la vue. Une
    /// étape d'annulation ; les entités posées deviennent la sélection.
    pub fn insert(&self, ed: &mut EditorController, id: &str, at: Option<Vec2>) -> Vec<EntityId> {
        let Some(s) = self.get(id) else { return Vec::new() };
        let v = ed.viewport.visible();
        let c = at.unwrap_or(nb_ink::vec2((v.min.x + v.max.x) * 0.5, (v.min.y + v.max.y) * 0.5));
        ed.ensure_page();
        let page = ed.pages[ed.page_at_doc(c)].clone();
        let top_left = nb_ink::vec2(c.x - s.size.0 * 0.5 - page.rect.min.x, c.y - s.size.1 * 0.5 - page.rect.min.y);
        let payloads: Vec<_> = s
            .payload
            .iter()
            .filter_map(|(pl, body)| {
                let mut pl = pl.clone();
                pl.page.value = page.id;
                nb_ink::model::duplicate(&pl, body, top_left)
            })
            .collect();
        if payloads.is_empty() {
            return Vec::new();
        }
        ed.close_group();
        let ids = ed.note.commit_group(payloads);
        ed.selection = ids.clone();
        ed.bump();
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{PointerEvent, PointerPhase, PointerSample};

    fn draw(e: &mut EditorController, y: f32, t0: f64) {
        e.pointer(&PointerEvent::single(PointerPhase::Down, PointerSample::mouse(100.0, y, t0)), t0);
        for i in 1..12 {
            let t = t0 + i as f64 * 8.0;
            e.pointer(&PointerEvent::single(PointerPhase::Move, PointerSample::mouse(100.0 + i as f32 * 8.0, y + (i % 3) as f32, t)), t);
        }
        e.pointer(&PointerEvent::single(PointerPhase::Up, PointerSample::mouse(200.0, y, t0 + 100.0)), t0 + 100.0);
    }

    #[test]
    fn save_reload_insert_undo() {
        let srv = crate::store::memory_server();
        let store = srv.client();
        let mut ed = EditorController::blank(nb_model::ids::SiteId(8));
        ed.resize(900.0, 700.0);
        draw(&mut ed, 200.0, 0.0);
        draw(&mut ed, 240.0, 3000.0);
        ed.select_all();
        assert_eq!(ed.selection.len(), 2);
        let bounds = ed.selection_bounds().unwrap();
        let mut book = StickerBook::load(&store);
        assert!(book.list().is_empty());
        let s = book.save_selection(&ed, "  Vagues  ").unwrap();
        assert_eq!((s.name.as_str(), s.payload.len()), ("Vagues", 2));
        assert!((s.size.0 - bounds.width()).abs() < 0.01);
        book.save(&store).unwrap();
        // Relu depuis le stockage.
        let mut book = StickerBook::load(&store);
        assert_eq!(book.list().len(), 1);
        assert!(book.rename(&s.id, "Ondes"));
        assert!(book.set_thumbnail(&s.id, vec![1, 2, 3]));
        // Pose ailleurs : 2 nouvelles entités centrées sur le point visé.
        let at = nb_ink::vec2(bounds.min.x + 300.0, bounds.min.y + 250.0);
        let ids = book.insert(&mut ed, &s.id, Some(at));
        assert_eq!(ids.len(), 2);
        let nb = ed.selection_bounds().unwrap();
        let c = nb_ink::vec2((nb.min.x + nb.max.x) * 0.5, (nb.min.y + nb.max.y) * 0.5);
        assert!(c.distance(at) < 2.0, "centre {c:?} / {at:?}");
        let count = |ed: &EditorController| ed.note.state().live_entities().filter(|e| matches!(e.body, EntityBody::Ink(_))).count();
        assert_eq!(count(&ed), 4);
        ed.undo();
        assert_eq!(count(&ed), 2);
        assert!(book.remove(&s.id));
        assert!(book.list().is_empty());
        assert!(book.insert(&mut ed, &s.id, None).is_empty());
    }
}
