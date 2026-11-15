//! Rendu de l'encre en image (niveaux de gris, encre noire sur fond blanc) pour les moteurs
//! qui lisent des images (Vision, TrOCR, maths), et petit encodeur PNG.
//!
//! Rendu maison, sans dépendance : distance au segment, bord anticrénelé d'un pixel.

use crate::ink::{BBox, InkStroke};

/// Image en niveaux de gris (0 = noir, 255 = blanc), rangée par lignes.
#[derive(Clone, Debug, PartialEq)]
pub struct GrayImage {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

impl GrayImage {
    pub fn white(width: u32, height: u32) -> Self {
        GrayImage { width, height, data: vec![255; (width * height) as usize] }
    }

    pub fn get(&self, x: u32, y: u32) -> u8 {
        self.data[(y * self.width + x) as usize]
    }

    /// Encode en PNG (8 bits, gris).
    pub fn to_png(&self) -> Vec<u8> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, self.width, self.height);
            enc.set_color(png::ColorType::Grayscale);
            enc.set_depth(png::BitDepth::Eight);
            if let Ok(mut w) = enc.write_header() {
                let _ = w.write_image_data(&self.data);
            }
        }
        out
    }

    /// Décode un PNG (gris, RVB ou RVBA) en gris.
    pub fn from_png(bytes: &[u8]) -> Option<GrayImage> {
        let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
        dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut r = dec.read_info().ok()?;
        let mut buf = vec![0; r.output_buffer_size()?];
        let info = r.next_frame(&mut buf).ok()?;
        let n = (info.width * info.height) as usize;
        let ch = info.color_type.samples();
        let data = (0..n)
            .map(|i| {
                let p = &buf[i * ch..i * ch + ch];
                match ch {
                    1 | 2 => p[0],
                    _ => {
                        let a = if ch == 4 { p[3] as f32 / 255.0 } else { 1.0 };
                        let l = 0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32;
                        (l * a + 255.0 * (1.0 - a)).round() as u8
                    }
                }
            })
            .collect();
        Some(GrayImage { width: info.width, height: info.height, data })
    }

    /// Image RVB (3 canaux) pour les moteurs qui l'attendent.
    pub fn to_rgb(&self) -> Vec<u8> {
        self.data.iter().flat_map(|&v| [v, v, v]).collect()
    }

    /// Redimensionnement bilinéaire.
    pub fn resize(&self, w: u32, h: u32) -> GrayImage {
        let mut out = GrayImage::white(w.max(1), h.max(1));
        let sx = self.width as f32 / out.width as f32;
        let sy = self.height as f32 / out.height as f32;
        for y in 0..out.height {
            for x in 0..out.width {
                // Moyenne par zone quand on réduit fortement (évite le crénelage des traits fins).
                let fx0 = x as f32 * sx;
                let fy0 = y as f32 * sy;
                let (fx1, fy1) = (fx0 + sx, fy0 + sy);
                let v = if sx > 1.5 || sy > 1.5 {
                    let (ix0, iy0) = (fx0 as u32, fy0 as u32);
                    let (ix1, iy1) = ((fx1.ceil() as u32).min(self.width), (fy1.ceil() as u32).min(self.height));
                    let mut acc = 0u32;
                    let mut n = 0u32;
                    for yy in iy0..iy1.max(iy0 + 1).min(self.height) {
                        for xx in ix0..ix1.max(ix0 + 1).min(self.width) {
                            acc += self.get(xx, yy) as u32;
                            n += 1;
                        }
                    }
                    (acc / n.max(1)) as u8
                } else {
                    let cx = (fx0 + 0.5 * sx - 0.5).clamp(0.0, (self.width - 1) as f32);
                    let cy = (fy0 + 0.5 * sy - 0.5).clamp(0.0, (self.height - 1) as f32);
                    let (x0, y0) = (cx.floor() as u32, cy.floor() as u32);
                    let (x1, y1) = ((x0 + 1).min(self.width - 1), (y0 + 1).min(self.height - 1));
                    let (tx, ty) = (cx - x0 as f32, cy - y0 as f32);
                    let a = self.get(x0, y0) as f32 * (1.0 - tx) + self.get(x1, y0) as f32 * tx;
                    let b = self.get(x0, y1) as f32 * (1.0 - tx) + self.get(x1, y1) as f32 * tx;
                    (a * (1.0 - ty) + b * ty).round() as u8
                };
                out.data[(y * out.width + x) as usize] = v;
            }
        }
        out
    }

    /// Image `w × h` où celle-ci est réduite (proportions gardées) et centrée sur fond blanc.
    pub fn fit_into(&self, w: u32, h: u32) -> GrayImage {
        let k = (w as f32 / self.width as f32).min(h as f32 / self.height as f32);
        let (nw, nh) = (((self.width as f32 * k).round() as u32).clamp(1, w), ((self.height as f32 * k).round() as u32).clamp(1, h));
        let small = self.resize(nw, nh);
        let mut out = GrayImage::white(w, h);
        let (ox, oy) = ((w - nw) / 2, (h - nh) / 2);
        for y in 0..nh {
            for x in 0..nw {
                out.data[((y + oy) * w + x + ox) as usize] = small.get(x, y);
            }
        }
        out
    }
}

/// Réglages du rendu.
#[derive(Clone, Copy, Debug)]
pub struct RasterOptions {
    /// Hauteur cible de la ligne d'écriture (px) : l'échelle est `target / hauteur de ligne`.
    pub line_px: f32,
    /// Épaisseur du trait (× hauteur de ligne en px) ; bornée à [1,5 ; 6] px.
    pub stroke: f32,
    /// Marge autour de l'encre (× hauteur de ligne en px).
    pub margin: f32,
    /// Largeur maximale de l'image (px) : au-delà, l'échelle est réduite.
    pub max_width: u32,
}

impl Default for RasterOptions {
    fn default() -> Self {
        RasterOptions { line_px: 64.0, stroke: 0.07, margin: 0.35, max_width: 4096 }
    }
}

fn draw_segment(img: &mut GrayImage, cov: &mut [f32], a: (f32, f32), b: (f32, f32), r: f32) {
    let (x0, x1) = ((a.0.min(b.0) - r - 1.0).floor().max(0.0) as i32, (a.0.max(b.0) + r + 1.0).ceil().min(img.width as f32 - 1.0) as i32);
    let (y0, y1) = ((a.1.min(b.1) - r - 1.0).floor().max(0.0) as i32, (a.1.max(b.1) + r + 1.0).ceil().min(img.height as f32 - 1.0) as i32);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let t = if len2 > 0.0 { (((px - a.0) * dx + (py - a.1) * dy) / len2).clamp(0.0, 1.0) } else { 0.0 };
            let (qx, qy) = (a.0 + t * dx - px, a.1 + t * dy - py);
            let d = (qx * qx + qy * qy).sqrt();
            let c = (r + 0.5 - d).clamp(0.0, 1.0);
            let k = (y as u32 * img.width + x as u32) as usize;
            if c > cov[k] {
                cov[k] = c;
            }
        }
    }
}

/// Rend `strokes[indices]` (toute la liste si `indices` est vide) ; renvoie l'image et la
/// transformation page → image (`(échelle, origine x, origine y)`).
pub fn render(strokes: &[InkStroke], indices: &[usize], line_height: f32, opt: &RasterOptions) -> (GrayImage, (f32, f32, f32)) {
    let all: Vec<usize> = if indices.is_empty() { (0..strokes.len()).collect() } else { indices.to_vec() };
    let mut bb = BBox::EMPTY;
    for &i in &all {
        let b = strokes[i].bbox();
        if !b.is_empty() {
            bb = bb.union(&b);
        }
    }
    if bb.is_empty() {
        return (GrayImage::white(1, 1), (1.0, 0.0, 0.0));
    }
    let mut scale = opt.line_px / line_height.max(1.0);
    let margin_px = opt.margin * opt.line_px;
    let w = bb.width() * scale + 2.0 * margin_px;
    if w > opt.max_width as f32 {
        scale *= (opt.max_width as f32 - 2.0 * margin_px).max(16.0) / (bb.width() * scale).max(1.0);
    }
    let (w, h) = ((bb.width() * scale + 2.0 * margin_px).ceil() as u32 + 1, (bb.height() * scale + 2.0 * margin_px).ceil() as u32 + 1);
    let mut img = GrayImage::white(w.max(1), h.max(1));
    let mut cov = vec![0f32; (img.width * img.height) as usize];
    let r = (opt.stroke * opt.line_px * 0.5).clamp(0.75, 3.0);
    let ox = bb.x0 - margin_px / scale;
    let oy = bb.y0 - margin_px / scale;
    let map = |x: f32, y: f32| ((x - ox) * scale, (y - oy) * scale);
    for &i in &all {
        let pts = &strokes[i].points;
        if pts.len() == 1 {
            let p = map(pts[0].x, pts[0].y);
            draw_segment(&mut img, &mut cov, p, p, r);
        }
        for w2 in pts.windows(2) {
            draw_segment(&mut img, &mut cov, map(w2[0].x, w2[0].y), map(w2[1].x, w2[1].y), r);
        }
    }
    for (p, c) in img.data.iter_mut().zip(cov) {
        *p = (255.0 * (1.0 - c)).round() as u8;
    }
    (img, (scale, ox, oy))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::sid;

    #[test]
    fn renders_and_roundtrips_png() {
        let s = vec![InkStroke::from_xy(sid(1), &[(0.0, 0.0), (20.0, 10.0)])];
        let (img, (scale, _, _)) = render(&s, &[], 10.0, &RasterOptions::default());
        assert!(scale > 1.0);
        assert!(img.data.iter().any(|&v| v < 50));
        let back = GrayImage::from_png(&img.to_png()).unwrap();
        assert_eq!(back, img);
        let f = img.fit_into(384, 384);
        assert_eq!((f.width, f.height), (384, 384));
    }
}
