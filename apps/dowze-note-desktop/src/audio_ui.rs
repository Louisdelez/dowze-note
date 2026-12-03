//! Audio dans la coquille de bureau (écran 26) : barre Enregistrer / Lecture / frise, panneau
//! « Enregistrements » (liste, sauts ±10 s, vitesse, voix, égaliseur, montage, export), rideau du
//! décompte, pilule « Enregistrement en cours dans… », relecture synchronisée sur le canevas,
//! toasts des incidents, réservations avant de fermer / changer de note / supprimer.
//!
//! **Un seul** `AudioController` (nb-app) pour tout le processus, partagé par les fenêtres ; il
//! suit la note affichée de la fenêtre active. Le service est cadencé par une minuterie de 50 ms
//! (capture, minuteur, vumètre, fin de lecture) ; la relecture est appliquée au canevas à chaque
//! image. macOS : l'autorisation du micro est demandée de façon asynchrone avant le premier
//! enregistrement (sinon cpal bloquerait sur la question du système).
//!
//! Module enfant de `window.rs` (partage `Win`).

use std::cell::Cell;

use nb_app::audio::{AudioCommand, AudioController, AudioNotice, AudioRecord, AudioReply};

use super::*;
use crate::{Au, AuRec, AuSeg};

thread_local! {
    static AUDIO: RefCell<Option<AudioController>> = const { RefCell::new(None) };
    /// Client de stockage du service (assets audio, notes fermées).
    static STORE: RefCell<Option<StoreClient>> = const { RefCell::new(None) };
    /// Décalage de l'horloge audio (captures scriptées : le temps avance d'un coup).
    static CLOCK_OFFSET: Cell<i64> = const { Cell::new(0) };
    /// Capture réelle : l'autorisation du micro est à demander (pas pour le micro synthétique).
    static NEEDS_PERMISSION: Cell<bool> = const { Cell::new(false) };
    /// Micros connus : nom affiché → identifiant.
    static INPUTS: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    /// Toucher de l'outil Main : position et instant du poser.
    static HAND_DOWN: Cell<Option<(f32, f32, f64)>> = const { Cell::new(None) };
    /// Dernier modèle de vue poussé (évite de réécrire les propriétés à chaque tour).
    static LAST: RefCell<Option<AudioRecord>> = const { RefCell::new(None) };
    /// Toasts reçus avant l'ouverture d'une fenêtre (récupération au démarrage).
    static PENDING: RefCell<Vec<AudioNotice>> = const { RefCell::new(Vec::new()) };
}

/// Horloge de l'audio (ms Unix).
pub fn now() -> i64 {
    nb_app::now_ms() + CLOCK_OFFSET.with(|c| c.get())
}

/// Avance l'horloge audio (captures scriptées).
pub fn advance_clock(ms: i64) {
    CLOCK_OFFSET.with(|c| c.set(c.get() + ms));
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

/// Modèle de vue audio pour `note` (transcription : position de lecture, état de la capture).
pub(super) fn record_for(note: Option<nb_model::ids::Uuid>) -> Option<AudioRecord> {
    with_audio(|a, _| a.record(note))
}

/// Prise PCM de l'enregistrement en cours pour le prochain direct (≈ 13 ms de latence) ; sans
/// prise (pas de capture), le direct suit le fichier Ogg du flux.
pub(super) fn attach_tap(tr: &mut nb_app::transcribe::TranscribeController) {
    tr.set_live_tap(with_audio(|a, _| a.subscribe_pcm().ok()).flatten());
}

/// Dossier des flux en cours d'écriture (secours Ogg du direct ; capture native seulement).
pub(super) fn stream_dir() -> Option<String> {
    NEEDS_PERMISSION.with(|n| n.get()).then(|| dirs::data_dir().unwrap_or_else(|| std::path::PathBuf::from(".")).join("Dowze Note").join("audio-streams").to_string_lossy().into_owned())
}

/// Audio présent.
pub fn available() -> bool {
    AUDIO.with(|a| a.borrow().is_some())
}

/// Démarrage : le service (natif, ou micro synthétique pour les captures) ; récupère les flux
/// interrompus ; lance l'horloge.
pub fn init(ctrl: Option<AudioController>, needs_permission: bool) {
    let Some(mut ctrl) = ctrl else { return };
    let store = client();
    ctrl.recover(now(), &mut [], &store);
    PENDING.with(|p| p.borrow_mut().extend(ctrl.take_notices()));
    AUDIO.with(|a| *a.borrow_mut() = Some(ctrl));
    STORE.with(|s| *s.borrow_mut() = Some(store));
    NEEDS_PERMISSION.with(|n| n.set(needs_permission));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(50), tick);
    std::mem::forget(timer);
}

/// Service natif (cpal) dans `<données>/Dowze Note`, sinon `None` (pas de micro, pas de sortie).
pub fn native() -> Option<AudioController> {
    let dir = dirs::data_dir().unwrap_or_else(|| std::path::PathBuf::from(".")).join("Dowze Note");
    match AudioController::native(&dir) {
        Ok(c) => Some(c),
        Err(e) => {
            eprintln!("audio indisponible : {e}");
            None
        }
    }
}

// ------------------------------------------------------------------ crochets de `Win`

/// Avant une validation dans `ed` : temps audio de la note.
pub(super) fn stamp(ed: &mut EditorController) {
    let t = now();
    AUDIO.with(|a| {
        if let Ok(a) = a.try_borrow() {
            if let Some(a) = a.as_ref() {
                a.stamp(ed, t);
            }
        }
    });
}

/// Message si changer de note est refusé (écriture de l'audio en cours).
pub(super) fn change_blocked() -> Option<String> {
    with_audio(|a, _| a.guard_code(0, None)).filter(|g| !g.allowed && !g.confirm).map(|g| g.message)
}

/// Message si supprimer la note `id` est refusé (elle enregistre).
pub(super) fn delete_blocked(id: &str) -> Option<String> {
    with_audio(|a, _| a.guard_code(1, Some(id.to_string()))).filter(|g| !g.allowed).map(|g| g.message)
}

/// Fermeture de la dernière fenêtre : `true` si l'on peut fermer tout de suite ; sinon la
/// confirmation est affichée (capture en cours) ou un toast explique le refus.
pub(super) fn may_close(win: &mut Win) -> bool {
    if WINDOWS.with(|ws| ws.borrow().len()) > 1 {
        return true;
    }
    let Some(g) = with_audio(|a, _| a.guard_code(2, None)) else { return true };
    if g.allowed {
        return true;
    }
    if g.confirm {
        if let Some(a) = win.app() {
            a.global::<Au>().set_quit_confirm(true);
        }
    } else {
        win.toast(&g.message);
    }
    false
}

/// Outil Main : poser / lever ; un toucher bref sans glisser saute à l'instant d'écriture.
pub(super) fn hand_pointer(win: &mut Win, pane: usize, phase: i32, x: f32, y: f32) {
    let t = mono_ms();
    match phase {
        0 => HAND_DOWN.with(|h| h.set(Some((x, y, t)))),
        2 => {
            let Some((x0, y0, t0)) = HAND_DOWN.with(|h| h.take()) else { return };
            if (x - x0).hypot(y - y0) > 6.0 || t - t0 > 400.0 {
                return;
            }
            let Some(p) = win.panes[pane].as_mut() else { return };
            let r = with_audio(|a, s| {
                let can = a.record(Some(p.ed.note_id)).can_play;
                can.then(|| a.apply(AudioCommand::TapAt { x, y }, now(), Some(&mut p.ed), s))
            })
            .flatten();
            if matches!(r, Some(AudioReply::Tapped { seeked: true })) {
                win.request_redraw();
            }
        }
        _ => {}
    }
}

/// Relecture appliquée au canevas d'un panneau (avant son rendu).
pub(super) fn replay(ed: &EditorController, canvas: &mut CanvasView) -> bool {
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

// ------------------------------------------------------------------ horloge

fn active_window() -> Option<Rc<RefCell<Win>>> {
    phase2::active_window().or_else(|| WINDOWS.with(|ws| ws.borrow().first().cloned()))
}

/// Tour d'horloge (50 ms) : service, événements, note affichée, vues.
fn tick() {
    let t = now();
    let wins: Vec<Rc<RefCell<Win>>> = WINDOWS.with(|ws| ws.borrow().clone());
    let active = active_window();
    let mut guards: Vec<(bool, std::cell::RefMut<Win>)> = wins.iter().filter_map(|w| w.try_borrow_mut().ok().map(|g| (active.as_ref().is_some_and(|a| Rc::ptr_eq(a, w)), g))).collect();
    let mut notices = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    let mut changed: Vec<nb_model::ids::Uuid> = Vec::new();
    let done = with_audio(|a, store| {
        // Note affichée : panneau actif de la fenêtre active (bibliothèque : aucune).
        let shown = guards.iter_mut().find(|(act, _)| *act).and_then(|(_, g)| {
            let editor = g.app().is_some_and(|a| a.global::<Ui>().get_screen() == 1);
            let f = g.focused;
            if editor {
                g.panes[f].as_mut().map(|p| p.ed.note_id)
            } else {
                None
            }
        });
        {
            let mut eds: Vec<&mut EditorController> = guards.iter_mut().flat_map(|(_, g)| g.panes.iter_mut().flatten().map(|p| &mut p.ed)).collect();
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
            notices.extend(r.notices);
            changed = r.changed_notes;
        }
        // Vue de chaque fenêtre (sa note affichée).
        for (act, g) in guards.iter_mut() {
            let note = g.app().filter(|a| a.global::<Ui>().get_screen() == 1).and_then(|_| g.panes[g.focused].as_ref().map(|p| p.ed.note_id));
            let rec = a.record(note);
            push(g, &rec, store, *act);
            if rec.playback_state == 1 && *act {
                g.request_redraw();
            }
        }
    });
    if done.is_none() {
        return;
    }
    for (act, g) in guards.iter_mut() {
        if changed.iter().any(|n| g.panes.iter().flatten().any(|p| p.ed.note_id == *n)) {
            g.after_edit();
        }
        if *act {
            for n in notices.drain(..) {
                match n {
                    AudioNotice::Show(tst) => g.toast(&tst.text),
                    AudioNotice::Dismiss(_) => {
                        g.toast_until = 1.0;
                    }
                }
            }
        }
    }
    // Pas de fenêtre active : les toasts attendront.
    if !notices.is_empty() {
        PENDING.with(|p| p.borrow_mut().extend(notices));
    }
}

/// Recopie le modèle de vue dans le global `Au` d'une fenêtre.
fn push(win: &Win, r: &AudioRecord, store: &StoreClient, active: bool) {
    let Some(app) = win.app() else { return };
    let g = app.global::<Au>();
    if !g.get_available() {
        g.set_available(true);
    }
    let same = active && LAST.with(|l| l.borrow().as_ref() == Some(r));
    if same {
        return;
    }
    if active {
        LAST.with(|l| *l.borrow_mut() = Some(r.clone()));
    }
    g.set_rec_state(r.recording_state as i32);
    g.set_countdown(r.countdown as i32);
    g.set_can_record(r.can_record);
    g.set_elapsed(r.elapsed_text.as_str().into());
    g.set_level(r.level);
    g.set_level_bars(r.level_bars as i32);
    g.set_meter_bars(r.meter_bars as i32);
    g.set_device(r.input_device.as_str().into());
    let elsewhere = r.recording_elsewhere.as_deref().and_then(uuid_of);
    let title = elsewhere.map(|u| LibraryStore::note(store, u).ok().flatten().map(|n| n.title).filter(|t| !t.is_empty()).unwrap_or_else(|| tr("library-untitled-note"))).unwrap_or_default();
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
    crate::window::sync_model(g.get_eq(), r.eq.clone(), |m| g.set_eq(m));
    let total = r.duration_ms.max(1) as f32;
    crate::window::sync_model(g.get_segments(), r.segments.iter().map(|s| AuSeg { id: s.id.as_str().into(), start: s.start_ms as f32 / total, end: s.end_ms as f32 / total, label: s.label.as_str().into() }).collect::<Vec<_>>(), |m| g.set_segments(m));
    crate::window::sync_model(g.get_recordings(), r.recordings
            .iter()
            .map(|x| AuRec { id: x.id.as_str().into(), name: x.name.as_str().into(), duration: x.duration.as_str().into(), playing: r.playing_recording.as_deref() == Some(x.id.as_str()) && r.playback_state == 1 })
            .collect::<Vec<_>>(), |m| g.set_recordings(m));
    g.set_replay_hidden(r.replay_hidden);
    // Réunion : sources, vumètres, mixage, permission du son système.
    g.set_sources(r.sources as i32);
    g.set_mic_level(r.mic_level);
    g.set_system_level(r.system_level.unwrap_or(0.0));
    g.set_has_system_level(r.system_level.is_some());
    g.set_mic_gain(r.mix.mic_gain_db);
    g.set_system_gain(r.mix.system_gain_db);
    g.set_headphones(r.mix.headphones);
    g.set_sys_permission(r.system_audio.permission as i32);
    g.set_sys_backend(r.system_audio.backend.as_str().into());
    g.set_sys_detail(r.system_audio.detail.as_str().into());
    g.set_sys_has_settings(r.system_audio.settings_url.is_some());
}

// ------------------------------------------------------------------ commandes

/// Commande audio sur la note du panneau actif de `w`.
pub(super) fn run(w: &Rc<RefCell<Win>>, cmd: AudioCommand) -> Option<AudioReply> {
    phase2::set_active(w);
    let mut win = w.borrow_mut();
    let f = win.focused;
    let r = {
        let Win { panes, .. } = &mut *win;
        let ed = panes[f].as_mut().map(|p| &mut p.ed);
        with_audio(|a, s| a.apply(cmd, now(), ed, s))
    };
    if let Some(AudioReply::Error { message }) = &r {
        let mut c = message.chars();
        let m = c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
        win.toast(&m);
    }
    win.after_edit();
    drop(win);
    tick();
    r
}

/// Bouton Enregistrer : autorisation du micro d'abord (macOS), sans bloquer.
fn record(w: &Rc<RefCell<Win>>) {
    if !NEEDS_PERMISSION.with(|n| n.get()) {
        run(w, AudioCommand::Record);
        return;
    }
    match crate::platform::mic_permission() {
        crate::platform::MicPermission::Granted => {
            run(w, AudioCommand::Record);
        }
        crate::platform::MicPermission::Denied => {
            w.borrow_mut().toast(&nb_app::audio::notice_text("errorRecordingNoPermissionsTitle", &[]));
        }
        crate::platform::MicPermission::Undetermined => {
            phase2::set_active(w);
            crate::platform::request_mic_permission(move |granted| {
                // Réponse sur un fil d'AVFoundation : retour sur la boucle de Slint.
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(w) = active_window() else { return };
                    if granted {
                        run(&w, AudioCommand::Record);
                    } else {
                        w.borrow_mut().toast(&nb_app::audio::notice_text("errorRecordingNoPermissionsTitle", &[]));
                    }
                });
            });
        }
    }
}

fn recording_ids(w: &Rc<RefCell<Win>>) -> Vec<String> {
    w.borrow().app().map(|a| a.global::<Au>().get_recordings().iter().map(|r| r.id.to_string()).collect()).unwrap_or_default()
}

fn refresh_inputs(w: &Rc<RefCell<Win>>) {
    if let Some(AudioReply::Inputs(v)) = with_audio(|a, s| a.apply(AudioCommand::ListInputs, now(), None, s)) {
        INPUTS.with(|i| *i.borrow_mut() = v.iter().map(|d| (d.name.clone(), d.id.clone())).collect());
        if let Some(a) = w.borrow().app() {
            crate::window::sync_model(a.global::<Au>().get_inputs(), v.iter().map(|d| SharedString::from(d.name.as_str())).collect::<Vec<_>>(), |m| a.global::<Au>().set_inputs(m));
        }
    }
}

/// Branche les rappels du global `Au`.
pub(super) fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let g = app.global::<Au>();
    g.set_available(available());
    macro_rules! on {
        ($m:ident, |$($a:ident),*| $body:expr) => {{
            let w = Rc::downgrade(win);
            g.$m(move |$($a),*| {
                let Some(w) = w.upgrade() else { return };
                let _ = &w;
                $body(&w);
            });
        }};
    }
    on!(on_record, | | |w: &Rc<RefCell<Win>>| record(w));
    on!(on_stop, | | |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::Stop);
    });
    on!(on_pause_resume, | | |w: &Rc<RefCell<Win>>| {
        let paused = w.borrow().app().is_some_and(|a| a.global::<Au>().get_rec_state() == 3);
        run(w, if paused { AudioCommand::Resume } else { AudioCommand::Pause });
    });
    on!(on_skip_countdown, | | |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::SkipCountdown);
    });
    on!(on_toggle_play, | | |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::TogglePlayback);
    });
    on!(on_skip, |ms| |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::Skip { delta_ms: ms as i64 });
    });
    on!(on_scrub, |f| |w: &Rc<RefCell<Win>>| {
        let total = with_audio(|a, _| a.record(a.open_note_id()).duration_ms).unwrap_or(0);
        run(w, AudioCommand::Scrub { ms: Some((f.clamp(0.0, 1.0) * total as f32) as u64) });
    });
    on!(on_scrub_end, | | |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::Scrub { ms: None });
    });
    on!(on_set_speed, |v| |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::SetSpeed { speed: v });
    });
    on!(on_set_boost, |v| |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::SetVoiceBoost { amount: v });
    });
    on!(on_set_eq, |band, v| |w: &Rc<RefCell<Win>>| {
        let mut gains: Vec<f32> = w.borrow().app().map(|a| a.global::<Au>().get_eq().iter().collect()).unwrap_or_else(|| vec![0.0; 5]);
        gains.resize(5, 0.0);
        if let Some(x) = gains.get_mut(band as usize) {
            *x = v;
        }
        run(w, AudioCommand::SetEq { gains });
    });
    on!(on_reset_eq, | | |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::SetEq { gains: vec![0.0; 5] });
    });
    on!(on_play_rec, |id| |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::PlayRecording { id: id.to_string() });
    });
    on!(on_rename, |id, name| |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::Rename { id: id.to_string(), name: name.trim().to_string() });
    });
    on!(on_split, |id| |w: &Rc<RefCell<Win>>| {
        // Scinder à la position de lecture si elle est dans cet extrait, sinon au milieu.
        let at = with_audio(|a, _| {
            let r = a.record(a.open_note_id());
            let seg = r.segments.iter().find(|s| s.id == id.as_str())?;
            let pos = r.scrub_ms.unwrap_or(r.position_ms);
            Some(if pos > seg.start_ms && pos < seg.end_ms { pos - seg.start_ms } else { (seg.end_ms - seg.start_ms) / 2 })
        })
        .flatten()
        .unwrap_or(0);
        run(w, AudioCommand::Split { id: id.to_string(), at_ms: at });
    });
    on!(on_trim, |id, a0, b0| |w: &Rc<RefCell<Win>>| {
        let len = with_audio(|a, _| {
            let r = a.record(a.open_note_id());
            r.segments.iter().find(|s| s.id == id.as_str()).map(|s| s.end_ms - s.start_ms)
        })
        .flatten()
        .unwrap_or(0);
        let (from, to) = ((a0.clamp(0.0, 1.0) * len as f32) as u64, (b0.clamp(0.0, 1.0) * len as f32) as u64);
        run(w, AudioCommand::Trim { id: id.to_string(), from_ms: from, to_ms: to });
    });
    on!(on_merge, | | |w: &Rc<RefCell<Win>>| {
        let ids = recording_ids(w);
        let name = w.borrow().app().and_then(|a| a.global::<Au>().get_recordings().row_data(0).map(|r| r.name.to_string())).unwrap_or_default();
        run(w, AudioCommand::Merge { ids, name });
    });
    on!(on_delete, |id| |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::Delete { ids: vec![id.to_string()] });
    });
    on!(on_move, |id, dir| |w: &Rc<RefCell<Win>>| {
        let mut ids = recording_ids(w);
        if let Some(i) = ids.iter().position(|x| x == id.as_str()) {
            let j = (i as i32 + dir).clamp(0, ids.len() as i32 - 1) as usize;
            ids.swap(i, j);
            run(w, AudioCommand::Reorder { ids });
        }
    });
    on!(on_export, |id, fmt| |w: &Rc<RefCell<Win>>| {
        if let Some(AudioReply::File(f)) = run(w, AudioCommand::Export { id: id.to_string(), format: fmt as u8 }) {
            if let Some(path) = rfd::FileDialog::new().set_title(tr("desktop-audio-exporter-enregistrement")).set_file_name(&f.file_name).save_file() {
                match std::fs::write(&path, &f.bytes) {
                    Ok(()) => w.borrow_mut().toast(&tr("desktop-audio-enregistrement-exporte")),
                    Err(e) => w.borrow_mut().toast(&e.to_string()),
                }
            }
        }
    });
    on!(on_select_input, |name| |w: &Rc<RefCell<Win>>| {
        let id = INPUTS.with(|i| i.borrow().iter().find(|(n, _)| n == name.as_str()).map(|(_, id)| id.clone()));
        run(w, AudioCommand::SelectInput { device: id });
        if let Some(a) = w.borrow().app() {
            a.global::<Au>().set_device(name.clone());
        }
    });
    on!(on_toggle_panel, | | |w: &Rc<RefCell<Win>>| {
        let open = w.borrow().app().is_some_and(|a| a.global::<Au>().get_panel());
        if !open {
            refresh_inputs(w);
        }
        if let Some(a) = w.borrow().app() {
            a.global::<Au>().set_panel(!open);
        }
    });
    on!(on_set_replay_hidden, |h| |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::SetReplayHidden { hidden: h });
    });
    on!(on_return_to_recording, | | |w: &Rc<RefCell<Win>>| {
        let id = w.borrow().app().map(|a| a.global::<Au>().get_elsewhere_id().to_string()).unwrap_or_default();
        if !id.is_empty() {
            w.borrow_mut().open_note(&id, 0);
            tick();
        }
    });
    on!(on_set_sources, |v| |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::SetSources { sources: v.clamp(0, 2) as u8 });
        // Son de l'ordinateur jamais demandé : la demande part tout de suite (sans bloquer
        // l'enregistrement, qui retomberait sinon sur le micro seul).
        if v != 0 && w.borrow().app().is_some_and(|a| a.global::<Au>().get_sys_permission() == 2) {
            run(w, AudioCommand::RequestSystemAudioPermission);
        }
    });
    on!(on_set_mix, |mic, sys, headphones| |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::SetMix { mic_gain_db: mic, system_gain_db: sys, headphones });
    });
    on!(on_request_system_permission, | | |w: &Rc<RefCell<Win>>| {
        run(w, AudioCommand::RequestSystemAudioPermission);
    });
    on!(on_open_system_settings, | | |w: &Rc<RefCell<Win>>| {
        if let Some(AudioReply::SystemAudio(st)) = run(w, AudioCommand::SystemAudioStatus) {
            if let Some(url) = st.settings_url {
                if let Err(e) = crate::platform::open_url(&url) {
                    w.borrow_mut().toast(&e);
                }
            }
        }
    });
    on!(on_quit_answer, |stop| |w: &Rc<RefCell<Win>>| {
        if let Some(a) = w.borrow().app() {
            a.global::<Au>().set_quit_confirm(false);
        }
        if stop {
            run(w, AudioCommand::Stop);
            menu(w, "close-window");
        }
    });
}

// ------------------------------------------------------------------ raccourcis

/// Raccourci audio de l'éditeur (écran 26 §5), sinon `None`.
pub(super) fn key(win: &Win, ch: char, shift: bool, cmd: bool, alt: bool) -> Option<AudioCommand> {
    if !available() || alt {
        return None;
    }
    let rec = with_audio(|a, _| a.record(win.pane().map(|p| p.ed.note_id)))?;
    match (ch, cmd, shift) {
        ('r' | 'R' | '\u{12}', true, false) => Some(if rec.recording_state >= 2 { AudioCommand::Stop } else { AudioCommand::Record }),
        (' ', false, false) if rec.can_play && !text_ui::editing(win) => Some(AudioCommand::TogglePlayback),
        ('\u{f702}', true, true) if rec.can_play => Some(AudioCommand::Skip { delta_ms: -nb_app::audio::SKIP_MS }),
        ('\u{f703}', true, true) if rec.can_play => Some(AudioCommand::Skip { delta_ms: nb_app::audio::SKIP_MS }),
        _ => None,
    }
}

/// Exécute un raccourci audio (Enregistrer passe par l'autorisation du micro).
pub(super) fn key_command(w: &Rc<RefCell<Win>>, cmd: AudioCommand) {
    if cmd == AudioCommand::Record {
        record(w);
    } else {
        run(w, cmd);
    }
}

/// Bouton Micro de la boîte à outils, « Nouvelle note avec enregistrement » : enregistrer, ou
/// arrêter si une capture est en cours.
/// Un enregistrement tourne (icône, rester éveillé).
pub(super) fn is_recording() -> bool {
    with_audio(|a, _| a.record(None).recording_state >= 1).unwrap_or(false)
}

pub(super) fn toggle_record(w: &Rc<RefCell<Win>>) {
    let recording = with_audio(|a, _| a.record(None).recording_state >= 1).unwrap_or(false);
    if recording {
        run(w, AudioCommand::Stop);
    } else {
        record(w);
    }
}
