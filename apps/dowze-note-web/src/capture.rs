//! Capture du micro **hors du fil principal**, reprise après fermeture de l'onglet.
//!
//! * À l'ouverture de l'éditeur ([`prewarm`]) : contexte audio (suspendu), module de l'AudioWorklet
//!   (`audio-capture.js`) et Web Worker d'encodage (`audio-worker.mjs` + `pkg-audio/`, session
//!   nb-audio : rééchantillonnage, vumètre, Opus pur Rust, pages Ogg) sont préparés : appuyer sur
//!   Enregistrer ne fait plus que `getUserMedia` et brancher le micro.
//! * Le worklet envoie le PCM mono **directement au worker** par un `MessageChannel` ; la page ne
//!   reçoit que l'état (20 fois par seconde) et une copie des pages Ogg de chaque seconde.
//! * Le worker écrit chaque seconde ses pages et la fiche du flux dans IndexedDB
//!   (`dowze-note-audio`) ; au démarrage, les flux restés là (onglet fermé pendant une prise) sont
//!   réparés (`nb_audio::session::recover_stream`) et validés par `AudioController::recover`,
//!   comme sur le bureau.
//!
//! Côté nb-audio, la fabrique [`ShellFactory`] et l'enregistreur [`WorkerRecorder`] remplacent
//! `WebFactory` / `WebRecorder` (qui encodent dans le fil principal).

use std::cell::RefCell;
use std::rc::Rc;

use nb_audio::capture::{ActiveRecorder, CompletedRecording, InputDeviceInfo, RecorderEvent, RecorderFactory, RecorderStatus, SourceSelection, StartRequest};
use nb_audio::meter::InputWarning;
use nb_audio::session::{recover_stream, FinishedRecording, SessionState, StreamMeta};
use nb_audio::{AudioError, Result};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

#[wasm_bindgen(inline_js = r#"
export function make_worker() {
  return new Worker(new URL("audio-worker.mjs", document.baseURI), { type: "module" });
}
export async function load_worklet(ctx) {
  await ctx.audioWorklet.addModule(new URL("audio-capture.js", document.baseURI).href);
}
export async function open_mic(ctx) {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: true } });
  const source = ctx.createMediaStreamSource(stream);
  const node = new AudioWorkletNode(ctx, "dowze-note-capture");
  source.connect(node);
  // Le nœud ne rend que du silence ; relié à la sortie, il est tiré par le graphe.
  node.connect(ctx.destination);
  const ch = new MessageChannel();
  node.port.postMessage({ port: ch.port1 }, [ch.port1]);
  if (ctx.state !== "running") await ctx.resume();
  const label = stream.getAudioTracks()[0]?.label || "";
  return [stream, source, node, ch.port2, label];
}
export function close_mic(stream, source, node) {
  try { node.port.postMessage({ detach: true }); } catch (_) {}
  try { source.disconnect(); node.disconnect(); } catch (_) {}
  for (const t of stream.getTracks()) t.stop();
}
function idb() {
  return new Promise((res, rej) => {
    const r = indexedDB.open("dowze-note-audio", 1);
    r.onupgradeneeded = () => r.result.createObjectStore("streams");
    r.onsuccess = () => res(r.result);
    r.onerror = () => rej(r.error);
  });
}
export async function read_streams() {
  const d = await idb();
  const [keys, vals] = await new Promise((res, rej) => {
    const tx = d.transaction("streams", "readonly");
    const s = tx.objectStore("streams");
    const k = s.getAllKeys(), v = s.getAll();
    tx.oncomplete = () => res([k.result, v.result]);
    tx.onerror = () => rej(tx.error);
  });
  const by = new Map();
  keys.forEach((key, i) => {
    const [id, part] = String(key).split("|");
    if (!by.has(id)) by.set(id, { meta: "", parts: [] });
    if (part === "meta") by.get(id).meta = vals[i];
    else by.get(id).parts.push([part, vals[i]]);
  });
  const out = [];
  for (const [id, e] of by) {
    e.parts.sort((a, b) => (a[0] < b[0] ? -1 : 1));
    const n = e.parts.reduce((a, p) => a + p[1].length, 0);
    const bytes = new Uint8Array(n);
    let o = 0;
    for (const [, b] of e.parts) { bytes.set(b, o); o += b.length; }
    out.push([id, e.meta, bytes]);
  }
  return out;
}
export async function delete_stream(id) {
  const d = await idb();
  await new Promise((res, rej) => {
    const tx = d.transaction("streams", "readwrite");
    tx.objectStore("streams").delete(IDBKeyRange.bound(id + "|", id + "|￿"));
    tx.oncomplete = res;
    tx.onerror = () => rej(tx.error);
  });
}
"#)]
extern "C" {
    fn make_worker() -> web_sys::Worker;
    #[wasm_bindgen(catch)]
    async fn load_worklet(ctx: &web_sys::AudioContext) -> std::result::Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn open_mic(ctx: &web_sys::AudioContext) -> std::result::Result<JsValue, JsValue>;
    fn close_mic(stream: &JsValue, source: &JsValue, node: &JsValue);
    #[wasm_bindgen(catch)]
    async fn read_streams() -> std::result::Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn delete_stream(id: &str) -> std::result::Result<JsValue, JsValue>;
}

/// Micro ouvert, prêt à être confié au worker.
struct Mic {
    stream: JsValue,
    source: JsValue,
    node: JsValue,
    port: JsValue,
    label: String,
}

/// État partagé d'un enregistrement (mis à jour par les messages du worker).
struct Live {
    id: String,
    note: String,
    start_time: i64,
    device: String,
    state: SessionState,
    elapsed_ms: u64,
    level: f32,
    last_push_ms: i64,
    events: Vec<RecorderEvent>,
    /// Copie des pages reçues (secours si l'arrêt n'a pas attendu le worker).
    mirror: Vec<u8>,
    done: Option<(StreamMeta, u64, Vec<u8>)>,
    mic: Option<Mic>,
}

struct Shared {
    ctx: Option<web_sys::AudioContext>,
    worklet: bool,
    warming: bool,
    worker: Option<web_sys::Worker>,
    pending_mic: Option<Mic>,
    live: Option<Rc<RefCell<Live>>>,
    crashed: Vec<(StreamMeta, Vec<u8>)>,
    /// Attente de la fin de l'encodage (arrêt).
    on_done: Option<Box<dyn FnOnce()>>,
}

thread_local! {
    static S: RefCell<Shared> = const { RefCell::new(Shared { ctx: None, worklet: false, warming: false, worker: None, pending_mic: None, live: None, crashed: Vec::new(), on_done: None }) };
}

/// Contexte audio de l'onglet (capture et lecture), créé suspendu.
pub fn context() -> Option<web_sys::AudioContext> {
    S.with(|s| {
        let mut s = s.borrow_mut();
        if s.ctx.is_none() {
            let ctx = web_sys::AudioContext::new().ok()?;
            let _ = ctx.suspend();
            s.ctx = Some(ctx);
        }
        s.ctx.clone()
    })
}

fn worker() -> web_sys::Worker {
    S.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(w) = &s.worker {
            return w.clone();
        }
        let w = make_worker();
        let cb = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(on_message);
        w.set_onmessage(Some(cb.as_ref().unchecked_ref()));
        cb.forget();
        s.worker = Some(w.clone());
        w
    })
}

/// Préparation à l'ouverture de l'éditeur : contexte suspendu, worklet chargé, worker démarré.
pub fn prewarm() {
    let go = S.with(|s| {
        let mut s = s.borrow_mut();
        let go = !s.worklet && !s.warming;
        s.warming |= go;
        go
    });
    if !go {
        return;
    }
    let _ = worker();
    let Some(ctx) = context() else { return };
    wasm_bindgen_futures::spawn_local(async move {
        let t0 = crate::util::perf_now();
        let ok = load_worklet(&ctx).await.is_ok();
        S.with(|s| {
            let mut s = s.borrow_mut();
            s.worklet = ok;
            s.warming = false;
        });
        log::info!("audio préparé en {:.0} ms (worklet : {ok})", crate::util::perf_now() - t0);
    });
}

/// Contexte, worklet et worker prêts (préparation faite).
pub fn warmed() -> bool {
    S.with(|s| {
        let s = s.borrow();
        s.worklet && s.worker.is_some() && s.ctx.is_some()
    })
}

/// Ouvre le micro (invite de permission) et le garde pour le prochain démarrage.
pub async fn open() -> std::result::Result<String, String> {
    prewarm();
    let ctx = context().ok_or(crate::util::t("web-capture-webaudio-indisponible"))?;
    if !S.with(|s| s.borrow().worklet) {
        load_worklet(&ctx).await.map_err(|e| format!("{e:?}"))?;
        S.with(|s| s.borrow_mut().worklet = true);
    }
    let v = open_mic(&ctx).await.map_err(|e| js_sys::Reflect::get(&e, &"message".into()).ok().and_then(|m| m.as_string()).unwrap_or_else(|| format!("{e:?}")))?;
    let a = js_sys::Array::from(&v);
    let label = a.get(4).as_string().unwrap_or_default();
    let mic = Mic { stream: a.get(0), source: a.get(1), node: a.get(2), port: a.get(3), label: label.clone() };
    S.with(|s| {
        if let Some(old) = s.borrow_mut().pending_mic.replace(mic) {
            close_mic(&old.stream, &old.source, &old.node);
        }
    });
    Ok(label)
}

fn post(msg: &js_sys::Object, transfer: Option<&js_sys::Array>) {
    let w = worker();
    let _ = match transfer {
        Some(t) => w.post_message_with_transfer(msg, t),
        None => w.post_message(msg),
    };
}

fn obj(pairs: &[(&str, JsValue)]) -> js_sys::Object {
    let o = js_sys::Object::new();
    for (k, v) in pairs {
        let _ = js_sys::Reflect::set(&o, &JsValue::from_str(k), v);
    }
    o
}

fn warning(name: &str) -> Option<InputWarning> {
    Some(match name {
        "LowVolume" => InputWarning::LowVolume,
        "NoAudio" => InputWarning::NoAudio,
        "AudioRestored" => InputWarning::AudioRestored,
        "InactivityTimeout" => InputWarning::InactivityTimeout,
        _ => return None,
    })
}

fn on_message(e: web_sys::MessageEvent) {
    let d = e.data();
    let t = js_sys::Reflect::get(&d, &"t".into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
    let live = S.with(|s| s.borrow().live.clone());
    match t.as_str() {
        "status" => {
            let Some(l) = live else { return };
            let Some(s) = js_sys::Reflect::get(&d, &"s".into()).ok().and_then(|v| v.as_string()) else { return };
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) else { return };
            let mut l = l.borrow_mut();
            l.state = match v["state"].as_str() {
                Some("paused") => SessionState::Paused,
                Some("stopped") => SessionState::Stopped,
                _ => SessionState::Recording,
            };
            l.elapsed_ms = v["elapsed_ms"].as_u64().unwrap_or(l.elapsed_ms);
            l.level = v["level"].as_f64().unwrap_or(0.0) as f32;
            l.last_push_ms = v["last_push_ms"].as_i64().unwrap_or(l.last_push_ms);
            for w in v["warnings"].as_array().into_iter().flatten() {
                if let Some(w) = w.as_str().and_then(warning) {
                    l.events.push(RecorderEvent::Warning(w));
                }
            }
            if let Some(err) = v["error"].as_str() {
                l.events.push(RecorderEvent::Error(err.to_string()));
            }
        }
        "chunk" => {
            if let (Some(l), Ok(b)) = (live, js_sys::Reflect::get(&d, &"bytes".into())) {
                l.borrow_mut().mirror.extend(js_sys::Uint8Array::new(&b).to_vec());
            }
        }
        "done" => {
            let meta = js_sys::Reflect::get(&d, &"meta".into()).ok().and_then(|v| v.as_string()).and_then(|t| StreamMeta::from_text(&t));
            let dur = js_sys::Reflect::get(&d, &"duration".into()).ok().and_then(|v| v.as_f64()).unwrap_or(0.0) as u64;
            let bytes = js_sys::Reflect::get(&d, &"bytes".into()).map(|b| js_sys::Uint8Array::new(&b).to_vec()).unwrap_or_default();
            if let (Some(l), Some(meta)) = (live, meta) {
                l.borrow_mut().done = Some((meta, dur, bytes));
            }
            if let Some(f) = S.with(|s| s.borrow_mut().on_done.take()) {
                f();
            }
        }
        "fail" => {
            let err = js_sys::Reflect::get(&d, &"err".into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
            log::warn!("audio (worker) : {err}");
            if let Some(l) = live {
                l.borrow_mut().events.push(RecorderEvent::Error(err));
            }
            if let Some(f) = S.with(|s| s.borrow_mut().on_done.take()) {
                f();
            }
        }
        _ => {}
    }
}

/// Arrêt propre : le worker termine l'encodage et rend le fichier complet, puis `then` (qui
/// envoie `AudioCommand::Stop` au service). Sans enregistrement : `then` tout de suite.
pub fn finish_then(then: impl FnOnce() + 'static) {
    let live = S.with(|s| s.borrow().live.clone());
    if live.as_ref().is_none_or(|l| l.borrow().done.is_some()) {
        then();
        return;
    }
    S.with(|s| s.borrow_mut().on_done = Some(Box::new(then)));
    post(&obj(&[("t", "stop".into()), ("now", JsValue::from_f64(nb_app::now_ms() as f64))]), None);
}

/// Enregistreur dont l'encodage tourne dans le worker.
pub struct WorkerRecorder(Rc<RefCell<Live>>);

impl ActiveRecorder for WorkerRecorder {
    fn status(&self) -> RecorderStatus {
        let l = self.0.borrow();
        RecorderStatus {
            state: l.state,
            elapsed_ms: l.elapsed_ms,
            level: l.level,
            start_time: l.start_time,
            last_push_ms: l.last_push_ms,
            device: l.device.clone(),
            sources: SourceSelection::Microphone,
            mic_level: l.level,
            system_level: None,
            mix: None,
        }
    }
    fn pause(&mut self, now_ms: i64) -> Result<()> {
        self.0.borrow_mut().state = SessionState::Paused;
        post(&obj(&[("t", "pause".into()), ("now", JsValue::from_f64(now_ms as f64))]), None);
        Ok(())
    }
    fn resume(&mut self, now_ms: i64) -> Result<()> {
        self.0.borrow_mut().state = SessionState::Recording;
        post(&obj(&[("t", "resume".into()), ("now", JsValue::from_f64(now_ms as f64))]), None);
        Ok(())
    }
    fn poll(&mut self, _now_ms: i64) -> Vec<RecorderEvent> {
        std::mem::take(&mut self.0.borrow_mut().events)
    }
    fn switch_input(&mut self, _device: Option<&str>) -> Result<String> {
        Err(AudioError::Unsupported("changement d'entrée pendant la prise sur le Web"))
    }
    fn stream_id(&self) -> Option<String> {
        Some(self.0.borrow().id.clone())
    }
    fn stop(self: Box<Self>, now_ms: i64) -> Result<CompletedRecording> {
        let mut l = self.0.borrow_mut();
        if let Some(m) = l.mic.take() {
            close_mic(&m.stream, &m.source, &m.node);
        }
        S.with(|s| s.borrow_mut().live = None);
        if let Some((meta, duration_ms, bytes)) = l.done.take() {
            return Ok(CompletedRecording { finished: FinishedRecording { meta, duration_ms, recovered: false }, bytes });
        }
        // Arrêt sans attente du worker (service qui s'arrête de lui-même) : pages déjà reçues.
        post(&obj(&[("t", "abort".into())]), None);
        let meta = StreamMeta { id: l.id.clone(), note_id: l.note.clone(), start_time: l.start_time, mime: nb_audio::ogg::MIME_OGG_OPUS.into(), takes: Vec::new(), total_ms: l.elapsed_ms, last_update: now_ms, closed: false };
        let mut bytes = std::mem::take(&mut l.mirror);
        let finished = recover_stream(&meta, &mut bytes)?;
        Ok(CompletedRecording { finished, bytes })
    }
}

/// Fabrique vue par nb-audio.
#[derive(Default)]
pub struct ShellFactory;

impl RecorderFactory for ShellFactory {
    fn input_devices(&self) -> Result<Vec<InputDeviceInfo>> {
        Ok(vec![InputDeviceInfo { id: "default".into(), name: "Micro par défaut".into(), is_default: true }])
    }

    fn start(&mut self, req: &StartRequest) -> Result<Box<dyn ActiveRecorder>> {
        let mic = S.with(|s| s.borrow_mut().pending_mic.take()).ok_or_else(|| AudioError::CouldNotStart("micro non ouvert".into()))?;
        let rate = context().map(|c| c.sample_rate() as u32).unwrap_or(48_000);
        let msg = obj(&[
            ("t", "start".into()),
            ("id", req.stream_id.as_str().into()),
            ("note", req.note_id.as_str().into()),
            ("start", JsValue::from_f64(req.start_time as f64)),
            ("rate", JsValue::from_f64(rate as f64)),
            ("port", mic.port.clone()),
        ]);
        post(&msg, Some(&js_sys::Array::of1(&mic.port)));
        let live = Rc::new(RefCell::new(Live {
            id: req.stream_id.clone(),
            note: req.note_id.clone(),
            start_time: req.start_time,
            device: mic.label.clone(),
            state: SessionState::Recording,
            elapsed_ms: 0,
            level: 0.0,
            last_push_ms: req.start_time,
            events: Vec::new(),
            mirror: Vec::new(),
            done: None,
            mic: Some(mic),
        }));
        S.with(|s| s.borrow_mut().live = Some(live.clone()));
        Ok(Box::new(WorkerRecorder(live)))
    }

    fn recover(&mut self, _now_ms: i64) -> Result<Vec<CompletedRecording>> {
        let crashed = S.with(|s| std::mem::take(&mut s.borrow_mut().crashed));
        let mut out = Vec::new();
        for (meta, mut bytes) in crashed {
            match recover_stream(&meta, &mut bytes) {
                Ok(finished) => out.push(CompletedRecording { finished, bytes }),
                Err(e) => log::warn!("flux audio {} irrécupérable : {e}", meta.id),
            }
        }
        Ok(out)
    }

    fn release(&mut self, stream_id: &str) -> Result<()> {
        let id = stream_id.to_string();
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = delete_stream(&id).await {
                log::warn!("flux audio {id} : suppression impossible : {e:?}");
            }
        });
        Ok(())
    }
}

/// Flux restés dans IndexedDB (onglet fermé pendant une prise) : à récupérer au démarrage.
/// Renvoie le nombre de flux trouvés.
pub async fn load_crashed() -> usize {
    let Ok(v) = read_streams().await else { return 0 };
    let mut n = 0;
    for e in js_sys::Array::from(&v).iter() {
        let a = js_sys::Array::from(&e);
        let id = a.get(0).as_string().unwrap_or_default();
        let meta = a.get(1).as_string().and_then(|t| StreamMeta::from_text(&t));
        let bytes = js_sys::Uint8Array::new(&a.get(2)).to_vec();
        match meta {
            Some(m) if !bytes.is_empty() => {
                S.with(|s| s.borrow_mut().crashed.push((m, bytes)));
                n += 1;
            }
            // Fiche sans audio (prise de moins d'une seconde) : rien à récupérer.
            _ => {
                let _ = delete_stream(&id).await;
            }
        }
    }
    n
}

/// Prise en cours (transcription en direct) : pages Ogg reçues depuis l'octet `from`, octets
/// totaux, durée enregistrée (ms) et identifiant de la note. `None` sans prise.
pub fn live_pages(from: usize) -> Option<(Vec<u8>, usize, u64, String)> {
    let live = S.with(|s| s.borrow().live.clone())?;
    let l = live.borrow();
    let from = from.min(l.mirror.len());
    Some((l.mirror[from..].to_vec(), l.mirror.len(), l.elapsed_ms, l.note.clone()))
}
