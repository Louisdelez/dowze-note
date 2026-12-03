//! Exports : SVG (par page), PDF (vectoriel, multipage), archive native
//! `.dowzenote` (zip : note.json + médias) et texte brut / Markdown.

pub mod archive;
pub mod pdf;
pub mod svg;

pub use archive::{read_archive, write_archive, write_library_archive};
pub use pdf::note_to_pdf;
pub use svg::page_to_svg;

use crate::model::{Element, Note};

/// Export Markdown : titre, zones de texte par page, transcriptions et cartes.
pub fn note_to_markdown(note: &Note) -> String {
    let mut s = format!("# {}\n\n", note.title);
    for (i, p) in note.pages.iter().enumerate() {
        let texts: Vec<&str> = p
            .elements
            .iter()
            .filter_map(|e| if let Element::Text(t) = e { Some(t.text.trim()) } else { None })
            .filter(|t| !t.is_empty())
            .collect();
        let strokes = p.strokes().count();
        if texts.is_empty() && strokes == 0 {
            continue;
        }
        s.push_str(&format!("## Page {}\n\n", i + 1));
        for t in texts {
            s.push_str(t);
            s.push_str("\n\n");
        }
        if strokes > 0 {
            s.push_str(&format!("_{} trait(s) manuscrit(s)_\n\n", strokes));
        }
    }
    for r in &note.recordings {
        if r.transcript.is_empty() {
            continue;
        }
        s.push_str(&format!("## Transcription — {}\n\n", if r.title.is_empty() { "enregistrement" } else { &r.title }));
        for seg in &r.transcript {
            let sec = seg.start_ms / 1000;
            s.push_str(&format!("- [{:02}:{:02}] {}\n", sec / 60, sec % 60, seg.text.trim()));
        }
        s.push('\n');
    }
    if !note.flashcards.is_empty() {
        s.push_str("## Cartes de révision\n\n");
        for c in &note.flashcards {
            s.push_str(&format!("- **{}** — {}\n", c.front, c.back));
        }
    }
    s
}

/// Nom de fichier sûr à partir d'un titre.
pub fn safe_filename(title: &str, ext: &str) -> String {
    let base: String = title
        .chars()
        .map(|c| if c.is_alphanumeric() || " -_.".contains(c) { c } else { '_' })
        .collect::<String>()
        .trim()
        .chars()
        .take(80)
        .collect();
    let base = if base.is_empty() { "note".to_string() } else { base };
    format!("{base}.{ext}")
}
