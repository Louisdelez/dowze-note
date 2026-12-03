//! Mesures : mise en page d'une note de texte de 50 pages et latence d'une frappe.
//!
//! ```text
//! CARGO_TARGET_DIR=target-text cargo run --release -p nb-text --example perf
//! ```

use std::time::Instant;

use nb_model::op::BODY_TEXT;
use nb_model::prelude::*;
use nb_text::layout::{Flow, Overlay};
use nb_text::style::LETTER;
use nb_text::{FieldSnapshot, FontOptions, FontSystem, TextEditor, TextEngine};

const WORDS: &[&str] = &[
    "le", "texte", "riche", "de", "la", "note", "s'affiche", "sur", "plusieurs", "lignes", "avec", "des", "styles", "variés",
    "et", "une", "mise", "en", "page", "rapide", "pour", "chaque", "frappe", "au", "clavier", "Dowze Note", "réécrit", "Notability",
];

fn paragraph(seed: &mut u64, words: usize) -> String {
    let mut s = String::new();
    for i in 0..words {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let w = WORDS[(*seed >> 33) as usize % WORDS.len()];
        if i > 0 {
            s.push(' ');
        }
        s.push_str(w);
    }
    s.push('.');
    s
}

fn pct(v: &mut [f64], p: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v[((v.len() as f64 - 1.0) * p).round() as usize]
}

fn main() {
    // --- Construction d'une note d'environ 50 pages Letter.
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    note.append_page();
    let mut seed = 7u64;
    let mut paras: Vec<(String, ParagraphStylePatch, bool)> = Vec::new();
    for i in 0..560 {
        let (text, style, heading) = if i % 40 == 0 {
            (format!("Chapitre {}", i / 40 + 1), ParagraphStylePatch::default(), true)
        } else if i % 13 == 0 {
            (paragraph(&mut seed, 10), ParagraphStylePatch { list: Some(ListKind::Bullet), ..Default::default() }, false)
        } else if i % 31 == 0 {
            (
                "fn main() { println!(\"bonjour\"); }".to_string(),
                ParagraphStylePatch { list: Some(ListKind::CodeBlock), code_language: Some(Some("rust".into())), ..Default::default() },
                false,
            )
        } else {
            (paragraph(&mut seed, 55), ParagraphStylePatch::default(), false)
        };
        paras.push((text, style, heading));
    }
    let full: String = paras.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join("\n");
    note.insert_text(BODY_TEXT, 0, &full);
    let mut pos = 0;
    for (text, style, heading) in &paras {
        let n = text.chars().count();
        if !style.is_empty() {
            note.set_paragraph_style(BODY_TEXT, pos..pos + n, style.clone());
        }
        if *heading {
            note.set_char_style(BODY_TEXT, pos..pos + n, CharStylePatch { font_size: Some(Some(24.0)), bold: Some(true), ..Default::default() });
        } else if n > 30 && pos % 3 == 0 {
            note.set_char_style(BODY_TEXT, pos + 3..pos + 12, CharStylePatch { bold: Some(true), ..Default::default() });
        }
        pos += n + 1;
    }
    let chars = note.state().text(BODY_TEXT).unwrap().len();

    // --- Instantané.
    let t = Instant::now();
    let snap = FieldSnapshot::from_rich_text(note.state().text(BODY_TEXT).unwrap());
    let snap_ms = t.elapsed().as_secs_f64() * 1e3;

    // --- Mise en page à froid, puis à chaud (cache).
    let flow = Flow::paged(LETTER, 36.0);
    let t = Instant::now();
    let mut engine = TextEngine::new(FontSystem::new(FontOptions::deterministic()));
    let font_ms = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    let l = engine.layout(&snap, &flow, &Overlay::default());
    let cold_ms = t.elapsed().as_secs_f64() * 1e3;
    let lines: usize = l.paragraphs.iter().map(|p| p.lines.len()).sum();
    let t = Instant::now();
    let l2 = engine.layout(&snap, &flow, &Overlay::default());
    let warm_ms = t.elapsed().as_secs_f64() * 1e3;
    assert_eq!(l2.page_count, l.page_count);

    // --- Frappes au milieu de la note : modèle + instantané + remise en page.
    let mut ed = TextEditor::new(&note, BODY_TEXT);
    let mid = snap.paragraphs[snap.paragraphs.len() / 2].start + 5;
    ed.set_selection(&note, mid, mid);
    let mut model_ms = Vec::new();
    let mut layout_ms = Vec::new();
    let mut total_ms = Vec::new();
    let mut now = 0;
    for i in 0..300 {
        now += 120;
        let c = ["a", "b", " ", "é"][i % 4];
        let t0 = Instant::now();
        ed.insert_text(&mut note, c, now);
        let t1 = Instant::now();
        let _ = engine.layout(ed.snapshot(), &flow, &ed.overlay());
        let t2 = Instant::now();
        model_ms.push((t1 - t0).as_secs_f64() * 1e3);
        layout_ms.push((t2 - t1).as_secs_f64() * 1e3);
        total_ms.push((t2 - t0).as_secs_f64() * 1e3);
    }
    let stats = engine.stats;

    println!("Note : {chars} caractères, {} paragraphes, {lines} lignes, {} pages Letter", snap.paragraphs.len(), l.page_count);
    println!("Base de polices (embarquées)      : {font_ms:7.1} ms");
    println!("Instantané du champ               : {snap_ms:7.1} ms");
    println!("Mise en page à froid (façonnage)  : {cold_ms:7.1} ms");
    println!("Mise en page à chaud (cache)      : {warm_ms:7.1} ms");
    println!(
        "Frappe — modèle + instantané      : p50 {:5.2} ms  p95 {:5.2} ms",
        pct(&mut model_ms.clone(), 0.5),
        pct(&mut model_ms, 0.95)
    );
    println!(
        "Frappe — remise en page           : p50 {:5.2} ms  p95 {:5.2} ms  (dernière : {} façonné, {} repris)",
        pct(&mut layout_ms.clone(), 0.5),
        pct(&mut layout_ms, 0.95),
        stats.shaped,
        stats.reused
    );
    println!(
        "Frappe — total                    : p50 {:5.2} ms  p95 {:5.2} ms",
        pct(&mut total_ms.clone(), 0.5),
        pct(&mut total_ms, 0.95)
    );
}
