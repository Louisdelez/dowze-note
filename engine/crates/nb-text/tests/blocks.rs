//! Tableaux, formules, zones de texte, vue texte seul.

// Images et géométrie de référence : polices embarquées requises.
#![cfg(feature = "embedded-fonts")]

mod common;

use common::*;
use nb_model::op::BODY_TEXT;
use nb_model::prelude::*;
use nb_model::state::TextKey;
use nb_text::layout::{Flow, Overlay};
use nb_text::math::{latex_to_typst, MathRenderer};
use nb_text::table::{self, TableModel};
use nb_text::textbox::{layout_text_box, BoxSizing};
use nb_text::textonly::{is_text_only_eligible, layout_text_only, text_fields_in_order, word_count};
use nb_text::{FieldSnapshot, TextEditor};

fn note() -> (Note, PageId) {
    let mut n = Note::new(NoteHeader::default(), SiteId(1));
    let p = n.append_page();
    (n, p)
}

#[test]
fn table_axes_cells_and_layout() {
    let (mut n, page) = note();
    let t = table::create_table(&mut n, page, Point::new(40.0, 40.0), 2, 3, true);
    let m = TableModel::read(n.state(), t).unwrap();
    assert_eq!((m.rows.len(), m.columns.len(), m.header_row), (2, 3, true));
    // Saisie dans des cellules.
    let texts = [["Matière", "Note", "Coef."], ["Maths", "17", "4"]];
    for (r, row) in texts.iter().enumerate() {
        for (c, s) in row.iter().enumerate() {
            let f = table::cell_field(&mut n, t, r, c).unwrap();
            let mut ed = TextEditor::new(&n, f);
            ed.insert_text(&mut n, s, 0);
        }
    }
    // Insertion d'une ligne à la fin et d'une colonne au début, suppression, redimensionnement.
    table::insert_axis(&mut n, t, Axis::Rows, 2, 1).unwrap();
    let f = table::cell_field(&mut n, t, 2, 0).unwrap();
    let mut ed = TextEditor::new(&n, f);
    ed.insert_text(&mut n, "Physique et chimie, un intitulé long qui passe à la ligne", 0);
    table::insert_axis(&mut n, t, Axis::Columns, 0, 1).unwrap();
    table::delete_axis(&mut n, t, Axis::Columns, 0).unwrap();
    table::resize_axis(&mut n, t, Axis::Columns, 0, 160.0).unwrap();
    let m = TableModel::read(n.state(), t).unwrap();
    assert_eq!((m.rows.len(), m.columns.len()), (3, 3));
    assert_eq!(m.column_widths[0], 160.0);
    assert_eq!(m.next_cell(0, 2, false), Some((1, 0)));
    assert_eq!(m.next_cell(0, 0, true), None);
    let mut e = engine();
    let l = table::layout_table(&mut e, n.state(), t, None).unwrap();
    assert_eq!(l.cells.len(), 9);
    // La ligne longue s'agrandit au contenu.
    assert!(l.row_y[3] - l.row_y[2] > 40.0, "{:?}", l.row_y);
    let (r, c, pos) = l.hit(Point::new(170.0, 10.0)).unwrap();
    assert_eq!((r, c), (0, 1));
    assert!(pos.pos <= 4);
    assert_eq!(l.border_at(Point::new(160.0, 50.0)).map(|b| b.1), Some(0));
    table::set_header_row(&mut n, t, false);
    assert!(!TableModel::read(n.state(), t).unwrap().header_row);
    table::set_header_row(&mut n, t, true);
    let l = table::layout_table(&mut e, n.state(), t, None).unwrap();
    check_golden("table", &l.display, l.size.width + 20.0, l.size.height + 20.0, |c| c.offset = Point::new(10.0, 10.0));
}

#[test]
fn math_layout() {
    let samples = [
        r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}",
        r"\int_0^{\infty} e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}",
        r"\sum_{k=1}^{n} k = \frac{n(n+1)}{2}",
        r"A = \begin{pmatrix} 1 & 2 \\ 3 & 4 \end{pmatrix}, \quad \det A = -2",
        r"f(x) = \begin{cases} x^2 & \text{si } x \geq 0 \\ -x & \text{sinon} \end{cases}",
        r"\lim_{n \to \infty} \left(1 + \frac{1}{n}\right)^n = e",
    ];
    let mut r = MathRenderer::new();
    let mut list = nb_text::DisplayList::new();
    let mut y = 10.0;
    let mut w: f32 = 0.0;
    for s in samples {
        match r.render(s, 20.0, Color::rgb(0x17, 0x1a, 0x20)) {
            Ok(m) => {
                assert!(m.width > 20.0 && m.height > 10.0, "{s} → {m:?}");
                assert!(m.display.glyph_count() > 3);
                list.extend_translated(&m.display, 10.0, y);
                y += m.height + 16.0;
                w = w.max(m.width);
            }
            Err(e) => {
                if cfg!(feature = "math") {
                    panic!("{s} : {e} ({})", latex_to_typst(s).0);
                }
            }
        }
    }
    // Le cache rend le même résultat.
    let a = r.render(samples[0], 20.0, Color::BLACK);
    let b = r.render(samples[0], 20.0, Color::BLACK);
    assert_eq!(a, b);
    if cfg!(feature = "math") {
        check_golden("math", &list, w + 20.0, y, |_| {});
    }
}

#[test]
fn text_box_sizing() {
    let (mut n, page) = note();
    let b = n.create_text_block(page, Point::new(100.0, 100.0));
    let mut ed = TextEditor::new(&n, b);
    ed.insert_text(&mut n, "Une zone de texte qui grandit avec son contenu, ligne après ligne, sans jamais déborder du cadre.", 0);
    let block = n.state().block(b).unwrap().state.clone();
    assert_eq!(block.size.value, Size::new(240.0, 120.0));
    let mut e = engine();
    let snap = ed.snapshot().clone();
    let auto = layout_text_box(&mut e, &snap, &block, BoxSizing::AutoHeight, None, &Overlay::default());
    assert_eq!(auto.size.width, 240.0);
    assert!(auto.size.height >= 120.0);
    assert_eq!(auto.content_origin, Point::new(5.0, 3.0));
    let fixed = layout_text_box(&mut e, &FieldSnapshot::from_plain(&"mot ".repeat(80)), &block, BoxSizing::Fixed, None, &Overlay::default());
    assert!(fixed.overflow && fixed.size.height == 120.0);
    let fit = layout_text_box(&mut e, &FieldSnapshot::from_plain("Court"), &block, BoxSizing::AutoWidth { max_width: 400.0 }, None, &Overlay::default());
    assert!(fit.size.width < 60.0 && fit.size.width > 30.0, "{:?}", fit.size);
}

#[test]
fn text_only_view() {
    let (mut n, page) = note();
    let mut body = TextEditor::new(&n, BODY_TEXT);
    body.insert_text(&mut n, "Corps de la note.", 0);
    let low = n.create_text_block(page, Point::new(40.0, 500.0));
    let high = n.create_text_block(page, Point::new(300.0, 120.0));
    TextEditor::new(&n, low).insert_text(&mut n, "Zone basse", 0);
    TextEditor::new(&n, high).insert_text(&mut n, "Zone haute", 0);
    let t = table::create_table(&mut n, page, Point::new(40.0, 300.0), 1, 2, false);
    let c = table::cell_field(&mut n, t, 0, 1).unwrap();
    TextEditor::new(&n, c).insert_text(&mut n, "cellule", 0);
    let order = text_fields_in_order(n.state());
    assert_eq!(order.len(), 4);
    assert_eq!(order[0], TextKey::Body);
    assert_eq!(order[1], TextKey::Entity(high));
    assert!(matches!(order[2], TextKey::Cell { .. }));
    assert_eq!(order[3], TextKey::Entity(low));
    assert_eq!(word_count(n.state()), 4 + 2 + 2 + 1);
    assert!(is_text_only_eligible(n.state()));
    let mut e = engine();
    let v = layout_text_only(&mut e, n.state(), 320.0, None);
    assert_eq!(v.sections.len(), 4);
    assert!(v.sections.windows(2).all(|w| w[0].layout.bottom < w[1].layout.paragraphs[0].top));
    let (i, _) = v.hit(Point::new(5.0, v.sections[2].layout.paragraphs[0].top + 2.0)).unwrap();
    assert_eq!(i, 2);
    check_golden("text_only", &v.display, 340.0, v.height + 20.0, |c| c.offset = Point::new(10.0, 10.0));
    // De l'encre rend la note inéligible.
    n.create_ink(page, Point::new(1.0, 1.0), InkProps::default());
    assert!(!is_text_only_eligible(n.state()));
}

#[test]
fn paged_flow_breaks_lines_across_pages() {
    let mut d = Doc::new();
    for i in 0..40 {
        d.plain(&format!("Paragraphe {i} : un texte assez long pour occuper deux lignes dans la colonne de la page."));
    }
    let mut e = engine();
    let page = Size::new(300.0, 260.0);
    let flow = Flow::paged(page, 36.0);
    let l = e.layout(&d.snapshot(), &flow, &Overlay::default());
    assert!(l.page_count > 3, "{} pages", l.page_count);
    for p in &l.paragraphs {
        for line in &p.lines {
            let k = (line.top / 260.0).floor();
            let top = k * 260.0 + 36.0;
            let bottom = (k + 1.0) * 260.0 - 36.0;
            assert!(line.top >= top - 0.01 && line.bottom <= bottom + 0.01, "ligne hors zone : {line:?}");
        }
    }
    // Sans pages : une seule colonne continue.
    let l2 = e.layout(&d.snapshot(), &Flow::pageless(300.0, 36.0), &Overlay::default());
    assert_eq!(l2.page_count, 1);
    assert!(l2.bottom < l.bottom);
    // Les paragraphes sont repris du cache à la deuxième mise en page.
    let l3 = e.layout(&d.snapshot(), &flow, &Overlay::default());
    assert_eq!(e.stats.shaped, 0);
    assert_eq!(l3.bottom, l.bottom);
}

#[cfg(target_os = "macos")]
#[test]
fn golden_system_fallback_cjk_emoji() {
    // Polices du système : CJK et émojis couleur (référence propre à macOS).
    let mut d = Doc::new();
    d.plain("中文排版：汉字、かな、한국어 의 줄바꿈 테스트입니다。");
    d.plain("Émojis : 👍 🎉 🇫🇷 👨‍👩‍👧 ❤️ et texte.");
    let mut e = nb_text::TextEngine::new(nb_text::FontSystem::new(nb_text::FontOptions { system_fonts: true, bundled_fonts: true }));
    let l = e.layout(&d.snapshot(), &Flow::new(260.0), &Overlay::default());
    assert!(l.paragraphs[0].lines.len() >= 2);
    let mut c = nb_text::raster::Canvas::new(280.0, l.bottom + 10.0, 2.0, Color::WHITE);
    c.offset = Point::new(10.0, 5.0);
    c.draw(&l.display);
    let png = c.to_png();
    // Pas de comparaison stricte (polices du système) : l'image est écrite pour inspection.
    std::fs::write(golden_dir().join("system_cjk_emoji.png"), png).unwrap();
}
