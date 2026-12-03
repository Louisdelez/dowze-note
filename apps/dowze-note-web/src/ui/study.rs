//! Cartes d'étude de la note (`EditCommand::Study*`) : paquets, cartes, séance de révision
//! (révéler, noter 1–4), import TXT / CSV / Anki `.apkg`, export CSV. Même modèle que la
//! coquille de bureau (`engines_ui.rs`, `push_study`).

use dioxus::prelude::*;
use nb_app::commands::{EditCommand as C, EditReply};
use nb_app::study::StudyView;

use super::editor::cmd;
use super::{use_rev, Icon};
use crate::core::{self, with};

pub fn open() {
    with(|c| {
        c.study_open = true;
        c.ui.close_popovers();
    });
    core::refresh();
}

fn view(deck: &str) -> StudyView {
    let c = if deck.is_empty() { C::StudyDecks } else { C::StudyCards { deck: deck.to_string() } };
    let r = with(|core| core.session.as_mut().map(|s| s.ed.apply_with(c, crate::util::perf_now(), &core.lib.store)));
    match r {
        Some(EditReply::Study(v)) => v,
        _ => StudyView::default(),
    }
}

fn set_deck(id: String) {
    with(|c| c.study_deck = id);
    core::refresh();
}

/// Import (limite du plan gratuit vérifiée avant toute écriture).
fn import() {
    crate::util::pick_one(".txt,.csv,.tsv,.apkg,.colpkg,text/plain,text/csv", |name, bytes| {
        let r = cmd(C::StudyImport { deck_name: String::new(), file_name: name, bytes, limit: Some(nb_app::formats::FREE_IMPORT_CARD_LIMIT as u32) });
        if let EditReply::Created { id } = r {
            set_deck(id);
            core::toast(crate::util::t("web-study-cartes-importees"));
        }
    });
}

#[component]
pub fn StudyPanel() -> Element {
    let _ = use_rev();
    let deck = with(|c| c.study_deck.clone());
    let v = view(&deck);
    let mut new_deck = use_signal(String::new);
    let mut front = use_signal(String::new);
    let mut back = use_signal(String::new);
    let deck_name = v.decks.iter().find(|d| d.id == deck).map(|d| d.name.clone());
    if let Some(r) = v.review.clone() {
        return rsx! {
            aside { class: "study-panel", "aria-label": crate::util::t("web-study-revision"),
                div { class: "pm-head",
                    h2 { {crate::util::tf("web-study-revision-2", &[("deck_name", r.deck_name.to_string())])} }
                    div { class: "grow" }
                    button { class: "icon-btn small", "aria-label": crate::util::t("web-study-terminer-seance"), onclick: move |_| { cmd(C::StudyEnd); }, Icon { name: "x" } }
                }
                p { class: "small dim", role: "status", {crate::util::tn("web-study-revisee-restante", &[("done", crate::util::Arg::from(r.done)), ("remaining", crate::util::Arg::from(r.remaining))])} }
                match r.card.clone() {
                    None => rsx! {
                        div { class: "study-card", p { {crate::util::t("web-study-seance-terminee-bravo")} } }
                        button { class: "btn primary", onclick: move |_| { cmd(C::StudyEnd); }, {crate::util::t("web-billing-fermer")} }
                    },
                    Some(card) => rsx! {
                        div { class: "study-card", "aria-live": "polite",
                            div { class: "study-front", "{card.front}" }
                            if r.revealed {
                                hr {}
                                div { class: "study-back", "{card.back}" }
                            }
                        }
                        if !r.revealed {
                            button { id: "study-reveal", class: "btn primary", onclick: move |_| { cmd(C::StudyReveal); crate::util::focus_later("study-rate-3"); }, {crate::util::t("web-study-afficher-reponse-espace")} }
                        } else {
                            div { class: "study-rates", role: "group", "aria-label": {crate::util::t("web-study-difficulte")},
                                for (i, label) in [{crate::util::t("web-study-revoir")}, {crate::util::t("web-study-difficile")}, {crate::util::t("web-study-correct")}, {crate::util::t("web-study-facile")}].into_iter().enumerate() {
                                    button { key: "{i}", id: if i == 2 { "study-rate-3" } else { "" }, class: if i == 2 { "btn primary" } else { "btn" },
                                        onclick: move |_| { cmd(C::StudyRate { rating: i as u8 + 1 }); crate::util::focus_later("study-reveal"); },
                                        span { "{label}" } span { class: "small dim", "{r.previews[i]}" }
                                    }
                                }
                            }
                        }
                    },
                }
            }
        };
    }
    rsx! {
        aside { class: "study-panel", "aria-label": crate::util::t("web-editor-cartes-etude"),
            div { class: "pm-head",
                h2 { {crate::util::t("web-editor-cartes-etude")} }
                div { class: "grow" }
                button { class: "icon-btn small", "aria-label": crate::util::t("web-study-fermer-cartes-etude"), onclick: move |_| { with(|c| c.study_open = false); core::refresh(); }, Icon { name: "x" } }
            }
            if deck.is_empty() {
                ul { class: "deck-list",
                    for d in v.decks.clone() {
                        li { key: "{d.id}", class: "deck-row",
                            button { class: "grow deck-btn", onclick: { let id = d.id.clone(); move |_| set_deck(id.clone()) },
                                span { class: "deck-name", "{d.name}" }
                                span { class: "small dim", {crate::util::tn("web-study-cartes-nouvelles-cours-revoir", &[("cards", crate::util::Arg::from(d.cards)), ("new", crate::util::Arg::from(d.new)), ("learning", crate::util::Arg::from(d.learning)), ("review", crate::util::Arg::from(d.review))])} }
                            }
                            button { class: "btn small primary", disabled: d.cards == 0, onclick: { let id = d.id.clone(); move |_| { cmd(C::StudyStart { deck: id.clone() }); crate::util::focus_later("study-reveal"); } }, {crate::util::t("web-learn-reviser")} }
                        }
                    }
                }
                if v.decks.is_empty() { p { class: "small dim", {crate::util::t("web-study-aucun-paquet-note")} } }
                div { class: "row",
                    input { class: "grow", r#type: "text", placeholder: crate::util::t("web-study-nouveau-paquet"), "aria-label": crate::util::t("web-study-nom-nouveau-paquet"), value: "{new_deck}", oninput: move |e: FormEvent| new_deck.set(e.value()) }
                    button { class: "btn small", disabled: new_deck().trim().is_empty(), onclick: move |_| {
                        if let EditReply::Created { id } = cmd(C::StudyCreateDeck { name: new_deck().trim().to_string() }) { new_deck.set(String::new()); set_deck(id); }
                    }, {crate::util::t("web-library-creer")} }
                }
                button { class: "btn small", onclick: move |_| import(), Icon { name: "upload" } span { "Importer (TXT, CSV, Anki .apkg)" } }
            } else {
                div { class: "row",
                    button { class: "icon-btn small", "aria-label": crate::util::t("web-study-retour-paquets"), onclick: move |_| set_deck(String::new()), Icon { name: "chevron-left" } }
                    h3 { class: "grow", "{deck_name.clone().unwrap_or_default()}" }
                    button { class: "btn small primary", disabled: v.cards.is_empty(), onclick: { let id = deck.clone(); move |_| { cmd(C::StudyStart { deck: id.clone() }); } }, {crate::util::t("web-learn-reviser")} }
                }
                ul { class: "card-list",
                    for card in v.cards.clone() {
                        li { key: "{card.id}", class: "card-row", "data-suspended": "{card.suspended}",
                            div { class: "grow", div { "{card.front}" } div { class: "small dim", "{card.back}" } }
                            button { class: "icon-btn tiny", title: if card.suspended { crate::util::t("web-study-reactiver") } else { crate::util::t("web-study-suspendre") }, "aria-label": if card.suspended { crate::util::t("web-study-reactiver-carte") } else { crate::util::t("web-study-suspendre-carte") },
                                onclick: { let id = card.id.clone(); let s = card.suspended; move |_| { cmd(C::StudySuspendCard { card: id.clone(), suspended: !s }); } }, Icon { name: "pause" } }
                            button { class: "icon-btn tiny", "aria-label": crate::util::t("web-study-supprimer-carte"), onclick: { let id = card.id.clone(); move |_| { cmd(C::StudyDeleteCard { card: id.clone() }); } }, Icon { name: "trash-2" } }
                        }
                    }
                }
                div { class: "study-add",
                    textarea { rows: "2", placeholder: crate::util::t("web-study-recto"), "aria-label": crate::util::t("web-study-recto-nouvelle-carte"), value: "{front}", oninput: move |e: FormEvent| front.set(e.value()) }
                    textarea { rows: "2", placeholder: crate::util::t("web-study-verso"), "aria-label": crate::util::t("web-study-verso-nouvelle-carte"), value: "{back}", oninput: move |e: FormEvent| back.set(e.value()) }
                    button { class: "btn small", disabled: front().trim().is_empty(), onclick: { let id = deck.clone(); move |_| {
                        cmd(C::StudyAddCard { deck: id.clone(), front: front().trim().to_string(), back: back().trim().to_string() });
                        front.set(String::new()); back.set(String::new());
                    } }, {crate::util::t("web-study-ajouter-carte")} }
                }
                div { class: "row",
                    button { class: "btn small", onclick: move |_| import(), Icon { name: "upload" } span { "Importer" } }
                    button { class: "btn small", onclick: { let id = deck.clone(); move |_| {
                        if let EditReply::File(f) = cmd(C::StudyExportCsv { deck: id.clone() }) { crate::util::download(&f.bytes, &f.file_name, &f.mime); }
                    } }, Icon { name: "download" } span { {crate::util::t("web-study-exporter-csv")} } }
                    div { class: "grow" }
                    button { class: "btn small danger", onclick: { let id = deck.clone(); move |_| { cmd(C::StudyDeleteDeck { deck: id.clone() }); set_deck(String::new()); } }, {crate::util::t("web-study-supprimer-paquet")} }
                }
            }
        }
    }
}
