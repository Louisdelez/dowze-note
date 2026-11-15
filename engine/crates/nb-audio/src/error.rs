//! Erreurs du crate.

use std::fmt;

/// Erreur audio. Les variantes correspondent aux états d'erreur de l'écran 26 (§6) quand c'est
/// possible, pour que la coquille affiche le bon message.
#[derive(Debug)]
pub enum AudioError {
    /// Permission micro refusée (`errorRecordingNoPermissionsTitle`).
    PermissionDenied,
    /// Aucun micro (`errorRecordingNoMicrophoneTitle`).
    NoInputDevice,
    /// Micro occupé par une autre app (`errorRecordingMicInUse`).
    DeviceBusy,
    /// Périphérique débranché (`errorRecordingMicUnavailable`).
    DeviceLost,
    /// Démarrage impossible (`errorRecordingCouldNotStart`).
    CouldNotStart(String),
    /// Format non géré (`errorRecordingFormatNotSupported`).
    UnsupportedFormat(String),
    /// Une capture est déjà en cours dans l'app (`recordingInProgressInAnotherNote`).
    AlreadyRecording,
    /// Opération refusée tant que l'audio n'est pas écrit (réservation active).
    Busy(&'static str),
    /// Fichier audio corrompu ou tronqué au-delà de toute récupération.
    Corrupt(String),
    /// Codec Opus.
    Codec(String),
    /// Décodage (symphonia).
    Decode(String),
    /// Paramètre invalide (bornes, segments…).
    InvalidArgument(String),
    /// Fonction absente sur cette plateforme (stub documenté).
    Unsupported(&'static str),
    /// Entrée/sortie.
    Io(std::io::Error),
}

impl fmt::Display for AudioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AudioError::PermissionDenied => f.write_str("permission micro refusée"),
            AudioError::NoInputDevice => f.write_str("aucun micro disponible"),
            AudioError::DeviceBusy => f.write_str("micro occupé par une autre application"),
            AudioError::DeviceLost => f.write_str("périphérique audio débranché"),
            AudioError::CouldNotStart(m) => write!(f, "démarrage de l'audio impossible : {m}"),
            AudioError::UnsupportedFormat(m) => write!(f, "format audio non géré : {m}"),
            AudioError::AlreadyRecording => f.write_str("un enregistrement est déjà en cours"),
            AudioError::Busy(why) => write!(f, "opération refusée pendant l'écriture de l'audio : {why}"),
            AudioError::Corrupt(m) => write!(f, "fichier audio corrompu : {m}"),
            AudioError::Codec(m) => write!(f, "codec Opus : {m}"),
            AudioError::Decode(m) => write!(f, "décodage : {m}"),
            AudioError::InvalidArgument(m) => write!(f, "argument invalide : {m}"),
            AudioError::Unsupported(m) => write!(f, "non pris en charge sur cette plateforme : {m}"),
            AudioError::Io(e) => write!(f, "E/S : {e}"),
        }
    }
}

impl std::error::Error for AudioError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AudioError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for AudioError {
    fn from(e: std::io::Error) -> Self {
        AudioError::Io(e)
    }
}

impl From<symphonia::core::errors::Error> for AudioError {
    fn from(e: symphonia::core::errors::Error) -> Self {
        AudioError::Decode(e.to_string())
    }
}

/// Résultat du crate.
pub type Result<T, E = AudioError> = std::result::Result<T, E>;
