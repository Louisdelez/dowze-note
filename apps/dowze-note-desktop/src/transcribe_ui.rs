//! Transcription dans la coquille de bureau (écran 27) : onglet « Transcription » du panneau
//! audio (sections par enregistrement, segments suivis pendant la relecture, clic = aller au
//! passage, recherche dans les transcriptions), sous-titres en direct pendant l'enregistrement,
//! dialogue des modèles (taille, téléchargement, reprise), langue (détection automatique par
//! défaut).
//!
//! **Un seul** `TranscribeController` (nb-app, fonction `transcribe`) pour le processus, cadencé
//! par une minuterie de 250 ms. Les modèles whisper sont téléchargés au premier usage dans
//! `<cache>/Dowze Note/whisper` (jamais dans le paquet de l'app). Le direct démarre avec la capture
//! (réglage « Sous-titres en direct ») sur la prise PCM de l'audio (≈ 13 ms de latence), le
//! fichier Ogg du flux en secours, et s'arrête avec elle : le texte est rattaché au nouvel
//! enregistrement, puis une transcription après coup (meilleure) le remplace.
//!
//! Module enfant de `window.rs` (partage `Win`).

use std::cell::Cell;

use nb_app::transcribe::{section_state, TranscribeCommand, TranscribeController, TranscribeReply, TranscriptViewRecord};

use super::*;
use crate::{Au, TrHit, TrLang, TrModel, TrRow};

thread_local! {
    /// Transcription en direct refusée par l'offre pour l'enregistrement en cours.
    static LIVE_BLOCKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static TR: RefCell<Option<TranscribeController>> = const { RefCell::new(None) };
    static STORE: RefCell<Option<StoreClient>> = const { RefCell::new(None) };
    /// Note dont le direct tourne.
    static LIVE_NOTE: Cell<Option<nb_model::ids::Uuid>> = const { Cell::new(None) };
    /// Sous-titres en direct pendant l'enregistrement.
    static LIVE_CAPTIONS: Cell<bool> = const { Cell::new(true) };
    /// Dernière vue poussée (évite de réécrire les modèles Slint).
    static LAST: RefCell<Option<TranscriptViewRecord>> = const { RefCell::new(None) };
    /// Langues poussées une fois.
    static LANGS_PUSHED: Cell<bool> = const { Cell::new(false) };
}

/// Réglage : sous-titres en direct (même clé que `AppCore`).
const PREF_LIVE: &str = nb_app::api::PREF_LIVE_CAPTIONS;

fn with_tr<R>(f: impl FnOnce(&mut TranscribeController, &StoreClient) -> R) -> Option<R> {
    TR.with(|t| {
        let mut t = t.try_borrow_mut().ok()?;
        let t = t.as_mut()?;
        STORE.with(|s| {
            let mut s = s.borrow_mut();
            let s = s.get_or_insert_with(client);
            Some(f(t, s))
        })
    })
}

/// Transcription présente.
pub fn available() -> bool {
    TR.with(|t| t.borrow().is_some())
}

/// Démarrage : le contrôleur (whisper natif, ou moteur factice pour les captures).
pub fn init(ctrl: Option<TranscribeController>) {
    let Some(ctrl) = ctrl else { return };
    let store = client();
    let live = LibraryStore::setting(&store, PREF_LIVE).ok().flatten().map(|v| v.first() == Some(&1)).unwrap_or(true);
    LIVE_CAPTIONS.with(|c| c.set(live));
    TR.with(|t| *t.borrow_mut() = Some(ctrl));
    STORE.with(|s| *s.borrow_mut() = Some(store));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(250), tick);
    std::mem::forget(timer);
}

/// Cache des modèles et des reprises : `<cache>/Dowze Note`.
pub fn cache_dir() -> std::path::PathBuf {
    dirs::cache_dir().unwrap_or_else(std::env::temp_dir).join("Dowze Note")
}

/// whisper.cpp natif (modèles téléchargés au premier usage).
pub fn native() -> Option<TranscribeController> {
    let store = client();
    match TranscribeController::native(&store, &cache_dir()) {
        Ok(c) => Some(c),
        Err(e) => {
            eprintln!("transcription indisponible : {e}");
            None
        }
    }
}

// ------------------------------------------------------------------ moteur factice (captures)

/// Moteur de démonstration des captures scriptées : un mot par seconde d'audio, tiré d'un
/// texte de cours (aucun modèle, aucun réseau).
struct DemoRecognizer;

const DEMO_WORDS: [&str; 24] = [
    "La", "photosynthèse", "transforme", "la", "lumière", "en", "énergie", "chimique.", "Les", "feuilles", "captent", "le", "dioxyde", "de", "carbone", "et", "rejettent", "de", "l'oxygène.", "La", "chlorophylle", "absorbe", "le", "rouge.",
];

impl nb_app::transcribe::nb_transcribe::recognizer::Recognizer for DemoRecognizer {
    fn model_id(&self) -> &str {
        "tiny-q5_1"
    }
    fn engine(&self) -> &str {
        "démonstration"
    }
    fn recognize(&mut self, req: &nb_app::transcribe::nb_transcribe::recognizer::RecognizeRequest<'_>, _p: &mut dyn FnMut(f32)) -> nb_app::transcribe::nb_transcribe::Result<nb_app::transcribe::nb_transcribe::recognizer::Recognition> {
        use nb_app::transcribe::nb_transcribe::transcript::{Segment, Word};
        let secs = req.pcm.len() as u64 / 16_000;
        let mut segments = Vec::new();
        let mut words = Vec::new();
        for i in 0..secs {
            let k = ((req.offset_ms / 1000 + i) as usize) % DEMO_WORDS.len();
            let start = req.offset_ms + i * 1000;
            words.push(Word { text: DEMO_WORDS[k].to_string(), start_ms: start, end_ms: start + 700, p: 0.95 });
            if DEMO_WORDS[k].ends_with('.') || words.len() == 6 {
                segments.extend(Segment::from_words(std::mem::take(&mut words), true));
            }
        }
        segments.extend(Segment::from_words(words, true));
        Ok(nb_app::transcribe::nb_transcribe::recognizer::Recognition { language: "fr".into(), segments })
    }
    fn detect_language(&mut self, _pcm: &[f32]) -> nb_app::transcribe::nb_transcribe::Result<(String, f32)> {
        Ok(("fr".into(), 0.98))
    }
}

/// Contrôleur des captures : moteur de démonstration, modèle « tiny-q5_1 » déclaré présent
/// dans un cache temporaire.
pub fn demo(dir: &std::path::Path) -> Option<TranscribeController> {
    use nb_app::transcribe::nb_transcribe::models;
    let store = client();
    let factory: nb_app::transcribe::nb_transcribe::service::RecognizerFactory = std::sync::Arc::new(|_, _| Ok(Box::new(DemoRecognizer) as Box<dyn nb_app::transcribe::nb_transcribe::recognizer::Recognizer>));
    let mut c = TranscribeController::with_factory(&store, dir, factory).ok()?;
    let m = models::find("tiny-q5_1").or_else(|| models::find("tiny"))?;
    let p = dir.join("whisper").join(m.file);
    let f = std::fs::File::create(&p).ok()?;
    f.set_len(m.size).ok()?;
    std::fs::write(dir.join("whisper").join(format!("{}.sha256", m.file)), m.sha256).ok()?;
    let _ = c.apply(TranscribeCommand::SetModel { id: m.id.into() }, &store, None, 0);
    Some(c)
}

// ------------------------------------------------------------------ horloge

fn active_window() -> Option<Rc<RefCell<Win>>> {
    phase2::active_window().or_else(|| WINDOWS.with(|ws| ws.borrow().first().cloned()))
}

/// Note affichée de la fenêtre (panneau actif de l'éditeur).
fn shown(win: &Win) -> Option<(nb_model::ids::Uuid, usize)> {
    let editor = win.app().is_some_and(|a| a.global::<Ui>().get_screen() == 1);
    editor.then(|| win.panes[win.focused].as_ref().map(|p| (p.ed.note_id, win.focused))).flatten()
}

/// Tour d'horloge : tâches, téléchargements, direct automatique, vue.
fn tick() {
    if !available() {
        return;
    }
    let Some(w) = active_window() else { return };
    drive_live(&w);
    let Ok(mut win) = w.try_borrow_mut() else { return };
    let now = nb_app::now_ms();
    let note = shown(&win);
    let changed = {
        let Win { panes, lib, .. } = &mut *win;
        let n = note.and_then(|(_, i)| panes[i].as_ref()).map(|p| (p.ed.note_id, p.ed.note.state()));
        with_tr(|t, s| t.tick(s, &mut lib.search, n, now)).unwrap_or(false)
    };
    // Transcriptions après coup terminées : notification système (« Ouvrir la note »).
    for id in with_tr(|t, _| t.take_finished()).unwrap_or_default() {
        let title = win.lib.store.note(id).ok().flatten().map(|n| n.title).unwrap_or_default();
        super::sys_ui::notify_transcription_done(&nb_app::types::id_of(id), &title);
    }
    push(&win, changed);
}

/// Direct automatique : démarre avec la capture de la note affichée, s'arrête avec elle.
fn drive_live(w: &Rc<RefCell<Win>>) {
    let Ok(win) = w.try_borrow() else { return };
    let note = shown(&win).map(|(n, _)| n);
    let rec = audio_ui::record_for(note);
    drop(win);
    let Some(rec) = rec else { return };
    let capturing = rec.recording_state == 2 || rec.recording_state == 3;
    if rec.recording_state == 0 {
        LIVE_BLOCKED.with(|b| b.set(false));
    }
    match LIVE_NOTE.with(|l| l.get()) {
        None if capturing && LIVE_CAPTIONS.with(|c| c.get()) && note.is_some() && rec.recording_note.as_deref() == note.map(nb_app::types::id_of).as_deref() && !LIVE_BLOCKED.with(|b| b.get()) => {
            // Porte de l'offre (une fois par enregistrement).
            if !super::billing_ui::allow(&mut w.borrow_mut(), nb_app::billing::Gate::LiveTranscription) {
                LIVE_BLOCKED.with(|b| b.set(true));
                return;
            }
            if matches!(command(w, TranscribeCommand::StartLive { stream_dir: String::new() }), Some(TranscribeReply::Ok)) {
                LIVE_NOTE.with(|l| l.set(note));
            }
        }
        Some(n) if rec.recording_state == 0 => {
            // Fin de la capture : le dernier enregistrement de la note (validé à l'arrêt).
            let last = w.borrow().panes.iter().flatten().find(|p| p.ed.note_id == n).and_then(|p| nb_app::transcribe::latest_recording(p.ed.note.state()));
            command(w, TranscribeCommand::StopLive { recording: last });
            LIVE_NOTE.with(|l| l.set(None));
        }
        _ => {}
    }
}

/// Recopie la vue dans le global `Au`.
fn push(win: &Win, force: bool) {
    let Some(app) = win.app() else { return };
    let g = app.global::<Au>();
    let note = shown(win);
    let playback = audio_ui::record_for(note.map(|(n, _)| n)).filter(|r| r.playback_state != 0).map(|r| r.scrub_ms.unwrap_or(r.position_ms));
    let Some(v) = with_tr(|t, s| {
        let p = note.and_then(|(_, i)| win.panes[i].as_ref());
        t.view(s, p.map(|p| (p.ed.note_id, p.ed.note.state())), playback)
    }) else {
        return;
    };
    if !force && LAST.with(|l| l.borrow().as_ref() == Some(&v)) {
        return;
    }
    g.set_tr_local(v.local_engine);
    g.set_live_captions(LIVE_CAPTIONS.with(|c| c.get()));
    if !LANGS_PUSHED.with(|l| l.replace(true)) {
        crate::window::sync_model(g.get_tr_languages(), v.languages.iter().map(|l| TrLang { code: l.code.as_str().into(), name: l.name.as_str().into() }).collect::<Vec<_>>(), |m| g.set_tr_languages(m));
    }
    g.set_tr_language(v.language.as_str().into());
    let name = v.languages.iter().find(|l| l.code == v.language).map(|l| l.name.clone()).unwrap_or_else(|| v.language.clone());
    g.set_tr_language_name(name.into());
    g.set_tr_model(v.model.as_str().into());
    crate::window::sync_model(g.get_tr_models(), v.models
            .iter()
            .map(|m| TrModel { id: m.id.as_str().into(), size: size_label(m.size_mb).into(), tier: m.tier as i32, state: m.state as i32, progress: m.progress, selected: m.selected, error: m.error.as_str().into() })
            .collect::<Vec<_>>(), |m| g.set_tr_models(m));
    let mut rows = Vec::new();
    for s in &v.sections {
        let detail = if s.state == section_state::FAILED { s.error.clone() } else { language_name(&v, &s.language) };
        rows.push(TrRow { kind: 0, recording: s.recording.as_str().into(), file_ms: 0, time: "".into(), text: s.title.as_str().into(), active: false, state: s.state as i32, progress: s.progress, detail: detail.into() });
        for seg in &s.segments {
            rows.push(TrRow { kind: 1, recording: s.recording.as_str().into(), file_ms: seg.file_ms.min(i32::MAX as u64) as i32, time: seg.time_label.as_str().into(), text: seg.text.as_str().into(), active: seg.active, state: 0, progress: 0.0, detail: "".into() });
        }
    }
    crate::window::sync_model(g.get_tr_rows(), rows, |m| g.set_tr_rows(m));
    match &v.live {
        Some(l) => {
            g.set_tr_live(true);
            g.set_tr_live_stable(l.stable.as_str().into());
            g.set_tr_live_tail(l.tail.as_str().into());
            g.set_tr_live_caption(caption_tail(&l.stable, 140).into());
            g.set_tr_live_incomplete(l.incomplete);
        }
        None => {
            g.set_tr_live(false);
            g.set_tr_live_stable("".into());
            g.set_tr_live_tail("".into());
            g.set_tr_live_caption("".into());
            g.set_tr_live_incomplete(false);
        }
    }
    LAST.with(|l| *l.borrow_mut() = Some(v));
}

fn size_label(mb: u32) -> String {
    if mb >= 1024 {
        format!("{:.1} Go", mb as f32 / 1024.0).replace('.', ",")
    } else {
        format!("{mb} Mo")
    }
}

fn language_name(v: &TranscriptViewRecord, code: &str) -> String {
    if code.is_empty() {
        return String::new();
    }
    v.languages.iter().find(|l| l.code == code).map(|l| l.name.clone()).unwrap_or_else(|| code.to_string())
}

/// Fin du texte stable (au plus `max` caractères, coupée à un espace) pour les sous-titres.
fn caption_tail(stable: &str, max: usize) -> String {
    let flat = stable.split_whitespace().collect::<Vec<_>>().join(" ");
    let n = flat.chars().count();
    if n <= max {
        return flat;
    }
    let tail: String = flat.chars().skip(n - max).collect();
    match tail.find(' ') {
        Some(i) => format!("…{}", &tail[i + 1..]),
        None => format!("…{tail}"),
    }
}

// ------------------------------------------------------------------ commandes

/// Commande de transcription sur la note du panneau actif de `w`.
fn command(w: &Rc<RefCell<Win>>, cmd: TranscribeCommand) -> Option<TranscribeReply> {
    let live = matches!(cmd, TranscribeCommand::StartLive { .. });
    let cmd = match cmd {
        TranscribeCommand::StartLive { stream_dir } if stream_dir.is_empty() => TranscribeCommand::StartLive { stream_dir: audio_ui::stream_dir().unwrap_or_default() },
        other => other,
    };
    let r = {
        let win = w.borrow();
        let note = shown(&win).and_then(|(_, i)| win.panes[i].as_ref()).map(|p| (p.ed.note_id, p.ed.note.state()));
        with_tr(|t, s| {
            if live {
                audio_ui::attach_tap(t);
            }
            t.apply(cmd, s, note, nb_app::now_ms())
        })
    };
    if let Some(TranscribeReply::Error { message }) = &r {
        if !live {
            let mut c = message.chars();
            let m = c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
            w.borrow_mut().toast(&m);
        }
    }
    if let Ok(win) = w.try_borrow() {
        push(&win, true);
    }
    r
}

/// Aller au passage : position de la frise, puis lecture à cet instant.
fn seek(w: &Rc<RefCell<Win>>, recording: &str, file_ms: u64) {
    if let Some(TranscribeReply::Seek { timeline_ms }) = command(w, TranscribeCommand::SeekTo { recording: recording.to_string(), file_ms }) {
        audio_ui::run(w, nb_app::audio::AudioCommand::Seek { ms: timeline_ms });
        let playing = audio_ui::record_for(w.borrow().pane().map(|p| p.ed.note_id)).is_some_and(|r| r.playback_state == 1);
        if !playing {
            audio_ui::run(w, nb_app::audio::AudioCommand::TogglePlayback);
        }
    }
}

/// Passages des transcriptions de la note affichée qui contiennent `query` (instant du mot).
fn hits(w: &Rc<RefCell<Win>>, query: &str) -> Vec<nb_app::transcribe::TranscriptHit> {
    let win = w.borrow();
    let Some(p) = win.pane() else { return Vec::new() };
    if query.trim().is_empty() {
        return Vec::new();
    }
    with_tr(|t, s| t.transcript_hits(s, &win.lib.search, p.ed.note_id, p.ed.note.state(), query.trim())).unwrap_or_default()
}

fn push_hits(w: &Rc<RefCell<Win>>, found: &[nb_app::transcribe::TranscriptHit]) {
    let win = w.borrow();
    let Some(a) = win.app() else { return };
    let rows: Vec<TrHit> = found
        .iter()
        .map(|h| TrHit { recording: h.recording.as_str().into(), file_ms: h.file_ms.min(i32::MAX as u64) as i32, time: nb_app::transcribe::nb_transcribe::transcript::format_timestamp(h.file_ms).into(), text: h.text.as_str().into() })
        .collect();
    crate::window::sync_model(a.global::<Au>().get_tr_hits(), rows, |m| a.global::<Au>().set_tr_hits(m));
}

/// Note ouverte depuis une recherche : si les termes sont dans une transcription, la lecture se
/// place sur le mot trouvé et l'onglet Transcription montre les passages.
pub(super) fn reveal_hits(w: &Rc<RefCell<Win>>, query: &str) {
    if !available() {
        return;
    }
    let found = hits(w, query);
    if found.is_empty() {
        return;
    }
    if let Some(a) = w.borrow().app() {
        let g = a.global::<Au>();
        g.set_tr_query(query.trim().into());
        g.set_panel(true);
        g.set_panel_tab(1);
    }
    push_hits(w, &found);
    if let Some(TranscribeReply::Seek { timeline_ms }) = command(w, TranscribeCommand::SeekTo { recording: found[0].recording.clone(), file_ms: found[0].file_ms }) {
        audio_ui::run(w, nb_app::audio::AudioCommand::Seek { ms: timeline_ms });
        let t = nb_app::transcribe::nb_transcribe::transcript::format_timestamp(timeline_ms);
        w.borrow_mut().toast(&tr1("desktop-transcribe-passage-trouve-enregistrement", t));
    }
}

/// Branche les rappels du global `Au` (transcription).
pub(super) fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let g = app.global::<Au>();
    g.set_live_captions(LIVE_CAPTIONS.with(|c| c.get()));
    if let Ok(w) = win.try_borrow() {
        push(&w, true);
    }
    macro_rules! on {
        ($m:ident, |$($a:ident),*| $body:expr) => {{
            let w = Rc::downgrade(win);
            g.$m(move |$($a),*| {
                let Some(w) = w.upgrade() else { return };
                $body(&w);
            });
        }};
    }
    on!(on_tr_start, |rec| |w: &Rc<RefCell<Win>>| {
        // Modèle absent : il sera téléchargé (avancement dans la section) ; le dialogue montre
        // la taille au premier usage.
        let missing = with_tr(|t, s| t.view(s, None, None).models.iter().any(|m| m.selected && m.state != 3)).unwrap_or(false);
        command(w, TranscribeCommand::Start { recording: rec.to_string() });
        if missing {
            if let Some(a) = w.borrow().app() {
                a.global::<Au>().set_tr_model_dialog(true);
            }
        }
    });
    on!(on_tr_cancel, |rec| |w: &Rc<RefCell<Win>>| {
        command(w, TranscribeCommand::Cancel { recording: rec.to_string() });
    });
    on!(on_tr_seek, |rec, ms| |w: &Rc<RefCell<Win>>| seek(w, &rec, ms.max(0) as u64));
    on!(on_tr_copy_all, | | |w: &Rc<RefCell<Win>>| {
        if let Some(TranscribeReply::Text(t)) = command(w, TranscribeCommand::CopyAll) {
            if t.is_empty() {
                w.borrow_mut().toast(&tr("desktop-transcribe-aucune-transcription-copier"));
            } else if let Ok(mut cb) = arboard::Clipboard::new() {
                let _ = cb.set_text(t);
                w.borrow_mut().toast(&tr("desktop-transcribe-transcription-copiee"));
            }
        }
    });
    on!(on_tr_set_language, |code| |w: &Rc<RefCell<Win>>| {
        command(w, TranscribeCommand::SetLanguage { code: code.to_string() });
    });
    on!(on_tr_select_model, |id| |w: &Rc<RefCell<Win>>| {
        command(w, TranscribeCommand::SetModel { id: id.to_string() });
    });
    on!(on_tr_download, |id| |w: &Rc<RefCell<Win>>| {
        command(w, TranscribeCommand::DownloadModel { id: id.to_string() });
    });
    on!(on_tr_cancel_download, |id| |w: &Rc<RefCell<Win>>| {
        command(w, TranscribeCommand::CancelDownload { id: id.to_string() });
    });
    on!(on_tr_delete_model, |id| |w: &Rc<RefCell<Win>>| {
        command(w, TranscribeCommand::DeleteModel { id: id.to_string() });
    });
    on!(on_tr_search, |q| |w: &Rc<RefCell<Win>>| {
        let found = hits(w, &q);
        push_hits(w, &found);
    });
    on!(on_set_live_captions, |on| |w: &Rc<RefCell<Win>>| {
        LIVE_CAPTIONS.with(|c| c.set(on));
        let _ = LibraryStore::set_setting(&w.borrow().lib.store, PREF_LIVE, &[u8::from(on)]);
        if let Some(a) = w.borrow().app() {
            a.global::<Au>().set_live_captions(on);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caption_keeps_the_end_on_a_word_boundary() {
        assert_eq!(caption_tail("Bonjour à tous", 40), "Bonjour à tous");
        let long = "La photosynthèse transforme la lumière en énergie chimique dans les feuilles";
        let c = caption_tail(long, 30);
        assert!(c.starts_with('…') && c.ends_with("feuilles") && c.chars().count() <= 31, "{c}");
        assert_eq!(size_label(142), "142 Mo");
        assert_eq!(size_label(3100), "3,0 Go");
    }
}
