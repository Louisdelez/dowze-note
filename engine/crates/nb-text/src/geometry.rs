//! Géométrie d'un champ mis en page : toucher → position, rectangle du curseur, rectangles de
//! sélection, déplacements visuels (gauche/droite en bidi, haut/bas avec colonne visée).

use std::ops::Range;

use nb_model::values::{Point, Rect};
use parley::{Cursor, Selection};

pub use parley::Affinity;

use crate::display::rect;
use crate::layout::{FieldLayout, LinePlacement, MarkerKind, ParaLayout};

/// Position du curseur : rang dans le champ et affinité (en fin de ligne coupée, `Upstream`
/// place le curseur au bout de la ligne précédente).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct CaretPos {
    /// Rang.
    pub pos: usize,
    /// Affinité.
    pub affinity: Affinity,
}

impl CaretPos {
    /// Position avec affinité aval.
    pub fn new(pos: usize) -> Self {
        CaretPos { pos, affinity: Affinity::Downstream }
    }
}

fn cursor_in(p: &ParaLayout, pos: usize, affinity: Affinity) -> Cursor {
    let rel = pos.saturating_sub(p.start).min(p.char_len);
    Cursor::from_byte_index(&p.shaped.layout, p.shaped.byte_of_char(rel), affinity)
}

/// Indice de la ligne parley qui contient l'ordonnée `y` (coordonnées parley).
fn parley_line_at(p: &ParaLayout, y: f64) -> usize {
    let mut best = 0;
    for (i, l) in p.shaped.layout.lines().enumerate() {
        let m = l.metrics();
        if y >= m.block_min_coord as f64 - 0.01 {
            best = i;
        }
    }
    best
}

fn line_mid_parley(p: &ParaLayout, line: usize) -> f32 {
    p.shaped.layout.get(line).map_or(0.0, |l| {
        let m = l.metrics();
        (m.block_min_coord + m.block_max_coord) / 2.0
    })
}

impl FieldLayout {
    /// Paragraphe (indice) le plus proche de l'ordonnée `y`.
    pub fn para_at_y(&self, y: f32) -> usize {
        let i = self.paragraphs.partition_point(|p| p.top <= y);
        if i == 0 {
            return 0;
        }
        let a = i - 1;
        if y <= self.paragraphs[a].bottom || i >= self.paragraphs.len() {
            return a;
        }
        // Entre deux paragraphes : le plus proche.
        if y - self.paragraphs[a].bottom <= self.paragraphs[i].top - y {
            a
        } else {
            i
        }
    }

    /// Indice du paragraphe qui contient le rang `pos`.
    pub fn para_index(&self, pos: usize) -> usize {
        self.paragraphs.partition_point(|p| p.start <= pos).saturating_sub(1)
    }

    /// Position du texte sous un point.
    pub fn hit(&self, pt: Point) -> CaretPos {
        let Some(p) = self.paragraphs.get(self.para_at_y(pt.y)) else { return CaretPos::default() };
        let mut line = 0;
        let mut best = f32::INFINITY;
        for (i, l) in p.lines.iter().enumerate() {
            let d = if pt.y < l.top {
                l.top - pt.y
            } else if pt.y > l.bottom {
                pt.y - l.bottom
            } else {
                0.0
            };
            if d < best {
                best = d;
                line = i;
            }
        }
        self.hit_in_line(self.para_index(p.start), line, pt.x)
    }

    fn hit_in_line(&self, para: usize, line: usize, x: f32) -> CaretPos {
        let p = &self.paragraphs[para];
        let y = line_mid_parley(p, line);
        let c = Cursor::from_point(&p.shaped.layout, x, y);
        let rel = p.shaped.char_of_byte(c.index());
        CaretPos { pos: p.start + rel.min(p.char_len), affinity: c.affinity() }
    }

    /// Ligne (paragraphe, ligne) du curseur.
    pub fn line_of(&self, caret: CaretPos) -> (usize, usize) {
        let pi = self.para_index(caret.pos);
        let p = &self.paragraphs[pi];
        let g = cursor_in(p, caret.pos, caret.affinity).geometry(&p.shaped.layout, 1.0);
        (pi, parley_line_at(p, (g.y0 + g.y1) / 2.0))
    }

    /// Rectangle du curseur (largeur `width`).
    pub fn caret_rect(&self, caret: CaretPos, width: f32) -> Rect {
        let (pi, li) = self.line_of(caret);
        let p = &self.paragraphs[pi];
        let g = cursor_in(p, caret.pos, caret.affinity).geometry(&p.shaped.layout, width);
        let l = p.lines.get(li).copied().unwrap_or(LinePlacement {
            top: p.top,
            bottom: p.bottom,
            baseline: p.bottom,
            dy: 0.0,
            ascent: 0.0,
            descent: 0.0,
            chars: (p.start, p.start),
        });
        let (asc, desc) = if l.ascent + l.descent > 0.0 { (l.ascent, l.descent) } else { (l.baseline - l.top, l.bottom - l.baseline) };
        rect(g.x0 as f32, l.baseline - asc, width, asc + desc)
    }

    /// Rectangles de sélection d'une plage, un par segment de ligne (hauteur de ligne entière).
    pub fn selection_rects(&self, range: Range<usize>) -> Vec<Rect> {
        range_line_rects(self, range, true).into_iter().map(|(r, _)| r).collect()
    }

    /// Plage visuelle (rangs) de la ligne du curseur, saut de ligne exclu.
    pub fn line_range(&self, caret: CaretPos) -> Range<usize> {
        let (pi, li) = self.line_of(caret);
        let p = &self.paragraphs[pi];
        let (a, b) = p.lines.get(li).map_or((p.start, p.start + p.char_len), |l| l.chars);
        a..b.min(p.start + p.char_len)
    }

    /// Début de la ligne visuelle.
    pub fn line_start(&self, caret: CaretPos) -> CaretPos {
        CaretPos { pos: self.line_range(caret).start, affinity: Affinity::Downstream }
    }

    /// Fin de la ligne visuelle (avant l'espace de coupure d'une ligne coupée).
    pub fn line_end(&self, caret: CaretPos) -> CaretPos {
        let (pi, li) = self.line_of(caret);
        let p = &self.paragraphs[pi];
        let r = self.line_range(caret);
        let last = li + 1 >= p.lines.len();
        if last {
            return CaretPos { pos: r.end, affinity: Affinity::Downstream };
        }
        CaretPos { pos: r.end, affinity: Affinity::Upstream }
    }

    /// Déplacement visuel d'une position (flèche droite si `right`).
    pub fn move_visual(&self, caret: CaretPos, right: bool) -> CaretPos {
        let pi = self.para_index(caret.pos);
        let p = &self.paragraphs[pi];
        let c = cursor_in(p, caret.pos, caret.affinity);
        let n = if right { c.next_visual(&p.shaped.layout) } else { c.previous_visual(&p.shaped.layout) };
        if n.index() != c.index() || n.affinity() != c.affinity() {
            let rel = p.shaped.char_of_byte(n.index());
            let np = CaretPos { pos: p.start + rel, affinity: n.affinity() };
            if np.pos != caret.pos || np.affinity != caret.affinity {
                return np;
            }
        }
        // Bord du paragraphe : passer au paragraphe voisin (ordre logique).
        let forward = right != p.shaped.rtl;
        if forward {
            if pi + 1 < self.paragraphs.len() {
                return CaretPos::new(self.paragraphs[pi + 1].start);
            }
            CaretPos::new(p.start + p.char_len)
        } else if pi > 0 {
            let q = &self.paragraphs[pi - 1];
            CaretPos::new(q.start + q.char_len)
        } else {
            CaretPos::new(0)
        }
    }

    /// Abscisse du curseur (colonne visée des déplacements verticaux).
    pub fn caret_x(&self, caret: CaretPos) -> f32 {
        self.caret_rect(caret, 1.0).origin.x
    }

    /// Déplacement vertical de `delta` lignes en visant l'abscisse `goal_x`.
    pub fn move_vertical(&self, caret: CaretPos, goal_x: f32, delta: isize) -> CaretPos {
        let (mut pi, mut li) = self.line_of(caret);
        let mut remaining = delta;
        while remaining != 0 {
            if remaining > 0 {
                if li + 1 < self.paragraphs[pi].lines.len() {
                    li += 1;
                } else if pi + 1 < self.paragraphs.len() {
                    pi += 1;
                    li = 0;
                } else {
                    return CaretPos::new(self.len);
                }
                remaining -= 1;
            } else {
                if li > 0 {
                    li -= 1;
                } else if pi > 0 {
                    pi -= 1;
                    li = self.paragraphs[pi].lines.len().saturating_sub(1);
                } else {
                    return CaretPos::new(0);
                }
                remaining += 1;
            }
        }
        self.hit_in_line(pi, li, goal_x)
    }

    /// Paragraphe dont la case à cocher est sous le point.
    pub fn checkbox_at(&self, pt: Point) -> Option<usize> {
        self.paragraphs.iter().position(|p| {
            p.marker.as_ref().is_some_and(|m| {
                matches!(m.kind, MarkerKind::CheckBox { .. }) && {
                    let r = m.rect;
                    let pad = 4.0;
                    pt.x >= r.origin.x - pad
                        && pt.x <= r.origin.x + r.size.width + pad
                        && pt.y >= r.origin.y - pad
                        && pt.y <= r.origin.y + r.size.height + pad
                }
            })
        })
    }

    /// Lien sous le point (URL).
    pub fn link_at(&self, pt: Point) -> Option<String> {
        let pi = self.para_at_y(pt.y);
        let p = self.paragraphs.get(pi)?;
        for (line, pl) in p.shaped.layout.lines().zip(&p.lines) {
            if pt.y < pl.top || pt.y > pl.bottom {
                continue;
            }
            for item in line.items() {
                if let parley::PositionedLayoutItem::GlyphRun(gr) = item {
                    let x0 = gr.offset();
                    if pt.x >= x0 && pt.x <= x0 + gr.advance() {
                        return p.shaped.spans[gr.style().brush.0 as usize].link.clone();
                    }
                }
            }
        }
        None
    }

    /// Hauteur totale occupée (bas du dernier paragraphe).
    pub fn height(&self) -> f32 {
        self.bottom
    }
}

/// Rectangles d'une plage par ligne : (rectangle, indice de paragraphe). `full` = hauteur de
/// ligne entière, sinon hauteur du texte (soulignements ondulés, surlignage de recherche).
pub fn range_line_rects(l: &FieldLayout, range: Range<usize>, full: bool) -> Vec<(Rect, usize)> {
    let mut out = Vec::new();
    if range.start >= range.end {
        return out;
    }
    let first = l.para_index(range.start);
    for (pi, p) in l.paragraphs.iter().enumerate().skip(first) {
        if p.start > range.end || (p.start == range.end && range.end > range.start) {
            break;
        }
        let end = p.start + p.char_len;
        let a = range.start.max(p.start);
        let b = range.end.min(end);
        let lay = &p.shaped.layout;
        if a < b {
            let sel = Selection::new(cursor_in(p, a, Affinity::Downstream), cursor_in(p, b, Affinity::Upstream));
            for (bb, line) in sel.geometry(lay) {
                let Some(pl) = p.lines.get(line) else { continue };
                let (top, bottom) = if full { (pl.top, pl.bottom) } else { (pl.baseline - pl.ascent, pl.baseline + pl.descent) };
                out.push((rect(bb.x0 as f32, top, (bb.x1 - bb.x0) as f32, bottom - top), pi));
            }
        }
        // Le saut de ligne de fin de paragraphe est sélectionné : petite marque après la ligne.
        if range.end > end && range.start <= end && pi + 1 < l.paragraphs.len() && full {
            let g = cursor_in(p, end, Affinity::Downstream).geometry(lay, 1.0);
            if let Some(pl) = p.lines.last() {
                let w = 5.0;
                let x = if p.shaped.rtl { g.x0 as f32 - w } else { g.x0 as f32 };
                out.push((rect(x, pl.top, w, pl.bottom - pl.top), pi));
            }
        }
    }
    out
}
