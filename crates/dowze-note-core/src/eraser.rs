//! Gomme : effacement par trait entier ou effacement partiel (découpe des
//! traits sous la gomme).

use crate::geometry::{dist_to_segment, Point};
use crate::model::{new_id, Element, Page, Stroke};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EraserMode {
    /// Supprime tout trait touché.
    WholeStroke,
    /// Retire uniquement la portion touchée (le trait est découpé).
    Partial,
}

fn stroke_hit(s: &Stroke, x: f32, y: f32, radius: f32) -> bool {
    let r = radius + s.width / 2.0;
    if !s.bounds().inflate(radius).contains(x, y) {
        return false;
    }
    if s.points.len() == 1 {
        return s.points[0].dist(&Point::new(x, y)) <= r;
    }
    s.points.windows(2).any(|w| dist_to_segment(x, y, &w[0], &w[1]) <= r)
}

/// Applique la gomme au point (x, y). Renvoie `true` si la page a changé.
/// Les zones de texte et images ne sont jamais effacées par la gomme.
pub fn erase_at(page: &mut Page, x: f32, y: f32, radius: f32, mode: EraserMode) -> bool {
    let mut changed = false;
    let mut out: Vec<Element> = Vec::with_capacity(page.elements.len());
    for el in page.elements.drain(..) {
        match el {
            Element::Stroke(s) if stroke_hit(&s, x, y, radius) => {
                changed = true;
                if mode == EraserMode::Partial && s.shape.is_none() {
                    for piece in split_stroke(&s, x, y, radius) {
                        out.push(Element::Stroke(piece));
                    }
                }
            }
            other => out.push(other),
        }
    }
    page.elements = out;
    changed
}

/// Découpe un trait en retirant les points dans le disque de gomme.
pub fn split_stroke(s: &Stroke, x: f32, y: f32, radius: f32) -> Vec<Stroke> {
    let r = radius + s.width / 2.0;
    let c = Point::new(x, y);
    // Densification pour une découpe nette sur les longs segments.
    let mut dense: Vec<Point> = Vec::with_capacity(s.points.len() * 2);
    for w in s.points.windows(2) {
        dense.push(w[0]);
        let d = w[0].dist(&w[1]);
        let steps = (d / (radius * 0.5).max(1.0)) as usize;
        for k in 1..steps {
            dense.push(w[0].lerp(&w[1], k as f32 / steps as f32));
        }
    }
    if let Some(l) = s.points.last() {
        dense.push(*l);
    }
    let mut pieces = Vec::new();
    let mut cur: Vec<Point> = Vec::new();
    for p in dense {
        if p.dist(&c) <= r {
            if cur.len() >= 2 {
                pieces.push(std::mem::take(&mut cur));
            } else {
                cur.clear();
            }
        } else {
            cur.push(p);
        }
    }
    if cur.len() >= 2 {
        pieces.push(cur);
    }
    pieces
        .into_iter()
        .map(|pts| Stroke { id: new_id(), points: pts, ..s.clone() })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{color::Color, model::InkKind, paper::Paper};

    fn page_with_line() -> Page {
        let mut p = Page::new(Paper::default());
        let mut s = Stroke::new(InkKind::Pen, Color::BLACK, 2.0);
        s.points = (0..=100).map(|i| Point::new(i as f32, 50.0)).collect();
        p.elements.push(Element::Stroke(s));
        p
    }

    #[test]
    fn partial_splits_in_two() {
        let mut p = page_with_line();
        assert!(erase_at(&mut p, 50.0, 50.0, 5.0, EraserMode::Partial));
        assert_eq!(p.elements.len(), 2);
    }

    #[test]
    fn whole_removes() {
        let mut p = page_with_line();
        assert!(erase_at(&mut p, 50.0, 51.0, 3.0, EraserMode::WholeStroke));
        assert!(p.elements.is_empty());
        assert!(!erase_at(&mut p, 50.0, 51.0, 3.0, EraserMode::WholeStroke));
    }
}
