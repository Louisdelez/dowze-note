//! Cartes d'étude : paquets et cartes d'une note (ops `Payload::Study` de `nb-model`), révision
//! espacée (Again / Hard / Good / Easy, journal des révisions dans `nb-store`), import TXT / CSV /
//! `.apkg` (limite de 3 000 cartes du plan gratuit) et export CSV (`nb-ntb::study`).
//!
//! Les commandes passent par `EditCommand::Study*` ([`crate::commands`]) ; les vues sont
//! [`DeckRecord`], [`CardRecord`] et [`ReviewRecord`].

use nb_model::ids::EntityId;
use nb_model::state::NoteState;
use nb_model::study::{CardFace, CardPatch, CardProps, DeckPatch, DeckProps, Rating, Review, Scheduler, SchedulerConfig};
use nb_ntb::study::{StudyFormat, StudyImportError};

use crate::commands::entity_key;
use crate::store::LibraryStore;
use crate::EditorController;

/// Cartes nouvelles au plus par séance.
pub const NEW_PER_SESSION: usize = 20;

/// Paquet, avec ses compteurs d'échéance.
#[derive(Clone, Debug, PartialEq)]
pub struct DeckRecord {
    pub id: String,
    pub name: String,
    pub cards: u32,
    pub new: u32,
    pub learning: u32,
    pub review: u32,
}

/// Carte.
#[derive(Clone, Debug, PartialEq)]
pub struct CardRecord {
    pub id: String,
    pub front: String,
    pub back: String,
    pub suspended: bool,
}

/// Séance de révision en cours.
#[derive(Clone, Debug, PartialEq)]
pub struct ReviewRecord {
    pub deck: String,
    pub deck_name: String,
    /// Carte courante (`None` : séance terminée).
    pub card: Option<CardRecord>,
    pub revealed: bool,
    /// Cartes restantes (courante comprise).
    pub remaining: u32,
    pub done: u32,
    /// Échéance proposée par chaque bouton (« < 1 min », « 10 min », « 1 j », « 4 j »).
    pub previews: [String; 4],
}

/// Vue d'étude d'une note (réponse `EditReply::Study`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StudyView {
    pub decks: Vec<DeckRecord>,
    /// Cartes du paquet demandé (vide sinon).
    pub cards: Vec<CardRecord>,
    pub review: Option<ReviewRecord>,
}

/// Séance (état de l'éditeur).
#[derive(Clone, Debug, Default)]
pub struct StudyState {
    session: Option<Session>,
}

#[derive(Clone, Debug)]
struct Session {
    deck: EntityId,
    queue: Vec<EntityId>,
    revealed: bool,
    done: u32,
    scheduler: Scheduler,
}

/// Libellé d'un délai (ms).
pub fn delay_label(ms: i64) -> String {
    // Libellé dans la langue de l'interface (« < 1 min », « 10 min », « 5 h », « 4 j »…).
    {
        nb_i18n::current().format_due(ms)
    }
}

fn rating_of(r: u8) -> Rating {
    match r {
        0 => Rating::Again,
        1 => Rating::Hard,
        2 => Rating::Good,
        _ => Rating::Easy,
    }
}

fn card_ids(state: &NoteState, deck: EntityId) -> Vec<EntityId> {
    state.cards(deck).iter().filter(|c| !c.state.suspended.value).map(|c| c.id).collect()
}

/// Paquets de la note, avec leurs compteurs (révisions lues dans le stockage).
pub fn decks(ed: &EditorController, store: Option<&dyn LibraryStore>, now: i64) -> Vec<DeckRecord> {
    let state = ed.note.state();
    let reviews = store.and_then(|s| s.reviews(ed.note_id).ok()).unwrap_or_default();
    let sch = Scheduler::replay(SchedulerConfig::default(), &reviews);
    state
        .decks()
        .iter()
        .map(|d| {
            let ids = card_ids(state, d.id);
            let c = sch.counts(&ids, now);
            DeckRecord { id: entity_key(d.id), name: d.state.name.value.clone(), cards: state.cards(d.id).len() as u32, new: c.new as u32, learning: c.learning as u32, review: c.review as u32 }
        })
        .collect()
}

/// Cartes d'un paquet.
pub fn cards(ed: &EditorController, deck: EntityId) -> Vec<CardRecord> {
    ed.note.state().cards(deck).iter().map(|c| CardRecord { id: entity_key(c.id), front: c.state.front.value.text.clone(), back: c.state.back.value.text.clone(), suspended: c.state.suspended.value }).collect()
}

/// Crée un paquet.
pub fn create_deck(ed: &mut EditorController, name: &str) -> EntityId {
    ed.close_group();
    let id = ed.note.create_deck(DeckProps { name: name.trim().to_owned(), ..Default::default() });
    ed.bump();
    id
}

pub fn rename_deck(ed: &mut EditorController, deck: EntityId, name: &str) {
    ed.close_group();
    ed.note.modify_deck(deck, DeckPatch { name: Some(name.trim().to_owned()), ..Default::default() });
    ed.bump();
}

/// Supprime un paquet et ses cartes (une étape).
pub fn delete_deck(ed: &mut EditorController, deck: EntityId) {
    let mut targets: Vec<nb_model::op::DeleteTarget> = ed.note.state().cards(deck).iter().map(|c| nb_model::op::DeleteTarget::Entity(c.id)).collect();
    targets.push(nb_model::op::DeleteTarget::Entity(deck));
    ed.close_group();
    ed.note.set_deleted(targets, true);
    ed.bump();
}

pub fn add_card(ed: &mut EditorController, deck: EntityId, front: &str, back: &str) -> EntityId {
    ed.close_group();
    let id = ed.note.create_card(CardProps { deck, front: CardFace::plain(front.trim()), back: CardFace::plain(back.trim()), ..Default::default() });
    ed.bump();
    id
}

pub fn edit_card(ed: &mut EditorController, card: EntityId, front: &str, back: &str) {
    ed.close_group();
    ed.note.modify_card(card, CardPatch { front: Some(CardFace::plain(front.trim())), back: Some(CardFace::plain(back.trim())), ..Default::default() });
    ed.bump();
}

pub fn suspend_card(ed: &mut EditorController, card: EntityId, suspended: bool) {
    ed.close_group();
    ed.note.modify_card(card, CardPatch { suspended: Some(suspended), ..Default::default() });
    ed.bump();
}

pub fn delete_card(ed: &mut EditorController, card: EntityId) {
    ed.close_group();
    ed.note.set_deleted(vec![nb_model::op::DeleteTarget::Entity(card)], true);
    ed.bump();
}

/// Importe des cartes d'un fichier (format d'après le nom ; texte saisi si `file_name` est
/// vide) dans un nouveau paquet. `limit` : limite du plan (`None` = illimité).
pub fn import(ed: &mut EditorController, deck_name: &str, file_name: &str, bytes: &[u8], limit: Option<usize>) -> Result<(EntityId, usize), StudyImportError> {
    let format = if file_name.is_empty() { StudyFormat::Manual } else { StudyFormat::from_file_name(file_name).ok_or(StudyImportError::Format(crate::i18n::t("study-unknown-extension")))? };
    let cards = nb_ntb::study::read_cards(format, bytes, limit)?;
    let name = if deck_name.trim().is_empty() { file_name.rsplit_once('.').map(|(s, _)| s).unwrap_or("Cartes").to_owned() } else { deck_name.trim().to_owned() };
    ed.close_group();
    let (deck, ids) = nb_ntb::study::apply_import(&mut ed.note, &name, &cards);
    ed.bump();
    Ok((deck, ids.len()))
}

/// Export CSV (`front,back`, CRLF).
pub fn export_csv(ed: &EditorController, deck: EntityId) -> String {
    nb_ntb::study::export_csv(ed.note.state(), deck)
}

/// Commence une séance sur un paquet.
pub fn start(ed: &mut EditorController, store: Option<&dyn LibraryStore>, deck: EntityId, now: i64) -> Option<ReviewRecord> {
    ed.note.state().live_entity(deck)?;
    let reviews = store.and_then(|s| s.reviews(ed.note_id).ok()).unwrap_or_default();
    let scheduler = Scheduler::replay(SchedulerConfig::default(), &reviews);
    let ids = card_ids(ed.note.state(), deck);
    let queue = scheduler.queue(&ids, now, NEW_PER_SESSION);
    ed.study.session = Some(Session { deck, queue, revealed: false, done: 0, scheduler });
    review(ed, now)
}

/// Montre le verso.
pub fn reveal(ed: &mut EditorController, now: i64) -> Option<ReviewRecord> {
    ed.study.session.as_mut()?.revealed = true;
    review(ed, now)
}

/// Note la carte courante (0 Again, 1 Hard, 2 Good, 3 Easy) : révision enregistrée, carte
/// replacée dans la file si elle revient pendant la séance (apprentissage).
pub fn rate(ed: &mut EditorController, store: Option<&dyn LibraryStore>, rating: u8, now: i64) -> Option<ReviewRecord> {
    let note = ed.note_id;
    let s = ed.study.session.as_mut()?;
    let card = *s.queue.first()?;
    let r = Review { card, at_ms: now, rating: rating_of(rating) };
    let next = s.scheduler.apply(&r);
    if let Some(st) = store {
        let _ = st.append_review(note, r);
    }
    s.queue.remove(0);
    s.done += 1;
    s.revealed = false;
    // Échéance pendant la séance (étapes d'apprentissage de quelques minutes) : en fin de file.
    if next.due_ms <= now + 20 * 60_000 && !matches!(next.phase, nb_model::study::CardPhase::Review) {
        s.queue.push(card);
    }
    review(ed, now)
}

/// Termine la séance.
pub fn end(ed: &mut EditorController) {
    ed.study.session = None;
}

/// Vue de la séance en cours.
pub fn review(ed: &EditorController, now: i64) -> Option<ReviewRecord> {
    let s = ed.study.session.as_ref()?;
    let state = ed.note.state();
    let deck_name = state.decks().iter().find(|d| d.id == s.deck).map(|d| d.state.name.value.clone()).unwrap_or_default();
    let card = s.queue.first().and_then(|c| state.cards(s.deck).into_iter().find(|v| v.id == *c)).map(|c| CardRecord { id: entity_key(c.id), front: c.state.front.value.text.clone(), back: c.state.back.value.text.clone(), suspended: c.state.suspended.value });
    let previews = match s.queue.first() {
        Some(c) => s.scheduler.config.preview(&s.scheduler.get(*c), now).map(|(_, ms)| delay_label(ms)),
        None => Default::default(),
    };
    Some(ReviewRecord { deck: entity_key(s.deck), deck_name, card, revealed: s.revealed, remaining: s.queue.len() as u32, done: s.done, previews })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor() -> EditorController {
        let mut e = EditorController::blank(nb_model::ids::SiteId(3));
        e.resize(800.0, 600.0);
        e
    }

    #[test]
    fn decks_cards_review_and_persisted_schedule() {
        let srv = crate::store::memory_server();
        let c = srv.client();
        let mut e = editor();
        let d = create_deck(&mut e, "Biologie");
        add_card(&mut e, d, "ADN", "acide désoxyribonucléique");
        let k2 = add_card(&mut e, d, "ARN", "acide ribonucléique");
        let list = decks(&e, Some(&c), 0);
        assert_eq!((list[0].name.as_str(), list[0].cards, list[0].new), ("Biologie", 2, 2));
        edit_card(&mut e, k2, "ARN", "ribonucléique");
        assert_eq!(cards(&e, d)[1].back, "ribonucléique");
        // Séance : la première carte, verso, Good → reste en apprentissage (revient), Easy → sortie.
        let r = start(&mut e, Some(&c), d, 0).unwrap();
        assert_eq!((r.remaining, r.revealed), (2, false));
        assert_eq!(r.previews[0], "1 min");
        let r = reveal(&mut e, 0).unwrap();
        assert!(r.revealed);
        let r = rate(&mut e, Some(&c), 2, 0).unwrap();
        assert_eq!(r.remaining, 2, "Good en apprentissage : la carte revient en fin de file");
        let r = rate(&mut e, Some(&c), 3, 1).unwrap();
        assert_eq!(r.remaining, 1);
        let r = rate(&mut e, Some(&c), 3, 2).unwrap();
        assert_eq!((r.remaining, r.done), (0, 3));
        assert!(r.card.is_none());
        // Révisions persistées : relues par une nouvelle séance (plus de nouvelles cartes).
        assert_eq!(c.reviews(e.note_id).unwrap().len(), 3);
        let list = decks(&e, Some(&c), 0);
        assert_eq!(list[0].new, 0);
        end(&mut e);
        assert!(review(&e, 0).is_none());
        // Suppression du paquet : une étape d'annulation.
        delete_deck(&mut e, d);
        assert!(decks(&e, None, 0).is_empty());
        e.undo();
        assert_eq!(decks(&e, None, 0).len(), 1);
    }

    #[test]
    fn import_limit_and_csv_round_trip() {
        let mut e = editor();
        let (d, n) = import(&mut e, "", "vocabulaire.csv", b"front,back\nchat,cat\n\"a, b\",c\n", None).unwrap();
        assert_eq!(n, 2);
        assert_eq!(decks(&e, None, 0)[0].name, "vocabulaire");
        let csv = export_csv(&e, d);
        assert!(csv.contains("\"a, b\",c"), "{csv}");
        let (_, n2) = import(&mut e, "Saisie", "", b"un, one; deux\ttwo", None).unwrap();
        assert_eq!(n2, 2);
        let many: String = (0..3001).map(|i| format!("t{i},d{i}\n")).collect();
        match import(&mut e, "Gros", "gros.csv", many.as_bytes(), Some(nb_ntb::study::FREE_IMPORT_CARD_LIMIT)) {
            Err(StudyImportError::QuotaExceeded { count, limit }) => assert_eq!((count, limit), (3001, 3000)),
            other => panic!("{other:?}"),
        }
        assert_eq!(decks(&e, None, 0).len(), 2, "aucune écriture au-delà de la limite");
        assert!(matches!(import(&mut e, "", "x.doc", b"a,b", None), Err(StudyImportError::Format(_))));
        assert_eq!(delay_label(4 * 86_400_000), "4 j");
    }
}
