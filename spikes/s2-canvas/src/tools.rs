//! Outils du spike, choisis au clavier (1–9, E, ⇧E).

use nb_ink::{Brush, InkConstants, StrokeStyle, Tool};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolSlot {
    Fountain,
    Ballpoint,
    Pencil,
    Calligraphy,
    Highlighter,
    Dash,
    Dots,
    Tape,
    Laser,
    EraserPartial,
    EraserWhole,
    /// Sélection au lasso (déplacement de la sélection).
    Lasso,
}

impl ToolSlot {
    pub const DIGITS: [ToolSlot; 9] = [
        ToolSlot::Fountain,
        ToolSlot::Ballpoint,
        ToolSlot::Pencil,
        ToolSlot::Calligraphy,
        ToolSlot::Highlighter,
        ToolSlot::Dash,
        ToolSlot::Dots,
        ToolSlot::Tape,
        ToolSlot::Laser,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ToolSlot::Fountain => "stylo-plume",
            ToolSlot::Ballpoint => "bille",
            ToolSlot::Pencil => "crayon",
            ToolSlot::Calligraphy => "calligraphie",
            ToolSlot::Highlighter => "surligneur",
            ToolSlot::Dash => "tirets",
            ToolSlot::Dots => "pointillés",
            ToolSlot::Tape => "ruban",
            ToolSlot::Laser => "laser",
            ToolSlot::EraserPartial => "gomme partielle",
            ToolSlot::EraserWhole => "gomme trait entier",
            ToolSlot::Lasso => "lasso",
        }
    }

    pub fn is_eraser(self) -> bool {
        matches!(self, ToolSlot::EraserPartial | ToolSlot::EraserWhole)
    }

    /// Pinceau par défaut de l'outil.
    pub fn brush(self, c: &InkConstants, seed: u32) -> Brush {
        match self {
            ToolSlot::Fountain => Brush::fountain(c),
            ToolSlot::Ballpoint => Brush::ballpoint(c),
            ToolSlot::Pencil => Brush::pencil(c, seed),
            ToolSlot::Calligraphy => Brush::calligraphy(c),
            ToolSlot::Highlighter => Brush::highlighter(c),
            ToolSlot::Dash => Brush::dashed(c),
            ToolSlot::Dots => Brush::dotted(c),
            ToolSlot::Tape => Brush::tape(c),
            ToolSlot::Laser => Brush::laser(c),
            ToolSlot::Lasso => Brush::ballpoint(c),
            ToolSlot::EraserPartial | ToolSlot::EraserWhole => {
                let mut b = Brush::ballpoint(c);
                b.tool = if self == ToolSlot::EraserPartial { Tool::PartialEraser } else { Tool::WholeEraser };
                b.style = StrokeStyle::FixedWidth;
                b.width = c.eraser_width;
                b
            }
        }
    }
}
