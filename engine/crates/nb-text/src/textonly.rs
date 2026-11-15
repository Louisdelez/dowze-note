//! Vue « texte seul » : tout le texte saisi d'une note (corps, zones de texte, cellules de
//! tableau) remis en page dans une seule colonne étroite, sans encre, images ni formes.
//! Rien n'est modifié : chaque section garde la référence de son champ pour l'édition.
//!
//! Aussi : ordre de lecture des champs (recherche, compteur de mots) et éligibilité à
//! l'ouverture automatique en texte seul (iPhone : note sans PDF, encre, image ni forme).

use nb_model::entities::EntityBody;
use nb_model::ids::EntityId;
use nb_model::state::{NoteState, TextKey};
use nb_model::values::{BlockKind, Point};
use unicode_segmentation::UnicodeSegmentation;

use crate::display::DisplayList;
use crate::geometry::CaretPos;
use crate::layout::{FieldLayout, Flow, Overlay, TextEngine};
use crate::snapshot::FieldSnapshot;

/// Largeur de colonne par défaut de la vue texte seul.
pub const TEXT_ONLY_COLUMN: f32 = 640.0;
/// Espace entre deux sections.
pub const SECTION_GAP: f32 = 18.0;

/// Champs de texte vivants dans l'ordre de lecture : corps de la note, puis, page par page,
/// les blocs texte et tableaux triés de haut en bas puis de gauche à droite (cellules ligne
/// par ligne).
pub fn text_fields_in_order(state: &NoteState) -> Vec<TextKey> {
    let mut out = Vec::new();
    if state.texts.get(&TextKey::Body).is_some_and(|t| !t.is_empty()) {
        out.push(TextKey::Body);
    }
    for page in state.pages() {
        let mut blocks: Vec<(f32, f32, EntityId, BlockKind)> = state
            .entities_on_page(page.id)
            .into_iter()
            .filter_map(|e| {
                let EntityBody::Block(b) = &e.body else { return None };
                let k = b.state.kind.value;
                if !matches!(k, BlockKind::Text | BlockKind::Table) {
                    return None;
                }
                let o = e.placement.as_ref()?.origin.value;
                Some((o.y, o.x, e.id, k))
            })
            .collect();
        blocks.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
        for (_, _, id, kind) in blocks {
            match kind {
                BlockKind::Text => {
                    if state.texts.get(&TextKey::Entity(id)).is_some_and(|t| !t.is_empty()) {
                        out.push(TextKey::Entity(id));
                    }
                }
                _ => {
                    if let Some(m) = crate::table::TableModel::read(state, id) {
                        for r in 0..m.rows.len() {
                            for c in 0..m.columns.len() {
                                let k = m.key(r, c);
                                if state.texts.get(&k).is_some_and(|t| !t.is_empty()) {
                                    out.push(k);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// Vrai si la note ne contient que du texte (pas de page PDF, d'encre, de forme, d'image, de
/// formule ni de connecteur) : elle peut s'ouvrir directement en texte seul.
pub fn is_text_only_eligible(state: &NoteState) -> bool {
    if state.pages().any(|p| p.props.background.value.pdf.is_some()) {
        return false;
    }
    !state.live_entities().any(|e| match &e.body {
        EntityBody::Ink(_) | EntityBody::Shape(_) | EntityBody::Connector(_) => true,
        EntityBody::Block(b) => matches!(b.state.kind.value, BlockKind::Image | BlockKind::Math),
        _ => false,
    })
}

/// Nombre de mots du texte saisi (corps, zones de texte, cellules ; ni écriture ni PDF).
pub fn word_count(state: &NoteState) -> usize {
    text_fields_in_order(state)
        .into_iter()
        .filter_map(|k| state.texts.get(&k))
        .map(|t| t.plain_text().unicode_words().count())
        .sum()
}

/// Section de la vue texte seul.
#[derive(Clone, Debug)]
pub struct TextOnlySection {
    /// Champ d'origine.
    pub key: TextKey,
    /// Mise en page (coordonnées de la vue).
    pub layout: FieldLayout,
}

/// Vue texte seul mise en page.
#[derive(Clone, Debug)]
pub struct TextOnlyLayout {
    /// Sections dans l'ordre de lecture.
    pub sections: Vec<TextOnlySection>,
    /// Largeur de la colonne.
    pub width: f32,
    /// Hauteur totale.
    pub height: f32,
    /// Liste d'affichage.
    pub display: DisplayList,
}

impl TextOnlyLayout {
    /// Section et position sous un point.
    pub fn hit(&self, pt: Point) -> Option<(usize, CaretPos)> {
        let i = self.sections.iter().rposition(|s| s.layout.paragraphs.first().is_some_and(|p| p.top <= pt.y)).unwrap_or(0);
        let s = self.sections.get(i)?;
        Some((i, s.layout.hit(pt)))
    }
}

/// Met en page la vue texte seul dans une colonne de largeur `width`. `editing` : section
/// en cours d'édition et sa couche (IME, fautes).
pub fn layout_text_only(engine: &mut TextEngine, state: &NoteState, width: f32, editing: Option<(TextKey, &Overlay)>) -> TextOnlyLayout {
    let mut sections = Vec::new();
    let mut display = DisplayList::new();
    let mut y = 0.0;
    let empty = Overlay::default();
    for key in text_fields_in_order(state) {
        let Some(t) = state.texts.get(&key) else { continue };
        let snap = FieldSnapshot::from_rich_text(t);
        let overlay = match editing {
            Some((k, o)) if k == key => o,
            _ => &empty,
        };
        let flow = Flow { top: y, ..Flow::new(width) };
        let layout = engine.layout(&snap, &flow, overlay);
        display.items.extend(layout.display.items.iter().cloned());
        y = layout.bottom + SECTION_GAP;
        sections.push(TextOnlySection { key, layout });
    }
    TextOnlyLayout { sections, width, height: (y - SECTION_GAP).max(0.0), display }
}
