//! Enregistrement audio synchronisé avec l'écriture, lecture, relecture
//! (« replay ») et transcription.

use crate::platform::{self, format_duration, now_ms};
use crate::state::{AppState, Modal, PlayerState, RecorderState};
use dioxus::prelude::*;
use dowze_note_core::{new_id, Asset, Recording, TranscriptSegment};
use serde_json::Value;

pub fn start_recording(mut app: AppState) {
    if app.recorder.peek().active {
        return;
    }
    let (lang, live) = {
        let s = &app.lib.peek().settings;
        (s.language.clone(), s.live_transcription)
    };
    let rid = new_id();
    spawn(async move {
        let mut segments: Vec<TranscriptSegment> = Vec::new();
        let mut e = document::eval(platform::RECORD_JS);
        if e.send((lang, live)).is_err() {
            app.toast("Enregistrement indisponible sur cette plateforme");
            return;
        }
        loop {
            let Ok(v) = e.recv::<Value>().await else { break };
            match v["type"].as_str().unwrap_or("") {
                "started" => {
                    app.recorder.set(RecorderState { active: true, recording_id: Some(rid.clone()), started: now_ms(), ..Default::default() });
                }
                "level" => {
                    let mut r = app.recorder.write();
                    r.level = v["v"].as_f64().unwrap_or(0.0) as f32;
                    r.elapsed = (now_ms() - r.started).max(0) as u64;
                }
                "transcript" => segments.push(TranscriptSegment {
                    start_ms: v["start"].as_u64().unwrap_or(0) as u32,
                    end_ms: v["end"].as_u64().unwrap_or(0) as u32,
                    text: v["text"].as_str().unwrap_or("").trim().to_string(),
                }),
                "done" => {
                    let mime = v["mime"].as_str().unwrap_or("audio/webm").to_string();
                    let data = v["data"].as_str().unwrap_or("").to_string();
                    let dur = v["duration"].as_u64().unwrap_or(0) as u32;
                    let started = app.recorder.peek().started;
                    let asset = Asset { id: new_id(), mime: mime.clone(), name: "enregistrement".into(), data_b64: data, width: 0, height: 0 };
                    let count = app.note.peek().as_ref().map(|n| n.recordings.len()).unwrap_or(0);
                    let rec = Recording {
                        id: rid.clone(),
                        asset: asset.id.clone(),
                        started,
                        duration_ms: dur,
                        title: format!("Enregistrement {}", count + 1),
                        transcript: std::mem::take(&mut segments),
                    };
                    app.edit_silent(move |n| {
                        n.add_asset(asset);
                        n.recordings.push(rec);
                    });
                    app.recorder.set(RecorderState::default());
                    app.toast(format!("Enregistrement de {} ajouté", format_duration(dur as u64)));
                    break;
                }
                "error" => {
                    let msg = v["message"].as_str().unwrap_or("erreur inconnue").to_string();
                    app.recorder.set(RecorderState { error: Some(msg.clone()), ..Default::default() });
                    app.toast(format!("Micro indisponible : {msg}"));
                    break;
                }
                _ => {}
            }
        }
    });
}

/// Charge un enregistrement dans le lecteur.
pub fn load_recording(mut app: AppState, rec_id: &str, then_seek: Option<f64>, autoplay: bool) {
    let found = app.note.peek().as_ref().and_then(|n| {
        let r = n.recordings.iter().find(|r| r.id == rec_id)?;
        let a = n.assets.get(&r.asset)?;
        Some((a.data_b64.clone(), a.mime.clone(), r.duration_ms))
    });
    let Some((b64, mime, dur)) = found else { return };
    let gen = app.player.peek().gen + 1;
    let rate = app.player.peek().rate;
    let replay = app.player.peek().replay;
    app.player.set(PlayerState { recording: Some(rec_id.to_string()), t_ms: 0.0, duration_ms: dur as f64, playing: false, rate, replay, gen });
    let rid = rec_id.to_string();
    spawn(async move {
        let mut e = document::eval(platform::PLAYER_JS);
        let _ = e.send((b64, mime, gen));
        platform::sleep_ms(80).await;
        platform::player_cmd(&format!("a.playbackRate = {rate};"));
        if let Some(t) = then_seek {
            platform::player_cmd(&format!("a.currentTime = {};", t / 1000.0));
        }
        if autoplay {
            platform::player_cmd("a.play();");
        }
        while let Ok(v) = e.recv::<Value>().await {
            if app.player.peek().gen != gen {
                break;
            }
            let mut p = app.player.write();
            p.t_ms = v["t"].as_f64().unwrap_or(0.0);
            p.playing = v["playing"].as_bool().unwrap_or(false);
            let d = v["dur"].as_f64().unwrap_or(0.0);
            if d > 0.0 {
                p.duration_ms = d;
            }
            let _ = &rid;
        }
    });
}

/// Saut à un instant d'un enregistrement (depuis un trait touché).
pub fn seek_to(app: AppState, rec_id: &str, t_ms: f64) {
    let t = (t_ms - 1500.0).max(0.0); // un peu avant, pour le contexte
    if app.player.peek().recording.as_deref() == Some(rec_id) {
        platform::player_cmd(&format!("a.currentTime = {}; a.play();", t / 1000.0));
    } else {
        load_recording(app, rec_id, Some(t), true);
    }
}

#[component]
pub fn RecordButton() -> Element {
    let app = use_context::<AppState>();
    let r = app.recorder.read().clone();
    if r.active {
        let lvl = (r.level * 100.0).min(100.0);
        rsx! {
            button { class: "rec-btn on", title: "Arrêter l'enregistrement", onclick: move |_| platform::stop_recording(),
                span { class: "rec-dot" }
                span { "{format_duration(r.elapsed)}" }
                span { class: "vu", span { class: "vu-fill", style: "width:{lvl}%" } }
            }
        }
    } else {
        rsx! {
            button { class: "rec-btn", title: "Enregistrer l'audio (synchronisé avec l'écriture)", onclick: move |_| start_recording(app),
                span { class: "rec-dot" } "Enregistrer"
            }
        }
    }
}

#[component]
pub fn AudioBar() -> Element {
    let mut app = use_context::<AppState>();
    let recs: Vec<(String, String, u32)> =
        app.note.read().as_ref().map(|n| n.recordings.iter().map(|r| (r.id.clone(), r.title.clone(), r.duration_ms)).collect()).unwrap_or_default();
    let p = app.player.read().clone();
    let cur = p.recording.clone().or_else(|| recs.first().map(|r| r.0.clone()));
    let dur = if p.duration_ms > 0.0 { p.duration_ms } else { recs.iter().find(|r| Some(&r.0) == cur.as_ref()).map(|r| r.2 as f64).unwrap_or(0.0) };
    let t_label = format_duration(p.t_ms as u64);
    let d_label = format_duration(dur as u64);
    let has_transcript = app
        .note
        .read()
        .as_ref()
        .map(|n| n.recordings.iter().any(|r| !r.transcript.is_empty()))
        .unwrap_or(false);
    let cur2 = cur.clone();
    let cur3 = cur.clone();
    rsx! {
        footer { class: "audio-bar",
            if recs.is_empty() {
                span { class: "hint", "Enregistrement en cours… écrivez : chaque trait sera relié à ce moment de l'audio." }
            } else {
                select {
                    class: "mini-select",
                    onchange: move |e| load_recording(app, &e.value(), None, false),
                    for (id, title, d) in recs.iter().cloned() {
                        option { value: "{id}", selected: Some(&id) == cur.as_ref(), "{title} ({format_duration(d as u64)})" }
                    }
                }
                button {
                    class: "icon-btn",
                    title: if p.playing { "Pause" } else { "Lecture" },
                    onclick: move |_| {
                        let loaded = app.player.peek().recording.is_some();
                        if !loaded {
                            if let Some(id) = cur2.clone() { load_recording(app, &id, None, true); }
                        } else if app.player.peek().playing {
                            platform::player_cmd("a.pause();");
                        } else {
                            platform::player_cmd("a.play();");
                        }
                    },
                    if p.playing { "⏸" } else { "▶" }
                }
                button { class: "icon-btn small", title: "−15 s", onclick: move |_| platform::player_cmd("a.currentTime = Math.max(0, a.currentTime - 15);"), "↺15" }
                button { class: "icon-btn small", title: "+15 s", onclick: move |_| platform::player_cmd("a.currentTime = a.currentTime + 15;"), "15↻" }
                span { class: "time", "{t_label}" }
                input {
                    class: "seek",
                    r#type: "range",
                    min: "0",
                    max: "{dur.max(1.0)}",
                    value: "{p.t_ms}",
                    oninput: move |e| {
                        if let Ok(v) = e.value().parse::<f64>() {
                            if app.player.peek().recording.is_none() {
                                if let Some(id) = cur3.clone() { load_recording(app, &id, Some(v), false); }
                            } else {
                                platform::player_cmd(&format!("a.currentTime = {};", v / 1000.0));
                            }
                            app.player.write().t_ms = v;
                        }
                    },
                }
                span { class: "time", "{d_label}" }
                select {
                    class: "mini-select",
                    title: "Vitesse",
                    onchange: move |e| {
                        let r: f32 = e.value().parse().unwrap_or(1.0);
                        app.player.write().rate = r;
                        platform::player_cmd(&format!("a.playbackRate = {r};"));
                    },
                    for r in ["0.5", "0.75", "1", "1.25", "1.5", "2"] {
                        option { value: "{r}", selected: format!("{}", p.rate) == r, "{r}×" }
                    }
                }
                label { class: "check", title: "Les notes apparaissent au rythme de l'audio",
                    input { r#type: "checkbox", checked: p.replay, onchange: move |e| app.player.write().replay = e.checked() }
                    "Relecture"
                }
                if has_transcript {
                    button { class: "btn ghost small", onclick: move |_| app.modal.set(Some(Modal::Transcript)), "Transcription" }
                }
            }
        }
    }
}
