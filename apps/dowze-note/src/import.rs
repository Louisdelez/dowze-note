//! Import de fichiers choisis par l'utilisateur (bibliothèque ou note ouverte).

use crate::platform;
use crate::state::AppState;
use dioxus::prelude::*;
use dowze_note_core::{new_id, Element, Note};
use dowze_note_import::FileKind;

/// Lit les octets des fichiers d'un événement `onchange` d'un `<input type=file>`.
pub async fn read_files(e: &FormEvent) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for f in e.files() {
        let name = f.name();
        if let Ok(b) = f.read_bytes().await {
            out.push((name, b.to_vec()));
        }
    }
    out
}

fn base_name(name: &str) -> String {
    let n = name.rsplit(['/', '\\']).next().unwrap_or(name);
    match n.rfind('.') {
        Some(i) if i > 0 => n[..i].to_string(),
        _ => n.to_string(),
    }
}

/// Importe des fichiers dans la bibliothèque (une note par fichier).
pub async fn import_into_library(mut app: AppState, files: Vec<(String, Vec<u8>)>) {
    let now = platform::now_ms();
    let mut last: Option<Note> = None;
    let mut count = 0;
    for (name, bytes) in files {
        app.toast(format!("Import de « {name} »…"));
        platform::sleep_ms(30).await; // laisse l'interface se rafraîchir
        let kind = dowze_note_import::detect(&name, &bytes);
        let result: Result<Vec<Note>, String> = match kind {
            FileKind::Pdf => dowze_note_import::pdf::note_from_pdf(&name, &bytes, now).map(|n| vec![n]).map_err(|e| e.to_string()),
            FileKind::Image => {
                let paper = app.lib.peek().settings.default_paper;
                let mut note = Note::new(base_name(&name), paper, now);
                match dowze_note_import::image::image_element(&name, &bytes, 48.0, 72.0, note.pages[0].width() - 96.0) {
                    Some((asset, el)) => {
                        note.add_asset(asset);
                        note.pages[0].elements.push(Element::Image(el));
                        Ok(vec![note])
                    }
                    None => Err("image non reconnue".into()),
                }
            }
            FileKind::DowzeNoteArchive => match dowze_note_core::export::read_archive(&bytes) {
                Ok((lib, notes)) => {
                    if let Some(l) = lib {
                        let mut cur = app.lib.write();
                        for f in l.folders {
                            if cur.folder(&f.id).is_none() {
                                cur.folders.push(f);
                            }
                        }
                    }
                    Ok(notes)
                }
                Err(e) => Err(e.to_string()),
            },
            FileKind::NotabilityNote | FileKind::NotabilityNtb => {
                dowze_note_import::import_any_notability(&name, &bytes, now).map(|n| vec![n]).map_err(|e| e.to_string())
            }
            FileKind::Unknown => Err("type de fichier inconnu".into()),
        };
        match result {
            Ok(notes) => {
                for mut n in notes {
                    if app.lib.peek().notes.iter().any(|m| m.id == n.id) {
                        n.id = new_id();
                    }
                    if n.title.trim().is_empty() {
                        n.title = base_name(&name);
                    }
                    if let crate::state::Filter::Folder(f) = &*app.filter.peek() {
                        if n.folder.is_none() {
                            n.folder = Some(f.clone());
                        }
                    }
                    let mut known = Default::default();
                    platform::save_note(&n, &mut known).await;
                    app.lib.write().upsert_meta(n.meta());
                    count += 1;
                    last = Some(n);
                }
            }
            Err(e) => app.toast(format!("« {name} » : {e}")),
        }
    }
    app.save_library().await;
    if count == 1 {
        if let Some(n) = last {
            app.open_note(n.id).await;
        }
    } else if count > 1 {
        app.toast(format!("{count} notes importées"));
    }
}

/// Insère des fichiers dans la note ouverte : images sur la page courante,
/// pages d'un PDF à la suite.
pub async fn insert_into_note(app: AppState, files: Vec<(String, Vec<u8>)>) {
    let page_idx = *app.current_page.peek();
    for (name, bytes) in files {
        match dowze_note_import::detect(&name, &bytes) {
            FileKind::Image => {
                let (w, y) = {
                    let n = app.note.peek();
                    let p = n.as_ref().and_then(|n| n.pages.get(page_idx));
                    (p.map(|p| p.width()).unwrap_or(612.0), 96.0)
                };
                if let Some((asset, mut el)) = dowze_note_import::image::image_element(&name, &bytes, 48.0, y, w - 96.0) {
                    el.created = platform::now_ms();
                    app.edit(move |n| {
                        n.add_asset(asset);
                        if let Some(p) = n.pages.get_mut(page_idx) {
                            p.elements.push(Element::Image(el));
                        }
                    });
                }
            }
            FileKind::Pdf => {
                app.toast(format!("Rendu des pages de « {name} »…"));
                platform::sleep_ms(30).await;
                match dowze_note_import::pdf::render_pages(&bytes, 2.0, |_, _| {}) {
                    Ok(r) => {
                        let pages = dowze_note_import::pdf::pages_from_rendered(&name, r);
                        let k = pages.len();
                        app.edit(move |n| {
                            let mut at = (page_idx + 1).min(n.pages.len());
                            for (page, asset) in pages {
                                n.add_asset(asset);
                                n.pages.insert(at, page);
                                at += 1;
                            }
                        });
                        app.toast(format!("{k} page(s) insérée(s)"));
                    }
                    Err(e) => app.toast(e.to_string()),
                }
            }
            _ => app.toast(format!("« {name} » ne peut pas être inséré dans une note")),
        }
    }
}
