//! Transcription après coup d'un enregistrement, par morceaux, avec points de reprise.
//!
//! L'audio est lu par morceaux de `chunk_ms` (2 min par défaut) : jamais tout le fichier en
//! mémoire, une progression régulière, une annulation rapide et un **point de reprise** après
//! chaque morceau. Les segments qui se terminent dans les `guard_ms` dernières secondes d'un
//! morceau sont jetés et retraités au début du morceau suivant (un mot coupé par la fin du
//! morceau n'est jamais validé). La langue est détectée une fois (30 premières secondes) puis
//! imposée à tous les morceaux pour qu'elle ne change pas en cours de route.
//!
//! Le cœur est sans E/S : l'appelant range les points de reprise ([`BatchEvent::Checkpoint`]) où
//! il veut ([`crate::jobs`] : fichiers JSON écrits atomiquement).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::error::{Result, TranscribeError};
use crate::pcm::AudioSource;
use crate::recognizer::{RecognizeRequest, Recognizer};
use crate::transcript::{Completeness, Producer, Segment, Transcript};

/// Réglages.
#[derive(Clone, Debug, PartialEq)]
pub struct BatchOptions {
    /// Longueur d'un morceau (ms).
    pub chunk_ms: u64,
    /// Marge de fin de morceau retraitée au morceau suivant (ms).
    pub guard_ms: u64,
    /// Langue imposée (`None` = détection).
    pub language: Option<String>,
    /// Caractères du texte validé passés en contexte au morceau suivant.
    pub prompt_chars: usize,
}

impl Default for BatchOptions {
    fn default() -> Self {
        BatchOptions { chunk_ms: 120_000, guard_ms: 4_000, language: None, prompt_chars: 200 }
    }
}

/// Point de reprise d'une tâche.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Checkpoint {
    /// Transcription partielle (segments validés).
    pub transcript: Transcript,
    /// Prochaine position à traiter (ms du fichier).
    pub next_ms: u64,
}

/// Événement d'une tâche.
#[derive(Clone, Debug, PartialEq)]
pub enum BatchEvent {
    /// Langue retenue (`true` : détectée).
    Language(String, bool),
    /// Avancement 0..1.
    Progress(f32),
    /// Point de reprise à enregistrer.
    Checkpoint(Checkpoint),
}

/// Transcrit `src` ; reprend `resume` s'il vient du même modèle et du même audio.
#[allow(clippy::too_many_arguments)]
pub fn transcribe(
    rec: &mut dyn Recognizer,
    src: &mut dyn AudioSource,
    audio_sha512: &str,
    opts: &BatchOptions,
    resume: Option<Checkpoint>,
    now_ms: i64,
    cancel: Arc<AtomicBool>,
    observer: &mut dyn FnMut(BatchEvent),
) -> Result<Transcript> {
    let total = src.duration_ms();
    let producer = Producer { engine: rec.engine().to_string(), model: rec.model_id().to_string() };
    let resume = resume.filter(|c| c.transcript.producer == producer && c.transcript.audio_sha512.eq_ignore_ascii_case(audio_sha512) && c.next_ms <= total);
    let (mut t, mut next) = match resume {
        Some(c) => (c.transcript, c.next_ms),
        None => (Transcript::new(audio_sha512, producer, now_ms), 0),
    };
    t.duration_ms = total;
    if t.language.is_empty() {
        match opts.language.as_deref().and_then(crate::lang::parse_setting) {
            Some(l) => {
                t.language = l.to_string();
                t.language_detected = false;
            }
            None => {
                let probe = src.read_16k(0, 30_000.min(total))?;
                let (code, _p) = if probe.is_empty() { ("en".to_string(), 0.0) } else { rec.detect_language(&probe)? };
                t.language = code;
                t.language_detected = true;
            }
        }
    }
    observer(BatchEvent::Language(t.language.clone(), t.language_detected));
    observer(BatchEvent::Progress(fraction(next, total)));

    while next < total {
        if cancel.load(Ordering::Relaxed) {
            return Err(TranscribeError::Cancelled);
        }
        let len = opts.chunk_ms.min(total - next);
        let last = next + len >= total;
        let pcm = src.read_16k(next, len)?;
        let prompt = tail_chars(&t, opts.prompt_chars);
        let req = RecognizeRequest { pcm: &pcm, offset_ms: next, language: Some(&t.language), prompt: &prompt, cancel: Some(cancel.clone()), live: false };
        let base = next;
        let r = rec.recognize(&req, &mut |p| observer(BatchEvent::Progress(fraction(base + (p * len as f32) as u64, total))))?;
        let cut = if last { u64::MAX } else { next + len - opts.guard_ms.min(len / 2) };
        let spaced = !crate::lang::is_unspaced(&t.language);
        // Fin du dernier mot déjà validé : le morceau commence un peu avant (marge de 250 ms),
        // les mots qui la précèdent sont des doublons.
        let prev_end = t.segments.last().map_or(0, |s| s.words.last().map_or(s.end_ms, |w| w.end_ms));
        let mut resume_at = None;
        for mut s in r.segments {
            if s.words.is_empty() {
                if s.end_ms <= prev_end {
                    continue;
                }
            } else if s.words.first().is_some_and(|w| w.start_ms + 100 < prev_end) {
                s.words.retain(|w| w.start_ms + 100 >= prev_end);
                match Segment::from_words(std::mem::take(&mut s.words), spaced) {
                    Some(x) => s = x,
                    None => continue,
                }
            }
            if s.end_ms <= cut {
                t.segments.push(s);
                continue;
            }
            // Segment coupé par la marge : garder ses mots finis avant, retraiter le reste.
            let k = s.words.iter().position(|w| w.end_ms > cut).unwrap_or(0);
            resume_at = Some(s.words.get(k).map_or(s.start_ms, |w| w.start_ms));
            if let Some(part) = Segment::from_words(s.words[..k].to_vec(), spaced) {
                t.segments.push(part);
            }
            break;
        }
        let kept_end = t.segments.last().map_or(0, |s| s.words.last().map_or(s.end_ms, |w| w.end_ms));
        next = if last {
            total
        } else {
            let target = match resume_at {
                Some(d) => d.saturating_sub(250).max(kept_end),
                // Tout est validé avant la marge : reprendre après le dernier mot (un mot à
                // cheval sur la fin du morceau a pu être omis par le moteur).
                None => kept_end,
            };
            if target > next { target } else { cut }
        };
        t.normalize();
        observer(BatchEvent::Checkpoint(Checkpoint { transcript: t.clone(), next_ms: next }));
        observer(BatchEvent::Progress(fraction(next, total)));
    }
    t.normalize();
    t.completeness = Completeness::Complete;
    Ok(t)
}

fn fraction(done: u64, total: u64) -> f32 {
    if total == 0 {
        1.0
    } else {
        (done as f64 / total as f64).min(1.0) as f32
    }
}

/// Fin du texte validé (contexte du morceau suivant), coupée sur une frontière de mot.
pub fn tail_chars(t: &Transcript, n: usize) -> String {
    let mut s = String::new();
    for seg in t.segments.iter().rev() {
        if s.chars().count() >= n {
            break;
        }
        s = format!("{} {s}", seg.text.trim());
    }
    let chars: Vec<char> = s.trim().chars().collect();
    if chars.len() <= n {
        return chars.into_iter().collect();
    }
    let start = chars.len() - n;
    let start = (start..chars.len()).find(|&i| chars[i].is_whitespace()).map_or(start, |i| i + 1);
    chars[start..].iter().collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::pcm::{samples_to_ms, MemoryAudio};
    use crate::recognizer::Recognition;
    use crate::transcript::Word;

    /// Moteur factice : « entend » un script de mots horodatés (ms absolues) et rend ceux qui
    /// tombent entièrement dans la fenêtre demandée ; le dernier mot coupé par la fin de la
    /// fenêtre est rendu tronqué (comme un vrai moteur qui entend un demi-mot).
    pub struct ScriptRecognizer {
        pub script: Vec<Word>,
        pub calls: Vec<(u64, u64)>,
    }

    impl ScriptRecognizer {
        pub fn new(text: &str, word_ms: u64, gap_ms: u64) -> Self {
            let mut t = 500;
            let script = text
                .split_whitespace()
                .map(|w| {
                    let word = Word { text: w.to_string(), start_ms: t, end_ms: t + word_ms, p: 1.0 };
                    t += word_ms + gap_ms;
                    word
                })
                .collect();
            ScriptRecognizer { script, calls: Vec::new() }
        }
    }

    impl Recognizer for ScriptRecognizer {
        fn model_id(&self) -> &str {
            "script"
        }
        fn engine(&self) -> &str {
            "test"
        }
        fn recognize(&mut self, req: &RecognizeRequest<'_>, progress: &mut dyn FnMut(f32)) -> Result<Recognition> {
            let end = req.offset_ms + samples_to_ms(req.pcm.len());
            self.calls.push((req.offset_ms, end));
            let mut words: Vec<Word> = Vec::new();
            for w in &self.script {
                if w.start_ms >= req.offset_ms && w.end_ms <= end {
                    words.push(w.clone());
                } else if w.start_ms >= req.offset_ms && w.start_ms < end {
                    let mut cut = w.clone();
                    cut.text.truncate(cut.text.len().div_ceil(2));
                    cut.end_ms = end;
                    words.push(cut);
                }
            }
            // Segments : phrases terminées par un point.
            let mut segments = Vec::new();
            let mut cur = Vec::new();
            for w in words {
                let stop = w.text.ends_with('.');
                cur.push(w);
                if stop {
                    segments.extend(Segment::from_words(std::mem::take(&mut cur), true));
                }
            }
            segments.extend(Segment::from_words(cur, true));
            progress(1.0);
            Ok(Recognition { language: "fr".into(), segments })
        }
        fn detect_language(&mut self, _pcm: &[f32]) -> Result<(String, f32)> {
            Ok(("fr".into(), 0.9))
        }
    }

    pub fn script_text(n: usize) -> String {
        (0..n).map(|i| if i % 7 == 6 { format!("mot{i}.") } else { format!("mot{i}") }).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn chunks_never_cut_words_and_cover_everything() {
        let text = script_text(400);
        let mut rec = ScriptRecognizer::new(&text, 300, 150);
        let dur = rec.script.last().unwrap().end_ms + 1000;
        let mut src = MemoryAudio { pcm: vec![0.0; (dur * 16) as usize] };
        let opts = BatchOptions { chunk_ms: 20_000, guard_ms: 2_000, ..Default::default() };
        let mut checkpoints = 0;
        let t = transcribe(&mut rec, &mut src, "ab", &opts, None, 0, Arc::new(AtomicBool::new(false)), &mut |e| {
            if matches!(e, BatchEvent::Checkpoint(_)) {
                checkpoints += 1;
            }
        })
        .unwrap();
        t.check().unwrap();
        let got: Vec<String> = t.segments.iter().flat_map(|s| s.words.iter().map(|w| w.text.clone())).collect();
        let want: Vec<String> = text.split_whitespace().map(String::from).collect();
        assert_eq!(got, want);
        assert!(checkpoints >= 9);
        assert_eq!(t.completeness, Completeness::Complete);
    }

    #[test]
    fn resume_from_checkpoint_skips_done_audio() {
        let text = script_text(200);
        let mut rec = ScriptRecognizer::new(&text, 300, 150);
        let dur = rec.script.last().unwrap().end_ms + 1000;
        let mut src = MemoryAudio { pcm: vec![0.0; (dur * 16) as usize] };
        let opts = BatchOptions { chunk_ms: 20_000, guard_ms: 2_000, ..Default::default() };
        let cancel = Arc::new(AtomicBool::new(false));
        let mut saved = None;
        let c2 = cancel.clone();
        let r = transcribe(&mut rec, &mut src, "ab", &opts, None, 0, cancel.clone(), &mut |e| {
            if let BatchEvent::Checkpoint(c) = e {
                if saved.is_none() {
                    saved = Some(c);
                    c2.store(true, Ordering::Relaxed);
                }
            }
        });
        assert_eq!(r, Err(TranscribeError::Cancelled));
        let cp = saved.unwrap();
        assert!(cp.next_ms > 10_000);
        rec.calls.clear();
        let t = transcribe(&mut rec, &mut src, "ab", &opts, Some(cp.clone()), 0, Arc::new(AtomicBool::new(false)), &mut |_| {}).unwrap();
        assert_eq!(rec.calls[0].0, cp.next_ms, "la reprise ne recommence pas au début");
        let got: Vec<String> = t.segments.iter().flat_map(|s| s.words.iter().map(|w| w.text.clone())).collect();
        assert_eq!(got.join(" "), text);
    }
}
