//! Erreurs.

use std::fmt;

/// Erreur de transcription.
#[derive(Debug, Clone, PartialEq)]
pub enum TranscribeError {
    /// Opération annulée par l'utilisateur.
    Cancelled,
    /// Entrée / sortie (cache, journal de reprise).
    Io(String),
    /// Téléchargement impossible (réseau, statut HTTP).
    Network(String),
    /// Fichier téléchargé corrompu.
    HashMismatch {
        /// Empreinte attendue.
        expected: String,
        /// Empreinte obtenue.
        got: String,
    },
    /// Modèle absent du cache ou inconnu.
    ModelMissing(String),
    /// Le moteur a échoué (chargement, inférence).
    Engine(String),
    /// Audio illisible (`audio_unreadable`).
    Audio(String),
    /// Moteur indisponible sur cette cible (wasm sans module whisper).
    Unsupported,
}

impl fmt::Display for TranscribeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TranscribeError::Cancelled => write!(f, "annulé"),
            TranscribeError::Io(e) => write!(f, "entrée/sortie : {e}"),
            TranscribeError::Network(e) => write!(f, "réseau : {e}"),
            TranscribeError::HashMismatch { expected, got } => write!(f, "empreinte invalide (attendu {expected}, obtenu {got})"),
            TranscribeError::ModelMissing(m) => write!(f, "modèle absent : {m}"),
            TranscribeError::Engine(e) => write!(f, "moteur : {e}"),
            TranscribeError::Audio(e) => write!(f, "audio illisible : {e}"),
            TranscribeError::Unsupported => write!(f, "transcription locale indisponible sur cette plateforme"),
        }
    }
}

impl std::error::Error for TranscribeError {}

impl From<std::io::Error> for TranscribeError {
    fn from(e: std::io::Error) -> Self {
        TranscribeError::Io(e.to_string())
    }
}

impl From<nb_audio::AudioError> for TranscribeError {
    fn from(e: nb_audio::AudioError) -> Self {
        TranscribeError::Audio(e.to_string())
    }
}

/// Résultat.
pub type Result<T> = std::result::Result<T, TranscribeError>;
