//! Bibliothèque : dossiers (arborescence), filtres, recherche, grille de notes.

use crate::platform::{self, format_date, format_duration};
use crate::state::{AppState, Filter, Modal};
use dioxus::prelude::*;
use dowze_note_core::{search, Library, Note, NoteMeta, SortOrder};

fn filter_title(lib: &Library, f: &Filter) -> String {
    match f {
        Filter::All => "Toutes les notes".into(),
        Filter::Favorites => "Favoris".into(),
        Filter::Unfiled => "Non classées".into(),
        Filter::Trash => "Corbeille".into(),
        Filter::Tag(t) => format!("#{t}"),
        Filter::Folder(id) => lib.folder_path(id),
    }
}

fn visible_notes(lib: &Library, f: &Filter, q: &str) -> Vec<NoteMeta> {
    if !q.trim().is_empty() {
        let mut v = search::search_meta(lib, q);
        v.sort_by(|a, b| b.modified.cmp(&a.modified));
        return v;
    }
    match f {
        Filter::All => lib.sorted_notes(|n| n.trashed.is_none()),
        Filter::Favorites => lib.sorted_notes(|n| n.trashed.is_none() && n.favorite),
        Filter::Unfiled => lib.sorted_notes(|n| n.trashed.is_none() && n.folder.is_none()),
        Filter::Trash => lib.sorted_notes(|n| n.trashed.is_some()),
        Filter::Tag(t) => lib.sorted_notes(|n| n.trashed.is_none() && n.tags.iter().any(|x| x == t)),
        Filter::Folder(id) => {
            let ids = lib.descendants(id);
            lib.sorted_notes(|n| n.trashed.is_none() && n.folder.as_ref().map(|f| ids.contains(f)).unwrap_or(false))
        }
    }
}

pub async fn create_note(app: AppState) {
    let (paper, folder) = {
        let lib = app.lib.peek();
        let folder = match &*app.filter.peek() {
            Filter::Folder(f) => Some(f.clone()),
            _ => None,
        };
        (lib.settings.default_paper, folder)
    };
    let now = platform::now_ms();
    let mut n = Note::new(format!("Note du {}", &format_date(now)[..10]), paper, now);
    n.folder = folder;
    app.add_and_open(n).await;
}

#[component]
pub fn LibraryView() -> Element {
    let mut app = use_context::<AppState>();
    let lib = app.lib.read();
    let filter = app.filter.read().clone();
    let q = app.search.read().clone();
    let notes = visible_notes(&lib, &filter, &q);
    let title = if q.trim().is_empty() { filter_title(&lib, &filter) } else { format!("Résultats pour « {q} »") };
    let sidebar = *app.sidebar_open.read();
    let sort = lib.settings.sort;
    let in_trash = filter == Filter::Trash;
    let trash_count = lib.notes.iter().filter(|n| n.trashed.is_some()).count();
    drop(lib);

    rsx! {
        div { class: "library",
            if sidebar {
                Sidebar {}
            }
            main { class: "lib-main",
                header { class: "lib-header",
                    button { class: "icon-btn", title: "Afficher/masquer les dossiers", onclick: move |_| { let v = !*app.sidebar_open.peek(); app.sidebar_open.set(v); }, "☰" }
                    h1 { class: "lib-title", "{title}" }
                    input {
                        class: "search",
                        r#type: "search",
                        placeholder: "Rechercher titres, textes, transcriptions…",
                        value: "{q}",
                        oninput: move |e| app.search.set(e.value()),
                    }
                    select {
                        class: "sort",
                        title: "Trier",
                        onchange: move |e| {
                            app.lib.write().settings.sort = match e.value().as_str() { "created" => SortOrder::Created, "title" => SortOrder::Title, _ => SortOrder::Modified };
                            spawn(async move { app.save_library().await });
                        },
                        option { value: "modified", selected: sort == SortOrder::Modified, "Modifiées" }
                        option { value: "created", selected: sort == SortOrder::Created, "Créées" }
                        option { value: "title", selected: sort == SortOrder::Title, "Titre" }
                    }
                    label { class: "btn", title: "Importer PDF, images, .dowzenote, .note, .ntb",
                        "Importer"
                        input {
                            r#type: "file",
                            multiple: true,
                            accept: ".pdf,.dowzenote,.dowzenotelib,.note,.ntb,.zip,image/*",
                            style: "display:none",
                            onchange: move |e| async move {
                                let files = crate::import::read_files(&e).await;
                                crate::import::import_into_library(app, files).await;
                            },
                        }
                    }
                    if in_trash && trash_count > 0 {
                        button { class: "btn danger", onclick: move |_| async move { empty_trash(app).await; }, "Vider la corbeille" }
                    } else {
                        button { class: "btn primary", onclick: move |_| async move { create_note(app).await; }, "＋ Nouvelle note" }
                    }
                }
                if notes.is_empty() {
                    div { class: "empty",
                        div { class: "empty-art", "✍️" }
                        if in_trash { p { "La corbeille est vide." } }
                        else if !q.is_empty() { p { "Aucun résultat." } }
                        else {
                            p { "Aucune note ici pour l'instant." }
                            button { class: "btn primary", onclick: move |_| async move { create_note(app).await; }, "Créer une note" }
                        }
                    }
                } else {
                    div { class: "grid",
                        for n in notes {
                            NoteCard { key: "{n.id}", meta: n.clone() }
                        }
                    }
                }
            }
        }
    }
}

async fn empty_trash(mut app: AppState) {
    let trashed: Vec<String> = app.lib.peek().notes.iter().filter(|n| n.trashed.is_some()).map(|n| n.id.clone()).collect();
    for id in &trashed {
        let assets = platform::load_note(id).await.map(|n| n.assets.keys().cloned().collect::<Vec<_>>()).unwrap_or_default();
        platform::delete_note(id, &assets).await;
        app.lib.write().remove_note(id);
    }
    app.save_library().await;
    app.toast(format!("{} note(s) supprimée(s) définitivement", trashed.len()));
}

#[component]
fn Sidebar() -> Element {
    let mut app = use_context::<AppState>();
    let lib = app.lib.read();
    let filter = app.filter.read().clone();
    let count = |f: &dyn Fn(&NoteMeta) -> bool| lib.notes.iter().filter(|n| f(n)).count();
    let all = count(&|n| n.trashed.is_none());
    let fav = count(&|n| n.trashed.is_none() && n.favorite);
    let unfiled = count(&|n| n.trashed.is_none() && n.folder.is_none());
    let trash = count(&|n| n.trashed.is_some());
    let mut tags: Vec<String> = lib.notes.iter().filter(|n| n.trashed.is_none()).flat_map(|n| n.tags.clone()).collect();
    tags.sort();
    tags.dedup();
    let roots: Vec<String> = lib.children(None).iter().map(|f| f.id.clone()).collect();
    drop(lib);

    let item = move |f: Filter, label: &'static str, icon: &'static str, n: usize, cur: &Filter| {
        let active = if *cur == f { "nav-item active" } else { "nav-item" };
        rsx! {
            div { class: "{active}", onclick: move |_| { app.filter.set(f.clone()); app.search.set(String::new()); },
                span { class: "nav-icon", "{icon}" } span { class: "nav-label", "{label}" } span { class: "nav-count", "{n}" }
            }
        }
    };

    rsx! {
        aside { class: "sidebar",
            div { class: "brand",
                span { class: "brand-mark", "✒" }
                span { "Dowze Note" }
                button { class: "icon-btn small", title: "Réglages", onclick: move |_| app.modal.set(Some(Modal::Settings)), "⚙" }
            }
            nav {
                {item(Filter::All, "Toutes les notes", "🗂", all, &filter)}
                {item(Filter::Favorites, "Favoris", "★", fav, &filter)}
                {item(Filter::Unfiled, "Non classées", "📄", unfiled, &filter)}
                {item(Filter::Trash, "Corbeille", "🗑", trash, &filter)}
            }
            div { class: "section-title",
                span { "Dossiers" }
                button { class: "icon-btn small", title: "Nouveau dossier", onclick: move |_| app.modal.set(Some(Modal::NewFolder(None))), "＋" }
            }
            div { class: "folders",
                for id in roots {
                    FolderItem { key: "{id}", id: id.clone(), depth: 0 }
                }
            }
            if !tags.is_empty() {
                div { class: "section-title", span { "Étiquettes" } }
                div { class: "tags",
                    for t in tags {
                        span {
                            class: if filter == Filter::Tag(t.clone()) { "tag active" } else { "tag" },
                            onclick: { let t = t.clone(); move |_| app.filter.set(Filter::Tag(t.clone())) },
                            "#{t}"
                        }
                    }
                }
            }
            div { class: "sidebar-foot",
                button { class: "btn ghost", onclick: move |_| async move { backup_library(app).await; }, "Sauvegarder la bibliothèque" }
                button { class: "btn ghost", onclick: move |_| app.modal.set(Some(Modal::About)), "À propos" }
            }
        }
    }
}

pub async fn backup_library(app: AppState) {
    app.toast("Préparation de la sauvegarde…");
    let lib = app.lib.peek().clone();
    let mut notes = Vec::new();
    for m in &lib.notes {
        if let Some(n) = platform::load_note(&m.id).await {
            notes.push(n);
        }
    }
    match dowze_note_core::export::write_library_archive(&lib, &notes) {
        Ok(bytes) => {
            let name = format!("Dowze Note-sauvegarde-{}.dowzenotelib", &platform::format_date(platform::now_ms())[..10].replace('.', "-"));
            let msg = platform::save_file(&name, "application/zip", bytes).await;
            app.toast(msg);
        }
        Err(e) => app.toast(format!("Erreur : {e}")),
    }
}

#[component]
fn FolderItem(id: String, depth: u32) -> Element {
    let mut app = use_context::<AppState>();
    let mut open = use_signal(|| true);
    let lib = app.lib.read();
    let Some(folder) = lib.folder(&id).cloned() else { return rsx! {} };
    let children: Vec<String> = lib.children(Some(&id)).iter().map(|f| f.id.clone()).collect();
    let desc = lib.descendants(&id);
    let n = lib.notes.iter().filter(|m| m.trashed.is_none() && m.folder.as_ref().map(|f| desc.contains(f)).unwrap_or(false)).count();
    drop(lib);
    let active = *app.filter.read() == Filter::Folder(id.clone());
    let color = folder.color.map(|c| c.to_hex()).unwrap_or_else(|| "#8a94a6".into());
    let pad = 10 + depth * 14;
    let id2 = id.clone();
    let id3 = id.clone();
    let id4 = id.clone();
    rsx! {
        div {
            class: if active { "nav-item folder active" } else { "nav-item folder" },
            style: "padding-left:{pad}px",
            onclick: move |_| { app.filter.set(Filter::Folder(id2.clone())); app.search.set(String::new()); },
            span {
                class: "caret",
                onclick: move |e| { e.stop_propagation(); let v = !open(); open.set(v); },
                if children.is_empty() { " " } else if open() { "▾" } else { "▸" }
            }
            span { class: "folder-dot", style: "background:{color}" }
            span { class: "nav-label", "{folder.name}" }
            span { class: "nav-count", "{n}" }
            span { class: "folder-actions",
                button { class: "icon-btn tiny", title: "Sous-dossier", onclick: move |e| { e.stop_propagation(); app.modal.set(Some(Modal::NewFolder(Some(id3.clone())))); }, "＋" }
                button { class: "icon-btn tiny", title: "Renommer / couleur / supprimer", onclick: move |e| { e.stop_propagation(); app.modal.set(Some(Modal::RenameFolder(id4.clone()))); }, "…" }
            }
        }
        if open() {
            for c in children {
                FolderItem { key: "{c}", id: c.clone(), depth: depth + 1 }
            }
        }
    }
}

#[component]
fn NoteCard(meta: NoteMeta) -> Element {
    let mut app = use_context::<AppState>();
    let id = meta.id.clone();
    let folder = meta.folder.as_ref().map(|f| app.lib.read().folder_path(f)).unwrap_or_default();
    let accent = meta.accent.map(|c| format!("border-top: 4px solid {}", c.to_hex())).unwrap_or_default();
    let trashed = meta.trashed.is_some();
    let date = format_date(meta.modified);
    let (id_open, id_fav, id_move, id_trash, id_dup) = (id.clone(), id.clone(), id.clone(), id.clone(), id.clone());
    let fav = meta.favorite;
    rsx! {
        div { class: "card", style: "{accent}",
            onclick: move |_| { let id = id_open.clone(); async move { if !trashed { app.open_note(id).await; } } },
            div { class: "thumb",
                if meta.locked {
                    div { class: "thumb-locked", "🔒" }
                } else {
                    div { class: "thumb-svg", dangerous_inner_html: "{meta.thumbnail}" }
                }
                if meta.has_audio { span { class: "badge audio", title: "Contient un enregistrement", "🎙" } }
                if meta.page_count > 1 { span { class: "badge pages", "{meta.page_count} p." } }
            }
            div { class: "card-body",
                div { class: "card-title", "{meta.title}" }
                div { class: "card-meta", "{date}" }
                if !folder.is_empty() { div { class: "card-folder", "📁 {folder}" } }
            }
            div { class: "card-actions", onclick: move |e| e.stop_propagation(),
                if trashed {
                    button { class: "icon-btn small", title: "Restaurer", onclick: move |_| { let id = id_trash.clone(); async move { set_trashed(app, &id, false).await; } }, "↺" }
                } else {
                    button { class: if fav { "icon-btn small on" } else { "icon-btn small" }, title: "Favori", onclick: move |_| { let id = id_fav.clone(); async move { toggle_fav(app, &id).await; } }, if fav { "★" } else { "☆" } }
                    button { class: "icon-btn small", title: "Déplacer", onclick: move |_| app.modal.set(Some(Modal::MoveNote(id_move.clone()))), "📁" }
                    button { class: "icon-btn small", title: "Dupliquer", onclick: move |_| { let id = id_dup.clone(); async move { duplicate(app, &id).await; } }, "⧉" }
                    button { class: "icon-btn small", title: "Mettre à la corbeille", onclick: move |_| { let id = id_trash.clone(); async move { set_trashed(app, &id, true).await; } }, "🗑" }
                }
            }
        }
    }
}

pub async fn update_note(mut app: AppState, id: &str, f: impl FnOnce(&mut Note)) {
    if let Some(mut n) = platform::load_note(id).await {
        f(&mut n);
        let mut known: std::collections::BTreeSet<String> = n.assets.keys().cloned().collect();
        platform::save_note(&n, &mut known).await;
        app.lib.write().upsert_meta(n.meta());
        app.save_library().await;
    }
}

async fn toggle_fav(app: AppState, id: &str) {
    update_note(app, id, |n| n.favorite = !n.favorite).await;
}

async fn set_trashed(app: AppState, id: &str, t: bool) {
    let now = platform::now_ms();
    update_note(app, id, |n| n.trashed = if t { Some(now) } else { None }).await;
    app.toast(if t { "Note placée dans la corbeille" } else { "Note restaurée" });
}

async fn duplicate(mut app: AppState, id: &str) {
    if let Some(mut n) = platform::load_note(id).await {
        n.id = dowze_note_core::new_id();
        n.title = format!("{} (copie)", n.title);
        n.created = platform::now_ms();
        n.modified = n.created;
        let mut known = Default::default();
        platform::save_note(&n, &mut known).await;
        app.lib.write().upsert_meta(n.meta());
        app.save_library().await;
        app.toast("Note dupliquée");
    }
}

#[allow(dead_code)]
pub fn duration_label(ms: u64) -> String {
    format_duration(ms)
}
