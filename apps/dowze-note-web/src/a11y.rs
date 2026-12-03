//! Accessibilité (WCAG 2.2 AA) : annonces des lecteurs d'écran (régions `#sr-polite` et
//! `#sr-assertive` d'`index.html`), focus des fenêtres (piège, Échap, retour à l'élément
//! d'origine), statut de synchronisation et d'enregistrement annoncés, plan accessible de la
//! note (texte dans l'ordre de lecture, écriture reconnue, objets atteignables au clavier) et
//! fenêtre des raccourcis.

use std::cell::{Cell, RefCell};

use dioxus::prelude::*;
use nb_model::entities::EntityBody;
use nb_model::values::BlockKind;
use wasm_bindgen::JsCast;

use crate::core::{self, with};
use crate::ui::{use_rev, Icon};
use crate::util::{t, tf, tn, Arg};

thread_local! {
    /// Élément qui avait le focus à l'ouverture de la fenêtre ou du menu en cours.
    static OPENER: RefCell<Option<web_sys::HtmlElement>> = const { RefCell::new(None) };
    /// Clé de la couche ouverte au dernier rendu (fenêtre, menu, panneau modal).
    static LAYER: RefCell<String> = const { RefCell::new(String::new()) };
    static LAST_SYNC: RefCell<Option<String>> = const { RefCell::new(None) };
    static LAST_REC: Cell<u8> = const { Cell::new(0) };
    static HELP: Cell<bool> = const { Cell::new(false) };
    static BUILT: Cell<f64> = const { Cell::new(0.0) };
    static PENDING: Cell<bool> = const { Cell::new(false) };
    /// Plan de la note mis en cache : (note, longueur du journal, pages indexées, page courante).
    static OUTLINE: RefCell<Option<((u128, usize, usize, usize), Outline)>> = const { RefCell::new(None) };
}

// ------------------------------------------------------------------ annonces

/// Annonce polie (fin de la parole en cours).
pub fn announce(msg: &str) {
    say("sr-polite", msg);
}

/// Annonce immédiate (erreurs).
pub fn announce_now(msg: &str) {
    say("sr-assertive", msg);
}

fn say(id: &str, msg: &str) {
    let Some(el) = crate::util::document().get_element_by_id(id) else { return };
    el.set_text_content(Some(""));
    let msg = msg.to_string();
    // Vidée puis remplie : un même message répété est annoncé à nouveau.
    crate::util::set_timeout(60, move || el.set_text_content(Some(&msg)));
}

/// Statuts annoncés : synchronisation (libellé et erreur), enregistrement.
pub fn install() {
    crate::util::set_interval(1000, || {
        if let Some(r) = crate::engines::sync_record().filter(|r| r.enabled) {
            let label = match &r.last_error {
                Some(e) => tf("web-a11y-synchronisation-erreur", &[("error", e.clone())]),
                None => r.label.clone(),
            };
            let prev = LAST_SYNC.with(|l| l.replace(Some(label.clone())));
            if prev.is_some() && prev.as_deref() != Some(label.as_str()) {
                if r.last_error.is_some() {
                    announce_now(&label);
                } else {
                    announce(&tf("web-a11y-synchronisation", &[("status", label)]));
                }
            }
        }
        #[cfg(feature = "audio")]
        {
            let st = crate::audio::recording_state();
            let prev = LAST_REC.with(|l| l.replace(st));
            if prev != st {
                match st {
                    2 => announce(&t("web-a11y-enregistrement-demarre")),
                    3 => announce(&t("web-a11y-enregistrement-pause")),
                    0 if prev >= 2 => announce(&t("web-a11y-enregistrement-arrete")),
                    _ => {}
                }
            }
        }
    });
    let h = wasm_bindgen::closure::Closure::<dyn Fn()>::new(open_help);
    crate::util::expose("a11yHelp", h.as_ref());
    h.forget();
}

// ------------------------------------------------------------------ focus des couches

/// Appelé à chaque rendu de l'application avec la clé de la couche ouverte (vide si aucune) :
/// retient l'élément d'origine à l'ouverture, lui rend le focus à la fermeture.
pub fn track_layer(key: String) {
    let prev = LAYER.with(|l| l.replace(key.clone()));
    if prev == key {
        return;
    }
    if prev.is_empty() {
        let el = crate::util::document().active_element().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
        OPENER.with(|o| *o.borrow_mut() = el);
    } else if key.is_empty() {
        let el = OPENER.with(|o| o.borrow_mut().take());
        crate::util::set_timeout(30, move || {
            // Le focus est déjà placé ailleurs exprès (champ, canevas) : rien à faire.
            let active = crate::util::document().active_element();
            let lost = active.as_ref().is_none_or(|a| a.tag_name() == "BODY" || !a.is_connected());
            if !lost {
                return;
            }
            match el.filter(|e| e.is_connected()) {
                Some(e) => {
                    let _ = e.focus();
                }
                None => {
                    let ed = with(|c| c.screen == core::Screen::Editor);
                    crate::util::focus_later(if ed { "ink" } else { "lib-main" });
                }
            }
        });
    }
}

/// Tab / ⇧Tab restent dans l'élément `root` (fenêtre modale).
pub fn trap(e: &KeyboardEvent, root: &str) {
    if e.key() != Key::Tab {
        return;
    }
    let Some(root) = crate::util::document().get_element_by_id(root) else { return };
    let Ok(list) = root.query_selector_all("a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])") else { return };
    let n = list.length();
    if n == 0 {
        e.prevent_default();
        return;
    }
    let first = list.item(0);
    let last = list.item(n - 1);
    let active = crate::util::document().active_element();
    let inside = active.as_ref().is_some_and(|a| root.contains(Some(a)));
    let is = |x: &Option<web_sys::Node>| match (x, &active) {
        (Some(a), Some(b)) => a.is_same_node(Some(b)),
        _ => false,
    };
    let shift = e.modifiers().shift();
    let target = if !inside { first } else if shift && is(&first) { last } else if !shift && is(&last) { first } else { None };
    if let Some(t) = target.and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) {
        e.prevent_default();
        let _ = t.focus();
    }
}

// ------------------------------------------------------------------ raccourcis

pub fn open_help() {
    HELP.with(|h| h.set(true));
    core::refresh();
    crate::util::focus_first_in("help-dialog".into());
}

pub fn help_open() -> bool {
    HELP.with(|h| h.get())
}

pub fn close_help() {
    HELP.with(|h| h.set(false));
    core::refresh();
}

/// Fenêtre « Raccourcis clavier » (⇧? ou ⌘/).
#[component]
pub fn HelpHost() -> Element {
    let _ = use_rev();
    if !help_open() {
        return rsx! {};
    }
    let m = if crate::util::is_apple() { "⌘" } else { "Ctrl+" };
    let groups: Vec<(String, Vec<(String, String)>)> = vec![
        (t("web-a11y-raccourcis-general"), vec![
            (format!("{m}N"), t("web-a11y-raccourci-nouvelle-note")),
            (format!("{m}K"), t("web-a11y-raccourci-ouvrir-note")),
            (format!("{m}F"), t("web-a11y-raccourci-rechercher")),
            (format!("{m},"), t("web-a11y-raccourci-reglages")),
            (format!("? · {m}/"), t("web-a11y-raccourci-aide")),
            (t("web-a11y-touche-echap"), t("web-a11y-raccourci-echap")),
            ("Tab · ⇧Tab".into(), t("web-a11y-raccourci-tab")),
            ("← → ↑ ↓".into(), t("web-a11y-raccourci-fleches-barres")),
        ]),
        (t("web-a11y-raccourcis-editeur"), vec![
            (format!("{m}Z · {m}⇧Z"), t("web-a11y-raccourci-annuler")),
            (format!("{m}A"), t("web-a11y-raccourci-tout-selectionner")),
            (format!("{m}C · {m}X · {m}V"), t("web-a11y-raccourci-copier")),
            (format!("{m}D"), t("web-a11y-raccourci-dupliquer")),
            (format!("{m}G · {m}⇧G"), t("web-a11y-raccourci-grouper")),
            (format!("{m}1…9"), t("web-a11y-raccourci-outil-numero")),
            (format!("{m}+ · {m}- · {m}0"), t("web-a11y-raccourci-zoom")),
            (format!("{m}P · {m}⌥P"), t("web-a11y-raccourci-imprimer")),
            (t("web-a11y-touches-pages"), t("web-a11y-raccourci-pages")),
            ("← → ↑ ↓".into(), t("web-a11y-raccourci-defiler")),
            (t("web-a11y-touche-suppr"), t("web-a11y-raccourci-supprimer")),
            (t("web-a11y-touche-espace"), t("web-a11y-raccourci-espace")),
            ("P · H · E · T…".into(), t("web-a11y-raccourci-lettres")),
        ]),
        (t("web-a11y-raccourcis-audio"), vec![
            (format!("{m}R"), t("web-a11y-raccourci-enregistrer")),
            (t("web-a11y-touche-espace"), t("web-a11y-raccourci-lecture")),
            (format!("{m}⇧← · {m}⇧→"), t("web-a11y-raccourci-sauter")),
        ]),
    ];
    rsx! {
        div { class: "scrim", onclick: move |_| close_help() }
        div { id: "help-dialog", class: "modal wide", role: "dialog", "aria-modal": "true", "aria-labelledby": "help-title",
            onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Escape { e.stop_propagation(); close_help(); } else { trap(&e, "help-dialog"); } },
            div { class: "pm-head",
                h2 { id: "help-title", {t("web-a11y-raccourcis-clavier")} }
                div { class: "grow" }
                button { class: "icon-btn", "aria-label": t("web-billing-fermer"), onclick: move |_| close_help(), Icon { name: "x" } }
            }
            div { class: "help-grid",
                for (title, rows) in groups {
                    section { key: "{title}", "aria-label": "{title}",
                        h3 { "{title}" }
                        dl { class: "shortcuts",
                            for (k, d) in rows {
                                div { key: "{k}{d}", class: "shortcut", dt { kbd { "{k}" } } dd { "{d}" } }
                            }
                        }
                    }
                }
            }
            p { class: "dim small", {t("web-a11y-raccourcis-lettres-canevas")} }
        }
    }
}

// ------------------------------------------------------------------ plan de la note

#[derive(Clone, PartialEq)]
struct OutlineItem {
    id: nb_model::ids::EntityId,
    kind: &'static str,
    label: String,
}

#[derive(Clone, PartialEq)]
struct OutlinePage {
    index: usize,
    pdf: bool,
    bookmarked: bool,
    strokes: usize,
    handwriting: Option<String>,
    texts: Vec<String>,
    objects: Vec<OutlineItem>,
}

#[derive(Clone, PartialEq, Default)]
struct Outline {
    title: String,
    body: String,
    pages: Vec<OutlinePage>,
    current: usize,
}

fn build_outline() -> Option<Outline> {
    core::try_with(|c| {
        let s = c.session.as_ref()?;
        let ed = &s.ed;
        let st = ed.note.state();
        let indexed = nb_app::recognize::with_service(|r| r.stats().indexed).unwrap_or(0);
        let key = (ed.note_id.0, ed.note.log().len(), indexed, ed.current_page());
        // Même état, ou même note reconstruite il y a moins d'une seconde (écriture en cours :
        // le plan suit sans coûter une image) : plan en cache, mis à jour au prochain rendu.
        let now = crate::util::perf_now();
        let cached = OUTLINE.with(|o| o.borrow().as_ref().filter(|(k, _)| k.0 == key.0 && (*k == key || now - BUILT.with(|b| b.get()) < 1000.0)).map(|(_, o)| o.clone()));
        if let Some(o) = cached {
            if OUTLINE.with(|o| o.borrow().as_ref().is_some_and(|(k, _)| *k != key)) && !PENDING.with(|p| p.replace(true)) {
                crate::util::set_timeout(1100, || {
                    PENDING.with(|p| p.set(false));
                    core::refresh();
                });
            }
            return Some(o);
        }
        BUILT.with(|b| b.set(now));
        let mut pages: Vec<OutlinePage> = ed
            .pages
            .iter()
            .map(|p| OutlinePage {
                index: p.index,
                pdf: st.pages().find(|pp| pp.id == p.id).is_some_and(|pp| pp.props.background.value.pdf.is_some()),
                bookmarked: p.bookmarked,
                strokes: 0,
                handwriting: nb_app::recognize::with_service(|r| r.page_result(ed.note_id, p.id).map(|x| x.text())).flatten().filter(|t| !t.trim().is_empty()),
                texts: Vec::new(),
                objects: Vec::new(),
            })
            .collect();
        // Entités par page, dans l'ordre de lecture (haut en bas, puis gauche à droite).
        let mut ents: Vec<_> = st.live_entities().filter_map(|e| e.placement.as_ref().map(|pl| (pl.page.value, pl.origin.value.y, pl.origin.value.x, e))).collect();
        ents.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal).then(a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal)));
        for (page, _, _, e) in ents {
            let Some(i) = ed.pages.iter().position(|p| p.id == page) else { continue };
            let pg = &mut pages[i];
            match &e.body {
                EntityBody::Ink(_) => pg.strokes += 1,
                EntityBody::Shape(_) => pg.objects.push(OutlineItem { id: e.id, kind: "square", label: t("web-a11y-objet-forme") }),
                EntityBody::Block(b) => match b.state.kind.value {
                    BlockKind::Text => {
                        let txt = st.text(e.id).map(|t| t.plain_text()).unwrap_or_default();
                        let short: String = txt.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect();
                        if !txt.trim().is_empty() {
                            pg.texts.push(txt);
                        }
                        pg.objects.push(OutlineItem { id: e.id, kind: "type", label: tf("web-a11y-objet-texte", &[("text", short)]) });
                    }
                    BlockKind::Image => pg.objects.push(OutlineItem { id: e.id, kind: "image", label: t("web-a11y-objet-image") }),
                    BlockKind::Math => {
                        let l = b.state.math_latex.value.clone().unwrap_or_default();
                        pg.objects.push(OutlineItem { id: e.id, kind: "sigma", label: tf("web-a11y-objet-formule", &[("latex", l)]) });
                    }
                    BlockKind::Table => pg.objects.push(OutlineItem { id: e.id, kind: "table", label: t("web-a11y-objet-tableau") }),
                },
                EntityBody::Recording(_) => pg.objects.push(OutlineItem { id: e.id, kind: "mic", label: t("web-a11y-objet-enregistrement") }),
                _ => {}
            }
        }
        let o = Outline {
            title: ed.title(),
            body: st.text(nb_model::op::BODY_TEXT).map(|t| t.plain_text()).unwrap_or_default(),
            pages,
            current: ed.current_page(),
        };
        OUTLINE.with(|x| *x.borrow_mut() = Some((key, o.clone())));
        Some(o)
    })
    .flatten()
}

/// Résumé lu avec le canevas (`aria-describedby`).
pub fn note_summary() -> String {
    let Some(o) = build_outline() else { return String::new() };
    let strokes: usize = o.pages.iter().map(|p| p.strokes).sum();
    let objects: usize = o.pages.iter().map(|p| p.objects.len()).sum();
    tn("web-a11y-resume-note", &[("title", Arg::from(if o.title.is_empty() { t("web-a11y-sans-titre") } else { o.title.clone() })), ("pages", Arg::from(o.pages.len())), ("page", Arg::from(o.current + 1)), ("strokes", Arg::from(strokes)), ("objects", Arg::from(objects))])
}

/// Sélectionne un objet de la note (depuis le plan accessible) et montre sa page.
fn select_object(page: usize, id: nb_model::ids::EntityId) {
    with(|c| {
        if let Some(s) = c.session.as_mut() {
            s.ed.selection = vec![id];
            s.ed.apply(nb_app::commands::EditCommand::GoToPage { index: page as u32 }, crate::util::perf_now());
        }
        c.selection_bar = true;
    });
    crate::canvas::request_redraw();
    core::refresh();
    announce(&t("web-a11y-objet-selectionne"));
}

/// Édition au clavier d'un bloc de texte (sans pointeur).
fn edit_block(page: usize, id: nb_model::ids::EntityId) {
    with(|c| {
        if let Some(s) = c.session.as_mut() {
            s.ed.apply(nb_app::commands::EditCommand::GoToPage { index: page as u32 }, crate::util::perf_now());
            s.ed.text_begin(nb_app::text_edit::FieldTarget::Block(id));
        }
    });
    crate::text::focus();
}

/// Nouveau bloc de texte en haut de la page, édité aussitôt (alternative au pointeur).
fn add_text_block(page: usize) {
    let id = with(|c| {
        let s = c.session.as_mut()?;
        if s.read_only {
            return None;
        }
        let p = s.ed.pages.get(page)?.clone();
        let margin = 48.0f32.min(p.rect.width() * 0.08);
        let width = (p.rect.width() - 2.0 * margin).max(120.0);
        let props = nb_model::entities::BlockProps { kind: BlockKind::Text, size: nb_model::values::Size::new(width, 120.0), ..Default::default() };
        let id = s.ed.note.create_block(p.id, nb_model::values::Point::new(margin, margin), props, None);
        s.ed.apply(nb_app::commands::EditCommand::GoToPage { index: page as u32 }, crate::util::perf_now());
        Some(id)
    });
    if let Some(id) = id {
        core::after_edit();
        edit_block(page, id);
        announce(&t("web-a11y-bloc-texte-ajoute"));
    }
}

/// Plan accessible de la note : invisible jusqu'à ce qu'un de ses éléments ait le focus (il
/// s'affiche alors en panneau), lu par les lecteurs d'écran après le canevas.
#[component]
pub fn NoteOutline() -> Element {
    let _ = use_rev();
    let Some(o) = build_outline() else { return rsx! {} };
    let ro = with(|c| c.read_only() || c.session.as_ref().is_some_and(|s| s.read_only));
    rsx! {
        section { id: "note-outline", class: "note-outline", "aria-labelledby": "note-outline-title",
            h2 { id: "note-outline-title", {t("web-a11y-plan-note")} }
            p { id: "note-summary", class: "dim small", {note_summary()} }
            if !o.body.trim().is_empty() {
                section { "aria-label": t("web-a11y-texte-note"),
                    h3 { {t("web-a11y-texte-note")} }
                    for (i, para) in o.body.split('\n').filter(|p| !p.trim().is_empty()).enumerate() { p { key: "{i}", "{para}" } }
                }
            }
            for pg in o.pages.iter().cloned() {
                section { key: "{pg.index}", class: "outline-page", "aria-labelledby": "outline-p{pg.index}",
                    h3 { id: "outline-p{pg.index}",
                        {tf("web-a11y-page", &[("n", (pg.index + 1).to_string())])}
                        if pg.index == o.current { span { class: "dim", {t("web-a11y-page-courante")} } }
                        if pg.pdf { span { class: "dim", {t("web-a11y-page-pdf")} } }
                        if pg.bookmarked { span { class: "dim", {t("web-a11y-page-signet")} } }
                    }
                    div { class: "row gap",
                        button { class: "btn tiny", onclick: move |_| { crate::ui::editor::cmd(nb_app::commands::EditCommand::GoToPage { index: pg.index as u32 }); crate::util::focus_later("ink"); }, {t("web-a11y-aller-page")} }
                        if !ro { button { class: "btn tiny", onclick: move |_| add_text_block(pg.index), {t("web-a11y-ajouter-bloc-texte")} } }
                    }
                    for (i, txt) in pg.texts.iter().enumerate() { p { key: "t{i}", class: "outline-text", "{txt}" } }
                    if pg.strokes > 0 {
                        p { class: "outline-ink",
                            {tn("web-a11y-traits", &[("n", Arg::from(pg.strokes))])}
                            match pg.handwriting.clone() {
                                Some(h) => rsx! { " " {t("web-a11y-ecriture-reconnue")} " " q { "{h}" } },
                                None => rsx! { " " {t("web-a11y-ecriture-non-reconnue")} },
                            }
                        }
                    }
                    if !pg.objects.is_empty() {
                        ul { class: "outline-objects", "aria-label": t("web-a11y-objets-page"),
                            for it in pg.objects.iter().cloned() {
                                li { key: "{it.id:?}", class: "row",
                                    button { class: "menu-item grow", onclick: move |_| select_object(pg.index, it.id), Icon { name: it.kind } span { "{it.label}" } }
                                    if it.kind == "type" && !ro {
                                        button { class: "btn tiny", "aria-label": tf("web-a11y-modifier-bloc", &[("text", it.label.clone())]), onclick: move |_| edit_block(pg.index, it.id), {t("web-a11y-modifier")} }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
