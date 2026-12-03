//! Fenêtres modales : papier, export, réglages, dossiers, cartes de
//! révision, transcription, pages, à propos.

use crate::platform::{self, format_duration, now_ms};
use crate::state::{AppState, Filter, Modal};
use dioxus::prelude::*;
use dowze_note_core::export::{self, safe_filename};
use dowze_note_core::study::{cards_from_text, Flashcard, Grade};
use dowze_note_core::{Color, Folder, Paper, PaperColor, PaperSize, PaperStyle};

#[component]
pub fn ModalHost() -> Element {
    let mut app = use_context::<AppState>();
    let Some(m) = app.modal.read().clone() else { return rsx! {} };
    let (title, body) = match m.clone() {
        Modal::Paper => ("Papier", rsx! { PaperModal {} }),
        Modal::Export => ("Exporter et partager", rsx! { ExportModal {} }),
        Modal::Settings => ("Réglages", rsx! { SettingsModal {} }),
        Modal::Flashcards => ("Cartes de révision", rsx! { FlashcardsModal {} }),
        Modal::NewFolder(parent) => ("Nouveau dossier", rsx! { FolderModal { id: None, parent } }),
        Modal::RenameFolder(id) => ("Dossier", rsx! { FolderModal { id: Some(id), parent: None } }),
        Modal::MoveNote(id) => ("Déplacer la note", rsx! { MoveModal { id } }),
        Modal::Transcript => ("Transcription", rsx! { TranscriptModal {} }),
        Modal::About => ("À propos de Dowze Note", rsx! { AboutModal {} }),
        Modal::Pages => ("Pages", rsx! { PagesModal {} }),
    };
    rsx! {
        div { class: "modal-backdrop", onclick: move |_| app.modal.set(None),
            div { class: "modal", onclick: move |e| e.stop_propagation(), onkeydown: move |e| e.stop_propagation(),
                div { class: "modal-head",
                    h2 { "{title}" }
                    button { class: "icon-btn", onclick: move |_| app.modal.set(None), "✕" }
                }
                div { class: "modal-body", {body} }
            }
        }
    }
}

// ---------------------------------------------------------------------------

#[component]
fn PaperModal() -> Element {
    let mut app = use_context::<AppState>();
    let in_note = app.note.read().is_some();
    let page_idx = *app.current_page.read();
    let current = app
        .note
        .read()
        .as_ref()
        .and_then(|n| n.pages.get(page_idx).map(|p| p.paper))
        .unwrap_or(app.lib.read().settings.default_paper);
    let mut paper = use_signal(|| current);
    let p = paper();
    let mut apply = move |scope: u8| {
        let pp = paper();
        match scope {
            0 => app.edit(move |n| {
                if let Some(pg) = n.pages.get_mut(page_idx) {
                    pg.paper = pp;
                    pg.height = pp.dimensions().1;
                }
            }),
            1 => app.edit(move |n| {
                for pg in &mut n.pages {
                    if pg.background.is_none() {
                        pg.paper = pp;
                        pg.height = pp.dimensions().1.max(pg.height.min(pp.dimensions().1 * 8.0));
                    }
                }
            }),
            _ => {
                app.lib.write().settings.default_paper = pp;
                spawn(async move { app.save_library().await });
                app.toast("Papier par défaut enregistré");
            }
        }
        app.modal.set(None);
    };
    rsx! {
        div { class: "paper-grid",
            for st in PaperStyle::ALL.iter().copied() {
                {
                    let preview = Paper { style: st, ..p };
                    let (w, h) = (300.0, 220.0);
                    let svg = preview.svg_background(w, h);
                    rsx! {
                        button {
                            class: if p.style == st { "paper-opt on" } else { "paper-opt" },
                            onclick: move |_| paper.write().style = st,
                            svg { view_box: "0 0 {w} {h}", g { dangerous_inner_html: "{svg}" } }
                            span { "{st.label()}" }
                        }
                    }
                }
            }
        }
        div { class: "row",
            span { class: "row-label", "Couleur" }
            div { class: "swatches",
                for c in PaperColor::ALL.iter().copied() {
                    button {
                        class: if p.color == c { "swatch paper on" } else { "swatch paper" },
                        style: "background:{c.fill().to_hex()}",
                        title: "{c.label()}",
                        onclick: move |_| paper.write().color = c,
                    }
                }
            }
        }
        div { class: "row",
            span { class: "row-label", "Format" }
            select {
                onchange: move |e| {
                    let s = PaperSize::ALL.iter().copied().find(|s| format!("{s:?}") == e.value()).unwrap_or(PaperSize::Letter);
                    paper.write().size = s;
                },
                for s in PaperSize::ALL.iter().copied() {
                    option { value: "{s:?}", selected: p.size == s, "{s.label()}" }
                }
            }
            label { class: "check", input { r#type: "checkbox", checked: p.landscape, onchange: move |e| paper.write().landscape = e.checked() } "Paysage" }
        }
        div { class: "row",
            span { class: "row-label", "Espacement" }
            input { r#type: "range", min: "0", max: "48", step: "1", value: "{p.spacing}", oninput: move |e| paper.write().spacing = e.value().parse().unwrap_or(0.0) }
            span { class: "hint", if p.spacing == 0.0 { "auto" } else { "" } }
        }
        div { class: "actions",
            if in_note {
                button { class: "btn", onclick: move |_| apply(0), "Page actuelle" }
                button { class: "btn", onclick: move |_| apply(1), "Toutes les pages" }
            }
            button { class: "btn primary", onclick: move |_| apply(2), "Définir par défaut" }
        }
    }
}

// ---------------------------------------------------------------------------

#[component]
fn ExportModal() -> Element {
    let app = use_context::<AppState>();
    let Some(note) = app.note.read().clone() else { return rsx! { p { "Aucune note ouverte." } } };
    let page_idx = *app.current_page.read();
    let rec_count = note.recordings.len();
    let n1 = note.clone();
    let n2 = note.clone();
    let n3 = note.clone();
    let n4 = note.clone();
    let n5 = note.clone();
    rsx! {
        div { class: "export-list",
            button { class: "export-opt", onclick: move |_| { let n = n1.clone(); async move {
                    app.toast("Création du PDF…");
                    let bytes = export::note_to_pdf(&n);
                    let msg = platform::save_file(&safe_filename(&n.title, "pdf"), "application/pdf", bytes).await;
                    app.toast(msg);
                } },
                b { "PDF" } span { "Toutes les pages, encre vectorielle, lisible partout." }
            }
            button { class: "export-opt", onclick: move |_| { let n = n2.clone(); async move {
                    match export::write_archive(&n) {
                        Ok(b) => { let msg = platform::save_file(&safe_filename(&n.title, "dowze-note"), "application/zip", b).await; app.toast(msg); }
                        Err(e) => app.toast(e.to_string()),
                    }
                } },
                b { "Note Dowze Note (.dowzenote)" } span { "Format natif modifiable, avec audio, images et PDF importés." }
            }
            button { class: "export-opt", onclick: move |_| { let n = n3.clone(); async move {
                    if let Some(p) = n.pages.get(page_idx) {
                        let svg = export::page_to_svg(&n, p);
                        let msg = platform::save_file(&safe_filename(&format!("{} p{}", n.title, page_idx + 1), "svg"), "image/svg+xml", svg.into_bytes()).await;
                        app.toast(msg);
                    }
                } },
                b { "Image SVG (page {page_idx + 1})" } span { "Page vectorielle pour l'intégrer ailleurs." }
            }
            button { class: "export-opt", onclick: move |_| { let n = n4.clone(); async move {
                    let md = export::note_to_markdown(&n);
                    let msg = platform::save_file(&safe_filename(&n.title, "md"), "text/markdown", md.into_bytes()).await;
                    app.toast(msg);
                } },
                b { "Texte (Markdown)" } span { "Zones de texte, transcriptions et cartes de révision." }
            }
            if rec_count > 0 {
                button { class: "export-opt", onclick: move |_| { let n = n5.clone(); async move {
                        for (i, r) in n.recordings.iter().enumerate() {
                            if let Some(a) = n.assets.get(&r.asset) {
                                let ext = dowze_note_core::export::archive::ext_for_mime(&a.mime);
                                let msg = platform::save_file(&safe_filename(&format!("{} audio {}", n.title, i + 1), ext), &a.mime, a.bytes()).await;
                                app.toast(msg);
                            }
                        }
                    } },
                    b { "Audio ({rec_count})" } span { "Fichiers son originaux, lisibles sans Dowze Note." }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------

#[component]
fn SettingsModal() -> Element {
    let mut app = use_context::<AppState>();
    let s = app.lib.read().settings.clone();
    let save = move || spawn(async move { app.save_library().await });
    #[cfg(not(target_arch = "wasm32"))]
    let data = platform::data_dir().display().to_string();
    #[cfg(target_arch = "wasm32")]
    let data = "IndexedDB du navigateur (hors ligne)".to_string();
    rsx! {
        div { class: "settings",
            h3 { "Écriture" }
            label { class: "check", input { r#type: "checkbox", checked: s.pen_only, onchange: move |e| { app.lib.write().settings.pen_only = e.checked(); save(); } }
                "Stylet uniquement (le doigt fait défiler, rejet de la paume)" }
            label { class: "check", input { r#type: "checkbox", checked: s.shape_hold_detection, onchange: move |e| { app.lib.write().settings.shape_hold_detection = e.checked(); save(); } }
                "Maintenir en fin de trait pour une forme parfaite" }
            div { class: "row", span { class: "row-label", "Lissage de l'dowze-note" }
                input { r#type: "range", min: "0", max: "0.9", step: "0.05", value: "{s.smoothing}", oninput: move |e| { app.lib.write().settings.smoothing = e.value().parse().unwrap_or(0.5); save(); } }
            }
            h3 { "Audio" }
            label { class: "check", input { r#type: "checkbox", checked: s.live_transcription, onchange: move |e| { app.lib.write().settings.live_transcription = e.checked(); save(); } }
                "Transcription en direct pendant l'enregistrement (si le système le permet)" }
            div { class: "row", span { class: "row-label", "Langue" }
                select { onchange: move |e| { app.lib.write().settings.language = e.value(); save(); },
                    for (code, label) in [("fr-FR", "Français (France)"), ("fr-CH", "Français (Suisse)"), ("de-CH", "Deutsch (Schweiz)"), ("de-DE", "Deutsch"), ("it-IT", "Italiano"), ("en-US", "English (US)"), ("en-GB", "English (UK)"), ("es-ES", "Español"), ("pt-PT", "Português")] {
                        option { value: code, selected: s.language == code, "{label}" }
                    }
                }
            }
            h3 { "Apparence" }
            div { class: "seg",
                button { class: if s.dark_mode.is_none() { "on" } else { "" }, onclick: move |_| { app.lib.write().settings.dark_mode = None; save(); }, "Système" }
                button { class: if s.dark_mode == Some(false) { "on" } else { "" }, onclick: move |_| { app.lib.write().settings.dark_mode = Some(false); save(); }, "Clair" }
                button { class: if s.dark_mode == Some(true) { "on" } else { "" }, onclick: move |_| { app.lib.write().settings.dark_mode = Some(true); save(); }, "Sombre" }
            }
            h3 { "Papier par défaut" }
            button { class: "btn", onclick: move |_| app.modal.set(Some(Modal::Paper)), "Choisir le papier…" }
            h3 { "Données" }
            p { class: "hint", "Emplacement : {data}" }
            p { class: "hint", "Tout reste sur cet appareil. Utilisez « Sauvegarder la bibliothèque » pour une copie complète (.dowzenotelib), à conserver sur un autre support." }
        }
    }
}

// ---------------------------------------------------------------------------

#[component]
fn FolderModal(id: Option<String>, parent: Option<String>) -> Element {
    let mut app = use_context::<AppState>();
    let existing = id.as_ref().and_then(|i| app.lib.read().folder(i).cloned());
    let mut name = use_signal(|| existing.as_ref().map(|f| f.name.clone()).unwrap_or_default());
    let mut color = use_signal(|| existing.as_ref().and_then(|f| f.color));
    let palette = [
        Color::rgb(0x1f, 0x5f, 0xd1),
        Color::rgb(0x0a, 0x9b, 0xd8),
        Color::rgb(0x2f, 0x9e, 0x44),
        Color::rgb(0xe8, 0x77, 0x1a),
        Color::rgb(0xd6, 0x2d, 0x2d),
        Color::rgb(0xd6, 0x3a, 0x8f),
        Color::rgb(0x7b, 0x3f, 0xd1),
        Color::rgb(0x8a, 0x94, 0xa6),
    ];
    let id_save = id.clone();
    let id_del = id.clone();
    rsx! {
        input { class: "text-input", placeholder: "Nom du dossier", value: "{name}", autofocus: true, oninput: move |e| name.set(e.value()) }
        div { class: "swatches",
            for c in palette {
                button { class: if color() == Some(c) { "swatch on" } else { "swatch" }, style: "background:{c.to_hex()}", onclick: move |_| color.set(Some(c)) }
            }
        }
        div { class: "actions",
            if let Some(fid) = id_del {
                button { class: "btn danger", onclick: move |_| {
                    app.lib.write().delete_folder(&fid);
                    if *app.filter.peek() == Filter::Folder(fid.clone()) { app.filter.set(Filter::All); }
                    spawn(async move { app.save_library().await });
                    app.modal.set(None);
                    app.toast("Dossier supprimé (ses notes sont conservées)");
                }, "Supprimer le dossier" }
            }
            button { class: "btn primary", onclick: move |_| {
                let nm = name().trim().to_string();
                if nm.is_empty() { return; }
                match &id_save {
                    Some(fid) => {
                        if let Some(f) = app.lib.write().folders.iter_mut().find(|f| &f.id == fid) { f.name = nm; f.color = color(); }
                    }
                    None => {
                        let mut f = Folder::new(nm, parent.clone(), now_ms());
                        f.color = color();
                        app.lib.write().folders.push(f);
                    }
                }
                spawn(async move { app.save_library().await });
                app.modal.set(None);
            }, "Enregistrer" }
        }
    }
}

#[component]
fn MoveModal(id: String) -> Element {
    let mut app = use_context::<AppState>();
    let folders: Vec<(String, String)> = {
        let lib = app.lib.read();
        let mut v: Vec<(String, String)> = lib.folders.iter().map(|f| (f.id.clone(), lib.folder_path(&f.id))).collect();
        v.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
        v
    };
    let id0 = id.clone();
    rsx! {
        div { class: "move-list",
            button { class: "move-opt", onclick: move |_| { let id = id0.clone(); async move {
                crate::ui::library::update_note(app, &id, |n| n.folder = None).await; app.modal.set(None);
            } }, "📄 Aucun dossier" }
            for (fid, path) in folders {
                button { class: "move-opt", onclick: { let id = id.clone(); move |_| { let id = id.clone(); let fid = fid.clone(); async move {
                    crate::ui::library::update_note(app, &id, move |n| n.folder = Some(fid)).await; app.modal.set(None);
                } } }, "📁 {path}" }
            }
        }
    }
}

// ---------------------------------------------------------------------------

#[component]
fn FlashcardsModal() -> Element {
    let app = use_context::<AppState>();
    let cards = app.note.read().as_ref().map(|n| n.flashcards.clone()).unwrap_or_default();
    let mut studying = use_signal(|| false);
    let mut revealed = use_signal(|| false);
    let mut front = use_signal(String::new);
    let mut back = use_signal(String::new);
    let now = now_ms();
    let due: Vec<Flashcard> = cards.iter().filter(|c| c.is_due(now)).cloned().collect();

    if studying() {
        let Some(card) = due.first().cloned() else {
            return rsx! {
                div { class: "study-done", "🎉 Toutes les cartes sont révisées pour l'instant." }
                div { class: "actions", button { class: "btn", onclick: move |_| studying.set(false), "Retour" } }
            };
        };
        let cid = card.id.clone();
        let grade = move |g: Grade| {
            let id = cid.clone();
            move |_| {
                let id = id.clone();
                app.edit_silent(move |n| if let Some(c) = n.flashcards.iter_mut().find(|c| c.id == id) { c.review(g, now_ms()) });
                revealed.set(false);
            }
        };
        return rsx! {
            div { class: "study",
                div { class: "study-count", "{due.len()} carte(s) à réviser" }
                div { class: "flash front", "{card.front}" }
                if revealed() {
                    div { class: "flash back", "{card.back}" }
                    div { class: "actions grades",
                        button { class: "btn danger", onclick: grade(Grade::Again), "À revoir" }
                        button { class: "btn", onclick: grade(Grade::Hard), "Difficile" }
                        button { class: "btn", onclick: grade(Grade::Good), "Bien" }
                        button { class: "btn primary", onclick: grade(Grade::Easy), "Facile" }
                    }
                } else {
                    div { class: "actions", button { class: "btn primary", onclick: move |_| revealed.set(true), "Afficher la réponse" } }
                }
                div { class: "actions", button { class: "btn ghost", onclick: move |_| studying.set(false), "Terminer" } }
            }
        };
    }

    rsx! {
        div { class: "actions",
            button { class: "btn primary", disabled: due.is_empty(), onclick: move |_| studying.set(true), "Réviser ({due.len()})" }
            button { class: "btn", title: "Crée des cartes à partir des lignes « terme : définition » ou « question ? réponse » des zones de texte et transcriptions",
                onclick: move |_| {
                    let text = app.note.peek().as_ref().map(dowze_note_core::search::note_plain_text).unwrap_or_default();
                    let new = cards_from_text(&text);
                    let k = new.len();
                    app.edit_silent(move |n| {
                        for c in new { if !n.flashcards.iter().any(|x| x.front == c.front) { n.flashcards.push(c); } }
                    });
                    app.toast(format!("{k} carte(s) trouvée(s) dans le texte"));
                }, "Générer depuis le texte" }
        }
        div { class: "card-new",
            input { class: "text-input", placeholder: "Recto (question, terme)", value: "{front}", oninput: move |e| front.set(e.value()) }
            input { class: "text-input", placeholder: "Verso (réponse, définition)", value: "{back}", oninput: move |e| back.set(e.value()) }
            button { class: "btn", onclick: move |_| {
                let (f, b) = (front().trim().to_string(), back().trim().to_string());
                if f.is_empty() || b.is_empty() { return; }
                app.edit_silent(move |n| n.flashcards.push(Flashcard::new(f, b)));
                front.set(String::new());
                back.set(String::new());
            }, "Ajouter" }
        }
        div { class: "card-list",
            for c in cards {
                div { class: "card-row", key: "{c.id}",
                    div { class: "card-q", "{c.front}" }
                    div { class: "card-a", "{c.back}" }
                    button { class: "icon-btn small", onclick: { let id = c.id.clone(); move |_| { let id = id.clone(); app.edit_silent(move |n| n.flashcards.retain(|x| x.id != id)); } }, "✕" }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------

#[component]
fn TranscriptModal() -> Element {
    let mut app = use_context::<AppState>();
    let recs = app.note.read().as_ref().map(|n| n.recordings.clone()).unwrap_or_default();
    rsx! {
        div { class: "transcript",
            for r in recs {
                div { class: "tr-rec", key: "{r.id}",
                    h3 { "{r.title} — {format_duration(r.duration_ms as u64)}" }
                    if r.transcript.is_empty() { p { class: "hint", "Pas de transcription pour cet enregistrement." } }
                    for seg in r.transcript.clone() {
                        div { class: "tr-seg",
                            onclick: { let rid = r.id.clone(); move |_| { crate::ui::audio::seek_to(app, &rid, seg.start_ms as f64 + 1500.0); } },
                            span { class: "tr-time", "{format_duration(seg.start_ms as u64)}" }
                            span { "{seg.text}" }
                        }
                    }
                    div { class: "actions",
                        button { class: "btn ghost small", onclick: { let rid = r.id.clone(); move |_| {
                            let rid = rid.clone();
                            app.edit_silent(move |n| {
                                let text = n.recordings.iter().find(|x| x.id == rid).map(|x| x.transcript_text()).unwrap_or_default();
                                if text.is_empty() { return; }
                                let mut tb = dowze_note_core::TextBox::new(48.0, 60.0);
                                tb.rect.w = 516.0;
                                tb.text = text;
                                let lines = dowze_note_core::export::pdf::wrap_text(&tb.text, tb.font_size, tb.rect.w).len() as f32;
                                tb.rect.h = lines * tb.font_size * 1.3 + 12.0;
                                let mut page = dowze_note_core::Page::new(n.pages.last().map(|p| p.paper).unwrap_or_default());
                                page.elements.push(dowze_note_core::Element::Text(tb));
                                n.pages.push(page);
                            });
                            app.toast("Transcription ajoutée sur une nouvelle page");
                        } }, "Insérer dans la note" }
                        button { class: "btn ghost small danger", onclick: { let rid = r.id.clone(); move |_| {
                            let rid = rid.clone();
                            crate::platform::player_close();
                            app.player.write().recording = None;
                            app.edit_silent(move |n| { n.recordings.retain(|x| x.id != rid); n.gc_assets(); });
                        } }, "Supprimer l'enregistrement" }
                    }
                }
            }
        }
    }
}

#[component]
fn PagesModal() -> Element {
    let mut app = use_context::<AppState>();
    let pages: Vec<(String, bool, usize)> =
        app.note.read().as_ref().map(|n| n.pages.iter().map(|p| (p.id.clone(), p.bookmarked, p.elements.len())).collect()).unwrap_or_default();
    let total = pages.len();
    rsx! {
        div { class: "pages-list",
            for (i, (id, bm, count)) in pages.into_iter().enumerate() {
                div { class: "page-row", key: "{id}",
                    button { class: "link", onclick: move |_| {
                        app.modal.set(None);
                        document::eval(&format!("const e = document.getElementById('page-{i}'); if (e) e.scrollIntoView({{block:'start'}}); return 0;"));
                    }, "Page {i + 1}" }
                    span { class: "hint", "{count} élément(s)" }
                    button { class: if bm { "icon-btn small on" } else { "icon-btn small" }, title: "Marque-page", onclick: move |_| app.edit_silent(move |n| { let b = !n.pages[i].bookmarked; n.pages[i].bookmarked = b; }), if bm { "🔖" } else { "🏷" } }
                    button { class: "icon-btn small", title: "Monter", disabled: i == 0, onclick: move |_| app.edit(move |n| n.pages.swap(i, i - 1)), "↑" }
                    button { class: "icon-btn small", title: "Descendre", disabled: i + 1 >= total, onclick: move |_| app.edit(move |n| n.pages.swap(i, i + 1)), "↓" }
                    button { class: "icon-btn small", title: "Dupliquer", onclick: move |_| app.edit(move |n| {
                        let mut p = n.pages[i].clone();
                        p.id = dowze_note_core::new_id();
                        p.elements = p.elements.into_iter().map(dowze_note_core::lasso::reid).collect();
                        n.pages.insert(i + 1, p);
                    }), "⧉" }
                    button { class: "icon-btn small", title: "Insérer une page après", onclick: move |_| app.edit(move |n| { let paper = n.pages[i].paper; n.pages.insert(i + 1, dowze_note_core::Page::new(paper)); }), "＋" }
                    button { class: "icon-btn small danger", title: "Supprimer", disabled: total <= 1, onclick: move |_| app.edit(move |n| { n.pages.remove(i); n.gc_assets(); }), "🗑" }
                }
            }
        }
    }
}

#[component]
fn AboutModal() -> Element {
    rsx! {
        div { class: "about",
            p { b { "Dowze Note" } " — prise de notes manuscrites, audio et PDF. Écrit en Rust (Dioxus), une seule base de code pour macOS, Windows, Linux, Android, iOS, le Web et la PWA." }
            p { "Fonctions : stylos à pression (plume, bille, crayon, calligraphie), surligneur, gomme partielle, lasso, formes, texte, images, import et annotation de PDF, papiers et formats, enregistrement audio relié à l'écriture avec relecture, transcription, cartes de révision, recherche, dossiers, corbeille, exports PDF / SVG / Markdown / .dowzenote, import de notes Notability (.note, .ntb)." }
            p { class: "hint", "Projet indépendant, sans lien avec Ginger Labs. Vos données restent sur votre appareil." }
            p { class: "hint", "Version {env!(\"CARGO_PKG_VERSION\")}" }
        }
    }
}
