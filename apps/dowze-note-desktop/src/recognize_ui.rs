//! Reconnaissance et graphes (nb-app `recognize`, `plot`) : moteurs de la plateforme (Vision sur
//! macOS, PP-OCRv5 ailleurs, Pix2Text MFR sur demande — modèles téléchargés dans le cache, jamais
//! embarqués), fil de fond (écriture indexée, PDF et images lus au repos), menu Convertir,
//! éditeur de graphe, réglages « Écriture et reconnaissance ».

use std::cell::RefCell;

use super::*;
use nb_app::commands::{ConvertTarget, EditCommand, EditReply};
use nb_app::graph::nb_plot::GraphSpec;
use nb_app::recognize::{RecognitionRuntime, RecognizeCommand};

thread_local! {
    static RT: RefCell<Option<RecognitionRuntime>> = const { RefCell::new(None) };
    /// Action en attente du modèle de maths (« convert-latex »).
    static PENDING_LATEX: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Note dont les PDF et images ont été mis en file (une fois par ouverture).
    static OCR_QUEUED: std::cell::Cell<Option<nb_model::ids::Uuid>> = const { std::cell::Cell::new(None) };
    static LAST_TICK: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

fn with_rt<R>(f: impl FnOnce(&mut RecognitionRuntime) -> R) -> Option<R> {
    RT.with(|r| r.borrow_mut().as_mut().map(f))
}

/// Dossier des modèles : `<cache>/Dowze Note/models`.
pub fn models_dir() -> std::path::PathBuf {
    super::transcribe_ui::cache_dir().join("models")
}

/// Moteurs de la plateforme (modèles du cache) et fil de fond.
pub fn init(demo: bool) {
    let store = client();
    let mut rt = RecognitionRuntime::new(models_dir());
    if demo {
        // Captures : moteurs de démonstration (aucun modèle, aucun réseau).
        let mut svc = nb_app::recognize::RecognitionService::load(&store);
        svc.set_backend(Box::new(DemoHand));
        rt.start_with(svc, || nb_app::recognize_models::Backends { handwriting: Some(Box::new(DemoHand)), ocr: None, math: None });
    } else {
        rt.start(&store);
    }
    RT.with(|r| *r.borrow_mut() = Some(rt));
}

/// Moteur de maths de démonstration (captures : « modèle installé »).
pub fn demo_math_installed() {
    nb_app::recognize::with_service(|s| s.set_math_backend(Box::new(DemoMath)));
}

// ------------------------------------------------------------------ moteurs de démonstration

use nb_app::recognize::nb_recognize::lang::{Language, LANGUAGES};
use nb_app::recognize::nb_recognize::recognizer::{BackendInfo, BackendKind, HandwritingRecognizer, LineHyp, LineInput, RecognizeError, WordHyp};

const DEMO_WORDS: [&str; 6] = ["Réunion", "de", "jeudi", ":", "budget", "validé"];

/// Écriture de démonstration : mots tirés d'une phrase fixe, dans l'ordre.
struct DemoHand;

impl HandwritingRecognizer for DemoHand {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: "demo".into(), name: "Démonstration".into(), kind: BackendKind::OpenModel, online: false, licence: "—".into(), wasm: true }
    }
    fn languages(&self) -> Vec<Language> {
        LANGUAGES.to_vec()
    }
    fn recognize_line(&mut self, line: &LineInput<'_>, _lang: &Language) -> Result<LineHyp, RecognizeError> {
        let words: Vec<WordHyp> = line
            .words
            .iter()
            .enumerate()
            .map(|(i, w)| WordHyp { text: DEMO_WORDS[i % DEMO_WORDS.len()].into(), alternatives: vec![], confidence: Some(0.9), bbox: None, strokes: w.strokes.iter().map(|&k| line.strokes[k].id).collect() })
            .collect();
        let text = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
        Ok(LineHyp { text, words, confidence: Some(0.9) })
    }
}

struct DemoMath;

impl nb_app::recognize::nb_recognize::math::MathRecognizer for DemoMath {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: "demo-math".into(), name: "Démonstration".into(), kind: BackendKind::OpenModel, online: false, licence: "—".into(), wasm: true }
    }
    fn recognize(&mut self, _image: &nb_app::recognize::nb_recognize::raster::GrayImage) -> Result<nb_app::recognize::nb_recognize::math::MathResult, RecognizeError> {
        Ok(nb_app::recognize::nb_recognize::math::MathResult { latex: "\\frac{a+b}{2}".into(), confidence: Some(1.0) })
    }
}

// ------------------------------------------------------------------ vue

fn pack_text(id: &str) -> (&'static str, String) {
    match id {
        "ppocr" => ("PP-OCRv5", tr("desktop-recognize-lecture-pdf-scannes-images-ecriture")),
        "mfr" => ("Pix2Text MFR", tr("desktop-recognize-formules-manuscrites-latex-mit")),
        _ => ("ocrs", tr("desktop-recognize-lecture-secours-alphabet-latin-sans")),
    }
}

fn lang_name(tag: &str, langs: &[nb_app::recognize::LanguageView]) -> String {
    langs.iter().find(|l| l.tag == tag).map(|l| l.name.clone()).unwrap_or_else(|| tag.to_string())
}

/// Remplit `Rg` depuis le modèle de vue de la reconnaissance.
pub(super) fn push(win: &Win) {
    let Some(a) = win.app() else { return };
    let g = a.global::<crate::Rg>();
    g.set_available(nb_app::features::RECOGNIZE);
    let note = win.pane().map(|p| p.ed.note_id);
    let Some(r) = with_rt(|rt| rt.record(note)) else { return };
    g.set_backend(r.backend.clone().unwrap_or_default().into());
    g.set_math_available(r.math_available);
    g.set_ocr_available(r.ocr_available);
    g.set_languages(ModelRc::new(VecModel::from(r.languages.iter().map(|l| crate::RgLang { tag: l.tag.clone().into(), name: l.name.clone().into(), available: l.available || r.backend.is_none() }).collect::<Vec<_>>())));
    g.set_default_lang(r.default_language.clone().into());
    g.set_default_lang_name(lang_name(&r.default_language, &r.languages).into());
    g.set_note_open(note.is_some());
    g.set_note_lang(r.note_language.clone().unwrap_or_default().into());
    g.set_note_lang_name(r.note_language.as_deref().map(|t| lang_name(t, &r.languages)).unwrap_or_default().into());
    g.set_math_conversion(r.math_conversion);
    g.set_indexing(r.indexing);
    let mut status = Vec::new();
    if r.indexed + r.pending + r.failed > 0 {
        status.push(tr2("desktop-recognize-pages-ecriture-indexees-attente", r.indexed, r.pending));
    }
    if r.ocr_pending > 0 {
        status.push(tr1("desktop-recognize-page-s-document-lire", r.ocr_pending));
    }
    g.set_index_status(status.join(" · ").into());
    let packs: Vec<crate::RgPack> = r
        .packs
        .iter()
        .map(|p| {
            let (name, detail) = pack_text(&p.id);
            crate::RgPack { id: p.id.clone().into(), name: name.into(), detail: detail.into(), size_mb: p.size_mb as i32, state: p.state as i32, fraction: p.fraction, error: p.error.clone().into() }
        })
        .collect();
    let dialog = g.get_model_dialog();
    if let Some(p) = packs.iter().find(|p| p.id == dialog) {
        g.set_model_state(p.state);
        g.set_model_fraction(p.fraction);
        g.set_model_error(p.error.clone());
        g.set_model_size_mb(p.size_mb);
        g.set_model_name(p.name.clone());
    }
    g.set_packs(ModelRc::new(VecModel::from(packs)));
}

/// Ouvre le dialogue de téléchargement d'un paquet.
fn open_model_dialog(win: &Win, pack: &str, why: &str) {
    let Some(a) = win.app() else { return };
    let g = a.global::<crate::Rg>();
    g.set_model_dialog(pack.into());
    g.set_model_why(why.into());
    g.set_model_state(0);
    g.set_model_error("".into());
    push(win);
}

/// Horloge (250 ms) : téléchargements, fil de fond, file des PDF / images de la note ouverte.
pub(super) fn tick(w: &Rc<RefCell<Win>>) {
    let m = mono_ms();
    if m - LAST_TICK.with(|c| c.get()) < 250.0 {
        return;
    }
    LAST_TICK.with(|c| c.set(m));
    let now = nb_app::now_ms();
    let finished = {
        let mut win = w.borrow_mut();
        // PDF et images de la note ouverte : mis en file une fois par ouverture.
        let cur = win.pane().map(|p| p.ed.note_id);
        if cur.is_some() && OCR_QUEUED.with(|c| c.get()) != cur {
            OCR_QUEUED.with(|c| c.set(cur));
            let Win { panes, focused, lib, pdf, .. } = &mut *win;
            let i = if panes[*focused].is_some() { *focused } else { 0 };
            if let Some(p) = panes[i].as_ref() {
                pdf.load_note_assets(p.ed.note.state(), &lib.store);
                let store = &lib.store;
                let assets = |h: &nb_model::ids::AssetHash| LibraryStore::asset(store, h).ok().flatten();
                nb_app::recognize::with_service(|s| s.queue_note_ocr(&p.ed, Some(&*pdf), &assets));
            }
        }
        let Win { panes, focused, lib, .. } = &mut *win;
        let i = if panes[*focused].is_some() { *focused } else { 0 };
        let ed = panes[i].as_ref().map(|p| &p.ed);
        with_rt(|rt| rt.tick(now, ed, &mut lib.search, &lib.store)).unwrap_or_default()
    };
    let show = {
        let win = w.borrow();
        win.app().is_some_and(|a| a.global::<crate::Rg>().get_model_dialog() != "" || a.global::<Ui>().get_settings_section() == "recognition")
    };
    if show || !finished.is_empty() {
        push(&w.borrow());
    }
    for (pack, r) in finished {
        match r {
            Ok(()) => {
                w.borrow_mut().toast(&tr1("desktop-recognize-modele-installe-2", pack_text(&pack).0));
                if pack == "mfr" && PENDING_LATEX.with(|c| c.replace(false)) {
                    if let Some(a) = w.borrow().app() {
                        a.global::<crate::Rg>().set_model_dialog("".into());
                    }
                    convert(w, ConvertTarget::Latex);
                }
            }
            Err(e) if e != "annulé" => w.borrow_mut().toast(&tr1("desktop-recognize-telechargement-impossible", e)),
            Err(_) => {}
        }
    }
}

fn convert(w: &Rc<RefCell<Win>>, target: ConvertTarget) {
    let r = super::edit(w, EditCommand::ConvertSelection { target });
    if matches!(r, EditReply::Created { .. }) {
        let msg = match target {
            ConvertTarget::Text => tr("desktop-recognize-ecriture-convertie-texte"),
            ConvertTarget::Latex => tr("desktop-recognize-formule-convertie-latex"),
            ConvertTarget::Graph => tr("desktop-recognize-graphe-place"),
        };
        let mut win = w.borrow_mut();
        win.toast(&msg);
        win.after_edit();
    }
}

/// Actions du menu de sélection et d'Insérer propres à la reconnaissance et aux graphes.
/// Renvoie faux si l'action n'est pas la sienne.
pub(super) fn sel_action(w: &Rc<RefCell<Win>>, a: &str) -> bool {
    match a {
        "convert-text" => convert(w, ConvertTarget::Text),
        "convert-latex" => {
            let math = nb_app::recognize::with_service(|s| s.has_math_backend()).unwrap_or(false);
            if math {
                convert(w, ConvertTarget::Latex);
            } else {
                PENDING_LATEX.with(|c| c.set(true));
                open_model_dialog(&w.borrow(), "mfr", &tr("desktop-recognize-conversion-formules-manuscrites-latex-utilise"));
            }
        }
        "convert-graph" => {
            if let EditReply::Graph(g) = super::edit(w, EditCommand::GraphFromSelection) {
                open_graph(&w.borrow(), &g);
            }
        }
        "graph-new" => {
            let mut rec = nb_app::graph::record_of(String::new(), &GraphSpec::of(&["x^2"]));
            rec.spec.functions[0].source = String::new();
            open_graph(&w.borrow(), &rec);
        }
        "graph-edit" => {
            if let EditReply::Graph(g) = super::edit(w, EditCommand::GraphOf { id: None }) {
                open_graph(&w.borrow(), &g);
            }
        }
        "graph-rotate" => {
            if super::edit(w, EditCommand::RotateGraph { clockwise: true }) == EditReply::Ok {
                w.borrow_mut().after_edit();
            }
        }
        _ => return false,
    }
    true
}

// ------------------------------------------------------------------ éditeur de graphe

thread_local! {
    /// Place proposée (graphe converti depuis l'écriture) : page, coin haut-gauche (pt).
    static GRAPH_PLACE: std::cell::Cell<Option<(u32, f32, f32)>> = const { std::cell::Cell::new(None) };
}

fn fmt(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn open_graph(win: &Win, rec: &nb_app::graph::GraphRecord) {
    let Some(a) = win.app() else { return };
    let g = a.global::<crate::Rg>();
    let s = &rec.spec;
    g.set_graph_id(rec.id.clone().into());
    g.set_f1(s.functions.first().map(|f| f.source.clone()).unwrap_or_default().into());
    g.set_f2(s.functions.get(1).map(|f| f.source.clone()).unwrap_or_default().into());
    g.set_x_auto(s.x_range.is_none());
    if let Some((a0, b0)) = s.x_range {
        g.set_x_min(fmt(a0).into());
        g.set_x_max(fmt(b0).into());
    }
    g.set_y_auto(s.y_range.is_none());
    if let Some((a0, b0)) = s.y_range {
        g.set_y_min(fmt(a0).into());
        g.set_y_max(fmt(b0).into());
    }
    g.set_x_label(s.x_label.clone().into());
    g.set_y_label(s.y_label.clone().into());
    g.set_pi_units(s.pi_units);
    g.set_grid(s.grid);
    g.set_key_points(s.key_points);
    g.set_graph_only(s.graph_only);
    GRAPH_PLACE.with(|c| c.set(rec.place));
    show_preview(&g, rec);
    g.set_graph_open(true);
}

/// Paramètres lus dans l'éditeur.
fn spec_from(g: &crate::Rg) -> GraphSpec {
    let mut f: Vec<String> = vec![g.get_f1().to_string()];
    if !g.get_f2().trim().is_empty() {
        f.push(g.get_f2().to_string());
    }
    let refs: Vec<&str> = f.iter().map(|s| s.as_str()).collect();
    let mut s = GraphSpec::of(&refs);
    let num = |t: slint::SharedString| t.trim().replace(',', ".").parse::<f64>().ok();
    if !g.get_x_auto() {
        if let (Some(a), Some(b)) = (num(g.get_x_min()), num(g.get_x_max())) {
            s.x_range = Some((a, b));
        }
    }
    if !g.get_y_auto() {
        if let (Some(a), Some(b)) = (num(g.get_y_min()), num(g.get_y_max())) {
            s.y_range = Some((a, b));
        }
    }
    s.x_label = g.get_x_label().to_string();
    s.y_label = g.get_y_label().to_string();
    s.pi_units = g.get_pi_units();
    s.grid = g.get_grid();
    s.key_points = g.get_key_points();
    s.graph_only = g.get_graph_only();
    s
}

fn show_preview(g: &crate::Rg, rec: &nb_app::graph::GraphRecord) {
    g.set_graph_w(rec.spec.width);
    g.set_graph_h(rec.spec.height);
    g.set_graph_error(if rec.spec.functions.iter().all(|f| f.source.trim().is_empty()) { String::new() } else { rec.error.clone() }.into());
    let col = |c: u32| slint::Color::from_argb_u8((c & 0xFF) as u8, (c >> 24) as u8, (c >> 16) as u8, (c >> 8) as u8);
    g.set_preview(ModelRc::new(VecModel::from(rec.preview.iter().map(|p| crate::RgPath { commands: p.commands.clone().into(), color: col(p.color), width: p.width }).collect::<Vec<_>>())));
    g.set_labels(ModelRc::new(VecModel::from(rec.labels.iter().map(|l| crate::RgLabel { text: l.text.clone().into(), x: l.x, y: l.y, anchor: l.anchor as i32 }).collect::<Vec<_>>())));
    g.set_keys(ModelRc::new(VecModel::from(rec.key_points.iter().take(8).map(|k| crate::RgKey { label: k.label.clone().into(), coords: k.coords.clone().into(), color: col(k.color) }).collect::<Vec<_>>())));
}

fn refresh_preview(w: &Rc<RefCell<Win>>) {
    let Some(a) = w.borrow().app() else { return };
    let g = a.global::<crate::Rg>();
    let spec = spec_from(&g);
    if spec.functions.iter().all(|f| f.source.trim().is_empty()) {
        show_preview(&g, &nb_app::graph::GraphRecord { spec, ..Default::default() });
        return;
    }
    let rec = nb_app::graph::record_of(g.get_graph_id().to_string(), &spec);
    show_preview(&g, &rec);
}

fn place_graph(w: &Rc<RefCell<Win>>) {
    let Some(a) = w.borrow().app() else { return };
    let g = a.global::<crate::Rg>();
    let spec = spec_from(&g);
    let id = g.get_graph_id().to_string();
    let r = if id.is_empty() {
        let place = GRAPH_PLACE.with(|c| c.take());
        super::edit(w, EditCommand::InsertGraph { spec, page: place.map(|p| p.0), origin: place.map(|p| (p.1, p.2)) })
    } else {
        super::edit(w, EditCommand::UpdateGraph { id, spec })
    };
    if !matches!(r, EditReply::Error { .. }) {
        g.set_graph_open(false);
        w.borrow_mut().after_edit();
    }
}

// ------------------------------------------------------------------ branchements

pub(super) fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let g = app.global::<crate::Rg>();
    let global_cmd = |w: &Rc<RefCell<Win>>, cmd: RecognizeCommand| {
        let note = matches!(cmd, RecognizeCommand::SetNoteLanguage(_));
        {
            let mut win = w.borrow_mut();
            let Win { panes, focused, lib, .. } = &mut *win;
            let i = if panes[*focused].is_some() { *focused } else { 0 };
            nb_app::recognize::with_service(|s| {
                match (panes[i].as_mut(), note) {
                    (Some(p), _) => {
                        let _ = s.apply(&mut p.ed, cmd);
                    }
                    (None, false) => {
                        let mut ed = nb_app::EditorController::blank(nb_model::ids::SiteId(1));
                        let _ = s.apply(&mut ed, cmd);
                    }
                    (None, true) => {}
                }
                s.persist(&lib.store);
            });
        }
        push(&w.borrow());
    };
    on!(g, on_set_default_lang, win, |tag| global_cmd(&win, RecognizeCommand::SetDefaultLanguage(tag.to_string())));
    on!(g, on_set_note_lang, win, |tag| global_cmd(&win, RecognizeCommand::SetNoteLanguage((!tag.is_empty()).then(|| tag.to_string()))));
    on!(g, on_set_math, win, |on| global_cmd(&win, RecognizeCommand::SetMathConversion(on)));
    on!(g, on_set_indexing, win, |on| global_cmd(&win, RecognizeCommand::SetIndexing(on)));
    on!(g, on_download, win, |pack| {
        if let Some(Err(e)) = with_rt(|rt| rt.download(&pack)) {
            win.borrow_mut().toast(&e);
        }
        push(&win.borrow());
    });
    on!(g, on_cancel_download, win, |pack| {
        with_rt(|rt| rt.cancel_download(&pack));
        if pack == "mfr" {
            PENDING_LATEX.with(|c| c.set(false));
        }
        push(&win.borrow());
    });
    on!(g, on_remove_pack, win, |pack| {
        with_rt(|rt| rt.remove(&pack));
        push(&win.borrow());
    });
    on!(g, on_model_close, win, | | {
        let app = win.borrow().app();
        if let Some(a) = app {
            a.global::<crate::Rg>().set_model_dialog("".into());
        }
    });
    on!(g, on_graph_changed, win, | | refresh_preview(&win));
    on!(g, on_graph_place, win, | | place_graph(&win));
    on!(g, on_graph_close, win, | | {
        GRAPH_PLACE.with(|c| c.set(None));
        let app = win.borrow().app();
        if let Some(a) = app {
            a.global::<crate::Rg>().set_graph_open(false);
        }
    });
    push(&win.borrow());
}

/// Captures : dialogue du modèle de maths à mi-téléchargement (progression simulée).
pub fn shot_model_dialog(win: &Win, fraction: f32) {
    open_model_dialog(win, "mfr", &tr("desktop-recognize-conversion-formules-manuscrites-latex-utilise"));
    if let Some(a) = win.app() {
        let g = a.global::<crate::Rg>();
        g.set_model_state(1);
        g.set_model_fraction(fraction);
    }
}

/// Captures : ferme les dialogues de la reconnaissance.
pub fn shot_close(win: &Win) {
    if let Some(a) = win.app() {
        let g = a.global::<crate::Rg>();
        g.set_model_dialog("".into());
        g.set_graph_open(false);
    }
}
