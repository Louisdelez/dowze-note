//! Caméra 2D : `zoom` pixels physiques par point, `origin` = point de page au coin haut-gauche.

use nb_ink::{vec2, Rect, Vec2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub origin: Vec2,
    /// Pixels (physiques) par point.
    pub zoom: f32,
    /// Taille de la cible en pixels.
    pub size_px: (u32, u32),
}

impl Camera {
    pub fn new(size_px: (u32, u32)) -> Self {
        Self { origin: Vec2::ZERO, zoom: 1.0, size_px }
    }
    /// Cadre la page entière avec une marge (pixels).
    pub fn fit(rect: Rect, size_px: (u32, u32), margin_px: f32) -> Self {
        let (w, h) = (size_px.0 as f32, size_px.1 as f32);
        let zoom = ((w - 2.0 * margin_px) / rect.width()).min((h - 2.0 * margin_px) / rect.height()).max(0.01);
        let origin = vec2(
            rect.min.x - (w / zoom - rect.width()) * 0.5,
            rect.min.y - (h / zoom - rect.height()) * 0.5,
        );
        Self { origin, zoom, size_px }
    }
    pub fn screen_to_page(&self, px: Vec2) -> Vec2 {
        self.origin + px * (1.0 / self.zoom)
    }
    pub fn page_to_screen(&self, p: Vec2) -> Vec2 {
        (p - self.origin) * self.zoom
    }
    /// Zoom autour d'un point écran fixe.
    pub fn zoom_at(&mut self, screen_px: Vec2, factor: f32) {
        let before = self.screen_to_page(screen_px);
        self.zoom = (self.zoom * factor).clamp(0.05, 64.0);
        let after = self.screen_to_page(screen_px);
        self.origin = self.origin + (before - after);
    }
    pub fn pan_px(&mut self, d: Vec2) {
        self.origin = self.origin - d * (1.0 / self.zoom);
    }
    /// Rectangle visible (pt).
    pub fn visible_rect(&self) -> Rect {
        let br = self.screen_to_page(vec2(self.size_px.0 as f32, self.size_px.1 as f32));
        Rect::new(self.origin.x, self.origin.y, br.x, br.y)
    }
    /// Transformation page → clip : (sx, sy, tx, ty).
    pub fn page_xform(&self) -> [f32; 4] {
        let (w, h) = (self.size_px.0 as f32, self.size_px.1 as f32);
        let sx = 2.0 * self.zoom / w;
        let sy = -2.0 * self.zoom / h;
        [sx, sy, -self.origin.x * sx - 1.0, -self.origin.y * sy + 1.0]
    }
    /// Transformation pixels écran → clip.
    pub fn screen_xform(&self) -> [f32; 4] {
        let (w, h) = (self.size_px.0 as f32, self.size_px.1 as f32);
        [2.0 / w, -2.0 / h, -1.0, 1.0]
    }
}
