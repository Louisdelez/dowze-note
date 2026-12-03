//! Reconnaissance d'écriture dans l'éditeur (fonction `recognize`, `nb-recognize`) :
//!
//! * **Convertir → Texte** : la sélection d'encre devient un bloc de texte (langue de la note),
//!   les traits sont supprimés — une seule étape d'annulation ;
//! * **Convertir → Maths** : la sélection devient un bloc Maths (LaTeX modifiable, rendu par
//!   `nb-text` / Typst avec la fonction `math`) ;
//! * **langue** : globale (défaut des nouvelles notes, langue de l'appareil sinon) et par note
//!   (Note Info → Handwriting Language), persistées dans les réglages ;
//! * **indexation en arrière-plan** : pages dont l'encre a changé reconnues une à une au repos,
//!   mots envoyés à la recherche (`SearchService::set_handwriting`) avec les identifiants des
//!   traits (surlignage de l'encre trouvée).
//!
//! Les moteurs sont fournis par la coquille ([`RecognitionService::set_backend`]) : Vision sur
//! Apple, Windows Ink, modèle ouvert (rten) ailleurs. Sans moteur, les commandes répondent
//! « indisponible » et l'index reste en attente.

use std::collections::BTreeMap;

use nb_model::entities::EntityBody;
use nb_model::ids::{EntityId, PageId, Uuid};
use nb_model::op::{DeleteTarget, Payload};
use nb_model::state::NoteState;
use nb_model::values::{BlockKind, Point, Size};
use nb_recognize::engine::{PageRecognition, Recognizer};
use nb_recognize::index::{HandwritingIndex, IndexStats};
use nb_recognize::ink::{bbox_of, entity_strokes, page_strokes, signature, BBox, InkStroke};
use nb_recognize::lang::{default_language, Language, LANGUAGES};
use nb_recognize::math::{render_formula, MathRecognizer};
use nb_recognize::recognizer::HandwritingRecognizer;
use serde::{Deserialize, Serialize};

use crate::editor::EditorController;

/// `nb-recognize` pour les coquilles (moteurs de démonstration, types des résultats).
pub use nb_recognize;
use crate::search::SearchService;
use crate::store::LibraryStore;

/// Réglage persistant (JSON).
pub const SETTINGS_KEY: &str = "recognize/settings";
/// État de l'index (JSON).
pub const INDEX_KEY: &str = "recognize/index";

/// Réglages de la reconnaissance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecognitionSettings {
    /// Langue des nouvelles notes (BCP 47).
    pub default_language: String,
    /// Langue propre à certaines notes.
    pub note_languages: BTreeMap<Uuid, String>,
    /// « Math Conversion » (Réglages → Handwriting & Drawing).
    pub math_conversion: bool,
    /// Indexation en arrière-plan (désactivée en mode sécurisé).
    pub indexing: bool,
}

impl Default for RecognitionSettings {
    fn default() -> Self {
        RecognitionSettings { default_language: "en".into(), note_languages: BTreeMap::new(), math_conversion: true, indexing: true }
    }
}

impl RecognitionSettings {
    /// Réglages par défaut d'après les langues préférées de l'appareil.
    pub fn for_device(preferred: &[&str]) -> Self {
        RecognitionSettings { default_language: default_language(preferred).tag.into(), ..Default::default() }
    }

    pub fn load(store: &dyn LibraryStore) -> Self {
        store.setting(SETTINGS_KEY).ok().flatten().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self, store: &dyn LibraryStore) {
        if let Ok(b) = serde_json::to_vec(self) {
            let _ = store.set_setting(SETTINGS_KEY, &b);
        }
    }

    /// Langue d'une note.
    pub fn language_for(&self, note: Uuid) -> Language {
        self.note_languages.get(&note).and_then(|t| Language::from_tag(t)).or_else(|| Language::from_tag(&self.default_language)).unwrap_or_else(Language::english)
    }
}

/// Langue proposée dans les réglages.
#[derive(Clone, Debug, PartialEq)]
pub struct LanguageView {
    pub tag: String,
    pub name: String,
    /// Le moteur courant la reconnaît.
    pub available: bool,
}

/// Résultat d'une conversion.
#[derive(Clone, Debug, PartialEq)]
pub enum ConvertOutcome {
    /// Bloc de texte créé.
    Text { block: EntityId, text: String },
    /// Bloc Maths créé.
    Math { block: EntityId, latex: String },
}

/// Erreurs présentées à l'utilisateur.
#[derive(Clone, Debug, PartialEq)]
pub enum ConvertError {
    NoInk,
    NoEngine,
    MathDisabled,
    ReadOnly,
    NothingRecognized,
    Engine(String),
}

impl std::fmt::Display for ConvertError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&match self {
            ConvertError::NoInk => crate::i18n::t("recognize-no-handwriting"),
            ConvertError::NoEngine => crate::i18n::t("recognize-unavailable"),
            ConvertError::MathDisabled => crate::i18n::t("recognize-math-disabled"),
            ConvertError::ReadOnly => crate::i18n::t("editor-read-only"),
            ConvertError::NothingRecognized => crate::i18n::t("recognize-nothing"),
            ConvertError::Engine(m) => m.clone(),
        })
    }
}

/// Commandes de la reconnaissance (menu Convertir, réglages, Note Info).
#[derive(Clone, Debug, PartialEq)]
pub enum RecognizeCommand {
    ConvertToText,
    ConvertToMath,
    SetDefaultLanguage(String),
    /// `None` : revenir à la langue globale.
    SetNoteLanguage(Option<String>),
    SetMathConversion(bool),
    SetIndexing(bool),
}

/// Service de reconnaissance de l'application.
pub struct RecognitionService {
    pub settings: RecognitionSettings,
    pub index: HandwritingIndex,
    recognizer: Option<Recognizer>,
    math: Option<Box<dyn MathRecognizer>>,
    ocr: Option<Box<dyn nb_recognize::ocr::OcrEngine>>,
    /// Dernière reconnaissance par page (rattachement mots ↔ traits pour le surlignage).
    pages: BTreeMap<(Uuid, PageId), PageRecognition>,
    /// Pages disparues dont le segment de recherche est à retirer.
    removed: Vec<(Uuid, PageId)>,
    /// Pages PDF et images déjà lues (couche texte ou OCR) : (asset, page).
    ocr_done: std::collections::BTreeSet<(nb_model::ids::AssetHash, u32)>,
    /// Pages PDF et images à lire (au repos, hors du fil de l'interface).
    ocr_queue: std::collections::VecDeque<OcrTask>,
}

/// Page PDF ou image à lire.
#[derive(Clone)]
pub enum OcrTask {
    #[cfg(feature = "pdf")]
    Pdf { note: Uuid, asset: nb_model::ids::AssetHash, page: u32, source: nb_pdf::tiles::TileSource },
    Image { note: Uuid, asset: nb_model::ids::AssetHash, bytes: Vec<u8> },
}

impl OcrTask {
    fn key(&self) -> (nb_model::ids::AssetHash, u32) {
        match self {
            #[cfg(feature = "pdf")]
            OcrTask::Pdf { asset, page, .. } => (*asset, *page),
            OcrTask::Image { asset, .. } => (*asset, 0),
        }
    }
}

/// Réglage : pages PDF et images déjà lues (JSON).
pub const OCR_DONE_KEY: &str = "recognize/ocr-done";

/// Modèle de vue de la reconnaissance (réglages, menu Convertir, Note Info).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RecognitionRecord {
    /// Moteur d'écriture (`None` : aucun).
    pub backend: Option<String>,
    pub math_available: bool,
    pub ocr_available: bool,
    pub default_language: String,
    /// Langue propre à la note demandée (`None` : langue globale).
    pub note_language: Option<String>,
    pub languages: Vec<LanguageView>,
    pub math_conversion: bool,
    pub indexing: bool,
    pub pending: u32,
    pub indexed: u32,
    pub failed: u32,
    /// Pages PDF et images en attente de lecture.
    pub ocr_pending: u32,
    /// Paquets de modèles (`ppocr`, `mfr`, `ocrs`) : taille, état, progression.
    pub packs: Vec<crate::recognize_models::ModelPackView>,
}

impl Default for RecognitionService {
    fn default() -> Self {
        RecognitionService {
            settings: RecognitionSettings::default(),
            index: HandwritingIndex::new(),
            recognizer: None,
            math: None,
            ocr: None,
            pages: BTreeMap::new(),
            removed: Vec::new(),
            ocr_done: Default::default(),
            ocr_queue: Default::default(),
        }
    }
}

/// Traits sélectionnés, regroupés par page (la page qui en a le plus est retenue).
fn selection_strokes(ed: &EditorController) -> Option<(PageId, Vec<InkStroke>, Vec<EntityId>)> {
    let all = entity_strokes(ed.note.state(), &ed.selection);
    let mut by_page: BTreeMap<PageId, Vec<InkStroke>> = BTreeMap::new();
    for (p, s) in all {
        by_page.entry(p).or_default().push(s);
    }
    let (page, strokes) = by_page.into_iter().max_by_key(|(_, v)| v.len())?;
    let mut ids: Vec<EntityId> = strokes.iter().map(|s| s.id).collect();
    ids.sort();
    ids.dedup();
    Some((page, strokes, ids))
}

/// Coin haut-gauche d'une page (document).
fn page_origin(ed: &EditorController, page: PageId) -> Option<(f32, f32)> {
    ed.pages.iter().find(|p| p.id == page).map(|p| (p.rect.min.x, p.rect.min.y))
}

impl RecognitionService {
    pub fn new(settings: RecognitionSettings) -> Self {
        RecognitionService { settings, ..Default::default() }
    }

    /// Charge réglages et état de l'index.
    pub fn load(store: &dyn LibraryStore) -> Self {
        let settings = RecognitionSettings::load(store);
        let index = store.setting(INDEX_KEY).ok().flatten().and_then(|b| HandwritingIndex::from_json(&String::from_utf8_lossy(&b))).unwrap_or_default();
        let ocr_done = store
            .setting(OCR_DONE_KEY)
            .ok()
            .flatten()
            .and_then(|b| serde_json::from_slice::<Vec<(nb_model::ids::AssetHash, u32)>>(&b).ok())
            .map(|v| v.into_iter().collect())
            .unwrap_or_default();
        RecognitionService { settings, index, ocr_done, ..Default::default() }
    }

    /// Persiste réglages et index.
    pub fn persist(&self, store: &dyn LibraryStore) {
        self.settings.save(store);
        let _ = store.set_setting(INDEX_KEY, self.index.to_json().as_bytes());
        if let Ok(b) = serde_json::to_vec(&self.ocr_done.iter().collect::<Vec<_>>()) {
            let _ = store.set_setting(OCR_DONE_KEY, &b);
        }
    }

    /// Modèle de vue ; `note` : la note dont on montre la langue propre.
    pub fn record(&self, note: Option<Uuid>) -> RecognitionRecord {
        let st = self.stats();
        RecognitionRecord {
            backend: self.backend_name(),
            math_available: self.has_math_backend(),
            ocr_available: self.has_ocr_backend(),
            default_language: self.settings.default_language.clone(),
            note_language: note.and_then(|n| self.settings.note_languages.get(&n).cloned()),
            languages: self.languages(),
            math_conversion: self.settings.math_conversion,
            indexing: self.settings.indexing,
            pending: st.pending as u32,
            indexed: st.indexed as u32,
            failed: st.failed as u32,
            ocr_pending: self.ocr_queue.len() as u32,
            packs: Vec::new(),
        }
    }

    // ------------------------------------------------------- lecture des pages (OCR)

    /// Met en file les pages PDF (fonds de page) et les images d'une note qui n'ont pas encore
    /// été lues. `assets` : octets d'une image du stockage.
    pub fn queue_note_ocr(&mut self, ed: &EditorController, #[cfg(feature = "pdf")] pdf: Option<&crate::pdf::PdfService>, assets: &dyn Fn(&nb_model::ids::AssetHash) -> Option<Vec<u8>>) {
        let state = ed.note.state();
        let queued: std::collections::BTreeSet<_> = self.ocr_queue.iter().map(|t| t.key()).collect();
        #[cfg(feature = "pdf")]
        if let Some(svc) = pdf {
            for p in state.pages() {
                let bg = p.props.background.value.clone();
                let (Some(src), Some(rank)) = (bg.pdf.as_ref(), state.pdf_page_index(p.id)) else { continue };
                let key = (src.meta.hash, rank);
                if self.ocr_done.contains(&key) || queued.contains(&key) {
                    continue;
                }
                let Ok(doc) = svc.cache.get(&src.meta.hash) else { continue };
                if let Ok(source) = nb_pdf::tiles::TileSource::for_page(doc, rank, &bg, nb_pdf::night::Inversion::None) {
                    self.ocr_queue.push_back(OcrTask::Pdf { note: ed.note_id, asset: src.meta.hash, page: rank, source });
                }
            }
        }
        for e in state.live_entities() {
            let EntityBody::Block(b) = &e.body else { continue };
            if b.state.kind.value != BlockKind::Image {
                continue;
            }
            let Some(img) = b.state.image.value.as_ref() else { continue };
            let key = (img.meta.hash, 0);
            if self.ocr_done.contains(&key) || queued.contains(&key) || self.ocr_queue.iter().any(|t| t.key() == key) {
                continue;
            }
            if let Some(bytes) = assets(&img.meta.hash) {
                self.ocr_queue.push_back(OcrTask::Image { note: ed.note_id, asset: img.meta.hash, bytes });
            }
        }
    }

    /// Pages et images en attente de lecture.
    pub fn ocr_pending(&self) -> usize {
        self.ocr_queue.len()
    }

    /// Au repos : confie au fil de fond la prochaine tâche (écriture de la note `note`, sinon une
    /// page à lire). Une tâche à la fois. Renvoie vrai si une tâche est partie.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn pump_worker(&mut self, worker: &mut crate::recognize_worker::RecognitionWorker, note: Option<(Uuid, &NoteState)>) -> bool {
        if worker.busy() || !self.settings.indexing {
            return false;
        }
        if let Some((n, state)) = note {
            if let Some((jn, page, sig)) = self.index.next_job() {
                if jn == n {
                    let strokes = page_strokes(state, page);
                    let lang = self.settings.language_for(n);
                    worker.submit(crate::recognize_worker::WorkerJob::Handwriting { note: n, page, sig, strokes, lang });
                    return true;
                }
            }
        }
        if let Some(t) = self.ocr_queue.pop_front() {
            let job = match t {
                #[cfg(feature = "pdf")]
                OcrTask::Pdf { note, asset, page, source } => crate::recognize_worker::WorkerJob::PdfPage { note, asset, page, source, lang: self.settings.language_for(note) },
                OcrTask::Image { note, asset, bytes } => crate::recognize_worker::WorkerJob::Image { note, asset, bytes, lang: self.settings.language_for(note) },
            };
            worker.submit(job);
            return true;
        }
        false
    }

    /// Verse les résultats du fil de fond dans l'index et la recherche. Renvoie le nombre de
    /// résultats appliqués.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn apply_worker(&mut self, done: Vec<crate::recognize_worker::WorkerDone>, search: &mut SearchService, now: i64) -> usize {
        use crate::recognize_worker::WorkerDone as D;
        for (n, page) in std::mem::take(&mut self.removed) {
            search.set_handwriting(n, &nb_search::HandwritingResult { page, language: String::new(), words: Vec::new() }, now);
        }
        let n = done.len();
        for d in done {
            match d {
                D::Handwriting { note, page, sig, result } => match result {
                    Ok(rec) => {
                        let words = rec.lines.iter().map(|l| l.words.len()).sum();
                        search.set_handwriting(note, &rec.to_search(page), now);
                        self.pages.insert((note, page), rec);
                        self.index.complete(note, page, sig, Ok(words));
                    }
                    Err(e) => self.index.complete(note, page, sig, Err(e)),
                },
                D::PageText { note, asset, page, result } => {
                    // Échec (moteur absent) : pas marqué lu, réessayé à la prochaine ouverture.
                    if let Ok(t) = result {
                        if let Some(t) = t {
                            search.set_page_text(note, &t, now);
                        }
                        self.ocr_done.insert((asset, page));
                    }
                }
            }
        }
        n
    }

    /// Moteur d'écriture (Vision, Windows Ink, TrOCR…). Les pages sont à reconnaître à nouveau.
    pub fn set_backend(&mut self, backend: Box<dyn HandwritingRecognizer>) {
        self.recognizer = Some(Recognizer::new(backend));
        self.index.invalidate_all();
    }

    /// Moteur de maths (Pix2Text MFR…).
    pub fn set_math_backend(&mut self, backend: Box<dyn MathRecognizer>) {
        self.math = Some(backend);
    }

    /// Moteur d'OCR (PDF scannés, images). Défaut conseillé :
    /// `nb_recognize::backends::default_ocr` (Vision sur Apple, PP-OCRv5 ailleurs, ocrs en repli).
    pub fn set_ocr_backend(&mut self, backend: Box<dyn nb_recognize::ocr::OcrEngine>) {
        self.ocr = Some(backend);
    }

    pub fn has_ocr_backend(&self) -> bool {
        self.ocr.is_some()
    }

    /// OCR d'une page PDF ou d'une image vers la recherche (sautée si la page a une couche texte).
    /// Renvoie le nombre de caractères indexés (`Ok(0)` : rien à faire).
    #[allow(clippy::too_many_arguments)]
    pub fn ocr_into_search(
        &mut self,
        note: Uuid,
        image: &nb_recognize::ocr::RgbImage<'_>,
        existing_text_chars: usize,
        asset: nb_model::ids::AssetHash,
        page: u32,
        page_size_pt: (f32, f32),
        search: &mut SearchService,
        now: i64,
    ) -> Result<usize, String> {
        let lang = self.settings.language_for(note);
        let Some(engine) = self.ocr.as_deref_mut() else { return Err(crate::i18n::t("recognize-ocr-unavailable")) };
        match ocr_page(engine, image, existing_text_chars, asset, page, page_size_pt, &[lang])? {
            Some(t) => {
                let n = t.chars.len();
                search.set_page_text(note, &t, now);
                Ok(n)
            }
            None => Ok(0),
        }
    }

    pub fn has_backend(&self) -> bool {
        self.recognizer.is_some()
    }

    pub fn has_math_backend(&self) -> bool {
        self.math.is_some()
    }

    /// Nom du moteur courant.
    pub fn backend_name(&self) -> Option<String> {
        self.recognizer.as_ref().map(|r| r.backend.info().name)
    }

    /// Les 23 langues, avec leur disponibilité pour le moteur courant.
    pub fn languages(&self) -> Vec<LanguageView> {
        LANGUAGES
            .iter()
            .map(|l| LanguageView { tag: l.tag.into(), name: l.name.into(), available: self.recognizer.as_ref().is_some_and(|r| r.backend.supports(l)) })
            .collect()
    }

    /// Applique une commande ; `Ok(Some(_))` pour les conversions.
    pub fn apply(&mut self, ed: &mut EditorController, cmd: RecognizeCommand) -> Result<Option<ConvertOutcome>, ConvertError> {
        match cmd {
            RecognizeCommand::ConvertToText => self.convert_selection_to_text(ed).map(Some),
            RecognizeCommand::ConvertToMath => self.convert_selection_to_math(ed).map(Some),
            RecognizeCommand::SetDefaultLanguage(t) => {
                if let Some(l) = Language::from_tag(&t) {
                    self.settings.default_language = l.tag.into();
                    self.index.invalidate_all();
                }
                Ok(None)
            }
            RecognizeCommand::SetNoteLanguage(t) => {
                match t.as_deref().and_then(Language::from_tag) {
                    Some(l) => {
                        self.settings.note_languages.insert(ed.note_id, l.tag.into());
                    }
                    None => {
                        self.settings.note_languages.remove(&ed.note_id);
                    }
                }
                self.note_changed(ed.note_id, ed.note.state());
                Ok(None)
            }
            RecognizeCommand::SetMathConversion(on) => {
                self.settings.math_conversion = on;
                Ok(None)
            }
            RecognizeCommand::SetIndexing(on) => {
                self.settings.indexing = on;
                self.index.paused = !on;
                Ok(None)
            }
        }
    }

    /// Reconnaît la sélection (sans rien modifier).
    pub fn recognize_selection(&mut self, ed: &EditorController) -> Result<(PageId, Vec<EntityId>, BBox, PageRecognition), ConvertError> {
        let (page, strokes, ids) = selection_strokes(ed).ok_or(ConvertError::NoInk)?;
        let lang = self.settings.language_for(ed.note_id);
        let r = self.recognizer.as_mut().ok_or(ConvertError::NoEngine)?;
        let rec = r.recognize(&strokes, &lang).map_err(|e| ConvertError::Engine(e.to_string()))?;
        Ok((page, ids, bbox_of(&strokes), rec))
    }

    /// Convertir → Texte.
    pub fn convert_selection_to_text(&mut self, ed: &mut EditorController) -> Result<ConvertOutcome, ConvertError> {
        if ed.read_only {
            return Err(ConvertError::ReadOnly);
        }
        let (page, ids, bb, rec) = self.recognize_selection(ed)?;
        let text = rec.text();
        if text.trim().is_empty() {
            return Err(ConvertError::NothingRecognized);
        }
        ed.close_group();
        ed.note.undo_manager().begin_group();
        let props = nb_model::entities::BlockProps { kind: BlockKind::Text, size: Size::new(bb.width().max(120.0) + 16.0, bb.height().max(24.0) + 8.0), ..Default::default() };
        let block = ed.note.create_block(page, Point::new(bb.x0, bb.y0), props, None);
        ed.note.insert_text(block, 0, &text);
        ed.note.commit(Payload::SetDeleted { delete: ids.iter().map(|i| DeleteTarget::Entity(*i)).collect(), revive: Vec::new() });
        ed.note.undo_manager().end_group();
        ed.selection = vec![block];
        ed.bump();
        Ok(ConvertOutcome::Text { block, text })
    }

    /// LaTeX de la sélection (moteur de maths ; à défaut, le texte reconnu).
    pub fn recognize_selection_latex(&mut self, ed: &EditorController) -> Result<(PageId, Vec<EntityId>, BBox, String), ConvertError> {
        let (page, strokes, ids) = selection_strokes(ed).ok_or(ConvertError::NoInk)?;
        let bb = bbox_of(&strokes);
        let latex = if let Some(m) = self.math.as_mut() {
            m.recognize(&render_formula(&strokes)).map_err(|e| ConvertError::Engine(e.to_string()))?.latex
        } else {
            let lang = self.settings.language_for(ed.note_id);
            let r = self.recognizer.as_mut().ok_or(ConvertError::NoEngine)?;
            r.recognize(&strokes, &lang).map_err(|e| ConvertError::Engine(e.to_string()))?.paragraph()
        };
        if latex.trim().is_empty() {
            return Err(ConvertError::NothingRecognized);
        }
        Ok((page, ids, bb, latex))
    }

    /// Convertir → Maths : bloc Maths à la place de l'encre (couleur de l'encre conservée).
    #[cfg(feature = "text")]
    pub fn convert_selection_to_math(&mut self, ed: &mut EditorController) -> Result<ConvertOutcome, ConvertError> {
        if ed.read_only {
            return Err(ConvertError::ReadOnly);
        }
        if !self.settings.math_conversion {
            return Err(ConvertError::MathDisabled);
        }
        let (page, ids, bb, latex) = self.recognize_selection_latex(ed)?;
        let color = ids.iter().find_map(|i| match ed.note.state().live_entity(*i).map(|e| &e.body) {
            Some(EntityBody::Ink(ink)) => Some(ink.state.color.value),
            _ => None,
        });
        let (ox, oy) = page_origin(ed, page).unwrap_or((0.0, 0.0));
        ed.close_group();
        ed.note.undo_manager().begin_group();
        let block = ed.insert_math(&latex, Some(nb_ink::vec2(ox + bb.x0, oy + bb.y0)));
        if let Some(c) = color {
            let patch = nb_model::entities::BlockPatch { math_color: Some(Some(c)), ..Default::default() };
            ed.note.commit(Payload::ModifyBlocks { blocks: vec![block], placement: Box::default(), patch: Box::new(patch) });
        }
        ed.note.commit(Payload::SetDeleted { delete: ids.iter().map(|i| DeleteTarget::Entity(*i)).collect(), revive: Vec::new() });
        ed.note.undo_manager().end_group();
        ed.selection = vec![block];
        ed.bump();
        Ok(ConvertOutcome::Math { block, latex })
    }

    /// Sans la fonction `text`, pas de bloc Maths : le LaTeX est seulement renvoyé par
    /// [`RecognitionService::recognize_selection_latex`].
    #[cfg(not(feature = "text"))]
    pub fn convert_selection_to_math(&mut self, ed: &mut EditorController) -> Result<ConvertOutcome, ConvertError> {
        let _ = ed;
        Err(ConvertError::Engine(crate::i18n::t("recognize-math-blocks-unavailable")))
    }

    // ------------------------------------------------------------------ index

    /// Pages d'une note (ouverture, ops appliquées) : met en file celles qui ont changé.
    /// Renvoie les pages disparues (leur segment est retiré de la recherche par `pump`).
    pub fn note_changed(&mut self, note: Uuid, state: &NoteState) -> Vec<PageId> {
        let lang = self.settings.language_for(note);
        let pages: Vec<(PageId, u64)> = state.pages().map(|p| (p.id, signature(&page_strokes(state, p.id)))).collect();
        let gone = self.index.note_pages(note, &pages, lang.tag);
        for p in &gone {
            self.pages.remove(&(note, *p));
            self.removed.push((note, *p));
        }
        gone
    }

    /// Éditeur ouvert : met à jour la file et donne la priorité à cette note.
    pub fn on_editor(&mut self, ed: &EditorController) {
        self.note_changed(ed.note_id, ed.note.state());
        self.index.prioritize(ed.note_id);
    }

    /// Reconnaît **une** page en attente de la note `note` (au repos) et l'envoie à la
    /// recherche. Renvoie vrai si du travail a été fait.
    pub fn pump(&mut self, note: Uuid, state: &NoteState, search: &mut SearchService, now: i64) -> bool {
        for (n, page) in std::mem::take(&mut self.removed) {
            search.set_handwriting(n, &nb_search::HandwritingResult { page, language: String::new(), words: Vec::new() }, now);
        }
        if !self.settings.indexing {
            return false;
        }
        let Some(r) = self.recognizer.as_mut() else { return false };
        let Some((n, page, sig)) = self.index.next_job() else { return false };
        if n != note {
            return false;
        }
        let strokes = page_strokes(state, page);
        let lang = self.settings.language_for(note);
        if !r.backend.supports(&lang) {
            self.index.complete(note, page, sig, Err(crate::i18n::t_args("recognize-language-unsupported", &[("language", crate::i18n::Arg::Str(lang.tag.to_string()))])));
            return true;
        }
        match r.recognize(&strokes, &lang) {
            Ok(rec) => {
                let words = rec.lines.iter().map(|l| l.words.len()).sum();
                search.set_handwriting(note, &rec.to_search(page), now);
                self.pages.insert((note, page), rec);
                self.index.complete(note, page, sig, Ok(words));
            }
            Err(e) => self.index.complete(note, page, sig, Err(e.to_string())),
        }
        true
    }

    /// Prochaine note à indexer (à ouvrir par l'application si ce n'est pas l'éditeur courant).
    pub fn next_note(&self) -> Option<Uuid> {
        self.index.next_job().map(|j| j.0)
    }

    pub fn stats(&self) -> IndexStats {
        self.index.stats()
    }

    /// Résultat de la dernière reconnaissance d'une page.
    pub fn page_result(&self, note: Uuid, page: PageId) -> Option<&PageRecognition> {
        self.pages.get(&(note, page))
    }

    /// Note supprimée.
    pub fn remove_note(&mut self, note: Uuid) {
        self.index.remove_note(note);
        self.pages.retain(|(n, _), _| *n != note);
        self.settings.note_languages.remove(&note);
    }
}

// ------------------------------------------------------ exécution (coquilles natives)

/// Tout ce qu'une coquille native branche pour la reconnaissance : dossier des modèles,
/// téléchargements, fil de fond, service installé ([`install`]), persistance au repos.
#[cfg(not(target_arch = "wasm32"))]
pub struct RecognitionRuntime {
    pub models: crate::recognize_models::ModelStore,
    #[cfg(feature = "recognize-download")]
    pub downloads: crate::recognize_models::ModelDownloads,
    worker: Option<crate::recognize_worker::RecognitionWorker>,
    /// Dossier local à copier (`DOWZE_NOTE_MODELS_SRC`).
    pub models_src: Option<std::path::PathBuf>,
    /// Hébergement des artefacts Dowze Note (`DOWZE_NOTE_MODELS_BASE`).
    pub models_base: String,
    dirty: bool,
    last_persist: i64,
}

#[cfg(not(target_arch = "wasm32"))]
impl RecognitionRuntime {
    /// Dossier des modèles dans le cache de l'application.
    pub fn new(models_dir: impl Into<std::path::PathBuf>) -> Self {
        RecognitionRuntime {
            models: crate::recognize_models::ModelStore::new(models_dir),
            #[cfg(feature = "recognize-download")]
            downloads: Default::default(),
            worker: None,
            models_src: std::env::var_os("DOWZE_NOTE_MODELS_SRC").map(Into::into),
            models_base: std::env::var("DOWZE_NOTE_MODELS_BASE").unwrap_or_else(|_| crate::recognize_models::DEFAULT_MODELS_BASE.into()),
            dirty: false,
            last_persist: 0,
        }
    }

    /// Démarre avec les moteurs de la plateforme (Vision sur Apple, PP-OCRv5 / Pix2Text si
    /// leurs paquets sont prêts) : réglages et index relus du stockage.
    pub fn start(&mut self, store: &dyn LibraryStore) {
        let mut svc = RecognitionService::load(store);
        crate::recognize_models::install_backends(&mut svc, crate::recognize_models::platform_backends(&self.models));
        let models = self.models.clone();
        self.start_with(svc, move || {
            let mut b = crate::recognize_models::platform_backends(&models);
            b.math = None;
            b
        });
    }

    /// Démarre avec un service et des moteurs fournis (tests, captures scriptées).
    pub fn start_with(&mut self, svc: RecognitionService, worker: impl FnOnce() -> crate::recognize_models::Backends + Send + 'static) {
        install(svc);
        self.worker = Some(crate::recognize_worker::RecognitionWorker::spawn(worker));
    }

    /// Télécharge un paquet de modèles (`ppocr`, `mfr`, `ocrs`).
    pub fn download(&mut self, pack: &str) -> Result<(), String> {
        #[cfg(feature = "recognize-download")]
        {
            if self.downloads.start(&self.models, pack, self.models_src.clone(), self.models_base.clone()) {
                Ok(())
            } else {
                Err(crate::i18n::t("editor-feature-unavailable"))
            }
        }
        #[cfg(not(feature = "recognize-download"))]
        {
            let _ = pack;
            Err(crate::i18n::t("editor-feature-unavailable"))
        }
    }

    pub fn cancel_download(&mut self, pack: &str) {
        #[cfg(feature = "recognize-download")]
        self.downloads.cancel(pack);
        #[cfg(not(feature = "recognize-download"))]
        let _ = pack;
    }

    /// Supprime un paquet (le moteur qu'il portait est retiré au prochain démarrage).
    pub fn remove(&mut self, pack: &str) {
        if let Some(p) = crate::recognize_models::pack(pack) {
            self.models.remove(p);
        }
    }

    /// Vues des paquets.
    pub fn packs(&self) -> Vec<crate::recognize_models::ModelPackView> {
        crate::recognize_models::PACKS
            .iter()
            .map(|p| {
                #[cfg(feature = "recognize-download")]
                return self.downloads.view(&self.models, p);
                #[cfg(not(feature = "recognize-download"))]
                {
                    let st = self.models.status(p);
                    crate::recognize_models::ModelPackView { id: p.id.into(), size_mb: p.size_mb(), state: if st.ready { 2 } else { 0 }, fraction: if st.ready { 1.0 } else { 0.0 }, error: String::new() }
                }
            })
            .collect()
    }

    /// Modèle de vue (service + paquets).
    pub fn record(&self, note: Option<Uuid>) -> RecognitionRecord {
        let mut r = with_service(|s| s.record(note)).unwrap_or_default();
        r.packs = self.packs();
        r
    }

    /// Le fil de fond travaille-t-il ?
    pub fn busy(&self) -> bool {
        self.worker.as_ref().is_some_and(|w| w.busy())
    }

    /// Horloge (au repos) : téléchargements terminés (moteurs branchés), résultats du fil de
    /// fond, tâche suivante, persistance (10 s). `editor` : la note affichée (priorité).
    /// Renvoie les paquets téléchargés depuis le dernier appel (`Ok`) ou en échec.
    pub fn tick(&mut self, now: i64, editor: Option<&EditorController>, search: &mut SearchService, store: &dyn LibraryStore) -> Vec<(String, Result<(), String>)> {
        let mut finished = Vec::new();
        #[cfg(feature = "recognize-download")]
        for d in self.downloads.poll() {
            if d.result.is_ok() {
                // Moteurs nouvellement disponibles : maths tout de suite, OCR / écriture au fil.
                let b = crate::recognize_models::platform_backends(&self.models);
                with_service(|s| {
                    if d.pack == "mfr" {
                        if let Some(m) = b.math {
                            s.set_math_backend(m);
                        }
                    } else {
                        if !s.has_backend() {
                            if let Some(h) = b.handwriting {
                                s.set_backend(h);
                            }
                        }
                        if !s.has_ocr_backend() {
                            if let Some(o) = b.ocr {
                                s.set_ocr_backend(o);
                            }
                        }
                    }
                });
                if d.pack != "mfr" {
                    let models = self.models.clone();
                    self.worker = Some(crate::recognize_worker::RecognitionWorker::spawn(move || {
                        let mut b = crate::recognize_models::platform_backends(&models);
                        b.math = None;
                        b
                    }));
                }
            }
            finished.push((d.pack, d.result));
        }
        if let Some(w) = self.worker.as_mut() {
            let done = w.poll();
            if !done.is_empty() {
                self.dirty = true;
                with_service(|s| s.apply_worker(done, search, now));
            }
            if let Some(ed) = editor {
                with_service(|s| s.on_editor(ed));
            }
            let note = editor.map(|e| (e.note_id, e.note.state()));
            with_service(|s| s.pump_worker(w, note));
        }
        if self.dirty && now - self.last_persist > 10_000 {
            self.dirty = false;
            self.last_persist = now;
            with_service(|s| s.persist(store));
        }
        finished
    }
}

// ------------------------------------------------- service de l'application

thread_local! {
    static SERVICE: std::cell::RefCell<Option<RecognitionService>> = const { std::cell::RefCell::new(None) };
}

/// Installe le service (au démarrage de la coquille, avec ses moteurs) : il sert la commande
/// `EditCommand::ConvertSelection` de l'éditeur. Un service par fil (celui de l'interface).
pub fn install(svc: RecognitionService) {
    SERVICE.with(|s| *s.borrow_mut() = Some(svc));
}

/// Retire le service installé.
pub fn uninstall() -> Option<RecognitionService> {
    SERVICE.with(|s| s.borrow_mut().take())
}

/// Accès au service installé (indexation au repos, réglages, langues).
pub fn with_service<R>(f: impl FnOnce(&mut RecognitionService) -> R) -> Option<R> {
    SERVICE.with(|s| s.borrow_mut().as_mut().map(f))
}

/// `EditCommand::ConvertSelection` : Texte, Maths (LaTeX) ou Graphique (fonction `plot`).
pub(crate) fn convert_command(ed: &mut EditorController, target: crate::commands::ConvertTarget) -> crate::commands::EditReply {
    use crate::commands::{entity_key, ConvertTarget, EditReply};
    let error = |m: String| EditReply::Error { message: m };
    let installed = SERVICE.with(|s| s.borrow().as_ref().is_some_and(|svc| svc.has_backend() || svc.has_math_backend()));
    if !installed {
        return error(crate::i18n::t("editor-feature-unavailable"));
    }
    if ed.selection.is_empty() {
        return error(crate::i18n::t("editor-empty-selection"));
    }
    let r = with_service(|svc| match target {
        ConvertTarget::Text => svc.convert_selection_to_text(ed).map(|o| match o {
            ConvertOutcome::Text { block, .. } | ConvertOutcome::Math { block, .. } => block,
        }).map_err(|e| e.to_string()),
        ConvertTarget::Latex => svc.convert_selection_to_math(ed).map(|o| match o {
            ConvertOutcome::Text { block, .. } | ConvertOutcome::Math { block, .. } => block,
        }).map_err(|e| e.to_string()),
        ConvertTarget::Graph => {
            #[cfg(feature = "plot")]
            {
                crate::graph::insert_graph_from_selection(svc, ed).map(|g| g.graph).map_err(|e| e.to_string())
            }
            #[cfg(not(feature = "plot"))]
            {
                Err(crate::i18n::t("editor-feature-unavailable"))
            }
        }
    });
    match r {
        Some(Ok(id)) => EditReply::Created { id: entity_key(id) },
        Some(Err(m)) => error(m),
        None => error(crate::i18n::t("editor-feature-unavailable")),
    }
}

// ---------------------------------------------------------------------- OCR

/// OCR d'une page PDF importée ou d'une image (fonction `recognize`) : renvoie le texte de page
/// pour la recherche, ou `None` si la page a déjà une couche texte.
pub fn ocr_page(
    engine: &mut dyn nb_recognize::ocr::OcrEngine,
    image: &nb_recognize::ocr::RgbImage<'_>,
    existing_text_chars: usize,
    asset: nb_model::ids::AssetHash,
    page: u32,
    page_size_pt: (f32, f32),
    langs: &[Language],
) -> Result<Option<nb_search::PdfPageText>, String> {
    if !nb_recognize::ocr::needs_ocr(existing_text_chars) {
        return Ok(None);
    }
    let lines = engine.recognize(image, langs).map_err(|e| e.to_string())?;
    let (sx, sy) = (page_size_pt.0 / image.width as f32, page_size_pt.1 / image.height as f32);
    Ok(Some(nb_recognize::ocr::to_page_text(&lines, asset, page, |x, y| (x * sx, y * sy))))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use nb_ink::{vec2, Brush, InkConstants, Stroke, StrokePoint};
    use nb_recognize::ink::StrokeId;
    use nb_recognize::recognizer::{BackendInfo, BackendKind, LineHyp, LineInput, RecognizeError, WordHyp};

    /// Faux moteur : chaque mot = un groupe de traits ; le texte vient d'une table fournie par
    /// le test (dans l'ordre gauche → droite des mots segmentés).
    pub(crate) struct Fake(pub Vec<&'static str>);

    impl HandwritingRecognizer for Fake {
        fn info(&self) -> BackendInfo {
            BackendInfo { id: "fake".into(), name: "Faux".into(), kind: BackendKind::OpenModel, online: false, licence: "—".into(), wasm: true }
        }
        fn languages(&self) -> Vec<Language> {
            LANGUAGES.to_vec()
        }
        fn recognize_line(&mut self, line: &LineInput<'_>, _lang: &Language) -> Result<LineHyp, RecognizeError> {
            let words: Vec<WordHyp> = line
                .words
                .iter()
                .enumerate()
                .map(|(i, w)| WordHyp {
                    text: self.0.get(i).copied().unwrap_or("?").into(),
                    alternatives: vec![],
                    confidence: Some(0.9),
                    bbox: None,
                    strokes: w.strokes.iter().map(|&k| line.strokes[k].id).collect::<Vec<StrokeId>>(),
                })
                .collect();
            let text = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
            Ok(LineHyp { text, words, confidence: Some(0.9) })
        }
    }

    pub(crate) struct FakeMath(pub &'static str);
    impl MathRecognizer for FakeMath {
        fn info(&self) -> BackendInfo {
            BackendInfo { id: "fake-math".into(), name: "Faux".into(), kind: BackendKind::OpenModel, online: false, licence: "—".into(), wasm: true }
        }
        fn recognize(&mut self, _image: &nb_recognize::raster::GrayImage) -> Result<nb_recognize::math::MathResult, RecognizeError> {
            Ok(nb_recognize::math::MathResult { latex: self.0.into(), confidence: Some(1.0) })
        }
    }

    /// Éditeur avec deux « mots » manuscrits (2 traits + 1 trait) sur la première page.
    pub(crate) fn editor_with_ink() -> (EditorController, Vec<EntityId>) {
        let mut ed = EditorController::blank(nb_model::ids::SiteId(3));
        let c = InkConstants::default();
        let page = ed.pages[0].id;
        let mk = |x: f32| {
            let pts: Vec<StrokePoint> = (0..12).map(|i| StrokePoint::new(vec2(x + i as f32 * 1.5, 100.0 + (i as f32 * 0.9).sin() * 8.0), 2.0)).collect();
            Stroke::new(Brush::ballpoint(&c), pts)
        };
        let payloads: Vec<Payload> = [100.0, 122.0, 200.0].iter().map(|&x| nb_ink::model::create_ink(page, &mk(x), None, None, &c)).collect();
        let ids = ed.note.commit_group(payloads);
        ed.bump();
        ed.selection = ids.clone();
        (ed, ids)
    }

    #[test]
    fn convert_to_text_single_undo_step() {
        let (mut ed, ids) = editor_with_ink();
        let mut svc = RecognitionService::default();
        assert_eq!(svc.convert_selection_to_text(&mut ed), Err(ConvertError::NoEngine));
        svc.set_backend(Box::new(Fake(vec!["bonjour", "monde"])));
        let out = svc.convert_selection_to_text(&mut ed).unwrap();
        let ConvertOutcome::Text { block, text } = out else { panic!() };
        assert_eq!(text, "bonjour monde");
        assert_eq!(ed.note.state().text(block).map(|t| t.plain_text()).as_deref(), Some("bonjour monde"));
        assert!(ids.iter().all(|i| ed.note.state().live_entity(*i).is_none()));
        assert!(ed.undo());
        assert!(ids.iter().all(|i| ed.note.state().live_entity(*i).is_some()));
        assert!(ed.note.state().live_entity(block).is_none());
        // Sélection vide.
        ed.selection.clear();
        assert_eq!(svc.convert_selection_to_text(&mut ed), Err(ConvertError::NoInk));
    }

    #[cfg(feature = "text")]
    #[test]
    fn convert_to_math() {
        let (mut ed, ids) = editor_with_ink();
        let mut svc = RecognitionService::default();
        svc.set_math_backend(Box::new(FakeMath("x^{2}+1")));
        let ConvertOutcome::Math { block, latex } = svc.convert_selection_to_math(&mut ed).unwrap() else { panic!() };
        assert_eq!(latex, "x^{2}+1");
        match &ed.note.state().live_entity(block).unwrap().body {
            EntityBody::Block(b) => {
                assert_eq!(b.state.kind.value, BlockKind::Math);
                assert_eq!(b.state.math_latex.value.as_deref(), Some("x^{2}+1"));
                assert!(b.state.math_color.value.is_some());
            }
            _ => panic!(),
        }
        assert!(ids.iter().all(|i| ed.note.state().live_entity(*i).is_none()));
        svc.settings.math_conversion = false;
        let (mut ed2, _) = editor_with_ink();
        assert_eq!(svc.convert_selection_to_math(&mut ed2), Err(ConvertError::MathDisabled));
    }

    #[test]
    fn background_index_feeds_search_with_stroke_ids() {
        let (ed, ids) = editor_with_ink();
        let mut svc = RecognitionService::default();
        let mut search = SearchService::default();
        svc.on_editor(&ed);
        assert_eq!(svc.stats().pending, 1);
        // Sans moteur : rien ne se passe.
        assert!(!svc.pump(ed.note_id, ed.note.state(), &mut search, 0));
        svc.set_backend(Box::new(Fake(vec!["photosynthèse", "chlorophylle"])));
        assert!(svc.pump(ed.note_id, ed.note.state(), &mut search, 0));
        assert_eq!(svc.stats().indexed, 1);
        assert_eq!(svc.stats().words, 2);
        let hits = search.search("photosynthese", 10, |_| true);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].snippets[0].source, crate::search::SnippetSource::Handwriting);
        // Rattachement : le premier mot porte les deux premiers traits.
        let rec = svc.page_result(ed.note_id, ed.pages[0].id).unwrap();
        let mut first = rec.lines[0].words[0].strokes.clone();
        first.sort();
        let mut want = ids[..2].to_vec();
        want.sort();
        assert_eq!(first, want);
        // Rien de neuf : pas de travail.
        svc.on_editor(&ed);
        assert!(!svc.pump(ed.note_id, ed.note.state(), &mut search, 0));
    }

    struct FakeOcr;
    impl nb_recognize::ocr::OcrEngine for FakeOcr {
        fn info(&self) -> BackendInfo {
            BackendInfo { id: "fake-ocr".into(), name: "Faux".into(), kind: BackendKind::OpenModel, online: false, licence: "—".into(), wasm: true }
        }
        fn languages(&self) -> Vec<Language> {
            LANGUAGES.to_vec()
        }
        fn recognize(&mut self, _i: &nb_recognize::ocr::RgbImage<'_>, _l: &[Language]) -> Result<Vec<nb_recognize::ocr::OcrLine>, RecognizeError> {
            let w = nb_recognize::ocr::OcrWord { text: "mitochondrie".into(), bbox: BBox::new(10.0, 10.0, 110.0, 30.0), confidence: None };
            Ok(vec![nb_recognize::ocr::OcrLine { text: "mitochondrie".into(), words: vec![w], bbox: BBox::new(10.0, 10.0, 110.0, 30.0) }])
        }
    }

    #[test]
    fn ocr_pages_feed_search_unless_text_layer() {
        let mut svc = RecognitionService::default();
        let mut search = SearchService::default();
        let note = nb_model::ids::Uuid(5);
        let img = vec![255u8; 3 * 200 * 100];
        let rgb = nb_recognize::ocr::RgbImage { width: 200, height: 100, data: &img };
        assert!(svc.ocr_into_search(note, &rgb, 0, nb_model::ids::AssetHash([1; 8]), 0, (400.0, 200.0), &mut search, 0).is_err());
        svc.set_ocr_backend(Box::new(FakeOcr));
        assert_eq!(svc.ocr_into_search(note, &rgb, 500, nb_model::ids::AssetHash([1; 8]), 0, (400.0, 200.0), &mut search, 0), Ok(0));
        assert_eq!(svc.ocr_into_search(note, &rgb, 0, nb_model::ids::AssetHash([1; 8]), 0, (400.0, 200.0), &mut search, 0), Ok(12));
        let doc = search.doc(note).unwrap();
        let seg = doc.segments.iter().find(|s| matches!(s.key, nb_search::SegmentKey::Pdf { .. })).unwrap();
        assert_eq!(seg.text, "mitochondrie");
        // Boîtes ramenées en pt de page (échelle 2).
        assert!((seg.boxes[0].origin.x - 20.0).abs() < 1e-3);
    }

    #[test]
    fn edit_command_hook() {
        use crate::commands::{ConvertTarget, EditCommand, EditReply};
        let (mut ed, _) = editor_with_ink();
        assert_eq!(ed.apply(EditCommand::ConvertSelection { target: ConvertTarget::Text }, 0.0), EditReply::Error { message: crate::i18n::t("editor-feature-unavailable") });
        let mut svc = RecognitionService::default();
        svc.set_backend(Box::new(Fake(vec!["un", "deux"])));
        install(svc);
        let r = ed.apply(EditCommand::ConvertSelection { target: ConvertTarget::Text }, 0.0);
        assert!(matches!(r, EditReply::Created { .. }), "{r:?}");
        ed.selection.clear();
        assert_eq!(ed.apply(EditCommand::ConvertSelection { target: ConvertTarget::Text }, 0.0), EditReply::Error { message: crate::i18n::t("editor-empty-selection") });
        assert!(uninstall().is_some());
    }

    #[test]
    fn language_settings() {
        let (mut ed, _) = editor_with_ink();
        let mut svc = RecognitionService::new(RecognitionSettings::for_device(&["fr-FR"]));
        assert_eq!(svc.settings.language_for(ed.note_id).tag, "fr");
        svc.apply(&mut ed, RecognizeCommand::SetNoteLanguage(Some("ja".into()))).unwrap();
        assert_eq!(svc.settings.language_for(ed.note_id).tag, "ja");
        svc.apply(&mut ed, RecognizeCommand::SetNoteLanguage(None)).unwrap();
        assert_eq!(svc.settings.language_for(ed.note_id).tag, "fr");
        svc.apply(&mut ed, RecognizeCommand::SetDefaultLanguage("de-AT".into())).unwrap();
        assert_eq!(svc.settings.language_for(ed.note_id).tag, "de");
        assert_eq!(svc.languages().len(), 23);
        assert!(svc.languages().iter().all(|l| !l.available));
        let srv = crate::store::memory_server();
        let c = srv.client();
        svc.persist(&c);
        let back = RecognitionService::load(&c);
        assert_eq!(back.settings, svc.settings);
    }

    /// Fil de fond : écriture de la note indexée, image lue par l'OCR, rien relu deux fois.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn worker_indexes_handwriting_and_reads_images() {
        use crate::recognize_worker::RecognitionWorker;
        let (mut ed, _) = editor_with_ink();
        let srv = crate::store::memory_server();
        let client = srv.client();
        let mut svc = RecognitionService::default();
        svc.set_backend(Box::new(Fake(vec!["bonjour", "le", "monde"])));
        let mut w = RecognitionWorker::spawn(|| crate::recognize_models::Backends { handwriting: Some(Box::new(Fake(vec!["bonjour", "le", "monde"]))), ocr: Some(Box::new(FakeOcr)), math: None });
        let mut search = SearchService::default();
        svc.on_editor(&ed);
        assert!(svc.pump_worker(&mut w, Some((ed.note_id, ed.note.state()))));
        assert!(!svc.pump_worker(&mut w, Some((ed.note_id, ed.note.state()))), "une tâche à la fois");
        let d = w.wait(std::time::Duration::from_secs(10)).expect("résultat de l'écriture");
        assert_eq!(svc.apply_worker(vec![d], &mut search, 1), 1);
        assert_eq!(svc.stats().indexed, 1);
        assert!(!search.search("bonjour", 10, |_| true).is_empty(), "mot de l'écriture trouvé");
        // Image insérée : lue par l'OCR au repos.
        let png = crate::images::tests::tiny_png();
        crate::images::insert_image(&mut ed, &client, &png, "cellule.png").unwrap();
        let assets = |h: &nb_model::ids::AssetHash| LibraryStore::asset(&client, h).ok().flatten();
        svc.queue_note_ocr(&ed, None, &assets);
        assert_eq!(svc.ocr_pending(), 1);
        svc.on_editor(&ed);
        assert!(svc.pump_worker(&mut w, Some((ed.note_id, ed.note.state()))));
        let d = w.wait(std::time::Duration::from_secs(10)).expect("résultat de l'OCR");
        svc.apply_worker(vec![d], &mut search, 2);
        assert!(!search.search("mitochondrie", 10, |_| true).is_empty(), "texte de l'image trouvé");
        // Déjà lue : pas remise en file ; l'état survit à la persistance.
        svc.queue_note_ocr(&ed, None, &assets);
        assert_eq!(svc.ocr_pending(), 0);
        svc.persist(&client);
        let mut back = RecognitionService::load(&client);
        back.queue_note_ocr(&ed, None, &assets);
        assert_eq!(back.ocr_pending(), 0);
        let rec = back.record(Some(ed.note_id));
        assert_eq!(rec.languages.len(), 23);
        assert!(rec.backend.is_none());
    }
}
