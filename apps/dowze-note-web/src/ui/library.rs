//! Bibliothèque (`04-bibliotheque.md`, `05-menu-note.md`, `06-menu-dossier.md`) : barre
//! latérale (collections, arbre de dossiers / sujets / séparateurs, corbeille), recherche,
//! grille ou liste de notes, tri, favoris, récentes, sélection multiple, glisser-déposer.

use dioxus::prelude::*;
use dioxus::web::WebEventExt;
use nb_app::library::{Collection, DropPosition, RowKind, SidebarRow};
use nb_app::prefs::{NotesView, SortBy};
use nb_app::ui_state::{Modal, Popover};
use nb_store::OrganizerKind;

use super::{use_rev, Icon};
use crate::core::{self, with};

fn collection_of(id: &str) -> Collection {
    Collection::from_id(id)
}

fn collection_icon(id: &str) -> &'static str {
    match id {
        "all" => "files",
        "recents" => "clock",
        "favorites" => "star",
        "unfiled" => "inbox",
        "trash" => "trash-2",
        "shared" => "users",
        _ => "folder",
    }
}

fn open_popover(p: Popover, x: f64, y: f64) {
    with(|c| {
        c.menu_pos = (x, y);
        c.ui.toggle_popover(p);
    });
    core::refresh();
    crate::util::focus_first_in("popover".into());
}

/// Position d'un menu sous l'élément d'un événement souris.
fn below(e: &MouseEvent) -> (f64, f64) {
    use wasm_bindgen::JsCast;
    let ev = e.data().as_web_event();
    // La délégation d'événements de Dioxus rend `currentTarget` inutilisable : on remonte au bouton.
    if let Some(t) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|el| el.closest("button").ok().flatten()) {
        let r = t.get_bounding_client_rect();
        return (r.left(), r.bottom() + 4.0);
    }
    let p = e.client_coordinates();
    (p.x, p.y)
}

#[component]
pub fn Library(hidden: bool) -> Element {
    let _ = use_rev();
    let v = with(|c| c.lib.view());
    let sidebar_open = with(|c| c.sidebar_open);
    rsx! {
        div { class: "library", hidden: hidden, "data-sidebar-open": "{sidebar_open}",
            Sidebar {}
            NotesArea { view: v.clone() }
        }
    }
}

#[component]
pub fn Sidebar() -> Element {
    let _ = use_rev();
    let v = with(|c| c.lib.view());
    let dark = with(|c| c.dark());
    let ro = with(|c| c.read_only());
    let rows = v.rows.clone();
    rsx! {
        nav { class: "sidebar", "aria-label": crate::util::t("web-editor-bibliotheque"),
            div { class: "sb-head",
                span { class: "brand", {crate::util::t("web-library-encre")} }
                div { class: "sb-actions",
                    button { class: "icon-btn", title: crate::util::t("web-a11y-raccourcis-clavier"), "aria-label": crate::util::t("web-a11y-raccourcis-clavier"), "aria-haspopup": "dialog",
                        onclick: move |_| crate::a11y::open_help(),
                        Icon { name: "keyboard" }
                    }
                    button { class: "icon-btn", title: if dark { crate::util::t("web-library-theme-clair") } else { crate::util::t("web-library-theme-sombre") }, "aria-label": if dark { crate::util::t("web-library-passer-theme-clair") } else { crate::util::t("web-library-passer-theme-sombre") },
                        onclick: move |_| {
                            with(|c| {
                                c.lib.prefs.theme = if c.dark() { nb_app::types::Theme::Light } else { nb_app::types::Theme::Dark };
                                c.lib.save_prefs();
                            });
                            core::refresh();
                        },
                        Icon { name: if dark { "sun" } else { "moon" } }
                    }
                    button { class: "icon-btn", title: crate::util::t("web-library-reglages"), "aria-label": crate::util::t("web-library-reglages-2"),
                        onclick: move |_| { with(|c| c.ui.open_settings()); core::refresh(); },
                        Icon { name: "settings" }
                    }
                }
            }
            SearchBox { query: v.query.clone(), recent: v.recent_searches.clone() }
            ul { class: "sb-list", role: "list", "aria-label": crate::util::t("web-library-collections"),
                for r in rows.iter().filter(|r| r.kind == RowKind::Collection && r.id != "trash").cloned() {
                    CollectionRow { key: "{r.id}", row: r }
                }
            }
            div { class: "sb-section",
                span { id: "folders-label", {crate::util::t("web-library-dossiers")} }
                if !ro {
                    button { class: "icon-btn small", title: crate::util::t("web-library-nouveau-dossier"), "aria-label": crate::util::t("web-library-nouveau-dossier"),
                        onclick: move |e: MouseEvent| open_popover(Popover::FolderMenu { id: "__new__".into() }, below(&e).0, below(&e).1),
                        Icon { name: "folder-plus" }
                    }
                }
            }
            if rows.iter().any(|r| matches!(r.kind, RowKind::Folder | RowKind::Subject | RowKind::Divider)) {
                ul { class: "tree", role: "tree", "aria-labelledby": "folders-label",
                    for r in rows.iter().filter(|r| matches!(r.kind, RowKind::Folder | RowKind::Subject | RowKind::Divider)).cloned() {
                        FolderRow { key: "{r.id}", row: r }
                    }
                }
            } else {
                p { class: "tree-empty dim", {crate::util::t("web-library-rangez-notes-dossiers")} }
            }
            div { class: "sb-foot",
                ul { class: "sb-list", role: "list",
                    for r in rows.iter().filter(|r| r.id == "trash").cloned() {
                        CollectionRow { key: "{r.id}", row: r }
                    }
                }
                StorageLine {}
            }
        }
    }
}

#[component]
fn StorageLine() -> Element {
    let _ = use_rev();
    let persisted = crate::persist::get().map(|p| p.persisted.get()).unwrap_or(false);
    let online = crate::util::window().navigator().on_line();
    rsx! {
        p { class: "storage-line dim small",
            Icon { name: if online { "hard-drive" } else { "wifi-off" } }
            span {
                if online { {crate::util::t("web-library-enregistre-cet-appareil")} } else { {crate::util::t("web-library-hors-ligne-enregistre-cet")} }
                if persisted { {crate::util::t("web-library-stockage-persistant")} }
            }
        }
    }
}

#[component]
fn SearchBox(query: Option<String>, recent: Vec<String>) -> Element {
    let _ = use_rev();
    let focus = with(|c| c.search_focus);
    let q = query.clone().unwrap_or_default();
    let show_recent = focus && q.is_empty() && !recent.is_empty();
    rsx! {
        div { class: "search", role: "search", onfocusout: move |_: FocusEvent| { crate::util::set_timeout(150, || {
                    // Le focus est passé dans la liste des recherches récentes : elle reste ouverte.
                    let inside = crate::util::document().active_element().is_some_and(|a| a.closest(".search").ok().flatten().is_some());
                    if inside { return; }
                    with(|c| { c.search_focus = false; c.lib.commit_search(); if c.lib.query.as_deref() == Some("") { c.lib.set_query(None); } }); core::refresh(); }); },
            Icon { name: "search" }
            input { id: "search-input", r#type: "search", placeholder: crate::util::t("web-library-rechercher-titre"), "aria-label": crate::util::t("web-library-rechercher-notes-dossiers"), value: "{q}",
                "aria-describedby": if show_recent { "recent-searches-title" } else { "" }, autocomplete: "off",
                oninput: move |e: FormEvent| { with(|c| c.lib.set_query(Some(e.value()))); core::refresh(); },
                onfocus: move |_| { with(|c| { c.search_focus = true; if c.lib.query.is_none() { c.lib.set_query(Some(String::new())); } }); core::refresh(); },
                onkeydown: move |e: KeyboardEvent| {
                    if e.key() == Key::Escape { with(|c| c.lib.set_query(None)); core::refresh(); }
                    if e.key() == Key::Enter { with(|c| c.lib.commit_search()); core::refresh(); }
                },
            }
            if !q.is_empty() {
                button { class: "icon-btn small", "aria-label": crate::util::t("web-library-effacer-recherche"), onclick: move |_| { with(|c| c.lib.set_query(None)); core::refresh(); }, Icon { name: "x" } }
            }
            if show_recent {
                div { id: "recent-searches", class: "recent",
                    p { id: "recent-searches-title", class: "recent-title dim small", {crate::util::t("web-library-recherches-recentes")} }
                    ul { role: "list", "aria-labelledby": "recent-searches-title",
                        for r in recent.iter().cloned() {
                            li { key: "{r}",
                                button { class: "recent-item", onmousedown: move |e: MouseEvent| e.prevent_default(), onclick: { let r = r.clone(); move |_| { with(|c| c.lib.set_query(Some(r.clone()))); core::refresh(); crate::util::focus_later("search-input"); } }, "{r}" }
                                button { class: "icon-btn small", "aria-label": crate::util::tf("web-library-retirer", &[("r", r.to_string())]), onmousedown: move |e: MouseEvent| e.prevent_default(), onclick: { let r = r.clone(); move |_| { with(|c| c.lib.remove_recent_search(&r)); core::refresh(); } }, Icon { name: "x" } }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn drop_note_on(folder: Option<String>) {
    let note = with(|c| c.drag_note.take());
    if let Some(n) = note {
        let r = with(|c| c.lib.drop_note(&n, folder.as_deref()));
        match r {
            Ok(()) => core::toast(crate::util::t("web-library-note-deplacee")),
            Err(e) => core::error(&{crate::util::t("web-library-deplacement-impossible")}, e.to_string()),
        }
    }
    core::refresh();
}

#[component]
fn CollectionRow(row: SidebarRow) -> Element {
    let id = row.id.clone();
    let accepts_drop = id == "unfiled";
    let count = if row.count > 0 && id != "recents" { row.count.to_string() } else { String::new() };
    // Titre traduit par nb-app (`Collection::title`) : les lignes de la barre latérale du modèle
    // de vue portent encore leur texte français.
    let title = Some(collection_of(&id).title()).filter(|t| !t.is_empty()).unwrap_or_else(|| row.title.clone());
    rsx! {
        li { role: "listitem",
            button { class: "sb-row", "aria-current": if row.selected { "page" } else { "false" }, "data-selected": "{row.selected}",
                onclick: { let id = id.clone(); move |_| core::select_collection(collection_of(&id)) },
                ondragover: move |e: DragEvent| { if accepts_drop { e.prevent_default(); } },
                ondrop: move |e: DragEvent| { if accepts_drop { e.prevent_default(); drop_note_on(None); } },
                Icon { name: collection_icon(&id) }
                span { class: "grow", "{title}" }
                span { class: "count dim", "{count}" }
            }
        }
    }
}

#[component]
fn FolderRow(row: SidebarRow) -> Element {
    let id = row.id.clone();
    let mut drop_pos = use_signal(|| None::<DropPosition>);
    let indent = format!("padding-left:{}px", 10 + row.depth * 16);
    let ro = with(|c| c.read_only());
    if row.kind == RowKind::Divider {
        return rsx! {
            li { class: "tree-divider", role: "treeitem", "aria-level": "{row.depth + 1}", "aria-label": crate::util::tf("web-library-separateur", &[("title", row.title.to_string())]), style: "{indent}",
                span { class: "dim small upper", "{row.title}" }
                button { class: "icon-btn small hover-only", "aria-label": crate::util::tf("web-library-options-separateur", &[("title", row.title.to_string())]),
                    onclick: { let id = id.clone(); move |e: MouseEvent| open_popover(Popover::FolderMenu { id: id.clone() }, below(&e).0, below(&e).1) },
                    Icon { name: "ellipsis" }
                }
            }
        };
    }
    let color = row.color.map(|c| c.to_hex()).unwrap_or_else(|| "var(--text-dim)".into());
    let renaming = row.renaming;
    let title = row.title.clone();
    let dp = drop_pos();
    rsx! {
        li { role: "treeitem", "aria-level": "{row.depth + 1}", "aria-selected": "{row.selected}",
            "aria-expanded": if row.has_children { if row.expanded { "true" } else { "false" } } else { "undefined" },
            class: "tree-item", "data-drop": match dp { Some(DropPosition::Before) => "before", Some(DropPosition::After) => "after", Some(DropPosition::Inside) => "inside", None => "" },
            div { class: "sb-row folder", "data-selected": "{row.selected}", style: "{indent}",
                draggable: if ro { "false" } else { "true" },
                ondragstart: { let id = id.clone(); move |_| { with(|c| { c.drag_folder = Some(id.clone()); c.drag_note = None; }); } },
                ondragend: move |_| { with(|c| c.drag_folder = None); drop_pos.set(None); },
                ondragover: move |e: DragEvent| {
                    e.prevent_default();
                    let folder = with(|c| c.drag_folder.is_some());
                    let pos = if folder {
                        let (y, h) = {
                            use wasm_bindgen::JsCast;
                            let r = e.data().as_web_event().target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|t| t.closest(".sb-row").ok().flatten()).map(|t| t.get_bounding_client_rect());
                            match r { Some(r) => (e.client_coordinates().y - r.top(), r.height()), None => (15.0, 30.0) }
                        };
                        if y < h / 3.0 { DropPosition::Before } else if y > h * 2.0 / 3.0 { DropPosition::After } else { DropPosition::Inside }
                    } else { DropPosition::Inside };
                    if drop_pos() != Some(pos) { drop_pos.set(Some(pos)); }
                },
                ondragleave: move |_| drop_pos.set(None),
                ondrop: { let id = id.clone(); move |e: DragEvent| {
                    e.prevent_default();
                    let pos = drop_pos().unwrap_or(DropPosition::Inside);
                    drop_pos.set(None);
                    let folder = with(|c| c.drag_folder.take());
                    if let Some(f) = folder {
                        if f != id {
                            let r = with(|c| c.lib.move_folder(&f, &id, pos));
                            if let Ok(false) = r { core::toast(crate::util::t("web-library-deplacement-refuse-profondeur-maximale")); }
                        }
                        core::refresh();
                    } else {
                        drop_note_on(Some(id.clone()));
                    }
                } },
                if row.has_children {
                    button { class: "chev", tabindex: "-1", "aria-label": if row.expanded { crate::util::t("web-library-replier") } else { crate::util::t("web-library-deplier") },
                        onclick: { let id = id.clone(); move |e: MouseEvent| { e.stop_propagation(); with(|c| c.lib.toggle_expanded(&id)); core::refresh(); } },
                        Icon { name: if row.expanded { "chevron-down" } else { "chevron-right" } }
                    }
                } else {
                    span { class: "chev-space" }
                }
                if row.emoji.is_empty() {
                    span { class: if row.kind == RowKind::Subject { "dot subject" } else { "dot" }, style: "background:{color}" }
                } else {
                    span { class: "emoji", "aria-hidden": "true", "{row.emoji}" }
                }
                if renaming {
                    input { class: "rename", value: "{title}", "aria-label": crate::util::t("web-library-nom-dossier"), onmounted: move |e: MountedEvent| {
                            use wasm_bindgen::JsCast;
                            if let Ok(i) = e.data().as_web_event().dyn_into::<web_sys::HtmlInputElement>() { let _ = i.focus(); i.select(); }
                        },
                        onkeydown: { let id = id.clone(); move |e: KeyboardEvent| {
                            if e.key() == Key::Escape { with(|c| c.lib.renaming = None); core::refresh(); }
                            if e.key() == Key::Enter {
                                use wasm_bindgen::JsCast;
                                let v = e.data().as_web_event().target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()).map(|i| i.value()).unwrap_or_default();
                                let _ = with(|c| c.lib.rename_folder(&id, &v));
                                with(|c| c.lib.renaming = None);
                                core::refresh();
                            }
                        } },
                        onblur: { let id = id.clone(); move |e: FocusEvent| {
                            use wasm_bindgen::JsCast;
                            let v = e.data().as_web_event().target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()).map(|i| i.value()).unwrap_or_default();
                            let _ = with(|c| c.lib.rename_folder(&id, &v));
                            with(|c| c.lib.renaming = None);
                            core::refresh();
                        } },
                    }
                } else {
                    button { class: "grow row-btn", "data-rove": "1",
                        onclick: { let id = id.clone(); move |_| core::select_collection(Collection::Folder(id.clone())) },
                        ondoubleclick: { let id = id.clone(); move |_| { if !ro { with(|c| c.lib.begin_rename_folder(&id)); core::refresh(); } } },
                        oncontextmenu: { let id = id.clone(); move |e: MouseEvent| { e.prevent_default(); let p = e.client_coordinates(); open_popover(Popover::FolderMenu { id: id.clone() }, p.x, p.y); } },
                        "{title}"
                    }
                }
                span { class: "count dim", if row.count > 0 { "{row.count}" } }
                if !ro {
                    button { class: "icon-btn small hover-only", "aria-label": crate::util::tf("web-library-options-dossier", &[("title", title.to_string())]),
                        onclick: { let id = id.clone(); move |e: MouseEvent| open_popover(Popover::FolderMenu { id: id.clone() }, below(&e).0, below(&e).1) },
                        Icon { name: "ellipsis" }
                    }
                }
            }
        }
    }
}

#[component]
fn NotesArea(view: nb_app::library::LibraryView) -> Element {
    let _ = use_rev();
    let v = view;
    let is_trash = v.collection == Collection::Trash;
    let grid = v.view == NotesView::Grid;
    let popover = with(|c| c.ui.popover.clone());
    let ro = with(|c| c.read_only());
    let sort_label = match v.sort_by {
        SortBy::Created => {crate::util::t("web-library-date-creation")},
        SortBy::Modified => {crate::util::t("web-library-date-modification")},
        SortBy::Name => {crate::util::t("web-dialogs-nom")},
    };
    rsx! {
        main { id: "lib-main", class: "notes-area", tabindex: "-1", "aria-labelledby": "lib-title",
            header { class: "lib-head",
                button { class: "icon-btn only-narrow", "aria-label": crate::util::t("web-editor-afficher-bibliotheque"), onclick: move |_| { with(|c| c.sidebar_open = !c.sidebar_open); core::refresh(); }, Icon { name: "panel-left" } }
                h1 { id: "lib-title", "{v.title}" }
                div { class: "lib-actions", role: "toolbar", "aria-label": crate::util::t("web-library-actions-liste"),
                    button { class: "icon-btn", title: "Trier : {sort_label}", "aria-label": crate::util::tf("web-library-trier-actuellement", &[("sort_label", sort_label.to_string())]), "aria-haspopup": "menu",
                        onclick: move |e: MouseEvent| open_popover(Popover::Sort, below(&e).0 - 160.0, below(&e).1),
                        Icon { name: "arrow-down-up" }
                    }
                    button { class: "icon-btn", title: if grid { crate::util::t("web-library-afficher-liste") } else { crate::util::t("web-library-afficher-grille") }, "aria-label": if grid { crate::util::t("web-library-afficher-liste") } else { crate::util::t("web-library-afficher-grille") },
                        onclick: move |_| { with(|c| { let nv = if c.lib.prefs.notes_view == NotesView::Grid { NotesView::List } else { NotesView::Grid }; c.lib.set_view(nv); }); core::refresh(); },
                        Icon { name: if grid { "list" } else { "layout-grid" } }
                    }
                    if !is_trash && !ro {
                        button { class: "icon-btn", title: crate::util::t("web-library-selectionner-notes"), "aria-label": crate::util::t("web-library-selectionner-notes"), "aria-pressed": "{v.select_mode}",
                            onclick: move |_| { with(|c| { let m = !c.lib.select_mode; c.lib.set_select_mode(m); }); core::refresh(); },
                            Icon { name: "check-square" }
                        }
                        button { class: "icon-btn", title: crate::util::t("web-library-importer-pdf-images-ntb"), "aria-label": crate::util::t("web-library-importer-fichiers"),
                            onclick: move |_| crate::io::pick_files(crate::io::Target::Library),
                            Icon { name: "file-up" }
                        }
                        div { class: "split",
                            button { id: "new-note", class: "btn primary", onclick: move |_| core::new_note(false), Icon { name: "plus" } span { {crate::util::t("web-library-nouvelle-note")} } }
                            button { class: "btn primary split-more", "aria-label": crate::util::t("web-library-autres-creations"), "aria-haspopup": "menu",
                                onclick: move |e: MouseEvent| open_popover(Popover::NewMenu, below(&e).0 - 200.0, below(&e).1),
                                Icon { name: "chevron-down" }
                            }
                        }
                    }
                    if is_trash && v.trash_count > 0 && !ro {
                        button { class: "btn danger", onclick: move |_| { with(|c| c.ui.open_modal(Modal::EmptyTrash)); core::refresh(); }, Icon { name: "trash-2" } span { {crate::util::t("web-dialogs-vider")} } }
                    }
                }
            }
            if !is_trash && with(|c| c.lib.query.is_none()) {
                crate::calendar::UpcomingCard {}
            }
            if !v.folder_results.is_empty() {
                section { class: "folder-results", "aria-label": crate::util::t("web-library-dossiers-trouves"),
                    h2 { class: "small dim upper", {crate::util::t("web-library-dossiers")} }
                    div { class: "chips",
                        for f in v.folder_results.iter().cloned() {
                            button { key: "{f.id}", class: "chip", onclick: { let id = f.id.clone(); move |_| { with(|c| c.lib.pick_folder_result(&id)); core::refresh(); } },
                                Icon { name: "folder" } span { "{f.title}" }
                            }
                        }
                    }
                    h2 { class: "small dim upper", {crate::util::t("web-extras-notes")} }
                }
            }
            if let Some(empty) = v.empty.clone() {
                div { class: "empty",
                    Icon { name: if is_trash { "trash-2" } else { "notebook-pen" } }
                    p { "{empty.message()}" }
                    if matches!(empty, nb_app::library::EmptyState::NoNotes) && !ro {
                        div { class: "row gap",
                            button { class: "btn primary", onclick: move |_| core::new_note(false), {crate::util::t("web-library-creer-note")} }
                            button { class: "btn", onclick: move |_| crate::io::pick_files(crate::io::Target::Library), {crate::util::t("web-library-importer-pdf")} }
                        }
                    }
                }
            } else {
                ul { class: if grid { "notes grid" } else { "notes list" }, role: "list", "aria-label": crate::util::t("web-extras-notes"),
                    for n in v.notes.iter().cloned() {
                        NoteCardView { key: "{n.id}", card: n, grid: grid, trash: is_trash, select_mode: v.select_mode }
                    }
                }
            }
            if v.select_mode {
                SelectionBar { count: v.selected_count }
            }
            if let Some(p) = popover {
                LibraryPopover { p: p }
            }
        }
    }
}

#[component]
fn NoteCardView(card: nb_app::library::NoteCard, grid: bool, trash: bool, select_mode: bool) -> Element {
    let id = card.id.clone();
    let thumb = with(|c| c.thumb(&id));
    let folder_color = card.folder_color.map(|c| c.to_hex()).unwrap_or_else(|| "transparent".into());
    let ro = with(|c| c.read_only());
    let label = format!("{}, {}, {}{}", card.title, card.folder, card.date_label, if card.favorite { ", favorite" } else { "" });
    let pages = if card.page_count > 1 { format!(" · {} pages", card.page_count) } else { String::new() };
    rsx! {
        li { class: "note-card", "data-selected": "{card.selected}", role: "listitem",
            draggable: if ro || trash { "false" } else { "true" },
            ondragstart: { let id = id.clone(); move |_| with(|c| { c.drag_note = Some(id.clone()); c.drag_folder = None; }) },
            ondragend: move |_| with(|c| c.drag_note = None),
            oncontextmenu: { let id = id.clone(); move |e: MouseEvent| { e.prevent_default(); let p = e.client_coordinates(); open_popover(Popover::NoteMenu { id: id.clone() }, p.x, p.y); } },
            button { class: "card-main", "aria-label": "{label}", "aria-pressed": if select_mode { if card.selected { "true" } else { "false" } } else { "undefined" },
                onclick: { let id = id.clone(); move |_| {
                    if select_mode { with(|c| c.lib.toggle_selected(&id)); core::refresh(); }
                    else if !trash { core::open_note(&id); crate::engines::reveal_search_match(); }
                } },
                div { class: "thumb",
                    if let Some(u) = thumb {
                        img { src: "{u}", alt: "", draggable: "false" }
                    } else {
                        div { class: "paper-ph", "aria-hidden": "true" }
                    }
                    if card.favorite { span { class: "fav", Icon { name: "star" } } }
                    if select_mode { span { class: "check", "data-on": "{card.selected}", Icon { name: "check" } } }
                }
                div { class: "meta",
                    span { class: "title", "{card.title}" }
                    span { class: "sub dim small",
                        span { class: "fdot", style: "background:{folder_color}" }
                        if let Some(d) = card.days_left { {crate::util::tf("web-library-supprimee-definitivement-j", &[("folder", card.folder.to_string()), ("d", d.to_string())])} } else { "{card.folder} · {card.date_label}{pages}" }
                    }
                    if let Some((parts, source)) = snippet_parts(&card.snippets) {
                        span { class: "snippet small", title: crate::util::tf("web-library-trouve", &[("source", source.to_string())]),
                            span { class: "snip-src", "{source} · " }
                            for (i, (t, hl)) in parts.into_iter().enumerate() {
                                if hl { mark { key: "{i}", "{t}" } } else { span { key: "{i}", "{t}" } }
                            }
                        }
                    }
                }
            }
            if trash {
                div { class: "card-actions",
                    button { class: "btn small", disabled: ro, onclick: { let id = id.clone(); move |_| { let _ = with(|c| c.lib.restore(&[id.clone()])); core::toast(crate::util::t("web-library-note-recuperee-non-classees")); } }, {crate::util::t("web-library-recuperer")} }
                    button { class: "btn small danger", disabled: ro, onclick: { let id = id.clone(); move |_| { with(|c| c.ui.open_modal(Modal::DeleteNotes { ids: vec![id.clone()] })); core::refresh(); } }, {crate::util::t("web-dialogs-supprimer-2")} }
                }
            } else if !select_mode {
                button { class: "icon-btn small card-more", "aria-label": crate::util::tf("web-library-options", &[("title", card.title.to_string())]), "aria-haspopup": "menu",
                    onclick: { let id = id.clone(); move |e: MouseEvent| open_popover(Popover::NoteMenu { id: id.clone() }, below(&e).0 - 180.0, below(&e).1) },
                    Icon { name: "ellipsis" }
                }
            }
        }
    }
}

#[component]
fn SelectionBar(count: usize) -> Element {
    let ids = move || with(|c| c.lib.targets(None));
    let none = count == 0;
    rsx! {
        div { class: "selection-bar", role: "toolbar", "aria-label": crate::util::t("web-library-notes-selectionnees"),
            span { class: "grow", if count == 1 { {crate::util::t("web-library-1-note-selectionnee")} } else { {crate::util::tn("web-library-notes-selectionnees-2", &[("count", crate::util::Arg::from(count))])} } }
            button { class: "btn small", onclick: move |_| { with(|c| if c.lib.selected.len() == c.lib.view().notes.len() { c.lib.deselect_all() } else { c.lib.select_all() }); core::refresh(); }, {crate::util::t("web-library-tout-selectionner-deselectionner")} }
            button { class: "btn small", disabled: none, onclick: move |_| { let _ = with(|c| crate::engines::duplicate(c, &ids())); }, Icon { name: "copy" } span { {crate::util::t("web-editor-dupliquer")} } }
            button { class: "btn small", disabled: none, onclick: move |_| { let _ = with(|c| c.lib.toggle_favorite(&ids())); core::refresh(); }, Icon { name: "star" } span { {crate::util::t("web-library-favori")} } }
            button { class: "btn small", disabled: none, onclick: move |_| { with(|c| c.ui.open_modal(Modal::MoveNotes { ids: ids() })); core::refresh(); }, Icon { name: "folder" } span { {crate::util::t("web-library-deplacer")} } }
            button { class: "btn small", disabled: none, onclick: move |_| crate::io::export_notes(ids(), crate::io::ExportKind::Pdf), Icon { name: "file-down" } span { {crate::util::t("web-library-exporter")} } }
            button { class: "btn small danger", disabled: none, onclick: move |_| core::trash_notes(ids()), Icon { name: "trash-2" } span { {crate::util::t("web-dialogs-supprimer-2")} } }
            button { class: "btn small primary", onclick: move |_| { with(|c| c.lib.set_select_mode(false)); core::refresh(); }, {crate::util::t("web-calendar-termine")} }
        }
    }
}

fn close_pop() {
    with(|c| c.ui.close_popovers());
    core::refresh();
}

/// Menus de la bibliothèque (popover unique, `UiState`).
#[component]
fn LibraryPopover(p: Popover) -> Element {
    let (x, y) = with(|c| c.menu_pos);
    let vw = crate::util::window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(1200.0);
    let x = x.clamp(8.0, (vw - 260.0).max(8.0));
    let style = format!("left:{x}px;top:{y}px");
    let body = match p.clone() {
        Popover::Sort => {
            let (by, asc) = with(|c| (c.lib.prefs.sort_by, c.lib.prefs.sort_ascending));
            let item = move |label: String, b: SortBy| {
                rsx! {
                    button { role: "menuitemradio", "aria-checked": "{by == b}", class: "menu-item", "data-rove": "1",
                        onclick: move |_| { with(|c| { let a = if c.lib.prefs.sort_by == b { !c.lib.prefs.sort_ascending } else { b == SortBy::Name }; c.lib.set_sort(b, a); c.ui.close_popovers(); }); core::refresh(); },
                        span { class: "grow", "{label}" }
                        if by == b { span { class: "dim small", if asc { "croissant" } else { {crate::util::t("web-library-decroissant")} } } }
                    }
                }
            };
            rsx! {
                div { class: "menu-title", {crate::util::t("web-library-trier")} }
                {item(crate::util::t("web-library-date-creation"), SortBy::Created)}
                {item(crate::util::t("web-library-date-modification"), SortBy::Modified)}
                {item(crate::util::t("web-dialogs-nom"), SortBy::Name)}
            }
        }
        Popover::NewMenu => rsx! {
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| core::new_note(false), Icon { name: "notebook-pen" } span { {crate::util::t("web-library-nouvelle-note")} } span { class: "kbd", "⌘N" } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| core::new_note(true), Icon { name: "layers" } span { {crate::util::t("web-library-nouveau-tableau-blanc")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); with(|c| c.ui.open_modal(Modal::PaperPicker)); core::refresh(); }, Icon { name: "file-text" } span { {crate::util::t("web-library-nouvelle-note-avec-papier")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::pick_files(crate::io::Target::Library); }, Icon { name: "file-up" } span { {crate::util::t("web-library-importer")} } }
        },
        Popover::NoteMenu { id } => {
            let card = with(|c| c.lib.view().notes.into_iter().find(|n| n.id == id));
            let Some(card) = card else { return rsx! {} };
            let fav = card.favorite;
            let ro = with(|c| c.read_only());
            let id1 = id.clone();
            let id2 = id.clone();
            let id3 = id.clone();
            let id4 = id.clone();
            let id5 = id.clone();
            let id6 = id.clone();
            let id7 = id.clone();
            let id8 = id.clone();
            let id9 = id.clone();
            rsx! {
                div { class: "menu-title", "{card.title}" }
                button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); core::open_note(&id1); }, Icon { name: "book-open" } span { {crate::util::t("web-library-ouvrir")} } }
                button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: ro, onclick: move |_| { with(|c| { c.ui.close_popovers(); c.ui.open_modal(Modal::RenameNote { id: id2.clone() }); }); core::refresh(); }, Icon { name: "type" } span { {crate::util::t("web-dialogs-renommer")} } }
                button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: ro, onclick: move |_| { let _ = with(|c| { c.ui.close_popovers(); crate::engines::duplicate(c, &[id3.clone()]) }); }, Icon { name: "copy" } span { {crate::util::t("web-editor-dupliquer")} } }
                button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: ro, onclick: move |_| { let _ = with(|c| { c.ui.close_popovers(); c.lib.toggle_favorite(&[id4.clone()]) }); core::refresh(); }, Icon { name: if fav { "star-off" } else { "star" } } span { if fav { {crate::util::t("web-library-retirer-favoris")} } else { {crate::util::t("web-library-ajouter-favoris")} } } }
                button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: ro, onclick: move |_| { with(|c| { c.ui.close_popovers(); c.ui.open_modal(Modal::EditTags { id: id9.clone() }); }); core::refresh(); }, Icon { name: "inbox" } span { {crate::util::t("desktop-library-edit-tags")} } }
                button { class: "menu-item", role: "menuitem", "data-rove": "1", disabled: ro, onclick: move |_| { with(|c| { c.ui.close_popovers(); c.ui.open_modal(Modal::MoveNotes { ids: vec![id5.clone()] }); }); core::refresh(); }, Icon { name: "folder" } span { {crate::util::t("web-library-deplacer-2")} } }
                div { class: "menu-sep", role: "separator" }
                button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::export_notes(vec![id6.clone()], crate::io::ExportKind::Pdf); }, Icon { name: "file-down" } span { {crate::util::t("web-editor-exporter-pdf")} } }
                button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::export_notes(vec![id7.clone()], crate::io::ExportKind::Ntb); }, Icon { name: "download" } span { {crate::util::t("web-editor-exporter-ntb")} } }
                div { class: "menu-sep", role: "separator" }
                button { class: "menu-item danger", role: "menuitem", "data-rove": "1", disabled: ro, onclick: move |_| core::trash_notes(vec![id8.clone()]), Icon { name: "trash-2" } span { {crate::util::t("web-dialogs-supprimer-2")} } }
            }
        }
        Popover::FolderMenu { id } if id == "__new__" => rsx! {
            div { class: "menu-title", {crate::util::t("web-library-creer")} }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { let _ = with(|c| { c.ui.close_popovers(); c.lib.create_folder(None, OrganizerKind::Folder) }); core::refresh(); }, Icon { name: "folder" } span { {crate::util::t("web-library-dossier")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { let _ = with(|c| { c.ui.close_popovers(); c.lib.create_folder(None, OrganizerKind::Subject) }); core::refresh(); }, Icon { name: "notebook-pen" } span { {crate::util::t("web-library-sujet")} } }
            button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { let _ = with(|c| { c.ui.close_popovers(); c.lib.create_folder(None, OrganizerKind::Divider) }); core::refresh(); }, Icon { name: "minus" } span { {crate::util::t("web-library-separateur-2")} } }
        },
        Popover::FolderMenu { id } => {
            let o = with(|c| c.lib.organizer(&id).cloned());
            let Some(o) = o else { return rsx! {} };
            let n = with(|c| c.lib.folder_delete_count(&id));
            let is_div = o.kind == OrganizerKind::Divider;
            let (a, b, cc, d, e, f) = (id.clone(), id.clone(), id.clone(), id.clone(), id.clone(), id.clone());
            rsx! {
                div { class: "menu-title", "{o.title}" }
                if !is_div {
                    button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { let r = with(|c| { c.ui.close_popovers(); c.lib.create_folder(Some(&a), OrganizerKind::Folder) }); if let Ok(None) = r { core::toast(crate::util::t("web-library-profondeur-maximale-atteinte-6")); } core::refresh(); }, Icon { name: "folder-plus" } span { {crate::util::t("web-library-nouveau-sous-dossier")} } }
                    button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); with(|c| c.lib.select_collection(Collection::Folder(f.clone()))); core::new_note(false); }, Icon { name: "notebook-pen" } span { {crate::util::t("web-library-nouvelle-note-ici")} } }
                }
                button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { with(|c| { c.ui.close_popovers(); c.lib.begin_rename_folder(&b); }); core::refresh(); }, Icon { name: "type" } span { {crate::util::t("web-dialogs-renommer")} } }
                if !is_div {
                    button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { with(|c| { c.ui.close_popovers(); c.ui.open_modal(Modal::EditFolder { id: cc.clone() }); }); core::refresh(); }, Icon { name: "palette" } span { {crate::util::t("web-library-modifier-couleur-emoji")} } }
                    button { class: "menu-item", role: "menuitem", "data-rove": "1", onclick: move |_| { close_pop(); crate::io::pick_files(crate::io::Target::Folder(e.clone())); }, Icon { name: "file-up" } span { {crate::util::t("web-library-importer-ici")} } }
                }
                div { class: "menu-sep", role: "separator" }
                button { class: "menu-item danger", role: "menuitem", "data-rove": "1", onclick: move |_| { with(|c| { c.ui.close_popovers(); c.ui.open_modal(Modal::DeleteFolder { id: d.clone() }); }); core::refresh(); },
                    Icon { name: "trash-2" } span { {crate::util::t("web-dialogs-supprimer-2")} } if n > 0 { span { class: "dim small", "{n} notes" } }
                }
            }
        }
        _ => return rsx! {},
    };
    rsx! {
        div { class: "backdrop", onclick: move |_| close_pop(), oncontextmenu: move |e: MouseEvent| { e.prevent_default(); close_pop(); } }
        div { id: "popover", class: "menu", role: "menu", style: "{style}", tabindex: "-1",
            onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Escape { close_pop(); } else { super::roving_keys(&e, "popover", true); } },
            {body}
        }
    }
}

/// Extrait de recherche d'une carte : morceaux surlignés, fenêtre centrée sur le premier terme
/// (même découpe que la coquille de bureau).
fn snippet_parts(snips: &[nb_app::search::SnippetView]) -> Option<(Vec<(String, bool)>, String)> {
    let s = snips.iter().find(|s| s.source != nb_app::search::SnippetSource::Title).or(snips.first())?;
    let chars: Vec<char> = s.text.chars().collect();
    let first = s.highlights.first().map(|h| h.0 as usize).unwrap_or(0);
    let start = first.saturating_sub(18).min(chars.len());
    let end = (start + 70).min(chars.len());
    let mut parts = Vec::new();
    let mut at = start;
    let push = |parts: &mut Vec<(String, bool)>, a: usize, b: usize, hl: bool| {
        if b > a {
            let mut t: String = chars[a..b].iter().map(|c| if c.is_whitespace() { ' ' } else { *c }).collect();
            if a == start && start > 0 && !hl {
                t = format!("…{}", t.trim_start());
            }
            parts.push((t, hl));
        }
    };
    for &(a, b) in &s.highlights {
        let (a, b) = ((a as usize).clamp(start, end), (b as usize).clamp(start, end));
        push(&mut parts, at, a, false);
        push(&mut parts, a, b, true);
        at = b;
    }
    push(&mut parts, at, end, false);
    Some((parts, s.source.label().to_string()))
}
