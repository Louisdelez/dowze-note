//! Phase 2 de l'éditeur, comme la coquille de bureau (`phase2.rs`) : sélecteur de notes (⌘K)
//! pour les onglets et la vue partagée, modèles de page, autocollants, image → encre, menu
//! Insérer.

use dioxus::prelude::*;
use nb_app::commands::EditCommand;
use nb_app::types::Layout;
use nb_app::ui_state::{Modal, Popover};

use super::{use_rev, Icon};
use crate::core::{self, with};

/// Couleur d'accent des modèles (sarcelle de Dowze Note).
const ACCENT: nb_app::types::Color = nb_app::types::Color(0x1d8582ff);

// ---------------------------------------------------------------------- sélecteur de notes

/// Ouvre le sélecteur (⌘K) ; `right` : la note choisie s'ouvre dans le panneau de droite.
pub fn open_switcher(right: bool) {
    with(|c| {
        c.switcher_query.clear();
        c.switcher_right = right;
        c.ui.open_modal(Modal::NoteSwitcher);
    });
    core::refresh();
    crate::util::focus_later("switcher-input");
}

fn pick(id: &str, right: bool) {
    with(|c| c.ui.close_modal());
    if right {
        core::open_in_split(id);
    } else {
        core::open_note(id);
    }
    crate::util::focus_later("ink");
}

#[component]
pub fn Switcher() -> Element {
    let _ = use_rev();
    let (q, right) = with(|c| (c.switcher_query.clone(), c.switcher_right));
    let (items, open): (Vec<nb_app::tabs::SwitcherEntry>, Vec<String>) = with(|c| (nb_app::tabs::switcher_entries(&c.lib, &q), c.tabs.ids.clone()));
    let mut active = use_signal(|| 0usize);
    let n = items.len();
    let first = items.first().map(|e| e.id.clone());
    let ids: Vec<String> = items.iter().map(|e| e.id.clone()).collect();
    rsx! {
        h2 { id: "modal-title", if right { {crate::util::t("web-extras-ouvrir-droite-vue-partagee")} } else { {crate::util::t("web-editor-ouvrir-note")} } }
        input { id: "switcher-input", class: "switcher-input", r#type: "search", placeholder: crate::util::t("web-extras-titre-ou-contenu"), "aria-label": crate::util::t("web-extras-rechercher-note"), value: "{q}",
            role: "combobox", "aria-expanded": "true", "aria-controls": "switcher-list", "aria-autocomplete": "list", "aria-activedescendant": if n > 0 { format!("switcher-opt-{}", active()) } else { String::new() },
            oninput: move |e: FormEvent| { with(|c| c.switcher_query = e.value()); active.set(0); core::refresh(); },
            onkeydown: move |e: KeyboardEvent| {
                match e.key() {
                    Key::ArrowDown => { e.prevent_default(); active.set((active() + 1).min(n.saturating_sub(1))); }
                    Key::ArrowUp => { e.prevent_default(); active.set(active().saturating_sub(1)); }
                    Key::Enter => {
                        let id = ids.get(active()).cloned().or(first.clone());
                        if let Some(id) = id { pick(&id, right || e.modifiers().alt()); }
                    }
                    _ => {}
                }
            },
        }
        p { class: "small dim", {crate::util::t("web-extras-ouvrir-ouvrir-droite-vue")} }
        ul { id: "switcher-list", class: "switcher-list", role: "listbox", "aria-label": crate::util::t("web-extras-notes"),
            for (i, e) in items.into_iter().enumerate() {
                li { key: "{e.id}", id: "switcher-opt-{i}", role: "option", "aria-selected": "{i == active()}", class: "switcher-item",
                    onclick: { let id = e.id.clone(); move |_| pick(&id, right) },
                    div { class: "grow",
                        div { class: "switcher-title", "{e.title}" }
                        div { class: "small dim", "{e.subtitle}" }
                    }
                    if open.contains(&e.id) { span { class: "badge", {crate::util::t("web-extras-ouverte")} } }
                    // Pas un bouton dans l'option (élément interactif imbriqué) : au clavier, ⌥Entrée.
                    span { class: "icon-btn tiny", title: crate::util::t("web-extras-ouvrir-droite"), "aria-hidden": "true",
                        onclick: { let id = e.id.clone(); move |ev: MouseEvent| { ev.stop_propagation(); pick(&id, true); } },
                        Icon { name: "columns-2" } }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------- modèles de page

/// Catalogue des modèles : nouvelle note (bibliothèque) ou nouvelle page de la note ouverte.
pub fn open_templates(new_note: bool) {
    with(|c| {
        c.ui.close_popovers();
        c.ui.open_modal(Modal::Templates { new_note });
    });
    core::refresh();
    schedule_previews();
}

/// Aperçus rendus dans le Web Worker PDF, un à la fois (l'interface reste fluide).
fn schedule_previews() {
    thread_local! { static RUNNING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
    if RUNNING.with(|r| r.replace(true)) {
        return;
    }
    wasm_bindgen_futures::spawn_local(async {
        loop {
            let next = with(|c| {
                if !matches!(c.ui.modal, Some(Modal::Templates { .. })) {
                    return None;
                }
                let landscape = c.template_landscape;
                let size = c.lib.prefs.default_page_size;
                let t = nb_app::templates::catalog().into_iter().find(|t| !c.template_thumbs.contains_key(&(t.id.to_string(), landscape)))?;
                Some((t.id.to_string(), nb_app::templates::TemplateChoice { id: t.id.into(), size, landscape, accent: ACCENT }))
            });
            let Some((id, choice)) = next else { break };
            let url = crate::pdfimport::template_preview_png(&choice, 240).await.and_then(|png| crate::util::object_url(&png, "image/png")).unwrap_or_default();
            with(|c| c.template_thumbs.insert((id, choice.landscape), url));
            core::refresh();
        }
        RUNNING.with(|r| r.set(false));
    });
}

fn template_pick(id: &str, new_note: bool) {
    let in_whiteboard = with(|c| c.session.as_ref().is_some_and(|s| s.ed.layout == Layout::Whiteboard));
    with(|c| c.ui.close_modal());
    if !new_note && in_whiteboard {
        core::toast(crate::util::t("web-extras-modeles-page-appliquent-notes"));
        return;
    }
    if new_note {
        core::new_note(false);
    }
    let choice = with(|c| nb_app::templates::TemplateChoice { id: id.into(), size: c.lib.prefs.default_page_size, landscape: c.template_landscape, accent: ACCENT });
    let id = id.to_string();
    wasm_bindgen_futures::spawn_local(async move {
        match crate::pdfimport::apply_template(&choice, if new_note { Some(0) } else { None }).await {
            Ok(page) => {
                with(|c| {
                    if let Some(s) = c.session.as_mut() {
                        s.ed.go_to_page(page, crate::util::perf_now());
                    }
                });
                let name = nb_app::templates::catalog().into_iter().find(|t| t.id == id).map(|t| t.name.to_string()).unwrap_or_else(|| crate::util::t("web-extras-modele"));
                core::after_edit();
                crate::canvas::attach_note();
                core::toast(crate::util::tf("web-extras-modele-applique", &[("name", name.to_string())]));
            }
            Err(e) => core::error(&{crate::util::t("web-extras-modele-impossible")}, e),
        }
    });
}

#[component]
pub fn Templates(new_note: bool) -> Element {
    let _ = use_rev();
    let (landscape, thumbs) = with(|c| (c.template_landscape, c.template_thumbs.clone()));
    let cat = nb_app::templates::catalog();
    let mut cats: Vec<&'static str> = Vec::new();
    for t in &cat {
        if !cats.contains(&t.category) {
            cats.push(t.category);
        }
    }
    rsx! {
        h2 { id: "modal-title", if new_note { {crate::util::t("web-extras-nouvelle-note-partir-modele")} } else { {crate::util::t("web-extras-inserer-page-modele")} } }
        div { class: "row",
            span { class: "small dim", {crate::util::t("web-extras-orientation")} }
            button { class: "chip", "aria-pressed": "{!landscape}", onclick: move |_| { with(|c| c.template_landscape = false); core::refresh(); schedule_previews(); }, {crate::util::t("web-extras-portrait")} }
            button { class: "chip", "aria-pressed": "{landscape}", onclick: move |_| { with(|c| c.template_landscape = true); core::refresh(); schedule_previews(); }, {crate::util::t("web-extras-paysage")} }
        }
        for cat_name in cats {
            h3 { key: "{cat_name}", class: "tpl-cat", "{cat_name}" }
            ul { class: "tpl-grid", role: "list",
                for t in cat.iter().filter(|t| t.category == cat_name) {
                    li { key: "{t.id}", class: "tpl-cell",
                    button { class: "tpl-item", "aria-label": crate::util::tf("web-extras-modele-2", &[("name", t.name.to_string())]),
                        onclick: { let id = t.id.to_string(); move |_| template_pick(&id, new_note) },
                        match thumbs.get(&(t.id.to_string(), landscape)).filter(|u| !u.is_empty()) {
                            Some(u) => rsx! { img { class: "tpl-img", src: "{u}", alt: "" } },
                            None => rsx! { div { class: "tpl-img placeholder", "aria-hidden": "true" } },
                        }
                        span { "{t.name}" }
                    }
                    }
                }
            }
        }
        div { class: "modal-actions", button { class: "btn", onclick: move |_| super::dialogs::close(), {crate::util::t("web-calendar-annuler")} } }
    }
}

// ---------------------------------------------------------------------- menu Insérer

pub fn open_insert_menu() {
    with(|c| {
        c.stickers = nb_app::stickers::StickerBook::load(&c.lib.store);
        c.ui.toggle_popover(Popover::Stickers);
    });
    core::refresh();
    crate::util::focus_first_in("ed-popover".into());
}

fn close_pop() {
    with(|c| c.ui.close_popovers());
    core::refresh();
}

/// Insérer : PDF ou image, image convertie en encre, tableau, modèle, autocollants.
#[component]
pub fn InsertMenu() -> Element {
    let stickers: Vec<(String, String, Option<String>)> = with(|c| {
        c.stickers.list().iter().map(|s| (s.id.clone(), s.name.clone(), s.thumb_png.as_deref().and_then(|p| crate::util::object_url(p, "image/png")))).collect()
    });
    rsx! {
        div { class: "backdrop", onclick: move |_| close_pop() }
        div { id: "ed-popover", class: "menu anchored", role: "menu", "aria-label": crate::util::t("web-editor-inserer"),
            onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Escape { close_pop(); crate::util::focus_later("ink"); } else { super::roving_keys(&e, "ed-popover", true); } },
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::pick_files(crate::io::Target::Note); }, Icon { name: "image" } span { class: "grow", {crate::util::t("web-extras-pdf-ou-image")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); image_file_to_ink(); }, Icon { name: "pen-tool" } span { class: "grow", {crate::util::t("web-extras-image-convertie-encre")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); insert_table(); }, Icon { name: "table" } span { class: "grow", {crate::util::t("web-extras-tableau-3-3")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::recognize::open_graph_editor(); }, Icon { name: "chart-line" } span { class: "grow", {crate::util::t("web-extras-graphique")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); open_templates(false); }, Icon { name: "layout-template" } span { class: "grow", {crate::util::t("web-extras-page-modele")} } }
            div { class: "menu-sep", role: "separator" }
            div { class: "menu-title", {crate::util::t("web-extras-autocollants")} }
            if stickers.is_empty() {
                p { class: "small dim pad", {crate::util::t("web-extras-selectionnez-traits-lasso-puis")} }
            }
            div { class: "sticker-grid",
                for (id, name, thumb) in stickers {
                    button { key: "{id}", class: "sticker", role: "menuitem", "data-rove": "1", title: "{name}", "aria-label": crate::util::tf("web-extras-inserer-autocollant", &[("name", name.to_string())]),
                        onclick: { let id = id.clone(); move |_| insert_sticker(&id) },
                        if let Some(u) = thumb { img { src: "{u}", alt: "" } } else { span { class: "small", "{name}" } }
                    }
                }
            }
        }
    }
}

fn insert_table() {
    with(|c| {
        if let Some(s) = c.session.as_mut() {
            s.ed.toolbox.activate_kind(nb_app::toolbox::ToolKind::Text);
            s.ed.tool_changed();
        }
    });
    crate::text::apply(EditCommand::InsertTable { rows: 3, cols: 3, at: None });
    crate::text::focus();
}

fn insert_sticker(id: &str) {
    let n = with(|c| {
        c.ui.close_popovers();
        let book = std::mem::take(&mut c.stickers);
        let n = c.session.as_mut().map(|s| book.insert(&mut s.ed, id, None).len()).unwrap_or(0);
        c.stickers = book;
        n
    });
    core::after_edit();
    if n == 0 {
        core::toast(crate::util::t("web-extras-autocollant-introuvable"));
    }
}

/// Enregistre la sélection comme autocollant (vignette rendue hors écran, en arrière-plan).
pub fn save_sticker() {
    let saved = with(|c| {
        c.stickers = nb_app::stickers::StickerBook::load(&c.lib.store);
        let name = {crate::util::tf("web-extras-autocollant", &[("v0", format!("{}", c.stickers.list().len() + 1))])};
        let s = c.session.as_ref()?;
        let st = c.stickers.save_selection(&s.ed, &name)?;
        let _ = c.stickers.save(&c.lib.store);
        Some((st.id, name, s.ed.selection_bounds()))
    });
    match saved {
        Some((id, name, bounds)) => {
            if let Some(b) = bounds {
                crate::canvas::sticker_thumbnail(id, b.inflate(6.0));
            }
            core::toast(crate::util::tf("web-extras-enregistre-inserer-autocollants", &[("name", name.to_string())]));
        }
        None => core::toast(crate::util::t("web-extras-selectionnez-abord-traits-ou")),
    }
}

// ---------------------------------------------------------------------- image → encre

/// Rectangle (pt) d'une image `size` posée au centre de la vue, `max` pt de côté au plus.
fn centred_target(ed: &nb_app::EditorController, size: (u32, u32), max: f32) -> nb_ink::Rect {
    let v = ed.viewport.visible();
    let (cx, cy) = ((v.min.x + v.max.x) * 0.5, (v.min.y + v.max.y) * 0.5);
    let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
    let s = (max / w).min(max / h);
    nb_ink::Rect::new(cx - w * s * 0.5, cy - h * s * 0.5, cx + w * s * 0.5, cy + h * s * 0.5)
}

/// Vectorise une image et pose les traits (au centre de la vue, ou dans `target`).
pub fn image_bytes_to_ink(bytes: &[u8], target: Option<nb_ink::Rect>) -> usize {
    let Some((strokes, size)) = nb_app::vectorize::vectorize_image_bytes(bytes, &nb_app::vectorize::VectorizeOptions::default()) else {
        core::error(&{crate::util::t("web-extras-image-encre")}, crate::util::t("web-extras-image-illisible-ou-sans"));
        return 0;
    };
    let n = with(|c| match c.session.as_mut() {
        Some(s) => {
            let t = target.unwrap_or_else(|| centred_target(&s.ed, size, 320.0));
            nb_app::vectorize::insert_vectorized(&mut s.ed, &strokes, size, t, None).len()
        }
        None => 0,
    });
    core::after_edit();
    core::toast(if n == 0 { {crate::util::t("web-extras-aucun-trace-trouve-image")}.to_string() } else { crate::util::tn("web-extras-trait-cree-partir-image", &[("n", crate::util::Arg::from(n))]) });
    n
}

pub fn image_file_to_ink() {
    crate::util::pick_one("image/png,image/jpeg,image/gif,image/webp", |_, bytes| {
        image_bytes_to_ink(&bytes, None);
    });
}

/// L'image sélectionnée laisse la place à ses traits (Annuler la rétablit).
pub fn image_block_to_ink() {
    let found = with(|c| {
        let s = c.session.as_ref()?;
        let (id, q) = s.ed.selection.iter().find_map(|id| nb_app::images::image_quad(&s.ed, *id).map(|q| (*id, q)))?;
        let mut r = nb_ink::Rect::EMPTY;
        for p in q.corners {
            r.include(p);
        }
        let bytes = nb_app::store::LibraryStore::asset(&c.lib.store, &q.hash).ok().flatten()?;
        Some((id, bytes, r))
    });
    let Some((id, bytes, rect)) = found else {
        core::error(&{crate::util::t("web-extras-image-encre")}, crate::util::t("web-extras-image-absente-stockage"));
        return;
    };
    if image_bytes_to_ink(&bytes, Some(rect)) > 0 {
        with(|c| {
            if let Some(s) = c.session.as_mut() {
                s.ed.selection = vec![id];
                s.ed.delete_selection();
            }
            c.selection_bar = false;
        });
        core::after_edit();
    }
}
