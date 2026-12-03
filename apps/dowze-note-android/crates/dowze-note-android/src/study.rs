//! Study cards (panel of the editor, `Eng` global): decks, cards, spaced-repetition session,
//! import (TXT, CSV, Anki) and CSV export through the Storage Access Framework.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use nb_app::commands::{EditCommand, EditReply};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::app::{app, App};
use crate::{DeckItem, Eng, MobileWindow, StudyCard};

fn study(cmd: EditCommand) -> EditReply {
    let Some(w) = app() else { return EditReply::Error { message: String::new() } };
    let r = w.borrow_mut().edit(cmd);
    push(&w.borrow(), Some(&r));
    r
}

/// Decks, cards of the chosen deck, session.
pub fn push(win: &App, reply: Option<&EditReply>) {
    let Some(a) = win.window() else { return };
    let e = a.global::<Eng>();
    let Some(p) = win.pane.as_ref() else { return };
    let deck = e.get_deck().to_string();
    let deck_id = nb_app::commands::parse_entity_key(&deck);
    let now = nb_app::now_ms();
    let decks = nb_app::study::decks(&p.ed, Some(&win.lib.store), now);
    if deck_id.is_some() && !decks.iter().any(|d| d.id == deck) {
        e.set_deck("".into());
    }
    e.set_decks(ModelRc::new(VecModel::from(
        decks.iter().map(|d| DeckItem { id: d.id.as_str().into(), name: d.name.as_str().into(), cards: d.cards as i32, new: d.new as i32, learning: d.learning as i32, review: d.review as i32 }).collect::<Vec<_>>(),
    )));
    let cards = deck_id.map(|d| nb_app::study::cards(&p.ed, d)).unwrap_or_default();
    e.set_cards(ModelRc::new(VecModel::from(cards.iter().map(|c| StudyCard { id: c.id.as_str().into(), front: c.front.as_str().into(), back: c.back.as_str().into(), suspended: c.suspended }).collect::<Vec<_>>())));
    let review = match reply {
        Some(EditReply::Study(v)) => v.review.clone(),
        _ => nb_app::study::review(&p.ed, now),
    };
    match review {
        Some(r) => {
            e.set_rv_active(true);
            e.set_rv_deck_name(r.deck_name.as_str().into());
            e.set_rv_remaining(r.remaining as i32);
            e.set_rv_done(r.done as i32);
            e.set_rv_revealed(r.revealed);
            e.set_rv_finished(r.card.is_none());
            if let Some(c) = &r.card {
                e.set_rv_front(c.front.as_str().into());
                e.set_rv_back(c.back.as_str().into());
            }
            e.set_rv_previews(ModelRc::new(VecModel::from(r.previews.iter().map(|s| SharedString::from(s.as_str())).collect::<Vec<_>>())));
        }
        None => e.set_rv_active(false),
    }
}

fn deck_of(win: &Weak<RefCell<App>>) -> String {
    win.upgrade().and_then(|w| w.borrow().window()).map(|a| a.global::<Eng>().get_deck().to_string()).unwrap_or_default()
}

pub fn wire(window: &MobileWindow, win: &Rc<RefCell<App>>) {
    let g = window.global::<Eng>();
    let weak = Rc::downgrade(win);
    g.on_study_toggle({
        let weak = weak.clone();
        move || {
            let Some(w) = weak.upgrade() else { return };
            let open = {
                let Some(a) = w.borrow().window() else { return };
                let e = a.global::<Eng>();
                e.set_study_open(!e.get_study_open());
                e.get_study_open()
            };
            if open {
                push(&w.borrow(), None);
            }
        }
    });
    g.on_study_select({
        let weak = weak.clone();
        move |id| {
            let Some(w) = weak.upgrade() else { return };
            if let Some(a) = w.borrow().window() {
                a.global::<Eng>().set_deck(id);
            }
            push(&w.borrow(), None);
        }
    });
    g.on_study_new_deck({
        let weak = weak.clone();
        move |name| {
            if let EditReply::Created { id } = study(EditCommand::StudyCreateDeck { name: name.to_string() }) {
                if let Some(w) = weak.upgrade() {
                    if let Some(a) = w.borrow().window() {
                        a.global::<Eng>().set_deck(id.into());
                    }
                    push(&w.borrow(), None);
                }
            }
        }
    });
    g.on_study_delete_deck(|id| {
        study(EditCommand::StudyDeleteDeck { deck: id.to_string() });
    });
    g.on_study_add_card({
        let weak = weak.clone();
        move |front, back| {
            let deck = deck_of(&weak);
            if let EditReply::Created { .. } = study(EditCommand::StudyAddCard { deck, front: front.to_string(), back: back.to_string() }) {
                if let Some(a) = weak.upgrade().and_then(|w| w.borrow().window()) {
                    a.global::<Eng>().set_new_front("".into());
                    a.global::<Eng>().set_new_back("".into());
                }
            }
        }
    });
    g.on_study_delete_card(|id| {
        study(EditCommand::StudyDeleteCard { card: id.to_string() });
    });
    g.on_study_import(|| {
        let r = crate::pick_documents(&["text/plain", "text/csv", "text/tab-separated-values", "application/octet-stream", "application/zip"], false, |uris| {
            let Some(uri) = uris.into_iter().next() else { return };
            match crate::read_document(&uri) {
                Ok((name, bytes)) => {
                    study(EditCommand::StudyImport { deck_name: String::new(), file_name: name, bytes, limit: Some(nb_app::formats::FREE_IMPORT_CARD_LIMIT as u32) });
                }
                Err(e) => {
                    if let Some(a) = app() {
                        a.borrow_mut().error("Import des cartes impossible", &e);
                    }
                }
            }
        });
        if let Err(e) = r {
            if let Some(a) = app() {
                a.borrow_mut().toast(&e);
            }
        }
    });
    g.on_study_export({
        let weak = weak.clone();
        move || {
            let deck = deck_of(&weak);
            if deck.is_empty() {
                if let Some(a) = app() {
                    a.borrow_mut().toast("Choisissez d'abord un paquet");
                }
                return;
            }
            let Some(w) = app() else { return };
            let reply = w.borrow_mut().edit(EditCommand::StudyExportCsv { deck });
            if let EditReply::File(f) = reply {
                let bytes = f.bytes.clone();
                let _ = crate::create_document(&f.file_name, dowze_note_android_core::mime::of_extension("csv"), move |uri| {
                    if let Some(uri) = uri {
                        let msg = match crate::write_document(&uri, &bytes) {
                            Ok(()) => "Cartes exportées".to_string(),
                            Err(e) => e,
                        };
                        if let Some(a) = app() {
                            a.borrow_mut().toast(&msg);
                        }
                    }
                });
            }
        }
    });
    g.on_study_start({
        let weak = weak.clone();
        move || {
            let deck = deck_of(&weak);
            study(EditCommand::StudyStart { deck });
        }
    });
    g.on_study_reveal(|| {
        study(EditCommand::StudyReveal);
    });
    g.on_study_rate(|r| {
        study(EditCommand::StudyRate { rating: r.clamp(0, 3) as u8 });
    });
    g.on_study_end(|| {
        study(EditCommand::StudyEnd);
    });
}
