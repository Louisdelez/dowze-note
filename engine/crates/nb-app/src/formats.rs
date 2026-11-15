//! Autres formats (`nb-ntb`, phase 2) : export de la couche texte (Markdown, RTF, texte brut),
//! images de pages par `nb-render` (crochet `PageRenderer`), import d'images en pages, archive de
//! bibliothèque (export / restauration).

use nb_model::state::NoteState;
use nb_store::store::Store;

use crate::store::{LibraryStore, StoreAccess};

pub use nb_ntb::export::{ImageFormat, PageImageOptions};
pub use nb_ntb::study::FREE_IMPORT_CARD_LIMIT;
use crate::EditorController;

/// Format texte d'export.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextFormat {
    Markdown,
    Rtf,
    Plain,
}

impl TextFormat {
    /// 0 Markdown, 1 RTF, 2 texte brut.
    pub fn from_index(i: u8) -> Self {
        match i {
            0 => TextFormat::Markdown,
            1 => TextFormat::Rtf,
            _ => TextFormat::Plain,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            TextFormat::Markdown => "md",
            TextFormat::Rtf => "rtf",
            TextFormat::Plain => "txt",
        }
    }

    pub fn mime(self) -> &'static str {
        match self {
            TextFormat::Markdown => "text/markdown",
            TextFormat::Rtf => "application/rtf",
            TextFormat::Plain => "text/plain",
        }
    }
}

/// Fichier produit (nom proposé, type MIME, octets).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportFile {
    pub file_name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}

/// Nom de fichier sûr tiré du titre.
pub fn file_stem(state: &NoteState) -> String {
    let t = state.metadata.title.value.trim();
    let t = if t.is_empty() { "Note" } else { t };
    t.chars().map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '-' } else { c }).collect()
}

/// Exporte la couche texte de la note.
pub fn export_text(state: &NoteState, format: TextFormat) -> ExportFile {
    let s = match format {
        TextFormat::Markdown => nb_ntb::export::to_markdown(state),
        TextFormat::Rtf => nb_ntb::export::to_rtf(state),
        TextFormat::Plain => nb_ntb::export::to_plain_text(state),
    };
    ExportFile { file_name: format!("{}.{}", file_stem(state), format.extension()), mime: format.mime().into(), bytes: s.into_bytes() }
}

/// Importe des images (`(nom, octets)`) : une page par image après la page `after` (`None` = à
/// la fin), image centrée dans les marges. Échoue sans rien importer si un fichier n'est pas
/// reconnu. Renvoie le rang de la première page créée.
pub fn import_images_as_pages(ed: &mut EditorController, store: &dyn LibraryStore, files: &[(String, Vec<u8>)], after: Option<usize>) -> Result<usize, String> {
    if files.is_empty() {
        return Err(crate::i18n::t("export-no-image"));
    }
    // `nb-ntb` écrit les assets dans un `Store` : un magasin en mémoire, puis recopie dans le
    // stockage de la bibliothèque (même SHA-512, donc même référence).
    let mut mem = nb_store::MemStore::new();
    ed.close_group();
    let created = nb_ntb::images::import_images(&mut ed.note, &mut mem, files, after).map_err(|e| e.to_string())?;
    for (name, bytes) in files {
        let mime = nb_ntb::images::sniff(bytes).map(|s| s.0).unwrap_or("application/octet-stream");
        store.put_asset(bytes, mime).map_err(|e| format!("{name} : {e}"))?;
    }
    ed.refresh_pages();
    ed.bump();
    let first = created.first().map(|(p, _)| *p);
    Ok(first.and_then(|p| ed.pages.iter().position(|x| x.id == p)).unwrap_or(0))
}

/// Restauration : notes restaurées et ignorées.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RestoreSummary {
    pub restored: u32,
    pub skipped: u32,
    pub assets: u32,
}

/// Archive de toute la bibliothèque (`library.json`, `notes/<uuid>.ntb`, `audio/<uuid>`).
pub fn export_library<S: StoreAccess>(store: &S, now: i64) -> Result<ExportFile, String> {
    let bytes = store.call_store(move |s: &mut dyn Store| nb_ntb::library::export_library(s, now).map_err(|e| e.to_string()))?;
    Ok(ExportFile { file_name: crate::i18n::t("library-export-archive-name"), mime: "application/zip".into(), bytes })
}

/// Aperçu d'une archive : (notes, dossiers).
pub fn archive_preview(bytes: &[u8]) -> Result<(usize, usize), String> {
    let m = nb_ntb::library::read_manifest(bytes).map_err(|e| e.to_string())?;
    Ok((m.notes.len(), m.organizers.len()))
}

/// Restaure une archive (une note déjà présente est restaurée en copie, ou ignorée si
/// `skip_existing`). La bibliothèque est rechargée par l'appelant.
pub fn restore_library<S: StoreAccess>(store: &S, bytes: Vec<u8>, skip_existing: bool) -> Result<RestoreSummary, String> {
    let r = store.call_store(move |s: &mut dyn Store| {
        let opts = nb_ntb::library::RestoreOptions {
            on_conflict: if skip_existing { nb_ntb::library::OnConflict::Skip } else { nb_ntb::library::OnConflict::Copy },
            new_id: Some(|_| crate::types::new_uuid()),
        };
        nb_ntb::library::restore_library(s, &bytes, &opts).map_err(|e| e.to_string())
    })?;
    store.publish_event(crate::store::StoreEvent::LibraryChanged);
    Ok(RestoreSummary { restored: r.notes.len() as u32, skipped: r.skipped.len() as u32, assets: r.assets as u32 })
}

/// Images de pages rendues par `nb-render` (crochet `PageRenderer` de `nb-ntb`) : rendu hors
/// écran sur le périphérique du canevas, relecture bloquante (natif).
#[cfg(all(feature = "canvas", not(target_arch = "wasm32")))]
pub struct CanvasPageRenderer<'a> {
    pub canvas: &'a mut crate::canvas::CanvasView,
    pub editor: &'a EditorController,
}

#[cfg(all(feature = "canvas", not(target_arch = "wasm32")))]
impl nb_ntb::export::PageRenderer for CanvasPageRenderer<'_> {
    type Error = String;
    fn render_page(&mut self, state: &NoteState, page: nb_model::ids::PageId, opts: &nb_ntb::export::PageImageOptions) -> Result<Vec<u8>, String> {
        let i = self.editor.pages.iter().position(|p| p.id == page).ok_or_else(|| crate::i18n::t("editor-unknown-page"))?;
        // Taille de la page du modèle (le tableau blanc affiche un plan infini).
        let size = state.pages().find(|p| p.id == page).map(|p| p.props.background.value.size).unwrap_or(nb_model::values::Size::new(612.0, 792.0));
        let min_side = (size.width.min(size.height) * opts.scale.clamp(0.25, 8.0)).round().clamp(16.0, 4096.0) as u32;
        let device = self.canvas.renderer.device().clone();
        let mut rb = None;
        for attempt in 0..50 {
            rb = self.canvas.begin_thumbnail(self.editor, crate::canvas::ThumbnailArea::Page(i), min_side, attempt == 49);
            if rb.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let rb = rb.ok_or_else(|| crate::i18n::t("export-render-failed"))?;
        let (w, h) = rb.size();
        let rgba = rb.wait(&device).ok_or_else(|| crate::i18n::t("export-render-failed"))?;
        encode(w, h, rgba, opts.format)
    }
}

/// Encode des pixels RGBA en PNG ou JPEG.
pub fn encode(w: u32, h: u32, rgba: Vec<u8>, format: nb_ntb::export::ImageFormat) -> Result<Vec<u8>, String> {
    let img = image::RgbaImage::from_raw(w, h, rgba).ok_or("taille d'image incohérente")?;
    let mut out = Vec::new();
    match format {
        nb_ntb::export::ImageFormat::Png => image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).map_err(|e| e.to_string())?,
        nb_ntb::export::ImageFormat::Jpeg(q) => {
            let rgb = image::DynamicImage::ImageRgba8(img).to_rgb8();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, q.clamp(1, 100)).encode_image(&rgb).map_err(|e| e.to_string())?;
        }
    }
    Ok(out)
}

/// Exporte les pages en images par `nb-render` (toutes, ou la plage donnée).
#[cfg(all(feature = "canvas", not(target_arch = "wasm32")))]
pub fn export_page_images(canvas: &mut crate::canvas::CanvasView, ed: &EditorController, range: Option<std::ops::Range<usize>>, opts: &nb_ntb::export::PageImageOptions) -> Result<Vec<ExportFile>, String> {
    let mime = match opts.format {
        nb_ntb::export::ImageFormat::Png => "image/png",
        nb_ntb::export::ImageFormat::Jpeg(_) => "image/jpeg",
    };
    let mut r = CanvasPageRenderer { canvas, editor: ed };
    let pages = nb_ntb::export::export_page_images(ed.note.state(), &mut r, range, opts)?;
    Ok(pages.into_iter().map(|p| ExportFile { file_name: p.file_name, mime: mime.into(), bytes: p.bytes }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::NoteStore;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbaImage::from_pixel(w, h, image::Rgba([10, 120, 200, 255]));
        let mut out = Vec::new();
        image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
        out
    }

    #[test]
    fn markdown_rtf_plain_export() {
        let mut e = EditorController::blank(nb_model::ids::SiteId(3));
        e.set_title("Cours / chap. 1");
        let page = e.pages[0].id;
        let b = e.note.create_text_block(page, nb_model::values::Point::new(10.0, 10.0));
        e.note.insert_text(b, 0, "Bonjour *monde*");
        let md = export_text(e.note.state(), TextFormat::Markdown);
        assert_eq!(md.file_name, "Cours - chap. 1.md");
        let s = String::from_utf8(md.bytes).unwrap();
        assert!(s.contains("Bonjour \\*monde\\*"), "{s}");
        let rtf = String::from_utf8(export_text(e.note.state(), TextFormat::Rtf).bytes).unwrap();
        assert!(rtf.starts_with("{\\rtf1"));
        assert!(String::from_utf8(export_text(e.note.state(), TextFormat::Plain).bytes).unwrap().contains("Bonjour"));
    }

    #[test]
    fn images_become_pages_with_assets() {
        let srv = crate::store::memory_server();
        let c = srv.client();
        let mut e = EditorController::blank(nb_model::ids::SiteId(3));
        let n0 = e.pages.len();
        let first = import_images_as_pages(&mut e, &c, &[("a.png".into(), png(40, 30)), ("b.png".into(), png(30, 40))], None).unwrap();
        assert_eq!(first, n0);
        assert_eq!(e.pages.len(), n0 + 2);
        let imgs: Vec<_> = e.note.state().live_entities().filter_map(|x| match &x.body {
            nb_model::entities::EntityBody::Block(b) => b.state.image.value.clone(),
            _ => None,
        }).collect();
        assert_eq!(imgs.len(), 2);
        assert!(c.asset(&imgs[0].meta.hash).unwrap().is_some(), "asset recopié dans le stockage");
        assert!(import_images_as_pages(&mut e, &c, &[("x.heic".into(), b"pas une image".to_vec())], None).is_err());
        assert_eq!(e.pages.len(), n0 + 2, "pas d'import partiel");
        e.undo();
        assert_eq!(e.pages.len(), n0 + 1, "une étape par image");
    }

    #[test]
    fn library_archive_round_trip() {
        let srv = crate::store::memory_server();
        let mut lib = crate::LibraryController::new(srv.client()).unwrap();
        let id = lib.create_note(None).unwrap();
        let u = crate::types::uuid_of(&id).unwrap();
        let mut n = NoteStore::open_note(&lib.store, u, nb_model::ids::SiteId(9)).unwrap();
        let p = n.add_pages(None, 1, Default::default());
        let b = n.create_text_block(p, nb_model::values::Point::new(1.0, 1.0));
        n.insert_text(b, 0, "archivé");
        NoteStore::append_ops(&lib.store, u, n.log().iter().cloned().collect()).unwrap();
        let zip = export_library(&lib.store, 1).unwrap();
        assert_eq!(archive_preview(&zip.bytes).unwrap().0, 1);
        // Restauration dans une bibliothèque vide.
        let srv2 = crate::store::memory_server();
        let lib2 = crate::LibraryController::new(srv2.client()).unwrap();
        let r = restore_library(&lib2.store, zip.bytes.clone(), false).unwrap();
        assert_eq!((r.restored, r.skipped), (1, 0));
        let restored = NoteStore::open_note(&lib2.store, u, nb_model::ids::SiteId(2)).unwrap();
        assert!(nb_ntb::export::to_plain_text(restored.state()).contains("archivé"));
        // Déjà présente : ignorée, ou copiée.
        assert_eq!(restore_library(&lib2.store, zip.bytes.clone(), true).unwrap().skipped, 1);
        assert_eq!(restore_library(&lib2.store, zip.bytes, false).unwrap().restored, 1);
    }
}
