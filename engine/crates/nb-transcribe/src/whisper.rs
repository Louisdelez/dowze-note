//! Moteur natif : whisper.cpp par `whisper-rs`.
//!
//! * Un [`WhisperModel`] (poids chargés, partagé par `Arc`) sert plusieurs
//!   [`WhisperRecognizer`] (un état d'inférence chacun) : la tâche après coup et le direct
//!   peuvent tourner en parallèle sans recharger le modèle.
//! * Horodatage des mots : temps des jetons de whisper.cpp (`token_timestamps`), regroupés en
//!   mots par l'espace de tête (jeton par jeton pour le chinois, le japonais, le thaï…). Les
//!   octets des jetons sont recollés avant décodage UTF-8 (un caractère peut être coupé entre
//!   deux jetons).
//! * Annulation : rappel d'abandon de ggml (vérifié entre deux calculs).

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters, WhisperState};

use crate::error::{Result, TranscribeError};
use crate::lang;
use crate::recognizer::{is_annotation, RecognizeRequest, Recognition, Recognizer};
use crate::transcript::{normalize_words, Segment, Word};

/// Réglages d'inférence.
#[derive(Clone, Debug, PartialEq)]
pub struct WhisperOptions {
    /// Fils de calcul (défaut : cœurs physiques estimés, 8 au plus).
    pub threads: i32,
    /// Recherche en faisceau (`Some(5)` : meilleure qualité, ~2× plus lent) ; `None` = glouton.
    pub beam_size: Option<i32>,
    /// Direct : contexte audio réduit à la longueur de la fenêtre (plus rapide, un peu moins
    /// précis).
    pub live_audio_ctx: bool,
    /// Utiliser le GPU si le moteur a été compilé avec (Metal, CUDA…).
    pub use_gpu: bool,
}

impl Default for WhisperOptions {
    fn default() -> Self {
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        // Les fils SMT n'aident pas ggml : moitié des fils logiques au-delà de 4.
        let threads = if cores > 4 { (cores / 2).clamp(4, 8) } else { cores };
        WhisperOptions { threads: threads as i32, beam_size: None, live_audio_ctx: true, use_gpu: true }
    }
}

/// Poids chargés.
#[derive(Clone)]
pub struct WhisperModel {
    ctx: Arc<WhisperContext>,
    id: String,
}

impl std::fmt::Debug for WhisperModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WhisperModel").field("id", &self.id).finish()
    }
}

static LOG_HOOK: std::sync::Once = std::sync::Once::new();

impl WhisperModel {
    /// Charge un fichier ggml.
    pub fn load(path: &Path, id: &str, opts: &WhisperOptions) -> Result<Self> {
        // Les journaux de whisper.cpp et ggml passent par `log` (désactivé) au lieu de stderr.
        LOG_HOOK.call_once(whisper_rs::install_logging_hooks);
        let mut p = WhisperContextParameters::default();
        p.use_gpu(opts.use_gpu);
        let path = path.to_str().ok_or_else(|| TranscribeError::ModelMissing(path.display().to_string()))?;
        let ctx = WhisperContext::new_with_params(path, p).map_err(|e| TranscribeError::Engine(format!("chargement du modèle : {e}")))?;
        Ok(WhisperModel { ctx: Arc::new(ctx), id: id.to_string() })
    }

    /// Identifiant.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Multilingue.
    pub fn is_multilingual(&self) -> bool {
        self.ctx.is_multilingual()
    }

    /// Nouveau moteur (état d'inférence propre).
    pub fn recognizer(&self, opts: WhisperOptions) -> Result<WhisperRecognizer> {
        let state = self.ctx.create_state().map_err(|e| TranscribeError::Engine(e.to_string()))?;
        Ok(WhisperRecognizer { model: self.clone(), state, opts })
    }
}

/// Moteur whisper.cpp (un état d'inférence).
pub struct WhisperRecognizer {
    model: WhisperModel,
    state: WhisperState,
    opts: WhisperOptions,
}

impl std::fmt::Debug for WhisperRecognizer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WhisperRecognizer").field("model", &self.model.id).field("opts", &self.opts).finish()
    }
}

impl WhisperRecognizer {
    /// Charge un modèle et crée un moteur.
    pub fn load(path: &Path, id: &str, opts: WhisperOptions) -> Result<Self> {
        WhisperModel::load(path, id, &opts)?.recognizer(opts)
    }

    /// Réglages.
    pub fn options_mut(&mut self) -> &mut WhisperOptions {
        &mut self.opts
    }
}

/// Jeton reconnu (texte en octets bruts).
struct Tok {
    bytes: Vec<u8>,
    t0: i64,
    t1: i64,
    p: f32,
}

impl Recognizer for WhisperRecognizer {
    fn model_id(&self) -> &str {
        &self.model.id
    }

    fn recognize(&mut self, req: &RecognizeRequest<'_>, progress: &mut dyn FnMut(f32)) -> Result<Recognition> {
        let strategy = match self.opts.beam_size {
            Some(b) if b > 1 => SamplingStrategy::BeamSearch { beam_size: b, patience: -1.0 },
            _ => SamplingStrategy::Greedy { best_of: 1 },
        };
        let mut params = FullParams::new(strategy);
        params.set_n_threads(self.opts.threads.max(1));
        let language = if self.model.is_multilingual() { req.language.unwrap_or("auto") } else { "en" };
        params.set_language(Some(language));
        params.set_translate(false);
        params.set_token_timestamps(true);
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_suppress_blank(true);
        params.set_suppress_nst(true);
        // Le contexte passe par `prompt` (fin du texte validé), pas par l'état interne : un
        // morceau ne dépend que de sa demande (reprise après plantage reproductible).
        params.set_no_context(true);
        if !req.prompt.trim().is_empty() {
            params.set_initial_prompt(&req.prompt.replace('\0', " "));
        }
        if req.live {
            // Une fenêtre du direct est un seul passage de 30 s au plus.
            params.set_single_segment(false);
            if self.opts.live_audio_ctx {
                // 1500 trames d'encodeur = 30 s ; garder une marge de 64 trames.
                let frames = ((req.pcm.len() as f64 / 16_000.0) / 30.0 * 1500.0) as i32 + 64;
                params.set_audio_ctx(frames.clamp(256, 1500));
            }
        }
        let cancel = req.cancel.clone().unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
        // `set_abort_callback_safe` de whisper-rs 0.16 convertit mal son pointeur (boîte de
        // `dyn FnMut` relue comme la fermeture concrète) : rappel brut sur l'`AtomicBool`, qui
        // vit (`cancel`) jusqu'à la fin de `full`.
        unsafe extern "C" fn abort_cb(user: *mut std::ffi::c_void) -> bool {
            // SAFETY : `user` pointe sur l'`AtomicBool` de `cancel`, vivant pendant `full`.
            unsafe { (*(user as *const AtomicBool)).load(Ordering::Relaxed) }
        }
        // SAFETY : rappel `extern "C"` sans état ; donnée = `AtomicBool` partagé (lecture seule).
        unsafe {
            params.set_abort_callback(Some(abort_cb));
            params.set_abort_callback_user_data(Arc::as_ptr(&cancel) as *mut std::ffi::c_void);
        }
        let shared = Arc::new(Mutex::new(0f32));
        let s2 = shared.clone();
        params.set_progress_callback_safe(move |p: i32| {
            if let Ok(mut g) = s2.lock() {
                *g = p as f32 / 100.0;
            }
        });

        let res = self.state.full(params, req.pcm);
        if cancel.load(Ordering::Relaxed) {
            return Err(TranscribeError::Cancelled);
        }
        res.map_err(|e| TranscribeError::Engine(format!("inférence : {e}")))?;
        progress(shared.lock().map(|g| *g).unwrap_or(1.0).max(1.0));

        let lang_id = self.state.full_lang_id_from_state();
        let language = whisper_rs::get_lang_str(lang_id).unwrap_or(language).to_string();
        let unspaced = lang::is_unspaced(&language);
        let eot = self.model.ctx.token_eot();
        let off = req.offset_ms as i64;
        let audio_end = off + (req.pcm.len() as i64) / 16;
        let mut segments = Vec::new();
        for seg in self.state.as_iter() {
            let text = seg.to_str_lossy().map(|c| c.trim().to_string()).unwrap_or_default();
            if is_annotation(&text) {
                continue;
            }
            let s0 = (off + seg.start_timestamp() * 10).clamp(off, audio_end) as u64;
            let s1 = (off + seg.end_timestamp() * 10).clamp(off, audio_end) as u64;
            let mut toks = Vec::new();
            for k in 0..seg.n_tokens() {
                let Some(tok) = seg.get_token(k) else { continue };
                if tok.token_id() >= eot {
                    continue;
                }
                let d = tok.token_data();
                let bytes = tok.to_bytes().map(<[u8]>::to_vec).unwrap_or_default();
                if bytes.is_empty() {
                    continue;
                }
                toks.push(Tok { bytes, t0: d.t0, t1: d.t1, p: d.p });
            }
            let mut words = group_words(&toks, unspaced, off);
            words.retain(|w| !w.text.is_empty() && !is_annotation(&w.text));
            let s1 = s1.max(s0);
            normalize_words(&mut words, s0, s1);
            segments.push(Segment { start_ms: s0, end_ms: s1, text, words, speaker: None });
        }
        Ok(Recognition { language, segments })
    }

    fn detect_language(&mut self, pcm: &[f32]) -> Result<(String, f32)> {
        if !self.model.is_multilingual() {
            return Ok(("en".into(), 1.0));
        }
        let n = pcm.len().min(30 * 16_000);
        let threads = self.opts.threads.max(1) as usize;
        self.state.pcm_to_mel(&pcm[..n], threads).map_err(|e| TranscribeError::Engine(e.to_string()))?;
        let (id, probs) = self.state.lang_detect(0, threads).map_err(|e| TranscribeError::Engine(e.to_string()))?;
        let code = whisper_rs::get_lang_str(id).unwrap_or("en").to_string();
        Ok((code, probs.get(id as usize).copied().unwrap_or(0.0)))
    }
}

/// Jetons → mots : un jeton qui commence par une espace ouvre un mot ; la ponctuation se colle
/// au mot courant. Sans espaces (chinois…), chaque caractère complet ferme un mot.
fn group_words(toks: &[Tok], unspaced: bool, off: i64) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::new();
    let mut cur: Vec<u8> = Vec::new();
    let (mut t0, mut t1, mut psum, mut pn) = (0i64, 0i64, 0f32, 0u32);
    let flush = |out: &mut Vec<Word>, cur: &mut Vec<u8>, t0: i64, t1: i64, psum: f32, pn: u32| {
        let text = String::from_utf8_lossy(cur).trim().to_string();
        cur.clear();
        if !text.is_empty() {
            let a = (off + t0 * 10).max(0) as u64;
            let b = (off + t1 * 10).max(0) as u64;
            out.push(Word { text, start_ms: a, end_ms: b.max(a), p: if pn > 0 { psum / pn as f32 } else { 0.0 } });
        }
    };
    for t in toks {
        let starts_word = if unspaced { std::str::from_utf8(&cur).is_ok() && !cur.is_empty() } else { t.bytes.first() == Some(&b' ') && !cur.is_empty() };
        if starts_word {
            flush(&mut out, &mut cur, t0, t1, psum, pn);
            psum = 0.0;
            pn = 0;
        }
        if cur.is_empty() {
            t0 = t.t0;
        }
        cur.extend_from_slice(&t.bytes);
        t1 = t.t1.max(t.t0);
        psum += t.p;
        pn += 1;
    }
    flush(&mut out, &mut cur, t0, t1, psum, pn);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tok(s: &str, t0: i64, t1: i64) -> Tok {
        Tok { bytes: s.as_bytes().to_vec(), t0, t1, p: 0.9 }
    }

    #[test]
    fn groups_tokens_into_words() {
        let toks = [tok(" Bon", 0, 20), tok("jour", 20, 40), tok(",", 40, 41), tok(" à", 50, 60), tok(" tous", 60, 90), tok(".", 90, 92)];
        let w = group_words(&toks, false, 1000);
        let t: Vec<_> = w.iter().map(|w| w.text.as_str()).collect();
        assert_eq!(t, ["Bonjour,", "à", "tous."]);
        assert_eq!((w[0].start_ms, w[0].end_ms), (1000, 1410));
        assert_eq!(w[2].start_ms, 1600);
    }

    #[test]
    fn rejoins_split_utf8() {
        let e = "é".as_bytes();
        let toks = [Tok { bytes: vec![b' ', b'c', b'a', b'f', e[0]], t0: 0, t1: 5, p: 1.0 }, Tok { bytes: vec![e[1]], t0: 5, t1: 9, p: 1.0 }];
        assert_eq!(group_words(&toks, false, 0)[0].text, "café");
        let zh = "你好".as_bytes();
        let toks = [Tok { bytes: zh[..4].to_vec(), t0: 0, t1: 5, p: 1.0 }, Tok { bytes: zh[4..].to_vec(), t0: 5, t1: 9, p: 1.0 }];
        // Coupure au milieu d'un caractère : pas de mot invalide, les deux jetons restent liés.
        assert_eq!(group_words(&toks, true, 0).iter().map(|w| w.text.as_str()).collect::<Vec<_>>(), ["你好"]);
        let toks = [tok("你", 0, 5), tok("好", 5, 9)];
        assert_eq!(group_words(&toks, true, 0).iter().map(|w| w.text.as_str()).collect::<Vec<_>>(), ["你", "好"]);
    }
}
