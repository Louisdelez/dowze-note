//! Paquets et cartes d'étude : synchronisation, annulation, instantanés.

use nb_model::prelude::*;
use nb_model::study::CardOrigin;

fn card(deck: EntityId, front: &str, back: &str) -> CardProps {
    CardProps { deck, front: CardFace::plain(front), back: CardFace::plain(back), origin: CardOrigin::Imported, ..Default::default() }
}

#[test]
fn decks_and_cards_converge_and_undo() {
    let mut a = Note::new(NoteHeader::default(), SiteId(1));
    let mut b = Note::new(NoteHeader::default(), SiteId(2));
    let deck = a.create_deck(DeckProps { name: "Verbes".into(), ..Default::default() });
    let ids = a.create_cards([card(deck, "être", "to be"), card(deck, "avoir", "to have")]);
    assert_eq!(a.state().cards(deck).len(), 2);
    b.receive_all(a.take_outgoing(100));
    // Modifications concurrentes de champs différents : les deux restent.
    b.modify_card(ids[0], CardPatch { back: Some(CardFace::plain("to be / being")), ..Default::default() });
    a.modify_card(ids[0], CardPatch { suspended: Some(true), ..Default::default() });
    a.receive_all(b.take_outgoing(100));
    b.receive_all(a.take_outgoing(100));
    assert_eq!(a.state(), b.state());
    let c = &a.state().cards(deck)[0].state;
    assert_eq!(c.back.value.text, "to be / being");
    assert!(c.suspended.value);

    // L'annulation retire la modification locale puis l'import groupé d'un coup.
    a.undo();
    assert!(!a.state().cards(deck)[0].state.suspended.value);
    a.undo();
    assert!(a.state().cards(deck).is_empty());
    a.redo();
    assert_eq!(a.state().cards(deck).len(), 2);

    // Suppression du paquet : ses cartes disparaissent des vues.
    a.set_deleted(vec![DeleteTarget::Entity(deck)], true);
    assert!(a.state().decks().is_empty());
    assert_eq!(a.state().card_count(), 0);

    // Instantané et ops : jamais exportées en .ntb.
    let snap = a.snapshot_bytes();
    let back = Note::from_snapshot(SiteId(1), &snap, []).unwrap();
    assert_eq!(back.state(), a.state());
    assert!(Payload::Study(Box::new(StudyOp::CreateDeck(DeckProps::default()))).ntb_kind().is_none());
}
