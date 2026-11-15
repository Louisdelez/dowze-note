//! Description d'une page et de son papier (`PageBackground`, `Paper` du modèle).

use nb_ink::{InkConstants, Rect, Rgba8};

/// Motif du papier (`Flair` : `Lines=0, Dots=1, Grid=2` dans le modèle ; `None` = papier vierge).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Flair {
    #[default]
    None,
    Lines,
    Grid,
    Dots,
}

impl Flair {
    pub fn from_model(v: Option<u8>) -> Self {
        match v {
            Some(0) => Flair::Lines,
            Some(1) => Flair::Dots,
            Some(2) => Flair::Grid,
            _ => Flair::None,
        }
    }
    pub(crate) fn shader_code(self) -> f32 {
        match self {
            Flair::None => 0.0,
            Flair::Lines => 1.0,
            Flair::Grid => 2.0,
            Flair::Dots => 3.0,
        }
    }
}

/// Papier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paper {
    pub flair: Flair,
    pub spacing: f32,
    pub bleeds: bool,
    pub centered: bool,
    pub background: Rgba8,
    pub line_color: Rgba8,
    pub line_width: f32,
    pub dot_radius: f32,
}

impl Paper {
    pub fn from_constants(c: &InkConstants, flair: Flair) -> Self {
        Self {
            flair,
            spacing: c.paper_spacing,
            bleeds: true,
            centered: false,
            background: c.paper_background,
            line_color: c.paper_line_color,
            line_width: c.paper_line_width,
            dot_radius: c.paper_dot_radius,
        }
    }
}

/// Page : rectangle (pt), marges (haut, droite, bas, gauche) et papier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Page {
    pub rect: Rect,
    pub margins: [f32; 4],
    pub paper: Paper,
}

impl Page {
    /// Page US Letter par défaut (612 × 792 pt, marges 36 pt).
    pub fn letter(c: &InkConstants, flair: Flair) -> Self {
        Self {
            rect: Rect::new(0.0, 0.0, c.page_width, c.page_height),
            margins: [c.page_margin; 4],
            paper: Paper::from_constants(c, flair),
        }
    }
}
