//! Rastérisation CPU de référence (tiny-skia + swash) : images de test et aperçus.
//!
//! Le rendu de production passe par `nb-render` (GPU) ; ce module sert aux images de
//! référence (`golden/`) et aux vignettes hors GPU. Les glyphes couleur (émojis COLR, sbix,
//! CBDT) sont gérés par swash.

use std::collections::HashMap;

use nb_model::values::{Color, Point};
use swash::scale::image::Content;
use swash::scale::{Render, ScaleContext, Source, StrikeWith};
use swash::zeno::{Format, Transform, Vector};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, PremultipliedColorU8, Stroke};

use crate::display::{DisplayItem, DisplayList, GlyphRunItem, PathCmd, TextPainter};

/// Toile CPU.
pub struct Canvas {
    /// Pixels.
    pub pixmap: Pixmap,
    /// Échelle points → pixels.
    pub scale: f32,
    /// Décalage (en points) appliqué avant l'échelle.
    pub offset: Point,
    scaler: ScaleContext,
    glyph_cache: HashMap<GlyphKey, Option<GlyphImage>>,
}

/// Clé du cache de glyphes : (police, glyphe, taille, position sous-pixel, axes, gras).
type GlyphKey = (u64, u32, u32, u32, u32, bool);

#[derive(Clone)]
struct GlyphImage {
    left: i32,
    top: i32,
    width: u32,
    height: u32,
    color: bool,
    data: Vec<u8>,
}

impl std::fmt::Debug for Canvas {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Canvas").field("w", &self.pixmap.width()).field("h", &self.pixmap.height()).finish()
    }
}

fn paint_of(c: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c.r, c.g, c.b, c.a);
    p.anti_alias = true;
    p
}

impl Canvas {
    /// Toile de `width × height` points à l'échelle `scale`, fond `background`.
    pub fn new(width: f32, height: f32, scale: f32, background: Color) -> Self {
        let w = (width * scale).ceil().max(1.0) as u32;
        let h = (height * scale).ceil().max(1.0) as u32;
        let mut pixmap = Pixmap::new(w, h).expect("taille de toile valide");
        pixmap.fill(tiny_skia::Color::from_rgba8(background.r, background.g, background.b, background.a));
        Canvas { pixmap, scale, offset: Point::new(0.0, 0.0), scaler: ScaleContext::new(), glyph_cache: HashMap::new() }
    }

    fn tx(&self, p: Point) -> (f32, f32) {
        ((p.x + self.offset.x) * self.scale, (p.y + self.offset.y) * self.scale)
    }

    fn transform(&self) -> tiny_skia::Transform {
        tiny_skia::Transform::from_row(self.scale, 0.0, 0.0, self.scale, self.offset.x * self.scale, self.offset.y * self.scale)
    }

    /// Dessine une liste d'affichage.
    pub fn draw(&mut self, list: &DisplayList) {
        list.paint(self);
    }

    fn rounded_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        if r <= 0.01 {
            return Some(PathBuilder::from_rect(tiny_skia::Rect::from_xywh(x, y, w.max(0.01), h.max(0.01))?));
        }
        let k = 0.552_284_8 * r;
        let mut pb = PathBuilder::new();
        pb.move_to(x + r, y);
        pb.line_to(x + w - r, y);
        pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
        pb.line_to(x + w, y + h - r);
        pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
        pb.line_to(x + r, y + h);
        pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
        pb.line_to(x, y + r);
        pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
        pb.close();
        pb.finish()
    }

    fn path_of(cmds: &[PathCmd]) -> Option<tiny_skia::Path> {
        let mut pb = PathBuilder::new();
        for c in cmds {
            match *c {
                PathCmd::MoveTo(p) => pb.move_to(p.x, p.y),
                PathCmd::LineTo(p) => pb.line_to(p.x, p.y),
                PathCmd::QuadTo(a, p) => pb.quad_to(a.x, a.y, p.x, p.y),
                PathCmd::CubicTo(a, b, p) => pb.cubic_to(a.x, a.y, b.x, b.y, p.x, p.y),
                PathCmd::Close => pb.close(),
            }
        }
        pb.finish()
    }

    fn glyph_image(&mut self, run: &GlyphRunItem, id: u32, frac_x: f32, frac_y: f32) -> Option<GlyphImage> {
        let size = run.font_size * self.scale;
        let qx = (frac_x * 4.0).floor() as u32;
        let qy = (frac_y * 4.0).floor() as u32;
        let coords_hash = run.normalized_coords.iter().fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(*c as u16 as u32));
        let key = (run.font_key.blob ^ ((run.font_key.index as u64) << 48), id, size.to_bits(), qx | (qy << 4), coords_hash, run.embolden);
        if let Some(g) = self.glyph_cache.get(&key) {
            return g.clone();
        }
        let font = swash::FontRef::from_index(run.font.data.data(), run.font.index as usize)?;
        let mut scaler = self.scaler.builder(font).size(size).hint(false).normalized_coords(run.normalized_coords.iter()).build();
        let mut render = Render::new(&[
            Source::ColorOutline(0),
            Source::ColorBitmap(StrikeWith::BestFit),
            Source::Outline,
        ]);
        render.format(Format::Alpha).offset(Vector::new(qx as f32 / 4.0, qy as f32 / 4.0));
        if run.embolden {
            render.embolden(size / 40.0);
        }
        if let Some(sk) = run.skew {
            render.transform(Some(Transform::skew(swash::zeno::Angle::from_degrees(sk), swash::zeno::Angle::ZERO)));
        }
        let img = render.render(&mut scaler, u16::try_from(id).ok()?);
        let out = img.map(|img| GlyphImage {
            left: img.placement.left,
            top: img.placement.top,
            width: img.placement.width,
            height: img.placement.height,
            color: img.content == Content::Color,
            data: img.data,
        });
        self.glyph_cache.insert(key, out.clone());
        out
    }

    fn draw_glyphs(&mut self, run: &GlyphRunItem) {
        for g in &run.glyphs {
            let (px, py) = self.tx(Point::new(g.x, g.y));
            let (fx, fy) = (px.floor(), py.floor());
            let Some(img) = self.glyph_image(run, g.id, px - fx, py - fy) else { continue };
            let x0 = fx as i32 + img.left;
            let y0 = fy as i32 - img.top;
            self.blit(&img, x0, y0, run.color);
        }
    }

    fn blit(&mut self, img: &GlyphImage, x0: i32, y0: i32, color: Color) {
        let (w, h) = (self.pixmap.width() as i32, self.pixmap.height() as i32);
        let pixels = self.pixmap.pixels_mut();
        for row in 0..img.height as i32 {
            let y = y0 + row;
            if y < 0 || y >= h {
                continue;
            }
            for col in 0..img.width as i32 {
                let x = x0 + col;
                if x < 0 || x >= w {
                    continue;
                }
                let i = (row as usize) * img.width as usize + col as usize;
                let (sr, sg, sb, sa) = if img.color {
                    let d = &img.data[i * 4..i * 4 + 4];
                    (d[0] as f32, d[1] as f32, d[2] as f32, d[3] as f32 * color.a as f32 / 255.0)
                } else {
                    let a = img.data[i] as f32 * color.a as f32 / 255.0;
                    (color.r as f32, color.g as f32, color.b as f32, a)
                };
                if sa <= 0.0 {
                    continue;
                }
                let a = sa / 255.0;
                let dst = &mut pixels[(y * w + x) as usize];
                let blend = |s: f32, d: u8| (s * a + d as f32 * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
                let da = (sa + dst.alpha() as f32 * (1.0 - a)).round().clamp(0.0, 255.0) as u8;
                let r = blend(sr, dst.red());
                let gg = blend(sg, dst.green());
                let b = blend(sb, dst.blue());
                if let Some(c) = PremultipliedColorU8::from_rgba(r.min(da), gg.min(da), b.min(da), da) {
                    *dst = c;
                }
            }
        }
    }

    /// Encode la toile en PNG.
    pub fn to_png(&self) -> Vec<u8> {
        self.pixmap.encode_png().unwrap_or_default()
    }
}

impl TextPainter for Canvas {
    fn item(&mut self, item: &DisplayItem) {
        let t = self.transform();
        match item {
            DisplayItem::FillRect { rect, color, radius } => {
                if let Some(p) = Self::rounded_rect(rect.origin.x, rect.origin.y, rect.size.width, rect.size.height, *radius) {
                    self.pixmap.fill_path(&p, &paint_of(*color), FillRule::Winding, t, None);
                }
            }
            DisplayItem::StrokeRect { rect, color, width, radius } => {
                let hw = width / 2.0;
                if let Some(p) = Self::rounded_rect(
                    rect.origin.x + hw,
                    rect.origin.y + hw,
                    rect.size.width - width,
                    rect.size.height - width,
                    (*radius - hw).max(0.0),
                ) {
                    let s = Stroke { width: *width, ..Default::default() };
                    self.pixmap.stroke_path(&p, &paint_of(*color), &s, t, None);
                }
            }
            DisplayItem::Line { from, to, color, width } => {
                let mut pb = PathBuilder::new();
                pb.move_to(from.x, from.y);
                pb.line_to(to.x, to.y);
                if let Some(p) = pb.finish() {
                    let s = Stroke { width: *width, ..Default::default() };
                    self.pixmap.stroke_path(&p, &paint_of(*color), &s, t, None);
                }
            }
            DisplayItem::Squiggle { from, length, color } => {
                let mut pb = PathBuilder::new();
                let step = 2.0;
                let mut x = 0.0;
                pb.move_to(from.x, from.y);
                let mut up = true;
                while x < *length {
                    x = (x + step).min(*length);
                    pb.line_to(from.x + x, from.y + if up { -1.2 } else { 0.6 });
                    up = !up;
                }
                if let Some(p) = pb.finish() {
                    let s = Stroke { width: 1.0, line_join: LineJoin::Round, ..Default::default() };
                    self.pixmap.stroke_path(&p, &paint_of(*color), &s, t, None);
                }
            }
            DisplayItem::Circle { center, radius, color, stroke } => {
                if let Some(p) = PathBuilder::from_circle(center.x, center.y, *radius) {
                    match stroke {
                        Some(w) => {
                            let s = Stroke { width: *w, ..Default::default() };
                            self.pixmap.stroke_path(&p, &paint_of(*color), &s, t, None);
                        }
                        None => self.pixmap.fill_path(&p, &paint_of(*color), FillRule::Winding, t, None),
                    }
                }
            }
            DisplayItem::Path { cmds, color, stroke } => {
                if let Some(p) = Self::path_of(cmds) {
                    match stroke {
                        Some(w) => {
                            let s = Stroke { width: *w, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Default::default() };
                            self.pixmap.stroke_path(&p, &paint_of(*color), &s, t, None);
                        }
                        None => self.pixmap.fill_path(&p, &paint_of(*color), FillRule::Winding, t, None),
                    }
                }
            }
            DisplayItem::Glyphs(run) => self.draw_glyphs(run),
            DisplayItem::Group { items, dx, dy } => self.group(items, *dx, *dy),
        }
    }

    fn group(&mut self, items: &std::sync::Arc<Vec<DisplayItem>>, dx: f32, dy: f32) {
        let old = self.offset;
        self.offset = Point::new(old.x + dx, old.y + dy);
        for i in items.iter() {
            self.item(i);
        }
        self.offset = old;
    }
}

/// Rend une liste d'affichage en PNG (`width × height` points, échelle `scale`, fond blanc).
pub fn render_png(list: &DisplayList, width: f32, height: f32, scale: f32) -> Vec<u8> {
    let mut c = Canvas::new(width, height, scale, Color::WHITE);
    c.draw(list);
    c.to_png()
}

/// Compare deux images PNG : proportion de pixels dont un canal diffère de plus de `tol`.
/// `None` si les tailles diffèrent ou si l'une ne se décode pas.
pub fn png_diff(a: &[u8], b: &[u8], tol: u8) -> Option<f64> {
    let pa = Pixmap::decode_png(a).ok()?;
    let pb = Pixmap::decode_png(b).ok()?;
    if pa.width() != pb.width() || pa.height() != pb.height() {
        return None;
    }
    let mut diff = 0usize;
    for (x, y) in pa.pixels().iter().zip(pb.pixels()) {
        let d = |u: u8, v: u8| u.abs_diff(v) > tol;
        if d(x.red(), y.red()) || d(x.green(), y.green()) || d(x.blue(), y.blue()) || d(x.alpha(), y.alpha()) {
            diff += 1;
        }
    }
    Some(diff as f64 / pa.pixels().len().max(1) as f64)
}
