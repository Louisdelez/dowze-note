//! Sortie indépendante du moteur de rendu : suites de glyphes positionnés et décorations.
//!
//! `nb-render` dessine une [`DisplayList`] à travers le trait [`TextPainter`] (glyphes via un
//! atlas ou des contours tessellés avec lyon, rectangles, traits). [`glyph_outline`] fournit le
//! contour vectoriel d'un glyphe pour la tessellation ; [`crate::raster`] est l'implémentation
//! CPU de référence (images de test).

use std::sync::Arc;

use nb_model::values::{Color, Point, Rect, Size};
use parley::FontData;

use crate::fonts::FontKey;

/// Glyphe positionné (origine sur la ligne de base, en points).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionedGlyph {
    /// Identifiant du glyphe dans la police.
    pub id: u32,
    /// Abscisse de l'origine.
    pub x: f32,
    /// Ordonnée de la ligne de base.
    pub y: f32,
}

/// Suite de glyphes d'une même police, taille et couleur.
#[derive(Clone, Debug)]
pub struct GlyphRunItem {
    /// Police (octets + indice) ; partagée, peu coûteuse à cloner.
    pub font: FontData,
    /// Clé stable de la police (caches de glyphes).
    pub font_key: FontKey,
    /// Taille en points.
    pub font_size: f32,
    /// Coordonnées normalisées des axes variables (format F2Dot14).
    pub normalized_coords: Vec<i16>,
    /// Graisse synthétique (police sans gras).
    pub embolden: bool,
    /// Inclinaison synthétique en degrés (police sans italique).
    pub skew: Option<f32>,
    /// Couleur.
    pub color: Color,
    /// Glyphes.
    pub glyphs: Vec<PositionedGlyph>,
}

impl PartialEq for GlyphRunItem {
    fn eq(&self, o: &Self) -> bool {
        self.font_key == o.font_key
            && self.font_size == o.font_size
            && self.normalized_coords == o.normalized_coords
            && self.embolden == o.embolden
            && self.skew == o.skew
            && self.color == o.color
            && self.glyphs == o.glyphs
    }
}

/// Commande de chemin vectoriel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathCmd {
    /// Déplacement.
    MoveTo(Point),
    /// Segment.
    LineTo(Point),
    /// Courbe quadratique.
    QuadTo(Point, Point),
    /// Courbe cubique.
    CubicTo(Point, Point, Point),
    /// Fermeture.
    Close,
}

/// Élément de la liste d'affichage, dans l'ordre de peinture.
#[derive(Clone, Debug, PartialEq)]
pub enum DisplayItem {
    /// Rectangle plein (surlignage, fond de code, barre de citation, cellule d'en-tête).
    FillRect {
        /// Rectangle.
        rect: Rect,
        /// Couleur.
        color: Color,
        /// Rayon des coins.
        radius: f32,
    },
    /// Contour de rectangle (case à cocher, bordures de tableau).
    StrokeRect {
        /// Rectangle.
        rect: Rect,
        /// Couleur.
        color: Color,
        /// Épaisseur.
        width: f32,
        /// Rayon des coins.
        radius: f32,
    },
    /// Segment (souligné, barré, grille de tableau).
    Line {
        /// Départ.
        from: Point,
        /// Arrivée.
        to: Point,
        /// Couleur.
        color: Color,
        /// Épaisseur.
        width: f32,
    },
    /// Trait ondulé (faute d'orthographe).
    Squiggle {
        /// Départ (sur la ligne).
        from: Point,
        /// Longueur.
        length: f32,
        /// Couleur.
        color: Color,
    },
    /// Disque (puce).
    Circle {
        /// Centre.
        center: Point,
        /// Rayon.
        radius: f32,
        /// Couleur.
        color: Color,
        /// Contour seul (épaisseur) ou plein (`None`).
        stroke: Option<f32>,
    },
    /// Chemin plein ou tracé (coche, formule).
    Path {
        /// Commandes.
        cmds: Vec<PathCmd>,
        /// Couleur.
        color: Color,
        /// Épaisseur de trait (`None` = remplissage non nul).
        stroke: Option<f32>,
    },
    /// Glyphes.
    Glyphs(GlyphRunItem),
    /// Sous-liste partagée (une ligne de texte en cache), décalée de `(dx, dy)`. Un moteur de
    /// rendu peut garder en cache la géométrie d'un groupe par son pointeur.
    Group {
        /// Éléments (coordonnées du groupe).
        items: Arc<Vec<DisplayItem>>,
        /// Décalage horizontal.
        dx: f32,
        /// Décalage vertical.
        dy: f32,
    },
}

/// Liste d'affichage d'un champ, d'un tableau ou d'une formule.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisplayList {
    /// Éléments, dans l'ordre de peinture.
    pub items: Vec<DisplayItem>,
}

impl DisplayList {
    /// Liste vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Ajoute un élément.
    pub fn push(&mut self, item: DisplayItem) {
        self.items.push(item);
    }

    /// Ajoute les éléments d'une autre liste décalés de `(dx, dy)`.
    pub fn extend_translated(&mut self, other: &DisplayList, dx: f32, dy: f32) {
        self.items.extend(other.items.iter().map(|i| translate_item(i, dx, dy)));
    }

    /// Nombre de glyphes.
    pub fn glyph_count(&self) -> usize {
        fn count(items: &[DisplayItem]) -> usize {
            items
                .iter()
                .map(|i| match i {
                    DisplayItem::Glyphs(g) => g.glyphs.len(),
                    DisplayItem::Group { items, .. } => count(items),
                    _ => 0,
                })
                .sum()
        }
        count(&self.items)
    }

    /// Éléments à plat (groupes développés et décalés).
    pub fn flattened(&self) -> Vec<DisplayItem> {
        fn flat(items: &[DisplayItem], dx: f32, dy: f32, out: &mut Vec<DisplayItem>) {
            for i in items {
                match i {
                    DisplayItem::Group { items, dx: gx, dy: gy } => flat(items, dx + gx, dy + gy, out),
                    other => out.push(if dx == 0.0 && dy == 0.0 { other.clone() } else { translate_item(other, dx, dy) }),
                }
            }
        }
        let mut out = Vec::new();
        flat(&self.items, 0.0, 0.0, &mut out);
        out
    }

    /// Boîte englobante approximative (glyphes comptés comme des carrés de la taille de police).
    pub fn bounds(&self) -> Option<Rect> {
        let mut b: Option<(f32, f32, f32, f32)> = None;
        let mut add = |x0: f32, y0: f32, x1: f32, y1: f32| {
            b = Some(match b {
                None => (x0, y0, x1, y1),
                Some((a, c, d, e)) => (a.min(x0), c.min(y0), d.max(x1), e.max(y1)),
            });
        };
        for i in &self.flattened() {
            match i {
                DisplayItem::Group { .. } => {}
                DisplayItem::FillRect { rect, .. } | DisplayItem::StrokeRect { rect, .. } => {
                    add(rect.origin.x, rect.origin.y, rect.origin.x + rect.size.width, rect.origin.y + rect.size.height)
                }
                DisplayItem::Line { from, to, .. } => add(from.x.min(to.x), from.y.min(to.y), from.x.max(to.x), from.y.max(to.y)),
                DisplayItem::Squiggle { from, length, .. } => add(from.x, from.y - 2.0, from.x + length, from.y + 2.0),
                DisplayItem::Circle { center, radius, .. } => {
                    add(center.x - radius, center.y - radius, center.x + radius, center.y + radius)
                }
                DisplayItem::Path { cmds, .. } => {
                    for c in cmds {
                        let p = match c {
                            PathCmd::MoveTo(p) | PathCmd::LineTo(p) | PathCmd::QuadTo(_, p) | PathCmd::CubicTo(_, _, p) => *p,
                            PathCmd::Close => continue,
                        };
                        add(p.x, p.y, p.x, p.y);
                    }
                }
                DisplayItem::Glyphs(g) => {
                    for gl in &g.glyphs {
                        add(gl.x, gl.y - g.font_size, gl.x + g.font_size * 0.6, gl.y + g.font_size * 0.25);
                    }
                }
            }
        }
        b.map(|(x0, y0, x1, y1)| Rect { origin: Point::new(x0, y0), size: Size::new(x1 - x0, y1 - y0) })
    }

    /// Peint la liste à travers un [`TextPainter`].
    pub fn paint(&self, painter: &mut dyn TextPainter) {
        for i in &self.items {
            match i {
                DisplayItem::Group { items, dx, dy } => painter.group(items, *dx, *dy),
                other => painter.item(other),
            }
        }
    }
}

/// Point d'accroche pour un moteur de rendu (nb-render) : reçoit chaque élément dans l'ordre.
pub trait TextPainter {
    /// Dessine un élément (jamais un groupe : voir [`TextPainter::group`]).
    fn item(&mut self, item: &DisplayItem);

    /// Dessine un groupe partagé décalé. Par défaut, développe le groupe ; un moteur GPU peut
    /// le surcharger pour garder la géométrie du groupe en cache (clé : `Arc::as_ptr`).
    fn group(&mut self, items: &Arc<Vec<DisplayItem>>, dx: f32, dy: f32) {
        for i in items.iter() {
            match i {
                DisplayItem::Group { items, dx: gx, dy: gy } => self.group(items, dx + gx, dy + gy),
                other => self.item(&translate_item(other, dx, dy)),
            }
        }
    }
}

pub(crate) fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { origin: Point::new(x, y), size: Size::new(w, h) }
}

pub(crate) fn translate_item(i: &DisplayItem, dx: f32, dy: f32) -> DisplayItem {
    let tp = |p: Point| Point::new(p.x + dx, p.y + dy);
    let tr = |r: Rect| Rect { origin: tp(r.origin), size: r.size };
    match i.clone() {
        DisplayItem::FillRect { rect, color, radius } => DisplayItem::FillRect { rect: tr(rect), color, radius },
        DisplayItem::StrokeRect { rect, color, width, radius } => DisplayItem::StrokeRect { rect: tr(rect), color, width, radius },
        DisplayItem::Line { from, to, color, width } => DisplayItem::Line { from: tp(from), to: tp(to), color, width },
        DisplayItem::Squiggle { from, length, color } => DisplayItem::Squiggle { from: tp(from), length, color },
        DisplayItem::Circle { center, radius, color, stroke } => DisplayItem::Circle { center: tp(center), radius, color, stroke },
        DisplayItem::Path { cmds, color, stroke } => DisplayItem::Path {
            cmds: cmds
                .into_iter()
                .map(|c| match c {
                    PathCmd::MoveTo(p) => PathCmd::MoveTo(tp(p)),
                    PathCmd::LineTo(p) => PathCmd::LineTo(tp(p)),
                    PathCmd::QuadTo(a, p) => PathCmd::QuadTo(tp(a), tp(p)),
                    PathCmd::CubicTo(a, b, p) => PathCmd::CubicTo(tp(a), tp(b), tp(p)),
                    PathCmd::Close => PathCmd::Close,
                })
                .collect(),
            color,
            stroke,
        },
        DisplayItem::Glyphs(mut g) => {
            for gl in &mut g.glyphs {
                gl.x += dx;
                gl.y += dy;
            }
            DisplayItem::Glyphs(g)
        }
        DisplayItem::Group { items, dx: gx, dy: gy } => DisplayItem::Group { items, dx: gx + dx, dy: gy + dy },
    }
}

/// Contour vectoriel d'un glyphe à la taille donnée, origine sur la ligne de base, axe y vers
/// le bas (coordonnées de page). Sert à tessellater le texte côté GPU.
pub fn glyph_outline(font: &FontData, coords: &[i16], glyph: u32, size: f32) -> Option<Vec<PathCmd>> {
    use swash::scale::ScaleContext;
    use swash::zeno::{Command, PathData};
    let f = swash::FontRef::from_index(font.data.data(), font.index as usize)?;
    let mut cx = ScaleContext::new();
    let mut scaler = cx.builder(f).size(size).normalized_coords(coords.iter()).hint(false).build();
    let outline = scaler.scale_outline(u16::try_from(glyph).ok()?)?;
    let p = |v: swash::zeno::Vector| Point::new(v.x, -v.y);
    let mut out = Vec::new();
    for c in outline.path().commands() {
        out.push(match c {
            Command::MoveTo(a) => PathCmd::MoveTo(p(a)),
            Command::LineTo(a) => PathCmd::LineTo(p(a)),
            Command::QuadTo(a, b) => PathCmd::QuadTo(p(a), p(b)),
            Command::CurveTo(a, b, c) => PathCmd::CubicTo(p(a), p(b), p(c)),
            Command::Close => PathCmd::Close,
        });
    }
    Some(out)
}
