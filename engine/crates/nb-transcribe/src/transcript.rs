//! Transcription d'un enregistrement : segments horodatés et mots.
//!
//! Les temps sont en **ms depuis le début du fichier audio** (et non sur la frise ni sur
//! l'horloge de la note) : une transcription est rattachée à l'asset audio (empreinte SHA-512),
//! comme les tâches `asr` de l'app de référence (`etats-ui.md` §4.4). Rogner ou scinder un
//! enregistrement ne la change donc pas ; la vue filtre les segments par la `Segmentation`.

use serde::{Deserialize, Serialize};

/// Version du format JSON d'une transcription.
pub const TRANSCRIPT_FORMAT: u32 = 1;

/// Mot horodaté.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Word {
    /// Texte (sans espace de tête).
    pub text: String,
    /// Début (ms dans le fichier).
    pub start_ms: u64,
    /// Fin (ms dans le fichier).
    pub end_ms: u64,
    /// Probabilité moyenne des jetons (0..1).
    #[serde(default)]
    pub p: f32,
}

/// Segment (phrase ou tour de parole).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    /// Début (ms dans le fichier).
    pub start_ms: u64,
    /// Fin (ms dans le fichier).
    pub end_ms: u64,
    /// Texte.
    pub text: String,
    /// Mots (peut être vide pour un moteur qui ne les donne pas, p. ex. le serveur).
    #[serde(default)]
    pub words: Vec<Word>,
    /// Intervenant (non fourni par whisper ; prévu pour le serveur, écran 27 §6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<u32>,
}

impl Segment {
    /// Construit un segment à partir de mots (texte = mots joints, bornes = premier / dernier).
    pub fn from_words(words: Vec<Word>, spaced: bool) -> Option<Segment> {
        let first = words.first()?;
        let last = words.last()?;
        let sep = if spaced { " " } else { "" };
        let text = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(sep);
        Some(Segment { start_ms: first.start_ms, end_ms: last.end_ms.max(first.start_ms), text, words, speaker: None })
    }
}

/// Moteur qui a produit la transcription.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Producer {
    /// `whisper.cpp`, `server`…
    pub engine: String,
    /// Modèle (`base`, `large-v3-turbo-q5_0`…).
    pub model: String,
}

/// État d'une transcription persistée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Completeness {
    /// Toute la durée a été traitée.
    Complete,
    /// Transcription en direct interrompue, ou tâche pas finie (reprise possible).
    Partial,
}

/// Transcription d'un enregistrement.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transcript {
    /// Version du format.
    pub format: u32,
    /// Empreinte SHA-512 (hexadécimal minuscule) de l'asset audio.
    pub audio_sha512: String,
    /// Langue (code whisper : `fr`, `en`… ; voir [`crate::lang`]).
    pub language: String,
    /// Langue détectée automatiquement (sinon : choisie).
    pub language_detected: bool,
    /// Durée traitée (ms du fichier).
    pub duration_ms: u64,
    /// Segments, triés, sans chevauchement.
    pub segments: Vec<Segment>,
    /// Moteur.
    pub producer: Producer,
    /// Date de création (ms Unix, fournie par l'hôte).
    pub created_at: i64,
    /// Complète ou partielle.
    pub completeness: Completeness,
}

impl Transcript {
    /// Transcription vide.
    pub fn new(audio_sha512: &str, producer: Producer, created_at: i64) -> Self {
        Transcript {
            format: TRANSCRIPT_FORMAT,
            audio_sha512: audio_sha512.to_ascii_lowercase(),
            language: String::new(),
            language_detected: false,
            duration_ms: 0,
            segments: Vec::new(),
            producer,
            created_at,
            completeness: Completeness::Partial,
        }
    }

    /// Texte complet (« Copier la transcription complète ») : un segment par ligne.
    pub fn full_text(&self) -> String {
        self.segments.iter().map(|s| s.text.trim()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n")
    }

    /// Aucune parole détectée (état `noSpeechDetected`).
    pub fn is_empty(&self) -> bool {
        self.segments.iter().all(|s| s.text.trim().is_empty())
    }

    /// Segment qui contient `file_ms` (ou le dernier commencé avant, s'il n'est pas fini depuis
    /// plus de 1,5 s : la parole s'arrête souvent avant la fin estimée du segment suivant).
    pub fn segment_at(&self, file_ms: u64) -> Option<usize> {
        let i = self.segments.partition_point(|s| s.start_ms <= file_ms);
        if i == 0 {
            return None;
        }
        let s = &self.segments[i - 1];
        (file_ms <= s.end_ms + 1_500).then_some(i - 1)
    }

    /// Mot en cours à `file_ms` (segment, mot).
    pub fn word_at(&self, file_ms: u64) -> Option<(usize, usize)> {
        let si = self.segment_at(file_ms)?;
        let words = &self.segments[si].words;
        let wi = words.partition_point(|w| w.start_ms <= file_ms);
        (wi > 0).then(|| (si, wi - 1))
    }

    /// Vérifie les invariants : segments triés et disjoints, mots dans leur segment et
    /// croissants. Renvoie la première violation.
    pub fn check(&self) -> Result<(), String> {
        let mut prev_end = 0u64;
        for (i, s) in self.segments.iter().enumerate() {
            if s.start_ms > s.end_ms {
                return Err(format!("segment {i} : début {} > fin {}", s.start_ms, s.end_ms));
            }
            if s.start_ms < prev_end {
                return Err(format!("segment {i} : début {} avant la fin du précédent {prev_end}", s.start_ms));
            }
            let mut wprev = s.start_ms;
            for (j, w) in s.words.iter().enumerate() {
                if w.start_ms < wprev || w.end_ms < w.start_ms || w.end_ms > s.end_ms {
                    return Err(format!("segment {i}, mot {j} « {} » : {}–{} hors ordre (seg {}–{})", w.text, w.start_ms, w.end_ms, s.start_ms, s.end_ms));
                }
                wprev = w.start_ms;
            }
            prev_end = s.end_ms;
        }
        Ok(())
    }

    /// Rend les temps monotones (segments triés, disjoints ; mots bornés au segment). À appeler
    /// après l'assemblage de résultats de fenêtres différentes.
    pub fn normalize(&mut self) {
        self.segments.retain(|s| !s.text.trim().is_empty());
        self.segments.sort_by_key(|s| s.start_ms);
        let mut prev_end = 0u64;
        for s in &mut self.segments {
            s.start_ms = s.start_ms.max(prev_end);
            s.end_ms = s.end_ms.max(s.start_ms);
            normalize_words(&mut s.words, s.start_ms, s.end_ms);
            prev_end = s.end_ms;
        }
    }

    /// JSON (persistance, `.ntb`).
    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    /// Lit le JSON ; refuse un format plus récent.
    pub fn from_json(bytes: &[u8]) -> Result<Transcript, String> {
        let t: Transcript = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if t.format > TRANSCRIPT_FORMAT {
            return Err(format!("format de transcription {} trop récent", t.format));
        }
        Ok(t)
    }
}

/// Mots croissants, bornés à `[lo, hi]`.
pub fn normalize_words(words: &mut [Word], lo: u64, hi: u64) {
    let mut prev = lo;
    for w in words.iter_mut() {
        w.start_ms = w.start_ms.clamp(prev, hi);
        w.end_ms = w.end_ms.clamp(w.start_ms, hi);
        prev = w.start_ms;
    }
}

/// `mm:ss` (ou `h:mm:ss`) pour les horodatages de la vue.
pub fn format_timestamp(ms: u64) -> String {
    let s = ms / 1000;
    let (h, m, s) = (s / 3600, (s / 60) % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(t: &str, a: u64, b: u64) -> Word {
        Word { text: t.into(), start_ms: a, end_ms: b, p: 1.0 }
    }

    #[test]
    fn json_roundtrip_and_lookup() {
        let mut t = Transcript::new("AB", Producer { engine: "test".into(), model: "x".into() }, 5);
        t.segments.push(Segment::from_words(vec![w("Bonjour", 0, 400), w("à", 450, 500), w("tous.", 520, 900)], true).unwrap());
        t.segments.push(Segment::from_words(vec![w("Suite", 3000, 3400)], true).unwrap());
        t.check().unwrap();
        assert_eq!(t.audio_sha512, "ab");
        assert_eq!(t.segments[0].text, "Bonjour à tous.");
        let back = Transcript::from_json(&t.to_json()).unwrap();
        assert_eq!(back, t);
        assert_eq!(t.segment_at(100), Some(0));
        assert_eq!(t.segment_at(2000), Some(0));
        assert_eq!(t.segment_at(2600), None);
        assert_eq!(t.segment_at(3100), Some(1));
        assert_eq!(t.word_at(460), Some((0, 1)));
        assert_eq!(t.full_text(), "Bonjour à tous.\nSuite");
        assert_eq!(format_timestamp(61_000), "01:01");
        assert_eq!(format_timestamp(3_661_000), "1:01:01");
    }

    #[test]
    fn normalize_makes_monotonic() {
        let mut t = Transcript::new("ab", Producer { engine: "t".into(), model: "m".into() }, 0);
        t.segments.push(Segment { start_ms: 1000, end_ms: 2000, text: "b".into(), words: vec![w("b", 900, 2500)], speaker: None });
        t.segments.push(Segment { start_ms: 0, end_ms: 1200, text: "a".into(), words: vec![w("a", 50, 40)], speaker: None });
        assert!(t.check().is_err());
        t.normalize();
        t.check().unwrap();
        assert_eq!(t.segments[0].text, "a");
        assert_eq!(t.segments[1].start_ms, 1200);
    }
}
