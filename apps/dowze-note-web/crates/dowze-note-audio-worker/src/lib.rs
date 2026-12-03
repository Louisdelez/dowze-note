//! Encodage de l'enregistrement de Dowze Note Web **hors du fil principal** : le Web Worker
//! (`web/audio-worker.mjs`) reçoit le PCM mono de l'AudioWorklet par un `MessagePort` (le fil
//! principal ne le voit jamais) et le pousse dans une [`RecordingSession`] de nb-audio
//! (rééchantillonnage, vumètre, avertissements, Opus pur Rust, pages Ogg). Les pages sont
//! rangées dans IndexedDB toutes les secondes par le worker (reprise après fermeture de
//! l'onglet) ; à l'arrêt, la fiche finale et le fichier complet repartent vers la page.

use nb_audio::session::{MemoryStream, RecordingSession, SessionState};
use wasm_bindgen::prelude::*;

fn js(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

/// Session d'enregistrement en cours.
#[wasm_bindgen]
pub struct Encoder {
    session: Option<RecordingSession<MemoryStream>>,
    warnings: Vec<String>,
    error: Option<String>,
}

#[wasm_bindgen]
impl Encoder {
    /// Ouvre la session (`in_rate` : fréquence du contexte audio).
    #[wasm_bindgen(constructor)]
    pub fn new(stream_id: &str, note_id: &str, start_time: f64, in_rate: u32) -> Result<Encoder, JsValue> {
        let s = RecordingSession::start(MemoryStream::default(), stream_id, note_id, start_time as i64, in_rate).map_err(js)?;
        Ok(Encoder { session: Some(s), warnings: Vec::new(), error: None })
    }

    /// PCM mono reçu du worklet.
    pub fn push(&mut self, pcm: &[f32], now_ms: f64) {
        let Some(s) = self.session.as_mut() else { return };
        if let Err(e) = s.push(pcm, 1, now_ms as i64) {
            self.error = Some(e.to_string());
        }
        self.warnings.extend(s.take_warnings().into_iter().map(|w| format!("{w:?}")));
    }

    pub fn pause(&mut self, now_ms: f64) -> Result<(), JsValue> {
        self.session.as_mut().ok_or("terminée")?.pause(now_ms as i64).map_err(js)
    }

    pub fn resume(&mut self, now_ms: f64) -> Result<(), JsValue> {
        self.session.as_mut().ok_or("terminée")?.resume(now_ms as i64).map_err(js)
    }

    /// État pour la page (JSON) : état, durée, niveau, début, dernier bloc, avertissements.
    pub fn status(&mut self) -> String {
        let Some(s) = self.session.as_ref() else { return "{\"state\":\"stopped\"}".into() };
        let state = match s.state() {
            SessionState::Recording => "recording",
            SessionState::Paused => "paused",
            SessionState::Stopped => "stopped",
        };
        let w: Vec<String> = std::mem::take(&mut self.warnings).into_iter().map(|w| format!("\"{}\"", w.replace('"', "'"))).collect();
        format!(
            "{{\"state\":\"{state}\",\"elapsed_ms\":{},\"level\":{},\"start_time\":{},\"last_push_ms\":{},\"warnings\":[{}],\"error\":{}}}",
            s.elapsed_ms(),
            s.meter().level(),
            s.meta().start_time,
            s.last_push_ms(),
            w.join(","),
            self.error.take().map(|e| format!("\"{}\"", e.replace('"', "'"))).unwrap_or_else(|| "null".into())
        )
    }

    /// Pages Ogg écrites depuis le dernier appel (concaténées).
    pub fn take_chunks(&mut self) -> Vec<u8> {
        self.session.as_mut().map(|s| s.storage_mut().take_chunks().concat()).unwrap_or_default()
    }

    /// Fiche courante (texte de `StreamMeta`).
    pub fn meta_text(&self) -> String {
        self.session.as_ref().map(|s| s.meta().to_text()).unwrap_or_default()
    }

    /// Arrêt : `[fiche finale (texte), durée (ms), octets du fichier]`.
    pub fn stop(&mut self, now_ms: f64) -> Result<js_sys::Array, JsValue> {
        let s = self.session.take().ok_or("terminée")?;
        let (finished, store) = s.stop(now_ms as i64).map_err(js)?;
        let out = js_sys::Array::new();
        out.push(&JsValue::from_str(&finished.meta.to_text()));
        out.push(&JsValue::from_f64(finished.duration_ms as f64));
        out.push(&js_sys::Uint8Array::from(store.all.as_slice()));
        Ok(out)
    }
}
