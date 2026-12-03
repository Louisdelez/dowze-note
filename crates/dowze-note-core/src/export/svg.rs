use crate::ink::stroke_svg;
use crate::model::{Element, Note, Page};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Document SVG autonome d'une page (médias intégrés en data URL).
pub fn page_to_svg(note: &Note, page: &Page) -> String {
    let (w, h) = (page.width(), page.height());
    let mut s = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 {w} {h}" width="{w}" height="{h}">"#
    );
    s.push_str(&page.paper.svg_background(w, h));
    if let Some(bg) = &page.background {
        if let Some(a) = note.assets.get(&bg.asset) {
            s.push_str(&format!(r#"<image href="{}" x="0" y="0" width="{w}" height="{h}" preserveAspectRatio="xMidYMid meet"/>"#, a.data_url()));
        }
    }
    for e in &page.elements {
        match e {
            Element::Stroke(st) => s.push_str(&stroke_svg(st)),
            Element::Image(i) => {
                if let Some(a) = note.assets.get(&i.asset) {
                    let (cx, cy) = i.rect.center();
                    s.push_str(&format!(
                        r#"<image href="{}" x="{}" y="{}" width="{}" height="{}" transform="rotate({} {cx} {cy})" preserveAspectRatio="none"/>"#,
                        a.data_url(),
                        i.rect.x,
                        i.rect.y,
                        i.rect.w,
                        i.rect.h,
                        i.rotation
                    ));
                }
            }
            Element::Text(t) => {
                if let Some(bg) = t.background {
                    s.push_str(&format!(
                        r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#,
                        t.rect.x, t.rect.y, t.rect.w, t.rect.h, bg.to_hex()
                    ));
                }
                let weight = if t.bold { "bold" } else { "normal" };
                let style = if t.italic { "italic" } else { "normal" };
                let deco = if t.underline { "underline" } else { "none" };
                for (li, line) in super::pdf::wrap_text(&t.text, t.font_size, t.rect.w).iter().enumerate() {
                    let y = t.rect.y + t.font_size * (1.0 + li as f32 * 1.3);
                    s.push_str(&format!(
                        r#"<text x="{}" y="{y}" font-family="{}" font-size="{}" font-weight="{weight}" font-style="{style}" text-decoration="{deco}" fill="{}">{}</text>"#,
                        t.rect.x + 4.0,
                        esc(&t.font),
                        t.font_size,
                        t.color.to_hex(),
                        esc(line)
                    ));
                }
            }
        }
    }
    s.push_str("</svg>");
    s
}

/// Vignette SVG légère de la première page : traits simplifiés, texte en
/// barres grises, fond de page importé omis (trop lourd).
pub fn thumbnail_svg(note: &Note) -> String {
    let Some(page) = note.pages.first() else { return String::new() };
    let (w, h) = (page.width(), page.paper.dimensions().1);
    let mut s = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" preserveAspectRatio="xMidYMin slice">"#);
    s.push_str(&page.paper.svg_background(w, h));
    if page.background.is_some() {
        s.push_str(&format!(r##"<rect x="24" y="24" width="{}" height="{}" fill="none" stroke="#c7cbd3" stroke-width="2"/>"##, w - 48.0, h - 48.0));
    }
    for e in &page.elements {
        if s.len() > 48_000 {
            break;
        }
        match e {
            Element::Stroke(st) => {
                if st.points.first().map(|p| p.y > h).unwrap_or(true) {
                    continue;
                }
                let mut simp = st.clone();
                simp.points = crate::geometry::simplify(&st.points, 0.8);
                s.push_str(&crate::ink::stroke_svg(&simp));
            }
            Element::Text(t) => {
                let lines = super::pdf::wrap_text(&t.text, t.font_size, t.rect.w);
                for (i, l) in lines.iter().enumerate().take(12) {
                    let lw = (l.chars().count() as f32 * t.font_size * 0.5).min(t.rect.w);
                    let y = t.rect.y + t.font_size * (0.4 + i as f32 * 1.3);
                    s.push_str(&format!(r##"<rect x="{}" y="{y}" width="{lw}" height="{}" rx="2" fill="#9aa1ad"/>"##, t.rect.x + 4.0, t.font_size * 0.6));
                }
            }
            Element::Image(i) => s.push_str(&format!(
                r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#dfe3ea"/>"##,
                i.rect.x, i.rect.y, i.rect.w, i.rect.h
            )),
        }
    }
    s.push_str("</svg>");
    s
}
