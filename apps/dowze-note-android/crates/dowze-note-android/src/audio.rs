//! Audio: `nb-audio` through `nb_app::audio::AudioController` (cpal's AAudio host on Android),
//! `RECORD_AUDIO` asked at first use, foreground service while recording (background capture).

use std::cell::RefCell;

use nb_app::audio::{AudioCommand, AudioController, AudioNotice, AudioRecord, AudioReply};
use nb_app::canvas::CanvasView;
use nb_app::EditorController;
use nb_store::server::StoreClient;
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::app::{app, client};
use crate::{Au, AuRec, AuSeg, Ui};

thread_local! {
    static AUDIO: RefCell<Option<AudioController>> = const { RefCell::new(None) };
    static STORE: RefCell<Option<StoreClient>> = const { RefCell::new(None) };
    static LAST: RefCell<Option<AudioRecord>> = const { RefCell::new(None) };
    static DIR: RefCell<Option<std::path::PathBuf>> = const { RefCell::new(None) };
}

fn now() -> i64 {
    nb_app::now_ms()
}

fn with_audio<R>(f: impl FnOnce(&mut AudioController, &StoreClient) -> R) -> Option<R> {
    AUDIO.with(|a| {
        let mut a = a.try_borrow_mut().ok()?;
        let a = a.as_mut()?;
        STORE.with(|s| {
            let mut s = s.borrow_mut();
            let s = s.get_or_insert_with(client);
            Some(f(a, s))
        })
    })
}

/// Test hook (debug builds): `/data/local/tmp/dowze-note-mic.wav` (mono, 16-bit, 48 kHz) replaces the
/// microphone for the next recording — a `say`-generated sentence for the transcription test.
#[cfg(any(debug_assertions, feature = "test-hooks"))]
fn wav_microphone() -> Option<AudioController> {
    let bytes = std::fs::read("/data/local/tmp/dowze-note-mic.wav").ok()?;
    // Minimal RIFF reader: the `data` chunk of a PCM 16-bit file.
    let mut i = 12;
    let mut pcm = None;
    while i + 8 <= bytes.len() {
        let id = &bytes[i..i + 4];
        let len = u32::from_le_bytes(bytes[i + 4..i + 8].try_into().ok()?) as usize;
        if id == b"data" {
            pcm = Some(&bytes[i + 8..(i + 8 + len).min(bytes.len())]);
            break;
        }
        i += 8 + len + (len & 1);
    }
    let samples: Vec<f32> = pcm?.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect();
    log::info!("essai : micro remplacé par dowze-note-mic.wav ({:.1} s)", samples.len() as f32 / 48_000.0);
    let mut pos = 0usize;
    let gen: Box<dyn FnMut(usize) -> Vec<f32>> = Box::new(move |n| {
        let out: Vec<f32> = (0..n).map(|k| samples.get(pos + k).copied().unwrap_or(0.0)).collect();
        pos += n;
        out
    });
    let f = nb_app::audio::nb_audio::capture::SyntheticFactory { next_generator: Some(gen), ..Default::default() };
    Some(AudioController::with_factory(Box::new(f), Box::new(nb_app::audio::nb_audio::platform::NoKeepAwake)))
}

/// Native audio service in `<files>/audio`.
pub fn init(data_dir: &std::path::Path) {
    DIR.with(|d| *d.borrow_mut() = Some(data_dir.join("audio")));
    #[cfg(any(debug_assertions, feature = "test-hooks"))]
    let test = wav_microphone();
    #[cfg(not(any(debug_assertions, feature = "test-hooks")))]
    let test: Option<AudioController> = None;
    let native = || match AudioController::native(&data_dir.join("audio")) {
        Ok(c) => Some(c),
        Err(e) => {
            log::error!("audio indisponible : {e}");
            None
        }
    };
    let Some(mut ctrl) = test.or_else(native) else { return };
    let store = client();
    ctrl.recover(now(), &mut [], &store);
    let _ = ctrl.take_notices();
    AUDIO.with(|a| *a.borrow_mut() = Some(ctrl));
    STORE.with(|s| *s.borrow_mut() = Some(store));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(50), tick);
    std::mem::forget(timer);
}

/// Audio view for `note` (transcription: playback position, capture state).
pub fn record_for(note: Option<nb_model::ids::Uuid>) -> Option<AudioRecord> {
    with_audio(|a, _| a.record(note))
}

/// PCM tap of the capture for live transcription (≈ 13 ms latency).
#[cfg(feature = "transcribe")]
pub fn attach_tap(tr: &mut nb_app::transcribe::TranscribeController) {
    tr.set_live_tap(with_audio(|a, _| a.subscribe_pcm().ok()).flatten());
}

/// Streams being written (Ogg fallback of live transcription).
pub fn stream_dir() -> Option<String> {
    DIR.with(|d| d.borrow().as_ref().map(|p| p.join("audio-streams").to_string_lossy().into_owned()))
}

pub fn stamp(ed: &mut EditorController) {
    let t = now();
    AUDIO.with(|a| {
        if let Ok(a) = a.try_borrow() {
            if let Some(a) = a.as_ref() {
                a.stamp(ed, t);
            }
        }
    });
}

pub fn change_blocked() -> Option<String> {
    with_audio(|a, _| a.guard_code(0, None)).filter(|g| !g.allowed && !g.confirm).map(|g| g.message)
}

pub fn replay(ed: &EditorController, canvas: &mut CanvasView) -> bool {
    with_audio(|a, _| {
        if a.open_note_id() == Some(ed.note_id) {
            a.render_replay(ed, canvas);
            a.record(Some(ed.note_id)).playback_state == 1
        } else {
            canvas.apply_replay(ed, None);
            false
        }
    })
    .unwrap_or(false)
}

fn tick() {
    let Some(w) = app() else { return };
    let Ok(mut win) = w.try_borrow_mut() else { return };
    let t = now();
    let mut notices = Vec::new();
    let mut changed = Vec::new();
    let editor = win.window().is_some_and(|a| a.global::<Ui>().get_screen() == 1);
    let rec = with_audio(|a, store| {
        let shown = if editor { win.pane.as_ref().map(|p| p.ed.note_id) } else { None };
        {
            let mut eds: Vec<&mut EditorController> = win.pane.iter_mut().map(|p| &mut p.ed).collect();
            match shown.and_then(|id| eds.iter().position(|e| e.note_id == id)) {
                Some(i) => {
                    a.focus(eds[i], store);
                    a.note_changed(eds[i], store);
                }
                None => {
                    if let Some(open) = a.open_note_id() {
                        a.unfocus(open);
                    }
                }
            }
            let r = a.tick(t, &mut eds, store);
            notices = r.notices;
            changed = r.changed_notes;
        }
        a.record(shown)
    });
    let Some(rec) = rec else { return };
    // Foreground service follows the capture (background recording).
    if rec.recording_state >= 1 && !crate::service_running() {
        crate::service_start();
    } else if rec.recording_state == 0 && crate::service_running() {
        crate::service_stop();
    }
    if !changed.is_empty() && win.pane.as_ref().is_some_and(|p| changed.contains(&p.ed.note_id)) {
        win.after_edit();
    }
    for n in notices {
        if let AudioNotice::Show(tst) = n {
            win.toast(&tst.text);
        }
    }
    push(&win, &rec);
    if rec.playback_state == 1 {
        win.request_redraw();
    }
}

fn push(win: &crate::app::App, r: &AudioRecord) {
    if LAST.with(|l| l.borrow().as_ref() == Some(r)) {
        return;
    }
    LAST.with(|l| *l.borrow_mut() = Some(r.clone()));
    let Some(app) = win.window() else { return };
    let g = app.global::<Au>();
    g.set_available(true);
    g.set_rec_state(r.recording_state as i32);
    g.set_countdown(r.countdown as i32);
    g.set_can_record(r.can_record);
    g.set_elapsed(r.elapsed_text.as_str().into());
    g.set_level(r.level);
    g.set_level_bars(r.level_bars as i32);
    g.set_meter_bars(r.meter_bars as i32);
    g.set_device(r.input_device.as_str().into());
    let title = r.recording_elsewhere.as_deref().and_then(nb_app::types::uuid_of).map(|u| nb_app::store::LibraryStore::note(&win.lib.store, u).ok().flatten().map(|n| n.title).filter(|t| !t.is_empty()).unwrap_or_else(|| "Note sans titre".into())).unwrap_or_default();
    g.set_elsewhere_title(title.into());
    g.set_elsewhere_id(r.recording_elsewhere.clone().unwrap_or_default().into());
    g.set_play_state(r.playback_state as i32);
    g.set_can_play(r.can_play);
    let pos = r.scrub_ms.unwrap_or(r.position_ms);
    g.set_position(if r.duration_ms > 0 { (pos as f32 / r.duration_ms as f32).clamp(0.0, 1.0) } else { 0.0 });
    g.set_scrubbing(r.scrub_ms.is_some());
    g.set_position_text(r.position_text.as_str().into());
    g.set_duration_text(r.duration_text.as_str().into());
    g.set_position_a11y(r.position_a11y.as_str().into());
    g.set_speed(r.speed);
    g.set_boost(r.voice_boost);
    g.set_eq(ModelRc::new(VecModel::from(r.eq.clone())));
    let total = r.duration_ms.max(1) as f32;
    g.set_segments(ModelRc::new(VecModel::from(r.segments.iter().map(|s| AuSeg { id: s.id.as_str().into(), start: s.start_ms as f32 / total, end: s.end_ms as f32 / total, label: s.label.as_str().into() }).collect::<Vec<_>>())));
    g.set_recordings(ModelRc::new(VecModel::from(
        r.recordings
            .iter()
            .map(|x| AuRec { id: x.id.as_str().into(), name: x.name.as_str().into(), duration: x.duration.as_str().into(), playing: r.playing_recording.as_deref() == Some(x.id.as_str()) && r.playback_state == 1 })
            .collect::<Vec<_>>(),
    )));
    g.set_replay_hidden(r.replay_hidden);
}

/// Runs an audio command on the open note.
pub fn run(cmd: AudioCommand) -> Option<AudioReply> {
    let w = app()?;
    let r = {
        let mut win = w.borrow_mut();
        let r = {
            let ed = win.pane.as_mut().map(|p| &mut p.ed);
            with_audio(|a, s| a.apply(cmd, now(), ed, s))
        };
        if let Some(AudioReply::Error { message }) = &r {
            let m = message.clone();
            win.toast(&m);
        }
        win.after_edit();
        r
    };
    tick();
    r
}

/// Record button: `RECORD_AUDIO` (and notifications on Android 13+) first, without blocking.
pub fn record() {
    if crate::has_mic_permission() {
        run(AudioCommand::Record);
        return;
    }
    crate::request_mic_permission(|granted| {
        if granted {
            run(AudioCommand::Record);
        } else if let Some(a) = app() {
            a.borrow_mut().toast(&nb_app::audio::notice_text("errorRecordingNoPermissionsTitle", &[]));
        }
    });
}

pub fn toggle_record() {
    let recording = with_audio(|a, _| a.record(None).recording_state >= 1).unwrap_or(false);
    if recording {
        run(AudioCommand::Stop);
    } else {
        record();
    }
}

/// From inside a borrow of the app: deferred to the next loop turn.
pub fn toggle_record_later() {
    slint::Timer::single_shot(std::time::Duration::ZERO, toggle_record);
}
