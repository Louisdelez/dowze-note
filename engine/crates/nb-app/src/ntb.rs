//! Import et export `.ntb` (format d'échange Web/Desktop, crate `nb-ntb`) et, avec la fonction
//! `legacy-note`, import des anciennes notes iOS `.note`.

use nb_model::ids::{SiteId, Uuid};
use nb_model::note::{Note, NoteHeader};
use nb_model::op::Op;
use nb_store::NoteSummary;

use crate::store::{LibraryStore, NoteStore};
use crate::types::{id_of, new_uuid, Id};

/// Note importée, prête à être enregistrée.
pub struct Imported {
    pub summary: NoteSummary,
    pub ops: Vec<Op>,
    pub thumbnail: Option<Vec<u8>>,
    pub assets: Vec<Vec<u8>>,
}

fn summarize(id: Uuid, ops: &[Op], created_at: i64, fallback_title: &str) -> NoteSummary {
    let mut n = Note::new(NoteHeader { note_id: id, created_at, ..Default::default() }, SiteId(0));
    n.receive_all(ops.iter().cloned());
    let st = n.state();
    let title = st.metadata.title.value.trim().to_string();
    let now = crate::now_ms();
    let mut s = NoteSummary::new(id, Uuid(0), if title.is_empty() { fallback_title.to_string() } else { title }, created_at.max(1));
    s.updated_at = ops.iter().map(|o| o.client_time).max().unwrap_or(now);
    s.page_count = st.page_count() as u32;
    s
}

/// Lit un `.ntb`. La note reçoit un nouvel identifiant local (deux imports du même fichier
/// donnent deux notes).
pub fn read_ntb(bytes: &[u8], file_name: &str) -> Result<Imported, String> {
    let f = nb_ntb::read(bytes).map_err(|e| format!("{} ({e:?})", crate::i18n::t("import-ntb-unreadable")))?;
    let id = new_uuid();
    let title = file_name.trim_end_matches(".ntb");
    let summary = summarize(id, &f.ops, f.header.created_at, title);
    Ok(Imported { summary, ops: f.ops, thumbnail: f.thumbnail, assets: f.assets.into_values().collect() })
}

/// Importe une ancienne note iOS `.note`.
#[cfg(feature = "legacy-note")]
pub fn read_legacy_note(bytes: &[u8], file_name: &str) -> Result<Imported, String> {
    let n = nb_ntb::legacy::import_note(file_name, bytes, crate::now_ms()).map_err(|e| format!("{} ({e:?})", crate::i18n::t("import-legacy-unreadable")))?;
    let id = new_uuid();
    let mut summary = summarize(id, &n.ops, n.header.created_at, file_name.trim_end_matches(".note"));
    summary.legacy_note_id = n.header.legacy_note_id;
    Ok(Imported { summary, ops: n.ops, thumbnail: None, assets: n.assets.into_values().collect() })
}

/// Enregistre une note importée dans la bibliothèque (dossier courant) et son journal.
pub fn store_imported<S: LibraryStore + NoteStore>(lib: &mut crate::LibraryController<S>, imp: Imported) -> Result<Id, String> {
    let id = imp.summary.id;
    let ops = imp.ops;
    lib.store.append_ops(id, ops).map_err(|e| e.to_string())?;
    if let Some(png) = imp.thumbnail {
        let _ = lib.store.put_thumbnail(id, png, SiteId(0), 0);
    }
    lib.add_imported(imp.summary).map_err(|e| e.to_string())?;
    Ok(id_of(id))
}

/// Exporte une note ouverte en `.ntb`.
pub fn write_ntb(note: &Note, thumbnail: Option<Vec<u8>>) -> Result<Vec<u8>, String> {
    let h = note.header();
    let header = nb_ntb::codec::BundleHeader {
        note_id: h.note_id,
        legacy_note_id: h.legacy_note_id,
        editor_site: note.site().0,
        editor_user_id: None,
        created_at: h.created_at,
        creator_user_id: h.creator.clone(),
        schema_version: 0,
    };
    let mut f = nb_ntb::NtbFile::new(header, note.log().iter().cloned().collect());
    f.thumbnail = thumbnail;
    nb_ntb::write(&f).map_err(|e| format!("{} ({e:?})", crate::i18n::t("export-ntb-failed")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ntb_roundtrip_into_library() {
        let srv = crate::store::memory_server();
        let mut lib = crate::LibraryController::new(srv.client()).unwrap();
        let mut e = crate::EditorController::blank(SiteId(4));
        e.resize(800.0, 600.0);
        e.set_title("Exportée");
        e.add_page(None, 0.0);
        let bytes = write_ntb(&e.note, None).unwrap();
        let imp = read_ntb(&bytes, "x.ntb").unwrap();
        assert_eq!(imp.summary.title, "Exportée");
        assert_eq!(imp.summary.page_count, 2);
        let id = store_imported(&mut lib, imp).unwrap();
        let card = lib.view().notes.into_iter().find(|n| n.id == id).unwrap();
        assert_eq!(card.title, "Exportée");
        let n = NoteStore::open_note(&lib.store, crate::types::uuid_of(&id).unwrap(), SiteId(5)).unwrap();
        assert_eq!(n.state().page_count(), 2);
    }
}
