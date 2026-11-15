//! Rognage d'un bloc image : session d'édition (poignées), géométrie et écriture du résultat.
//!
//! Repère **local** du bloc : `(0, 0)–(w, h)` (taille du bloc), transformé vers le document par
//! le placement (origine, rotation, échelle). Le recadrage du modèle est un rectangle en pixels
//! de l'image intrinsèque (convention de [`crate::images::image_quad`] et de l'export PDF) ;
//! les miroirs inversent l'axe correspondant. Pendant la session, l'image entière est montrée
//! (atténuée hors de la zone gardée) et les huit poignées déplacent les bords de la zone gardée,
//! bornée à l'image. Le résultat garde la partie visible **à sa place** : nouvelle origine,
//! nouvelle taille et nouveau recadrage en une seule op (`ModifyBlocks`).

use nb_ink::{vec2, Affine, Rect, Vec2};
use nb_model::entities::{BlockPatch, EntityBody, PlacementPatch};
use nb_model::ids::{AssetHash, EntityId};
use nb_model::values::{BlockKind, Point, Size};

use crate::EditorController;

/// Taille minimale de la zone gardée (pt locaux).
pub const MIN_CROP: f32 = 8.0;

/// Cadre d'un bloc image : tout ce qu'il faut pour passer du repère local au document et aux
/// pixels de l'image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageFrame {
    pub id: EntityId,
    pub hash: AssetHash,
    /// Repère local → document.
    pub m: Affine,
    /// Origine de la page (document).
    pub page_origin: Vec2,
    /// Placement : origine (repère page), rotation, échelle.
    pub origin: Vec2,
    pub rotation: f32,
    pub scale: (f32, f32),
    /// Taille du bloc (pt locaux).
    pub w: f32,
    pub h: f32,
    /// Taille intrinsèque (px).
    pub iw: f32,
    pub ih: f32,
    /// Recadrage courant (px) : x, y, largeur, hauteur.
    pub crop: (f32, f32, f32, f32),
    pub flip_h: bool,
    pub flip_v: bool,
}

impl ImageFrame {
    /// Cadre du bloc image `id` (`None` si ce n'est pas un bloc image placé sur une page connue).
    pub fn of(ed: &EditorController, id: EntityId) -> Option<ImageFrame> {
        let e = ed.note.state().live_entity(id)?;
        let EntityBody::Block(b) = &e.body else { return None };
        let st = &b.state;
        if st.kind.value != BlockKind::Image {
            return None;
        }
        let img = st.image.value.as_ref()?;
        let pl = e.placement.as_ref()?;
        let page = ed.pages.iter().find(|p| p.id == pl.page.value)?;
        let o = page.rect.min;
        let origin = vec2(pl.origin.value.x, pl.origin.value.y);
        let (sx, sy) = (pl.scale.value.x, pl.scale.value.y);
        let m = Affine::from_placement(origin + o, pl.rotation.value, sx, sy);
        let (iw, ih) = (img.pixel_size.width.max(1.0), img.pixel_size.height.max(1.0));
        let crop = match st.crop.value {
            Some(c) if c.size.width > 0.0 && c.size.height > 0.0 => (c.origin.x, c.origin.y, c.size.width, c.size.height),
            _ => (0.0, 0.0, iw, ih),
        };
        Some(ImageFrame {
            id,
            hash: img.meta.hash,
            m,
            page_origin: o,
            origin,
            rotation: pl.rotation.value,
            scale: (sx, sy),
            w: st.size.value.width.max(1.0),
            h: st.size.value.height.max(1.0),
            iw,
            ih,
            crop,
            flip_h: st.flip_horizontal.value,
            flip_v: st.flip_vertical.value,
        })
    }

    /// Pt locaux par pixel d'image.
    fn ppx(&self) -> (f32, f32) {
        (self.w / self.crop.2.max(1e-3), self.h / self.crop.3.max(1e-3))
    }

    /// Étendue de l'image entière en repère local.
    pub fn full_local(&self) -> Rect {
        let (sx, sy) = self.ppx();
        let (cx, cy, _, _) = self.crop;
        let (x0, x1) = if self.flip_h { (self.w - (self.iw - cx) * sx, self.w + cx * sx) } else { (-cx * sx, (self.iw - cx) * sx) };
        let (y0, y1) = if self.flip_v { (self.h - (self.ih - cy) * sy, self.h + cy * sy) } else { (-cy * sy, (self.ih - cy) * sy) };
        Rect::new(x0, y0, x1, y1)
    }

    /// Recadrage (px) correspondant à une zone locale.
    pub fn crop_for(&self, vis: Rect) -> (f32, f32, f32, f32) {
        let (sx, sy) = self.ppx();
        let (cx, cy, _, _) = self.crop;
        let (x0, x1) = if self.flip_h { (cx + (self.w - vis.max.x) / sx, cx + (self.w - vis.min.x) / sx) } else { (cx + vis.min.x / sx, cx + vis.max.x / sx) };
        let (y0, y1) = if self.flip_v { (cy + (self.h - vis.max.y) / sy, cy + (self.h - vis.min.y) / sy) } else { (cy + vis.min.y / sy, cy + vis.max.y / sy) };
        let x0 = x0.clamp(0.0, self.iw);
        let y0 = y0.clamp(0.0, self.ih);
        (x0, y0, (x1.clamp(0.0, self.iw) - x0).max(1.0), (y1.clamp(0.0, self.ih) - y0).max(1.0))
    }

    /// Quatre coins (document) d'un rectangle local.
    pub fn corners(&self, r: Rect) -> [Vec2; 4] {
        [r.min, vec2(r.max.x, r.min.y), r.max, vec2(r.min.x, r.max.y)].map(|p| self.m.apply(p))
    }

    /// Point du document → repère local.
    pub fn to_local(&self, p: Vec2) -> Vec2 {
        self.m.inverse().map(|i| i.apply(p)).unwrap_or(p)
    }

    /// Patchs (bloc, placement) qui montrent la zone locale `vis` à sa place actuelle.
    pub fn patches_for(&self, vis: Rect) -> (BlockPatch, PlacementPatch) {
        let (x, y, w, h) = self.crop_for(vis);
        let full = x <= 0.01 && y <= 0.01 && (w - self.iw).abs() < 0.01 && (h - self.ih).abs() < 0.01;
        let crop = if full { None } else { Some(nb_model::values::Rect { origin: Point::new(x, y), size: Size::new(w, h) }) };
        let new_origin = self.m.apply(vis.min) - self.page_origin;
        let block = BlockPatch { crop: Some(crop), size: Some(Size::new(vis.width().max(1.0), vis.height().max(1.0))), ..Default::default() };
        let place = PlacementPatch { origin: Some(Point::new(new_origin.x, new_origin.y)), ..Default::default() };
        (block, place)
    }
}

/// Huit poignées d'un rectangle local : coins (haut-gauche, haut-droit, bas-droit, bas-gauche)
/// puis milieux des bords (haut, droit, bas, gauche).
pub fn handles(r: Rect) -> [Vec2; 8] {
    let (cx, cy) = ((r.min.x + r.max.x) * 0.5, (r.min.y + r.max.y) * 0.5);
    [r.min, vec2(r.max.x, r.min.y), r.max, vec2(r.min.x, r.max.y), vec2(cx, r.min.y), vec2(r.max.x, cy), vec2(cx, r.max.y), vec2(r.min.x, cy)]
}

/// Déplace les bords désignés par la poignée `handle` de `d` (local), borné à `full`.
pub fn drag(orig: Rect, full: Rect, handle: u8, d: Vec2) -> Rect {
    let mut r = orig;
    let (left, right, top, bottom) = match handle {
        0 => (true, false, true, false),
        1 => (false, true, true, false),
        2 => (false, true, false, true),
        3 => (true, false, false, true),
        4 => (false, false, true, false),
        5 => (false, true, false, false),
        6 => (false, false, false, true),
        _ => (true, false, false, false),
    };
    if left {
        r.min.x = (orig.min.x + d.x).clamp(full.min.x, orig.max.x - MIN_CROP);
    }
    if right {
        r.max.x = (orig.max.x + d.x).clamp(orig.min.x + MIN_CROP, full.max.x);
    }
    if top {
        r.min.y = (orig.min.y + d.y).clamp(full.min.y, orig.max.y - MIN_CROP);
    }
    if bottom {
        r.max.y = (orig.max.y + d.y).clamp(orig.min.y + MIN_CROP, full.max.y);
    }
    r
}

/// Session de rognage en cours.
#[derive(Clone, Debug, PartialEq)]
pub struct CropSession {
    pub frame: ImageFrame,
    /// Image entière (local).
    pub full: Rect,
    /// Zone gardée (local).
    pub visible: Rect,
    /// Glisser en cours : poignée, point de départ (local), zone au départ.
    pub drag: Option<(u8, Vec2, Rect)>,
}

impl CropSession {
    pub fn new(frame: ImageFrame) -> Self {
        CropSession { frame, full: frame.full_local(), visible: Rect::new(0.0, 0.0, frame.w, frame.h), drag: None }
    }

    /// Poignée sous le point `p` (document), à `tol` pt près.
    pub fn hit(&self, p: Vec2, tol: f32) -> Option<u8> {
        handles(self.visible).iter().position(|h| self.frame.m.apply(*h).distance(p) <= tol).map(|i| i as u8)
    }

    /// Données de la couche en direct.
    pub fn overlay(&self) -> CropOverlay {
        let f = &self.frame;
        // Coordonnées de texture de l'image entière (miroirs compris).
        let (u0, u1) = if f.flip_h { (1.0, 0.0) } else { (0.0, 1.0) };
        let (v0, v1) = if f.flip_v { (1.0, 0.0) } else { (0.0, 1.0) };
        CropOverlay {
            id: f.id,
            hash: f.hash,
            full: f.corners(self.full),
            full_uv: [vec2(u0, v0), vec2(u1, v0), vec2(u1, v1), vec2(u0, v1)],
            visible: f.corners(self.visible),
            handles: handles(self.visible).map(|h| f.m.apply(h)),
        }
    }
}

/// Rognage affiché par le canevas (repère document).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CropOverlay {
    pub id: EntityId,
    pub hash: AssetHash,
    /// Image entière : coins et coordonnées de texture.
    pub full: [Vec2; 4],
    pub full_uv: [Vec2; 4],
    /// Zone gardée.
    pub visible: [Vec2; 4],
    /// Huit poignées.
    pub handles: [Vec2; 8],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(flip_h: bool) -> ImageFrame {
        ImageFrame {
            id: EntityId::default(),
            hash: AssetHash::default(),
            m: Affine::from_placement(vec2(100.0, 50.0), 0.0, 1.0, 1.0),
            page_origin: Vec2::ZERO,
            origin: vec2(100.0, 50.0),
            rotation: 0.0,
            scale: (1.0, 1.0),
            w: 200.0,
            h: 100.0,
            iw: 400.0,
            ih: 200.0,
            crop: (0.0, 0.0, 400.0, 200.0),
            flip_h,
            flip_v: false,
        }
    }

    #[test]
    fn crop_geometry_and_flip() {
        let f = frame(false);
        assert_eq!(f.full_local(), Rect::new(0.0, 0.0, 200.0, 100.0));
        // Garder la moitié droite : pixels 200…400.
        assert_eq!(f.crop_for(Rect::new(100.0, 0.0, 200.0, 100.0)), (200.0, 0.0, 200.0, 200.0));
        let (b, p) = f.patches_for(Rect::new(100.0, 0.0, 200.0, 100.0));
        assert_eq!(p.origin, Some(Point::new(200.0, 50.0)));
        assert_eq!(b.size, Some(Size::new(100.0, 100.0)));
        // Miroir horizontal : la moitié droite affichée vient de la moitié gauche de l'image.
        let g = frame(true);
        assert_eq!(g.crop_for(Rect::new(100.0, 0.0, 200.0, 100.0)), (0.0, 0.0, 200.0, 200.0));
        // Poignées bornées à l'image, taille minimale.
        let r = drag(Rect::new(0.0, 0.0, 200.0, 100.0), f.full_local(), 1, vec2(500.0, -50.0));
        assert_eq!(r, Rect::new(0.0, 0.0, 200.0, 100.0));
        let r = drag(Rect::new(0.0, 0.0, 200.0, 100.0), f.full_local(), 7, vec2(500.0, 0.0));
        assert_eq!(r.min.x, 200.0 - MIN_CROP);
    }
}
