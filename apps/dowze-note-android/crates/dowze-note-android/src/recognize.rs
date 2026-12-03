//! Handwriting recognition, OCR and graphs (nb-app `recognize-onnx`, `recognize-download`,
//! `plot`): PP-OCRv5 through rten (pure Rust) — Android has no system handwriting API, and ML
//! Kit is proprietary Java. Models are never in the APK: they are downloaded at runtime into
//! `<cache>/models` (`DOWZE_NOTE_MODELS_BASE`, or copied from `DOWZE_NOTE_MODELS_SRC`), then the engines
//! are installed and a background worker indexes the handwriting for search.

use std::cell::{Cell, RefCell};

use nb_app::commands::{ConvertTarget, EditCommand, EditReply};
use nb_app::recognize::RecognitionRuntime;

use crate::app::{app, client, mono_ms};

thread_local! {
    static RT: RefCell<Option<RecognitionRuntime>> = const { RefCell::new(None) };
    /// Conversion waiting for a model download: (pack, target).
    static PENDING: Cell<Option<(&'static str, ConvertTarget)>> = const { Cell::new(None) };
    static OCR_QUEUED: Cell<Option<nb_model::ids::Uuid>> = const { Cell::new(None) };
    static LAST_TICK: Cell<f64> = const { Cell::new(0.0) };
}

fn with_rt<R>(f: impl FnOnce(&mut RecognitionRuntime) -> R) -> Option<R> {
    RT.with(|r| r.try_borrow_mut().ok()?.as_mut().map(f))
}

/// Engines from the models already in `<cache>/models`, background worker, 250 ms clock.
pub fn init(cache_dir: &std::path::Path) {
    let mut rt = RecognitionRuntime::new(cache_dir.join("models"));
    rt.start(&client());
    log::info!("reconnaissance : modèles dans {} (source {:?}, hébergement {})", cache_dir.join("models").display(), rt.models_src, rt.models_base);
    RT.with(|r| *r.borrow_mut() = Some(rt));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(250), tick);
    std::mem::forget(timer);
}

fn tick() {
    let m = mono_ms();
    if m - LAST_TICK.with(|c| c.get()) < 250.0 {
        return;
    }
    LAST_TICK.with(|c| c.set(m));
    let Some(w) = app() else { return };
    let finished = {
        let Ok(mut win) = w.try_borrow_mut() else { return };
        let now = nb_app::now_ms();
        // PDF pages and images of the open note: queued once per opening (OCR for search).
        let cur = win.pane.as_ref().map(|p| p.ed.note_id);
        if cur.is_some() && OCR_QUEUED.with(|c| c.get()) != cur {
            OCR_QUEUED.with(|c| c.set(cur));
            let crate::app::App { pane, lib, pdf, .. } = &mut *win;
            if let Some(p) = pane.as_ref() {
                pdf.load_note_assets(p.ed.note.state(), &lib.store);
                let store = &lib.store;
                let assets = |h: &nb_model::ids::AssetHash| nb_app::store::LibraryStore::asset(store, h).ok().flatten();
                nb_app::recognize::with_service(|s| s.queue_note_ocr(&p.ed, Some(&*pdf), &assets));
            }
        }
        let crate::app::App { pane, lib, .. } = &mut *win;
        let ed = pane.as_ref().map(|p| &p.ed);
        with_rt(|rt| rt.tick(now, ed, &mut lib.search, &lib.store)).unwrap_or_default()
    };
    for (pack, r) in finished {
        match r {
            Ok(()) => {
                log::info!("reconnaissance : paquet {pack} installé");
                w.borrow_mut().toast(&format!("Modèle de reconnaissance « {pack} » installé"));
                if let Some((p, target)) = PENDING.with(|c| c.get()) {
                    if p == pack {
                        PENDING.with(|c| c.set(None));
                        convert(target);
                    }
                }
            }
            Err(e) => {
                log::error!("reconnaissance : téléchargement de {pack} : {e}");
                w.borrow_mut().toast(&format!("Téléchargement du modèle impossible : {e}"));
            }
        }
    }
}

fn pack_for(target: ConvertTarget) -> &'static str {
    match target {
        ConvertTarget::Latex => "mfr",
        _ => "ppocr",
    }
}

fn engine_ready(target: ConvertTarget) -> bool {
    nb_app::recognize::with_service(|s| match target {
        ConvertTarget::Latex => s.has_math_backend(),
        _ => s.has_backend(),
    })
    .unwrap_or(false)
}

/// Converts the selection; without the model, downloads it first and converts afterwards.
pub fn convert(target: ConvertTarget) {
    let Some(w) = app() else { return };
    if !engine_ready(target) {
        let pack = pack_for(target);
        PENDING.with(|c| c.set(Some((pack, target))));
        match with_rt(|rt| rt.download(pack)).unwrap_or(Err("reconnaissance absente".into())) {
            Ok(()) => w.borrow_mut().toast(&format!("Téléchargement du modèle de reconnaissance « {pack} »… la conversion suivra")),
            Err(e) => w.borrow_mut().toast(&format!("Reconnaissance indisponible : {e}")),
        }
        return;
    }
    let r = w.borrow_mut().edit(EditCommand::ConvertSelection { target });
    let msg = match (&r, target) {
        (EditReply::Created { .. }, ConvertTarget::Text) => "Écriture convertie en texte".to_string(),
        (EditReply::Created { .. }, ConvertTarget::Latex) => "Formule convertie en LaTeX".to_string(),
        (EditReply::Created { .. }, ConvertTarget::Graph) => "Graphe placé".to_string(),
        (EditReply::Error { message }, _) => format!("Conversion : {message}"),
        _ => return,
    };
    log::info!("reconnaissance : {msg}");
    w.borrow_mut().toast(&msg);
}
