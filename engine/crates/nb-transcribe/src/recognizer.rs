//! Interface d'un moteur de reconnaissance : whisper.cpp en natif ([`crate::whisper`]), un
//! moteur factice pour les tests, ou demain un module Web / le serveur.
//!
//! La logique de découpage (après coup, [`crate::batch`]) et de stabilisation (direct,
//! [`crate::live`]) ne dépend que de ce trait : elle est testée sans modèle.

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use crate::error::Result;
use crate::transcript::Segment;

/// Demande de reconnaissance d'un morceau d'audio.
#[derive(Clone, Debug)]
pub struct RecognizeRequest<'a> {
    /// PCM mono 16 kHz.
    pub pcm: &'a [f32],
    /// Position de `pcm[0]` dans le fichier (ms) : ajoutée à tous les temps rendus.
    pub offset_ms: u64,
    /// Langue imposée ; `None` = détection.
    pub language: Option<&'a str>,
    /// Contexte (fin du texte déjà validé) pour la continuité entre morceaux.
    pub prompt: &'a str,
    /// Annulation (vérifiée par le moteur pendant l'inférence).
    pub cancel: Option<Arc<AtomicBool>>,
    /// Fenêtre courte du direct (le moteur peut réduire son contexte audio pour aller plus vite).
    pub live: bool,
}

/// Résultat.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recognition {
    /// Langue utilisée ou détectée.
    pub language: String,
    /// Segments (temps absolus dans le fichier), avec leurs mots.
    pub segments: Vec<Segment>,
}

/// Moteur de reconnaissance.
pub trait Recognizer: Send {
    /// Identifiant du modèle (`base`…), enregistré dans la transcription.
    fn model_id(&self) -> &str;
    /// Nom du moteur (`whisper.cpp`…).
    fn engine(&self) -> &str {
        "whisper.cpp"
    }
    /// Reconnaît un morceau ; `progress` reçoit 0..1.
    fn recognize(&mut self, req: &RecognizeRequest<'_>, progress: &mut dyn FnMut(f32)) -> Result<Recognition>;
    /// Détecte la langue sur (au plus) les 30 premières secondes ; renvoie (code, probabilité).
    fn detect_language(&mut self, pcm: &[f32]) -> Result<(String, f32)>;
}

/// Annotation non verbale (`[BLANK_AUDIO]`, `(musique)`, `♪…♪`, `*rires*`) : à ignorer.
pub fn is_annotation(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() {
        return true;
    }
    let pairs = [('[', ']'), ('(', ')'), ('*', '*'), ('♪', '♪')];
    pairs.iter().any(|&(a, b)| t.starts_with(a) && t.ends_with(b)) || t.chars().all(|c| c == '♪' || c.is_whitespace())
}

/// Forme comparable d'un mot (direct : accord entre deux passes) : minuscules, sans ponctuation.
pub fn norm_word(w: &str) -> String {
    w.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}
