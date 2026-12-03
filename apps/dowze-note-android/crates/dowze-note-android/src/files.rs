//! Import, export and share through the Storage Access Framework (no file paths: documents
//! are `content://` URIs read and written through file descriptors).

use nb_app::store::NoteStore;
use nb_app::types::uuid_of;

use crate::app::app;

fn is_image(name: &str) -> bool {
    matches!(dowze_note_android_core::mime::extension(name).as_deref(), Some("png" | "jpg" | "jpeg" | "gif" | "webp"))
}

/// Picker → import (PDF, .ntb, images).
pub fn import() {
    let r = crate::pick_documents(dowze_note_android_core::mime::IMPORT_TYPES, true, import_uris);
    if let Err(e) = r {
        if let Some(a) = app() {
            a.borrow_mut().error("Import impossible", &e);
        }
    }
}

/// Imports documents given by URI (picker, "Open with", share sheet).
pub fn import_uris(uris: Vec<String>) {
    if uris.is_empty() {
        return;
    }
    let Some(w) = app() else { return };
    let mut images = Vec::new();
    let mut last = None;
    for uri in uris {
        let (name, bytes) = match crate::read_document(&uri) {
            Ok(v) => v,
            Err(e) => {
                w.borrow_mut().error("Lecture impossible", &format!("{uri} : {e}"));
                continue;
            }
        };
        if is_image(&name) {
            images.push((bytes, name));
            continue;
        }
        let ext = dowze_note_android_core::mime::extension(&name).unwrap_or_default();
        let mut win = w.borrow_mut();
        // A PDF without extension (downloads): sniff the header.
        let res = match ext.as_str() {
            "ntb" => nb_app::ntb::read_ntb(&bytes, &name).and_then(|imp| nb_app::ntb::store_imported(&mut win.lib, imp)),
            _ if ext == "pdf" || bytes.starts_with(b"%PDF") => {
                let pdf = win.pdf.clone();
                pdf.import_as_note(&mut win.lib, bytes, &name)
            }
            "note" => Err("Import .note : fonction legacy-note non compilée pour Android".into()),
            _ => Err(format!("Format non pris en charge : {name}")),
        };
        match res {
            Ok(id) => last = Some(id),
            Err(e) => win.error(&format!("Import de « {name} » impossible"), &e),
        }
    }
    let mut win = w.borrow_mut();
    if !images.is_empty() {
        match nb_app::images::import_images_as_note(&mut win.lib, &images) {
            Ok(_) => win.toast("Images importées (une page par image)"),
            Err(e) => win.error("Import des images impossible", &e),
        }
    }
    win.push_library();
    if last.is_some() {
        win.toast("Note importée");
    }
}

/// Bytes of a note in `format` (`pdf`, `ntb`), and a file name.
fn export_bytes(id: Option<&str>, format: &str) -> Result<(String, Vec<u8>), String> {
    let w = app().ok_or("application absente")?;
    let mut win = w.borrow_mut();
    let open_id = win.pane.as_ref().map(|p| nb_app::types::id_of(p.ed.note_id));
    let note = match id.filter(|i| !i.is_empty() && Some(i.to_string()) != open_id) {
        Some(i) => {
            let u = uuid_of(i).ok_or("identifiant invalide")?;
            let site = NoteStore::allocate_site(&win.lib.store);
            NoteStore::open_note(&win.lib.store, u, site).map_err(|e| e.to_string())?
        }
        None => {
            let crate::app::App { pane, lib, .. } = &mut *win;
            let p = pane.as_mut().ok_or("aucune note ouverte")?;
            p.ed.flush(&lib.store);
            let mut n = nb_model::note::Note::new(p.ed.note.header().clone(), p.ed.note.site());
            n.receive_all(p.ed.note.log().iter().cloned());
            n
        }
    };
    let title = note.state().metadata.title.value.clone();
    let title = if title.trim().is_empty() { "Note".to_string() } else { title };
    let (ext, bytes) = match format {
        "ntb" => ("ntb", nb_app::ntb::write_ntb(&note, None)?),
        _ => {
            win.pdf.load_note_assets(note.state(), &win.lib.store);
            ("pdf", win.pdf.export(note.state())?)
        }
    };
    Ok((format!("{title}.{ext}"), bytes))
}

/// "Export…": the system asks where to save, then the document is written.
pub fn export(id: Option<String>, format: &str) {
    let (name, bytes) = match export_bytes(id.as_deref(), format) {
        Ok(v) => v,
        Err(e) => {
            if let Some(a) = app() {
                a.borrow_mut().error("Export impossible", &e);
            }
            return;
        }
    };
    let mime = dowze_note_android_core::mime::of_extension(format);
    let shown = name.clone();
    let r = crate::create_document(&name, mime, move |uri| {
        let Some(uri) = uri else { return };
        let msg = match crate::write_document(&uri, &bytes) {
            Ok(()) => format!("Exporté : {}", shown),
            Err(e) => format!("Écriture impossible : {e}"),
        };
        if let Some(a) = app() {
            a.borrow_mut().toast(&msg);
        }
    });
    if let Err(e) = r {
        if let Some(a) = app() {
            a.borrow_mut().error("Export impossible", &e);
        }
    }
}

/// Share sheet with the exported document.
pub fn share(id: Option<String>, format: &str) {
    let r = export_bytes(id.as_deref(), format).and_then(|(name, bytes)| {
        let cache = app().map(|a| a.borrow().cache_dir.clone()).unwrap_or_default();
        crate::share_bytes(&name, &bytes, &cache)
    });
    if let Err(e) = r {
        if let Some(a) = app() {
            a.borrow_mut().error("Partage impossible", &e);
        }
    }
}
