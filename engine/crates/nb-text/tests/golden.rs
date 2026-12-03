//! Images de référence de la mise en page (`golden/*.png`), inspectées à l'œil puis figées.
//! `UPDATE_GOLDEN=1 cargo test -p nb-text --test golden` les régénère.

// Images et géométrie de référence : polices embarquées requises.
#![cfg(feature = "embedded-fonts")]

mod common;

use common::*;
use nb_model::prelude::*;
use nb_model::text::{Alignment, WritingDirection};
use nb_text::layout::{Flow, LineGrid, Overlay, Preedit};

fn cs() -> CharStylePatch {
    CharStylePatch::default()
}

fn ps() -> ParagraphStylePatch {
    ParagraphStylePatch::default()
}

#[test]
fn golden_styles() {
    let mut d = Doc::new();
    let p = d.plain("Grand titre");
    d.style(p, "Grand titre", CharStylePatch { font_size: Some(Some(36.0)), bold: Some(true), ..cs() });
    let p = d.plain("Titre 1 · Titre 2 · Titre 3");
    d.style(p, "Titre 1", CharStylePatch { font_size: Some(Some(30.0)), bold: Some(true), ..cs() });
    d.style(p, "Titre 2", CharStylePatch { font_size: Some(Some(24.0)), bold: Some(true), ..cs() });
    d.style(p, "Titre 3", CharStylePatch { font_size: Some(Some(18.0)), bold: Some(true), ..cs() });
    let p = d.plain("Gras, italique, souligné, barré, surligné, couleur, x2 et H2O.");
    d.style(p, "Gras", CharStylePatch { bold: Some(true), ..cs() });
    d.style(p, "italique", CharStylePatch { italic: Some(true), ..cs() });
    d.style(p, "souligné", CharStylePatch { underline: Some(true), ..cs() });
    d.style(p, "barré", CharStylePatch { strikethrough: Some(true), ..cs() });
    d.style(p, "surligné", CharStylePatch { highlight: Some(Some(Color::HIGHLIGHTER)), ..cs() });
    d.style(p, "couleur", CharStylePatch { color: Some(Some(Color::rgb(0xe1, 0x4e, 0x41))), ..cs() });
    d.style(p, "2 et", CharStylePatch { superscript: Some(true), ..cs() });
    d.style(p, "2O", CharStylePatch { subscript: Some(true), ..cs() });
    let p = d.plain("Code en ligne `let x = 1;` et un lien vers dowze-note.app ici.");
    d.style(p, "let x = 1;", CharStylePatch { code: Some(true), ..cs() });
    d.style(p, "dowze-note.app", CharStylePatch { link: Some(Some("https://dowze-note.app".into())), ..cs() });
    let p = d.plain("Légende 12 pt en JetBrains Mono, et Inter 21 pt gras italique.");
    d.style(p, "Légende 12 pt en JetBrains Mono", CharStylePatch { font_size: Some(Some(12.0)), font_family: Some(Some("JetBrains Mono".into())), ..cs() });
    d.style(p, "Inter 21 pt gras italique", CharStylePatch { font_size: Some(Some(21.0)), bold: Some(true), italic: Some(true), ..cs() });
    d.para("Paragraphe centré, interligne 1,5 : le texte se coupe sur plusieurs lignes à l'intérieur de la largeur disponible.", ParagraphStylePatch { alignment: Some(Alignment::Center), line_spacing: Some(1.5), ..ps() });
    d.para("Paragraphe aligné à droite.", ParagraphStylePatch { alignment: Some(Alignment::Right), ..ps() });
    let mut e = engine();
    let l = e.layout(&d.snapshot(), &Flow::new(440.0), &Overlay::default());
    assert_eq!(l.paragraphs.len(), 7);
    check_golden("styles", &l.display, 460.0, l.bottom + 10.0, |c| c.offset = nb_model::values::Point::new(10.0, 5.0));
}

#[test]
fn golden_lists_quotes_code() {
    let mut d = Doc::new();
    d.para("Courses", ps());
    d.para("Pommes", ParagraphStylePatch { list: Some(ListKind::Bullet), ..ps() });
    d.para("Golden", ParagraphStylePatch { list: Some(ListKind::Bullet), indent: Some(1), ..ps() });
    d.para("Bio", ParagraphStylePatch { list: Some(ListKind::Bullet), indent: Some(2), ..ps() });
    d.para("Poires", ParagraphStylePatch { list: Some(ListKind::Bullet), ..ps() });
    d.para("Préchauffer le four", ParagraphStylePatch { list: Some(ListKind::Number), ..ps() });
    d.para("Mélanger", ParagraphStylePatch { list: Some(ListKind::Number), ..ps() });
    d.para("la farine", ParagraphStylePatch { list: Some(ListKind::Number), indent: Some(1), ..ps() });
    d.para("le sucre", ParagraphStylePatch { list: Some(ListKind::Number), indent: Some(1), ..ps() });
    d.para("Cuire 30 min", ParagraphStylePatch { list: Some(ListKind::Number), ..ps() });
    d.para("Réviser le chapitre 3", ParagraphStylePatch { list: Some(ListKind::CheckBox), checked: Some(true), ..ps() });
    d.para("Rendre le devoir", ParagraphStylePatch { list: Some(ListKind::CheckBox), ..ps() });
    d.para("Le texte d'une citation reste en retrait derrière une barre verticale, même sur plusieurs lignes.", ParagraphStylePatch { list: Some(ListKind::BlockQuote), ..ps() });
    let code = ParagraphStylePatch { list: Some(ListKind::CodeBlock), code_language: Some(Some("rust".into())), ..ps() };
    d.para("// Somme des carrés", code.clone());
    d.para("fn somme(v: &[i32]) -> i32 {", code.clone());
    d.para("    v.iter().map(|x| x * x).sum()", code.clone());
    d.para("}", code);
    let py = ParagraphStylePatch { list: Some(ListKind::CodeBlock), code_language: Some(Some("python".into())), ..ps() };
    d.plain("Python :");
    d.para("def hello(name: str) -> None:", py.clone());
    d.para("    print(f\"Bonjour {name}\")  # 42", py);
    d.plain("Fin.");
    let mut e = engine();
    let l = e.layout(&d.snapshot(), &Flow::new(400.0), &Overlay::default());
    assert_eq!(l.code_blocks.len(), 2);
    assert_eq!(l.code_blocks[0].language.as_deref(), Some("rust"));
    check_golden("lists_quotes_code", &l.display, 420.0, l.bottom + 10.0, |c| c.offset = nb_model::values::Point::new(10.0, 5.0));
}

#[test]
fn golden_bidi() {
    let mut d = Doc::new();
    d.plain("English text with עברית inside and back.");
    d.plain("مرحبا بالعالم، هذا نص عربي طويل يلتف على عدة أسطر داخل العرض المتاح.");
    d.plain("שלום עולם! זהו טקסט בעברית עם 123 מספרים.");
    d.para("Forced RTL paragraph", ParagraphStylePatch { direction: Some(WritingDirection::RightToLeft), ..ps() });
    d.para("نقطة", ParagraphStylePatch { list: Some(ListKind::Bullet), ..ps() });
    d.para("مهمة", ParagraphStylePatch { list: Some(ListKind::CheckBox), ..ps() });
    let mut e = engine();
    let l = e.layout(&d.snapshot(), &Flow::new(300.0), &Overlay::default());
    assert!(l.paragraphs[1].shaped.rtl && !l.paragraphs[0].shaped.rtl && l.paragraphs[3].shaped.rtl);
    check_golden("bidi", &l.display, 320.0, l.bottom + 10.0, |c| c.offset = nb_model::values::Point::new(10.0, 5.0));
}

#[test]
fn golden_paper_lines_and_wrap() {
    let mut d = Doc::new();
    let p = d.plain("Titre aligné sur les lignes");
    d.style(p, "Titre aligné sur les lignes", CharStylePatch { font_size: Some(Some(30.0)), bold: Some(true), ..cs() });
    for _ in 0..3 {
        d.plain("Le texte s'aligne sur les lignes du papier et contourne l'image placée à droite : chaque ligne qui croise l'objet est raccourcie, puis reprend toute la largeur sous lui.");
    }
    let mut e = engine();
    let mut flow = Flow::new(400.0);
    flow.grid = Some(LineGrid { spacing: 24.0, origin: 0.0, baseline_offset: 5.0 });
    let obstacle = nb_model::values::Rect { origin: nb_model::values::Point::new(230.0, 60.0), size: nb_model::values::Size::new(170.0, 110.0) };
    flow.exclusions.push(obstacle);
    let l = e.layout(&d.snapshot(), &flow, &Overlay::default());
    // Toutes les lignes de base tombent sur la grille.
    for p in &l.paragraphs {
        for line in &p.lines {
            let k = (line.baseline + 5.0) / 24.0;
            assert!((k - k.round()).abs() < 0.01, "ligne de base hors grille : {}", line.baseline);
        }
    }
    let h = l.bottom + 10.0;
    check_golden("paper_lines_wrap", &l.display, 420.0, h, |c| {
        c.offset = nb_model::values::Point::new(10.0, 5.0);
        let mut grid = nb_text::DisplayList::new();
        let mut y = 24.0;
        while y < h {
            grid.push(nb_text::DisplayItem::Line {
                from: nb_model::values::Point::new(-10.0, y),
                to: nb_model::values::Point::new(410.0, y),
                color: Color::rgb(167, 182, 208),
                width: 0.5,
            });
            y += 24.0;
        }
        grid.push(nb_text::DisplayItem::FillRect { rect: obstacle, color: Color::rgb(0x9b, 0xd1, 0x9d), radius: 4.0 });
        c.draw(&grid);
    });
}

#[test]
fn golden_preedit_and_spelling() {
    let mut d = Doc::new();
    d.plain("Une fote d'orthographe et une saisie ");
    let mut e = engine();
    let snap = d.snapshot();
    let overlay = Overlay {
        preedit: Some(Preedit { at: snap.len, text: "composé".into(), cursor: None }),
        misspellings: std::iter::once(4..8).collect(),
        typing_style: None,
    };
    let l = e.layout(&snap, &Flow::new(400.0), &overlay);
    check_golden("preedit_spelling", &l.display, 420.0, l.bottom + 10.0, |c| c.offset = nb_model::values::Point::new(10.0, 5.0));
}

/// Instantané textuel de la mise en page (coupures de lignes, lignes de base, marqueurs) :
/// plus stable qu'une image pour repérer une régression de coupure.
#[test]
fn layout_lines_snapshot() {
    let mut d = Doc::new();
    let p = d.plain("Titre de section");
    d.style(p, "Titre de section", CharStylePatch { font_size: Some(Some(24.0)), bold: Some(true), ..cs() });
    d.plain("Un paragraphe ordinaire, assez long pour être coupé en plusieurs lignes dans une colonne de 260 points de large.");
    d.para("premier point", ParagraphStylePatch { list: Some(ListKind::Number), ..ps() });
    d.para("second point, lui aussi un peu plus long que la ligne", ParagraphStylePatch { list: Some(ListKind::Number), ..ps() });
    d.para("sous-point", ParagraphStylePatch { list: Some(ListKind::Number), indent: Some(1), ..ps() });
    d.para("let x = 1; // commentaire", ParagraphStylePatch { list: Some(ListKind::CodeBlock), code_language: Some(Some("rust".into())), ..ps() });
    d.para("مرحبا بالعالم", ps());
    let mut e = engine();
    let l = e.layout(&d.snapshot(), &Flow::new(260.0), &Overlay::default());
    let snap = d.snapshot();
    let mut out = String::new();
    for (i, p) in l.paragraphs.iter().enumerate() {
        let text: Vec<char> = snap.paragraphs[i].text.chars().collect();
        let marker = match &p.marker {
            Some(m) => format!(" [{:?} @{:.0},{:.0}]", m.kind, m.rect.origin.x, m.rect.origin.y),
            None => String::new(),
        };
        out.push_str(&format!("¶{i} {:?} rtl={}{marker}\n", p.style.list, p.shaped.rtl));
        for line in &p.lines {
            let s: String = text[line.chars.0 - p.start..line.chars.1.min(p.start + p.char_len) - p.start].iter().collect();
            out.push_str(&format!("  top {:6.1} base {:6.1} bottom {:6.1} | {s}\n", line.top, line.baseline, line.bottom));
        }
    }
    let path = golden_dir().join("layout_lines.txt");
    if std::env::var("UPDATE_GOLDEN").is_ok_and(|v| v == "1") || !path.exists() {
        std::fs::write(&path, &out).unwrap();
    }
    let expected = std::fs::read_to_string(&path).unwrap();
    assert_eq!(out, expected, "mise en page modifiée (UPDATE_GOLDEN=1 pour accepter)");
}
