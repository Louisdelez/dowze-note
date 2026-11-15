//! Zones de texte (blocs texte) : largeur fixe, hauteur qui suit le contenu, ou largeur
//! ajustée au texte (`fit_width_to_text`), avec les marges internes du bloc.

use nb_model::entities::BlockState;
use nb_model::values::{Margins, Point, Size};

use crate::layout::{FieldLayout, Flow, LineGrid, Overlay, TextEngine};
use crate::snapshot::FieldSnapshot;
use crate::style::TEXT_BOX_MARGINS;

/// Règle de taille d'une zone de texte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoxSizing {
    /// Taille du bloc, contenu rogné.
    Fixed,
    /// Largeur du bloc, hauteur au moins celle du bloc et agrandie au contenu (défaut).
    AutoHeight,
    /// Largeur ajustée au texte, jusqu'à `max_width`.
    AutoWidth {
        /// Largeur maximale (zone de la page).
        max_width: f32,
    },
}

/// Zone de texte mise en page.
#[derive(Clone, Debug)]
pub struct TextBoxLayout {
    /// Texte (coordonnées de la zone : origine en `content_origin`).
    pub field: FieldLayout,
    /// Taille de la zone après ajustement.
    pub size: Size,
    /// Origine du texte dans la zone (marges internes).
    pub content_origin: Point,
    /// Le texte dépasse la zone (taille fixe).
    pub overflow: bool,
}

/// Marges internes effectives d'un bloc.
pub fn margins_of(block: &BlockState) -> Margins {
    block.margins.value.unwrap_or(TEXT_BOX_MARGINS)
}

/// Met en page le texte d'une zone.
pub fn layout_text_box(
    engine: &mut TextEngine,
    snap: &FieldSnapshot,
    block: &BlockState,
    sizing: BoxSizing,
    grid: Option<LineGrid>,
    overlay: &Overlay,
) -> TextBoxLayout {
    let m = margins_of(block);
    let size = block.size.value;
    let sizing = match sizing {
        BoxSizing::AutoHeight if block.fit_width_to_text.value => BoxSizing::AutoWidth { max_width: size.width.max(1.0) * 4.0 },
        s => s,
    };
    let inner_w = |w: f32| (w - m.left - m.right).max(8.0);
    let flow = |w: f32| Flow { grid, ..Flow::new(w) };
    let (field, width) = match sizing {
        BoxSizing::Fixed | BoxSizing::AutoHeight => (engine.layout(snap, &flow(inner_w(size.width)), overlay), size.width),
        BoxSizing::AutoWidth { max_width } => {
            let max_inner = inner_w(max_width);
            let first = engine.layout(snap, &flow(max_inner), overlay);
            let w = first.content_width.clamp(8.0, max_inner).ceil();
            // Seconde passe à la largeur mesurée (alignement centré / droite).
            let l = if (w - max_inner).abs() > 0.5 { engine.layout(snap, &flow(w), overlay) } else { first };
            (l, w + m.left + m.right)
        }
    };
    let content_h = field.bottom + m.top + m.bottom;
    let (height, overflow) = match sizing {
        BoxSizing::Fixed => (size.height, content_h > size.height + 0.5),
        _ => (content_h.max(match sizing {
            BoxSizing::AutoHeight => size.height,
            _ => 0.0,
        }), false),
    };
    TextBoxLayout { field, size: Size::new(width, height), content_origin: Point::new(m.left, m.top), overflow }
}
