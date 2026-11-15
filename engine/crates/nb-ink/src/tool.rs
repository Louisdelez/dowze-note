//! Outils, styles et pinceaux.

use crate::color::Rgba8;
use crate::constants::InkConstants;

/// Outil (valeurs alignées sur l'enum `Tool` du modèle, REA §3.2) `[O]`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tool {
    Pen = 0,
    Pencil = 1,
    Highlighter = 2,
    Tape = 3,
    WholeEraser = 4,
    PartialEraser = 5,
    Selection = 6,
    Laser = 7,
}

/// Style de trait (enum `Style` du modèle) `[O]`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StrokeStyle {
    VariableWidth = 0,
    FixedWidth = 1,
    Dash = 2,
    Dots = 3,
}

/// Modèle de plume effectivement utilisé pour la largeur, l'opacité et le contour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PenKind {
    /// Stylo-plume : largeur variable (pression + vitesse), effilements.
    Fountain,
    /// Stylo à bille : largeur fixe.
    Ballpoint,
    /// Crayon : pression → opacité, inclinaison → largeur, grain.
    Pencil,
    /// Plume calligraphique : pointe elliptique orientée.
    Calligraphy,
    /// Surligneur : translucide, sous l'encre.
    Highlighter,
    /// Ruban d'étude : opaque, masque le contenu.
    Tape,
    /// Laser : traînée éphémère.
    Laser,
}

/// Couche de rendu d'un trait.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Layer {
    /// Surligneur : sous toute l'encre.
    Highlight = 0,
    Ink = 1,
    /// Ruban d'étude : au-dessus de l'encre.
    Tape = 2,
}

/// Plume calligraphique : `NibAngle`, `NibFlatness` du modèle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nib {
    /// Angle de la plume en radians (0 = plat).
    pub angle: f32,
    /// Aplatissement 0 (rond) … 1 (lame).
    pub flatness: f32,
    /// Suivre le roulis du stylet au début du trait (Apple Pencil Pro), sauf si verrouillé.
    pub follow_roll: bool,
}

impl Nib {
    /// Hypothèse d'encodage du modèle : `NibAngle` en degrés, `NibFlatness` en pourcents.
    pub fn from_model(angle_i16: i16, flatness_i16: i16) -> Self {
        Self { angle: (angle_i16 as f32).to_radians(), flatness: flatness_i16 as f32 / 100.0, follow_roll: true }
    }
    pub fn to_model(&self) -> (i16, i16) {
        (self.angle.to_degrees().round() as i16, (self.flatness * 100.0).round() as i16)
    }
}

/// Pinceau : tout ce qui détermine l'aspect d'un trait.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Brush {
    pub tool: Tool,
    pub style: StrokeStyle,
    /// Couleur (alpha = opacité du trait ; 0,42 pour le surligneur).
    pub color: Rgba8,
    /// Largeur nominale (pt), champ `Width` de `CreateInk`.
    pub width: f32,
    /// Plume calligraphique (`Some` ⇒ calligraphie).
    pub nib: Option<Nib>,
    /// Graine du grain du crayon (`backingPencilSeed`).
    pub seed: u32,
    /// Période / phase des tirets et points (`backingDashPeriod`, `backingDashPhase`), 0 = auto.
    pub dash_period: f32,
    pub dash_phase: f32,
    /// Stabilisation 0..1.
    pub stabilization: f32,
    /// Redresser le trait en ligne droite après un maintien.
    pub straighten_on_hold: bool,
    /// Ruban d'étude : motif (`TapePattern`, 0–8) et état révélé (affichage seulement).
    pub tape_pattern: u8,
    pub tape_revealed: bool,
}

impl Brush {
    fn base(tool: Tool, style: StrokeStyle, color: Rgba8, width: f32, c: &InkConstants) -> Self {
        Self {
            tool,
            style,
            color,
            width,
            nib: None,
            seed: 0,
            dash_period: 0.0,
            dash_phase: 0.0,
            stabilization: c.stabilization,
            straighten_on_hold: false,
            tape_pattern: 1,
            tape_revealed: false,
        }
    }
    /// Stylo-plume (largeur variable).
    pub fn fountain(c: &InkConstants) -> Self {
        Self::base(Tool::Pen, StrokeStyle::VariableWidth, c.pen_color, c.pen_width, c)
    }
    /// Stylo à bille (largeur fixe) — défaut Desktop.
    pub fn ballpoint(c: &InkConstants) -> Self {
        Self::base(Tool::Pen, StrokeStyle::FixedWidth, c.pen_color, c.pen_width, c)
    }
    pub fn dashed(c: &InkConstants) -> Self {
        Self::base(Tool::Pen, StrokeStyle::Dash, c.pen_color, c.pen_width, c)
    }
    pub fn dotted(c: &InkConstants) -> Self {
        Self::base(Tool::Pen, StrokeStyle::Dots, c.pen_color, c.pen_width, c)
    }
    pub fn pencil(c: &InkConstants, seed: u32) -> Self {
        Self { seed, ..Self::base(Tool::Pencil, StrokeStyle::VariableWidth, Rgba8::rgb(0x30, 0x30, 0x34), c.pencil_width, c) }
    }
    pub fn calligraphy(c: &InkConstants) -> Self {
        Self {
            nib: Some(Nib {
                angle: c.calligraphy_nib_angle_deg.to_radians(),
                flatness: c.calligraphy_flatness,
                follow_roll: true,
            }),
            ..Self::base(Tool::Pen, StrokeStyle::VariableWidth, c.pen_color, c.calligraphy_width, c)
        }
    }
    pub fn highlighter(c: &InkConstants) -> Self {
        Self {
            straighten_on_hold: true,
            ..Self::base(
                Tool::Highlighter,
                StrokeStyle::FixedWidth,
                c.highlighter_color.with_alpha_f(c.highlighter_alpha),
                c.highlighter_width,
                c,
            )
        }
    }
    pub fn tape(c: &InkConstants) -> Self {
        Self::base(Tool::Tape, StrokeStyle::FixedWidth, c.tape_color, c.tape_width, c)
    }
    pub fn laser(c: &InkConstants) -> Self {
        Self { stabilization: 0.2, ..Self::base(Tool::Laser, StrokeStyle::FixedWidth, c.laser_color, c.laser_width, c) }
    }

    /// Modèle de plume résolu à partir de (outil, style, plume).
    pub fn kind(&self) -> PenKind {
        match self.tool {
            Tool::Pencil => PenKind::Pencil,
            Tool::Highlighter => PenKind::Highlighter,
            Tool::Tape => PenKind::Tape,
            Tool::Laser => PenKind::Laser,
            _ if self.nib.is_some() => PenKind::Calligraphy,
            _ => match self.style {
                StrokeStyle::VariableWidth => PenKind::Fountain,
                _ => PenKind::Ballpoint,
            },
        }
    }

    pub fn layer(&self) -> Layer {
        match self.tool {
            Tool::Highlighter => Layer::Highlight,
            Tool::Tape => Layer::Tape,
            _ => Layer::Ink,
        }
    }

    /// Motif (plein, vide) en pt des tirets / points : 2w/1w et 0,001w/2w [O].
    pub fn dash_pattern(&self, c: &InkConstants) -> (f32, f32) {
        let w = self.width;
        match self.style {
            StrokeStyle::Dots => (c.dots_on_factor * w, c.dots_off_factor * w),
            _ => (c.dash_on_factor * w, c.dash_off_factor * w),
        }
    }

    /// Période effective des tirets / points (`backingDashPeriod` si présent).
    pub fn effective_dash_period(&self, c: &InkConstants) -> f32 {
        if self.dash_period > 0.0 {
            return self.dash_period;
        }
        let (on, off) = self.dash_pattern(c);
        on + off
    }
}
