//! Export de la couche texte d'une note (Markdown, RTF, texte brut) et export d'images de pages
//! par un moteur de rendu hors écran (crochet [`PageRenderer`], fourni par `nb-render`).
//!
//! Ordre de lecture : texte du corps de la note, puis, page par page, les blocs de haut en bas
//! et de gauche à droite (texte, tableaux, formules, légendes d'images). L'encre, les formes et
//! les PDF n'ont pas de texte saisi (la reconnaissance d'écriture passe par la recherche).

use nb_model::entities::EntityBody;
use nb_model::ids::PageId;
use nb_model::state::{NoteState, TextKey};
use nb_model::text::{CharStyle, ListKind, Paragraph, RichText};
use nb_model::values::{BlockKind, Size};

/// Élément de la couche texte.
#[derive(Clone, Debug, PartialEq)]
pub enum TextItem {
    /// Paragraphes d'un champ de texte.
    Text(Vec<Paragraph>),
    /// Tableau : cellules en texte brut, ligne d'en-tête.
    Table {
        /// Lignes.
        rows: Vec<Vec<String>>,
        /// Première ligne = en-tête.
        header: bool,
    },
    /// Formule (source LaTeX).
    Math(String),
}

fn rich(state: &NoteState, key: TextKey) -> Option<&RichText> {
    state.texts.get(&key).filter(|t| !t.is_empty())
}

/// Couche texte dans l'ordre de lecture.
pub fn text_items(state: &NoteState) -> Vec<TextItem> {
    let mut out = Vec::new();
    if let Some(t) = rich(state, TextKey::Body) {
        out.push(TextItem::Text(t.paragraphs()));
    }
    for page in state.pages() {
        let mut blocks: Vec<_> = state
            .entities_on_page(page.id)
            .into_iter()
            .filter_map(|e| match &e.body {
                EntityBody::Block(b) => {
                    let o = e.placement.as_ref().map(|p| p.origin.value).unwrap_or_default();
                    Some((o.y, o.x, e.id, b))
                }
                _ => None,
            })
            .collect();
        blocks.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
        for (_, _, id, b) in blocks {
            match b.state.kind.value {
                BlockKind::Text | BlockKind::Image => {
                    if let Some(t) = rich(state, TextKey::Entity(id)) {
                        out.push(TextItem::Text(t.paragraphs()));
                    }
                }
                BlockKind::Math => {
                    if let Some(l) = b.state.math_latex.value.clone().filter(|l| !l.trim().is_empty()) {
                        out.push(TextItem::Math(l));
                    }
                }
                BlockKind::Table => {
                    if let Some(t) = &b.table {
                        let cols: Vec<_> = t.columns.ids().collect();
                        let rows: Vec<Vec<String>> = t
                            .rows
                            .ids()
                            .map(|r| {
                                cols.iter()
                                    .map(|c| {
                                        state
                                            .texts
                                            .get(&TextKey::Cell { table: id, row: r, column: *c })
                                            .map(|x| x.plain_text())
                                            .unwrap_or_default()
                                    })
                                    .collect()
                            })
                            .collect();
                        if !rows.is_empty() && !cols.is_empty() {
                            out.push(TextItem::Table { rows, header: t.header_row.value });
                        }
                    }
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------- texte brut

/// Texte brut (paragraphes séparés par une ligne, cellules par des tabulations).
pub fn to_plain_text(state: &NoteState) -> String {
    let mut blocks = Vec::new();
    for item in text_items(state) {
        blocks.push(match item {
            TextItem::Text(ps) => ps.iter().map(Paragraph::text).collect::<Vec<_>>().join("\n"),
            TextItem::Table { rows, .. } => rows.iter().map(|r| r.join("\t")).collect::<Vec<_>>().join("\n"),
            TextItem::Math(l) => l,
        });
    }
    let mut s = blocks.join("\n\n");
    s.push('\n');
    s
}

// ---------------------------------------------------------------------------- Markdown

fn md_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '\\' | '*' | '_' | '`' | '[' | ']' | '~' | '#' | '|' | '<' | '>') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn md_run(text: &str, st: &CharStyle, in_code: bool) -> String {
    if in_code {
        return text.to_owned();
    }
    if st.code {
        let fence = if text.contains('`') { "``" } else { "`" };
        return format!("{fence}{text}{fence}");
    }
    // Les espaces de bord restent hors des délimiteurs (sinon le Markdown ne les reconnaît pas).
    let core = text.trim();
    if core.is_empty() {
        return text.to_owned();
    }
    let lead = &text[..text.len() - text.trim_start().len()];
    let trail = &text[text.trim_end().len()..];
    let mut s = md_escape(core);
    if st.strikethrough {
        s = format!("~~{s}~~");
    }
    if st.italic {
        s = format!("*{s}*");
    }
    if st.bold {
        s = format!("**{s}**");
    }
    if st.highlight.is_some() {
        s = format!("=={s}==");
    }
    if let Some(url) = &st.link {
        s = format!("[{s}]({})", url.replace(')', "%29").replace(' ', "%20"));
    }
    format!("{lead}{s}{trail}")
}

fn md_paragraphs(ps: &[Paragraph], out: &mut Vec<String>) {
    // Blocs : paragraphes simples séparés ; éléments de liste, lignes de citation et lignes de
    // code consécutifs regroupés.
    #[derive(PartialEq)]
    enum Group {
        Plain,
        List,
        Quote,
        Code,
    }
    let mut blocks: Vec<(Group, Vec<String>)> = Vec::new();
    let mut number = 0u32;
    for p in ps {
        let st = &p.style;
        let code = st.list == ListKind::CodeBlock;
        number = if st.list == ListKind::Number { number + 1 } else { 0 };
        let body: String = p.runs.iter().map(|r| md_run(&r.text.replace('\n', ""), &r.style, code)).collect();
        let indent = "  ".repeat(st.indent as usize);
        let (group, line) = match st.list {
            ListKind::None => (Group::Plain, body),
            ListKind::Bullet => (Group::List, format!("{indent}- {body}")),
            ListKind::Number => (Group::List, format!("{indent}{number}. {body}")),
            ListKind::CheckBox => (Group::List, format!("{indent}- [{}] {body}", if st.checked { 'x' } else { ' ' })),
            ListKind::BlockQuote => (Group::Quote, format!("> {body}")),
            ListKind::CodeBlock => (Group::Code, body),
        };
        match blocks.last_mut() {
            Some((g, lines)) if *g == group && group != Group::Plain => lines.push(line),
            _ => {
                let mut lines = Vec::new();
                if group == Group::Code {
                    lines.push(format!("```{}", st.code_language.clone().unwrap_or_default()));
                }
                lines.push(line);
                blocks.push((group, lines));
            }
        }
    }
    for (g, mut lines) in blocks {
        if g == Group::Code {
            lines.push("```".into());
        }
        out.push(lines.join("\n"));
    }
}

/// Markdown (CommonMark + tableaux et cases GFM, `==surlignage==`, formules en `$$…$$`).
pub fn to_markdown(state: &NoteState) -> String {
    let mut out = Vec::new();
    let title = state.metadata.title.value.trim();
    if !title.is_empty() {
        out.push(format!("# {}", md_escape(title)));
    }
    for item in text_items(state) {
        match item {
            TextItem::Text(ps) => md_paragraphs(&ps, &mut out),
            TextItem::Math(l) => out.push(format!("$$\n{l}\n$$")),
            TextItem::Table { rows, header } => {
                let cell = |s: &str| md_escape(s).replace('\n', "<br>");
                let ncols = rows.first().map_or(0, Vec::len);
                let mut lines = Vec::new();
                let (head, body): (Vec<String>, &[Vec<String>]) =
                    if header { (rows[0].iter().map(|c| cell(c)).collect(), &rows[1..]) } else { (vec![String::new(); ncols], &rows[..]) };
                lines.push(format!("| {} |", head.join(" | ")));
                lines.push(format!("|{}|", vec!["---"; ncols].join("|")));
                for r in body {
                    lines.push(format!("| {} |", r.iter().map(|c| cell(c)).collect::<Vec<_>>().join(" | ")));
                }
                out.push(lines.join("\n"));
            }
        }
    }
    let mut s = out.into_iter().filter(|b| !b.is_empty()).collect::<Vec<_>>().join("\n\n");
    s.push('\n');
    s
}

// ---------------------------------------------------------------------------- RTF

fn rtf_escape(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '\\' | '{' | '}' => {
                out.push('\\');
                out.push(c);
            }
            '\n' => out.push_str("\\line "),
            '\t' => out.push_str("\\tab "),
            c if (c as u32) < 0x80 => out.push(c),
            c => {
                let mut buf = [0u16; 2];
                for u in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{}?", *u as i16));
                }
            }
        }
    }
}

/// RTF 1.x (gras, italique, souligné, barré, couleurs, tailles, listes en texte, tableaux).
pub fn to_rtf(state: &NoteState) -> String {
    let items = text_items(state);
    // Table des couleurs : texte et surlignage.
    let mut colors: Vec<nb_model::values::Color> = Vec::new();
    let color_index = |c: nb_model::values::Color, colors: &mut Vec<_>| -> usize {
        match colors.iter().position(|x| *x == c) {
            Some(i) => i + 1,
            None => {
                colors.push(c);
                colors.len()
            }
        }
    };
    let mut body = String::new();
    let title = state.metadata.title.value.trim();
    if !title.is_empty() {
        body.push_str("{\\pard\\b\\fs36 ");
        rtf_escape(title, &mut body);
        body.push_str("\\par}\n");
    }
    for item in &items {
        match item {
            TextItem::Text(ps) => {
                let mut number = 0;
                for p in ps {
                    let st = &p.style;
                    number = if st.list == ListKind::Number { number + 1 } else { 0 };
                    body.push_str(&format!("{{\\pard\\li{} ", st.indent as u32 * 360));
                    body.push_str(match st.alignment {
                        nb_model::text::Alignment::Center => "\\qc ",
                        nb_model::text::Alignment::Right => "\\qr ",
                        _ => "",
                    });
                    match st.list {
                        ListKind::Bullet => body.push_str("\\bullet\\tab "),
                        ListKind::Number => body.push_str(&format!("{number}.\\tab ")),
                        ListKind::CheckBox => body.push_str(if st.checked { "\\u9745?\\tab " } else { "\\u9744?\\tab " }),
                        ListKind::BlockQuote => body.push_str("\\li720 "),
                        ListKind::CodeBlock => body.push_str("\\f1 "),
                        ListKind::None => {}
                    }
                    for r in &p.runs {
                        let s = &r.style;
                        body.push('{');
                        for (on, cw) in [(s.bold, "\\b"), (s.italic, "\\i"), (s.underline || s.link.is_some(), "\\ul"), (s.strikethrough, "\\strike"), (s.superscript, "\\super"), (s.subscript, "\\sub")] {
                            if on {
                                body.push_str(cw);
                            }
                        }
                        if s.code {
                            body.push_str("\\f1");
                        }
                        if let Some(c) = s.color {
                            body.push_str(&format!("\\cf{}", color_index(c, &mut colors)));
                        }
                        if let Some(c) = s.highlight {
                            body.push_str(&format!("\\highlight{}", color_index(c, &mut colors)));
                        }
                        if let Some(size) = s.font_size {
                            body.push_str(&format!("\\fs{}", (size * 2.0).round() as u32));
                        }
                        body.push(' ');
                        rtf_escape(&r.text.replace('\n', ""), &mut body);
                        body.push('}');
                    }
                    body.push_str("\\par}\n");
                }
            }
            TextItem::Math(l) => {
                body.push_str("{\\pard\\f1 ");
                rtf_escape(l, &mut body);
                body.push_str("\\par}\n");
            }
            TextItem::Table { rows, header } => {
                let ncols = rows.first().map_or(0, Vec::len).max(1);
                for (i, r) in rows.iter().enumerate() {
                    body.push_str("\\trowd\\trgaph108");
                    for c in 1..=ncols {
                        body.push_str(&format!("\\clbrdrt\\brdrs\\clbrdrl\\brdrs\\clbrdrb\\brdrs\\clbrdrr\\brdrs\\cellx{}", c * 2400));
                    }
                    body.push('\n');
                    for cell in r {
                        body.push_str(if *header && i == 0 { "\\pard\\intbl{\\b " } else { "\\pard\\intbl{" });
                        rtf_escape(cell, &mut body);
                        body.push_str("}\\cell ");
                    }
                    body.push_str("\\row\n");
                }
                body.push_str("\\pard\n");
            }
        }
    }
    let mut out = String::from("{\\rtf1\\ansi\\ansicpg1252\\uc1\\deff0{\\fonttbl{\\f0\\fswiss Helvetica;}{\\f1\\fmodern Menlo;}}\n");
    out.push_str("{\\colortbl;");
    for c in &colors {
        out.push_str(&format!("\\red{}\\green{}\\blue{};", c.r, c.g, c.b));
    }
    out.push_str("}\n\\f0\\fs28\n");
    out.push_str(&body);
    out.push('}');
    out
}

// ---------------------------------------------------------------------------- images de pages

/// Format d'image d'export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageFormat {
    /// PNG.
    Png,
    /// JPEG (qualité 0–100).
    Jpeg(u8),
}

/// Options d'export d'images.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageImageOptions {
    /// Format.
    pub format: ImageFormat,
    /// Pixels par point (2.0 = Retina).
    pub scale: f32,
    /// Inclure le papier (sinon fond transparent en PNG).
    pub paper: bool,
}

impl Default for PageImageOptions {
    fn default() -> Self {
        PageImageOptions { format: ImageFormat::Png, scale: 2.0, paper: true }
    }
}

/// Crochet de rendu hors écran (implémenté par `nb-render`).
pub trait PageRenderer {
    /// Erreur du moteur.
    type Error;
    /// Rend une page en image encodée.
    fn render_page(&mut self, state: &NoteState, page: PageId, opts: &PageImageOptions) -> Result<Vec<u8>, Self::Error>;
}

/// Image d'une page exportée.
#[derive(Clone, Debug, PartialEq)]
pub struct PageImage {
    /// Rang (1-based, pour le nom de fichier).
    pub number: usize,
    /// Page.
    pub page: PageId,
    /// Taille de la page en points.
    pub size: Size,
    /// Image encodée.
    pub bytes: Vec<u8>,
    /// Nom de fichier proposé (`<titre> - page <n>.png`).
    pub file_name: String,
}

/// Exporte des pages (toutes si `range` vaut `None`, sinon les rangs 0-based donnés).
pub fn export_page_images<R: PageRenderer>(
    state: &NoteState,
    renderer: &mut R,
    range: Option<core::ops::Range<usize>>,
    opts: &PageImageOptions,
) -> Result<Vec<PageImage>, R::Error> {
    let title = state.metadata.title.value.trim();
    let base = if title.is_empty() { "Note" } else { title };
    let base: String = base.chars().map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '-' } else { c }).collect();
    let ext = match opts.format {
        ImageFormat::Png => "png",
        ImageFormat::Jpeg(_) => "jpg",
    };
    let pages: Vec<_> = state.pages().filter(|p| range.as_ref().is_none_or(|r| r.contains(&p.index))).map(|p| (p.index, p.id, p.props.background.value.size)).collect();
    let mut out = Vec::with_capacity(pages.len());
    for (index, page, size) in pages {
        let bytes = renderer.render_page(state, page, opts)?;
        out.push(PageImage { number: index + 1, page, size, bytes, file_name: format!("{base} - page {}.{ext}", index + 1) });
    }
    Ok(out)
}
