//! Capture Web (wasm) : `getUserMedia` → WebAudio → AudioWorklet (mixage mono) → messages de
//! PCM → session Dowze Note (Opus pur Rust, Ogg en morceaux d'1 s gardés en mémoire jusqu'à ce que la
//! coquille les range dans IndexedDB, `audioSegment`).
//!
//! L'ouverture du micro est **asynchrone** (invite de permission) alors que
//! `AudioService::start_recording` est synchrone : la coquille Web ouvre d'abord le micro
//! ([`WebMicCapture::open`]), le confie à la fabrique ([`WebFactory::provide`]), puis démarre.
//!
//! Secours : [`WebMediaRecorder`] (MediaRecorder, `audio/mp4` sur Safari, sinon
//! `audio/webm;codecs=opus`, 64 kbit/s, tranches de 1 s) produit directement des morceaux
//! encodés par le navigateur, comme l'app de référence ; à utiliser si le budget CPU wasm est
//! insuffisant. La lecture de ces fichiers passe par [`crate::decode`] (WebM et MP4 gérés).

use std::cell::RefCell;
use std::rc::Rc;

use js_sys::{Array, Float32Array};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{AudioContext, AudioWorkletNode, Blob, BlobEvent, BlobPropertyBag, MediaRecorder, MediaRecorderOptions, MediaStream, MediaStreamConstraints, MessageEvent, Url};

use super::{ActiveRecorder, CompletedRecording, InputDeviceInfo, PolledRecorder, RecorderEvent, RecorderFactory, RecorderStatus, StartRequest};
use crate::error::{AudioError, Result};
use crate::session::{recover_stream, StreamMeta};

const PROCESSOR_JS: &str = r#"
class DowzeNoteCapture extends AudioWorkletProcessor {
  constructor() { super(); this.buf = new Float32Array(4096); this.n = 0; }
  process(inputs) {
    const ch = inputs[0];
    if (ch && ch.length) {
      const nc = ch.length, len = ch[0].length;
      for (let i = 0; i < len; i++) {
        let s = 0;
        for (let c = 0; c < nc; c++) s += ch[c][i];
        this.buf[this.n++] = s / nc;
        if (this.n === this.buf.length) { this.port.postMessage(this.buf, [this.buf.buffer]); this.buf = new Float32Array(4096); this.n = 0; }
      }
    }
    return true;
  }
}
registerProcessor('dowze-note-capture', DowzeNoteCapture);
"#;

fn js_err(e: JsValue) -> AudioError {
    let name = js_sys::Reflect::get(&e, &"name".into()).ok().and_then(|v| v.as_string()).unwrap_or_default();
    match name.as_str() {
        "NotAllowedError" | "SecurityError" => AudioError::PermissionDenied,
        "NotFoundError" | "OverconstrainedError" => AudioError::NoInputDevice,
        "NotReadableError" | "AbortError" => AudioError::DeviceBusy,
        _ => AudioError::CouldNotStart(format!("{e:?}")),
    }
}

/// Micro ouvert dans le navigateur.
pub struct WebMicCapture {
    ctx: AudioContext,
    stream: MediaStream,
    _node: AudioWorkletNode,
    _onmessage: Closure<dyn FnMut(MessageEvent)>,
    queue: Rc<RefCell<Vec<f32>>>,
    rate: u32,
    label: String,
}

impl std::fmt::Debug for WebMicCapture {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebMicCapture").field("rate", &self.rate).field("label", &self.label).finish()
    }
}

impl WebMicCapture {
    /// Demande le micro (`device_id` = `deviceId` de `enumerateDevices`) et branche le worklet.
    pub async fn open(device_id: Option<&str>) -> Result<Self> {
        let window = web_sys::window().ok_or(AudioError::Unsupported("pas de fenêtre"))?;
        let devices = window.navigator().media_devices().map_err(js_err)?;
        let audio = js_sys::Object::new();
        // Prise de notes : pas d'annulation d'écho (on n'émet rien), gain automatique utile.
        let set = |k: &str, v: JsValue| js_sys::Reflect::set(&audio, &k.into(), &v).map(|_| ());
        set("echoCancellation", false.into()).map_err(js_err)?;
        set("noiseSuppression", false.into()).map_err(js_err)?;
        set("autoGainControl", true.into()).map_err(js_err)?;
        if let Some(id) = device_id {
            let exact = js_sys::Object::new();
            js_sys::Reflect::set(&exact, &"exact".into(), &id.into()).map_err(js_err)?;
            set("deviceId", exact.into()).map_err(js_err)?;
        }
        let constraints = MediaStreamConstraints::new();
        constraints.set_audio(&audio.into());
        let stream: MediaStream = JsFuture::from(devices.get_user_media_with_constraints(&constraints).map_err(js_err)?).await.map_err(js_err)?.unchecked_into();
        let label = stream.get_audio_tracks().get(0).dyn_into::<web_sys::MediaStreamTrack>().map(|t| t.label()).unwrap_or_default();

        let ctx = AudioContext::new().map_err(js_err)?;
        let parts = Array::of1(&JsValue::from_str(PROCESSOR_JS));
        let opts = BlobPropertyBag::new();
        opts.set_type("application/javascript");
        let blob = Blob::new_with_str_sequence_and_options(&parts, &opts).map_err(js_err)?;
        let url = Url::create_object_url_with_blob(&blob).map_err(js_err)?;
        JsFuture::from(ctx.audio_worklet().map_err(js_err)?.add_module(&url).map_err(js_err)?).await.map_err(js_err)?;
        let _ = Url::revoke_object_url(&url);
        let node = AudioWorkletNode::new(&ctx, "dowze-note-capture").map_err(js_err)?;
        let queue = Rc::new(RefCell::new(Vec::new()));
        let q = queue.clone();
        let onmessage = Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
            let data = Float32Array::new(&e.data());
            q.borrow_mut().extend(data.to_vec());
        });
        node.port().map_err(js_err)?.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        let source = ctx.create_media_stream_source(&stream).map_err(js_err)?;
        source.connect_with_audio_node(&node).map_err(js_err)?;
        // Le nœud ne produit que du silence ; le relier à la sortie garantit qu'il est tiré.
        node.connect_with_audio_node(&ctx.destination()).map_err(js_err)?;
        let rate = ctx.sample_rate() as u32;
        Ok(WebMicCapture { ctx, stream, _node: node, _onmessage: onmessage, queue, rate, label })
    }

    /// Fréquence du contexte audio.
    pub fn sample_rate(&self) -> u32 {
        self.rate
    }

    /// Nom du micro.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Vide le PCM mono reçu.
    pub fn drain(&self, out: &mut Vec<f32>) {
        out.append(&mut self.queue.borrow_mut());
    }

    /// Libère le micro (le voyant du navigateur s'éteint).
    pub fn close(&self) {
        let tracks = self.stream.get_tracks();
        for t in tracks.iter() {
            if let Ok(t) = t.dyn_into::<web_sys::MediaStreamTrack>() {
                t.stop();
            }
        }
        let _ = self.ctx.close();
    }
}

/// Enregistreur Web : micro + session en mémoire.
#[derive(Debug)]
pub struct WebRecorder {
    mic: WebMicCapture,
    inner: PolledRecorder,
    buf: Vec<f32>,
}

impl WebRecorder {
    /// Morceaux Ogg écrits depuis le dernier appel (à ranger dans IndexedDB, avec la fiche).
    pub fn take_chunks(&mut self) -> Vec<Vec<u8>> {
        self.inner.take_chunks()
    }
}

impl ActiveRecorder for WebRecorder {
    fn status(&self) -> RecorderStatus {
        self.inner.status()
    }
    fn pause(&mut self, now_ms: i64) -> Result<()> {
        self.inner.pause(now_ms)
    }
    fn resume(&mut self, now_ms: i64) -> Result<()> {
        self.inner.resume(now_ms)
    }
    fn poll(&mut self, now_ms: i64) -> Vec<RecorderEvent> {
        self.buf.clear();
        self.mic.drain(&mut self.buf);
        if !self.buf.is_empty() {
            let rate = self.mic.sample_rate();
            let buf = std::mem::take(&mut self.buf);
            self.inner.push_input(&buf, 1, rate, now_ms);
            self.buf = buf;
        }
        self.inner.poll(now_ms)
    }
    fn switch_input(&mut self, _device: Option<&str>) -> Result<String> {
        // Changer de micro demande un nouveau `getUserMedia` (asynchrone) : la coquille ouvre
        // le nouveau micro puis appelle `WebFactory::provide` et redémarre la capture.
        Err(AudioError::Unsupported("changement d'entrée asynchrone sur le Web"))
    }
    fn subscribe_pcm(&mut self, capacity: usize) -> Result<crate::tap::PcmTapReader> {
        self.inner.subscribe_pcm(capacity)
    }
    fn stream_id(&self) -> Option<String> {
        self.inner.stream_id()
    }
    fn stop(self: Box<Self>, now_ms: i64) -> Result<CompletedRecording> {
        let mut me = *self;
        me.buf.clear();
        me.mic.drain(&mut me.buf);
        if !me.buf.is_empty() {
            let rate = me.mic.sample_rate();
            let buf = std::mem::take(&mut me.buf);
            me.inner.push_input(&buf, 1, rate, now_ms);
        }
        me.mic.close();
        Box::new(me.inner).stop(now_ms)
    }
}

/// Fabrique Web.
#[derive(Debug, Default)]
pub struct WebFactory {
    pending: Option<WebMicCapture>,
    devices: Vec<InputDeviceInfo>,
    crashed: Vec<(StreamMeta, Vec<u8>)>,
}

impl WebFactory {
    /// Confie le micro ouvert pour le prochain démarrage.
    pub fn provide(&mut self, mic: WebMicCapture) {
        self.pending = Some(mic);
    }

    /// Met à jour la liste des micros (`enumerateDevices`, après permission).
    pub async fn refresh_devices(&mut self) -> Result<()> {
        let window = web_sys::window().ok_or(AudioError::Unsupported("pas de fenêtre"))?;
        let devices = window.navigator().media_devices().map_err(js_err)?;
        let list: Array = JsFuture::from(devices.enumerate_devices().map_err(js_err)?).await.map_err(js_err)?.unchecked_into();
        self.devices = list
            .iter()
            .filter_map(|d| d.dyn_into::<web_sys::MediaDeviceInfo>().ok())
            .filter(|d| d.kind() == web_sys::MediaDeviceKind::Audioinput)
            .map(|d| InputDeviceInfo { is_default: d.device_id() == "default", id: d.device_id(), name: d.label() })
            .collect();
        Ok(())
    }

    /// Flux non validés lus dans IndexedDB au démarrage (fiche + morceaux concaténés).
    pub fn add_crashed(&mut self, meta: StreamMeta, bytes: Vec<u8>) {
        self.crashed.push((meta, bytes));
    }
}

impl RecorderFactory for WebFactory {
    fn input_devices(&self) -> Result<Vec<InputDeviceInfo>> {
        Ok(self.devices.clone())
    }

    fn start(&mut self, req: &StartRequest) -> Result<Box<dyn ActiveRecorder>> {
        let mic = self.pending.take().ok_or_else(|| AudioError::CouldNotStart("micro non ouvert (WebMicCapture::open)".into()))?;
        let inner = PolledRecorder::new(req, mic.label(), mic.sample_rate())?;
        Ok(Box::new(WebRecorder { mic, inner, buf: Vec::new() }))
    }

    fn recover(&mut self, now_ms: i64) -> Result<Vec<CompletedRecording>> {
        let mut out = Vec::new();
        for (meta, mut bytes) in self.crashed.drain(..) {
            if !meta.closed && now_ms - meta.last_update <= crate::session::STALE_STREAM_MS {
                continue;
            }
            if let Ok(finished) = recover_stream(&meta, &mut bytes) {
                out.push(CompletedRecording { finished, bytes });
            }
        }
        Ok(out)
    }

    fn release(&mut self, _stream_id: &str) -> Result<()> {
        // Les lignes IndexedDB sont supprimées par la coquille (`removeAudioStream`).
        Ok(())
    }
}

/// Secours : enregistreur MediaRecorder du navigateur (morceaux déjà encodés).
pub struct WebMediaRecorder {
    rec: MediaRecorder,
    mime: String,
    chunks: Rc<RefCell<Vec<Blob>>>,
    _ondata: Closure<dyn FnMut(BlobEvent)>,
}

impl std::fmt::Debug for WebMediaRecorder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebMediaRecorder").field("mime", &self.mime).finish()
    }
}

/// Types essayés, dans l'ordre (persistance §8.1).
pub const MEDIA_RECORDER_TYPES: [&str; 3] = ["audio/mp4", "audio/webm;codecs=opus", "audio/webm"];

impl WebMediaRecorder {
    /// Démarre sur `stream` à 64 kbit/s, tranches de 1 s.
    pub fn start(stream: &MediaStream) -> Result<Self> {
        let mime = MEDIA_RECORDER_TYPES
            .iter()
            .find(|t| MediaRecorder::is_type_supported(t))
            .ok_or_else(|| AudioError::UnsupportedFormat("aucun type MediaRecorder".into()))?
            .to_string();
        let opts = MediaRecorderOptions::new();
        opts.set_mime_type(&mime);
        opts.set_audio_bits_per_second(64_000);
        let rec = MediaRecorder::new_with_media_stream_and_media_recorder_options(stream, &opts).map_err(js_err)?;
        let chunks = Rc::new(RefCell::new(Vec::new()));
        let c = chunks.clone();
        let ondata = Closure::<dyn FnMut(BlobEvent)>::new(move |e: BlobEvent| {
            if let Some(b) = e.data() {
                c.borrow_mut().push(b);
            }
        });
        rec.set_ondataavailable(Some(ondata.as_ref().unchecked_ref()));
        rec.start_with_time_slice(1000).map_err(js_err)?;
        Ok(WebMediaRecorder { rec, mime, chunks, _ondata: ondata })
    }

    /// Type MIME choisi.
    pub fn mime(&self) -> &str {
        &self.mime
    }

    /// Morceaux reçus depuis le dernier appel.
    pub fn take_chunks(&self) -> Vec<Blob> {
        std::mem::take(&mut self.chunks.borrow_mut())
    }

    /// Pause / reprise / arrêt.
    pub fn pause(&self) {
        let _ = self.rec.pause();
    }

    /// Reprise.
    pub fn resume(&self) {
        let _ = self.rec.resume();
    }

    /// Arrêt (le dernier morceau arrive par `ondataavailable`).
    pub fn stop(&self) {
        let _ = self.rec.stop();
    }
}
