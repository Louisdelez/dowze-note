//! Annulation / rétablissement, y compris en présence d'éditions concurrentes.

mod common;

use common::*;
use nb_model::prelude::*;

fn ink_color(n: &Note, id: EntityId) -> Color {
    n.state().ink(id).unwrap().state.color.value
}

fn ink_width(n: &Note, id: EntityId) -> f32 {
    n.state().ink(id).unwrap().state.width.value
}

fn two_with_ink() -> (Note, Note, PageId, EntityId) {
    let mut a = note(1);
    let p = a.append_page();
    let ink = a.create_ink(p, Point::default(), InkProps::default());
    a.undo_manager().clear();
    let mut b = note(2);
    pull(&mut b, &a);
    (a, b, p, ink)
}

fn set_color(n: &mut Note, ink: EntityId, c: Color) {
    n.commit(Payload::ModifyInks { inks: vec![ink], placement: Default::default(), patch: InkPatch { color: Some(c), ..Default::default() }.into() });
}

#[test]
fn local_undo_redo_cycle() {
    let mut n = note(1);
    let p = n.append_page();
    let b = n.create_text_block(p, Point::default());
    n.insert_text(b, 0, "abc");
    n.insert_text(b, 3, "def");
    assert_eq!(text(&n, b), "abcdef");
    n.undo();
    assert_eq!(text(&n, b), "abc");
    n.undo();
    assert_eq!(text(&n, b), "");
    n.redo();
    assert_eq!(text(&n, b), "abc");
    n.redo();
    assert_eq!(text(&n, b), "abcdef");
    assert!(!n.can_redo());
    // Une nouvelle édition vide la pile de rétablissement.
    n.undo();
    n.insert_text(b, 0, "Z");
    assert!(!n.can_redo());
    assert_eq!(text(&n, b), "Zabc");
    // Annuler la création du bloc puis de la page.
    n.undo();
    n.undo();
    n.undo();
    assert!(n.state().live_entity(b).is_none());
    n.undo();
    assert_eq!(n.state().page_count(), 0);
    n.redo();
    assert_eq!(n.state().page_count(), 1);
}

#[test]
fn undo_restores_only_own_field() {
    let (mut a, mut b, _, ink) = two_with_ink();
    set_color(&mut a, ink, Color::rgb(255, 0, 0));
    b.commit(Payload::ModifyInks { inks: vec![ink], placement: Default::default(), patch: InkPatch { width: Some(9.0), ..Default::default() }.into() });
    pull(&mut a, &b);
    pull(&mut b, &a);
    a.undo();
    pull(&mut b, &a);
    for n in [&a, &b] {
        assert_eq!(ink_color(n, ink), Color::BLACK);
        assert_eq!(ink_width(n, ink), 9.0);
    }
    assert_eq!(a.state(), b.state());
}

#[test]
fn undo_does_not_clobber_newer_remote_write() {
    let (mut a, mut b, _, ink) = two_with_ink();
    set_color(&mut a, ink, Color::rgb(255, 0, 0));
    pull(&mut b, &a);
    set_color(&mut b, ink, Color::rgb(0, 0, 255)); // plus récent
    pull(&mut a, &b);
    let emitted = a.undo();
    assert!(emitted.is_empty(), "rien à annuler : la couleur appartient à B");
    assert_eq!(ink_color(&a, ink), Color::rgb(0, 0, 255));
    assert!(!a.can_undo());
}

#[test]
fn undo_skips_dead_group_and_reaches_previous() {
    let (mut a, mut b, _, ink) = two_with_ink();
    a.commit(Payload::ModifyInks { inks: vec![ink], placement: Default::default(), patch: InkPatch { width: Some(5.0), ..Default::default() }.into() });
    set_color(&mut a, ink, Color::rgb(255, 0, 0));
    pull(&mut b, &a);
    set_color(&mut b, ink, Color::rgb(0, 255, 0));
    pull(&mut a, &b);
    // Le dernier groupe (couleur) est mort ; l'annulation remonte à la largeur.
    a.undo();
    assert_eq!(ink_width(&a, ink), 2.0);
    assert_eq!(ink_color(&a, ink), Color::rgb(0, 255, 0));
}

#[test]
fn undo_text_insert_keeps_concurrent_insertion() {
    let mut a = note(1);
    let p = a.append_page();
    let blk = a.create_text_block(p, Point::default());
    a.undo_manager().clear();
    let mut b = note(2);
    pull(&mut b, &a);
    a.insert_text(blk, 0, "abc");
    pull(&mut b, &a);
    b.insert_text(blk, 1, "X");
    pull(&mut a, &b);
    assert_eq!(text(&a, blk), "aXbc");
    a.undo();
    assert_eq!(text(&a, blk), "X");
    a.redo();
    assert_eq!(text(&a, blk), "aXbc");
    pull(&mut b, &a);
    assert_eq!(a.state(), b.state());
}

#[test]
fn undo_delete_revives_with_concurrent_modification() {
    let (mut a, mut b, p, ink) = two_with_ink();
    a.set_deleted(vec![DeleteTarget::Entity(ink)], true);
    set_color(&mut b, ink, Color::rgb(1, 2, 3)); // concurrent
    pull(&mut a, &b);
    pull(&mut b, &a);
    assert!(a.state().live_entity(ink).is_none());
    a.undo();
    pull(&mut b, &a);
    for n in [&a, &b] {
        assert!(n.state().live_entity(ink).is_some());
        assert_eq!(ink_color(n, ink), Color::rgb(1, 2, 3));
        assert_eq!(n.state().entities_on_page(p).len(), 1);
    }
}

#[test]
fn undo_create_after_remote_delete_is_noop() {
    let mut a = note(1);
    let p = a.append_page();
    a.undo_manager().clear();
    let ink = a.create_ink(p, Point::default(), InkProps::default());
    let mut b = note(2);
    pull(&mut b, &a);
    b.set_deleted(vec![DeleteTarget::Entity(ink)], true);
    b.set_deleted(vec![DeleteTarget::Entity(ink)], false); // B ressuscite : il « possède » l'état
    pull(&mut a, &b);
    assert!(a.undo().is_empty());
    assert!(a.state().live_entity(ink).is_some());
}

#[test]
fn group_undo_of_whole_stroke() {
    let mut n = note(1);
    let p = n.append_page();
    n.undo_manager().clear();
    n.undo_manager().begin_group();
    let ink = n.create_ink(p, Point::default(), InkProps::default());
    let el = |seg| nb_model::path::PathElement { segment: seg, attrs: Some(Default::default()) };
    n.append_ink_path(ink, nb_model::path::encode(&[el(nb_model::path::Segment::MoveTo(Point::default()))]), vec![]);
    n.append_ink_path(ink, nb_model::path::encode(&[el(nb_model::path::Segment::LineTo(Point::new(1.0, 1.0)))]), vec![]);
    n.undo_manager().end_group();
    assert_eq!(n.undo().len(), 1);
    assert!(n.state().live_entity(ink).is_none());
    n.redo();
    assert_eq!(n.state().ink(ink).unwrap().path_elements().unwrap().len(), 2);
    assert!(n.state().live_entity(ink).is_some());
}

#[test]
fn undo_page_move_and_style_mark() {
    let mut a = note(1);
    a.add_pages(None, 3, PageProps::default());
    let blk = {
        let p = a.state().page_at(0).unwrap();
        a.create_text_block(p, Point::default())
    };
    a.insert_text(blk, 0, "abc");
    let before: Vec<PageId> = a.state().pages().map(|p| p.id).collect();
    a.move_page(0, 2);
    a.set_char_style(blk, 0..3, CharStylePatch { bold: Some(true), ..Default::default() });
    assert!(a.state().text(blk).unwrap().runs()[0].style.bold);
    a.undo();
    assert!(!a.state().text(blk).unwrap().runs()[0].style.bold);
    a.undo();
    assert_eq!(a.state().pages().map(|p| p.id).collect::<Vec<_>>(), before);
    a.redo();
    assert_eq!(a.state().page_at(2), Some(before[0]));
    a.redo();
    assert!(a.state().text(blk).unwrap().runs()[0].style.bold);
}

#[test]
fn undo_page_move_overridden_by_remote_move() {
    let mut a = note(1);
    a.add_pages(None, 3, PageProps::default());
    let mut b = note(2);
    pull(&mut b, &a);
    a.undo_manager().clear();
    a.move_page(0, 2);
    pull(&mut b, &a);
    b.move_page(2, 1); // B déplace à nouveau la même page
    pull(&mut a, &b);
    let after_b: Vec<PageId> = a.state().pages().map(|p| p.id).collect();
    assert!(a.undo().is_empty());
    assert_eq!(a.state().pages().map(|p| p.id).collect::<Vec<_>>(), after_b);
}

#[test]
fn concurrent_undos_converge() {
    let mut notes = vec![note(1), note(2), note(3)];
    let p = notes[0].append_page();
    let blk = notes[0].create_text_block(p, Point::default());
    notes[0].insert_text(blk, 0, "base");
    sync_all(&mut notes);
    for n in notes.iter_mut() {
        n.undo_manager().clear();
    }
    notes[0].insert_text(blk, 0, "A");
    notes[1].insert_text(blk, 4, "B");
    notes[2].delete_text(blk, 1..3);
    notes[2].set_char_style(blk, 0..2, CharStylePatch { italic: Some(true), ..Default::default() });
    sync_all(&mut notes);
    notes[0].undo();
    notes[2].undo();
    notes[2].undo();
    notes[1].undo();
    sync_all(&mut notes);
    for n in &notes[1..] {
        assert_eq!(n.state(), notes[0].state());
    }
    assert_eq!(text(&notes[0], blk), "base");
    assert!(notes[0].state().text(blk).unwrap().runs().iter().all(|r| !r.style.italic));
}

#[test]
fn untracked_commit_is_sent_but_never_undone() {
    let mut a = note(1);
    let p = a.append_page();
    let ink = a.create_ink(p, Point::default(), InkProps::default());
    a.undo_manager().clear();
    set_color(&mut a, ink, Color::rgb(1, 2, 3));
    // Arrivée d'un enregistrement : op locale normale, sans entrée d'annulation.
    let before = a.version().seq(SiteId(1));
    let rec = a.commit_untracked(Payload::CreateRecording(Box::default()));
    assert_eq!(a.version().seq(SiteId(1)), before + 1);
    assert!(a.state().live_entity(rec).is_some());
    let mut b = note(2);
    pull(&mut b, &a);
    assert_eq!(a.state(), b.state());
    // L'annulation défait la couleur, pas l'enregistrement ; il n'y a rien d'autre à défaire.
    a.undo();
    assert_eq!(ink_color(&a, ink), InkProps::default().color);
    assert!(a.state().live_entity(rec).is_some());
    assert!(!a.can_undo());
    a.redo();
    assert_eq!(ink_color(&a, ink), Color::rgb(1, 2, 3));
    // Un commit sans annulation ne vide pas la pile de rétablissement.
    a.undo();
    a.commit_untracked(Payload::CreateRecording(Box::default()));
    assert!(a.can_redo());
}

// ---------------------------------------------------------------------------------------------
// Document visible (projection indépendante des pierres tombales et des tampons LWW) et
// invariant « annuler N fois après N actions ramène au document initial ».

/// Projection du document visible : pages dans l'ordre (fond, signet), entités vivantes (type,
/// page, origine, couleur et épaisseur des traits, image, graphe), textes vivants.
fn visible(n: &Note) -> String {
    let st = n.state();
    let mut out = String::new();
    for p in st.pages() {
        out.push_str(&format!("P{:?} bm={} ;", p.id, p.props.bookmarked.value));
    }
    let live_pages: Vec<PageId> = st.pages().map(|p| p.id).collect();
    let mut ents: Vec<_> = st.live_entities().filter(|e| e.page().is_none_or(|p| live_pages.contains(&p))).collect();
    ents.sort_by_key(|e| e.id);
    for e in ents {
        let pl = e.placement.as_ref().map(|p| (p.page.value, p.origin.value.x, p.origin.value.y));
        let extra = match &e.body {
            EntityBody::Ink(i) => format!("ink {:?} {}", i.state.color.value, i.state.width.value),
            EntityBody::Block(b) => format!("block {:?} img={:?}", b.state.kind.value, b.state.image.value.as_ref().map(|i| i.meta.hash)),
            EntityBody::Graph(g) => format!("graph {:?}", g.functions.value.iter().map(|f| f.source.clone()).collect::<Vec<_>>()),
            other => format!("{:?}", other.kind()),
        };
        out.push_str(&format!("E{:?} {pl:?} {extra} ;", e.id));
    }
    let mut texts: Vec<(String, String)> = st
        .texts
        .iter()
        .filter(|(k, _)| match k {
            nb_model::state::TextKey::Body => true,
            nb_model::state::TextKey::Entity(e) | nb_model::state::TextKey::Cell { table: e, .. } => st.live_entity(*e).is_some(),
        })
        .map(|(k, t)| (format!("{k:?}"), t.plain_text()))
        .filter(|(_, t)| !t.is_empty())
        .collect();
    texts.sort();
    out.push_str(&format!("T{texts:?}"));
    out
}

#[test]
fn undo_after_restoring_a_deleted_page_removes_the_added_page() {
    // Trait, page ajoutée, page supprimée, annuler (la page revient), annuler encore : c'est la
    // page ajoutée qui doit disparaître, pas le trait.
    let mut n = note(1);
    let p0 = n.append_page();
    n.undo_manager().clear();
    let s0 = visible(&n);
    let ink = n.create_ink(p0, Point::new(10.0, 10.0), InkProps::default());
    let s1 = visible(&n);
    let p1 = n.append_page();
    let s2 = visible(&n);
    n.set_deleted(vec![DeleteTarget::Page(p1)], true);
    assert_eq!(n.state().page_count(), 1);
    n.undo();
    assert_eq!(visible(&n), s2, "la page revient");
    n.undo();
    assert_eq!(visible(&n), s1, "la page ajoutée disparaît");
    assert!(n.state().live_entity(ink).is_some(), "le trait reste");
    n.undo();
    assert_eq!(visible(&n), s0);
    n.redo();
    n.redo();
    assert_eq!(visible(&n), s2);
    n.redo();
    assert_eq!(n.state().page_count(), 1);
}

#[test]
fn undo_twice_after_two_changes_of_the_same_field() {
    // Même classe de défaut sur un champ LWW : couleur A → B → C, annuler deux fois → A.
    let mut n = note(1);
    let p = n.append_page();
    let ink = n.create_ink(p, Point::default(), InkProps::default());
    n.undo_manager().clear();
    let a = ink_color(&n, ink);
    set_color(&mut n, ink, Color::rgb(1, 0, 0));
    set_color(&mut n, ink, Color::rgb(0, 1, 0));
    n.undo();
    assert_eq!(ink_color(&n, ink), Color::rgb(1, 0, 0));
    n.undo();
    assert_eq!(ink_color(&n, ink), a);
    n.redo();
    n.redo();
    assert_eq!(ink_color(&n, ink), Color::rgb(0, 1, 0));
}

#[test]
fn undo_survives_a_peer_edit_on_another_entity() {
    // Garde collaborative intacte : un pair modifie le trait après notre suppression de page.
    let (mut a, mut b, p, ink) = two_with_ink();
    let p2 = a.append_page();
    a.set_deleted(vec![DeleteTarget::Page(p2)], true);
    pull(&mut b, &a);
    set_color(&mut b, ink, Color::rgb(9, 9, 9));
    pull(&mut a, &b);
    a.undo(); // la page revient
    a.undo(); // la page ajoutée disparaît
    assert_eq!(a.state().page_count(), 1);
    assert_eq!(ink_color(&a, ink), Color::rgb(9, 9, 9), "la couleur du pair est conservée");
    let _ = p;
}

mod random {
    use super::*;
    use proptest::prelude::*;

    #[derive(Clone, Debug)]
    enum Act {
        Ink(usize),
        AddPage(usize),
        DeletePage(usize),
        TextBlock(usize),
        Type(usize, String),
        Erase(usize, usize),
        Image(usize),
        Graph(usize),
        DeleteEntity(usize),
        Recolor(usize, u8),
        Move(usize),
        Undo,
        Redo,
    }

    fn act() -> impl Strategy<Value = Act> {
        prop_oneof![
            (0..8usize).prop_map(Act::Ink),
            (0..8usize).prop_map(Act::AddPage),
            (0..8usize).prop_map(Act::DeletePage),
            (0..8usize).prop_map(Act::TextBlock),
            ((0..8usize), "[a-zé ]{1,4}").prop_map(|(i, s)| Act::Type(i, s)),
            ((0..8usize), (0..8usize)).prop_map(|(i, j)| Act::Erase(i, j)),
            (0..8usize).prop_map(Act::Image),
            (0..8usize).prop_map(Act::Graph),
            (0..8usize).prop_map(Act::DeleteEntity),
            ((0..8usize), any::<u8>()).prop_map(|(i, c)| Act::Recolor(i, c)),
            (0..8usize).prop_map(Act::Move),
            Just(Act::Undo),
            Just(Act::Undo),
            Just(Act::Redo),
        ]
    }

    fn pick<T: Copy>(v: &[T], i: usize) -> Option<T> {
        (!v.is_empty()).then(|| v[i % v.len()])
    }

    /// Applique une action utilisateur ; renvoie `false` si elle ne change rien (non comptée).
    fn user(n: &mut Note, a: &Act) -> bool {
        let st = n.state();
        let pages: Vec<PageId> = st.pages().map(|p| p.id).collect();
        let placed: Vec<EntityId> = st.live_entities().filter(|e| e.placement.is_some()).map(|e| e.id).collect();
        let inks: Vec<EntityId> = st.live_entities().filter(|e| matches!(e.body, EntityBody::Ink(_))).map(|e| e.id).collect();
        let mut fields: Vec<EntityId> = st.live_entities().filter(|e| st.text(e.id).is_some()).map(|e| e.id).collect();
        fields.push(nb_model::op::BODY_TEXT);
        match a {
            Act::Ink(i) => {
                let Some(p) = pick(&pages, *i) else { return false };
                n.create_ink(p, Point::new(*i as f32 * 10.0, 5.0), InkProps::default());
            }
            Act::AddPage(i) => {
                let after = (!pages.is_empty()).then(|| i % pages.len());
                n.add_pages(after, 1, PageProps::default());
            }
            Act::DeletePage(i) => {
                if pages.len() < 2 {
                    return false;
                }
                n.set_deleted(vec![DeleteTarget::Page(pick(&pages, *i).unwrap())], true);
            }
            Act::TextBlock(i) => {
                let Some(p) = pick(&pages, *i) else { return false };
                n.create_text_block(p, Point::new(0.0, *i as f32 * 20.0));
            }
            Act::Type(i, s) => {
                let f = pick(&fields, *i).unwrap();
                let len = n.state().text(f).map_or(0, |t| t.len());
                if n.insert_text(f, i % (len + 1), s).is_none() {
                    return false;
                }
            }
            Act::Erase(i, j) => {
                let f = pick(&fields, *i).unwrap();
                let len = n.state().text(f).map_or(0, |t| t.len());
                if len == 0 {
                    return false;
                }
                let a = j % len;
                let b = (a + 1 + i % 3).min(len);
                if n.delete_text(f, a..b).is_none() {
                    return false;
                }
            }
            Act::Image(i) => {
                let Some(p) = pick(&pages, *i) else { return false };
                let meta = AssetMeta { hash: AssetHash([*i as u64 + 1; 8]), file_name: "i.png".into(), mime_type: "image/png".into(), file_size: 10 };
                let props = BlockProps { kind: BlockKind::Image, image: Some(ImageAsset { meta, pixel_size: Size::new(10.0, 10.0) }), ..Default::default() };
                n.create_block(p, Point::new(3.0, 3.0), props, None);
            }
            Act::Graph(i) => {
                let Some(p) = pick(&pages, *i) else { return false };
                let props = GraphProps { functions: vec![GraphFunction { source: format!("x^{i}"), color: Color::BLACK }], ..Default::default() };
                n.create_graph(p, Point::new(1.0, 1.0), props);
            }
            Act::DeleteEntity(i) => {
                let Some(e) = pick(&placed, *i) else { return false };
                n.set_deleted(vec![DeleteTarget::Entity(e)], true);
            }
            Act::Recolor(i, c) => {
                let Some(e) = pick(&inks, *i) else { return false };
                let color = Color::rgb(*c, 1, 2);
                if ink_color(n, e) == color {
                    return false;
                }
                set_color(n, e, color);
            }
            Act::Move(i) => {
                let Some(e) = pick(&placed, *i) else { return false };
                n.translate(&[e], 7.0, 3.0);
            }
            Act::Undo | Act::Redo => return false,
        }
        true
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 256, ..ProptestConfig::default() })]

        /// Historique de référence : chaque action utilisateur ajoute un document ; annuler et
        /// rétablir se déplacent dans cet historique. À la fin, tout annuler ramène au document
        /// initial et tout rétablir au dernier.
        #[test]
        fn undo_redo_walk_the_history(acts in proptest::collection::vec(act(), 1..40)) {
            let mut n = note(1);
            n.append_page();
            n.undo_manager().clear();
            let mut hist = vec![visible(&n)];
            let mut at = 0usize;
            for a in &acts {
                match a {
                    Act::Undo => {
                        let moved = !n.undo().is_empty();
                        prop_assert_eq!(moved, at > 0, "annulation possible ssi historique");
                        if moved {
                            at -= 1;
                        }
                        prop_assert_eq!(&visible(&n), &hist[at], "après annulation : {:?}", acts);
                    }
                    Act::Redo => {
                        let moved = !n.redo().is_empty();
                        prop_assert_eq!(moved, at + 1 < hist.len(), "rétablissement possible ssi annulé");
                        if moved {
                            at += 1;
                        }
                        prop_assert_eq!(&visible(&n), &hist[at], "après rétablissement : {:?}", acts);
                    }
                    a => {
                        if user(&mut n, a) {
                            hist.truncate(at + 1);
                            hist.push(visible(&n));
                            at += 1;
                        }
                    }
                }
            }
            while at > 0 {
                prop_assert!(!n.undo().is_empty());
                at -= 1;
                prop_assert_eq!(&visible(&n), &hist[at]);
            }
            prop_assert_eq!(&visible(&n), &hist[0], "tout annulé = document initial");
            while at + 1 < hist.len() {
                prop_assert!(!n.redo().is_empty());
                at += 1;
                prop_assert_eq!(&visible(&n), &hist[at]);
            }
        }
    }
}
