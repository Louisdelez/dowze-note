//! Cas d'entrelacement du texte (RGA) entre répliques concurrentes.

mod common;

use common::*;
use nb_model::prelude::*;

/// Trois répliques partageant un bloc de texte contenant `initial`.
fn setup(initial: &str) -> (Vec<Note>, EntityId) {
    let mut a = note(1);
    let p = a.append_page();
    let b = a.create_text_block(p, Point::default());
    a.insert_text(b, 0, initial);
    let mut notes = vec![a, note(2), note(3)];
    sync_all(&mut notes);
    (notes, b)
}

fn assert_converged(notes: &[Note]) {
    for n in &notes[1..] {
        assert_eq!(n.state(), notes[0].state());
    }
}

#[test]
fn concurrent_typing_at_same_position_does_not_interleave() {
    let (mut notes, b) = setup("[]");
    // Chaque site tape un mot caractère par caractère à la position 1, sans se voir.
    for (i, word) in ["alpha", "BRAVO", "charlie"].iter().enumerate() {
        for (k, ch) in word.chars().enumerate() {
            notes[i].insert_text(b, 1 + k, &ch.to_string());
        }
    }
    sync_all(&mut notes);
    assert_converged(&notes);
    let t = text(&notes[0], b);
    assert_eq!(t.len(), 2 + 5 + 5 + 7);
    for w in ["alpha", "BRAVO", "charlie"] {
        assert!(t.contains(w), "« {w} » entrelacé dans {t:?}");
    }
    // Le plus récent (compteur de Lamport le plus grand, puis site) vient en premier.
    assert!(t.starts_with('['));
}

#[test]
fn concurrent_inserts_at_document_start_are_deterministic() {
    let (mut notes, b) = setup("");
    notes[0].insert_text(b, 0, "A");
    notes[1].insert_text(b, 0, "B");
    notes[2].insert_text(b, 0, "C");
    sync_all(&mut notes);
    assert_converged(&notes);
    // Même compteur : le site le plus grand gagne la première place.
    assert_eq!(text(&notes[0], b), "CBA");
}

#[test]
fn insert_inside_concurrently_deleted_range_survives() {
    let (mut notes, b) = setup("abcd");
    notes[0].delete_text(b, 1..3); // supprime « bc »
    notes[1].insert_text(b, 2, "X"); // entre b et c
    sync_all(&mut notes);
    assert_converged(&notes);
    assert_eq!(text(&notes[0], b), "aXd");
}

#[test]
fn concurrent_delete_of_same_chars_is_idempotent() {
    let (mut notes, b) = setup("hello");
    notes[0].delete_text(b, 1..4);
    notes[1].delete_text(b, 2..5);
    sync_all(&mut notes);
    assert_converged(&notes);
    assert_eq!(text(&notes[0], b), "h");
}

#[test]
fn delete_vs_revive_is_lww() {
    let (mut notes, b) = setup("xyz");
    let rm = notes[0].delete_text(b, 1..2).unwrap();
    sync_all(&mut notes);
    let Some(Op { payload: Payload::RemoveText { chars, .. }, .. }) = notes[0].log().get(rm).cloned() else { panic!() };
    // Concurremment : le site 2 ressuscite, le site 3 re-supprime (plus tard en Lamport).
    notes[1].commit(Payload::ReviveText { field: b, chars: chars.clone() });
    notes[2].insert_text(b, 0, "_"); // fait avancer l'horloge du site 3
    notes[2].commit(Payload::RemoveText { field: b, chars });
    sync_all(&mut notes);
    assert_converged(&notes);
    assert_eq!(text(&notes[0], b), "_xz");
}

#[test]
fn overlapping_concurrent_styles_resolve_per_char() {
    let (mut notes, b) = setup("abcdef");
    notes[0].set_char_style(b, 0..4, CharStylePatch { bold: Some(true), ..Default::default() });
    notes[1].set_char_style(b, 2..6, CharStylePatch { bold: Some(false), italic: Some(true), ..Default::default() });
    sync_all(&mut notes);
    assert_converged(&notes);
    let runs = notes[0].state().text(b).unwrap().runs();
    // Même compteur → la marque du site 2 l'emporte sur « cd ».
    let s: Vec<(String, bool, bool)> = runs.iter().map(|r| (r.text.clone(), r.style.bold, r.style.italic)).collect();
    assert_eq!(s, vec![("ab".into(), true, false), ("cdef".into(), false, true)]);
}

#[test]
fn typing_at_end_of_bold_concurrently_with_unbold() {
    let (mut notes, b) = setup("bold rest");
    notes[0].set_char_style(b, 0..4, CharStylePatch { bold: Some(true), ..Default::default() });
    sync_all(&mut notes);
    notes[1].insert_text(b, 4, "ER");
    notes[2].set_char_style(b, 0..4, CharStylePatch { bold: Some(false), ..Default::default() });
    sync_all(&mut notes);
    assert_converged(&notes);
    // La marque « non gras » (bornes ancrées sur « bold », extensible) couvre aussi « ER ».
    let runs = notes[0].state().text(b).unwrap().runs();
    assert!(runs.iter().all(|r| !r.style.bold), "{runs:?}");
    assert_eq!(text(&notes[0], b), "boldER rest");
}

#[test]
fn paragraph_split_concurrent_with_paragraph_style() {
    let (mut notes, b) = setup("one two");
    notes[0].set_paragraph_style(b, 0..1, ParagraphStylePatch { list: Some(ListKind::Bullet), ..Default::default() });
    notes[1].insert_text(b, 3, "\n");
    sync_all(&mut notes);
    assert_converged(&notes);
    let paras = notes[0].state().text(b).unwrap().paragraphs();
    assert_eq!(paras.len(), 2);
    // Les deux moitiés héritent de la puce (la marque couvre le terminateur final et le
    // nouveau saut de ligne).
    assert!(paras.iter().all(|p| p.style.list == ListKind::Bullet), "{paras:?}");
}

#[test]
fn concurrent_moves_of_same_text_keep_single_copy() {
    let (mut notes, b) = setup("abc");
    let a_char = notes[0].state().text(b).unwrap().chars.nth(0).unwrap();
    let c_slot = notes[0].state().text(b).unwrap().chars.nth_slot(2).unwrap();
    notes[0].commit(Payload::MoveText { field: b, chars: vec![a_char], to: MoveTarget::After(Some(c_slot)) });
    let b_slot = notes[1].state().text(b).unwrap().chars.nth_slot(1).unwrap();
    notes[1].commit(Payload::MoveText { field: b, chars: vec![a_char], to: MoveTarget::After(Some(b_slot)) });
    sync_all(&mut notes);
    assert_converged(&notes);
    let t = text(&notes[0], b);
    assert_eq!(t.len(), 3);
    assert_eq!(t.matches('a').count(), 1);
}

#[test]
fn long_paste_and_random_access() {
    let (mut notes, b) = setup("");
    let big: String = (0..20_000).map(|i| char::from(b'a' + (i % 26) as u8)).collect();
    notes[0].insert_text(b, 0, &big);
    notes[1].insert_text(b, 0, "HEAD");
    sync_all(&mut notes);
    notes[2].insert_text(b, 10_000, "MID");
    notes[2].delete_text(b, 500..600);
    sync_all(&mut notes);
    assert_converged(&notes);
    assert_eq!(text(&notes[0], b).len(), 20_000 + 4 + 3 - 100);
}
