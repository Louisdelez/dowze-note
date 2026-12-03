//! Archive de bibliothèque (sauvegarde complète) et restauration.
//!
//! Une archive est un ZIP :
//!
//! * `library.json` : format, date, espaces, organiseurs, résumés de notes, flux audio, journal
//!   de révisions d'étude par note ;
//! * `notes/<uuid>.ntb` : chaque note au format `.ntb` (journal disponible, assets référencés,
//!   vignette), lisible par tout lecteur `.ntb`, avec deux entrées privées pour une
//!   restauration sans perte : `dowze-note/snapshot` (instantané local s'il existe, le journal ayant
//!   pu être compacté) et `dowze-note/ops` (journal natif après l'instantané, ops d'étude comprises,
//!   qui n'ont pas d'équivalent `.ntb`) ;
//! * `audio/<uuid>` : flux audio bruts pas encore convertis en asset.
//!
//! La restauration recrée tout dans un `Store` ; une note dont l'identifiant existe déjà est
//! restaurée sous un nouvel identifiant (copie), ou ignorée selon [`RestoreOptions`]. Les ops
//! restaurées sont marquées « à envoyer » : le serveur ignore les doublons.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read, Write};

use nb_model::codec::{decode_ops, encode_ops};
use nb_model::entities::EntityBody;
use nb_model::ids::{AssetHash, SiteId, Uuid};
use nb_model::note::Note;
use nb_model::state::NoteState;
use nb_model::study::Review;
use nb_store::{AudioStream, NoteFilter, NoteId, NoteSummary, Organizer, SnapshotRecord, Store, StoreError, Thumbnail, TrashFilter, UploadState, Workspace};
use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::archive::{self, NtbFile};
use crate::codec::BundleHeader;

/// Version du format d'archive.
pub const LIBRARY_FORMAT: u32 = 1;
const SNAPSHOT_ENTRY: &str = "dowze-note/snapshot";
const OPS_ENTRY: &str = "dowze-note/ops";

/// `library.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LibraryManifest {
    /// Version du format.
    pub format: u32,
    /// Date d'export (ms Unix).
    pub exported_at: i64,
    /// Espaces de travail.
    pub workspaces: Vec<Workspace>,
    /// Dossiers, sujets, séparateurs.
    pub organizers: Vec<Organizer>,
    /// Notes (corbeille comprise).
    pub notes: Vec<NoteSummary>,
    /// Flux audio bruts.
    pub audio: Vec<AudioStream>,
    /// Révisions d'étude par note.
    pub reviews: BTreeMap<String, Vec<Review>>,
}

/// Erreur d'archive.
#[derive(Debug)]
pub enum LibraryError {
    /// Stockage.
    Store(StoreError),
    /// ZIP, `.ntb` ou JSON.
    Format(String),
}

impl core::fmt::Display for LibraryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            LibraryError::Store(e) => write!(f, "{e}"),
            LibraryError::Format(e) => write!(f, "archive illisible : {e}"),
        }
    }
}

impl std::error::Error for LibraryError {}

impl From<StoreError> for LibraryError {
    fn from(e: StoreError) -> Self {
        LibraryError::Store(e)
    }
}

fn fmt_err(e: impl core::fmt::Display) -> LibraryError {
    LibraryError::Format(e.to_string())
}

/// Assets référencés par l'état d'une note (images, PDF, enregistrements, images de cartes).
pub fn referenced_assets(state: &NoteState) -> BTreeSet<AssetHash> {
    let mut out = BTreeSet::new();
    for p in state.pages() {
        if let Some(pdf) = &p.props.background.value.pdf {
            out.insert(pdf.meta.hash);
        }
    }
    for e in state.entities.values() {
        match &e.body {
            EntityBody::Block(b) => out.extend(b.state.image.value.as_ref().map(|i| i.meta.hash)),
            EntityBody::Recording(r) => {
                out.insert(r.asset.value.hash);
            }
            EntityBody::Card(c) => out.extend([c.front.value.image, c.back.value.image].into_iter().flatten()),
            _ => {}
        }
    }
    out.remove(&AssetHash::default());
    out
}

/// Exporte toute la bibliothèque de `store`.
pub fn export_library(store: &dyn Store, now: i64) -> Result<Vec<u8>, LibraryError> {
    let notes = store.list_notes(&NoteFilter { trash: TrashFilter::All, ..Default::default() }, Default::default())?;
    let mut manifest = LibraryManifest {
        format: LIBRARY_FORMAT,
        exported_at: now,
        workspaces: store.workspaces()?,
        organizers: store.organizers(None)?,
        notes: notes.clone(),
        audio: store.audio_streams(None)?,
        reviews: BTreeMap::new(),
    };
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    for n in &notes {
        let reviews = store.reviews(n.id)?;
        if !reviews.is_empty() {
            manifest.reviews.insert(n.id.to_string(), reviews);
        }
        let ntb = export_note(store, n)?;
        // Les `.ntb` sont déjà compressés : entrée stockée.
        z.start_file(format!("notes/{}.ntb", n.id), opts).map_err(fmt_err)?;
        z.write_all(&ntb).map_err(fmt_err)?;
    }
    let deflate = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for a in &manifest.audio {
        z.start_file(format!("audio/{}", a.id), deflate).map_err(fmt_err)?;
        z.write_all(&store.audio_data(a.id)?).map_err(fmt_err)?;
    }
    z.start_file("library.json", deflate).map_err(fmt_err)?;
    z.write_all(&serde_json::to_vec_pretty(&manifest).map_err(fmt_err)?).map_err(fmt_err)?;
    Ok(z.finish().map_err(fmt_err)?.into_inner())
}

/// Exporte une note de `store` en `.ntb` (avec les entrées privées de restauration).
pub fn export_note(store: &dyn Store, n: &NoteSummary) -> Result<Vec<u8>, LibraryError> {
    let note = store.open_note(n.id, SiteId(0))?;
    let snapshot = store.latest_snapshot(n.id)?;
    let covered = snapshot.as_ref().map_or(0, |s| s.covered);
    let tail: Vec<_> = store.ops_after(n.id, covered)?.into_iter().map(|s| s.op).collect();
    let header = BundleHeader {
        note_id: n.id,
        legacy_note_id: n.legacy_note_id,
        created_at: n.created_at,
        ..Default::default()
    };
    let mut file = NtbFile::new(header, note.log().iter().cloned().collect());
    for h in referenced_assets(note.state()) {
        if let Some(bytes) = store.asset(&h)? {
            file.assets.insert(h, bytes);
        }
    }
    file.thumbnail = store.thumbnail(n.id)?.map(|t| t.png);
    if let Some(s) = snapshot {
        file.extra.insert(SNAPSHOT_ENTRY.into(), s.bytes);
    }
    file.extra.insert(OPS_ENTRY.into(), encode_ops(tail.iter()));
    archive::write(&file).map_err(fmt_err)
}

/// Que faire d'une note déjà présente.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnConflict {
    /// Restaurer sous un nouvel identifiant.
    #[default]
    Copy,
    /// Ignorer.
    Skip,
}

/// Options de restauration.
#[derive(Clone, Debug, Default)]
pub struct RestoreOptions {
    /// Note déjà présente.
    pub on_conflict: OnConflict,
    /// Générateur d'identifiants pour les copies (sinon dérivé de l'identifiant d'origine).
    pub new_id: Option<fn(Uuid) -> Uuid>,
}

/// Bilan d'une restauration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RestoreReport {
    /// Notes restaurées (identifiant d'origine → identifiant final).
    pub notes: Vec<(NoteId, NoteId)>,
    /// Notes ignorées (déjà présentes).
    pub skipped: Vec<NoteId>,
    /// Assets écrits.
    pub assets: usize,
}

fn read_entry(z: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<Option<Vec<u8>>, LibraryError> {
    let mut f = match z.by_name(name) {
        Ok(f) => f,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(fmt_err(e)),
    };
    let mut v = Vec::new();
    f.read_to_end(&mut v).map_err(fmt_err)?;
    Ok(Some(v))
}

/// Lit le manifeste d'une archive (aperçu avant restauration).
pub fn read_manifest(bytes: &[u8]) -> Result<LibraryManifest, LibraryError> {
    let mut z = ZipArchive::new(Cursor::new(bytes)).map_err(fmt_err)?;
    let m = read_entry(&mut z, "library.json")?.ok_or_else(|| fmt_err("library.json absent"))?;
    let m: LibraryManifest = serde_json::from_slice(&m).map_err(fmt_err)?;
    if m.format > LIBRARY_FORMAT {
        return Err(fmt_err(format!("format {} trop récent", m.format)));
    }
    Ok(m)
}

/// Restaure une archive dans `store`.
pub fn restore_library(store: &mut dyn Store, bytes: &[u8], opts: &RestoreOptions) -> Result<RestoreReport, LibraryError> {
    let manifest = read_manifest(bytes)?;
    let mut z = ZipArchive::new(Cursor::new(bytes)).map_err(fmt_err)?;
    let mut report = RestoreReport::default();
    let existing_ws: BTreeSet<Uuid> = store.workspaces()?.into_iter().map(|w| w.id).collect();
    for w in &manifest.workspaces {
        if !existing_ws.contains(&w.id) {
            store.put_workspace(w)?;
        }
    }
    for o in &manifest.organizers {
        if store.organizer(o.id)?.is_none() {
            store.put_organizer(o)?;
        }
    }
    let mut renamed: BTreeMap<NoteId, NoteId> = BTreeMap::new();
    for summary in &manifest.notes {
        let old = summary.id;
        let id = if store.note(old)?.is_some() {
            match opts.on_conflict {
                OnConflict::Skip => {
                    report.skipped.push(old);
                    continue;
                }
                OnConflict::Copy => {
                    let gen = opts.new_id.unwrap_or(|u| Uuid(u.0 ^ 0x5eed_0000_0000_0000_0000_0000_0000_0001u128.rotate_left(17)));
                    let mut id = gen(old);
                    while store.note(id)?.is_some() {
                        id = gen(id);
                    }
                    id
                }
            }
        } else {
            old
        };
        let ntb = read_entry(&mut z, &format!("notes/{old}.ntb"))?.ok_or_else(|| fmt_err(format!("note {old} absente")))?;
        let file = archive::read(&ntb).map_err(fmt_err)?;
        let mut s = summary.clone();
        s.id = id;
        store.put_note(&s)?;
        let mimes = asset_mimes(&file);
        for (h, data) in &file.assets {
            let mime = mimes.get(h).cloned().unwrap_or_else(|| sniff_mime(data));
            store.put_asset(data, &mime)?;
            report.assets += 1;
        }
        if let Some(png) = &file.thumbnail {
            store.put_thumbnail(&Thumbnail { note: id, site: SiteId(0), timestamp: 0, png: png.clone(), upload: UploadState::Pending })?;
        }
        match (file.extra.get(SNAPSHOT_ENTRY), file.extra.get(OPS_ENTRY)) {
            (snap, Some(ops)) => {
                if let Some(b) = snap {
                    store.put_snapshot(id, &SnapshotRecord { covered: 0, created_at: manifest.exported_at, bytes: b.clone() }, 1)?;
                }
                let ops = decode_ops(ops).map_err(fmt_err)?;
                store.append_ops(id, &ops, UploadState::Pending)?;
            }
            _ => {
                store.append_ops(id, &file.ops, UploadState::Pending)?;
            }
        }
        if let Some(r) = manifest.reviews.get(&old.to_string()) {
            for rev in r {
                store.append_review(id, rev)?;
            }
        }
        renamed.insert(old, id);
        report.notes.push((old, id));
    }
    for a in &manifest.audio {
        let Some(&note) = renamed.get(&a.note) else { continue };
        if store.audio_streams(Some(note))?.iter().any(|x| x.id == a.id) {
            continue;
        }
        let data = read_entry(&mut z, &format!("audio/{}", a.id))?.unwrap_or_default();
        store.create_audio_stream(&AudioStream { note, ..a.clone() })?;
        if !data.is_empty() {
            store.append_audio_segment(a.id, Uuid(a.id.0 ^ 1), a.last_update, &data, a.total_ms)?;
        }
    }
    Ok(report)
}

/// Types MIME des assets d'après les références de la note.
fn asset_mimes(file: &NtbFile) -> BTreeMap<AssetHash, String> {
    let mut n = Note::new(Default::default(), SiteId(0));
    n.receive_all(file.ops.iter().cloned());
    let st = n.state();
    let mut out = BTreeMap::new();
    for p in st.pages() {
        if let Some(pdf) = &p.props.background.value.pdf {
            out.insert(pdf.meta.hash, pdf.meta.mime_type.clone());
        }
    }
    for e in st.entities.values() {
        match &e.body {
            EntityBody::Block(b) => {
                if let Some(i) = &b.state.image.value {
                    out.insert(i.meta.hash, i.meta.mime_type.clone());
                }
            }
            EntityBody::Recording(r) => {
                out.insert(r.asset.value.hash, r.asset.value.mime_type.clone());
            }
            _ => {}
        }
    }
    out.retain(|_, m| !m.is_empty());
    out
}

/// Type MIME d'après l'en-tête.
fn sniff_mime(data: &[u8]) -> String {
    crate::images::sniff(data)
        .map(|(m, ..)| m.to_owned())
        .unwrap_or_else(|| if data.starts_with(b"%PDF") { "application/pdf".into() } else { "application/octet-stream".into() })
}
