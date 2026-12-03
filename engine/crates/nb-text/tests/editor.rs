//! Moteur d'édition : saisie, annulation groupée, raccourcis Markdown, menus, presse-papiers,
//! IME, recherche, géométrie, éditions distantes.

// Images et géométrie de référence : polices embarquées requises.
#![cfg(feature = "embedded-fonts")]

mod common;

use common::*;
use nb_model::op::BODY_TEXT;
use nb_model::prelude::*;
use nb_text::clipboard::{ClipboardData, PasteMode};
use nb_text::editor::{CharAttr, DeleteUnit, Key, KeyEvent, Modifiers, Movement, UiRequest};
use nb_text::find::FindOptions;
use nb_text::layout::Flow;
use nb_text::slash::SlashCommand;
use nb_text::{CaretPos, FieldLayout, TextEditor, TextEngine};

fn setup() -> (Note, TextEditor) {
    let mut note = Note::new(NoteHeader::default(), SiteId(1));
    note.append_page();
    let ed = TextEditor::new(&note, BODY_TEXT);
    (note, ed)
}

fn typ(note: &mut Note, ed: &mut TextEditor, s: &str, t0: i64) -> i64 {
    let mut t = t0;
    for c in s.chars() {
        if c == '\n' {
            ed.insert_paragraph(note, false, t);
        } else {
            ed.insert_text(note, &c.to_string(), t);
        }
        t += 50;
    }
    t
}

fn layout(e: &mut TextEngine, ed: &TextEditor, w: f32) -> FieldLayout {
    e.layout(ed.snapshot(), &Flow::new(w), &ed.overlay())
}

fn key(k: Key) -> KeyEvent {
    KeyEvent::plain(k)
}

fn cmd(c: char) -> KeyEvent {
    KeyEvent { key: Key::Char(c), mods: Modifiers { meta: true, ..Default::default() } }
}

#[test]
fn typing_is_grouped_for_undo_within_two_seconds() {
    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "Bonjour", 0);
    typ(&mut note, &mut ed, " le monde", t + 2500);
    assert_eq!(ed.text(), "Bonjour le monde");
    ed.undo(&mut note);
    assert_eq!(ed.text(), "Bonjour");
    ed.undo(&mut note);
    assert_eq!(ed.text(), "");
    ed.redo(&mut note);
    assert_eq!(ed.text(), "Bonjour");
    // Une suppression ouvre une nouvelle étape.
    ed.move_caret(&note, None, Movement::DocEnd, false);
    ed.delete_backward(&mut note, DeleteUnit::Char, None, 10_000);
    ed.delete_backward(&mut note, DeleteUnit::Char, None, 10_100);
    assert_eq!(ed.text(), "Bonjo");
    ed.undo(&mut note);
    assert_eq!(ed.text(), "Bonjour");
}

#[test]
fn bold_toggle_on_empty_selection_applies_to_next_keystrokes() {
    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "a ", 0);
    ed.handle_key(&mut note, None, &cmd('b'), t);
    let t = typ(&mut note, &mut ed, "gras", t + 10);
    ed.handle_key(&mut note, None, &cmd('b'), t);
    typ(&mut note, &mut ed, " fin", t + 10);
    let runs = &ed.snapshot().paragraphs[0].runs;
    let texts: Vec<(&str, bool)> = runs.iter().map(|r| (&ed.snapshot().paragraphs[0].text[..], r.style.bold)).map(|(_, b)| ("", b)).collect();
    assert_eq!(texts.len(), 3, "{runs:?}");
    assert_eq!(ed.text(), "a gras fin");
    assert!(!runs[0].style.bold && runs[1].style.bold && !runs[2].style.bold);
    assert_eq!(runs[1].range, 2..6);
    // Bascule sur une sélection.
    ed.set_selection(&note, 0, 1);
    ed.toggle(&mut note, CharAttr::Italic, 5000);
    assert!(ed.snapshot().paragraphs[0].runs[0].style.italic);
    assert_eq!(ed.attributes().italic, Some(true));
    ed.set_selection(&note, 0, 4);
    assert_eq!(ed.attributes().bold, None, "mixte");
}

#[test]
fn markdown_shortcuts() {
    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "# Titre\n", 0);
    {
        let p = &ed.snapshot().paragraphs[0];
        assert_eq!(p.text, "Titre");
        assert_eq!(p.runs[0].style.font_size, Some(30.0));
        assert!(p.runs[0].style.bold);
    }
    // Après un titre, le paragraphe suivant revient au corps.
    let t = typ(&mut note, &mut ed, "corps\n- puce\n1. un\n[] case\n> cite\n", t);
    let s = ed.snapshot();
    assert_eq!(s.paragraphs[1].runs[0].style.font_size, None);
    assert!(!s.paragraphs[1].runs[0].style.bold);
    let kinds: Vec<_> = s.paragraphs.iter().map(|p| (p.text.as_str(), p.style.list)).collect();
    assert_eq!(&kinds[2..6], &[("puce", ListKind::Bullet), ("un", ListKind::Number), ("case", ListKind::CheckBox), ("cite", ListKind::BlockQuote)]);
    // Entrée dans une citation en sort.
    assert_eq!(s.paragraphs[6].style.list, ListKind::None);
    let t = typ(&mut note, &mut ed, "```rust\nfn main() {}", t);
    let s = ed.snapshot();
    let last = s.paragraphs.last().unwrap();
    assert_eq!(last.style.list, ListKind::CodeBlock);
    assert_eq!(last.style.code_language.as_deref(), Some("rust"));
    assert_eq!(last.text, "fn main() {}");
    // Raccourci annulable : « - » revient.
    let (mut n2, mut e2) = setup();
    typ(&mut n2, &mut e2, "- ", t);
    assert_eq!(e2.snapshot().paragraphs[0].style.list, ListKind::Bullet);
    e2.undo(&mut n2);
    assert_eq!(e2.text(), "- ");
    assert_eq!(e2.snapshot().paragraphs[0].style.list, ListKind::None);
}

#[test]
fn list_enter_and_backspace_rules() {
    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "- a\nb\n", 0);
    let s = ed.snapshot();
    assert_eq!(s.paragraphs.len(), 3);
    assert!(s.paragraphs.iter().all(|p| p.style.list == ListKind::Bullet));
    // Entrée sur un élément vide : sortie de la liste.
    ed.insert_paragraph(&mut note, false, t);
    let s = ed.snapshot();
    assert_eq!(s.paragraphs.len(), 3);
    assert_eq!(s.paragraphs[2].style.list, ListKind::None);
    // Tab indente, Maj+Tab désindente ; Retour arrière en début retire d'abord la puce.
    ed.set_selection(&note, 2, 2);
    ed.handle_key(&mut note, None, &key(Key::Tab), t + 3000);
    assert_eq!(ed.snapshot().paragraphs[1].style.indent, 1);
    ed.handle_key(&mut note, None, &key(Key::Backspace), t + 3100);
    assert_eq!(ed.snapshot().paragraphs[1].style.indent, 0);
    ed.handle_key(&mut note, None, &key(Key::Backspace), t + 3200);
    assert_eq!(ed.snapshot().paragraphs[1].style.list, ListKind::None);
    ed.handle_key(&mut note, None, &key(Key::Backspace), t + 3300);
    assert_eq!(ed.text(), "ab\n");
    // Case cochée : la nouvelle ligne n'est pas cochée.
    let (mut n2, mut e2) = setup();
    let t = typ(&mut n2, &mut e2, "[x] fait\nsuite", 0);
    let s = e2.snapshot();
    assert!(s.paragraphs[0].style.checked && !s.paragraphs[1].style.checked);
    assert_eq!(s.paragraphs[1].style.list, ListKind::CheckBox);
    e2.toggle_checkbox(&mut n2, 1, t);
    assert!(e2.snapshot().paragraphs[1].style.checked);
}

#[test]
fn slash_and_emoji_menus() {
    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "/co", 0);
    assert_eq!(ed.slash.as_ref().and_then(|m| m.selected()), Some(SlashCommand::CodeBlock));
    ed.handle_key(&mut note, None, &key(Key::Enter), t);
    assert!(ed.slash.is_none());
    assert_eq!(ed.text(), "");
    assert_eq!(ed.snapshot().paragraphs[0].style.list, ListKind::CodeBlock);

    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "x /tit", 0);
    ed.handle_key(&mut note, None, &key(Key::Down), t);
    ed.handle_key(&mut note, None, &key(Key::Enter), t);
    assert_eq!(ed.text(), "x ");
    assert_eq!(ed.snapshot().paragraphs[0].runs[0].style.font_size, Some(24.0));
    // Une requête sans résultat ferme le menu ; Échap aussi.
    let t = typ(&mut note, &mut ed, " /zzz", t + 100);
    assert!(ed.slash.is_none());
    typ(&mut note, &mut ed, " /", t);
    assert!(ed.slash.is_some());
    ed.handle_key(&mut note, None, &key(Key::Escape), t + 50);
    assert!(ed.slash.is_none());

    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "chaud :fir", 0);
    assert!(ed.emoji.as_ref().is_some_and(|m| m.visible()));
    ed.handle_key(&mut note, None, &key(Key::Enter), t);
    assert_eq!(ed.text(), "chaud 🔥");
}

#[test]
fn clipboard_rich_html_markdown() {
    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "Un mot gras\n- puce", 0);
    ed.set_selection(&note, 7, 11);
    ed.toggle(&mut note, CharAttr::Bold, t);
    ed.select_all(&note);
    let data = ed.copy();
    assert_eq!(data.plain, "Un mot gras\npuce");
    assert!(data.html.as_ref().unwrap().contains("<strong>gras</strong>"));
    assert!(data.markdown.as_ref().unwrap().contains("**gras**"));
    assert!(data.markdown.as_ref().unwrap().contains("- puce"));
    // Collage riche dans un autre champ.
    let (mut n2, mut e2) = setup();
    let t2 = typ(&mut n2, &mut e2, "Avant ", 0);
    e2.paste(&mut n2, &data, PasteMode::Rich, t2);
    let s = e2.snapshot();
    assert_eq!(e2.text(), "Avant Un mot gras\npuce");
    assert!(s.paragraphs[0].runs.iter().any(|r| r.style.bold && s.paragraphs[0].text.chars().skip(r.range.start).take(r.range.len()).collect::<String>() == "gras"));
    assert_eq!(s.paragraphs[1].style.list, ListKind::Bullet);
    // Une seule étape d'annulation.
    e2.undo(&mut n2);
    assert_eq!(e2.text(), "Avant ");
    // Coller en adaptant le style : texte seul.
    e2.paste(&mut n2, &data, PasteMode::MatchStyle, t2 + 5000);
    assert!(e2.snapshot().paragraphs.iter().all(|p| p.runs.iter().all(|r| !r.style.bold)));
    // HTML du presse-papiers système.
    let (mut n3, mut e3) = setup();
    let html = ClipboardData { plain: "x".into(), html: Some("<p>Un <em>lien</em> <a href=\"https://dowze-note.app\">ici</a></p>".into()), ..Default::default() };
    e3.paste(&mut n3, &html, PasteMode::Rich, 0);
    assert_eq!(e3.text(), "Un lien ici");
    assert_eq!(e3.link_range_at(9).map(|l| (l.0, l.1)), Some((8..11, "https://dowze-note.app".into())));
    // Import Markdown.
    let frag = nb_text::markdown::parse_markdown("## Plan\n\n1. un\n2. deux\n");
    e3.select_all(&n3);
    e3.paste_fragment(&mut n3, &frag, 9000);
    assert_eq!(e3.text(), "Plan\nun\ndeux");
    assert_eq!(e3.snapshot().paragraphs[2].style.list, ListKind::Number);
}

#[test]
fn ime_preedit_and_commit() {
    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "ab", 0);
    ed.set_selection(&note, 1, 1);
    ed.set_preedit(&mut note, "にほ", None, t);
    assert_eq!(ed.text(), "ab", "la composition n'entre pas dans le modèle");
    let mut e = engine();
    let l = layout(&mut e, &ed, 300.0);
    assert_eq!(l.paragraphs[0].shaped.text, "aにほb");
    // Le curseur après la composition, la position du « b » est inchangée.
    let r = l.caret_rect(CaretPos::new(2), 1.0);
    let r1 = l.caret_rect(CaretPos::new(1), 1.0);
    assert!(r.origin.x > r1.origin.x + 10.0);
    ed.commit_preedit(&mut note, "日本", t + 100);
    assert_eq!(ed.text(), "a日本b");
    assert_eq!(ed.selection.focus, 3);
    assert!(ed.preedit.is_none());
}

#[test]
fn graphemes_words_and_links() {
    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "a👨‍👩‍👧b", 0);
    ed.move_caret(&note, None, Movement::Left, false);
    ed.delete_backward(&mut note, DeleteUnit::Char, None, t);
    assert_eq!(ed.text(), "ab");
    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "deux mots, encore", 0);
    ed.delete_backward(&mut note, DeleteUnit::Word, None, t);
    assert_eq!(ed.text(), "deux mots, ");
    ed.move_caret(&note, None, Movement::WordBackward, false);
    assert_eq!(ed.selection.focus, 5);
    assert_eq!(ed.word_range_at(6), 5..9);
    ed.set_selection(&note, 0, 4);
    ed.set_link(&mut note, "https://exemple.fr", None, t + 5000);
    assert_eq!(ed.link_range_at(2).map(|l| l.0), Some(0..4));
    // ⌘K renvoie le lien existant.
    ed.set_selection(&note, 2, 2);
    let out = ed.handle_key(&mut note, None, &cmd('k'), t + 6000);
    assert_eq!(out.request, Some(UiRequest::EditLink { url: Some("https://exemple.fr".into()), text: "deux".into() }));
    // Taper juste après un lien ne le prolonge pas.
    ed.set_selection(&note, 4, 4);
    ed.insert_text(&mut note, "X", t + 7000);
    assert_eq!(ed.link_range_at(2).map(|l| l.0), Some(0..4));
    ed.set_selection(&note, 2, 2);
    ed.remove_link(&mut note, t + 8000);
    assert!(ed.link_range_at(2).is_none());
}

#[test]
fn find_and_replace_all() {
    let (mut note, mut ed) = setup();
    let t = typ(&mut note, &mut ed, "Le chat et le Chien\nle chat", 0);
    let o = FindOptions::default();
    assert_eq!(ed.find("le", o), vec![0..2, 11..13, 20..22]);
    assert_eq!(ed.find("chat", FindOptions { whole_word: true, ..o }).len(), 2);
    let n = ed.replace_all(&mut note, "chat", "loup", o, t);
    assert_eq!(n, 2);
    assert_eq!(ed.text(), "Le loup et le Chien\nle loup");
    ed.undo(&mut note);
    assert_eq!(ed.text(), "Le chat et le Chien\nle chat");
}

#[test]
fn geometry_hit_caret_roundtrip_and_vertical_moves() {
    let (mut note, mut ed) = setup();
    typ(&mut note, &mut ed, "Une ligne assez longue pour être coupée plusieurs fois dans une colonne étroite.\nSecond paragraphe court.", 0);
    let mut e = engine();
    let l = layout(&mut e, &ed, 150.0);
    assert!(l.paragraphs[0].lines.len() >= 3);
    // Toucher au centre du rectangle du curseur rend la même position.
    for pos in 0..=ed.len() {
        let r = l.caret_rect(CaretPos::new(pos), 1.0);
        let hit = l.hit(nb_model::values::Point::new(r.origin.x, r.origin.y + r.size.height / 2.0));
        let ok = hit.pos == pos || (l.paragraphs[0].lines.iter().any(|ln| ln.chars.1 == pos || ln.chars.0 == pos));
        assert!(ok, "pos {pos} → {hit:?}");
    }
    // Haut/bas gardent la colonne visée.
    ed.set_selection(&note, 10, 10);
    let x0 = l.caret_x(ed.selection.caret_pos());
    ed.move_caret(&note, Some(&l), Movement::Down, false);
    let after_down = ed.selection.focus;
    assert!(after_down > 10);
    ed.move_caret(&note, Some(&l), Movement::Down, false);
    ed.move_caret(&note, Some(&l), Movement::Up, false);
    ed.move_caret(&note, Some(&l), Movement::Up, false);
    assert_eq!(ed.selection.focus, 10);
    assert!((l.caret_x(ed.selection.caret_pos()) - x0).abs() < 1.0);
    // Fin de ligne visuelle, puis extension Maj+Début.
    ed.move_caret(&note, Some(&l), Movement::LineEnd, false);
    let end = ed.selection.focus;
    assert_eq!(end, l.paragraphs[0].lines[0].chars.1);
    ed.move_caret(&note, Some(&l), Movement::LineStart, true);
    assert_eq!(ed.selection.range(), 0..end);
    // Double clic : mot ; triple clic : paragraphe.
    let r = l.caret_rect(CaretPos::new(5), 1.0);
    let pt = nb_model::values::Point::new(r.origin.x + 2.0, r.origin.y + 4.0);
    ed.pointer_down(&mut note, &l, pt, 2, Modifiers::default(), 0);
    assert_eq!(ed.selected_text(), "ligne");
    ed.pointer_down(&mut note, &l, pt, 3, Modifiers::default(), 0);
    assert!(ed.selected_text().starts_with("Une ligne") && !ed.selected_text().contains('\n'));
    // Rectangles de sélection sur plusieurs lignes.
    let rects = l.selection_rects(0..60);
    assert!(rects.len() >= 2);
}

#[test]
fn checkbox_click_toggles() {
    let (mut note, mut ed) = setup();
    typ(&mut note, &mut ed, "[] tâche", 0);
    let mut e = engine();
    let l = layout(&mut e, &ed, 300.0);
    let m = l.paragraphs[0].marker.clone().unwrap();
    let c = nb_model::values::Point::new(m.rect.origin.x + 3.0, m.rect.origin.y + 3.0);
    let req = ed.pointer_down(&mut note, &l, c, 1, Modifiers::default(), 1000);
    assert_eq!(req, Some(UiRequest::CheckboxToggled(0)));
    assert!(ed.snapshot().paragraphs[0].style.checked);
}

#[test]
fn remote_edits_move_the_selection() {
    let (mut a, mut ed) = setup();
    typ(&mut a, &mut ed, "monde", 0);
    let mut b = Note::new(NoteHeader::default(), SiteId(2));
    b.receive_all(a.take_outgoing(1000));
    ed.set_selection(&a, 2, 4);
    b.insert_text(BODY_TEXT, 0, "Bonjour ");
    a.receive_all(b.take_outgoing(1000));
    ed.sync_remote(&a);
    assert_eq!(ed.selection.range(), 10..12);
    assert_eq!(ed.selected_text(), "nd");
    // Suppression distante du texte sélectionné : la sélection se replie.
    b.delete_text(BODY_TEXT, 8..13);
    a.receive_all(b.take_outgoing(1000));
    ed.sync_remote(&a);
    assert_eq!(ed.text(), "Bonjour ");
    assert!(ed.selection.range().end <= 8);
}

#[test]
fn rtl_visual_movement() {
    let (mut note, mut ed) = setup();
    typ(&mut note, &mut ed, "שלום", 0);
    let mut e = engine();
    let l = layout(&mut e, &ed, 300.0);
    assert!(l.paragraphs[0].shaped.rtl);
    // En RTL, la flèche gauche avance dans l'ordre logique.
    ed.set_selection(&note, 0, 0);
    ed.move_caret(&note, Some(&l), Movement::Left, false);
    assert_eq!(ed.selection.focus, 1);
    let x0 = l.caret_x(CaretPos::new(0));
    let x1 = l.caret_x(CaretPos::new(1));
    assert!(x1 < x0, "le curseur recule vers la gauche ({x0} → {x1})");
}

#[test]
fn spell_overlay_skips_word_being_typed() {
    let (mut note, mut ed) = setup();
    typ(&mut note, &mut ed, "une fote ici", 0);
    let checker = nb_text::spell::WordListChecker::new(["une", "faute", "ici"]);
    let mut cache = nb_text::spell::SpellCache::default();
    ed.misspellings = cache.check(&checker, ed.snapshot(), Some("fr"), Some(ed.selection.focus));
    assert_eq!(ed.misspellings, vec![4..8]);
    let mut e = engine();
    let l = layout(&mut e, &ed, 300.0);
    assert!(l.display.items.iter().any(|i| matches!(i, nb_text::DisplayItem::Squiggle { .. })));
}
