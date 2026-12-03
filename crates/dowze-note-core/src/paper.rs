//! Papiers : formats, couleurs et motifs (blanc, ligné, quadrillé, pointillé,
//! Cornell, portée musicale, isométrique…). Rendu en SVG ou en primitives PDF.

use crate::color::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperStyle {
    Blank,
    /// Lignes horizontales (ligné « collège »).
    Lined,
    /// Lignes larges.
    WideLined,
    Grid,
    SmallGrid,
    Dotted,
    /// Méthode Cornell : marge gauche + zone de synthèse en bas.
    Cornell,
    /// Portées musicales.
    Music,
    Isometric,
    /// Ligné avec marge rouge (cahier).
    LinedMargin,
}

impl PaperStyle {
    pub const ALL: &'static [PaperStyle] = &[
        PaperStyle::Blank,
        PaperStyle::Lined,
        PaperStyle::WideLined,
        PaperStyle::LinedMargin,
        PaperStyle::Grid,
        PaperStyle::SmallGrid,
        PaperStyle::Dotted,
        PaperStyle::Cornell,
        PaperStyle::Music,
        PaperStyle::Isometric,
    ];
    pub fn label(self) -> &'static str {
        match self {
            PaperStyle::Blank => "Uni",
            PaperStyle::Lined => "Ligné",
            PaperStyle::WideLined => "Ligné large",
            PaperStyle::LinedMargin => "Ligné + marge",
            PaperStyle::Grid => "Quadrillé",
            PaperStyle::SmallGrid => "Petits carreaux",
            PaperStyle::Dotted => "Pointillé",
            PaperStyle::Cornell => "Cornell",
            PaperStyle::Music => "Portées",
            PaperStyle::Isometric => "Isométrique",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperSize {
    Letter,
    A4,
    A5,
    Legal,
    /// Format écran 4:3 (paysage), pratique pour les présentations.
    Slide,
    /// Hauteur variable : la page s'allonge quand on écrit en bas.
    Infinite,
}

impl PaperSize {
    pub const ALL: &'static [PaperSize] =
        &[PaperSize::Letter, PaperSize::A4, PaperSize::A5, PaperSize::Legal, PaperSize::Slide, PaperSize::Infinite];

    /// Dimensions en points (1/72 pouce).
    pub fn dimensions(self) -> (f32, f32) {
        match self {
            PaperSize::Letter => (612.0, 792.0),
            PaperSize::A4 => (595.28, 841.89),
            PaperSize::A5 => (419.53, 595.28),
            PaperSize::Legal => (612.0, 1008.0),
            PaperSize::Slide => (1024.0, 768.0),
            PaperSize::Infinite => (612.0, 792.0),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            PaperSize::Letter => "Lettre US",
            PaperSize::A4 => "A4",
            PaperSize::A5 => "A5",
            PaperSize::Legal => "Légal US",
            PaperSize::Slide => "Diapositive 4:3",
            PaperSize::Infinite => "Défilement continu",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaperColor {
    White,
    Ivory,
    Yellow,
    Blue,
    Green,
    Pink,
    Gray,
    Dark,
}

impl PaperColor {
    pub const ALL: &'static [PaperColor] = &[
        PaperColor::White,
        PaperColor::Ivory,
        PaperColor::Yellow,
        PaperColor::Blue,
        PaperColor::Green,
        PaperColor::Pink,
        PaperColor::Gray,
        PaperColor::Dark,
    ];
    pub fn fill(self) -> Color {
        match self {
            PaperColor::White => Color::rgb(0xff, 0xff, 0xff),
            PaperColor::Ivory => Color::rgb(0xfb, 0xf7, 0xec),
            PaperColor::Yellow => Color::rgb(0xff, 0xf6, 0xc4),
            PaperColor::Blue => Color::rgb(0xe8, 0xf1, 0xfc),
            PaperColor::Green => Color::rgb(0xe8, 0xf6, 0xe9),
            PaperColor::Pink => Color::rgb(0xfc, 0xea, 0xf0),
            PaperColor::Gray => Color::rgb(0xee, 0xee, 0xef),
            PaperColor::Dark => Color::rgb(0x23, 0x24, 0x28),
        }
    }
    pub fn line(self) -> Color {
        match self {
            PaperColor::Dark => Color::rgb(0x45, 0x48, 0x50),
            _ => Color::rgb(0xb9, 0xcd, 0xe5),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            PaperColor::White => "Blanc",
            PaperColor::Ivory => "Ivoire",
            PaperColor::Yellow => "Jaune",
            PaperColor::Blue => "Bleu",
            PaperColor::Green => "Vert",
            PaperColor::Pink => "Rose",
            PaperColor::Gray => "Gris",
            PaperColor::Dark => "Sombre",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Paper {
    pub style: PaperStyle,
    pub size: PaperSize,
    pub color: PaperColor,
    /// Paysage (inverse largeur/hauteur).
    #[serde(default)]
    pub landscape: bool,
    /// Espacement du motif en points ; 0 = valeur par défaut du style.
    #[serde(default)]
    pub spacing: f32,
}

impl Default for Paper {
    fn default() -> Self {
        Self { style: PaperStyle::Lined, size: PaperSize::Letter, color: PaperColor::White, landscape: false, spacing: 0.0 }
    }
}

/// Primitive de motif, commune au rendu SVG et PDF.
#[derive(Debug, Clone, PartialEq)]
pub enum PatternPrim {
    Line { x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: Color },
    Dot { x: f32, y: f32, r: f32, color: Color },
}

impl Paper {
    pub fn dimensions(&self) -> (f32, f32) {
        let (w, h) = self.size.dimensions();
        if self.landscape {
            (h, w)
        } else {
            (w, h)
        }
    }

    pub fn effective_spacing(&self) -> f32 {
        if self.spacing > 0.0 {
            return self.spacing;
        }
        match self.style {
            PaperStyle::Lined | PaperStyle::LinedMargin | PaperStyle::Cornell => 22.0,
            PaperStyle::WideLined => 30.0,
            PaperStyle::Grid => 20.0,
            PaperStyle::SmallGrid => 14.17, // 5 mm
            PaperStyle::Dotted => 18.0,
            PaperStyle::Music => 6.0,
            PaperStyle::Isometric => 24.0,
            PaperStyle::Blank => 0.0,
        }
    }

    /// Calcule les primitives du motif pour une page de hauteur `height`
    /// (la hauteur peut dépasser le format pour les pages infinies).
    pub fn pattern(&self, width: f32, height: f32) -> Vec<PatternPrim> {
        let s = self.effective_spacing();
        let lc = self.color.line();
        let mut out = Vec::new();
        let top = 72.0;
        match self.style {
            PaperStyle::Blank => {}
            PaperStyle::Lined | PaperStyle::WideLined | PaperStyle::LinedMargin => {
                let mut y = top;
                while y < height - 18.0 {
                    out.push(PatternPrim::Line { x1: 0.0, y1: y, x2: width, y2: y, width: 0.6, color: lc });
                    y += s;
                }
                if self.style == PaperStyle::LinedMargin {
                    let red = Color::rgb(0xe8, 0x8a, 0x8a);
                    out.push(PatternPrim::Line { x1: 72.0, y1: 0.0, x2: 72.0, y2: height, width: 0.8, color: red });
                }
            }
            PaperStyle::Cornell => {
                let cue_x = width * 0.28;
                let summary_y = height - (height * 0.2).max(120.0);
                let mut y = top;
                while y < summary_y {
                    out.push(PatternPrim::Line { x1: 0.0, y1: y, x2: width, y2: y, width: 0.6, color: lc });
                    y += s;
                }
                let strong = Color::rgb(0x8f, 0xa9, 0xc9);
                out.push(PatternPrim::Line { x1: cue_x, y1: top - s, x2: cue_x, y2: summary_y, width: 1.0, color: strong });
                out.push(PatternPrim::Line { x1: 0.0, y1: summary_y, x2: width, y2: summary_y, width: 1.2, color: strong });
                out.push(PatternPrim::Line { x1: 0.0, y1: top - s, x2: width, y2: top - s, width: 1.2, color: strong });
            }
            PaperStyle::Grid | PaperStyle::SmallGrid => {
                let mut x = s;
                while x < width {
                    out.push(PatternPrim::Line { x1: x, y1: 0.0, x2: x, y2: height, width: 0.4, color: lc });
                    x += s;
                }
                let mut y = s;
                while y < height {
                    out.push(PatternPrim::Line { x1: 0.0, y1: y, x2: width, y2: y, width: 0.4, color: lc });
                    y += s;
                }
            }
            PaperStyle::Dotted => {
                let mut y = s;
                while y < height {
                    let mut x = s;
                    while x < width {
                        out.push(PatternPrim::Dot { x, y, r: 0.9, color: lc });
                        x += s;
                    }
                    y += s;
                }
            }
            PaperStyle::Music => {
                let staff_gap = s * 7.0;
                let mut y = top;
                while y + 4.0 * s < height - 36.0 {
                    for k in 0..5 {
                        let yy = y + k as f32 * s;
                        out.push(PatternPrim::Line { x1: 36.0, y1: yy, x2: width - 36.0, y2: yy, width: 0.6, color: lc });
                    }
                    y += 4.0 * s + staff_gap;
                }
            }
            PaperStyle::Isometric => {
                let h = s * 0.866;
                let mut row = 0;
                let mut y = h;
                while y < height {
                    let off = if row % 2 == 0 { 0.0 } else { s / 2.0 };
                    let mut x = off;
                    while x < width {
                        out.push(PatternPrim::Dot { x, y, r: 0.9, color: lc });
                        x += s;
                    }
                    y += h;
                    row += 1;
                }
            }
        }
        out
    }

    /// Fragment SVG (sans balise racine) du fond de page.
    pub fn svg_background(&self, width: f32, height: f32) -> String {
        let mut s = format!(
            r#"<rect x="0" y="0" width="{width}" height="{height}" fill="{}"/>"#,
            self.color.fill().to_hex()
        );
        for p in self.pattern(width, height) {
            match p {
                PatternPrim::Line { x1, y1, x2, y2, width, color } => s.push_str(&format!(
                    r#"<line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke="{}" stroke-width="{width}"/>"#,
                    color.to_hex()
                )),
                PatternPrim::Dot { x, y, r, color } => {
                    s.push_str(&format!(r#"<circle cx="{x:.2}" cy="{y:.2}" r="{r}" fill="{}"/>"#, color.to_hex()))
                }
            }
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a4_landscape() {
        let p = Paper { size: PaperSize::A4, landscape: true, ..Default::default() };
        assert!(p.dimensions().0 > p.dimensions().1);
    }
    #[test]
    fn every_style_renders() {
        for st in PaperStyle::ALL {
            let p = Paper { style: *st, ..Default::default() };
            let (w, h) = p.dimensions();
            let svg = p.svg_background(w, h);
            assert!(svg.starts_with("<rect"));
        }
    }
}
