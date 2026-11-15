//! Conversion HTML ↔ fragment riche (presse-papiers, export).
//!
//! L'export produit un HTML simple et sémantique (`<p>`, `<h1>`…, listes imbriquées, cases,
//! citations, `<pre><code class="language-…">`, `<span style>`). L'import est tolérant : un
//! petit analyseur lit les balises et les styles en ligne usuels des navigateurs, de Word et
//! de Google Docs (gras, italique, couleurs, tailles, alignement, listes, tableaux aplatis).

use nb_model::text::{Alignment, CharStyle, ListKind, ParagraphStyle};
use nb_model::values::Color;

use crate::clipboard::{FragmentParagraph, RichFragment, RICH_FORMAT};
use crate::style::{color_to_hex, parse_hex_color, TextPreset};

// ------------------------------------------------------------------ export

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            _ => o.push(c),
        }
    }
    o
}

/// Titre déduit d'un paragraphe entièrement gras à une taille de titre.
pub(crate) fn heading_of(p: &FragmentParagraph) -> Option<TextPreset> {
    let first = p.runs.first()?;
    let size = first.style.font_size?;
    let preset = TextPreset::from_size(size).filter(|t| t.heading_level().is_some())?;
    p.runs.iter().all(|r| r.style.bold && r.style.font_size == Some(size)).then_some(preset)
}

fn runs_html(p: &FragmentParagraph, skip_heading: bool) -> String {
    let mut o = String::new();
    for r in &p.runs {
        let s = &r.style;
        let mut t = esc(&r.text);
        let mut css = Vec::new();
        if let Some(c) = s.color {
            css.push(format!("color:{}", color_to_hex(c)));
        }
        if let Some(c) = s.highlight {
            css.push(format!("background-color:{}", color_to_hex(c)));
        }
        if let (Some(sz), false) = (s.font_size, skip_heading) {
            css.push(format!("font-size:{sz}pt"));
        }
        if let Some(f) = &s.font_family {
            css.push(format!("font-family:'{}'", f.replace('\'', "")));
        }
        if !css.is_empty() {
            t = format!("<span style=\"{}\">{t}</span>", css.join(";"));
        }
        if s.code {
            t = format!("<code>{t}</code>");
        }
        if s.superscript {
            t = format!("<sup>{t}</sup>");
        }
        if s.subscript {
            t = format!("<sub>{t}</sub>");
        }
        if s.strikethrough {
            t = format!("<s>{t}</s>");
        }
        if s.underline {
            t = format!("<u>{t}</u>");
        }
        if s.italic {
            t = format!("<em>{t}</em>");
        }
        if s.bold && !skip_heading {
            t = format!("<strong>{t}</strong>");
        }
        if let Some(l) = &s.link {
            t = format!("<a href=\"{}\">{t}</a>", esc(l));
        }
        o.push_str(&t);
    }
    o
}

fn align_attr(s: &ParagraphStyle) -> &'static str {
    match s.alignment {
        Alignment::Center => " style=\"text-align:center\"",
        Alignment::Right => " style=\"text-align:right\"",
        Alignment::Left => " style=\"text-align:left\"",
        _ => "",
    }
}

/// HTML d'un fragment.
pub fn to_html(f: &RichFragment) -> String {
    let mut o = String::from("<meta charset=\"utf-8\">");
    // Pile de listes ouvertes : (sorte, niveau).
    let mut lists: Vec<(ListKind, u8)> = Vec::new();
    let close_lists = |o: &mut String, lists: &mut Vec<(ListKind, u8)>, keep: usize| {
        while lists.len() > keep {
            let (k, _) = lists.pop().unwrap_or((ListKind::Bullet, 0));
            o.push_str(if k == ListKind::Number { "</li></ol>" } else { "</li></ul>" });
        }
    };
    let mut i = 0;
    let ps = &f.paragraphs;
    while i < ps.len() {
        let p = &ps[i];
        match p.style.list {
            ListKind::Bullet | ListKind::Number | ListKind::CheckBox => {
                let level = p.style.indent;
                // Ferme les listes plus profondes, ou de sorte différente au même niveau.
                while let Some(&(k, l)) = lists.last() {
                    if l > level || (l == level && k != p.style.list) {
                        let keep = lists.len() - 1;
                        close_lists(&mut o, &mut lists, keep);
                    } else {
                        break;
                    }
                }
                match lists.last() {
                    Some(&(_, l)) if l == level => o.push_str("</li>"),
                    _ => {}
                }
                while lists.last().is_none_or(|&(_, l)| l < level) {
                    let l = lists.last().map_or(0, |&(_, l)| l + 1).min(level);
                    let k = if l == level { p.style.list } else { ListKind::Bullet };
                    o.push_str(match k {
                        ListKind::Number => "<ol>",
                        ListKind::CheckBox => "<ul data-type=\"checklist\">",
                        _ => "<ul>",
                    });
                    lists.push((k, l));
                    if l < level {
                        o.push_str("<li>");
                    }
                }
                o.push_str("<li>");
                if p.style.list == ListKind::CheckBox {
                    o.push_str(if p.style.checked { "<input type=\"checkbox\" checked disabled> " } else { "<input type=\"checkbox\" disabled> " });
                }
                o.push_str(&runs_html(p, false));
                i += 1;
            }
            ListKind::BlockQuote => {
                close_lists(&mut o, &mut lists, 0);
                o.push_str("<blockquote>");
                while i < ps.len() && ps[i].style.list == ListKind::BlockQuote {
                    o.push_str(&format!("<p{}>{}</p>", align_attr(&ps[i].style), runs_html(&ps[i], false)));
                    i += 1;
                }
                o.push_str("</blockquote>");
            }
            ListKind::CodeBlock => {
                close_lists(&mut o, &mut lists, 0);
                let lang = p.style.code_language.clone();
                match &lang {
                    Some(l) => o.push_str(&format!("<pre><code class=\"language-{}\">", esc(l))),
                    None => o.push_str("<pre><code>"),
                }
                let mut first = true;
                while i < ps.len() && ps[i].style.list == ListKind::CodeBlock && ps[i].style.code_language == lang {
                    if !first {
                        o.push('\n');
                    }
                    first = false;
                    o.push_str(&esc(&ps[i].text()));
                    i += 1;
                }
                o.push_str("</code></pre>");
            }
            ListKind::None => {
                close_lists(&mut o, &mut lists, 0);
                let a = align_attr(&p.style);
                match heading_of(p).and_then(|h| h.heading_level()) {
                    Some(level) => o.push_str(&format!("<h{level}{a}>{}</h{level}>", runs_html(p, true))),
                    None if p.runs.is_empty() => o.push_str(&format!("<p{a}><br></p>")),
                    None => o.push_str(&format!("<p{a}>{}</p>", runs_html(p, false))),
                }
                i += 1;
            }
        }
    }
    close_lists(&mut o, &mut lists, 0);
    o
}

// ------------------------------------------------------------------ import

#[derive(Debug)]
enum Tok {
    Open(String, Vec<(String, String)>, bool),
    Close(String),
    Text(String),
}

fn decode_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_owned();
    }
    let mut o = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        o.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = rest.find(';').filter(|e| *e <= 10);
        let Some(e) = end else {
            o.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..e];
        let ch: Option<String> = if let Some(n) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
            u32::from_str_radix(n, 16).ok().and_then(char::from_u32).map(String::from)
        } else if let Some(n) = name.strip_prefix('#') {
            n.parse::<u32>().ok().and_then(char::from_u32).map(String::from)
        } else {
            match name {
                "amp" => Some("&"),
                "lt" => Some("<"),
                "gt" => Some(">"),
                "quot" => Some("\""),
                "apos" => Some("'"),
                "nbsp" => Some("\u{a0}"),
                "mdash" => Some("—"),
                "ndash" => Some("–"),
                "hellip" => Some("…"),
                "laquo" => Some("«"),
                "raquo" => Some("»"),
                "lsquo" => Some("‘"),
                "rsquo" => Some("’"),
                "ldquo" => Some("“"),
                "rdquo" => Some("”"),
                "bull" => Some("•"),
                "copy" => Some("©"),
                "eacute" => Some("é"),
                "egrave" => Some("è"),
                "agrave" => Some("à"),
                "ccedil" => Some("ç"),
                "euro" => Some("€"),
                _ => None,
            }
            .map(String::from)
        };
        match ch {
            Some(c) => {
                o.push_str(&c);
                rest = &rest[e + 1..];
            }
            None => {
                o.push('&');
                rest = &rest[1..];
            }
        }
    }
    o.push_str(rest);
    o
}

fn tokenize(html: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut rest = html;
    let mut raw_until: Option<String> = None;
    while !rest.is_empty() {
        if let Some(tag) = &raw_until {
            let close = format!("</{tag}");
            let i = rest.to_ascii_lowercase().find(&close).unwrap_or(rest.len());
            rest = &rest[i..];
            raw_until = None;
            continue;
        }
        let Some(lt) = rest.find('<') else {
            out.push(Tok::Text(decode_entities(rest)));
            break;
        };
        if lt > 0 {
            out.push(Tok::Text(decode_entities(&rest[..lt])));
        }
        rest = &rest[lt..];
        if rest.starts_with("<!--") {
            rest = rest.find("-->").map_or("", |e| &rest[e + 3..]);
            continue;
        }
        if rest.starts_with("<!") || rest.starts_with("<?") {
            rest = rest.find('>').map_or("", |e| &rest[e + 1..]);
            continue;
        }
        // Fin de balise en tenant compte des guillemets.
        let bytes = rest.as_bytes();
        let mut q: Option<u8> = None;
        let mut end = None;
        for (i, &b) in bytes.iter().enumerate().skip(1) {
            match q {
                Some(c) if b == c => q = None,
                Some(_) => {}
                None if b == b'"' || b == b'\'' => q = Some(b),
                None if b == b'>' => {
                    end = Some(i);
                    break;
                }
                None => {}
            }
        }
        let Some(end) = end else {
            out.push(Tok::Text(decode_entities(rest)));
            break;
        };
        let inner = &rest[1..end];
        rest = &rest[end + 1..];
        if let Some(name) = inner.strip_prefix('/') {
            out.push(Tok::Close(name.trim().to_ascii_lowercase()));
            continue;
        }
        let self_close = inner.ends_with('/');
        let inner = inner.trim_end_matches('/');
        let name_end = inner.find(|c: char| c.is_whitespace()).unwrap_or(inner.len());
        let name = inner[..name_end].to_ascii_lowercase();
        let attrs = parse_attrs(&inner[name_end..]);
        if matches!(name.as_str(), "script" | "style" | "head" | "title") {
            raw_until = Some(name);
            continue;
        }
        out.push(Tok::Open(name, attrs, self_close));
    }
    out
}

fn parse_attrs(s: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = s.trim();
    while !rest.is_empty() {
        let k_end = rest.find(|c: char| c == '=' || c.is_whitespace()).unwrap_or(rest.len());
        let key = rest[..k_end].to_ascii_lowercase();
        rest = rest[k_end..].trim_start();
        let mut val = String::new();
        if let Some(r) = rest.strip_prefix('=') {
            let r = r.trim_start();
            if let Some(q) = r.chars().next().filter(|c| *c == '"' || *c == '\'') {
                let body = &r[1..];
                let e = body.find(q).unwrap_or(body.len());
                val = decode_entities(&body[..e]);
                rest = body.get(e + 1..).unwrap_or("").trim_start();
            } else {
                let e = r.find(char::is_whitespace).unwrap_or(r.len());
                val = decode_entities(&r[..e]);
                rest = r[e..].trim_start();
            }
        }
        if !key.is_empty() {
            out.push((key, val));
        }
    }
    out
}

fn css_color(v: &str) -> Option<Color> {
    let v = v.trim().to_ascii_lowercase();
    if v.starts_with('#') {
        return parse_hex_color(&v);
    }
    if let Some(inner) = v.strip_prefix("rgba(").or_else(|| v.strip_prefix("rgb(")) {
        let nums: Vec<f32> = inner.trim_end_matches(')').split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if nums.len() >= 3 {
            let a = nums.get(3).map_or(255, |a| (a * 255.0).round() as u8);
            if a == 0 {
                return None;
            }
            return Some(Color { r: nums[0] as u8, g: nums[1] as u8, b: nums[2] as u8, a });
        }
    }
    match v.as_str() {
        "black" => Some(Color::BLACK),
        "red" => Some(Color::rgb(255, 0, 0)),
        "green" => Some(Color::rgb(0, 128, 0)),
        "blue" => Some(Color::rgb(0, 0, 255)),
        "yellow" => Some(Color::rgb(255, 255, 0)),
        "orange" => Some(Color::rgb(255, 165, 0)),
        "gray" | "grey" => Some(Color::rgb(128, 128, 128)),
        "purple" => Some(Color::rgb(128, 0, 128)),
        _ => None,
    }
}

fn apply_css(style: &str, s: &mut CharStyle, para: Option<&mut ParagraphStyle>) {
    let mut para = para;
    for decl in style.split(';') {
        let Some((k, v)) = decl.split_once(':') else { continue };
        let k = k.trim().to_ascii_lowercase();
        let v = v.trim().trim_end_matches("!important").trim();
        let lv = v.to_ascii_lowercase();
        match k.as_str() {
            "font-weight" => s.bold = lv == "bold" || lv == "bolder" || lv.parse::<u32>().is_ok_and(|w| w >= 600),
            "font-style" => s.italic = lv == "italic" || lv == "oblique",
            "text-decoration" | "text-decoration-line" => {
                if lv.contains("underline") {
                    s.underline = true;
                }
                if lv.contains("line-through") {
                    s.strikethrough = true;
                }
                if lv == "none" {
                    s.underline = false;
                    s.strikethrough = false;
                }
            }
            "color" => s.color = css_color(v).filter(|c| *c != Color::BLACK),
            "background-color" | "background" => s.highlight = css_color(v).filter(|c| *c != Color::WHITE),
            "font-size" => {
                let size = if let Some(n) = lv.strip_suffix("pt") {
                    n.trim().parse::<f32>().ok()
                } else if let Some(n) = lv.strip_suffix("px") {
                    n.trim().parse::<f32>().ok().map(|x| x * 0.75)
                } else {
                    None
                };
                if let Some(sz) = size.and_then(crate::style::validate_font_size) {
                    s.font_size = Some((sz * 2.0).round() / 2.0);
                }
            }
            "font-family" => {
                let first = v.split(',').next().unwrap_or("").trim().trim_matches(|c| c == '"' || c == '\'');
                if !first.is_empty() && !matches!(first, "sans-serif" | "serif" | "monospace" | "system-ui" | "-apple-system") {
                    s.font_family = Some(first.to_owned());
                }
            }
            "vertical-align" => {
                s.superscript = lv == "super";
                s.subscript = lv == "sub";
            }
            "text-align" => {
                if let Some(p) = para.as_deref_mut() {
                    p.alignment = match lv.as_str() {
                        "center" => Alignment::Center,
                        "right" | "end" => Alignment::Right,
                        "left" => Alignment::Left,
                        _ => Alignment::Natural,
                    };
                }
            }
            _ => {}
        }
    }
}

fn is_block(tag: &str) -> bool {
    matches!(
        tag,
        "p" | "div" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "li" | "blockquote" | "pre" | "tr" | "ul" | "ol" | "table" | "section"
            | "article" | "header" | "footer" | "dl" | "dt" | "dd" | "hr" | "figure" | "figcaption" | "main" | "nav" | "aside"
    )
}

struct Builder {
    out: Vec<FragmentParagraph>,
    cur: FragmentParagraph,
    open: bool,
}

impl Builder {
    fn flush(&mut self, force: bool) {
        if self.open || force || !self.cur.runs.is_empty() {
            let mut p = core::mem::take(&mut self.cur);
            if let Some(r) = p.runs.last_mut() {
                let t = r.text.trim_end_matches([' ', '\u{a0}']).len();
                r.text.truncate(t);
            }
            p.runs.retain(|r| !r.text.is_empty());
            self.out.push(p);
        }
        self.open = false;
    }
}

/// Analyse du HTML en fragment riche.
pub fn parse_html(html: &str) -> RichFragment {
    let toks = tokenize(html);
    let mut styles: Vec<(String, CharStyle)> = vec![(String::new(), CharStyle::default())];
    let mut lists: Vec<(ListKind, bool)> = Vec::new(); // (sorte, liste de cases)
    let mut quote = 0usize;
    let mut pre: Option<Option<String>> = None;
    let mut heading: Option<TextPreset> = None;
    let mut b = Builder { out: Vec::new(), cur: FragmentParagraph::default(), open: false };
    let mut para_style = ParagraphStyle::default();
    let mut cell = 0usize;

    let block_style = |lists: &Vec<(ListKind, bool)>, quote: usize, pre: &Option<Option<String>>, base: &ParagraphStyle| -> ParagraphStyle {
        let mut s = base.clone();
        if let Some(lang) = pre {
            s.list = ListKind::CodeBlock;
            s.code_language = lang.clone();
        } else if let Some((k, check)) = lists.last() {
            s.list = if *check { ListKind::CheckBox } else { *k };
            s.indent = (lists.len() - 1).min(crate::editor::MAX_INDENT as usize) as u8;
        } else if quote > 0 {
            s.list = ListKind::BlockQuote;
        }
        s
    };

    for t in toks {
        match t {
            Tok::Text(txt) => {
                let st = styles.last().map(|s| s.1.clone()).unwrap_or_default();
                if pre.is_some() {
                    let mut first = true;
                    for line in txt.split('\n') {
                        if !first {
                            b.flush(true);
                            b.cur.style = block_style(&lists, quote, &pre, &para_style);
                            b.open = true;
                        }
                        first = false;
                        if !b.open {
                            b.cur.style = block_style(&lists, quote, &pre, &para_style);
                            b.open = true;
                        }
                        b.cur.push(line, &st);
                    }
                    continue;
                }
                // Espaces repliés hors <pre> : un espace n'est gardé qu'après du texte.
                let mut st = st;
                if let Some(h) = heading {
                    st.bold = true;
                    if h.heading_level().is_some() {
                        st.font_size = Some(h.size());
                    }
                }
                let mut last_space = b.cur.runs.last().is_none_or(|r| r.text.ends_with(' '));
                let mut collapsed = String::new();
                for c in txt.chars() {
                    if c.is_whitespace() && c != '\u{a0}' {
                        if !last_space {
                            collapsed.push(' ');
                            last_space = true;
                        }
                    } else {
                        collapsed.push(c);
                        last_space = false;
                    }
                }
                if collapsed.is_empty() {
                    continue;
                }
                if !b.open {
                    b.cur.style = block_style(&lists, quote, &pre, &para_style);
                    b.open = true;
                }
                b.cur.push(&collapsed, &st);
            }
            Tok::Open(tag, attrs, self_close) => {
                let attr = |k: &str| attrs.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str());
                let mut st = styles.last().map(|s| s.1.clone()).unwrap_or_default();
                if is_block(&tag) {
                    b.flush(false);
                    para_style = ParagraphStyle::default();
                    if let Some(css) = attr("style") {
                        let mut dummy = CharStyle::default();
                        apply_css(css, &mut dummy, Some(&mut para_style));
                    }
                    if let Some(a) = attr("align") {
                        para_style.alignment = match a.to_ascii_lowercase().as_str() {
                            "center" => Alignment::Center,
                            "right" => Alignment::Right,
                            _ => Alignment::Natural,
                        };
                    }
                    if attr("dir") == Some("rtl") {
                        para_style.direction = nb_model::text::WritingDirection::RightToLeft;
                    }
                }
                match tag.as_str() {
                    "br" => {
                        b.flush(true);
                        continue;
                    }
                    "hr" => continue,
                    "ul" => lists.push((ListKind::Bullet, attr("data-type") == Some("checklist") || attr("class").is_some_and(|c| c.contains("task")))),
                    "ol" => lists.push((ListKind::Number, false)),
                    "blockquote" => quote += 1,
                    "pre" => pre = Some(None),
                    "h1" => heading = Some(TextPreset::Heading1),
                    "h2" => heading = Some(TextPreset::Heading2),
                    "h3" => heading = Some(TextPreset::Heading3),
                    "h4" | "h5" | "h6" => heading = Some(TextPreset::Body),
                    "li" => {
                        b.cur.style = block_style(&lists, quote, &pre, &para_style);
                        b.open = true;
                    }
                    "input" if attr("type") == Some("checkbox") => {
                        if b.cur.style.list == ListKind::Bullet || b.cur.style.list == ListKind::CheckBox {
                            b.cur.style.list = ListKind::CheckBox;
                            b.cur.style.checked = attrs.iter().any(|(k, _)| k == "checked");
                        }
                        continue;
                    }
                    "td" | "th" => {
                        if cell > 0 {
                            let s = styles.last().map(|s| s.1.clone()).unwrap_or_default();
                            b.cur.push("\t", &s);
                        }
                        cell += 1;
                        if tag == "th" {
                            st.bold = true;
                        }
                    }
                    "tr" => cell = 0,
                    "b" | "strong" => st.bold = true,
                    "i" | "em" | "cite" | "dfn" => st.italic = true,
                    "u" | "ins" => st.underline = true,
                    "s" | "strike" | "del" => st.strikethrough = true,
                    "sup" => {
                        st.superscript = true;
                        st.subscript = false;
                    }
                    "sub" => {
                        st.subscript = true;
                        st.superscript = false;
                    }
                    "mark" => st.highlight = Some(Color::HIGHLIGHTER),
                    "code" | "kbd" | "samp" | "tt" => {
                        if let Some(p) = &mut pre {
                            if let Some(lang) = attr("class").and_then(|c| c.split_whitespace().find_map(|x| x.strip_prefix("language-").or_else(|| x.strip_prefix("lang-")))) {
                                *p = crate::highlight::normalize_language(lang);
                            }
                        } else {
                            st.code = true;
                        }
                    }
                    "a" => {
                        if let Some(h) = attr("href").filter(|h| !h.is_empty() && !h.starts_with("javascript:")) {
                            st.link = Some(h.to_owned());
                        }
                    }
                    "font" => {
                        if let Some(c) = attr("color").and_then(css_color) {
                            st.color = Some(c);
                        }
                        if let Some(f) = attr("face") {
                            st.font_family = Some(f.split(',').next().unwrap_or(f).trim().to_owned());
                        }
                    }
                    "img" => {
                        if let Some(alt) = attr("alt").filter(|a| !a.is_empty()) {
                            let s = styles.last().map(|s| s.1.clone()).unwrap_or_default();
                            if !b.open {
                                b.cur.style = block_style(&lists, quote, &pre, &para_style);
                                b.open = true;
                            }
                            b.cur.push(alt, &s);
                        }
                        continue;
                    }
                    _ => {}
                }
                if let Some(css) = attr("style") {
                    apply_css(css, &mut st, None);
                }
                if !self_close && !matches!(tag.as_str(), "meta" | "link" | "wbr" | "col" | "area" | "base" | "source") {
                    styles.push((tag, st));
                }
            }
            Tok::Close(tag) => {
                // Dépile jusqu'à la balise ouvrante correspondante.
                if let Some(i) = styles.iter().rposition(|(t, _)| *t == tag) {
                    if i > 0 {
                        styles.truncate(i);
                    }
                }
                match tag.as_str() {
                    "ul" | "ol" => {
                        b.flush(false);
                        lists.pop();
                    }
                    "blockquote" => {
                        b.flush(false);
                        quote = quote.saturating_sub(1);
                    }
                    "pre" => {
                        b.flush(false);
                        pre = None;
                    }
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                        b.flush(false);
                        heading = None;
                    }
                    t if is_block(t) => b.flush(false),
                    _ => {}
                }
            }
        }
    }
    b.flush(false);
    // Supprime les paragraphes vides de tête et de queue (artefacts des presse-papiers).
    while b.out.first().is_some_and(|p| p.runs.is_empty() && p.style.list == ListKind::None) {
        b.out.remove(0);
    }
    while b.out.len() > 1 && b.out.last().is_some_and(|p| p.runs.is_empty() && p.style.list == ListKind::None) {
        b.out.pop();
    }
    if b.out.is_empty() {
        b.out.push(FragmentParagraph::default());
    }
    RichFragment { format: RICH_FORMAT, paragraphs: b.out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_common_markup() {
        let f = parse_html(
            "<meta charset='utf-8'><h1>Titre</h1><p>Un <b>gras</b> et <span style=\"color:#ff0000;font-style:italic\">rouge</span> &amp; <a href=\"https://x.y\">lien</a></p>\
             <ul><li>a</li><li>b<ul><li>c</li></ul></li></ul><ol><li>un</li></ol>\
             <ul data-type=\"checklist\"><li><input type=\"checkbox\" checked> fait</li></ul>\
             <blockquote><p>cite</p></blockquote><pre><code class=\"language-rust\">fn a() {}\nlet b;</code></pre>",
        );
        let ps = &f.paragraphs;
        let texts: Vec<String> = ps.iter().map(|p| p.text()).collect();
        assert_eq!(texts, ["Titre", "Un gras et rouge & lien", "a", "b", "c", "un", "fait", "cite", "fn a() {}", "let b;"]);
        assert_eq!(ps[0].runs[0].style.font_size, Some(30.0));
        assert!(ps[1].runs.iter().any(|r| r.text == "gras" && r.style.bold));
        assert!(ps[1].runs.iter().any(|r| r.text == "rouge" && r.style.italic && r.style.color == Some(Color::rgb(255, 0, 0))));
        assert!(ps[1].runs.iter().any(|r| r.style.link.as_deref() == Some("https://x.y")));
        assert_eq!((ps[2].style.list, ps[4].style.list, ps[4].style.indent), (ListKind::Bullet, ListKind::Bullet, 1));
        assert_eq!(ps[5].style.list, ListKind::Number);
        assert!(ps[6].style.list == ListKind::CheckBox && ps[6].style.checked);
        assert_eq!(ps[7].style.list, ListKind::BlockQuote);
        assert_eq!(ps[8].style.list, ListKind::CodeBlock);
        assert_eq!(ps[9].style.code_language.as_deref(), Some("rust"));
    }

    #[test]
    fn export_then_import_roundtrip() {
        let f = parse_html("<p>x <strong>y</strong></p><ul><li>a<ul><li>b</li></ul></li><li>c</li></ul><p style=\"text-align:center\">z</p>");
        let again = parse_html(&to_html(&f));
        assert_eq!(f, again);
    }
}
