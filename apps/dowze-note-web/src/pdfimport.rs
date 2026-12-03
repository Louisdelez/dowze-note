//! Import de PDF et modèles de page **sans moteur de rendu PDF dans le module principal**.
//!
//! nb-app passe par `PdfService`, dont le moteur (`HayroBackend`, rendu vello_cpu + décodeurs
//! d'images PDF) pèse lourd dans le wasm. Ici, le Web Worker PDF (qui a déjà ce moteur pour les
//! tuiles) lit la géométrie des pages ; le fil principal fabrique un document « géométrie
//! seulement » ([`GeometryDoc`]) et appelle les mêmes fonctions de nb-pdf que nb-app
//! (`insert_pdf`, `note_from_pdf`, `paste_background_as_page`…) : mêmes ops, une étape
//! d'annulation. Les aperçus des modèles sont rendus dans le worker.

use std::sync::Arc;

use nb_app::store::{LibraryStore, NoteStore};
use nb_app::types::{id_of, new_uuid, Id};
use nb_model::ids::SiteId;
use nb_model::note::{Note, NoteHeader};
use nb_pdf::backend::{PageInfo, PdfDocument, RenderRequest};
use nb_pdf::structure::{FormField, Link};
use nb_pdf::import::{ImportOptions, PreparedPdf};
use nb_pdf::{Bitmap, CancelToken, PdfError, RectF};
use nb_store::NoteSummary;

use crate::core::with;

/// Document PDF réduit à sa géométrie (lue dans le worker) : assez pour l'import.
struct GeometryDoc {
    id: u64,
    data: Arc<[u8]>,
    pages: Vec<PageInfo>,
}

impl PdfDocument for GeometryDoc {
    fn backend_name(&self) -> &'static str {
        "hayro (Web Worker)"
    }
    fn id(&self) -> u64 {
        self.id
    }
    fn data(&self) -> Arc<[u8]> {
        self.data.clone()
    }
    fn page_count(&self) -> usize {
        self.pages.len()
    }
    fn page_info(&self, page: usize) -> Result<PageInfo, PdfError> {
        self.pages.get(page).copied().ok_or(PdfError::PageOutOfRange(page))
    }
    fn render(&self, _req: &RenderRequest, _cancel: &CancelToken) -> Result<Bitmap, PdfError> {
        Err(PdfError::BackendUnavailable("rendu dans le Web Worker".into()))
    }
    fn text(&self, _page: usize) -> Result<nb_pdf::text::TextPage, PdfError> {
        Err(PdfError::BackendUnavailable("texte dans le Web Worker".into()))
    }
    fn outline(&self) -> Result<Vec<nb_pdf::structure::OutlineItem>, PdfError> {
        Ok(Vec::new())
    }
    fn links(&self, _page: usize) -> Result<Vec<Link>, PdfError> {
        Ok(Vec::new())
    }
    fn form_fields(&self) -> Result<Vec<FormField>, PdfError> {
        Ok(Vec::new())
    }
}

/// Prépare un PDF : géométrie lue dans le worker, octets rangés comme asset.
async fn prepare(bytes: Vec<u8>, file_name: &str) -> Result<PreparedPdf, String> {
    let infos = crate::pdfworker::page_infos(&bytes).await.map_err(|e| {crate::util::tf("web-pdfimport-pdf-illisible", &[("e", e.to_string())])})?;
    if infos.is_empty() {
        return Err({crate::util::t("web-pdfimport-pdf-illisible-aucune-page")}.into());
    }
    let pages = infos
        .iter()
        .map(|v| PageInfo { media_box: RectF { x0: v[0], y0: v[1], x1: v[2], y1: v[3] }, crop_box: RectF { x0: v[4], y0: v[5], x1: v[6], y1: v[7] }, rotate: v[8] as u16 })
        .collect();
    with(|c| c.lib.store.put_asset(&bytes, "application/pdf")).map_err(|e| e.to_string())?;
    let meta = nb_pdf::asset_meta(&bytes, file_name, "application/pdf");
    let data: Arc<[u8]> = bytes.into();
    let id = nb_pdf::hash_bytes(&data).to_bytes().iter().take(8).fold(0u64, |h, b| (h << 8) | *b as u64);
    Ok(PreparedPdf { bytes: data.clone(), meta, doc: Arc::new(GeometryDoc { id, data, pages }), outline: Vec::new() })
}

/// Nouvelle note à partir d'un PDF (comme `PdfService::import_as_note`).
pub async fn import_as_note(bytes: Vec<u8>, file_name: &str) -> Result<Id, String> {
    let pdf = prepare(bytes, file_name).await?;
    with(|c| {
        let id = new_uuid();
        let now = nb_app::now_ms();
        let mut note = Note::new(NoteHeader { note_id: id, created_at: now, ..Default::default() }, SiteId(0));
        note.set_time(now);
        nb_pdf::import::note_from_pdf(&mut note, file_name, &pdf, &ImportOptions::default()).map_err(|e| e.to_string())?;
        let ops: Vec<_> = note.log().iter().cloned().collect();
        NoteStore::append_ops(&c.lib.store, id, ops).map_err(|e| e.to_string())?;
        let st = note.state();
        let mut s = NoteSummary::new(id, c.lib.workspace, st.metadata.title.value.clone(), now);
        s.page_count = st.page_count() as u32;
        s.last_opened = Some(now);
        c.lib.add_imported(s).map_err(|e| e.to_string())?;
        Ok(id_of(id))
    })
}

/// Pages d'un PDF ajoutées à la fin de la note ouverte (une étape d'annulation).
pub async fn insert_into_open_note(bytes: Vec<u8>, file_name: &str) -> Result<usize, String> {
    let pdf = prepare(bytes, file_name).await?;
    with(|c| {
        let s = c.session.as_mut().ok_or(crate::util::t("web-io-aucune-note-ouverte"))?;
        s.ed.touch();
        let after = s.ed.note.state().page_count().checked_sub(1);
        let pages = nb_pdf::import::insert_pdf(&mut s.ed.note, after, &pdf, &ImportOptions::default()).map_err(|e| e.to_string())?;
        s.ed.refresh_pages();
        s.ed.flush(&c.lib.store);
        Ok(pages.len())
    })
}

/// Modèle appliqué à la note ouverte (comme `nb_app::templates::apply_template`) : nouvelle
/// page en fin de note (`page = None`) ou fond de la page `page`. Renvoie le rang de la page.
pub async fn apply_template(t: &nb_app::templates::TemplateChoice, page: Option<usize>) -> Result<usize, String> {
    use nb_pdf::import::{page_runs, paste_background, paste_background_as_page, run_background};
    let id = t.id.as_str();
    let bytes = nb_app::templates::template_pdf(id, t.size, t.landscape, t.accent).ok_or(crate::util::t("web-pdfimport-modele-inconnu"))?;
    let name = nb_app::templates::catalog().into_iter().find(|x| x.id == id).map(|x| x.name).unwrap_or(id);
    let opts = ImportOptions::default();
    let pdf = prepare(bytes, &format!("{name}.pdf")).await?;
    let run = page_runs(&*pdf.doc, &opts).map_err(|e| e.to_string())?.into_iter().next().ok_or(crate::util::t("web-pdfimport-modele-vide"))?;
    let bg = run_background(&pdf.meta, 1, &run, &opts);
    with(|c| {
        let s = c.session.as_mut().ok_or(crate::util::t("web-io-aucune-note-ouverte"))?;
        let ed = &mut s.ed;
        // Le groupe d'annulation de l'encre en cours est fermé (une étape pour le modèle).
        ed.touch();
        let index = match page {
            Some(i) => {
                let pid = ed.pages.get(i).ok_or(crate::util::t("web-pdfimport-page-inconnue"))?.id;
                paste_background(&mut ed.note, &[pid], &bg);
                i
            }
            None => {
                let after = ed.note.state().page_count().checked_sub(1);
                paste_background_as_page(&mut ed.note, after, &bg);
                ed.note.state().page_count() - 1
            }
        };
        ed.refresh_pages();
        ed.touch();
        ed.flush(&c.lib.store);
        Ok(index)
    })
}

/// Aperçu d'un modèle (rendu dans le worker), en PNG.
pub async fn template_preview_png(t: &nb_app::templates::TemplateChoice, width: u32) -> Option<Vec<u8>> {
    let bytes = nb_app::templates::template_pdf(&t.id, t.size, t.landscape, t.accent)?;
    let (w, h, px) = crate::pdfworker::first_page_preview(&bytes, width).await.ok()?;
    nb_render::offscreen::encode_png(w, h, &px).ok()
}

/// PDF reçu (conversion Office par le serveur) : pages ajoutées à la note ouverte.
#[cfg_attr(not(feature = "learn"), allow(dead_code))]
pub fn insert_bytes(file_name: String, bytes: Vec<u8>) {
    wasm_bindgen_futures::spawn_local(async move {
        match insert_into_open_note(bytes, &file_name).await {
            Ok(n) => {
                crate::core::after_edit();
                crate::canvas::request_redraw();
                crate::core::toast(crate::util::tn("web-pdfimport-pages-ajoutees", &[("n", crate::util::Arg::from(n)), ("file_name", crate::util::Arg::from(file_name.to_string()))]));
                crate::recognize::ocr_open_note();
            }
            Err(e) => crate::core::toast(crate::util::tf("web-pdfimport-insertion-impossible", &[("e", e.to_string())])),
        }
    });
}
