//! Tests de propriétés : des suites aléatoires de commandes d'édition gardent le curseur et la
//! sélection valides, l'instantané de l'éditeur identique au modèle, la mise en page cohérente,
//! et tout s'annule jusqu'au texte vide.

// Images et géométrie de référence : polices embarquées requises.
#![cfg(feature = "embedded-fonts")]

mod common;

use common::engine;
use nb_model::op::BODY_TEXT;
use nb_model::prelude::*;
use nb_text::clipboard::PasteMode;
use nb_text::editor::{CharAttr, DeleteUnit, Key, KeyEvent, Modifiers, Movement};
use nb_text::layout::Flow;
use nb_text::{CaretPos, FieldSnapshot, TextEditor};
use proptest::prelude::*;

#[derive(Clone, Debug)]
enum Act {
    Type(String),
    Enter(bool),
    Back(u8),
    Del(u8),
    Move(u8, bool),
    Select(u16, u16),
    Toggle(u8),
    List(u8),
    Indent(bool),
    Paste,
    Preedit(String),
    Commit,
    Key(u8),
    Click(u16, u16, u8),
    Undo,
    Redo,
}

fn act() -> impl Strategy<Value = Act> {
    let text = prop_oneof![
        Just("a".to_string()),
        Just("é".to_string()),
        Just(" ".to_string()),
        Just("mot".to_string()),
        Just("👍".to_string()),
        Just("👨‍👩‍👧".to_string()),
        Just("שלום".to_string()),
        Just("中文".to_string()),
        Just("# ".to_string()),
        Just("- ".to_string()),
        Just("/".to_string()),
        Just(":".to_string()),
        Just("x\ny".to_string()),
    ];
    prop_oneof![
        4 => text.clone().prop_map(Act::Type),
        1 => any::<bool>().prop_map(Act::Enter),
        2 => (0u8..3).prop_map(Act::Back),
        1 => (0u8..3).prop_map(Act::Del),
        3 => (0u8..10, any::<bool>()).prop_map(|(m, e)| Act::Move(m, e)),
        1 => (any::<u16>(), any::<u16>()).prop_map(|(a, b)| Act::Select(a, b)),
        1 => (0u8..7).prop_map(Act::Toggle),
        1 => (0u8..6).prop_map(Act::List),
        1 => any::<bool>().prop_map(Act::Indent),
        1 => Just(Act::Paste),
        1 => text.prop_map(Act::Preedit),
        1 => Just(Act::Commit),
        1 => (0u8..6).prop_map(Act::Key),
        1 => (0u16..300, 0u16..300, 1u8..4).prop_map(|(x, y, c)| Act::Click(x, y, c)),
        1 => Just(Act::Undo),
        1 => Just(Act::Redo),
    ]
}

fn check(note: &Note, ed: &TextEditor) {
    let model = FieldSnapshot::from_rich_text(note.state().text(BODY_TEXT).unwrap_or(&Default::default()));
    assert_eq!(ed.snapshot(), &model, "instantané de l'éditeur ≠ modèle");
    let n = model.len;
    assert!(ed.selection.anchor <= n && ed.selection.focus <= n, "sélection hors champ : {:?} / {n}", ed.selection);
    assert_eq!(model.plain_text().chars().count(), n);
    if let Some(pe) = &ed.preedit {
        assert!(pe.at <= n);
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

    #[test]
    fn random_editing_keeps_invariants(acts in prop::collection::vec(act(), 1..80)) {
        let mut note = Note::new(NoteHeader::default(), SiteId(1));
        note.append_page();
        let mut ed = TextEditor::new(&note, BODY_TEXT);
        let mut eng = engine();
        let mut clip = None;
        let mut t = 0i64;
        let mut layout = eng.layout(ed.snapshot(), &Flow::new(160.0), &ed.overlay());
        for a in acts {
            t += 700;
            match a {
                Act::Type(s) => ed.insert_text(&mut note, &s, t),
                Act::Enter(shift) => ed.insert_paragraph(&mut note, shift, t),
                Act::Back(u) => ed.delete_backward(&mut note, [DeleteUnit::Char, DeleteUnit::Word, DeleteUnit::Line][u as usize], Some(&layout), t),
                Act::Del(u) => ed.delete_forward(&mut note, [DeleteUnit::Char, DeleteUnit::Word, DeleteUnit::Line][u as usize], Some(&layout), t),
                Act::Move(m, extend) => {
                    let mv = [
                        Movement::Left, Movement::Right, Movement::Up, Movement::Down, Movement::WordBackward,
                        Movement::WordForward, Movement::LineStart, Movement::LineEnd, Movement::ParagraphEnd, Movement::DocEnd,
                    ][m as usize];
                    ed.move_caret(&note, Some(&layout), mv, extend);
                }
                Act::Select(a, b) => {
                    let n = ed.len().max(1);
                    ed.set_selection(&note, a as usize % (n + 1), b as usize % (n + 1));
                }
                Act::Toggle(k) => {
                    let attr = [CharAttr::Bold, CharAttr::Italic, CharAttr::Underline, CharAttr::Strikethrough, CharAttr::Superscript, CharAttr::Subscript, CharAttr::Code][k as usize];
                    ed.toggle(&mut note, attr, t);
                }
                Act::List(k) => {
                    let kind = [ListKind::Bullet, ListKind::Number, ListKind::CheckBox, ListKind::BlockQuote, ListKind::CodeBlock, ListKind::None][k as usize];
                    ed.toggle_list(&mut note, kind, t);
                }
                Act::Indent(out) => ed.indent(&mut note, if out { -1 } else { 1 }, t),
                Act::Paste => match &clip {
                    None => clip = Some(ed.copy()),
                    Some(c) => ed.paste(&mut note, c, PasteMode::Rich, t),
                },
                Act::Preedit(s) => ed.set_preedit(&mut note, &s, None, t),
                Act::Commit => {
                    if let Some(pe) = ed.preedit.clone() {
                        ed.commit_preedit(&mut note, &pe.text, t);
                    }
                }
                Act::Key(k) => {
                    let key = [Key::Tab, Key::Escape, Key::Home, Key::End, Key::PageDown, Key::Backspace][k as usize].clone();
                    let mods = Modifiers { shift: k % 2 == 0, ..Default::default() };
                    ed.handle_key(&mut note, Some(&layout), &KeyEvent { key, mods }, t);
                }
                Act::Click(x, y, c) => {
                    ed.pointer_down(&mut note, &layout, nb_model::values::Point::new(x as f32, y as f32), c, Modifiers::default(), t);
                }
                Act::Undo => { ed.undo(&mut note); }
                Act::Redo => { ed.redo(&mut note); }
            }
            check(&note, &ed);
            layout = eng.layout(ed.snapshot(), &Flow::new(160.0), &ed.overlay());
            // La mise en page couvre tout le champ et le curseur a une géométrie finie.
            let total: usize = layout.paragraphs.iter().map(|p| p.char_len).sum::<usize>() + layout.paragraphs.len() - 1;
            prop_assert_eq!(total, ed.len());
            let r = layout.caret_rect(CaretPos::new(ed.selection.focus), 1.0);
            prop_assert!(r.origin.x.is_finite() && r.origin.y.is_finite() && r.size.height > 0.0);
            let hit = layout.hit(nb_model::values::Point::new(r.origin.x, r.origin.y + r.size.height / 2.0));
            prop_assert!(hit.pos <= ed.len());
        }
        // Tout s'annule jusqu'au champ vide.
        ed.preedit = None;
        let mut guard = 0;
        while note.can_undo() && guard < 500 {
            ed.undo(&mut note);
            guard += 1;
        }
        check(&note, &ed);
        prop_assert_eq!(ed.text(), "");
    }
}
