//! Reconnaissance **hors du fil de l'interface** (fonction `recognize`, natif) : un fil de fond
//! avec ses propres moteurs (construits dans ce fil : Vision, PP-OCRv5, ne sont pas `Send`)
//! reconnaît l'écriture des pages en attente et lit les pages PDF et les images (couche texte
//! si elle existe, sinon OCR). Le fil de l'interface lui confie **une** tâche à la fois, au
//! repos ([`crate::recognize::RecognitionService::pump_worker`]), puis verse les résultats dans
//! l'index et la recherche ([`crate::recognize::RecognitionService::apply_worker`]).

use std::sync::mpsc::{channel, Receiver, Sender};

use nb_model::ids::{AssetHash, PageId, Uuid};
use nb_recognize::engine::{PageRecognition, Recognizer};
use nb_recognize::ink::InkStroke;
use nb_recognize::lang::Language;

use crate::recognize_models::Backends;

/// Tâche confiée au fil de fond.
pub enum WorkerJob {
    /// Écriture d'une page (traits déjà extraits).
    Handwriting { note: Uuid, page: PageId, sig: u64, strokes: Vec<InkStroke>, lang: Language },
    /// Page d'un PDF (fond de page) : couche texte, sinon OCR.
    #[cfg(feature = "pdf")]
    PdfPage { note: Uuid, asset: AssetHash, page: u32, source: nb_pdf::tiles::TileSource, lang: Language },
    /// Image insérée (octets PNG, JPEG…) : OCR.
    Image { note: Uuid, asset: AssetHash, bytes: Vec<u8>, lang: Language },
}

/// Résultat d'une tâche.
pub enum WorkerDone {
    Handwriting { note: Uuid, page: PageId, sig: u64, result: Result<PageRecognition, String> },
    /// Texte d'une page PDF ou d'une image (`None` : rien à indexer).
    PageText { note: Uuid, asset: AssetHash, page: u32, result: Result<Option<nb_search::PdfPageText>, String> },
}

/// Fil de fond de reconnaissance.
pub struct RecognitionWorker {
    tx: Sender<WorkerJob>,
    rx: Receiver<WorkerDone>,
    in_flight: usize,
}

impl RecognitionWorker {
    /// Démarre le fil ; `make` construit les moteurs **dans** le fil.
    pub fn spawn(make: impl FnOnce() -> Backends + Send + 'static) -> RecognitionWorker {
        let (tx, jobs) = channel::<WorkerJob>();
        let (done_tx, rx) = channel::<WorkerDone>();
        let _ = std::thread::Builder::new().name("dowze-note-reconnaissance".into()).spawn(move || {
            let b = make();
            let mut hand = b.handwriting.map(Recognizer::new);
            let mut ocr = b.ocr;
            while let Ok(job) = jobs.recv() {
                let out = run(job, hand.as_mut(), ocr.as_deref_mut());
                if done_tx.send(out).is_err() {
                    break;
                }
            }
        });
        RecognitionWorker { tx, rx, in_flight: 0 }
    }

    /// Une tâche est-elle en cours ?
    pub fn busy(&self) -> bool {
        self.in_flight > 0
    }

    pub fn submit(&mut self, job: WorkerJob) {
        if self.tx.send(job).is_ok() {
            self.in_flight += 1;
        }
    }

    /// Résultats arrivés (non bloquant).
    pub fn poll(&mut self) -> Vec<WorkerDone> {
        let out: Vec<WorkerDone> = self.rx.try_iter().collect();
        self.in_flight = self.in_flight.saturating_sub(out.len());
        out
    }

    /// Attend le prochain résultat (tests).
    pub fn wait(&mut self, timeout: std::time::Duration) -> Option<WorkerDone> {
        let r = self.rx.recv_timeout(timeout).ok();
        if r.is_some() {
            self.in_flight = self.in_flight.saturating_sub(1);
        }
        r
    }
}

fn run(job: WorkerJob, hand: Option<&mut Recognizer>, ocr: Option<&mut (dyn nb_recognize::ocr::OcrEngine + 'static)>) -> WorkerDone {
    match job {
        WorkerJob::Handwriting { note, page, sig, strokes, lang } => {
            let result = match hand {
                None => Err(crate::i18n::t("recognize-unavailable")),
                Some(r) if !r.backend.supports(&lang) => Err(crate::i18n::t_args("recognize-language-unsupported", &[("language", crate::i18n::Arg::Str(lang.tag.to_string()))])),
                Some(r) => r.recognize(&strokes, &lang).map_err(|e| e.to_string()),
            };
            WorkerDone::Handwriting { note, page, sig, result }
        }
        #[cfg(feature = "pdf")]
        WorkerJob::PdfPage { note, asset, page, source, lang } => {
            let result = pdf_page_text(&source, asset, page, ocr, lang);
            WorkerDone::PageText { note, asset, page, result }
        }
        WorkerJob::Image { note, asset, bytes, lang } => {
            let result = match ocr {
                None => Err(crate::i18n::t("recognize-ocr-unavailable")),
                Some(engine) => match image::load_from_memory(&bytes) {
                    Ok(img) => {
                        // Grandes photos réduites (OCR plus rapide, mêmes résultats sur du texte lisible).
                        let img = if img.width().max(img.height()) > 2400 { img.resize(2400, 2400, image::imageops::FilterType::Triangle) } else { img };
                        let rgb = img.to_rgb8();
                        let (w, h) = (rgb.width(), rgb.height());
                        let data = rgb.into_raw();
                        let im = nb_recognize::ocr::RgbImage { width: w, height: h, data: &data };
                        crate::recognize::ocr_page(engine, &im, 0, asset, 0, (w as f32, h as f32), &[lang])
                    }
                    Err(e) => Err(e.to_string()),
                },
            };
            WorkerDone::PageText { note, asset, page: 0, result }
        }
    }
}

/// Texte d'une page PDF : sa couche texte si elle en a une (≥ 16 caractères), sinon l'OCR de la
/// page rendue à 2 px/pt.
#[cfg(feature = "pdf")]
fn pdf_page_text(src: &nb_pdf::tiles::TileSource, asset: AssetHash, page: u32, ocr: Option<&mut (dyn nb_recognize::ocr::OcrEngine + 'static)>, lang: Language) -> Result<Option<nb_search::PdfPageText>, String> {
    let text = src.doc.text(src.page).map_err(|e| e.to_string())?;
    let real = text.chars.iter().filter(|c| !c.synthetic && !c.ch.is_whitespace()).count();
    if !nb_recognize::ocr::needs_ocr(real) {
        let chars = text
            .chars
            .iter()
            .map(|c| {
                // Espace de la page PDF → page de note (pt), comme le surlignage de la recherche.
                let r = src.placement.transform.map_rect(&c.bbox);
                (c.ch, nb_model::values::Rect { origin: nb_model::values::Point::new(r.x0, r.y0), size: nb_model::values::Size::new(r.width(), r.height()) })
            })
            .collect();
        return Ok(Some(nb_search::PdfPageText { asset, page, chars }));
    }
    let Some(engine) = ocr else { return Err(crate::i18n::t("recognize-ocr-unavailable")) };
    let scale = 2.0;
    let bmp = src.render_page(scale, &nb_pdf::CancelToken::default()).map_err(|e| e.to_string())?;
    // RGBA prémultiplié sur fond blanc → RGB.
    let mut rgb = Vec::with_capacity((bmp.width * bmp.height * 3) as usize);
    for px in bmp.data.chunks_exact(4) {
        let a = px[3] as u32;
        for c in &px[..3] {
            rgb.push((*c as u32 + 255 - a).min(255) as u8);
        }
    }
    let im = nb_recognize::ocr::RgbImage { width: bmp.width, height: bmp.height, data: &rgb };
    let size = (src.placement.page_size.width, src.placement.page_size.height);
    crate::recognize::ocr_page(engine, &im, real, asset, page, size, &[lang])
}
