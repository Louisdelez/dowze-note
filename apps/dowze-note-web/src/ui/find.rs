//! Recherche et remplacement dans la note (⌘F, `EditCommand::Find*`), popover de lien (⌘K,
//! `TextSetLink`). Les occurrences sont surlignées par le canevas (couche en direct de nb-app).

use dioxus::prelude::*;
use nb_app::commands::{EditCommand, EditReply};

use super::{use_rev, Icon};
use crate::core::{self, with, FindUi};

/// Ouvre la barre (requête : sélection du texte édité, sinon la précédente).
pub fn open() {
    let sel = with(|c| c.session.as_ref().and_then(|s| s.ed.text_session.as_ref().map(|t| t.editor.selected_text()))).filter(|s| !s.is_empty() && !s.contains('\n'));
    with(|c| {
        let mut f = c.find.clone().unwrap_or_default();
        if let Some(q) = sel {
            f.query = q;
        }
        c.find = Some(f);
    });
    run();
    core::refresh();
    crate::util::focus_later("find-input");
}

fn cmd(c: EditCommand) -> Option<nb_app::commands::TextRecord> {
    let r = with(|core| {
        let s = core.session.as_mut()?;
        s.ed.text_service.get_or_insert_with(crate::text::service);
        let r = s.ed.apply_with(c, crate::util::perf_now(), &core.lib.store);
        s.ed.flush(&core.lib.store);
        Some(r)
    });
    crate::canvas::request_redraw();
    match r {
        Some(EditReply::Text(t)) => Some(t),
        _ => None,
    }
}

fn status(t: &nb_app::commands::TextRecord) {
    with(|c| {
        if let Some(f) = c.find.as_mut() {
            f.count = t.find_count;
            f.current = t.find_current;
        }
    });
}

/// Relance la recherche (requête ou options changées).
pub fn run() {
    let Some(f) = with(|c| c.find.clone()) else { return };
    if let Some(t) = cmd(EditCommand::Find { query: f.query.clone(), case_sensitive: f.case, whole_word: f.word }) {
        status(&t);
    }
    core::refresh();
}

fn step(dir: i32) {
    if let Some(t) = cmd(EditCommand::FindStep { dir }) {
        status(&t);
    }
    core::refresh();
}

pub fn close() {
    cmd(EditCommand::FindClose);
    with(|c| c.find = None);
    core::refresh();
    if crate::text::is_editing() {
        crate::text::focus();
    } else {
        crate::util::focus_later("ink");
    }
}

fn replace(all: bool) {
    let rep = with(|c| c.find.as_ref().map(|f| f.replacement.clone())).unwrap_or_default();
    if all {
        let before = with(|c| c.session.as_ref().map(|s| s.ed.find_status().0)).unwrap_or(0);
        cmd(EditCommand::ReplaceAll { replacement: rep });
        let after = with(|c| c.session.as_ref().map(|s| s.ed.find_status().0)).unwrap_or(0);
        step(0);
        core::after_edit();
        core::toast(format!("{} remplacement(s)", before.saturating_sub(after)));
    } else {
        if let Some(t) = cmd(EditCommand::ReplaceCurrent { replacement: rep }) {
            status(&t);
        }
        core::after_edit();
    }
}

#[component]
pub fn FindBar() -> Element {
    let _ = use_rev();
    let Some(f) = with(|c| c.find.clone()) else { return rsx! {} };
    let label = match (f.count, f.current) {
        _ if f.query.is_empty() => String::new(),
        (0, _) => {crate::util::t("web-find-aucun-resultat")}.to_string(),
        (n, Some(c)) => format!("{} sur {n}", c + 1),
        (n, None) => {crate::util::tn("web-find-resultat", &[("n", crate::util::Arg::from(n))])},
    };
    let set = |g: fn(&mut FindUi, String), v: String| {
        with(|c| {
            if let Some(f) = c.find.as_mut() {
                g(f, v);
            }
        });
    };
    rsx! {
        div { class: "find-bar", role: "search", "aria-label": crate::util::t("web-editor-rechercher-note"),
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Escape { e.stop_propagation(); close(); }
            },
            div { class: "find-row",
                Icon { name: "search" }
                input { id: "find-input", class: "find-input", r#type: "search", placeholder: crate::util::t("web-editor-rechercher-note"), "aria-label": crate::util::t("web-editor-rechercher-note"), value: "{f.query}",
                    oninput: move |e: FormEvent| { set(|f, v| f.query = v, e.value()); run(); },
                    onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Enter { step(if e.modifiers().shift() { -1 } else { 1 }); } },
                }
                span { class: "find-status small dim", role: "status", "aria-live": "polite", "{label}" }
                button { class: "icon-btn small", title: crate::util::t("web-find-precedent"), "aria-label": crate::util::t("web-find-occurrence-precedente"), disabled: f.count == 0, onclick: move |_| step(-1), Icon { name: "arrow-up" } }
                button { class: "icon-btn small", title: crate::util::t("web-find-suivant"), "aria-label": crate::util::t("web-find-occurrence-suivante"), disabled: f.count == 0, onclick: move |_| step(1), Icon { name: "arrow-down" } }
                button { class: "chip", "aria-pressed": "{f.case}", title: crate::util::t("web-find-respecter-casse"), onclick: move |_| { with(|c| if let Some(f) = c.find.as_mut() { f.case = !f.case; }); run(); }, {crate::util::t("web-find-aa")} }
                button { class: "chip", "aria-pressed": "{f.word}", title: crate::util::t("web-find-mot-entier"), onclick: move |_| { with(|c| if let Some(f) = c.find.as_mut() { f.word = !f.word; }); run(); }, {crate::util::t("web-find-mot")} }
                button { class: "icon-btn small", "aria-label": if f.replace_open { crate::util::t("web-find-masquer-remplacement") } else { crate::util::t("web-find-remplacer") }, "aria-expanded": "{f.replace_open}", title: crate::util::t("web-find-remplacer-2"),
                    onclick: move |_| { with(|c| if let Some(f) = c.find.as_mut() { f.replace_open = !f.replace_open; }); core::refresh(); }, Icon { name: "replace" } }
                button { class: "icon-btn small", "aria-label": crate::util::t("web-find-fermer-recherche"), onclick: move |_| close(), Icon { name: "x" } }
            }
            if f.replace_open {
                div { class: "find-row",
                    Icon { name: "replace" }
                    input { class: "find-input", r#type: "text", placeholder: crate::util::t("web-find-remplacer-3"), "aria-label": crate::util::t("web-find-remplacer-3"), value: "{f.replacement}",
                        oninput: move |e: FormEvent| set(|f, v| f.replacement = v, e.value()),
                        onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Enter { replace(false); } },
                    }
                    button { class: "btn small", disabled: f.count == 0, onclick: move |_| replace(false), {crate::util::t("web-find-remplacer-2")} }
                    button { class: "btn small", disabled: f.count == 0, onclick: move |_| replace(true), {crate::util::t("web-find-tout-remplacer")} }
                }
            }
        }
    }
}

/// Popover de lien (URL et texte affiché).
#[component]
pub fn LinkPopover() -> Element {
    let _ = use_rev();
    let Some(l) = with(|c| c.link_edit.clone()) else { return rsx! {} };
    let mut url = use_signal(|| l.url.clone());
    let mut text = use_signal(|| l.text.clone());
    let close = move || {
        with(|c| c.link_edit = None);
        core::refresh();
        crate::text::focus();
    };
    let apply = move || {
        let u = url().trim().to_string();
        if !u.is_empty() {
            let t = Some(text()).filter(|t| !t.is_empty());
            crate::text::apply(EditCommand::TextSetLink { url: u, text: t });
        }
        close();
    };
    rsx! {
        div { class: "link-pop", role: "dialog", "aria-label": crate::util::t("web-find-lien"),
            onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Escape { e.stop_propagation(); close(); } if e.key() == Key::Enter { apply(); } },
            label { class: "small dim", r#for: "link-url", {crate::util::t("web-find-adresse")} }
            input { id: "link-url", r#type: "url", placeholder: "https://", value: "{url}", oninput: move |e: FormEvent| url.set(e.value()) }
            label { class: "small dim", r#for: "link-text", {crate::util::t("web-find-texte")} }
            input { id: "link-text", r#type: "text", value: "{text}", oninput: move |e: FormEvent| text.set(e.value()) }
            div { class: "row",
                if !l.url.is_empty() {
                    button { class: "btn small danger", onclick: move |_| { crate::text::apply(EditCommand::TextRemoveLink); close(); }, {crate::util::t("web-find-retirer-lien")} }
                }
                div { class: "grow" }
                button { class: "btn small", onclick: move |_| close(), {crate::util::t("web-calendar-annuler")} }
                button { class: "btn small primary", onclick: move |_| apply(), {crate::util::t("web-find-appliquer")} }
            }
        }
    }
}

/// Barre de mise en forme pendant l'édition du texte (session de nb-app).
#[component]
pub fn TextBar() -> Element {
    let _ = use_rev();
    let Some((u, px)) = with(|c| c.session.as_ref().and_then(|s| s.ed.text_ui().map(|u| (u, s.pane_x)))) else { return rsx! {} };
    use nb_app::text::TextFormat as F;
    let fmt = |f: F| {
        with(|c| {
            if let Some(s) = c.session.as_mut() {
                s.ed.text_format_session(f);
                s.ed.flush(&c.lib.store);
            }
        });
        crate::canvas::request_redraw();
        crate::text::focus();
    };
    let tbl = |op: u8| {
        crate::text::apply(EditCommand::TableOp { op });
        crate::text::focus();
    };
    let pressed = |b: bool| if b { "true" } else { "false" };
    // La barre reste dans le canevas (≈ 800 px de large, défilement horizontal au-delà).
    let cw = crate::canvas::pane_geometry(false).map(|g| g.2).unwrap_or(1200.0);
    let x = (px + u.frame.x).min(cw - 800.0).max(8.0);
    let y = (u.frame.y - 52.0).max(60.0);
    let colors: [u32; 6] = [0x171a20, 0xd1453b, 0x1d8582, 0x2f6fd6, 0xc28a1b, 0x8a4fd1];
    let menu = u.slash.clone().map(|m| (m, true)).or(u.emoji.clone().map(|m| (m, false)));
    rsx! {
        div { id: "text-bar", class: "text-bar floating", role: "toolbar", "aria-label": crate::util::t("web-find-mise-forme-texte"), style: "left:{x}px;top:{y}px",
            onmousedown: move |e: MouseEvent| e.prevent_default(),
            onkeydown: move |e: KeyboardEvent| super::roving_keys(&e, "text-bar", false),
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-find-gras-b"), "aria-label": crate::util::t("web-find-gras"), "aria-pressed": pressed(u.bold), onclick: move |_| fmt(F::Bold), Icon { name: "bold" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-find-italique-i"), "aria-label": crate::util::t("web-find-italique"), "aria-pressed": pressed(u.italic), onclick: move |_| fmt(F::Italic), Icon { name: "italic" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-find-souligne-u"), "aria-label": crate::util::t("web-find-souligne"), "aria-pressed": pressed(u.underline), onclick: move |_| fmt(F::Underline), Icon { name: "underline" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-find-barre"), "aria-label": crate::util::t("web-find-barre"), "aria-pressed": pressed(u.strikethrough), onclick: move |_| fmt(F::Strikethrough), Icon { name: "strikethrough" } }
            span { class: "sep" }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-find-liste-puces"), "aria-label": crate::util::t("web-find-liste-puces"), onclick: move |_| fmt(F::BulletList), Icon { name: "list" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-find-liste-numerotee"), "aria-label": crate::util::t("web-find-liste-numerotee"), onclick: move |_| fmt(F::NumberedList), Icon { name: "list-ordered" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-find-cases-cocher"), "aria-label": crate::util::t("web-find-cases-cocher"), onclick: move |_| fmt(F::Checklist), Icon { name: "list-checks" } }
            span { class: "sep" }
            for s in [12.0f32, 16.0, 24.0] {
                button { key: "{s}", class: "chip", "data-rove": "1", title: crate::util::tf("web-find-taille-pt", &[("s", s.to_string())]), onclick: move |_| fmt(F::Size(s)), "{s:.0}" }
            }
            span { class: "swatches", role: "group", "aria-label": crate::util::t("web-find-couleur-texte"),
                for c in colors {
                    button { key: "{c}", class: "swatch small", "data-rove": "1", style: "background:#{c:06x}", "aria-label": "Couleur #{c:06x}",
                        onclick: move |_| fmt(F::Color(nb_app::types::Color::from_u24(c))) }
                }
            }
            span { class: "sep" }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-find-lien-k"), "aria-label": crate::util::t("web-find-lien"), "aria-pressed": pressed(u.link.is_some()),
                onclick: move |_| { crate::text::apply(EditCommand::TextLinkRequest); }, Icon { name: "link" } }
            button { class: "icon-btn", "data-rove": "1", title: crate::util::t("web-find-rechercher-f"), "aria-label": crate::util::t("web-editor-rechercher-note"), onclick: move |_| open(), Icon { name: "search" } }
            if u.cell {
                span { class: "sep" }
                button { class: "btn small", "data-rove": "1", title: crate::util::t("web-find-ligne-dessous"), onclick: move |_| tbl(0), "+ Ligne" }
                button { class: "btn small", "data-rove": "1", title: crate::util::t("web-find-colonne-droite"), onclick: move |_| tbl(2), "+ Colonne" }
                button { class: "btn small", "data-rove": "1", title: crate::util::t("web-find-supprimer-ligne"), onclick: move |_| tbl(4), "− Ligne" }
                button { class: "btn small", "data-rove": "1", title: crate::util::t("web-find-supprimer-colonne"), onclick: move |_| tbl(5), "− Colonne" }
                button { class: "btn small", "data-rove": "1", title: crate::util::t("web-find-tete"), onclick: move |_| tbl(6), {crate::util::t("web-find-tete")} }
            }
            span { class: "sep" }
            button { class: "btn small", "data-rove": "1", onclick: move |_| crate::text::end_editing(), {crate::util::t("web-calendar-termine")} }
        }
        if let Some(((items, active), slash)) = menu {
            div { class: "slash-menu", role: "listbox", "aria-label": if slash { crate::util::t("web-find-commandes") } else { crate::util::t("web-find-emojis") },
                style: "left:{px + u.caret.x}px;top:{u.caret.y + u.caret.h + 4.0}px",
                onmousedown: move |e: MouseEvent| e.prevent_default(),
                for (i, it) in items.into_iter().enumerate() {
                    button { key: "{i}", class: "menu-item", role: "option", "aria-selected": "{i == active}",
                        onclick: move |_| fmt(F::Slash(i)),
                        "{it}"
                    }
                }
            }
        }
    }
}
