//! Fichiers : dossiers du conteneur, import (Fichiers, glisser-déposer, « Ouvrir dans »),
//! export (partage, sélecteur de documents).
//!
//! * `Library/Application Support/Dowze Note/dowze-note.sqlite` : bibliothèque (`nb-store`) ;
//! * `Documents/` : visible dans l'app Fichiers (`UIFileSharingEnabled`,
//!   `LSSupportsOpeningDocumentsInPlace`) ; on y dépose les exports demandés ;
//! * `tmp/Exports/` : fichiers temporaires pour le partage et le glisser-déposer ;
//! * `Library/Application Support/Dowze Note/Audio/` : segments d'enregistrement.

use dowze_note_ios_core::l10n::tk;
use std::path::{Path, PathBuf};

use nb_app::store::NoteStore;
use nb_app::types::uuid_of;
use objc2_foundation::NSURL;

use crate::app::state;

fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

pub fn support_dir() -> PathBuf {
    home().join("Library/Application Support/Dowze Note")
}

pub fn documents_dir() -> PathBuf {
    home().join("Documents")
}

pub fn exports_dir() -> PathBuf {
    std::env::temp_dir().join("Exports")
}

pub fn audio_dir() -> PathBuf {
    support_dir().join("Audio")
}

pub fn database_path() -> PathBuf {
    support_dir().join("dowze-note.sqlite")
}

pub fn ensure_dirs() {
    for d in [support_dir(), documents_dir(), exports_dir(), audio_dir()] {
        if let Err(e) = std::fs::create_dir_all(&d) {
            log::warn!("dowze-note: dossier {} : {e}", d.display());
        }
    }
}

use dowze_note_ios_core::formats::{import_kind, ImportKind};

/// Importe des octets comme nouvelle note ; renvoie l'identifiant.
pub fn import_bytes(bytes: Vec<u8>, name: &str) -> Result<String, String> {
    let kind = import_kind(name).ok_or_else(|| dowze_note_ios_core::l10n::t_args("ios-files-unsupported", &[("name", name.into())]))?;
    let r = state::with(|a| match kind {
        ImportKind::Pdf => a.pdf.import_as_note(&mut a.core.lib, bytes, name),
        ImportKind::Ntb => nb_app::ntb::read_ntb(&bytes, name).and_then(|imp| nb_app::ntb::store_imported(&mut a.core.lib, imp)),
        ImportKind::LegacyNote => Err(tk("ios-files-notes-note-ne-sont-pas").to_owned()),
        _ => Err(dowze_note_ios_core::l10n::t_args("ios-files-not-a-note", &[("name", name.into())])),
    })
    .unwrap_or_else(|| Err(tk("ios-common-application-non-prete").into()));
    state::notify_library();
    r
}

/// Importe un fichier désigné par une URL (Fichiers, « Ouvrir dans », glisser-déposer). Les
/// URL extérieures au conteneur sont à portée de sécurité : accès ouvert le temps de la
/// lecture. `in_place` : le fichier reste où il est (on le lit, on ne le déplace pas).
pub fn import_url(url: &NSURL, in_place: bool) -> Result<String, String> {
    let path = url.path().map(|p| p.to_string()).ok_or(tk("ios-files-url-sans-chemin"))?;
    let scoped = unsafe { url.startAccessingSecurityScopedResource() };
    let bytes = std::fs::read(&path).map_err(|e| format!("{path} : {e}"));
    if scoped {
        unsafe { url.stopAccessingSecurityScopedResource() };
    }
    let name = Path::new(&path).file_name().and_then(|n| n.to_str()).unwrap_or("Document").to_owned();
    let _ = in_place;
    import_bytes(bytes?, &name)
}

/// Format d'export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    Ntb,
    Pdf,
}

fn safe_name(title: &str) -> String {
    let t: String = title.chars().map(|c| if matches!(c, '/' | ':' | '\\' | '\0') { '-' } else { c }).collect();
    let t = t.trim();
    if t.is_empty() {
        "Note".to_owned()
    } else {
        t.chars().take(120).collect()
    }
}

/// Exporte une note dans `tmp/Exports` (partage, glisser-déposer, sélecteur d'export).
pub fn export_note(id: &str, fmt: ExportFormat) -> Result<PathBuf, String> {
    let uuid = uuid_of(id).ok_or(tk("ios-files-identifiant-invalide"))?;
    let out = state::with(|a| -> Result<(String, Vec<u8>), String> {
        // Une note ouverte est exportée depuis son éditeur (journal à jour), sinon relue.
        let opened = a.core.editors.values_mut().find(|e| e.note_id == uuid);
        let note = match opened {
            Some(e) => {
                e.flush(&a.core.lib.store);
                e.note.clone()
            }
            None => {
                let site = NoteStore::allocate_site(&a.core.lib.store);
                NoteStore::open_note(&a.core.lib.store, uuid, site).map_err(|e| e.to_string())?
            }
        };
        let title = note.state().metadata.title.value.clone();
        let bytes = match fmt {
            ExportFormat::Ntb => nb_app::ntb::write_ntb(&note, None)?,
            ExportFormat::Pdf => {
                a.pdf.load_note_assets(note.state(), &a.core.lib.store);
                a.pdf.export(note.state())?
            }
        };
        Ok((title, bytes))
    })
    .unwrap_or_else(|| Err(tk("ios-common-application-non-prete").into()))?;
    let ext = match fmt {
        ExportFormat::Ntb => "ntb",
        ExportFormat::Pdf => "pdf",
    };
    std::fs::create_dir_all(exports_dir()).map_err(|e| e.to_string())?;
    let path = exports_dir().join(format!("{}.{ext}", safe_name(&out.0)));
    std::fs::write(&path, out.1).map_err(|e| e.to_string())?;
    Ok(path)
}

/// URL de fichier.
pub fn file_url(p: &Path) -> objc2::rc::Retained<NSURL> {
    NSURL::fileURLWithPath(&objc2_foundation::NSString::from_str(&p.to_string_lossy()))
}

/// Ouvre la note `id` le temps de `f(panneau)` (import d'images ou de cartes sans note ouverte).
fn with_note<R>(id: &str, f: impl FnOnce(u64) -> R) -> Result<R, String> {
    match state::dispatch(nb_app::api::Command::OpenNote { id: id.to_owned() }) {
        nb_app::api::Reply::Opened { handle } => {
            let r = f(handle);
            state::dispatch(nb_app::api::Command::CloseNote { handle });
            Ok(r)
        }
        nb_app::api::Reply::Error { message } => Err(message),
        _ => Err(tk("ios-files-note-introuvable").into()),
    }
}

fn reply_result(r: nb_app::api::Reply) -> Result<(), String> {
    match r {
        nb_app::api::Reply::Error { message } => Err(message),
        _ => Ok(()),
    }
}

fn new_note() -> Result<String, String> {
    match state::dispatch(nb_app::api::Command::CreateNote) {
        nb_app::api::Reply::Created { id } => Ok(id),
        nb_app::api::Reply::Error { message } => Err(message),
        _ => Err(tk("ios-files-creation-impossible").into()),
    }
}

/// Importe n'importe quel fichier reconnu : note (`.ntb`, PDF, `.note`), images (dans la note
/// ouverte `handle`, sinon une nouvelle note, une page par image), cartes d'étude (TXT, CSV,
/// `.apkg` : paquet de la note ouverte, sinon d'une nouvelle note ; limite de 3 000 cartes),
/// archive de bibliothèque (restaurée, notes déjà présentes ignorées).
pub fn import_any(bytes: Vec<u8>, name: &str, handle: Option<u64>) -> Result<(), String> {
    let kind = import_kind(name).ok_or_else(|| dowze_note_ios_core::l10n::t_args("ios-files-unsupported", &[("name", name.into())]))?;
    let r = match kind {
        ImportKind::Ntb | ImportKind::Pdf | ImportKind::LegacyNote => import_bytes(bytes, name).map(|_| ()),
        ImportKind::Image => {
            let cmd = nb_app::commands::EditCommand::ImportImagesAsPages { files: vec![(name.to_owned(), bytes)], after: None };
            match handle {
                Some(h) => reply_result(state::edit(h, cmd)),
                None => new_note().and_then(|id| with_note(&id, move |h| reply_result(state::edit(h, cmd)))?),
            }
        }
        ImportKind::StudyDeck => {
            let deck = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name).to_owned();
            let cmd = nb_app::commands::EditCommand::StudyImport { deck_name: deck, file_name: name.to_owned(), bytes, limit: Some(nb_app::formats::FREE_IMPORT_CARD_LIMIT as u32) };
            match handle {
                Some(h) => reply_result(state::edit(h, cmd)),
                None => new_note().and_then(|id| with_note(&id, move |h| reply_result(state::edit(h, cmd)))?),
            }
        }
        ImportKind::LibraryArchive => match state::dispatch(nb_app::api::Command::RestoreLibrary { bytes, skip_existing: true }) {
            nb_app::api::Reply::Restored(_) => Ok(()),
            r => reply_result(r),
        },
    };
    state::notify_library();
    r
}

/// Comme [`import_any`] pour une URL (Fichiers, « Ouvrir dans »), accès sécurisé compris.
pub fn import_any_url(url: &NSURL, handle: Option<u64>) -> Result<(), String> {
    let path = url.path().map(|p| p.to_string()).ok_or(tk("ios-files-url-sans-chemin"))?;
    let scoped = unsafe { url.startAccessingSecurityScopedResource() };
    let bytes = std::fs::read(&path).map_err(|e| format!("{path} : {e}"));
    if scoped {
        unsafe { url.stopAccessingSecurityScopedResource() };
    }
    let name = Path::new(&path).file_name().and_then(|n| n.to_str()).unwrap_or("Document").to_owned();
    import_any(bytes?, &name, handle)
}

/// Espace libre (Mo) du volume de l'app (`NSFileSystemFreeSize`) — API à raison requise
/// (`E174.1` dans `PrivacyInfo.xcprivacy` : vérifier la place avant d'écrire un gros fichier).
pub fn free_disk_mb() -> Option<u64> {
    let fm = objc2_foundation::NSFileManager::defaultManager();
    let path = objc2_foundation::NSString::from_str(&support_dir().to_string_lossy());
    let attrs = fm.attributesOfFileSystemForPath_error(&path).ok()?;
    let v = attrs.objectForKey(unsafe { objc2_foundation::NSFileSystemFreeSize })?;
    let n = v.downcast_ref::<objc2_foundation::NSNumber>()?;
    Some(n.as_u64() / (1024 * 1024))
}
