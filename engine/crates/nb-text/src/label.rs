//! Étiquettes courtes (graduations, noms d'axes, coordonnées de points remarquables) mises en
//! page par parley avec les polices embarquées, puis converties en **contours** (polygones,
//! repère de page, y vers le bas) que `nb-render` tessellise. Sert aux graphes de fonctions
//! (`nb-plot`) : lettres, chiffres, signes et π.

use std::collections::HashMap;

use nb_model::values::Color;

use crate::display::{glyph_outline, DisplayItem, PathCmd};
use crate::fonts::{FontOptions, FontSystem};
use crate::layout::{Flow, Overlay, TextEngine};
use crate::snapshot::FieldSnapshot;

/// Étiquette convertie en contours.
#[derive(Clone, Debug, PartialEq)]
pub struct LabelOutline {
    /// Contours fermés (règle non nulle), origine = coin haut-gauche de la boîte de texte.
    pub contours: Vec<Vec<[f32; 2]>>,
    /// Largeur occupée.
    pub width: f32,
    /// Hauteur de ligne.
    pub height: f32,
    /// Ligne de base (depuis le haut).
    pub baseline: f32,
}

/// Façonneur d'étiquettes (polices embarquées seulement : rendu identique partout).
pub struct LabelShaper {
    engine: TextEngine,
    cache: HashMap<(String, u32), LabelOutline>,
    /// Génération des polices du cache (Web : polices enregistrées après coup).
    generation: u64,
}

impl Default for LabelShaper {
    fn default() -> Self {
        Self::new()
    }
}

fn flatten(cmds: &[PathCmd], dx: f32, dy: f32, out: &mut Vec<Vec<[f32; 2]>>) {
    let mut cur: Vec<[f32; 2]> = Vec::new();
    let mut last = [0.0f32, 0.0];
    let close = |cur: &mut Vec<[f32; 2]>, out: &mut Vec<Vec<[f32; 2]>>| {
        if cur.len() >= 3 {
            out.push(std::mem::take(cur));
        } else {
            cur.clear();
        }
    };
    for c in cmds {
        match *c {
            PathCmd::MoveTo(p) => {
                close(&mut cur, out);
                last = [p.x + dx, p.y + dy];
                cur.push(last);
            }
            PathCmd::LineTo(p) => {
                last = [p.x + dx, p.y + dy];
                cur.push(last);
            }
            PathCmd::QuadTo(a, b) => {
                let (a, b) = ([a.x + dx, a.y + dy], [b.x + dx, b.y + dy]);
                for i in 1..=6 {
                    let t = i as f32 / 6.0;
                    let u = 1.0 - t;
                    cur.push([u * u * last[0] + 2.0 * u * t * a[0] + t * t * b[0], u * u * last[1] + 2.0 * u * t * a[1] + t * t * b[1]]);
                }
                last = b;
            }
            PathCmd::CubicTo(a, b, e) => {
                let (a, b, e) = ([a.x + dx, a.y + dy], [b.x + dx, b.y + dy], [e.x + dx, e.y + dy]);
                for i in 1..=8 {
                    let t = i as f32 / 8.0;
                    let u = 1.0 - t;
                    let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    cur.push([w[0] * last[0] + w[1] * a[0] + w[2] * b[0] + w[3] * e[0], w[0] * last[1] + w[1] * a[1] + w[2] * b[1] + w[3] * e[1]]);
                }
                last = e;
            }
            PathCmd::Close => close(&mut cur, out),
        }
    }
    close(&mut cur, out);
}

impl LabelShaper {
    /// Façonneur neuf.
    pub fn new() -> Self {
        LabelShaper { engine: TextEngine::new(FontSystem::new(FontOptions::deterministic())), cache: HashMap::new(), generation: crate::fonts::fonts_generation() }
    }

    fn check_fonts(&mut self) {
        let g = crate::fonts::fonts_generation();
        if g != self.generation {
            self.cache.clear();
            self.generation = g;
        }
    }

    /// Suites de glyphes de `text` au corps `size` (pt), une ligne, origine = coin haut-gauche
    /// de la boîte (même mise en page que [`LabelShaper::outline`]) : pour écrire du **vrai
    /// texte** (export PDF).
    pub fn glyph_runs(&mut self, text: &str, size: f32) -> Vec<crate::display::GlyphRunItem> {
        self.check_fonts();
        self.engine.defaults.font_size = size;
        self.engine.defaults.color = Color { r: 0, g: 0, b: 0, a: 255 };
        let snap = FieldSnapshot::from_plain(text);
        let lay = self.engine.layout(&snap, &Flow::new(f32::INFINITY), &Overlay::default());
        lay.display.flattened().into_iter().filter_map(|i| match i {
            DisplayItem::Glyphs(g) if !g.glyphs.is_empty() => Some(g),
            _ => None,
        }).collect()
    }

    /// Contours de `text` au corps `size` (pt), une ligne.
    pub fn outline(&mut self, text: &str, size: f32) -> LabelOutline {
        self.check_fonts();
        let key = (text.to_owned(), size.to_bits());
        if let Some(l) = self.cache.get(&key) {
            return l.clone();
        }
        self.engine.defaults.font_size = size;
        self.engine.defaults.color = Color { r: 0, g: 0, b: 0, a: 255 };
        let snap = FieldSnapshot::from_plain(text);
        let lay = self.engine.layout(&snap, &Flow::new(f32::INFINITY), &Overlay::default());
        let mut contours = Vec::new();
        let mut baseline = size;
        for item in lay.display.flattened() {
            if let DisplayItem::Glyphs(g) = item {
                for gl in &g.glyphs {
                    baseline = gl.y;
                    if let Some(cmds) = glyph_outline(&g.font, &g.normalized_coords, gl.id, g.font_size) {
                        flatten(&cmds, gl.x, gl.y, &mut contours);
                    }
                }
            }
        }
        let width = lay.content_width;
        let out = LabelOutline { contours, width, height: lay.bottom.max(size), baseline };
        if self.cache.len() > 2048 {
            self.cache.clear();
        }
        self.cache.insert(key, out.clone());
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_digits_and_pi() {
        let mut s = LabelShaper::new();
        for t in ["x", "-3π/2", "(3, 9)", "temps"] {
            let l = s.outline(t, 9.0);
            assert!(!l.contours.is_empty(), "{t}");
            assert!(l.width > 2.0 && l.width < 9.0 * t.chars().count() as f32, "{t} {}", l.width);
            assert!(l.height >= 9.0);
            for c in &l.contours {
                for p in c {
                    assert!(p[0] > -1.0 && p[0] < l.width + 1.0 && p[1] > -2.0 && p[1] < l.height + 2.0, "{t} {p:?}");
                }
            }
        }
        let runs = s.glyph_runs("(3, 9)", 9.0);
        assert_eq!(runs.iter().map(|r| r.glyphs.len()).sum::<usize>(), 6);
        // π a son propre glyphe (pas la boîte « .notdef » vide).
        assert!(!s.outline("π", 9.0).contours.is_empty());
    }
}
