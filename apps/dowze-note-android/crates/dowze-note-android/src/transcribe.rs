//! Transcription (nb-app `transcribe`: whisper.cpp on the CPU, built for Android with the NDK):
//! "Transcription" tab of the audio panel, live captions while recording, model dialog
//! (download at first use into `<cache>/whisper`, never in the APK), language (auto-detected by
//! default). One `TranscribeController` for the process, clocked every 250 ms — same logic as
//! the desktop shell (`apps/dowze-note-desktop/src/transcribe_ui.rs`), with one pane.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use nb_app::transcribe::{section_state, TranscribeCommand, TranscribeController, TranscribeReply, TranscriptViewRecord};
use nb_store::server::StoreClient;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::app::{app, client, App};
use crate::{Au, MobileWindow, TrHit, TrLang, TrModel, TrRow, Ui};

thread_local! {
    static TR: RefCell<Option<TranscribeController>> = const { RefCell::new(None) };
    static STORE: RefCell<Option<StoreClient>> = const { RefCell::new(None) };
    static LIVE_NOTE: Cell<Option<nb_model::ids::Uuid>> = const { Cell::new(None) };
    static LIVE_CAPTIONS: Cell<bool> = const { Cell::new(true) };
    static LAST: RefCell<Option<TranscriptViewRecord>> = const { RefCell::new(None) };
    static LANGS_PUSHED: Cell<bool> = const { Cell::new(false) };
}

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

pub fn available() -> bool {
    TR.with(|t| t.borrow().is_some())
}

/// whisper.cpp with models in `<cache>/whisper` (downloaded at first use).
pub fn init(cache_dir: &std::path::Path) {
    let store = client();
    let ctrl = match TranscribeController::native(&store, cache_dir) {
        Ok(c) => c,
        Err(e) => {
            log::error!("transcription indisponible : {e}");
            return;
        }
    };
    let live = nb_app::store::LibraryStore::setting(&store, PREF_LIVE).ok().flatten().map(|v| v.first() == Some(&1)).unwrap_or(true);
    LIVE_CAPTIONS.with(|c| c.set(live));
    TR.with(|t| *t.borrow_mut() = Some(ctrl));
    STORE.with(|s| *s.borrow_mut() = Some(store));
    log::info!("transcription : whisper.cpp (processeur), modèles dans {}", cache_dir.join("whisper").display());
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(250), tick);
    std::mem::forget(timer);
}

fn shown(win: &App) -> Option<nb_model::ids::Uuid> {
    let editor = win.window().is_some_and(|a| a.global::<Ui>().get_screen() == 1);
    editor.then(|| win.pane.as_ref().map(|p| p.ed.note_id)).flatten()
}

fn tick() {
    if !available() {
        return;
    }
    let Some(w) = app() else { return };
    drive_live(&w);
    let Ok(mut win) = w.try_borrow_mut() else { return };
    let now = nb_app::now_ms();
    let note = shown(&win);
    let changed = {
        let App { pane, lib, .. } = &mut *win;
        let n = note.and(pane.as_ref()).map(|p| (p.ed.note_id, p.ed.note.state()));
        with_tr(|t, s| t.tick(s, &mut lib.search, n, now)).unwrap_or(false)
    };
    for id in with_tr(|t, _| t.take_finished()).unwrap_or_default() {
        log::info!("transcription terminée : {}", nb_app::types::id_of(id));
        win.toast("Transcription terminée");
    }
    push(&win, changed);
}

/// Live transcription starts with the capture of the shown note and stops with it.
fn drive_live(w: &Rc<RefCell<App>>) {
    let Ok(win) = w.try_borrow() else { return };
    let note = shown(&win);
    drop(win);
    let Some(rec) = crate::audio::record_for(note) else { return };
    let capturing = rec.recording_state == 2 || rec.recording_state == 3;
    match LIVE_NOTE.with(|l| l.get()) {
        None if capturing && LIVE_CAPTIONS.with(|c| c.get()) && note.is_some() && rec.recording_note.as_deref() == note.map(nb_app::types::id_of).as_deref() => {
            if matches!(command(w, TranscribeCommand::StartLive { stream_dir: String::new() }), Some(TranscribeReply::Ok)) {
                LIVE_NOTE.with(|l| l.set(note));
                log::info!("transcription en direct : démarrée");
            }
        }
        Some(n) if rec.recording_state == 0 => {
            let last = w.borrow().pane.as_ref().filter(|p| p.ed.note_id == n).and_then(|p| nb_app::transcribe::latest_recording(p.ed.note.state()));
            command(w, TranscribeCommand::StopLive { recording: last });
            LIVE_NOTE.with(|l| l.set(None));
            log::info!("transcription en direct : arrêtée");
        }
        _ => {}
    }
}

fn push(win: &App, force: bool) {
    let Some(app) = win.window() else { return };
    let g = app.global::<Au>();
    let note = shown(win);
    let playback = crate::audio::record_for(note).filter(|r| r.playback_state != 0).map(|r| r.scrub_ms.unwrap_or(r.position_ms));
    let Some(v) = with_tr(|t, s| t.view(s, note.and(win.pane.as_ref()).map(|p| (p.ed.note_id, p.ed.note.state())), playback)) else { return };
    if !force && LAST.with(|l| l.borrow().as_ref() == Some(&v)) {
        return;
    }
    g.set_tr_local(v.local_engine);
    g.set_live_captions(LIVE_CAPTIONS.with(|c| c.get()));
    if !LANGS_PUSHED.with(|l| l.replace(true)) {
        g.set_tr_languages(ModelRc::new(VecModel::from(v.languages.iter().map(|l| TrLang { code: l.code.as_str().into(), name: l.name.as_str().into() }).collect::<Vec<_>>())));
    }
    g.set_tr_language(v.language.as_str().into());
    let name = v.languages.iter().find(|l| l.code == v.language).map(|l| l.name.clone()).unwrap_or_else(|| v.language.clone());
    g.set_tr_language_name(name.into());
    g.set_tr_model(v.model.as_str().into());
    g.set_tr_models(ModelRc::new(VecModel::from(
        v.models
            .iter()
            .map(|m| TrModel { id: m.id.as_str().into(), size: size_label(m.size_mb).into(), tier: m.tier as i32, state: m.state as i32, progress: m.progress, selected: m.selected, error: m.error.as_str().into() })
            .collect::<Vec<_>>(),
    )));
    let mut rows = Vec::new();
    for s in &v.sections {
        let detail = if s.state == section_state::FAILED { s.error.clone() } else { language_name(&v, &s.language) };
        rows.push(TrRow { kind: 0, recording: s.recording.as_str().into(), file_ms: 0, time: "".into(), text: s.title.as_str().into(), active: false, state: s.state as i32, progress: s.progress, detail: detail.into() });
        for seg in &s.segments {
            rows.push(TrRow { kind: 1, recording: s.recording.as_str().into(), file_ms: seg.file_ms.min(i32::MAX as u64) as i32, time: seg.time_label.as_str().into(), text: seg.text.as_str().into(), active: seg.active, state: 0, progress: 0.0, detail: "".into() });
        }
    }
    g.set_tr_rows(ModelRc::new(VecModel::from(rows)));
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

/// End of the stable text (at most `max` characters, cut at a space) for the captions.
pub fn caption_tail(stable: &str, max: usize) -> String {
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

fn command(w: &Rc<RefCell<App>>, cmd: TranscribeCommand) -> Option<TranscribeReply> {
    let live = matches!(cmd, TranscribeCommand::StartLive { .. });
    let cmd = match cmd {
        TranscribeCommand::StartLive { stream_dir } if stream_dir.is_empty() => TranscribeCommand::StartLive { stream_dir: crate::audio::stream_dir().unwrap_or_default() },
        other => other,
    };
    let r = {
        let win = w.borrow();
        let note = shown(&win).and(win.pane.as_ref()).map(|p| (p.ed.note_id, p.ed.note.state()));
        with_tr(|t, s| {
            if live {
                crate::audio::attach_tap(t);
            }
            t.apply(cmd, s, note, nb_app::now_ms())
        })
    };
    if let Some(TranscribeReply::Error { message }) = &r {
        log::warn!("transcription : {message}");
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

fn seek(w: &Rc<RefCell<App>>, recording: &str, file_ms: u64) {
    if let Some(TranscribeReply::Seek { timeline_ms }) = command(w, TranscribeCommand::SeekTo { recording: recording.to_string(), file_ms }) {
        crate::audio::run(nb_app::audio::AudioCommand::Seek { ms: timeline_ms });
        let playing = crate::audio::record_for(w.borrow().pane.as_ref().map(|p| p.ed.note_id)).is_some_and(|r| r.playback_state == 1);
        if !playing {
            crate::audio::run(nb_app::audio::AudioCommand::TogglePlayback);
        }
    }
}

fn hits(w: &Rc<RefCell<App>>, query: &str) -> Vec<nb_app::transcribe::TranscriptHit> {
    let win = w.borrow();
    let Some(p) = win.pane.as_ref() else { return Vec::new() };
    if query.trim().is_empty() {
        return Vec::new();
    }
    with_tr(|t, s| t.transcript_hits(s, &win.lib.search, p.ed.note_id, p.ed.note.state(), query.trim())).unwrap_or_default()
}

pub fn wire(window: &MobileWindow, win: &Rc<RefCell<App>>) {
    let g = window.global::<Au>();
    g.set_live_captions(LIVE_CAPTIONS.with(|c| c.get()));
    macro_rules! on {
        ($m:ident, |$($a:ident),*| $body:expr) => {{
            let w: Weak<RefCell<App>> = Rc::downgrade(win);
            g.$m(move |$($a),*| {
                let Some(w) = w.upgrade() else { return };
                $body(&w);
            });
        }};
    }
    on!(on_tr_start, |rec| |w: &Rc<RefCell<App>>| {
        let missing = with_tr(|t, s| t.view(s, None, None).models.iter().any(|m| m.selected && m.state != 3)).unwrap_or(false);
        command(w, TranscribeCommand::Start { recording: rec.to_string() });
        if missing {
            if let Some(a) = w.borrow().window() {
                a.global::<Au>().set_tr_model_dialog(true);
            }
        }
    });
    on!(on_tr_cancel, |rec| |w: &Rc<RefCell<App>>| {
        command(w, TranscribeCommand::Cancel { recording: rec.to_string() });
    });
    on!(on_tr_seek, |rec, ms| |w: &Rc<RefCell<App>>| seek(w, &rec, ms.max(0) as u64));
    on!(on_tr_copy_all, | | |w: &Rc<RefCell<App>>| {
        if let Some(TranscribeReply::Text(t)) = command(w, TranscribeCommand::CopyAll) {
            if t.is_empty() {
                w.borrow_mut().toast("Aucune transcription à copier");
            } else {
                crate::set_clipboard(&t);
                w.borrow_mut().toast("Transcription copiée");
            }
        }
    });
    on!(on_tr_set_language, |code| |w: &Rc<RefCell<App>>| {
        command(w, TranscribeCommand::SetLanguage { code: code.to_string() });
    });
    on!(on_tr_select_model, |id| |w: &Rc<RefCell<App>>| {
        command(w, TranscribeCommand::SetModel { id: id.to_string() });
    });
    on!(on_tr_download, |id| |w: &Rc<RefCell<App>>| {
        command(w, TranscribeCommand::DownloadModel { id: id.to_string() });
    });
    on!(on_tr_cancel_download, |id| |w: &Rc<RefCell<App>>| {
        command(w, TranscribeCommand::CancelDownload { id: id.to_string() });
    });
    on!(on_tr_delete_model, |id| |w: &Rc<RefCell<App>>| {
        command(w, TranscribeCommand::DeleteModel { id: id.to_string() });
    });
    on!(on_tr_search, |q| |w: &Rc<RefCell<App>>| {
        let found = hits(w, &q);
        let rows: Vec<TrHit> = found
            .iter()
            .map(|h| TrHit { recording: h.recording.as_str().into(), file_ms: h.file_ms.min(i32::MAX as u64) as i32, time: nb_app::transcribe::nb_transcribe::transcript::format_timestamp(h.file_ms).into(), text: h.text.as_str().into() })
            .collect();
        if let Some(a) = w.borrow().window() {
            a.global::<Au>().set_tr_hits(ModelRc::new(VecModel::from(rows)));
        }
    });
    on!(on_set_live_captions, |on| |w: &Rc<RefCell<App>>| {
        LIVE_CAPTIONS.with(|c| c.set(on));
        let _ = nb_app::store::LibraryStore::set_setting(&w.borrow().lib.store, PREF_LIVE, &[u8::from(on)]);
        if let Some(a) = w.borrow().window() {
            a.global::<Au>().set_live_captions(on);
        }
    });
}

/// Test hook: transcription of the last recording of the open note (debug builds only).
#[cfg(any(debug_assertions, feature = "test-hooks"))]
pub fn start_last(model: &str) {
    let Some(w) = app() else { return };
    let last = w.borrow().pane.as_ref().and_then(|p| nb_app::transcribe::latest_recording(p.ed.note.state()));
    command(&w, TranscribeCommand::SetModel { id: model.to_string() });
    match last {
        Some(rec) => {
            log::info!("essai : transcription de {rec} avec {model}");
            command(&w, TranscribeCommand::Start { recording: rec });
        }
        None => log::warn!("essai : aucun enregistrement dans la note"),
    }
}

/// Text of the transcripts of the open note (test hook, logs).
#[cfg(any(debug_assertions, feature = "test-hooks"))]
pub fn dump() {
    let Some(w) = app() else { return };
    if let Some(TranscribeReply::Text(t)) = command(&w, TranscribeCommand::CopyAll) {
        log::info!("essai : transcription = {t:?}");
    }
}
