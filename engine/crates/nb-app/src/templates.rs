//! Modèles de page de Dowze Note, **dessinés par nous** : agendas, prise de notes Cornell, portées,
//! listes de tâches, grilles techniques, carnet à points, storyboard, calendrier mensuel,
//! hexagones, frise.
//!
//! Chaque modèle est un PDF vectoriel d'une page écrit à la main (flux de contenu : traits,
//! rectangles, cercles en Bézier, libellés en Helvetica), à la taille et l'orientation demandées,
//! avec une couleur d'accent. Appliqué à une note, il devient le fond PDF d'une page (nouvelle
//! page en fin de note, ou fond remplacé d'une page existante).

use std::fmt::Write as _;

use crate::types::{Color, PageSize};

/// Entrée du catalogue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateInfo {
    /// Identifiant stable.
    pub id: &'static str,
    /// Nom affiché.
    pub name: &'static str,
    /// Catégorie (regroupement du sélecteur).
    pub category: &'static str,
}

impl TemplateInfo {
    /// Clé du catalogue (`nb-i18n`) du nom (`template-<id>`, ou `template-…` d'origine).
    pub fn name_key(&self) -> &'static str {
        match self.id {
            "semaine" => "template-week",
            "journee" => "template-day",
            "taches" => "template-todo",
            "mois" => "template-month",
            "cornell" => "template-cornell",
            "frise" => "template-timeline",
            "portees" => "template-music",
            "tablature" => "template-tablature",
            "millimetre" => "template-engineering",
            "points" => "template-dot-grid",
            "hexagones" => "template-hexagons",
            "storyboard" => "template-storyboard",
            _ => "",
        }
    }

    /// Clé de la catégorie.
    pub fn category_key(&self) -> &'static str {
        match self.category {
            "Organisation" => "template-category-organization",
            "Études" => "template-category-study",
            "Musique" => "template-category-music",
            "Grilles" => "template-category-grids",
            "Créatif" => "template-category-creative",
            _ => "",
        }
    }

    /// Nom dans la langue de l'interface (`name` reste le nom français d'origine).
    pub fn name_text(&self) -> String {
        match self.name_key() {
            "" => self.name.to_string(),
            k => crate::i18n::t(k),
        }
    }

    /// Catégorie dans la langue de l'interface.
    pub fn category_text(&self) -> String {
        match self.category_key() {
            "" => self.category.to_string(),
            k => crate::i18n::t(k),
        }
    }
}

/// Catalogue des modèles.
pub fn catalog() -> Vec<TemplateInfo> {
    const T: &[(&str, &str, &str)] = &[
        ("semaine", "Semaine", "Organisation"),
        ("journee", "Journée", "Organisation"),
        ("taches", "Liste de tâches", "Organisation"),
        ("mois", "Calendrier du mois", "Organisation"),
        ("cornell", "Notes Cornell", "Études"),
        ("frise", "Frise chronologique", "Études"),
        ("portees", "Portées musicales", "Musique"),
        ("tablature", "Tablature (6 cordes)", "Musique"),
        ("millimetre", "Grille technique", "Grilles"),
        ("points", "Carnet à points", "Grilles"),
        ("hexagones", "Hexagones", "Grilles"),
        ("storyboard", "Storyboard", "Créatif"),
    ];
    T.iter().map(|(id, name, category)| TemplateInfo { id, name, category }).collect()
}

/// PDF d'une page du modèle `id` (`None` si l'identifiant est inconnu).
pub fn template_pdf(id: &str, size: PageSize, landscape: bool, accent: Color) -> Option<Vec<u8>> {
    let (mut w, mut h) = size.points();
    if landscape {
        std::mem::swap(&mut w, &mut h);
    }
    let mut c = Canvas::new(w, h, accent);
    match id {
        "semaine" => week(&mut c),
        "journee" => day(&mut c),
        "taches" => todo(&mut c),
        "mois" => month(&mut c),
        "cornell" => cornell(&mut c),
        "frise" => timeline(&mut c),
        "portees" => staves(&mut c),
        "tablature" => tablature(&mut c),
        "millimetre" => engineering(&mut c),
        "points" => dots(&mut c),
        "hexagones" => hexagons(&mut c),
        "storyboard" => storyboard(&mut c),
        _ => return None,
    }
    Some(c.finish())
}

/// Modèle choisi : identifiant, format, orientation, couleur d'accent.
#[derive(Clone, Debug, PartialEq)]
pub struct TemplateChoice {
    pub id: String,
    pub size: PageSize,
    pub landscape: bool,
    pub accent: Color,
}

/// Applique un modèle à la note ouverte : nouvelle page en fin de note (`page = None`) ou fond
/// remplacé de la page `page`. Une étape d'annulation. Renvoie le rang de la page.
#[cfg(feature = "pdf")]
pub fn apply_template(svc: &crate::pdf::PdfService, ed: &mut crate::EditorController, store: &dyn crate::store::LibraryStore, t: &TemplateChoice, page: Option<usize>) -> Result<usize, String> {
    use nb_pdf::import::{page_runs, paste_background, paste_background_as_page, prepare, run_background, ImportOptions};
    let id = t.id.as_str();
    let bytes = template_pdf(id, t.size, t.landscape, t.accent).ok_or("modèle inconnu")?;
    let name = catalog().into_iter().find(|t| t.id == id).map(|t| t.name).unwrap_or(id);
    let opts = ImportOptions::default();
    let pdf = prepare(&*svc.backend, bytes.into(), &format!("{name}.pdf"), None, &opts).map_err(|e| e.to_string())?;
    store.put_asset(&pdf.bytes, "application/pdf").map_err(|e| e.to_string())?;
    svc.assets.insert(pdf.bytes.clone());
    let run = page_runs(&*pdf.doc, &opts).map_err(|e| e.to_string())?.into_iter().next().ok_or_else(|| crate::i18n::t("template-empty"))?;
    let bg = run_background(&pdf.meta, 1, &run, &opts);
    ed.close_group();
    let index = match page {
        Some(i) => {
            let pid = ed.pages.get(i).ok_or("page inconnue")?.id;
            paste_background(&mut ed.note, &[pid], &bg);
            i
        }
        None => {
            let after = ed.note.state().page_count().checked_sub(1);
            paste_background_as_page(&mut ed.note, after, &bg);
            ed.note.state().page_count() - 1
        }
    };
    ed.refresh_pages();
    ed.bump();
    Ok(index)
}

/// Aperçu RGBA (non prémultiplié) d'un modèle, `width_px` de large, pour le catalogue.
#[cfg(feature = "pdf")]
pub fn template_preview(svc: &crate::pdf::PdfService, t: &TemplateChoice, width_px: u32) -> Option<(u32, u32, Vec<u8>)> {
    use nb_pdf::import::{page_runs, prepare, run_background, ImportOptions};
    let bytes = template_pdf(&t.id, t.size, t.landscape, t.accent)?;
    let opts = ImportOptions::default();
    let pdf = prepare(&*svc.backend, bytes.into(), "aperçu.pdf", None, &opts).ok()?;
    let run = page_runs(&*pdf.doc, &opts).ok()?.into_iter().next()?;
    let bg = run_background(&pdf.meta, 1, &run, &opts);
    let src = nb_pdf::tiles::TileSource::for_page(pdf.doc.clone(), 0, &bg, nb_pdf::night::Inversion::None).ok()?;
    let scale = width_px as f32 / bg.size.width.max(1.0);
    let bmp = src.render_page(scale, &nb_pdf::CancelToken::default()).ok()?;
    let mut px = bmp.data;
    for c in px.chunks_exact_mut(4) {
        let a = c[3] as u32;
        if a > 0 && a < 255 {
            for v in &mut c[..3] {
                *v = ((*v as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    Some((bmp.width, bmp.height, px))
}

// ------------------------------------------------------------------ dessin

/// Flux de contenu PDF, coordonnées en points depuis le **coin haut-gauche** (y vers le bas).
struct Canvas {
    w: f32,
    h: f32,
    accent: (f32, f32, f32),
    ops: String,
}

/// Gris des traits secondaires.
const LIGHT: (f32, f32, f32) = (0.80, 0.82, 0.86);
/// Gris des libellés.
const TEXT: (f32, f32, f32) = (0.42, 0.44, 0.48);
/// Marge extérieure.
const M: f32 = 36.0;

impl Canvas {
    fn new(w: f32, h: f32, accent: Color) -> Self {
        let a = accent.0;
        let ch = |s: u32| ((a >> s) & 0xff) as f32 / 255.0;
        Canvas { w, h, accent: (ch(24), ch(16), ch(8)), ops: String::new() }
    }

    fn y(&self, y: f32) -> f32 {
        self.h - y
    }

    fn stroke_color(&mut self, c: (f32, f32, f32), width: f32) {
        let _ = writeln!(self.ops, "{:.3} {:.3} {:.3} RG {width:.2} w", c.0, c.1, c.2);
    }

    fn fill_color(&mut self, c: (f32, f32, f32)) {
        let _ = writeln!(self.ops, "{:.3} {:.3} {:.3} rg", c.0, c.1, c.2);
    }

    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        let _ = writeln!(self.ops, "{x0:.2} {:.2} m {x1:.2} {:.2} l S", self.y(y0), self.y(y1));
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, fill: bool) {
        let _ = writeln!(self.ops, "{x:.2} {:.2} {w:.2} {h:.2} re {}", self.y(y + h), if fill { "f" } else { "S" });
    }

    /// Rectangle aux coins arrondis (rayon `r`).
    fn round_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        let k = 0.5523 * r;
        let (x1, y1) = (x + w, y + h);
        let p = |s: &Self, px: f32, py: f32| format!("{px:.2} {:.2}", s.y(py));
        let mut o = String::new();
        let _ = writeln!(o, "{} m", p(self, x + r, y));
        let _ = writeln!(o, "{} l", p(self, x1 - r, y));
        let _ = writeln!(o, "{} {} {} c", p(self, x1 - r + k, y), p(self, x1, y + r - k), p(self, x1, y + r));
        let _ = writeln!(o, "{} l", p(self, x1, y1 - r));
        let _ = writeln!(o, "{} {} {} c", p(self, x1, y1 - r + k), p(self, x1 - r + k, y1), p(self, x1 - r, y1));
        let _ = writeln!(o, "{} l", p(self, x + r, y1));
        let _ = writeln!(o, "{} {} {} c", p(self, x + r - k, y1), p(self, x, y1 - r + k), p(self, x, y1 - r));
        let _ = writeln!(o, "{} l", p(self, x, y + r));
        let _ = writeln!(o, "{} {} {} c h S", p(self, x, y + r - k), p(self, x + r - k, y), p(self, x + r, y));
        self.ops.push_str(&o);
    }

    /// Disque (rempli) ou cercle.
    fn circle(&mut self, cx: f32, cy: f32, r: f32, fill: bool) {
        let k = 0.5523 * r;
        let cy = self.y(cy);
        let _ = writeln!(
            self.ops,
            "{:.2} {cy:.2} m {:.2} {:.2} {:.2} {:.2} {cx:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {cy:.2} c {:.2} {:.2} {:.2} {:.2} {cx:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {cy:.2} c h {}",
            cx + r,
            cx + r,
            cy + k,
            cx + k,
            cy + r,
            cy + r,
            cx - k,
            cy + r,
            cx - r,
            cy + k,
            cx - r,
            cx - r,
            cy - k,
            cx - k,
            cy - r,
            cy - r,
            cx + k,
            cy - r,
            cx + r,
            cy - k,
            cx + r,
            if fill { "f" } else { "S" }
        );
    }

    /// Libellé (Helvetica, `size` pt) dont la ligne de base est à `y`.
    fn text(&mut self, x: f32, y: f32, size: f32, s: &str, color: (f32, f32, f32)) {
        self.fill_color(color);
        let _ = writeln!(self.ops, "BT /F1 {size:.1} Tf {x:.2} {:.2} Td ({}) Tj ET", self.y(y), pdf_string(s));
    }

    /// Fichier PDF complet (une page).
    fn finish(self) -> Vec<u8> {
        let content = self.ops;
        let objs = [
            "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
            "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_string(),
            format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>", self.w, self.h),
            format!("<< /Length {} >>\nstream\n{content}endstream", content.len()),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_string(),
        ];
        let mut out: Vec<u8> = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
        let mut offs = Vec::new();
        for (i, o) in objs.iter().enumerate() {
            offs.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
        }
        let xref = out.len();
        let mut tail = format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1);
        for o in offs {
            let _ = writeln!(tail, "{o:010} 00000 n ");
        }
        let _ = write!(tail, "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1);
        out.extend_from_slice(tail.as_bytes());
        out
    }
}

/// Chaîne PDF littérale en WinAnsi (accents latins), caractères spéciaux échappés.
fn pdf_string(s: &str) -> String {
    let mut out = String::new();
    for ch in s.chars() {
        match ch {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            c if (c as u32) < 0x80 => out.push(c),
            c if (c as u32) <= 0xff => {
                let _ = write!(out, "\\{:03o}", c as u32);
            }
            '—' => out.push_str("\\227"),
            '’' => out.push_str("\\222"),
            _ => out.push('?'),
        }
    }
    out
}

/// Bandeau de titre : libellé, filet d'accent et champ « date ».
fn header(c: &mut Canvas, title: &str) -> f32 {
    let acc = c.accent;
    c.text(M, M + 16.0, 16.0, title, acc);
    c.text(c.w - M - 120.0, M + 16.0, 9.0, "Date", TEXT);
    c.stroke_color(LIGHT, 0.6);
    c.line(c.w - M - 96.0, M + 17.0, c.w - M, M + 17.0);
    c.stroke_color(acc, 1.6);
    c.line(M, M + 26.0, c.w - M, M + 26.0);
    M + 40.0
}

/// Lignes horizontales régulières dans un cadre.
fn ruled(c: &mut Canvas, x: f32, y0: f32, w: f32, y1: f32, step: f32) {
    c.stroke_color(LIGHT, 0.5);
    let mut y = y0 + step;
    while y < y1 - 1.0 {
        c.line(x, y, x + w, y);
        y += step;
    }
}

fn checkbox(c: &mut Canvas, x: f32, y: f32, s: f32) {
    let acc = c.accent;
    c.stroke_color(acc, 0.9);
    c.round_rect(x, y, s, s, 2.0);
}

fn week(c: &mut Canvas) {
    let top = header(c, "Ma semaine");
    let days = ["Lundi", "Mardi", "Mercredi", "Jeudi", "Vendredi", "Samedi", "Dimanche", "Notes"];
    let (cols, rows) = if c.w > c.h { (4, 2) } else { (2, 4) };
    let gap = 10.0;
    let cw = (c.w - 2.0 * M - gap * (cols - 1) as f32) / cols as f32;
    let ch = (c.h - M - top - gap * (rows - 1) as f32) / rows as f32;
    for (i, d) in days.iter().enumerate() {
        let (col, row) = (i % cols, i / cols);
        let (x, y) = (M + col as f32 * (cw + gap), top + row as f32 * (ch + gap));
        c.stroke_color(LIGHT, 0.8);
        c.round_rect(x, y, cw, ch, 6.0);
        let acc = c.accent;
        c.fill_color(acc);
        c.circle(x + 12.0, y + 14.0, 3.0, true);
        c.text(x + 20.0, y + 18.0, 10.0, d, TEXT);
        ruled(c, x + 8.0, y + 24.0, cw - 16.0, y + ch - 4.0, 20.0);
    }
}

fn day(c: &mut Canvas) {
    let top = header(c, "Ma journée");
    let split = M + (c.w - 2.0 * M) * 0.58;
    // Heures 7 h – 21 h.
    let n = 15;
    let step = (c.h - M - top) / n as f32;
    for i in 0..n {
        let y = top + i as f32 * step;
        c.text(M, y + 12.0, 8.0, &format!("{} h", 7 + i), TEXT);
        c.stroke_color(LIGHT, 0.5);
        c.line(M + 30.0, y + step, split - 12.0, y + step);
        c.stroke_color(LIGHT, 0.3);
        c.line(M + 30.0, y + step * 0.5, split - 12.0, y + step * 0.5);
    }
    let acc = c.accent;
    c.stroke_color(acc, 1.0);
    c.line(M + 28.0, top, M + 28.0, c.h - M);
    // Colonne de droite : priorités, à faire, notes.
    let x = split + 4.0;
    let w = c.w - M - x;
    c.text(x, top + 12.0, 10.0, "Priorités", acc);
    for i in 0..3 {
        let y = top + 22.0 + i as f32 * 22.0;
        checkbox(c, x, y, 10.0);
        c.stroke_color(LIGHT, 0.5);
        c.line(x + 16.0, y + 10.0, x + w, y + 10.0);
    }
    let y0 = top + 100.0;
    c.text(x, y0, 10.0, "À faire", acc);
    for i in 0..10 {
        let y = y0 + 10.0 + i as f32 * 20.0;
        checkbox(c, x, y, 9.0);
        c.stroke_color(LIGHT, 0.5);
        c.line(x + 15.0, y + 9.0, x + w, y + 9.0);
    }
    let y1 = y0 + 225.0;
    c.text(x, y1, 10.0, "Notes", acc);
    c.stroke_color(LIGHT, 0.8);
    c.round_rect(x, y1 + 8.0, w, (c.h - M - y1 - 8.0).max(20.0), 6.0);
}

fn todo(c: &mut Canvas) {
    let top = header(c, "À faire");
    let step = 26.0;
    let mut y = top + 6.0;
    while y + step < c.h - M {
        checkbox(c, M, y + 6.0, 12.0);
        c.stroke_color(LIGHT, 0.6);
        c.line(M + 22.0, y + step - 4.0, c.w - M - 60.0, y + step - 4.0);
        c.line(c.w - M - 50.0, y + step - 4.0, c.w - M, y + step - 4.0);
        y += step;
    }
    c.text(c.w - M - 50.0, top - 2.0, 7.0, "Échéance", TEXT);
}

fn month(c: &mut Canvas) {
    let top = header(c, "Mois");
    let names = ["Lun", "Mar", "Mer", "Jeu", "Ven", "Sam", "Dim"];
    let cw = (c.w - 2.0 * M) / 7.0;
    for (i, n) in names.iter().enumerate() {
        c.text(M + i as f32 * cw + 4.0, top + 10.0, 9.0, n, TEXT);
    }
    let y0 = top + 16.0;
    let rh = (c.h - M - y0) / 6.0;
    // Fin de semaine teintée (accent très clair).
    let acc = c.accent;
    c.fill_color((0.92 + acc.0 * 0.08, 0.92 + acc.1 * 0.08, 0.92 + acc.2 * 0.08));
    c.rect(M + 5.0 * cw, y0, 2.0 * cw, c.h - M - y0, true);
    c.stroke_color(LIGHT, 0.7);
    for r in 0..=6 {
        c.line(M, y0 + r as f32 * rh, c.w - M, y0 + r as f32 * rh);
    }
    for k in 0..=7 {
        c.line(M + k as f32 * cw, y0, M + k as f32 * cw, c.h - M);
    }
    c.stroke_color(acc, 1.2);
    c.line(M + 5.0 * cw, y0, M + 5.0 * cw, c.h - M);
}

fn cornell(c: &mut Canvas) {
    let top = header(c, "Sujet");
    let summary = c.h - M - (c.h - M - top) * 0.2;
    let cue = M + (c.w - 2.0 * M) * 0.3;
    let acc = c.accent;
    c.text(M, top + 10.0, 8.0, "Mots-clés, questions", TEXT);
    c.text(cue + 8.0, top + 10.0, 8.0, "Notes", TEXT);
    c.text(M, summary + 14.0, 8.0, "Synthèse", TEXT);
    ruled(c, cue + 8.0, top + 14.0, c.w - M - cue - 8.0, summary - 4.0, 22.0);
    ruled(c, M, summary + 18.0, c.w - 2.0 * M, c.h - M, 22.0);
    c.stroke_color(acc, 1.2);
    c.line(cue, top, cue, summary);
    c.line(M, summary, c.w - M, summary);
}

fn timeline(c: &mut Canvas) {
    let top = header(c, "Frise chronologique");
    let acc = c.accent;
    let mid = top + (c.h - M - top) * 0.5;
    c.stroke_color(acc, 2.0);
    c.line(M, mid, c.w - M, mid);
    let n = 8;
    let step = (c.w - 2.0 * M) / n as f32;
    for i in 0..=n {
        let x = M + i as f32 * step;
        c.fill_color(acc);
        c.circle(x, mid, 3.5, true);
        let up = i % 2 == 0;
        let (y0, y1) = if up { (mid - 8.0, mid - 120.0) } else { (mid + 8.0, mid + 120.0) };
        c.stroke_color(LIGHT, 0.7);
        c.line(x, y0, x, y1);
        let by = if up { y1 - 60.0 } else { y1 };
        if i < n {
            c.round_rect(x + step * 0.05, by, step * 0.9, 60.0, 5.0);
        }
    }
}

fn staves(c: &mut Canvas) {
    let top = header(c, "Partition");
    let gap = 7.0; // interligne
    let staff = gap * 4.0;
    let spacing = staff + 46.0;
    let mut y = top + 20.0;
    let acc = c.accent;
    while y + staff < c.h - M {
        c.stroke_color((0.25, 0.27, 0.30), 0.6);
        for k in 0..5 {
            c.line(M, y + k as f32 * gap, c.w - M, y + k as f32 * gap);
        }
        c.stroke_color(acc, 1.4);
        c.line(M, y, M, y + staff);
        c.line(c.w - M, y, c.w - M, y + staff);
        y += spacing;
    }
}

fn tablature(c: &mut Canvas) {
    let top = header(c, "Tablature");
    let gap = 8.0;
    let block = gap * 5.0;
    let mut y = top + 24.0;
    let acc = c.accent;
    while y + block < c.h - M {
        c.text(M, y + 2.0 * gap + 3.0, 9.0, "T", acc);
        c.text(M, y + 3.0 * gap + 3.0, 9.0, "A", acc);
        c.text(M, y + 4.0 * gap + 3.0, 9.0, "B", acc);
        c.stroke_color((0.30, 0.32, 0.35), 0.5);
        for k in 0..6 {
            c.line(M + 14.0, y + k as f32 * gap, c.w - M, y + k as f32 * gap);
        }
        c.stroke_color(acc, 1.0);
        c.line(M + 14.0, y, M + 14.0, y + block);
        c.line(c.w - M, y, c.w - M, y + block);
        y += block + 40.0;
    }
}

fn engineering(c: &mut Canvas) {
    let mm = 72.0 / 25.4;
    let step = 5.0 * mm;
    let (x0, y0) = (M, M);
    let nx = ((c.w - 2.0 * M) / step).floor() as i32;
    let ny = ((c.h - 2.0 * M) / step).floor() as i32;
    let (x1, y1) = (x0 + nx as f32 * step, y0 + ny as f32 * step);
    let acc = c.accent;
    for i in 0..=nx {
        let major = i % 5 == 0;
        if major {
            c.stroke_color(acc, 0.7);
        } else {
            c.stroke_color(LIGHT, 0.35);
        }
        c.line(x0 + i as f32 * step, y0, x0 + i as f32 * step, y1);
    }
    for j in 0..=ny {
        if j % 5 == 0 {
            c.stroke_color(acc, 0.7);
        } else {
            c.stroke_color(LIGHT, 0.35);
        }
        c.line(x0, y0 + j as f32 * step, x1, y0 + j as f32 * step);
    }
}

fn dots(c: &mut Canvas) {
    let mm = 72.0 / 25.4;
    let step = 5.0 * mm;
    c.fill_color((0.62, 0.65, 0.70));
    let mut y = M;
    while y <= c.h - M {
        let mut x = M;
        while x <= c.w - M {
            c.circle(x, y, 0.7, true);
            x += step;
        }
        y += step;
    }
    let acc = c.accent;
    c.fill_color(acc);
    c.circle(c.w - M, c.h - M + 14.0, 2.0, true);
}

fn hexagons(c: &mut Canvas) {
    let r = 14.0;
    let dx = r * 3f32.sqrt();
    let dy = r * 1.5;
    c.stroke_color(LIGHT, 0.6);
    let mut row = 0;
    let mut cy = M + r;
    while cy + r <= c.h - M {
        let mut cx = M + dx * 0.5 + if row % 2 == 1 { dx * 0.5 } else { 0.0 };
        while cx + dx * 0.5 <= c.w - M + 0.01 {
            let pts: Vec<(f32, f32)> = (0..6).map(|k| {
                let a = std::f32::consts::FRAC_PI_3 * k as f32 + std::f32::consts::FRAC_PI_6;
                (cx + r * a.cos(), cy + r * a.sin())
            }).collect();
            let mut o = format!("{:.2} {:.2} m", pts[0].0, c.y(pts[0].1));
            for p in &pts[1..] {
                let _ = write!(o, " {:.2} {:.2} l", p.0, c.y(p.1));
            }
            o.push_str(" h S\n");
            c.ops.push_str(&o);
            cx += dx;
        }
        cy += dy;
        row += 1;
    }
}

fn storyboard(c: &mut Canvas) {
    let top = header(c, "Storyboard");
    let (cols, rows) = if c.w > c.h { (3, 2) } else { (2, 3) };
    let gap = 14.0;
    let cw = (c.w - 2.0 * M - gap * (cols - 1) as f32) / cols as f32;
    let cell = (c.h - M - top - gap * (rows - 1) as f32) / rows as f32;
    let frame_h = (cell - 50.0).min(cw * 9.0 / 16.0);
    for r in 0..rows {
        for k in 0..cols {
            let x = M + k as f32 * (cw + gap);
            let y = top + r as f32 * (cell + gap);
            let acc = c.accent;
            c.stroke_color(acc, 1.0);
            c.round_rect(x, y, cw, frame_h, 4.0);
            c.text(x + 4.0, y + frame_h + 12.0, 8.0, &format!("Plan {}", r * cols + k + 1), TEXT);
            ruled(c, x, y + frame_h + 12.0, cw, (y + cell).min(y + frame_h + 60.0), 14.0);
        }
    }
}

#[cfg(all(test, feature = "pdf"))]
mod tests {
    use super::*;

    #[test]
    fn every_template_is_a_one_page_pdf_of_the_right_size() {
        let backend = nb_pdf::default_backend();
        let accent = Color(0x1d8582ff);
        let cat = catalog();
        assert!(cat.len() >= 8);
        for t in &cat {
            for (size, landscape) in [(PageSize::Letter, false), (PageSize::A4, true)] {
                let bytes = template_pdf(t.id, size, landscape, accent).unwrap();
                let doc = backend.open(bytes.into(), None).unwrap_or_else(|e| panic!("{} illisible : {e}", t.id));
                assert_eq!(doc.page_count(), 1, "{}", t.id);
                let (w, h) = doc.page_info(0).unwrap().rendered_size();
                let (ew, eh) = if landscape { (size.points().1, size.points().0) } else { size.points() };
                assert!((w - ew).abs() < 0.6 && (h - eh).abs() < 0.6, "{} : {w} × {h}", t.id);
            }
        }
        assert!(template_pdf("inconnu", PageSize::Letter, false, accent).is_none());
    }

    #[cfg(feature = "canvas")]
    #[test]
    fn apply_template_adds_or_replaces_a_page_background() {
        let srv = crate::store::memory_server();
        let client = srv.client();
        let svc = crate::pdf::PdfService::new();
        let mut ed = crate::EditorController::blank(nb_model::ids::SiteId(4));
        ed.resize(800.0, 1000.0);
        assert_eq!(ed.pages.len(), 1);
        let choice = |id: &str, size, landscape| TemplateChoice { id: id.into(), size, landscape, accent: Color(0x1d8582ff) };
        let i = apply_template(&svc, &mut ed, &client, &choice("cornell", PageSize::A4, false), None).unwrap();
        assert_eq!((i, ed.pages.len()), (1, 2));
        let has_pdf = |ed: &crate::EditorController, i: usize| ed.note.state().page_props.get(&ed.pages[i].id).is_some_and(|p| p.background.value.pdf.is_some());
        assert!(has_pdf(&ed, 1));
        assert!((ed.pages[1].rect.width() - 595.0).abs() < 1.0);
        assert!(!has_pdf(&ed, 0));
        apply_template(&svc, &mut ed, &client, &choice("portees", PageSize::Letter, true), Some(0)).unwrap();
        assert!(has_pdf(&ed, 0));
        assert_eq!(ed.pages.len(), 2);
        // Les fonds se rendent (asset chargé dans le service).
        let bg = svc.backgrounds(ed.note.state(), &ed.pages);
        assert!(bg.is_some());
        ed.undo();
        assert!(!has_pdf(&ed, 0));
    }

    #[cfg(feature = "pdf")]
    #[test]
    fn previews_render_every_template() {
        let svc = crate::pdf::PdfService::new();
        for t in catalog() {
            let c = TemplateChoice { id: t.id.into(), size: PageSize::Letter, landscape: false, accent: Color::rgb(29, 133, 130) };
            let (w, h, px) = template_preview(&svc, &c, 120).unwrap_or_else(|| panic!("aperçu {}", t.id));
            assert_eq!(w, 120);
            assert!(h > 140 && h < 170, "{} : {w} × {h}", t.id);
            assert!(px.chunks_exact(4).any(|p| p[0].min(p[1]).min(p[2]) < 245), "{} : quelque chose est dessiné", t.id);
        }
    }
}
