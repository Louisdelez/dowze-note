//! Transcription **en direct** par le serveur (`docs/specs/api-serveur.md` §14.2) : WebSocket
//! `/v1/live-transcription` ouvert au début de la prise (option « En direct » de la barre
//! audio). Toutes les 3 s, les nouvelles pages Ogg Opus de la prise (copie reçue du worker
//! d'encodage) partent en trame binaire `[chunk_index u32 LE][start_ms i64 LE][audio]`, chaque
//! morceau précédé des deux pages d'en-tête (OpusHead, OpusTags) pour rester décodable seul.
//! Réponses : `partial` (texte provisoire, en italique), `final` (segment fermé), `stopped`
//! (bandeau « interrompue »), `finished` à l'arrêt : le résultat devient la transcription de
//! l'enregistrement validé (`TranscribeController::insert_transcript`, comme après coup).

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use dioxus::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::ui::Icon;

const PREF: &str = "dowzeNote.live";
const CHUNK_MS: f64 = 3000.0;

#[derive(Default)]
struct Session {
    ws: Option<web_sys::WebSocket>,
    open: bool,
    headers: Vec<u8>,
    offset: usize,
    index: u32,
    last_sent: f64,
    sent_ms: u64,
    finals: BTreeMap<String, (i64, i64, String, Option<String>)>,
    partial: BTreeMap<String, String>,
    stopped: Option<String>,
    finishing: bool,
    note: String,
}

thread_local! {
    static S: RefCell<Option<Session>> = const { RefCell::new(None) };
    static TIMER: Cell<bool> = const { Cell::new(false) };
}

/// Option « En direct » (mémorisée dans le navigateur).
pub fn enabled() -> bool {
    crate::util::window().local_storage().ok().flatten().and_then(|s| s.get_item(PREF).ok().flatten()).as_deref() == Some("1")
}

pub fn toggle() {
    let on = !enabled();
    if let Ok(Some(s)) = crate::util::window().local_storage() {
        let _ = s.set_item(PREF, if on { "1" } else { "0" });
    }
    if on && !crate::billing::allow(nb_app::billing::Gate::LiveTranscription) {
        if let Ok(Some(s)) = crate::util::window().local_storage() {
            let _ = s.set_item(PREF, "0");
        }
    }
    crate::core::refresh();
}

/// Démarrage : horloge (1 s).
pub fn install() {
    if !TIMER.with(|t| t.replace(true)) {
        crate::util::set_interval(500, tick);
    }
}

/// Longueur d'une page Ogg commençant à `at` (`None` si incomplète).
fn page_len(b: &[u8], at: usize) -> Option<usize> {
    if b.len() < at + 27 || &b[at..at + 4] != b"OggS" {
        return None;
    }
    let n = b[at + 26] as usize;
    if b.len() < at + 27 + n {
        return None;
    }
    let body: usize = b[at + 27..at + 27 + n].iter().map(|x| *x as usize).sum();
    Some(27 + n + body)
}

fn send_text(ws: &web_sys::WebSocket, v: serde_json::Value) {
    let _ = ws.send_with_str(&v.to_string());
}

fn on_message(e: web_sys::MessageEvent) {
    let Some(t) = e.data().as_string() else { return };
    let v: serde_json::Value = serde_json::from_str(&t).unwrap_or_default();
    let mut finished = None;
    S.with(|s| {
        let mut s = s.borrow_mut();
        let Some(s) = s.as_mut() else { return };
        match v["type"].as_str().unwrap_or("") {
            "started" => s.open = true,
            "partial" => {
                s.partial.insert(v["segment_id"].as_str().unwrap_or("").to_string(), v["text"].as_str().unwrap_or("").to_string());
            }
            "final" => {
                let id = v["segment_id"].as_str().unwrap_or("").to_string();
                s.partial.remove(&id);
                s.finals.insert(id, (v["start_ms"].as_i64().unwrap_or(0), v["end_ms"].as_i64().unwrap_or(0), v["text"].as_str().unwrap_or("").to_string(), v["speaker"].as_str().map(str::to_owned)));
            }
            "stopped" => s.stopped = Some(v["reason"].as_str().unwrap_or("server_error").to_string()),
            "finished" => finished = Some(v["transcript"].clone()),
            _ => {}
        }
    });
    if let Some(t) = finished {
        close();
        attach(t);
    }
    crate::core::refresh();
}

fn start(note: String) {
    let Some((base, token)) = crate::net::account() else { return };
    let ws_url = base.replacen("https://", "wss://", 1).replacen("http://", "ws://", 1) + "/v1/live-transcription";
    let Ok(ws) = web_sys::WebSocket::new(&ws_url) else { return };
    ws.set_binary_type(web_sys::BinaryType::Arraybuffer);
    let dashed = {
        let h = note.replace('-', "");
        if h.len() == 32 { format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32]) } else { h }
    };
    let language = crate::transcribe::language();
    let rec_id = nb_app::types::id_of(nb_app::types::new_uuid());
    let ws2 = ws.clone();
    let onopen = Closure::<dyn FnMut()>::new(move || send_text(&ws2, serde_json::json!({ "type": "start", "access_token": token, "note_id": dashed, "recording_id": rec_id, "codec": "opus", "language": language })));
    ws.set_onopen(Some(onopen.as_ref().unchecked_ref()));
    onopen.forget();
    let onmsg = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(on_message);
    ws.set_onmessage(Some(onmsg.as_ref().unchecked_ref()));
    onmsg.forget();
    let onclose = Closure::<dyn FnMut()>::new(|| {
        S.with(|s| {
            if let Some(s) = s.borrow_mut().as_mut() {
                if !s.finishing && s.stopped.is_none() {
                    s.stopped = Some("server_error".into());
                }
                s.open = false;
            }
        });
        crate::core::refresh();
    });
    ws.set_onclose(Some(onclose.as_ref().unchecked_ref()));
    onclose.forget();
    S.with(|s| *s.borrow_mut() = Some(Session { ws: Some(ws), note, last_sent: crate::util::perf_now(), ..Default::default() }));
}

fn close() {
    S.with(|s| {
        if let Some(s) = s.borrow_mut().as_mut() {
            if let Some(ws) = s.ws.take() {
                let _ = ws.close();
            }
            s.open = false;
        }
    });
}

/// Envoie les pages nouvelles (morceau autonome : en-têtes + pages).
fn send_chunk(force: bool) {
    S.with(|s| {
        let mut s = s.borrow_mut();
        let Some(s) = s.as_mut() else { return };
        let (Some(ws), true) = (s.ws.clone(), s.open) else { return };
        let now = crate::util::perf_now();
        if !force && now - s.last_sent < CHUNK_MS {
            return;
        }
        let Some((bytes, total, elapsed, _)) = crate::capture::live_pages(s.offset) else { return };
        // Pages complètes seulement ; les deux premières de la prise sont les en-têtes.
        let mut at = 0;
        let mut audio = Vec::new();
        while let Some(n) = page_len(&bytes, at) {
            let page = &bytes[at..at + n];
            let body = &page[(27 + page[26] as usize).min(page.len())..];
            let is_header = body.starts_with(b"OpusHead") || body.starts_with(b"OpusTags");
            if is_header && s.headers.len() < 4096 {
                s.headers.extend_from_slice(page);
            } else {
                audio.extend_from_slice(page);
            }
            at += n;
        }
        if audio.is_empty() {
            return;
        }
        let consumed = at;
        let _ = total;
        let mut frame = Vec::with_capacity(12 + s.headers.len() + audio.len());
        frame.extend_from_slice(&s.index.to_le_bytes());
        frame.extend_from_slice(&(s.sent_ms as i64).to_le_bytes());
        frame.extend_from_slice(&s.headers);
        frame.extend_from_slice(&audio);
        if ws.send_with_u8_array(&frame).is_ok() {
            s.index += 1;
            s.offset += consumed;
            s.sent_ms = elapsed;
            s.last_sent = now;
        }
    });
}

fn tick() {
    let recording = crate::audio::is_recording();
    let active = S.with(|s| s.borrow().is_some());
    if recording && enabled() && !active {
        if let Some((_, _, _, note)) = crate::capture::live_pages(usize::MAX) {
            start(note);
        }
        return;
    }
    if recording && active {
        send_chunk(false);
        return;
    }
    if !recording && active {
        // Fin de la prise : dernier morceau, puis `finish`.
        let finishing = S.with(|s| s.borrow().as_ref().is_some_and(|s| s.finishing));
        if !finishing {
            send_chunk(true);
            S.with(|s| {
                if let Some(s) = s.borrow_mut().as_mut() {
                    s.finishing = true;
                    match (&s.ws, s.open) {
                        (Some(ws), true) => send_text(ws, serde_json::json!({ "type": "finish" })),
                        _ => s.ws = None,
                    }
                }
            });
        }
        // Rien reçu après l'arrêt (connexion perdue) : la section est retirée.
        if S.with(|s| s.borrow().as_ref().is_some_and(|s| s.ws.is_none())) {
            S.with(|s| *s.borrow_mut() = None);
            crate::core::refresh();
        }
    }
}

/// Résultat final → transcription du dernier enregistrement de la note.
fn attach(t: serde_json::Value) {
    let note = S.with(|s| s.borrow_mut().take().map(|s| s.note)).unwrap_or_default();
    let n = t["segments"].as_array().map(|a| a.len()).unwrap_or(0);
    // L'enregistrement est validé un peu après l'arrêt : nouvel essai pendant 5 s.
    fn try_attach(note: String, t: serde_json::Value, n: usize, left: u32) {
        if crate::transcribe::attach_latest(&note, &t) {
            crate::core::toast(crate::util::tn("web-live-enregistree", &[("n", crate::util::Arg::from(n))]));
        } else if left > 0 {
            crate::util::set_timeout(500, move || try_attach(note, t, n, left - 1));
        }
    }
    try_attach(note, t, n, 10);
}

/// Mesures et tests (`dowzeNote.liveState()`).
pub fn expose_hooks() {
    let f = Closure::<dyn Fn() -> String>::new(|| {
        S.with(|s| {
            let s = s.borrow();
            serde_json::json!({
                "enabled": enabled(),
                "active": s.is_some(),
                "open": s.as_ref().is_some_and(|s| s.open),
                "chunks": s.as_ref().map(|s| s.index),
                "finals": s.as_ref().map(|s| s.finals.values().map(|f| f.2.clone()).collect::<Vec<_>>()),
                "partial": s.as_ref().map(|s| s.partial.values().cloned().collect::<Vec<_>>()),
                "stopped": s.as_ref().and_then(|s| s.stopped.clone()),
            })
            .to_string()
        })
    });
    crate::util::expose("liveState", f.as_ref());
    f.forget();
    let t = Closure::<dyn Fn()>::new(toggle);
    crate::util::expose("liveToggle", t.as_ref());
    t.forget();
}

/// Bouton « En direct » de la barre audio pendant la prise.
#[component]
pub fn LiveChip() -> Element {
    let _ = crate::ui::use_rev();
    let on = enabled();
    rsx! {
        button { class: "chip", "aria-pressed": "{on}", title: crate::util::t("web-live-transcription-direct"), onclick: move |_| toggle(),
            Icon { name: "file-text" } span { {crate::util::t("web-live-en-direct")} }
        }
    }
}

/// Texte en direct (au-dessus de la barre audio).
#[component]
pub fn LiveCaption() -> Element {
    // Sans propriétés : rendu à nouveau seulement sur abonnement aux rafraîchissements.
    let _ = crate::ui::use_rev();
    let view = S.with(|s| {
        s.borrow().as_ref().map(|s| {
            let stable: Vec<String> = s.finals.values().map(|f| f.2.clone()).collect();
            let tail: Vec<String> = s.partial.values().cloned().collect();
            (stable, tail, s.stopped.clone(), s.open)
        })
    });
    let Some((stable, tail, stopped, open)) = view else { return rsx! {} };
    let last: Vec<String> = stable.iter().rev().take(3).rev().cloned().collect();
    rsx! {
        div { class: "live-caption", role: "log", "aria-live": "polite", "aria-label": crate::util::t("web-live-transcription-direct"),
            if let Some(r) = stopped {
                p { class: "small danger-text", {crate::util::tf("web-live-interrompue", &[("reason", r)])} }
            } else if !open {
                p { class: "small dim", {crate::util::t("web-live-connexion")} }
            }
            for (i, l) in last.iter().enumerate() { p { key: "{i}", class: "live-final", "{l}" } }
            if !tail.is_empty() { p { class: "live-partial", {tail.join(" ")} } }
        }
    }
}
