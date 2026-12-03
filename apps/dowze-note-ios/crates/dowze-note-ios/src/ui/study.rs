//! Cartes d'étude de la note (spec 51) : paquets (créer, renommer, supprimer, ajouter une carte,
//! importer TXT / CSV / `.apkg`, exporter CSV) et séance de révision (recto, verso, quatre
//! notes avec l'échéance de chacune). Tout par `EditCommand::Study*`.

use dowze_note_ios_core::l10n::tk;
use dowze_note_ios_core::study_ui::{finished, progress, rating_buttons};
use nb_app::api::Reply;
use nb_app::commands::EditCommand;
use nb_app::study::StudyView;
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::UIViewController;

use super::list_panel::ListPanel;
use super::util::{self, action, destructive, menu};
use crate::app::state;

fn view(handle: u64, cmd: EditCommand) -> Option<StudyView> {
    match state::edit(handle, cmd) {
        Reply::Study(v) => Some(v),
        _ => None,
    }
}

/// Paquets de la note.
pub fn decks_controller(handle: u64, mtm: MainThreadMarker) -> Retained<ListPanel> {
    ListPanel::new(mtm, tk("ios-study-cartes-etude"), move |panel, stack| {
        let mtm = panel.mtm();
        let decks = view(handle, EditCommand::StudyDecks).map(|v| v.decks).unwrap_or_default();
        let w = panel.weak();
        panel.row(stack, tk("ios-study-nouveau-paquet-2"), "", "plus.rectangle.on.rectangle", Some(Box::new(move || {
            let Some(p) = w.load() else { return };
            let w2 = p.weak();
            util::prompt(&p, tk("ios-study-nouveau-paquet"), "", tk("ios-study-creer"), move |name| {
                state::edit(handle, EditCommand::StudyCreateDeck { name });
                if let Some(p) = w2.load() {
                    p.reload();
                }
            });
        })), None);
        let w = panel.weak();
        panel.row(stack, tk("ios-study-importer-cartes"), tk("ios-study-txt-csv-apkg-3-000"), "square.and.arrow.down", Some(Box::new(move || {
            if let Some(p) = w.load() {
                super::share::present_study_import(&p, handle);
            }
        })), None);
        if decks.is_empty() {
            panel.text(stack, tk("ios-study-aucun-paquet-cette-note"), unsafe { objc2_ui_kit::UIFontTextStyleFootnote });
        }
        for d in decks {
            let sub = dowze_note_ios_core::l10n::t_args("ios-study-deck-stats", &[("cards", d.cards.into()), ("new", d.new.into()), ("learning", d.learning.into()), ("review", d.review.into())]);
            let (id, name) = (d.id.clone(), d.name.clone());
            let (i1, i2, i3, i4, i5) = (id.clone(), id.clone(), id.clone(), id.clone(), id.clone());
            let (w1, w2, w3, w4, w5) = (panel.weak(), panel.weak(), panel.weak(), panel.weak(), panel.weak());
            let items = vec![
                Retained::into_super(action(tk("ios-study-reviser"), Some("rectangle.on.rectangle.angled"), mtm, move || {
                    if let Some(p) = w1.load() {
                        let r = review_controller(handle, &i1, p.mtm());
                        if let Some(nav) = p.navigationController() {
                            nav.pushViewController_animated(&r, true);
                        }
                    }
                })),
                Retained::into_super(action(tk("ios-study-ajouter-carte"), Some("plus"), mtm, move || {
                    let Some(p) = w2.load() else { return };
                    let deck = i2.clone();
                    let w = p.weak();
                    util::prompt(&p, tk("ios-study-recto"), "", tk("ios-study-suivant"), move |front| {
                        let Some(p) = w.load() else { return };
                        let (deck, w) = (deck.clone(), p.weak());
                        util::prompt(&p, tk("ios-study-verso"), "", tk("ios-common-ajouter"), move |back| {
                            state::edit(handle, EditCommand::StudyAddCard { deck: deck.clone(), front: front.clone(), back });
                            if let Some(p) = w.load() {
                                p.reload();
                            }
                        });
                    });
                })),
                Retained::into_super(action(tk("ios-common-renommer-2"), Some("pencil"), mtm, move || {
                    let Some(p) = w3.load() else { return };
                    let (deck, w) = (i3.clone(), p.weak());
                    util::prompt(&p, tk("ios-study-renommer-paquet"), &name, tk("ios-common-renommer"), move |n| {
                        state::edit(handle, EditCommand::StudyRenameDeck { deck: deck.clone(), name: n });
                        if let Some(p) = w.load() {
                            p.reload();
                        }
                    });
                })),
                Retained::into_super(action(tk("ios-study-exporter-csv"), Some("square.and.arrow.up"), mtm, move || {
                    let Some(p) = w4.load() else { return };
                    if let Reply::File(f) = state::edit(handle, EditCommand::StudyExportCsv { deck: i4.clone() }) {
                        super::share::share_file(&p, f, None);
                    }
                })),
                Retained::into_super(destructive(action(tk("ios-study-supprimer-paquet"), Some("trash"), mtm, move || {
                    state::edit(handle, EditCommand::StudyDeleteDeck { deck: i5.clone() });
                    if let Some(p) = w5.load() {
                        p.reload();
                    }
                }))),
            ];
            panel.row(stack, &d.name, &sub, "rectangle.stack", None, Some(menu(&d.name, items, mtm)));
        }
    })
}

/// Séance de révision d'un paquet.
pub fn review_controller(handle: u64, deck: &str, mtm: MainThreadMarker) -> Retained<ListPanel> {
    let started = std::cell::Cell::new(false);
    let deck = deck.to_owned();
    ListPanel::new(mtm, tk("ios-study-revision"), move |panel, stack| {
        let v = if started.replace(true) { view(handle, EditCommand::StudyDecks) } else { view(handle, EditCommand::StudyStart { deck: deck.clone() }) };
        let Some(r) = v.and_then(|v| v.review) else {
            panel.text(stack, tk("ios-study-seance-terminee"), unsafe { objc2_ui_kit::UIFontTextStyleTitle2 });
            return;
        };
        panel.header(stack, &format!("{} — {}", r.deck_name, progress(&r)));
        if finished(&r) {
            panel.text(stack, tk("ios-study-toutes-cartes-jour-sont-revues"), unsafe { objc2_ui_kit::UIFontTextStyleTitle2 });
            let w = panel.weak();
            panel.row(stack, tk("ios-study-terminer"), "", "checkmark", Some(Box::new(move || {
                state::edit(handle, EditCommand::StudyEnd);
                if let Some(nav) = w.load().and_then(|p| p.navigationController()) {
                    nav.popViewControllerAnimated(true);
                }
            })), None);
            return;
        }
        let card = r.card.clone().unwrap_or_else(|| nb_app::study::CardRecord { id: String::new(), front: String::new(), back: String::new(), suspended: false });
        panel.text(stack, &card.front, unsafe { objc2_ui_kit::UIFontTextStyleTitle1 });
        if r.revealed {
            panel.text(stack, &card.back, unsafe { objc2_ui_kit::UIFontTextStyleTitle3 });
            for (rating, label, next) in rating_buttons(&r) {
                let w = panel.weak();
                panel.row(stack, &label, &next, "hand.thumbsup", Some(Box::new(move || {
                    state::edit(handle, EditCommand::StudyRate { rating });
                    if let Some(p) = w.load() {
                        p.reload();
                    }
                })), None);
            }
        } else {
            let w = panel.weak();
            panel.row(stack, tk("ios-study-afficher-reponse"), "", "eye", Some(Box::new(move || {
                state::edit(handle, EditCommand::StudyReveal);
                if let Some(p) = w.load() {
                    p.reload();
                }
            })), None);
        }
    })
}

/// Présente les paquets en feuille.
pub fn present(from: &UIViewController, handle: u64) {
    let mtm = MainThreadMarker::from(from);
    let vc = decks_controller(handle, mtm);
    let nav = objc2_ui_kit::UINavigationController::initWithRootViewController(objc2_ui_kit::UINavigationController::alloc(mtm), &vc);
    nav.setModalPresentationStyle(objc2_ui_kit::UIModalPresentationStyle::FormSheet);
    from.presentViewController_animated_completion(&nav, true, None);
}
