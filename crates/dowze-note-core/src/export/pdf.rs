//! Export PDF vectoriel avec `pdf-writer` : fond de papier, pages PDF/images
//! importées, encre (contours remplis), surligneur translucide, texte
//! (Helvetica, WinAnsi) et images JPEG/PNG.

use crate::color::Color;
use crate::ink::{outline, StrokeRender};
use crate::model::{Asset, Element, InkKind, Note};
use crate::paper::PatternPrim;
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect as PRect, Ref, Str};
use std::collections::BTreeMap;

/// Découpe un texte en lignes selon une largeur approximative (Helvetica ≈ 0,52 em).
pub fn wrap_text(text: &str, font_size: f32, width: f32) -> Vec<String> {
    let max_chars = ((width - 8.0) / (font_size * 0.52)).max(4.0) as usize;
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let candidate_len = line.chars().count() + word.chars().count() + usize::from(!line.is_empty());
            if candidate_len > max_chars && !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        out.push(line);
    }
    out
}

/// Encodage WinAnsi (Latin-1 + quelques signes) pour les polices standard.
fn win_ansi(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| match c {
            '€' => 0x80,
            '‘' => 0x91,
            '’' => 0x92,
            '“' => 0x93,
            '”' => 0x94,
            '•' => 0x95,
            '–' => 0x96,
            '—' => 0x97,
            'œ' => 0x9c,
            'Œ' => 0x8c,
            '…' => 0x85,
            c if (c as u32) < 256 => c as u8,
            _ => b'?',
        })
        .collect()
}

struct DecodedImage {
    width: u32,
    height: u32,
    data: Vec<u8>,
    filter: Filter,
    alpha: Option<Vec<u8>>,
    gray: bool,
}

fn jpeg_size(b: &[u8]) -> Option<(u32, u32, u8)> {
    let mut i = 2;
    while i + 9 < b.len() {
        if b[i] != 0xFF {
            i += 1;
            continue;
        }
        let m = b[i + 1];
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        if (0xC0..=0xCF).contains(&m) && m != 0xC4 && m != 0xC8 && m != 0xCC {
            let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as u32;
            let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as u32;
            return Some((w, h, b[i + 9]));
        }
        i += 2 + len;
    }
    None
}

fn decode_image(a: &Asset) -> Option<DecodedImage> {
    let bytes = a.bytes();
    if a.mime.contains("jpeg") || a.mime.contains("jpg") || bytes.starts_with(&[0xFF, 0xD8]) {
        let (w, h, comps) = jpeg_size(&bytes)?;
        return Some(DecodedImage { width: w, height: h, data: bytes, filter: Filter::DctDecode, alpha: None, gray: comps == 1 });
    }
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
        dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = dec.read_info().ok()?;
        let mut buf = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buf).ok()?;
        buf.truncate(info.buffer_size());
        let (w, h) = (info.width, info.height);
        let (rgb, alpha) = match info.color_type {
            png::ColorType::Rgba => {
                let mut rgb = Vec::with_capacity((w * h * 3) as usize);
                let mut al = Vec::with_capacity((w * h) as usize);
                for px in buf.chunks_exact(4) {
                    rgb.extend_from_slice(&px[..3]);
                    al.push(px[3]);
                }
                (rgb, Some(al))
            }
            png::ColorType::Rgb => (buf, None),
            png::ColorType::GrayscaleAlpha => {
                let mut rgb = Vec::with_capacity((w * h * 3) as usize);
                let mut al = Vec::with_capacity((w * h) as usize);
                for px in buf.chunks_exact(2) {
                    rgb.extend_from_slice(&[px[0], px[0], px[0]]);
                    al.push(px[1]);
                }
                (rgb, Some(al))
            }
            png::ColorType::Grayscale => (buf.iter().flat_map(|g| [*g, *g, *g]).collect(), None),
            png::ColorType::Indexed => return None,
        };
        let data = miniz_oxide::deflate::compress_to_vec_zlib(&rgb, 6);
        let alpha = alpha.map(|a| miniz_oxide::deflate::compress_to_vec_zlib(&a, 6));
        return Some(DecodedImage { width: w, height: h, data, filter: Filter::FlateDecode, alpha, gray: false });
    }
    None
}

struct Alloc(i32);
impl Alloc {
    fn next(&mut self) -> Ref {
        self.0 += 1;
        Ref::new(self.0)
    }
}

fn fill_poly(c: &mut Content, poly: &[[f32; 2]]) {
    if poly.len() < 3 {
        return;
    }
    // Quadratiques par points milieux converties en cubiques.
    let n = poly.len();
    let mid = |a: [f32; 2], b: [f32; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let mut cur = mid(poly[0], poly[1]);
    c.move_to(cur[0], cur[1]);
    for i in 1..=n {
        let ctrl = poly[i % n];
        let end = mid(ctrl, poly[(i + 1) % n]);
        let c1 = [cur[0] + 2.0 / 3.0 * (ctrl[0] - cur[0]), cur[1] + 2.0 / 3.0 * (ctrl[1] - cur[1])];
        let c2 = [end[0] + 2.0 / 3.0 * (ctrl[0] - end[0]), end[1] + 2.0 / 3.0 * (ctrl[1] - end[1])];
        c.cubic_to(c1[0], c1[1], c2[0], c2[1], end[0], end[1]);
        cur = end;
    }
    c.close_path();
    c.fill_nonzero();
}

fn set_fill(c: &mut Content, col: Color) {
    let (r, g, b) = col.unit();
    c.set_fill_rgb(r, g, b);
}
fn set_stroke(c: &mut Content, col: Color) {
    let (r, g, b) = col.unit();
    c.set_stroke_rgb(r, g, b);
}

/// Produit un PDF multipage de la note.
pub fn note_to_pdf(note: &Note) -> Vec<u8> {
    let mut pdf = Pdf::new();
    let mut ids = Alloc(0);
    let catalog = ids.next();
    let tree = ids.next();
    let font = ids.next();
    let font_bold = ids.next();
    let info = ids.next();

    // Opacités utilisées (surligneur, crayon, couleurs alpha).
    let mut alphas: BTreeMap<u32, (Ref, Name<'static>)> = BTreeMap::new();
    let alpha_names: [&'static [u8]; 8] = [b"A0", b"A1", b"A2", b"A3", b"A4", b"A5", b"A6", b"A7"];

    // Images dédupliquées par asset.
    let mut images: BTreeMap<String, (Ref, Option<Ref>, String)> = BTreeMap::new();
    let mut image_objs: Vec<(Ref, Option<Ref>, DecodedImage)> = Vec::new();
    let mut register_image = |asset: &Asset, ids: &mut Alloc| -> Option<String> {
        if let Some((_, _, n)) = images.get(&asset.id) {
            return Some(n.clone());
        }
        let dec = decode_image(asset)?;
        let r = ids.next();
        let smask = dec.alpha.as_ref().map(|_| ids.next());
        let name = format!("Im{}", images.len());
        images.insert(asset.id.clone(), (r, smask, name.clone()));
        image_objs.push((r, smask, dec));
        Some(name)
    };

    let mut page_refs = Vec::new();
    let mut page_contents: Vec<(Ref, Ref, f32, f32, Vec<u8>, Vec<String>, Vec<u32>)> = Vec::new();

    for page in &note.pages {
        let (w, h) = (page.width(), page.height());
        let page_ref = ids.next();
        let content_ref = ids.next();
        page_refs.push(page_ref);
        let mut c = Content::new();
        let mut used_images = Vec::new();
        let mut used_alpha = Vec::new();
        // Repère haut-gauche (y vers le bas), comme l'éditeur.
        c.transform([1.0, 0.0, 0.0, -1.0, 0.0, h]);

        set_fill(&mut c, page.paper.color.fill());
        c.rect(0.0, 0.0, w, h);
        c.fill_nonzero();
        for prim in page.paper.pattern(w, h) {
            match prim {
                PatternPrim::Line { x1, y1, x2, y2, width, color } => {
                    set_stroke(&mut c, color);
                    c.set_line_width(width);
                    c.move_to(x1, y1);
                    c.line_to(x2, y2);
                    c.stroke();
                }
                PatternPrim::Dot { x, y, r, color } => {
                    set_fill(&mut c, color);
                    c.rect(x - r, y - r, 2.0 * r, 2.0 * r);
                    c.fill_nonzero();
                }
            }
        }

        #[allow(clippy::too_many_arguments)]
        let mut draw_image = |c: &mut Content, asset_id: &str, x: f32, y: f32, iw: f32, ih: f32, rot_deg: f32, crop: Option<crate::geometry::Rect>, ids: &mut Alloc, used: &mut Vec<String>| {
            if let Some(a) = note.assets.get(asset_id) {
                let (px_w, px_h) = (a.width.max(1) as f32, a.height.max(1) as f32);
                if let Some(name) = register_image(a, ids) {
                    c.save_state();
                    if rot_deg.abs() > 0.01 {
                        let (cx, cy) = (x + iw / 2.0, y + ih / 2.0);
                        let r = rot_deg.to_radians();
                        let (co, si) = (r.cos(), r.sin());
                        c.transform([1.0, 0.0, 0.0, 1.0, cx, cy]);
                        c.transform([co, si, -si, co, 0.0, 0.0]);
                        c.transform([1.0, 0.0, 0.0, 1.0, -cx, -cy]);
                    }
                    let (mut dx, mut dy, mut dw, mut dh) = (x, y, iw, ih);
                    if let Some(cr) = crop.filter(|cr| cr.w > 0.0 && cr.h > 0.0 && a.width > 0) {
                        c.rect(x, y, iw, ih);
                        c.clip_nonzero();
                        c.end_path();
                        let (sx, sy) = (iw / cr.w, ih / cr.h);
                        dw = px_w * sx;
                        dh = px_h * sy;
                        dx = x - cr.x * sx;
                        dy = y - cr.y * sy;
                    }
                    c.transform([dw, 0.0, 0.0, -dh, dx, dy + dh]);
                    c.x_object(Name(name.as_bytes()));
                    c.restore_state();
                    used.push(name);
                }
            }
        };

        if let Some(bg) = &page.background {
            draw_image(&mut c, &bg.asset, 0.0, 0.0, w, h, 0.0, None, &mut ids, &mut used_images);
        }

        for e in &page.elements {
            match e {
                Element::Stroke(s) => {
                    let op = (s.kind.opacity() * s.color.alpha_f32() * if s.revealed { 0.16 } else { 1.0 } * 100.0).round() as u32;
                    c.save_state();
                    if op < 100 {
                        let idx = alphas.len().min(7);
                        let entry = alphas.entry(op).or_insert_with(|| (ids.next(), Name(alpha_names[idx])));
                        c.set_parameters(entry.1);
                        used_alpha.push(op);
                    }
                    match crate::ink::render(s) {
                        StrokeRender::Fill { .. } => {
                            set_fill(&mut c, s.color);
                            fill_poly(&mut c, &outline(s));
                        }
                        StrokeRender::Line { width, dashed, square_caps, .. } => {
                            set_stroke(&mut c, s.color);
                            c.set_line_width(width);
                            c.set_line_cap(if square_caps { pdf_writer::types::LineCapStyle::ButtCap } else { pdf_writer::types::LineCapStyle::RoundCap });
                            c.set_line_join(pdf_writer::types::LineJoinStyle::RoundJoin);
                            if dashed {
                                c.set_dash_pattern([width * 2.5, width * 2.0], 0.0);
                            }
                            for (i, p) in s.points.iter().enumerate() {
                                if i == 0 {
                                    c.move_to(p.x, p.y);
                                } else {
                                    c.line_to(p.x, p.y);
                                }
                            }
                            if s.points.len() == 1 {
                                c.line_to(s.points[0].x + 0.01, s.points[0].y);
                            }
                            c.stroke();
                        }
                    }
                    c.restore_state();
                    let _ = InkKind::Pen;
                }
                Element::Image(i) => {
                    draw_image(&mut c, &i.asset, i.rect.x, i.rect.y, i.rect.w, i.rect.h, i.rotation, i.crop, &mut ids, &mut used_images);
                }
                Element::Text(t) => {
                    if let Some(bg) = t.background {
                        set_fill(&mut c, bg);
                        c.rect(t.rect.x, t.rect.y, t.rect.w, t.rect.h);
                        c.fill_nonzero();
                    }
                    set_fill(&mut c, t.color);
                    let fname = if t.bold { Name(b"F2") } else { Name(b"F1") };
                    for (li, line) in wrap_text(&t.text, t.font_size, t.rect.w).iter().enumerate() {
                        let y = t.rect.y + t.font_size * (1.0 + li as f32 * 1.3);
                        c.begin_text();
                        c.set_font(fname, t.font_size);
                        let skew = if t.italic { 0.2 } else { 0.0 };
                        c.set_text_matrix([1.0, 0.0, -skew, -1.0, t.rect.x + 4.0, y]);
                        c.show(Str(&win_ansi(line)));
                        c.end_text();
                        if t.underline {
                            set_stroke(&mut c, t.color);
                            c.set_line_width(t.font_size / 16.0);
                            let lw = line.chars().count() as f32 * t.font_size * 0.52;
                            c.move_to(t.rect.x + 4.0, y + 2.0);
                            c.line_to(t.rect.x + 4.0 + lw, y + 2.0);
                            c.stroke();
                        }
                    }
                }
            }
        }
        page_contents.push((page_ref, content_ref, w, h, c.finish().to_vec(), used_images, used_alpha));
    }

    pdf.catalog(catalog).pages(tree);
    pdf.pages(tree).kids(page_refs.iter().copied()).count(page_refs.len() as i32);
    pdf.type1_font(font).base_font(Name(b"Helvetica")).encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.type1_font(font_bold).base_font(Name(b"Helvetica-Bold")).encoding_predefined(Name(b"WinAnsiEncoding"));
    pdf.document_info(info).title(pdf_writer::TextStr(&note.title)).creator(pdf_writer::TextStr("Dowze Note"));

    for (page_ref, content_ref, w, h, content, _used_img, _used_alpha) in &page_contents {
        let mut page = pdf.page(*page_ref);
        page.media_box(PRect::new(0.0, 0.0, *w, *h));
        page.parent(tree);
        page.contents(*content_ref);
        {
            let mut res = page.resources();
            {
                let mut fonts = res.fonts();
                fonts.pair(Name(b"F1"), font);
                fonts.pair(Name(b"F2"), font_bold);
            }
            if !images.is_empty() {
                let mut xo = res.x_objects();
                for (r, _, name) in images.values() {
                    xo.pair(Name(name.as_bytes()), *r);
                }
            }
            if !alphas.is_empty() {
                let mut gs = res.ext_g_states();
                for (r, name) in alphas.values() {
                    gs.pair(*name, *r);
                }
            }
        }
        page.finish();
        pdf.stream(*content_ref, content);
    }

    for (op, (r, _)) in &alphas {
        let a = *op as f32 / 100.0;
        pdf.ext_graphics(*r).non_stroking_alpha(a).stroking_alpha(a);
    }

    for (r, smask, img) in &image_objs {
        let mut x = pdf.image_xobject(*r, &img.data);
        x.filter(img.filter);
        x.width(img.width as i32);
        x.height(img.height as i32);
        if img.gray {
            x.color_space().device_gray();
        } else {
            x.color_space().device_rgb();
        }
        x.bits_per_component(8);
        if let Some(m) = smask {
            x.s_mask(*m);
        }
        x.finish();
        if let (Some(m), Some(alpha)) = (smask, &img.alpha) {
            let mut s = pdf.image_xobject(*m, alpha);
            s.filter(Filter::FlateDecode);
            s.width(img.width as i32);
            s.height(img.height as i32);
            s.color_space().device_gray();
            s.bits_per_component(8);
            s.finish();
        }
    }

    pdf.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Point;
    use crate::model::*;
    use crate::paper::{Paper, PaperStyle};

    #[test]
    fn pdf_has_pages() {
        let mut n = Note::new("Test é", Paper { style: PaperStyle::Grid, ..Default::default() }, 0);
        let mut s = Stroke::new(InkKind::Pen, Color::BLACK, 2.0);
        s.points = (0..20).map(|i| Point::with_pressure(i as f32 * 5.0, 100.0, 0.4)).collect();
        n.pages[0].elements.push(Element::Stroke(s.clone()));
        let mut hl = s.clone();
        hl.kind = InkKind::Highlighter;
        n.pages[0].elements.push(Element::Stroke(hl));
        let mut t = TextBox::new(50.0, 50.0);
        t.text = "Bonjour à tous — énoncé".into();
        n.pages[0].elements.push(Element::Text(t));
        n.pages.push(Page::new(Paper::default()));
        let bytes = note_to_pdf(&n);
        let s = String::from_utf8_lossy(&bytes);
        assert!(s.starts_with("%PDF-"));
        assert!(s.contains("/Count 2"));
    }

    #[test]
    fn wraps() {
        assert!(wrap_text("un deux trois quatre cinq six sept huit neuf dix", 16.0, 80.0).len() > 2);
    }
}
