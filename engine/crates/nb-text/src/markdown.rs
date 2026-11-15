//! Conversion Markdown ↔ fragment riche (presse-papiers, import de fichiers `.md` 16.13.4,
//! export). Import : pulldown-cmark (CommonMark + barré, cases, tableaux).

use nb_model::text::{CharStyle, ListKind, ParagraphStyle};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::clipboard::{FragmentParagraph, RichFragment, RICH_FORMAT};
use crate::html::heading_of;
use crate::style::TextPreset;

/// Analyse du Markdown en fragment riche.
pub fn parse_markdown(md: &str) -> RichFragment {
    let opts = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES;
    let mut out: Vec<FragmentParagraph> = Vec::new();
    let mut cur = FragmentParagraph::default();
    let mut open = false;
    let mut style = vec![CharStyle::default()];
    let mut lists: Vec<Option<u64>> = Vec::new();
    let mut quote = 0usize;
    let mut code: Option<Option<String>> = None;
    let mut heading: Option<TextPreset> = None;
    let mut cell = 0usize;

    let para_style = |lists: &Vec<Option<u64>>, quote: usize| -> ParagraphStyle {
        let mut s = ParagraphStyle::default();
        if let Some(l) = lists.last() {
            s.list = if l.is_some() { ListKind::Number } else { ListKind::Bullet };
            s.indent = (lists.len() - 1).min(crate::editor::MAX_INDENT as usize) as u8;
        } else if quote > 0 {
            s.list = ListKind::BlockQuote;
        }
        s
    };
    let flush = |out: &mut Vec<FragmentParagraph>, cur: &mut FragmentParagraph, open: &mut bool| {
        if *open {
            out.push(core::mem::take(cur));
        }
        *open = false;
    };

    for ev in Parser::new_ext(md, opts) {
        match ev {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {
                    // Paragraphe d'un élément de liste : reprend le style déjà posé.
                    if !open {
                        cur.style = para_style(&lists, quote);
                        open = true;
                    }
                }
                Tag::Heading { level, .. } => {
                    flush(&mut out, &mut cur, &mut open);
                    heading = Some(match level {
                        HeadingLevel::H1 => TextPreset::Heading1,
                        HeadingLevel::H2 => TextPreset::Heading2,
                        HeadingLevel::H3 => TextPreset::Heading3,
                        _ => TextPreset::Body,
                    });
                    cur.style = para_style(&lists, quote);
                    open = true;
                }
                Tag::BlockQuote(_) => {
                    flush(&mut out, &mut cur, &mut open);
                    quote += 1;
                }
                Tag::CodeBlock(kind) => {
                    flush(&mut out, &mut cur, &mut open);
                    code = Some(match kind {
                        CodeBlockKind::Fenced(l) if !l.is_empty() => crate::highlight::normalize_language(l.split_whitespace().next().unwrap_or("")),
                        _ => None,
                    });
                }
                Tag::List(start) => {
                    flush(&mut out, &mut cur, &mut open);
                    lists.push(start);
                }
                Tag::Item => {
                    flush(&mut out, &mut cur, &mut open);
                    cur.style = para_style(&lists, quote);
                    open = true;
                }
                Tag::Emphasis => {
                    let mut s = style.last().cloned().unwrap_or_default();
                    s.italic = true;
                    style.push(s);
                }
                Tag::Strong => {
                    let mut s = style.last().cloned().unwrap_or_default();
                    s.bold = true;
                    style.push(s);
                }
                Tag::Strikethrough => {
                    let mut s = style.last().cloned().unwrap_or_default();
                    s.strikethrough = true;
                    style.push(s);
                }
                Tag::Link { dest_url, .. } => {
                    let mut s = style.last().cloned().unwrap_or_default();
                    s.link = Some(dest_url.to_string());
                    style.push(s);
                }
                Tag::TableRow | Tag::TableHead => {
                    flush(&mut out, &mut cur, &mut open);
                    cur.style = para_style(&lists, quote);
                    open = true;
                    cell = 0;
                }
                Tag::TableCell => {
                    if cell > 0 {
                        cur.push("\t", &CharStyle::default());
                    }
                    cell += 1;
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Paragraph | TagEnd::Item => flush(&mut out, &mut cur, &mut open),
                TagEnd::Heading(_) => {
                    flush(&mut out, &mut cur, &mut open);
                    heading = None;
                }
                TagEnd::BlockQuote(_) => {
                    flush(&mut out, &mut cur, &mut open);
                    quote = quote.saturating_sub(1);
                }
                TagEnd::CodeBlock => {
                    flush(&mut out, &mut cur, &mut open);
                    code = None;
                }
                TagEnd::List(_) => {
                    flush(&mut out, &mut cur, &mut open);
                    lists.pop();
                }
                TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link => {
                    if style.len() > 1 {
                        style.pop();
                    }
                }
                TagEnd::TableRow | TagEnd::TableHead => flush(&mut out, &mut cur, &mut open),
                _ => {}
            },
            Event::Text(t) => {
                if let Some(lang) = &code {
                    let text = t.strip_suffix('\n').unwrap_or(&t);
                    for line in text.split('\n') {
                        let mut p = FragmentParagraph {
                            style: ParagraphStyle { list: ListKind::CodeBlock, code_language: lang.clone(), ..Default::default() },
                            runs: Vec::new(),
                        };
                        p.push(line, &CharStyle::default());
                        out.push(p);
                    }
                    continue;
                }
                if !open {
                    cur.style = para_style(&lists, quote);
                    open = true;
                }
                let mut s = style.last().cloned().unwrap_or_default();
                if let Some(h) = heading {
                    s.bold = true;
                    if h.heading_level().is_some() {
                        s.font_size = Some(h.size());
                    }
                }
                cur.push(&t, &s);
            }
            Event::Code(t) => {
                if !open {
                    cur.style = para_style(&lists, quote);
                    open = true;
                }
                let mut s = style.last().cloned().unwrap_or_default();
                s.code = true;
                cur.push(&t, &s);
            }
            Event::TaskListMarker(checked) => {
                cur.style.list = ListKind::CheckBox;
                cur.style.checked = checked;
            }
            Event::SoftBreak => cur.push(" ", &style.last().cloned().unwrap_or_default()),
            Event::HardBreak => {
                let st = cur.style.clone();
                flush(&mut out, &mut cur, &mut open);
                cur.style = st;
                open = true;
            }
            Event::Html(h) | Event::InlineHtml(h) => {
                // HTML brut : on garde le texte des balises simples.
                let f = crate::html::parse_html(&h);
                for p in f.paragraphs {
                    for r in p.runs {
                        cur.push(&r.text, &r.style);
                    }
                }
            }
            Event::Rule => {
                flush(&mut out, &mut cur, &mut open);
            }
            _ => {}
        }
    }
    flush(&mut out, &mut cur, &mut open);
    if out.is_empty() {
        out.push(FragmentParagraph::default());
    }
    RichFragment { format: RICH_FORMAT, paragraphs: out }
}

fn escape_md(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '|' | '~') {
            o.push('\\');
        }
        o.push(c);
    }
    o
}

fn inline_md(p: &FragmentParagraph, plain_heading: bool) -> String {
    let mut o = String::new();
    for r in &p.runs {
        let s = &r.style;
        let raw = if s.code { format!("`{}`", r.text.replace('`', "\u{2035}")) } else { escape_md(&r.text) };
        let (lead, core, trail) = split_ws(&raw);
        let mut t = core.to_owned();
        if !t.is_empty() {
            if s.strikethrough {
                t = format!("~~{t}~~");
            }
            if s.italic {
                t = format!("*{t}*");
            }
            if s.bold && !plain_heading {
                t = format!("**{t}**");
            }
            if let Some(l) = &s.link {
                t = format!("[{t}]({})", l.replace(' ', "%20").replace(')', "%29"));
            }
        }
        o.push_str(lead);
        o.push_str(&t);
        o.push_str(trail);
    }
    o
}

fn split_ws(s: &str) -> (&str, &str, &str) {
    let core = s.trim();
    if core.is_empty() {
        return (s, "", "");
    }
    let a = s.find(core).unwrap_or(0);
    (&s[..a], core, &s[a + core.len()..])
}

/// Markdown d'un fragment.
pub fn to_markdown(f: &RichFragment) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut counters: Vec<u32> = Vec::new();
    let mut i = 0;
    let ps = &f.paragraphs;
    let mut prev_kind: Option<ListKind> = None;
    while i < ps.len() {
        let p = &ps[i];
        let kind = p.style.list;
        let is_list = matches!(kind, ListKind::Bullet | ListKind::Number | ListKind::CheckBox);
        // Ligne vide entre blocs de nature différente et entre paragraphes simples.
        if let Some(pk) = prev_kind {
            let both_list = is_list && matches!(pk, ListKind::Bullet | ListKind::Number | ListKind::CheckBox);
            let both_quote = kind == ListKind::BlockQuote && pk == ListKind::BlockQuote;
            if !both_list && !both_quote {
                lines.push(String::new());
            }
        }
        let indent = "   ".repeat(p.style.indent as usize);
        match kind {
            ListKind::CodeBlock => {
                let lang = p.style.code_language.clone();
                lines.push(format!("```{}", lang.clone().unwrap_or_default()));
                while i < ps.len() && ps[i].style.list == ListKind::CodeBlock && ps[i].style.code_language == lang {
                    lines.push(ps[i].text());
                    i += 1;
                }
                lines.push("```".into());
                prev_kind = Some(kind);
                counters.clear();
                continue;
            }
            ListKind::Bullet => lines.push(format!("{indent}- {}", inline_md(p, false))),
            ListKind::CheckBox => lines.push(format!("{indent}- [{}] {}", if p.style.checked { "x" } else { " " }, inline_md(p, false))),
            ListKind::Number => {
                let lvl = p.style.indent as usize;
                counters.truncate(lvl + 1);
                counters.resize(lvl + 1, 0);
                counters[lvl] += 1;
                lines.push(format!("{indent}{}. {}", counters[lvl], inline_md(p, false)));
            }
            ListKind::BlockQuote => lines.push(format!("> {}", inline_md(p, false))),
            ListKind::None => match heading_of(p).and_then(|h| h.heading_level()) {
                Some(level) => lines.push(format!("{} {}", "#".repeat(level as usize), inline_md(p, true))),
                None => lines.push(inline_md(p, false)),
            },
        }
        if !is_list {
            counters.clear();
        }
        prev_kind = Some(kind);
        i += 1;
    }
    let mut s = lines.join("\n");
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn import_markdown() {
        let f = parse_markdown("# Titre\n\nUn **gras** et *ital* `code` [lien](https://a.b)\n\n- a\n  - b\n- [x] fait\n1. un\n\n> cite\n\n```py\nx = 1\ny = 2\n```\n");
        let t: Vec<String> = f.paragraphs.iter().map(|p| p.text()).collect();
        assert_eq!(t, ["Titre", "Un gras et ital code lien", "a", "b", "fait", "un", "cite", "x = 1", "y = 2"]);
        let p = &f.paragraphs;
        assert_eq!(p[0].runs[0].style.font_size, Some(30.0));
        assert!(p[1].runs.iter().any(|r| r.style.code && r.text == "code"));
        assert_eq!((p[3].style.list, p[3].style.indent), (ListKind::Bullet, 1));
        assert!(p[4].style.list == ListKind::CheckBox && p[4].style.checked);
        assert_eq!(p[5].style.list, ListKind::Number);
        assert_eq!(p[6].style.list, ListKind::BlockQuote);
        assert_eq!(p[7].style.code_language.as_deref(), Some("python"));
    }

    #[test]
    fn markdown_roundtrip() {
        let src = "# Titre\n\nUn **gras** et *ital*\n\n- a\n   - b\n- [ ] c\n\n> q\n\n```rust\nfn a() {}\n```\n";
        let f = parse_markdown(src);
        let again = parse_markdown(&to_markdown(&f));
        assert_eq!(f.plain_text(), again.plain_text());
        assert_eq!(f, again);
    }
}
