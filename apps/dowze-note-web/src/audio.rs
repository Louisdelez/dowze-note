//! Audio (`26-audio.md`) par **nb-audio** via `nb_app::audio::AudioController`, comme la
//! coquille de bureau (`audio_ui.rs`) :
//!
//! * capture : `getUserMedia` → AudioWorklet → Web Worker d'encodage (session nb-audio, Opus pur
//!   Rust, Ogg, écriture dans IndexedDB chaque seconde) : voir `crate::capture`. Le contexte audio
//!   et le worklet sont préparés à l'ouverture de l'éditeur ; le micro s'ouvre (invite de
//!   permission) avant `AudioCommand::Record` ;
//! * lecture : le moteur de lecture de nb-audio (frise, WSOLA, égaliseur) est tiré par une
//!   pompe WebAudio (tampons `AudioBufferSourceNode` programmés ~250 ms d'avance) ;
//! * relecture : `render_replay` atténue ou masque, avant chaque image, l'encre écrite après la
//!   position de lecture ; toucher une entité (outil Main) saute à son instant.
//!
//! Horloge : [`tick`] toutes les 50 ms (capture, minuteur, vumètre, fin de lecture).

#[cfg(feature = "audio")]
pub use imp::*;

#[cfg(not(feature = "audio"))]
pub use stub::*;

#[cfg(not(feature = "audio"))]
mod stub {
    use dioxus::prelude::*;
    pub fn install() {}
    pub fn prewarm() {}
    pub fn change_blocked() -> Option<String> {
        None
    }
    pub fn recording_state() -> u8 {
        0
    }
    pub fn is_recording() -> bool {
        false
    }
    pub fn toggle_recording() {
        crate::core::toast({crate::util::t("web-audio-audio-non-disponible-version")});
    }
    pub fn before_render(_ed: &mut nb_app::EditorController, _view: &mut nb_app::canvas::CanvasView) -> bool {
        false
    }
    pub fn stamp(_ed: &mut nb_app::EditorController) {}
    pub fn key(_k: &str, _primary: bool, _shift: bool) -> bool {
        false
    }
    #[component]
    pub fn AudioBar() -> Element {
        rsx! {}
    }
}

#[cfg(feature = "audio")]
mod imp {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;
    use nb_app::audio::{AudioCommand, AudioController, AudioNotice, AudioRecord, AudioReply};
    use nb_audio::player::PlaybackEngine;
    use nb_audio::service::PlayerBackend;
    use wasm_bindgen::JsCast;

    use crate::core;
    use crate::ui::{use_rev, Icon};

    thread_local! {
        static AUDIO: RefCell<Option<AudioController>> = const { RefCell::new(None) };
        static OUT: RefCell<Option<Output>> = const { RefCell::new(None) };
        static LAST: RefCell<Option<AudioRecord>> = const { RefCell::new(None) };
        static PANEL: Cell<bool> = const { Cell::new(false) };
        static OPENING: Cell<bool> = const { Cell::new(false) };
    }

    // ------------------------------------------------------------------ lecture WebAudio

    /// Sortie WebAudio : contexte et moteur de la note en lecture.
    struct Output {
        ctx: web_sys::AudioContext,
        engine: Rc<RefCell<PlaybackEngine>>,
        /// Instant (s, horloge du contexte) de fin du dernier tampon programmé.
        next: f64,
        sources: Vec<(f64, web_sys::AudioBufferSourceNode)>,
        /// Avance programmée non encore entendue (ms de la frise).
        ahead_ms: Rc<Cell<u64>>,
    }

    /// Lecteur vu par nb-audio : position audible = tête de lecture − avance programmée.
    struct WebPlayer {
        engine: Rc<RefCell<PlaybackEngine>>,
        ahead_ms: Rc<Cell<u64>>,
    }

    impl PlayerBackend for WebPlayer {
        fn control(&mut self, f: &mut dyn FnMut(&mut PlaybackEngine)) {
            let was = self.engine.borrow().position_ms();
            f(&mut self.engine.borrow_mut());
            let e = self.engine.borrow();
            // Saut, pause : l'avance programmée est abandonnée.
            if e.position_ms() != was || !e.is_playing() {
                self.ahead_ms.set(0);
                OUT.with(|o| {
                    if let Some(o) = o.borrow_mut().as_mut() {
                        flush(o);
                    }
                });
            }
        }
        fn position_ms(&self) -> u64 {
            self.engine.borrow().position_ms().saturating_sub(self.ahead_ms.get())
        }
        fn is_playing(&self) -> bool {
            self.engine.borrow().is_playing()
        }
        fn duration_ms(&self) -> u64 {
            self.engine.borrow().duration_ms()
        }
        fn settings(&self) -> (f32, f32, [f32; 5]) {
            let e = self.engine.borrow();
            (e.speed(), e.voice_boost(), e.eq())
        }
    }

    fn flush(o: &mut Output) {
        for (_, s) in o.sources.drain(..) {
            #[allow(deprecated)]
            let _ = s.stop();
        }
        o.next = 0.0;
    }

    fn make_player(mut engine: PlaybackEngine) -> nb_audio::Result<Box<dyn PlayerBackend>> {
        let ctx = crate::capture::context();
        let Some(ctx) = ctx else { return Err(nb_audio::AudioError::Unsupported("WebAudio indisponible")) };
        engine.set_out_rate(ctx.sample_rate() as u32);
        let engine = Rc::new(RefCell::new(engine));
        let ahead = Rc::new(Cell::new(0));
        OUT.with(|o| {
            if let Some(old) = o.borrow_mut().as_mut() {
                flush(old);
            }
            *o.borrow_mut() = Some(Output { ctx, engine: engine.clone(), next: 0.0, sources: Vec::new(), ahead_ms: ahead.clone() });
        });
        Ok(Box::new(WebPlayer { engine, ahead_ms: ahead }))
    }

    /// Programme les tampons des 250 prochaines ms (100 ms chacun).
    fn pump() {
        OUT.with(|o| {
            let mut o = o.borrow_mut();
            let Some(o) = o.as_mut() else { return };
            let now = o.ctx.current_time();
            o.sources.retain(|(end, _)| *end > now);
            if !o.engine.borrow().is_playing() {
                return;
            }
            if o.ctx.state() == web_sys::AudioContextState::Suspended {
                let _ = o.ctx.resume();
            }
            let rate = o.ctx.sample_rate();
            if o.next < now {
                o.next = now + 0.02;
            }
            while o.next < now + 0.25 {
                let frames = (rate as f64 * 0.1) as usize;
                let mut buf = vec![0.0f32; frames * 2];
                let n = o.engine.borrow_mut().render(&mut buf, 2);
                if n == 0 && !o.engine.borrow().is_playing() {
                    break;
                }
                let Ok(ab) = o.ctx.create_buffer(2, frames as u32, rate) else { break };
                let mut l = vec![0.0f32; frames];
                let mut r = vec![0.0f32; frames];
                for i in 0..frames {
                    l[i] = buf[i * 2];
                    r[i] = buf[i * 2 + 1];
                }
                let _ = ab.copy_to_channel(&l, 0);
                let _ = ab.copy_to_channel(&r, 1);
                let Ok(src) = o.ctx.create_buffer_source() else { break };
                src.set_buffer(Some(&ab));
                let _ = src.connect_with_audio_node(&o.ctx.destination());
                let _ = src.start_with_when(o.next);
                o.next += frames as f64 / rate as f64;
                o.sources.push((o.next, src));
            }
            let speed = o.engine.borrow().speed() as f64;
            o.ahead_ms.set(((o.next - now).max(0.0) * 1000.0 * speed) as u64);
        });
    }

    // ------------------------------------------------------------------ service

    fn with_audio<R>(f: impl FnOnce(&mut AudioController, &nb_app::store::Client) -> R) -> Option<R> {
        let store = crate::persist::get().map(|p| p.server.client())?;
        AUDIO.with(|a| {
            let mut a = a.try_borrow_mut().ok()?;
            let a = a.as_mut()?;
            Some(f(a, &store))
        })
    }

    /// Démarrage : service, récupération des flux interrompus, horloge.
    pub fn install() {
        let maker: nb_audio::service::PlayerMaker = Box::new(make_player);
        let svc = nb_audio::AudioService::new(Box::new(crate::capture::ShellFactory), Box::new(nb_audio::platform::NoKeepAwake), maker, Box::new(|| nb_app::types::id_of(nb_app::types::new_uuid())));
        AUDIO.with(|a| *a.borrow_mut() = Some(AudioController::new(svc)));
        crate::util::set_interval(50, tick);
        expose_hooks();
        // Prises interrompues (onglet fermé pendant l'enregistrement) : réparées et validées dans
        // leur note, comme sur le bureau. Seul l'onglet écrivain s'en charge.
        wasm_bindgen_futures::spawn_local(async {
            if !crate::persist::get().map(|p| p.writer.get()).unwrap_or(false) {
                return;
            }
            let n = crate::capture::load_crashed().await;
            if n == 0 {
                return;
            }
            // Notes déjà ouvertes : la prise y est validée directement (sinon dans le stockage).
            let notices = core::try_with(|c| {
                let core::Core { session, other, lib, .. } = c;
                let store = &lib.store;
                let mut eds: Vec<&mut nb_app::EditorController> = [session.as_mut(), other.as_mut()].into_iter().flatten().map(|s| &mut s.ed).collect();
                AUDIO.with(|a| {
                    let mut a = a.borrow_mut();
                    let a = a.as_mut()?;
                    a.recover(nb_app::now_ms(), &mut eds, store);
                    Some(a.take_notices())
                })
            })
            .flatten()
            .unwrap_or_default();
            core::after_edit();
            log::info!("audio : {n} prise(s) interrompue(s) récupérée(s)");
            for n in notices {
                if let AudioNotice::Show(t) = n {
                    core::toast(t.text);
                }
            }
            let _ = core::try_with(|c| {
                let _ = c.lib.reload();
            });
            core::refresh();
        });
    }

    /// Préparation de l'audio à l'ouverture de l'éditeur (contexte, worklet, worker).
    pub fn prewarm() {
        crate::capture::prewarm();
    }

    /// Avant une validation dans `ed` : temps audio de la note (ops datées pendant la capture).
    pub fn stamp(ed: &mut nb_app::EditorController) {
        let t = nb_app::now_ms();
        AUDIO.with(|a| {
            if let Ok(a) = a.try_borrow() {
                if let Some(a) = a.as_ref() {
                    a.stamp(ed, t);
                }
            }
        });
    }

    /// Relecture appliquée au canevas (avant son rendu). `true` : lecture en cours (redessiner).
    pub fn before_render(ed: &mut nb_app::EditorController, view: &mut nb_app::canvas::CanvasView) -> bool {
        AUDIO.with(|a| {
            let Ok(mut a) = a.try_borrow_mut() else { return false };
            let Some(a) = a.as_mut() else { return false };
            if a.open_note_id() == Some(ed.note_id) {
                a.render_replay(ed, view);
                a.record(Some(ed.note_id)).playback_state == 1
            } else {
                view.apply_replay(ed, None);
                false
            }
        })
    }

    /// Message si changer de note est refusé (écriture de l'audio en cours).
    pub fn change_blocked() -> Option<String> {
        with_audio(|a, _| a.guard_code(0, None)).filter(|g| !g.allowed && !g.confirm).map(|g| g.message)
    }

    pub fn is_recording() -> bool {
        with_audio(|a, _| a.record(None).recording_state >= 1).unwrap_or(false)
    }

    /// État de la prise (0 aucune, 1 préparation, 2 en cours, 3 en pause) pour les annonces.
    pub fn recording_state() -> u8 {
        rec().recording_state as u8
    }

    /// Commande sur la note affichée.
    fn run(cmd: AudioCommand) -> Option<AudioReply> {
        let r = core::try_with(|c| {
            let core::Core { session, lib, .. } = c;
            let ed = session.as_mut().map(|s| &mut s.ed);
            let store = &lib.store;
            AUDIO.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(|a| a.apply(cmd, nb_app::now_ms(), ed, store))))
        })
        .flatten();
        if let Some(AudioReply::Error { message }) = &r {
            let mut ch = message.chars();
            core::toast(ch.next().map(|x| x.to_uppercase().collect::<String>() + ch.as_str()).unwrap_or_default());
        }
        core::after_edit();
        tick();
        r
    }

    /// Lecture à un instant de la frise (transcription, recherche).
    pub fn seek_and_play(ms: u64) {
        run(AudioCommand::Seek { ms });
        if rec().playback_state != 1 {
            run(AudioCommand::TogglePlayback);
        }
    }

    /// Bouton Enregistrer : micro ouvert d'abord (invite de permission), puis capture.
    fn record() {
        if OPENING.with(|o| o.replace(true)) {
            return;
        }
        wasm_bindgen_futures::spawn_local(async {
            let r = crate::capture::open().await;
            OPENING.with(|o| o.set(false));
            match r {
                Ok(_) => {
                    run(AudioCommand::Record);
                }
                Err(e) => core::error(&{crate::util::t("web-audio-enregistrement-impossible")}, crate::util::tf("web-audio-micro-indisponible", &[("e", e.to_string())])),
            }
        });
    }

    /// Arrêt : le worker termine l'encodage, puis le service valide la prise.
    fn stop() {
        crate::capture::finish_then(|| {
            run(AudioCommand::Stop);
        });
    }

    /// Bouton Micro de la boîte à outils : enregistrer, ou arrêter si une capture est en cours.
    pub fn toggle_recording() {
        if is_recording() {
            stop();
        } else {
            record();
        }
    }

    /// Raccourcis : ⌘R enregistrer / arrêter, Espace lecture, ⌘⇧← / → ±10 s.
    pub fn key(k: &str, primary: bool, shift: bool) -> bool {
        let Some(rec) = with_audio(|a, _| a.record(a.open_note_id())) else { return false };
        match (k, primary, shift) {
            ("r" | "R", true, false) => {
                toggle_recording();
                true
            }
            (" ", false, false) if rec.can_play => {
                run(AudioCommand::TogglePlayback);
                true
            }
            ("ArrowLeft", true, true) if rec.can_play => {
                run(AudioCommand::Skip { delta_ms: -nb_app::audio::SKIP_MS });
                true
            }
            ("ArrowRight", true, true) if rec.can_play => {
                run(AudioCommand::Skip { delta_ms: nb_app::audio::SKIP_MS });
                true
            }
            _ => false,
        }
    }

    /// Horloge (50 ms) : service, note affichée, pompe de lecture, toasts, vue.
    fn tick() {
        let t = nb_app::now_ms();
        let mut changed = false;
        let mut notices = Vec::new();
        let mut playing = false;
        let mut level = 0.0f32;
        let _ = core::try_with(|c| {
            let shown = c.screen == core::Screen::Editor;
            let core::Core { session, other, lib, .. } = c;
            let store = &lib.store;
            AUDIO.with(|a| {
                let Ok(mut a) = a.try_borrow_mut() else { return };
                let Some(a) = a.as_mut() else { return };
                let mut eds: Vec<&mut nb_app::EditorController> = [session.as_mut(), other.as_mut()].into_iter().flatten().map(|s| &mut s.ed).collect();
                if shown && !eds.is_empty() {
                    a.focus(eds[0], store);
                    a.note_changed(eds[0], store);
                } else if let Some(open) = a.open_note_id() {
                    a.unfocus(open);
                }
                let r = a.tick(t, &mut eds, store);
                notices.extend(r.notices);
                changed = !r.changed_notes.is_empty();
                let rec = a.record(a.open_note_id());
                playing = rec.playback_state == 1;
                // L'interface n'est redessinée que si un état visible « grossier » change (le
                // minuteur et la position à la seconde) ; le vumètre est mis à jour dans le DOM.
                let same = LAST.with(|l| l.borrow().as_ref().is_some_and(|o| coarse(o) == coarse(&rec)));
                level = rec.level;
                LAST.with(|l| *l.borrow_mut() = Some(rec));
                if !same {
                    changed = true;
                }
            });
        });
        pump();
        if let Some(m) = crate::util::document().query_selector(".audio-bar .meter").ok().flatten() {
            let _ = m.unchecked_into::<web_sys::HtmlElement>().style().set_property("--level", &format!("{level:.3}"));
        }
        for n in notices {
            if let AudioNotice::Show(tst) = n {
                core::toast(tst.text);
            }
        }
        if playing {
            crate::canvas::request_redraw();
        }
        if changed {
            let _ = core::try_with(|c| {
                if let Some(s) = c.session.as_mut() {
                    s.ed.flush(&c.lib.store);
                }
            });
            crate::canvas::request_redraw();
            core::refresh();
        }
    }

    /// Partie de l'état audio qui demande de redessiner l'interface.
    fn coarse(r: &AudioRecord) -> impl PartialEq + '_ {
        (
            (r.recording_state, r.countdown, r.can_record, &r.elapsed_text, &r.recording_elsewhere),
            (r.playback_state, &r.playing_recording, r.can_play, &r.position_text, &r.duration_text, r.duration_ms),
            (r.speed, r.replay_hidden, &r.recordings, &r.segments, r.scrub_ms),
        )
    }

    fn rec() -> AudioRecord {
        LAST.with(|l| l.borrow().clone()).unwrap_or_default()
    }

    /// Mesures et tests (`dowzeNote.audioState()`).
    fn expose_hooks() {
        let f = wasm_bindgen::closure::Closure::<dyn Fn() -> String>::new(|| {
            let r = rec();
            serde_json::json!({
                "recording_state": r.recording_state, "elapsed_ms": r.elapsed_ms, "level": r.level,
                "playback_state": r.playback_state, "position_ms": r.position_ms, "duration_ms": r.duration_ms,
                "recordings": r.recordings.iter().map(|x| x.name.clone()).collect::<Vec<_>>(),
                "replay_active": r.replay_active, "replay_hidden": r.replay_hidden, "device": r.input_device,
                "prepared": crate::capture::warmed(),
            })
            .to_string()
        });
        crate::util::expose("audioState", f.as_ref());
        f.forget();
        let c = wasm_bindgen::closure::Closure::<dyn Fn(String)>::new(|name: String| {
            let r = rec();
            let first = r.recordings.first().map(|x| x.id.clone()).unwrap_or_default();
            match name.as_str() {
                "record" => record(),
                "stop" => stop(),
                "play" => {
                    run(AudioCommand::TogglePlayback);
                }
                "hide" => {
                    run(AudioCommand::SetReplayHidden { hidden: true });
                }
                "dim" => {
                    run(AudioCommand::SetReplayHidden { hidden: false });
                }
                "seek0" => {
                    run(AudioCommand::Seek { ms: 0 });
                }
                "playFirst" => {
                    run(AudioCommand::PlayRecording { id: first });
                }
                _ => {}
            }
        });
        crate::util::expose("audio", c.as_ref());
        c.forget();
    }

    // ------------------------------------------------------------------ interface

    fn save_export(id: String, format: u8) {
        if let Some(AudioReply::File(f)) = run(AudioCommand::Export { id, format }) {
            crate::util::download(&f.bytes, &f.file_name, &f.mime);
        }
    }

    /// Barre audio de l'éditeur : enregistrer, lecture, frise, vitesse, relecture, liste.
    #[component]
    pub fn AudioBar() -> Element {
        let _ = use_rev();
        let r = rec();
        let panel = PANEL.with(|p| p.get());
        let recording = r.recording_state >= 1;
        if !recording && !r.can_play && r.recording_elsewhere.is_none() {
            return rsx! {};
        }
        let pos = r.scrub_ms.unwrap_or(r.position_ms);
        let dur = r.duration_ms.max(1);
        rsx! {
            div { class: "audio-bar", role: "toolbar", "aria-label": crate::util::t("web-audio-audio"),
                if let Some(other) = r.recording_elsewhere.clone() {
                    button { class: "btn small rec-pill", onclick: move |_| core::open_note(&other), span { class: "rec-dot" } span { {crate::util::t("web-audio-enregistrement-cours-autre-note")} } }
                }
                if recording {
                    span { class: "rec-dot", "aria-hidden": "true" }
                    span { class: "small", role: "timer", "aria-live": "off", if r.recording_state == 1 { {crate::util::tf("web-audio-depart", &[("countdown", r.countdown.to_string())])} } else { "{r.elapsed_text}" } }
                    span { class: "meter", "aria-hidden": "true", style: "--level:{r.level}" }
                    if r.recording_state == 2 || r.recording_state == 3 {
                        button { class: "icon-btn small", "aria-label": if r.recording_state == 3 { crate::util::t("web-audio-reprendre-enregistrement") } else { crate::util::t("web-audio-mettre-enregistrement-pause") },
                            onclick: move |_| { run(if r.recording_state == 3 { AudioCommand::Resume } else { AudioCommand::Pause }); },
                            Icon { name: if r.recording_state == 3 { "mic" } else { "pause" } } }
                    }
                    crate::live::LiveChip {}
                    button { class: "btn small danger", onclick: move |_| stop(), Icon { name: "square" } span { {crate::util::t("web-audio-arreter")} } }
                } else if r.can_play {
                    button { class: "icon-btn small", "aria-label": crate::util::t("web-audio-reculer-10-secondes"), onclick: move |_| { run(AudioCommand::Skip { delta_ms: -nb_app::audio::SKIP_MS }); }, Icon { name: "rotate-ccw" } }
                    button { class: "icon-btn", "aria-label": if r.playback_state == 1 { crate::util::t("web-audio-pause") } else { crate::util::t("web-audio-lire") }, onclick: move |_| { run(AudioCommand::TogglePlayback); },
                        Icon { name: if r.playback_state == 1 { "pause" } else { "play" } } }
                    button { class: "icon-btn small", "aria-label": crate::util::t("web-audio-avancer-10-secondes"), onclick: move |_| { run(AudioCommand::Skip { delta_ms: nb_app::audio::SKIP_MS }); }, Icon { name: "rotate-cw" } }
                    span { class: "small", "{r.position_text}" }
                    input { class: "scrub", r#type: "range", min: "0", max: "{dur}", value: "{pos}", "aria-label": crate::util::t("web-audio-position-lecture"), "aria-valuetext": "{r.position_a11y}",
                        oninput: move |e: FormEvent| { if let Ok(v) = e.value().parse::<u64>() { run(AudioCommand::Scrub { ms: Some(v) }); } },
                        onchange: move |_| { run(AudioCommand::Scrub { ms: None }); },
                    }
                    span { class: "small dim", "{r.duration_text}" }
                    select { "aria-label": crate::util::t("web-audio-vitesse-lecture"), onchange: move |e: FormEvent| { if let Ok(v) = e.value().parse::<f32>() { run(AudioCommand::SetSpeed { speed: v }); } },
                        for sp in nb_app::audio::SPEEDS { option { key: "{sp}", value: "{sp}", selected: (sp - r.speed).abs() < 0.01, "{sp}×" } }
                    }
                    button { class: "chip", "aria-pressed": "{r.replay_hidden}", title: crate::util::t("web-audio-pendant-lecture-encre-ecrite"),
                        onclick: move |_| { run(AudioCommand::SetReplayHidden { hidden: !r.replay_hidden }); }, if r.replay_hidden { {crate::util::t("web-audio-encre-venir-masquee")} } else { {crate::util::t("web-audio-encre-venir-attenuee")} } }
                    button { class: "icon-btn small", "aria-label": crate::util::t("web-audio-enregistrements"), "aria-expanded": "{panel}", onclick: move |_| { PANEL.with(|p| p.set(!p.get())); core::refresh(); }, Icon { name: "list" } }
                    button { class: "icon-btn small", "aria-label": crate::util::t("web-audio-nouvel-enregistrement"), onclick: move |_| record(), Icon { name: "mic" } }
                }
            }
            crate::live::LiveCaption {}
            if panel && r.can_play && !recording {
                div { class: "audio-panel", role: "region", "aria-label": crate::util::t("web-audio-enregistrements"),
                    div { class: "timeline", "aria-hidden": "true",
                        for s in r.segments.iter() {
                            span { key: "{s.id}", class: "seg", style: "left:{s.start_ms as f32 / dur as f32 * 100.0}%;width:{(s.end_ms - s.start_ms) as f32 / dur as f32 * 100.0}%", title: "{s.label}" }
                        }
                        span { class: "playhead", style: "left:{pos as f32 / dur as f32 * 100.0}%" }
                    }
                    ul { class: "rec-list",
                        for x in r.recordings.clone() {
                            li { key: "{x.id}", class: "rec-row", "data-playing": "{r.playing_recording.as_deref() == Some(x.id.as_str())}",
                                button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-audio-lire-2", &[("name", x.name.to_string())]), onclick: { let id = x.id.clone(); move |_| { run(AudioCommand::PlayRecording { id: id.clone() }); } }, Icon { name: "play" } }
                                input { class: "grow", r#type: "text", value: "{x.name}", "aria-label": crate::util::t("web-audio-nom-enregistrement"),
                                    onchange: { let id = x.id.clone(); move |e: FormEvent| { run(AudioCommand::Rename { id: id.clone(), name: e.value().trim().to_string() }); } } }
                                span { class: "small dim", "{x.duration}" }
                                button { class: "icon-btn tiny", title: crate::util::t("web-audio-exporter-ogg"), "aria-label": crate::util::tf("web-audio-exporter-ogg-2", &[("name", x.name.to_string())]), onclick: { let id = x.id.clone(); move |_| save_export(id.clone(), 0) }, Icon { name: "download" } }
                                button { class: "icon-btn tiny", title: crate::util::t("web-audio-exporter-wav"), "aria-label": crate::util::tf("web-audio-exporter-wav-2", &[("name", x.name.to_string())]), onclick: { let id = x.id.clone(); move |_| save_export(id.clone(), 1) }, Icon { name: "file-down" } }
                                button { class: "icon-btn tiny", title: crate::util::t("web-audio-transcrire"), "aria-label": crate::util::tf("web-audio-transcrire-2", &[("name", x.name.to_string())]), onclick: { let id = x.id.clone(); move |_| crate::transcribe::start(id.clone()) }, Icon { name: "file-text" } }
                                button { class: "icon-btn tiny", "aria-label": crate::util::tf("web-audio-supprimer", &[("name", x.name.to_string())]), onclick: { let id = x.id.clone(); move |_| { run(AudioCommand::Delete { ids: vec![id.clone()] }); } }, Icon { name: "trash-2" } }
                            }
                        }
                    }
                    crate::transcribe::TranscriptPanel { position_ms: pos, playing: r.playback_state == 1 }
                }
            }
        }
    }
}
