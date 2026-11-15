//! Lasso : sélection libre d'éléments, déplacement, mise à l'échelle,
//! recoloration, duplication, copier/coller.

use crate::color::Color;
use crate::geometry::{point_in_polygon, Point, Rect};
use crate::model::{new_id, Element, Page};

/// Sélectionne les éléments dont au moins 60 % des points (ou le centre pour
/// le texte et les images) sont dans le polygone du lasso.
pub fn select(page: &Page, lasso: &[Point]) -> Vec<String> {
    if lasso.len() < 3 {
        return Vec::new();
    }
    page.elements
        .iter()
        .filter(|e| match e {
            Element::Stroke(s) => {
                if s.points.is_empty() {
                    return false;
                }
                let inside = s.points.iter().filter(|p| point_in_polygon(p.x, p.y, lasso)).count();
                inside as f32 / s.points.len() as f32 >= 0.6
            }
            other => {
                let (cx, cy) = other.bounds().center();
                point_in_polygon(cx, cy, lasso)
            }
        })
        .map(|e| e.id().to_string())
        .collect()
}

/// Sélection rectangulaire (clic-glisser avec l'outil sélection).
pub fn select_rect(page: &Page, r: &Rect) -> Vec<String> {
    page.elements.iter().filter(|e| r.intersects(&e.bounds())).map(|e| e.id().to_string()).collect()
}

/// Élément le plus haut sous le point (pour un tap avec l'outil sélection).
pub fn hit_test(page: &Page, x: f32, y: f32, tolerance: f32) -> Option<String> {
    page.elements.iter().rev().find(|e| e.bounds().inflate(tolerance).contains(x, y)).map(|e| e.id().to_string())
}

pub fn selection_bounds(page: &Page, ids: &[String]) -> Option<Rect> {
    page.elements
        .iter()
        .filter(|e| ids.iter().any(|i| i == e.id()))
        .map(|e| e.bounds())
        .reduce(|a, b| a.union(&b))
}

pub fn translate(page: &mut Page, ids: &[String], dx: f32, dy: f32) {
    for e in page.elements.iter_mut().filter(|e| ids.iter().any(|i| i == e.id())) {
        e.translate(dx, dy);
    }
}

/// Mise à l'échelle autour du coin haut-gauche de la sélection.
pub fn scale(page: &mut Page, ids: &[String], factor: f32) {
    let Some(b) = selection_bounds(page, ids) else { return };
    for e in page.elements.iter_mut().filter(|e| ids.iter().any(|i| i == e.id())) {
        match e {
            Element::Stroke(s) => s.scale_about(b.x, b.y, factor, factor),
            Element::Text(t) => {
                t.rect.x = b.x + (t.rect.x - b.x) * factor;
                t.rect.y = b.y + (t.rect.y - b.y) * factor;
                t.rect.w *= factor;
                t.rect.h *= factor;
                t.font_size *= factor;
            }
            Element::Image(i) => {
                i.rect.x = b.x + (i.rect.x - b.x) * factor;
                i.rect.y = b.y + (i.rect.y - b.y) * factor;
                i.rect.w *= factor;
                i.rect.h *= factor;
            }
        }
    }
}

pub fn recolor(page: &mut Page, ids: &[String], color: Color) {
    for e in page.elements.iter_mut().filter(|e| ids.iter().any(|i| i == e.id())) {
        match e {
            Element::Stroke(s) => s.color = color,
            Element::Text(t) => t.color = color,
            Element::Image(_) => {}
        }
    }
}

/// Copie profonde des éléments sélectionnés (nouveaux identifiants).
pub fn copy(page: &Page, ids: &[String]) -> Vec<Element> {
    page.elements.iter().filter(|e| ids.iter().any(|i| i == e.id())).cloned().map(reid).collect()
}

pub fn reid(mut e: Element) -> Element {
    match &mut e {
        Element::Stroke(s) => s.id = new_id(),
        Element::Text(t) => t.id = new_id(),
        Element::Image(i) => i.id = new_id(),
    }
    e
}

/// Colle des éléments (décalés de `offset`) et renvoie leurs identifiants.
pub fn paste(page: &mut Page, elements: &[Element], offset: f32) -> Vec<String> {
    let mut ids = Vec::new();
    for e in elements {
        let mut e = reid(e.clone());
        e.translate(offset, offset);
        ids.push(e.id().to_string());
        page.elements.push(e);
    }
    ids
}

/// Place la sélection au premier plan / à l'arrière-plan.
pub fn bring_to_front(page: &mut Page, ids: &[String], front: bool) {
    let (mut sel, rest): (Vec<Element>, Vec<Element>) =
        page.elements.drain(..).partition(|e| ids.iter().any(|i| i == e.id()));
    if front {
        page.elements = rest;
        page.elements.append(&mut sel);
    } else {
        sel.extend(rest);
        page.elements = sel;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{model::*, paper::Paper};

    #[test]
    fn lasso_select_and_move() {
        let mut p = Page::new(Paper::default());
        let mut s = Stroke::new(InkKind::Pen, Color::BLACK, 2.0);
        s.points = vec![Point::new(10., 10.), Point::new(20., 20.)];
        let id = s.id.clone();
        p.elements.push(Element::Stroke(s));
        let lasso = [Point::new(0., 0.), Point::new(30., 0.), Point::new(30., 30.), Point::new(0., 30.)];
        let sel = select(&p, &lasso);
        assert_eq!(sel, vec![id.clone()]);
        translate(&mut p, &sel, 5.0, 0.0);
        if let Element::Stroke(s) = &p.elements[0] {
            assert_eq!(s.points[0].x, 15.0);
        }
        let copied = copy(&p, &sel);
        let pasted = paste(&mut p, &copied, 10.0);
        assert_eq!(p.elements.len(), 2);
        assert_ne!(pasted[0], id);
    }
}
