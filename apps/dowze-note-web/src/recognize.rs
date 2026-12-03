//! Reconnaissance (`nb_app::recognize`, `nb-recognize`) et graphes (`nb_app::graph`) côté Web.
//!
//! Le cœur (segmentation en lignes, rendu des lignes en image, index de l'écriture, langues,
//! conversions en une étape d'annulation) reste dans la page ; **le réseau de neurones tourne
//! dans un Web Worker chargé à la demande** (`web/recognize-worker.mjs`, module `pkg-recognize` :
//! rten + PP-OCRv5 ; ≈ 1,2 Mo gzip), modèles téléchargés une fois dans la Cache API
//! (≈ 20,7 Mo : détecteur mobile v5 + reconnaisseurs `latin` / `english`).
//!
//! * **Écriture → texte** : le moteur de la page ([`WorkerLines`]) rend chaque ligne comme
//!   `PaddleHandwriting` et lit le résultat dans un cache ; à la première passe, les lignes
//!   absentes sont envoyées au worker, puis la conversion est rejouée (mêmes lignes, cache
//!   plein) : `EditCommand::ConvertSelection` reste synchrone.
//! * **Écriture → LaTeX** : par le serveur (`POST /v1/handwriting/recognize`, `mode: "math"`,
//!   §15) ; sur option, Pix2Text MFR local (≈ 120 Mo, téléchargé à la demande).
//! * **Écriture → graphique** : texte reconnu → fonction → graphe (`plot`).
//! * **Recherche dans l'écriture** : pages en attente reconnues au repos (une à la fois), une
//!   fois le modèle présent.
//! * **OCR** des pages PDF sans couche texte et des images de la note ouverte → recherche
//!   (`SearchService::set_page_text`), rendu de la page dans le worker PDF, lecture dans le
//!   worker de reconnaissance.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use dioxus::prelude::*;
use nb_app::commands::{ConvertTarget, EditCommand, EditReply};
use nb_app::recognize::RecognitionService;
use nb_model::entities::EntityBody;
use nb_recognize::lang::{Language, Script, LANGUAGES};
use nb_recognize::math::{MathRecognizer, MathResult};
use nb_recognize::raster::{render, GrayImage, RasterOptions};
use nb_recognize::recognizer::{BackendInfo, BackendKind, HandwritingRecognizer, LineHyp, LineInput, RecognizeError};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::core::{self, with};
use crate::ui::{use_rev, Icon};

/// Réglages de la page (en plus de `recognize/settings` de nb-app).
const MODELS_KEY: &str = "dowzeNote.web.models.url";
const LOCAL_MATH_KEY: &str = "dowzeNote.web.math.local";
const OCR_DONE_KEY: &str = "dowzeNote.web.ocr.done";

type Cache = Rc<RefCell<HashMap<u64, (String, f32)>>>;
type Misses = Rc<RefCell<Vec<(u64, GrayImage, &'static str)>>>;

#[derive(Default)]
struct Worker {
    worker: Option<web_sys::Worker>,
    next: u32,
    pending: HashMap<u32, futures_channel::oneshot::Sender<Result<JsValue, String>>>,
    /// Modèles chargés dans le worker.
    loaded: BTreeSet<String>,
    /// Modèles présents dans la Cache API.
    cached: BTreeSet<String>,
    /// Téléchargement : fichiers lus, octets.
    progress: Option<(u32, f64)>,
}

thread_local! {
    static W: RefCell<Worker> = RefCell::new(Worker::default());
    static CACHE: Cache = Rc::new(RefCell::new(HashMap::new()));
    static MISSES: Misses = Rc::new(RefCell::new(Vec::new()));
    /// LaTeX de la prochaine conversion en maths (serveur ou modèle local).
    static LATEX: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    static BUSY: Cell<bool> = const { Cell::new(false) };
    static INDEXING: Cell<bool> = const { Cell::new(false) };
    static OCR_RUNNING: Cell<bool> = const { Cell::new(false) };
    static GRAPH_EDIT: RefCell<Option<GraphForm>> = const { RefCell::new(None) };
}

// ------------------------------------------------------------------------ worker

fn get(v: &JsValue, k: &str) -> JsValue {
    js_sys::Reflect::get(v, &JsValue::from_str(k)).unwrap_or(JsValue::UNDEFINED)
}

fn obj(pairs: &[(&str, JsValue)]) -> js_sys::Object {
    let o = js_sys::Object::new();
    for (k, v) in pairs {
        let _ = js_sys::Reflect::set(&o, &JsValue::from_str(k), v);
    }
    o
}

fn on_message(e: web_sys::MessageEvent) {
    let d = e.data();
    let id = get(&d, "id").as_f64().unwrap_or(-1.0) as u32;
    match get(&d, "t").as_string().as_deref() {
        Some("progress") => {
            let files = get(&d, "files").as_f64().unwrap_or(0.0) as u32;
            let bytes = get(&d, "loaded").as_f64().unwrap_or(0.0);
            W.with(|w| w.borrow_mut().progress = Some((files, bytes)));
            core::refresh();
        }
        Some("ok") | Some("fail") => {
            let r = match get(&d, "err").as_string() {
                Some(e) => Err(e),
                None => Ok(get(&d, "v")),
            };
            if let Some(tx) = W.with(|w| w.borrow_mut().pending.remove(&id)) {
                let _ = tx.send(r);
            }
        }
        _ => {}
    }
}

fn worker() -> Option<web_sys::Worker> {
    W.with(|w| {
        let mut w = w.borrow_mut();
        if w.worker.is_none() {
            let base = crate::util::document().base_uri().ok().flatten().unwrap_or_default();
            let dir = base.rsplit_once('/').map(|(a, _)| format!("{a}/")).unwrap_or_default();
            let opts = web_sys::WorkerOptions::new();
            opts.set_type(web_sys::WorkerType::Module);
            match web_sys::Worker::new_with_options(&format!("{dir}recognize-worker.mjs"), &opts) {
                Ok(wk) => {
                    let cb = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(on_message);
                    wk.set_onmessage(Some(cb.as_ref().unchecked_ref()));
                    cb.forget();
                    w.worker = Some(wk);
                }
                Err(e) => log::error!("worker de reconnaissance indisponible : {e:?}"),
            }
        }
        w.worker.clone()
    })
}

async fn call(t: &str, fields: &[(&str, JsValue)], transfer: Option<js_sys::Array>) -> Result<JsValue, String> {
    let wk = worker().ok_or(crate::util::t("web-recognize-worker-reconnaissance-indisponible"))?;
    let (tx, rx) = futures_channel::oneshot::channel();
    let id = W.with(|w| {
        let mut w = w.borrow_mut();
        w.next += 1;
        let id = w.next;
        w.pending.insert(id, tx);
        id
    });
    let mut all = vec![("t", JsValue::from_str(t)), ("id", JsValue::from_f64(id as f64))];
    all.extend(fields.iter().map(|(k, v)| (*k, v.clone())));
    let m = obj(&all);
    let r = match transfer {
        Some(tr) => wk.post_message_with_transfer(&m, &tr),
        None => wk.post_message(&m),
    };
    r.map_err(|e| format!("{e:?}"))?;
    rx.await.map_err(|_| {crate::util::t("web-recognize-worker-interrompu")}.to_string())?
}

fn setting(k: &str) -> Option<String> {
    core::try_with(|c| nb_app::store::LibraryStore::setting(&c.lib.store, k).ok().flatten().and_then(|b| String::from_utf8(b).ok())).flatten()
}

fn set_setting(k: &str, v: &str) {
    let _ = core::try_with(|c| nb_app::store::LibraryStore::set_setting(&c.lib.store, k, v.as_bytes()));
}

/// Adresse des modèles (`models/` à côté de l'app par défaut ; réglable pour un CDN).
pub fn models_base() -> String {
    setting(MODELS_KEY).filter(|s| !s.trim().is_empty()).unwrap_or_else(|| {
        let base = crate::util::document().base_uri().ok().flatten().unwrap_or_default();
        format!("{}/models/", base.rsplit_once('/').map(|(a, _)| a).unwrap_or(""))
    })
}

fn parts_list(parts: &[&str]) -> js_sys::Array {
    parts.iter().map(|p| JsValue::from_str(p)).collect()
}

/// Charge des modèles dans le worker (téléchargés au besoin, avec avancement).
async fn ensure(parts: &[&str]) -> Result<(), String> {
    if parts.iter().all(|p| W.with(|w| w.borrow().loaded.contains(*p))) {
        return Ok(());
    }
    W.with(|w| w.borrow_mut().progress = Some((0, 0.0)));
    core::refresh();
    let r = call("ensure", &[("base", models_base().into()), ("parts", parts_list(parts).into())], None).await;
    W.with(|w| w.borrow_mut().progress = None);
    let v = r?;
    W.with(|w| {
        let mut w = w.borrow_mut();
        for p in js_sys::Array::from(&v).iter().filter_map(|x| x.as_string()) {
            w.loaded.insert(p.clone());
            w.cached.insert(p);
        }
        for p in parts {
            w.cached.insert(p.to_string());
        }
    });
    core::refresh();
    Ok(())
}

/// Modèles déjà présents dans la Cache API (réglages, indexation au repos).
pub fn check_cached() {
    wasm_bindgen_futures::spawn_local(async {
        if let Ok(v) = call("cached", &[("base", models_base().into()), ("parts", parts_list(&["det", "rec:latin", "rec:eslav", "math"]).into())], None).await {
            W.with(|w| {
                let mut w = w.borrow_mut();
                for p in js_sys::Array::from(&v).iter().filter_map(|x| x.as_string()) {
                    w.cached.insert(p);
                }
            });
            core::refresh();
        }
    });
}

fn cached(part: &str) -> bool {
    W.with(|w| w.borrow().cached.contains(part))
}

// ------------------------------------------------------------- moteur d'écriture

/// Options de rendu des lignes (les mêmes que `PaddleHandwriting`).
fn raster() -> RasterOptions {
    RasterOptions { line_px: 40.0, stroke: 0.08, margin: 0.25, max_width: 3200 }
}

fn image_key(img: &GrayImage) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (img.width, img.height).hash(&mut h);
    img.data.hash(&mut h);
    h.finish()
}

/// Moteur de la page : rendu des lignes ici, lecture par le worker (cache rempli d'avance).
struct WorkerLines {
    cache: Cache,
    misses: Misses,
}

/// Groupe de reconnaisseur PP-OCRv5 d'une langue : `eslav` pour le cyrillique, sinon `latin`.
pub fn group_of(lang: &Language) -> &'static str {
    if lang.script == Script::Cyrillic {
        "eslav"
    } else {
        "latin"
    }
}

/// Partie à charger dans le worker pour une langue.
fn rec_part(lang: &Language) -> &'static str {
    if group_of(lang) == "eslav" {
        "rec:eslav"
    } else {
        "rec:latin"
    }
}

/// Langue d'écriture de la note affichée (ou langue par défaut).
fn current_language() -> Language {
    let note = with(|c| c.session.as_ref().map(|s| s.ed.note_id));
    nb_app::recognize::with_service(|svc| match note {
        Some(n) => svc.settings.language_for(n),
        None => Language::from_tag(&svc.settings.default_language).unwrap_or_else(Language::english),
    })
    .unwrap_or_else(Language::english)
}

/// Langues proposées : alphabets latin et cyrillique (reconnaisseurs `latin`, `eslav`).
fn languages() -> Vec<Language> {
    LANGUAGES.iter().copied().filter(|l| matches!(l.script, Script::Latin | Script::Cyrillic)).collect()
}


impl HandwritingRecognizer for WorkerLines {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: "pp-ocrv5-rec:latin".into(), name: "PP-OCRv5 (latin)".into(), kind: BackendKind::OpenModel, online: false, licence: "Apache-2.0".into(), wasm: true }
    }
    fn languages(&self) -> Vec<Language> {
        languages()
    }
    fn recognize_line(&mut self, line: &LineInput<'_>, lang: &Language) -> Result<LineHyp, RecognizeError> {
        let (img, _) = render(line.strokes, line.line, line.height, &raster());
        let group = group_of(lang);
        let k = image_key(&img) ^ if group == "eslav" { 0x9e37_79b9_7f4a_7c15 } else { 0 };
        if let Some((t, c)) = self.cache.borrow().get(&k) {
            return Ok(LineHyp::from_text(t, Some(*c)));
        }
        self.misses.borrow_mut().push((k, img, group));
        Err(RecognizeError::Unavailable("lecture en attente".into()))
    }
}

/// Moteur de maths : LaTeX préparé (serveur ou modèle local) avant la conversion.
struct PreparedMath(Rc<RefCell<Option<String>>>);

impl MathRecognizer for PreparedMath {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: "prepared".into(), name: "Serveur Dowze Note / Pix2Text".into(), kind: BackendKind::OpenModel, online: false, licence: "MIT".into(), wasm: true }
    }
    fn recognize(&mut self, _image: &GrayImage) -> Result<MathResult, RecognizeError> {
        match self.0.borrow_mut().take() {
            Some(latex) => Ok(MathResult { latex, confidence: None }),
            None => Err(RecognizeError::Unavailable({crate::util::t("web-recognize-formule-non-lue")}.into())),
        }
    }
}

/// Démarrage : service installé (il sert `EditCommand::ConvertSelection`), indexation au repos.
pub fn install() {
    let svc = core::try_with(|c| {
        let mut svc = RecognitionService::load(&c.lib.store);
        svc.set_backend(Box::new(WorkerLines { cache: CACHE.with(Rc::clone), misses: MISSES.with(Rc::clone) }));
        svc.set_math_backend(Box::new(PreparedMath(LATEX.with(Rc::clone))));
        svc
    });
    if let Some(svc) = svc {
        nb_app::recognize::install(svc);
    }
    crate::util::set_interval(2_000, pump_index);
    crate::util::set_timeout(1_500, check_cached);
}

/// Lit les lignes absentes du cache dans le worker. Renvoie le nombre de lignes lues.
async fn read_misses() -> Result<usize, String> {
    let misses: Vec<(u64, GrayImage, &'static str)> = MISSES.with(|m| std::mem::take(&mut *m.borrow_mut()));
    if misses.is_empty() {
        return Ok(0);
    }
    // Un appel au worker par groupe de reconnaisseur (chargé à la demande : `eslav` seulement
    // quand une langue cyrillique le demande).
    for group in ["latin", "eslav"] {
        let part: Vec<&(u64, GrayImage, &str)> = misses.iter().filter(|m| m.2 == group).collect();
        if part.is_empty() {
            continue;
        }
        ensure(&[if group == "eslav" { "rec:eslav" } else { "rec:latin" }]).await?;
        let mut packed = Vec::new();
        for (_, img, _) in &part {
            packed.extend_from_slice(&img.width.to_le_bytes());
            packed.extend_from_slice(&img.height.to_le_bytes());
            packed.extend_from_slice(&img.data);
        }
        let arr = js_sys::Uint8Array::from(packed.as_slice());
        let v = call("lines", &[("group", group.into()), ("packed", arr.clone().into())], Some(js_sys::Array::of1(&arr.buffer()))).await?;
        let parsed: Vec<(String, f32)> = serde_json::from_str(&v.as_string().unwrap_or_default()).map_err(|e| e.to_string())?;
        CACHE.with(|c| {
            let mut c = c.borrow_mut();
            for ((k, _, _), r) in part.iter().zip(parsed) {
                c.insert(*k, r);
            }
        });
    }
    Ok(misses.len())
}

fn selection_strokes_encoded() -> Option<Vec<String>> {
    with(|c| {
        let s = c.session.as_ref()?;
        let st = s.ed.note.state();
        let v: Vec<String> = s
            .ed
            .selection
            .iter()
            .filter_map(|id| match st.live_entity(*id).map(|e| &e.body) {
                Some(EntityBody::Ink(ink)) => ink.path_elements().ok().map(|p| crate::util::b64url(&nb_model::path::encode(&p))),
                _ => None,
            })
            .collect();
        (!v.is_empty()).then_some(v)
    })
}

/// LaTeX de la sélection : modèle local (sur option, s'il est présent) ou serveur.
async fn prepare_latex() -> Result<(), String> {
    if setting(LOCAL_MATH_KEY).as_deref() == Some("1") {
        let img = with(|c| {
            let s = c.session.as_ref()?;
            let strokes: Vec<_> = nb_recognize::ink::entity_strokes(s.ed.note.state(), &s.ed.selection).into_iter().map(|(_, s)| s).collect();
            (!strokes.is_empty()).then(|| nb_recognize::math::render_formula(&strokes))
        })
        .ok_or(crate::util::t("web-recognize-selection-ne-contient-ecriture"))?;
        ensure(&["math"]).await?;
        let arr = js_sys::Uint8Array::from(img.data.as_slice());
        let v = call("math", &[("w", img.width.into()), ("h", img.height.into()), ("gray", arr.into())], None).await?;
        let r: MathResult = serde_json::from_str(&v.as_string().unwrap_or_default()).map_err(|e| e.to_string())?;
        LATEX.with(|l| *l.borrow_mut() = Some(nb_recognize::math::tidy_latex(&r.latex)));
        return Ok(());
    }
    let strokes = selection_strokes_encoded().ok_or(crate::util::t("web-recognize-selection-ne-contient-ecriture"))?;
    let lang = nb_app::recognize::with_service(|s| s.settings.default_language.clone()).unwrap_or_else(|| "fr".into());
    let body = serde_json::json!({ "language": lang, "strokes": strokes, "mode": "math" });
    let Some((status, v)) = crate::net::api("POST", "/v1/handwriting/recognize", Some(body)).await else {
        return Err({crate::util::t("web-recognize-conversion-maths-serveur-connectez")}.into());
    };
    if crate::billing::paywall_from_response(status, &v) {
        return Err(String::new());
    }
    if status != 200 {
        return Err(format!("Serveur : {}", v["error"]["message"].as_str().unwrap_or(&{crate::util::t("web-recognize-conversion-impossible")})));
    }
    let latex = v["candidates"].as_array().and_then(|c| c.iter().filter_map(|x| x["latex"].as_str()).find(|s| !s.trim().is_empty())).map(str::to_owned);
    match latex {
        Some(l) => {
            LATEX.with(|x| *x.borrow_mut() = Some(nb_recognize::math::tidy_latex(&l)));
            Ok(())
        }
        None => Err({crate::util::t("web-recognize-rien-ete-reconnu")}.into()),
    }
}

/// « Convertir » : Texte, Maths ou Graphique.
pub fn convert(target: ConvertTarget) {
    if BUSY.with(|b| b.replace(true)) {
        return;
    }
    wasm_bindgen_futures::spawn_local(async move {
        let r = async {
            match target {
                ConvertTarget::Latex => prepare_latex().await?,
                ConvertTarget::Text | ConvertTarget::Graph => {
                    // Passe à blanc : lignes à lire (sans rien modifier), lecture, puis conversion.
                    for _ in 0..2 {
                        let _ = with(|c| c.session.as_ref().map(|s| nb_app::recognize::with_service(|svc| svc.recognize_selection(&s.ed).is_ok())));
                        if read_misses().await? == 0 {
                            break;
                        }
                    }
                    // Graphique : nb-app lit la formule par le moteur de maths ; on lui donne le
                    // texte reconnu (« y = x^2 - 1 »).
                    if target == ConvertTarget::Graph {
                        let text = with(|c| c.session.as_ref().and_then(|s| nb_app::recognize::with_service(|svc| svc.recognize_selection(&s.ed).ok().map(|r| r.3.paragraph())).flatten()));
                        LATEX.with(|l| *l.borrow_mut() = text.filter(|t| !t.trim().is_empty()));
                    }
                }
            }
            Ok::<(), String>(())
        }
        .await;
        BUSY.with(|b| b.set(false));
        match r {
            Err(e) if e.is_empty() => {}
            Err(e) => core::toast(e),
            Ok(()) => {
                if let EditReply::Created { .. } = crate::ui::editor::cmd(EditCommand::ConvertSelection { target }) {
                    with(|c| c.selection_bar = false);
                    crate::canvas::request_redraw();
                    core::toast(match target {
                        ConvertTarget::Text => {crate::util::t("web-recognize-ecriture-convertie-texte")},
                        ConvertTarget::Latex => {crate::util::t("web-recognize-formule-convertie-latex-modifiable")},
                        ConvertTarget::Graph => {crate::util::t("web-recognize-graphique-cree")},
                    });
                }
            }
        }
        LATEX.with(|l| l.borrow_mut().take());
        core::refresh();
    });
}

pub fn busy() -> bool {
    BUSY.with(|b| b.get())
}

/// Indexation au repos : une page en attente de la note affichée (modèle déjà présent).
fn pump_index() {
    if INDEXING.with(|i| i.get()) || BUSY.with(|b| b.get()) || !cached(rec_part(&current_language())) {
        return;
    }
    let job = with(|c| {
        let s = c.session.as_ref()?;
        nb_app::recognize::with_service(|svc| {
            if !svc.settings.indexing {
                return None;
            }
            svc.on_editor(&s.ed);
            let (n, page, _) = svc.index.next_job()?;
            (n == s.ed.note_id).then_some((n, page))
        })
        .flatten()
    });
    let Some((note, page)) = job else { return };
    INDEXING.with(|i| i.set(true));
    wasm_bindgen_futures::spawn_local(async move {
        // Passe à blanc sur la page (lignes à lire), lecture, puis indexation par nb-app.
        let _ = with(|c| {
            let s = c.session.as_ref()?;
            let strokes = nb_recognize::ink::page_strokes(s.ed.note.state(), page);
            let lang = nb_app::recognize::with_service(|svc| svc.settings.language_for(note))?;
            let mut r = nb_recognize::Recognizer::new(Box::new(WorkerLines { cache: CACHE.with(Rc::clone), misses: MISSES.with(Rc::clone) }));
            Some(r.recognize(&strokes, &lang).is_ok())
        });
        let ok = read_misses().await.is_ok();
        if ok {
            with(|c| {
                let core::Core { session, lib, .. } = c;
                if let Some(s) = session.as_ref().filter(|s| s.ed.note_id == note) {
                    nb_app::recognize::with_service(|svc| {
                        svc.pump(note, s.ed.note.state(), &mut lib.search, nb_app::now_ms());
                        svc.persist(&lib.store);
                    });
                }
            });
        }
        INDEXING.with(|i| i.set(false));
    });
}

// ---------------------------------------------------------------------------- OCR

fn ocr_done() -> BTreeSet<String> {
    setting(OCR_DONE_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

/// OCR des pages PDF sans texte et des images de la note affichée (une fois par page), vers la
/// recherche. Modèles téléchargés au premier besoin.
pub fn ocr_open_note() {
    ocr_start(true);
}

/// À l'ouverture d'une note : OCR seulement si les modèles sont déjà sur l'appareil.
pub fn ocr_if_ready() {
    if cached("det") && cached(rec_part(&current_language())) {
        ocr_start(false);
    }
}

fn ocr_start(allow_download: bool) {
    if OCR_RUNNING.with(|o| o.replace(true)) {
        return;
    }
    wasm_bindgen_futures::spawn_local(async move {
        let r = ocr_run(allow_download).await;
        OCR_RUNNING.with(|o| o.set(false));
        match r {
            Ok(0) => {}
            Ok(n) => core::toast(crate::util::tn("web-recognize-texte-reconnu-page-il", &[("n", crate::util::Arg::from(n))])),
            Err(e) => log::warn!("OCR : {e}"),
        }
    });
}

async fn ocr_run(allow_download: bool) -> Result<usize, String> {
    // Pages PDF et images de la note : (clé, travail).
    enum Work {
        Pdf { hash: nb_model::ids::AssetHash, rank: u32, bg: nb_model::values::PageBackground },
        Image { hash: nb_model::ids::AssetHash },
    }
    let (note, works) = with(|c| {
        let s = c.session.as_ref()?;
        let st = s.ed.note.state();
        let mut w = Vec::new();
        for p in st.pages() {
            let bg = p.props.background.value.clone();
            if let (Some(src), Some(rank)) = (bg.pdf.as_ref(), st.pdf_page_index(p.id)) {
                w.push((format!("{}|{}|{rank}", nb_app::types::id_of(s.ed.note_id), src.meta.hash), Work::Pdf { hash: src.meta.hash, rank, bg }));
            }
        }
        for e in st.live_entities() {
            if let EntityBody::Block(b) = &e.body {
                if let Some(img) = b.state.image.value.as_ref() {
                    w.push((format!("{}|{}|img", nb_app::types::id_of(s.ed.note_id), img.meta.hash), Work::Image { hash: img.meta.hash }));
                }
            }
        }
        Some((s.ed.note_id, w))
    })
    .ok_or(crate::util::t("web-io-aucune-note-ouverte"))?;
    let mut done = ocr_done();
    let todo: Vec<_> = works.into_iter().filter(|(k, _)| !done.contains(k)).collect();
    if todo.is_empty() {
        return Ok(0);
    }
    let langs: js_sys::Array = nb_app::recognize::with_service(|s| vec![JsValue::from_str(s.settings.language_for(note).tag)]).unwrap_or_default().into_iter().collect();
    let mut n = 0;
    for (key, work) in todo {
        let (rgb, w, h, asset, page, scale) = match work {
            Work::Pdf { hash, rank, bg } => {
                let img = crate::pdfworker::page_image(&hash, rank, &bg, 1600).await?;
                if !nb_recognize::ocr::needs_ocr(img.text_chars as usize) {
                    done.insert(key);
                    continue;
                }
                (img.rgb, img.width, img.height, hash, rank, img.scale)
            }
            Work::Image { hash } => {
                let bytes = core::try_with(|c| nb_app::store::LibraryStore::asset(&c.lib.store, &hash).ok().flatten()).flatten().ok_or(crate::util::t("web-recognize-image-absente"))?;
                let Some(d) = nb_app::images::decode(&bytes, 1600) else {
                    done.insert(key);
                    continue;
                };
                let rgb: Vec<u8> = d.pixels.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
                (rgb, d.width, d.height, hash, 0, 1.0)
            }
        };
        let part = rec_part(&current_language());
        if !allow_download && !(cached("det") && cached(part)) {
            break;
        }
        ensure(&["det", part]).await?;
        let arr = js_sys::Uint8Array::from(rgb.as_slice());
        let v = call("ocr", &[("w", w.into()), ("h", h.into()), ("rgb", arr.clone().into()), ("langs", langs.clone().into())], Some(js_sys::Array::of1(&arr.buffer()))).await?;
        let lines: Vec<nb_recognize::ocr::OcrLine> = serde_json::from_str(&v.as_string().unwrap_or_default()).map_err(|e| e.to_string())?;
        if !lines.is_empty() {
            let s = scale.max(1e-3);
            let t = nb_recognize::ocr::to_page_text(&lines, asset, page, |x, y| (x / s, y / s));
            with(|c| c.lib.search.set_page_text(note, &t, nb_app::now_ms()));
            n += 1;
        }
        done.insert(key);
        set_setting(OCR_DONE_KEY, &serde_json::to_string(&done).unwrap_or_default());
    }
    set_setting(OCR_DONE_KEY, &serde_json::to_string(&done).unwrap_or_default());
    Ok(n)
}

/// Mesures et tests (`dowzeNote.recognizeState()`, `dowzeNote.convert(kind)`, `dowzeNote.ocrNow()`).
pub fn expose_hooks() {
    let f = Closure::<dyn Fn() -> String>::new(|| {
        let (loaded, cached, progress) = W.with(|w| {
            let w = w.borrow();
            (w.loaded.iter().cloned().collect::<Vec<_>>(), w.cached.iter().cloned().collect::<Vec<_>>(), w.progress)
        });
        let stats = nb_app::recognize::with_service(|s| s.stats());
        serde_json::json!({
            "loaded": loaded, "cached": cached, "progress": progress, "busy": busy(), "ocr": OCR_RUNNING.with(|o| o.get()),
            "lines_cached": CACHE.with(|c| c.borrow().len()), "index": stats.map(|s| format!("{s:?}")), "models": models_base(),
        })
        .to_string()
    });
    crate::util::expose("recognizeState", f.as_ref());
    f.forget();
    let c = Closure::<dyn Fn(String)>::new(|k: String| {
        convert(match k.as_str() {
            "math" | "latex" => ConvertTarget::Latex,
            "graph" => ConvertTarget::Graph,
            _ => ConvertTarget::Text,
        })
    });
    crate::util::expose("convert", c.as_ref());
    c.forget();
    let o = Closure::<dyn Fn()>::new(ocr_open_note);
    crate::util::expose("ocrNow", o.as_ref());
    o.forget();
    let g = Closure::<dyn Fn(String) -> String>::new(|src: String| {
        let spec = nb_plot::GraphSpec { functions: vec![nb_plot::FunctionSpec { source: src, color: nb_plot::DEFAULT_COLORS[0] }], ..Default::default() };
        let r = with(|c| c.session.as_mut().map(|s| nb_app::graph::apply(&mut s.ed, nb_app::graph::GraphCommand::Insert { spec, at: None })));
        core::after_edit();
        crate::canvas::request_redraw();
        format!("{r:?}")
    });
    crate::util::expose("insertGraph", g.as_ref());
    g.forget();
    // Langue d'écriture par défaut (comme le réglage) : `dowzeNote.recognizeLanguage("ru")`.
    let l = Closure::<dyn Fn(String) -> String>::new(|tag: String| {
        let _ = core::try_with(|c| nb_app::recognize::with_service(|s| {
            s.settings.default_language = tag.clone();
            s.persist(&c.lib.store);
        }));
        core::refresh();
        rec_part(&current_language()).to_string()
    });
    crate::util::expose("recognizeLanguage", l.as_ref());
    l.forget();
}

// ------------------------------------------------------------------ réglages

/// Carte « Reconnaissance de l'écriture » (Réglages → Écriture et dessin).
#[component]
pub fn RecognitionSettings() -> Element {
    let _ = use_rev();
    let settings = nb_app::recognize::with_service(|s| s.settings.clone()).unwrap_or_default();
    let part = rec_part(&current_language());
    let (det, rec, math) = (cached("det"), cached(part), cached("math"));
    let progress = W.with(|w| w.borrow().progress);
    let local_math = setting(LOCAL_MATH_KEY).as_deref() == Some("1");
    let apply = |f: Box<dyn FnOnce(&mut RecognitionService)>| {
        let _ = core::try_with(|c| nb_app::recognize::with_service(|s| {
            f(s);
            s.persist(&c.lib.store);
        }));
        core::refresh();
    };
    rsx! {
        div { class: "card",
            h3 { {crate::util::t("web-recognize-reconnaissance-ecriture")} }
            p { class: "small", {crate::util::t("web-recognize-convertir-ecriture-texte-chercher")} }
            div { class: "setting",
                span { class: "s-label grow", {crate::util::t("web-recognize-langue-ecriture")} }
                select { "aria-label": crate::util::t("web-recognize-langue-ecriture"), onchange: move |e: FormEvent| { let v = e.value(); apply(Box::new(move |s| s.settings.default_language = v)); },
                    for l in languages() { option { key: "{l.tag}", value: "{l.tag}", selected: l.tag == settings.default_language, "{l.name}" } }
                }
            }
            label { class: "setting",
                div { class: "grow", span { class: "s-label", {crate::util::t("web-recognize-recherche-ecriture")} } span { class: "dim small block", {crate::util::t("web-recognize-pages-reconnues-repos-fois")} } }
                input { r#type: "checkbox", role: "switch", checked: settings.indexing, onchange: move |e: FormEvent| { let on = e.checked(); apply(Box::new(move |s| { s.settings.indexing = on; s.index.paused = !on; })); } }
            }
            div { class: "row",
                span { class: "grow small", if det && rec { {crate::util::t("web-recognize-modeles-presents-cet-appareil")} } else if rec { {crate::util::t("web-recognize-modele-ecriture-present-detecteur")} } else { {crate::util::t("web-recognize-modeles-non-telecharges")} } }
                if let Some((files, bytes)) = progress {
                    span { class: "small dim", role: "status", {crate::util::tn("web-recognize-telechargement-mo-fichiers", &[("v0", crate::util::Arg::from(format!("{:.1}", bytes / 1048576.0))), ("files", crate::util::Arg::from(files))])} }
                } else if !(det && rec) {
                    button { class: "btn small", onclick: move |_| { wasm_bindgen_futures::spawn_local(async { if let Err(e) = ensure(&["det", rec_part(&current_language())]).await { core::toast(crate::util::tf("web-recognize-telechargement-impossible", &[("e", e.to_string())])); } }); }, Icon { name: "download" } span { {crate::util::t("web-recognize-telecharger-21-mo")} } }
                }
            }
            label { class: "setting",
                div { class: "grow", span { class: "s-label", {crate::util::t("web-recognize-conversion-maths-appareil")} } span { class: "dim small block", {crate::util::t("web-recognize-modele-pix2text-120-mo")} } }
                input { r#type: "checkbox", role: "switch", checked: local_math, onchange: move |e: FormEvent| {
                    let on = e.checked();
                    set_setting(LOCAL_MATH_KEY, if on { "1" } else { "0" });
                    if on && !math {
                        wasm_bindgen_futures::spawn_local(async { if let Err(e) = ensure(&["math"]).await { core::toast(crate::util::tf("web-recognize-modele-maths-indisponible", &[("e", e.to_string())])); set_setting(LOCAL_MATH_KEY, "0"); } });
                    }
                    core::refresh();
                } }
            }
        }
    }
}

/// Bandeau d'avancement pendant un téléchargement de modèle ou une conversion.
#[component]
pub fn RecognizeStatus() -> Element {
    let _ = use_rev();
    let progress = W.with(|w| w.borrow().progress);
    if progress.is_none() && !busy() {
        return rsx! {};
    }
    rsx! {
        div { class: "recog-status", role: "status", "aria-live": "polite",
            div { class: "spinner small", "aria-hidden": "true" }
            if let Some((_, bytes)) = progress { span { {crate::util::tf("web-recognize-telechargement-modele-reconnaissance-mo", &[("v0", format!("{:.1}", bytes / 1048576.0))])} } } else { span { {crate::util::t("web-recognize-reconnaissance")} } }
        }
    }
}

// ------------------------------------------------------------------ graphes

#[derive(Clone, Debug, PartialEq, Default)]
pub struct GraphForm {
    pub graph: Option<String>,
    pub f1: String,
    pub f2: String,
    pub x: String,
    pub y: String,
    pub grid: bool,
    pub key_points: bool,
    pub pi: bool,
    pub error: String,
}

fn range_text(r: Option<(f64, f64)>) -> String {
    r.map(|(a, b)| format!("{a} ; {b}")).unwrap_or_default()
}

fn parse_range(s: &str) -> Result<Option<(f64, f64)>, String> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(None);
    }
    let parts: Vec<f64> = s.split([';', ',']).filter_map(|x| x.trim().parse().ok()).collect();
    match parts.as_slice() {
        [a, b] if a < b => Ok(Some((*a, *b))),
        _ => Err(crate::util::tf("web-recognize-bornes-ecrivez-min-max", &[("s", s.to_string())])),
    }
}

/// « Graphique… » : nouveau graphe ou modification du graphe sélectionné.
pub fn open_graph_editor() {
    let form = with(|c| {
        let s = c.session.as_ref()?;
        let id = *s.ed.selection.first().filter(|_| s.ed.selection.len() == 1)?;
        let spec = nb_app::graph::graph_spec(&s.ed, id)?;
        Some(GraphForm {
            graph: Some(nb_app::commands::entity_key(id)),
            f1: spec.functions.first().map(|f| f.source.clone()).unwrap_or_default(),
            f2: spec.functions.get(1).map(|f| f.source.clone()).unwrap_or_default(),
            x: range_text(spec.x_range),
            y: range_text(spec.y_range),
            grid: spec.grid,
            key_points: spec.key_points,
            pi: spec.pi_units,
            error: String::new(),
        })
    })
    .unwrap_or(GraphForm { f1: "x^2".into(), grid: true, key_points: true, ..Default::default() });
    GRAPH_EDIT.with(|g| *g.borrow_mut() = Some(form));
    with(|c| c.ui.close_popovers());
    core::refresh();
}

fn place(form: GraphForm) {
    let r = (|| {
        let mut spec = match form.graph.as_deref().and_then(nb_app::commands::parse_entity_key) {
            Some(id) => with(|c| c.session.as_ref().and_then(|s| nb_app::graph::graph_spec(&s.ed, id))).unwrap_or_default(),
            None => nb_plot::GraphSpec::default(),
        };
        spec.functions = [form.f1.trim(), form.f2.trim()]
            .iter()
            .enumerate()
            .filter(|(_, s)| !s.is_empty())
            .map(|(i, s)| nb_plot::FunctionSpec { source: s.to_string(), color: spec.functions.get(i).map(|f| f.color).unwrap_or(nb_plot::DEFAULT_COLORS[i.min(1)]) })
            .collect();
        spec.x_range = parse_range(&form.x)?;
        spec.y_range = parse_range(&form.y)?;
        spec.grid = form.grid;
        spec.key_points = form.key_points;
        spec.pi_units = form.pi;
        let cmd = match form.graph.as_deref().and_then(nb_app::commands::parse_entity_key) {
            Some(graph) => nb_app::graph::GraphCommand::Update { graph, spec },
            None => nb_app::graph::GraphCommand::Insert { spec, at: None },
        };
        with(|c| c.session.as_mut().map(|s| nb_app::graph::apply(&mut s.ed, cmd)))
            .ok_or_else(|| {crate::util::t("web-io-aucune-note-ouverte")}.to_string())?
            .map_err(|e| match e {
                nb_plot::PlotError::Empty => {crate::util::t("web-recognize-ecrivez-moins-fonction-exemple")}.to_string(),
                nb_plot::PlotError::TooMany => {crate::util::t("web-recognize-deux-fonctions-plus")}.to_string(),
                nb_plot::PlotError::Parse(i, err) => format!("Fonction {} : {err:?}", i + 1),
                other => format!("{other:?}"),
            })
    })();
    match r {
        Ok(_) => {
            GRAPH_EDIT.with(|g| *g.borrow_mut() = None);
            with(|c| c.selection_bar = true);
            core::after_edit();
            crate::canvas::request_redraw();
        }
        Err(e) => GRAPH_EDIT.with(|g| {
            if let Some(f) = g.borrow_mut().as_mut() {
                f.error = e;
            }
        }),
    }
    core::refresh();
}

/// Éditeur de graphe (modale).
/// Éditeur de graphique ouvert.
pub fn graph_open() -> bool {
    GRAPH_EDIT.with(|g| g.borrow().is_some())
}

#[component]
pub fn GraphEditor() -> Element {
    let _ = use_rev();
    let Some(form) = GRAPH_EDIT.with(|g| g.borrow().clone()) else { return rsx! {} };
    let set = |f: Box<dyn FnOnce(&mut GraphForm)>| {
        GRAPH_EDIT.with(|g| {
            if let Some(x) = g.borrow_mut().as_mut() {
                f(x);
            }
        });
    };
    let close = move |_| {
        GRAPH_EDIT.with(|g| *g.borrow_mut() = None);
        core::refresh();
    };
    let editing = form.graph.is_some();
    use_hook(|| crate::util::focus_later("graph-f1"));
    rsx! {
        div { class: "scrim", onclick: close }
        div { id: "graph-dialog", class: "modal", role: "dialog", "aria-modal": "true", "aria-labelledby": "graph-title",
            onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Escape { e.stop_propagation(); GRAPH_EDIT.with(|g| *g.borrow_mut() = None); core::refresh(); } else { crate::a11y::trap(&e, "graph-dialog"); } },
            h2 { id: "graph-title", if editing { {crate::util::t("web-recognize-modifier-graphique")} } else { {crate::util::t("web-recognize-graphique")} } }
            label { class: "field", span { {crate::util::t("web-recognize-fonction")} } input { id: "graph-f1", value: "{form.f1}", placeholder: "y = x^2 - 1", oninput: move |e: FormEvent| set(Box::new(move |f| f.f1 = e.value())) } }
            label { class: "field", span { {crate::util::t("web-recognize-seconde-fonction-facultative")} } input { value: "{form.f2}", placeholder: crate::util::t("web-recognize-g-x-sin-x"), oninput: move |e: FormEvent| set(Box::new(move |f| f.f2 = e.value())) } }
            div { class: "row",
                label { class: "field grow", span { "x : min ; max" } input { value: "{form.x}", placeholder: "auto", oninput: move |e: FormEvent| set(Box::new(move |f| f.x = e.value())) } }
                label { class: "field grow", span { "y : min ; max" } input { value: "{form.y}", placeholder: "auto", oninput: move |e: FormEvent| set(Box::new(move |f| f.y = e.value())) } }
            }
            div { class: "row small",
                label { input { r#type: "checkbox", checked: form.grid, onchange: move |e: FormEvent| set(Box::new(move |f| f.grid = e.checked())) } {crate::util::t("web-recognize-quadrillage")} }
                label { input { r#type: "checkbox", checked: form.key_points, onchange: move |e: FormEvent| set(Box::new(move |f| f.key_points = e.checked())) } {crate::util::t("web-recognize-points-remarquables")} }
                label { input { r#type: "checkbox", checked: form.pi, onchange: move |e: FormEvent| set(Box::new(move |f| f.pi = e.checked())) } {crate::util::t("web-recognize-graduations")} }
            }
            if !form.error.is_empty() { p { class: "small danger-text", role: "alert", "{form.error}" } }
            div { class: "modal-actions",
                button { class: "btn", onclick: close, {crate::util::t("web-calendar-annuler")} }
                button { class: "btn primary", onclick: move |_| { if let Some(f) = GRAPH_EDIT.with(|g| g.borrow().clone()) { place(f); } }, {crate::util::t("web-recognize-placer")} }
            }
        }
    }
}
