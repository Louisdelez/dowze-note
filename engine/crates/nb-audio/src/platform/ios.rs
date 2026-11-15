//! Session audio iOS / iPadOS (AVAudioSession).
//!
//! * Enregistrement : catégorie `PlayAndRecord`, mode `Default`, options `DefaultToSpeaker`
//!   (lecture sur le haut-parleur, pas l'écouteur) + `AllowBluetoothHFP` (micro des AirPods) ;
//!   l'app doit déclarer `UIBackgroundModes = audio` et `NSMicrophoneUsageDescription`.
//! * Lecture seule : catégorie `Playback`, mode `SpokenAudio` (le système met la voix en pause
//!   plutôt que de la baisser pendant un guidage GPS).
//!
//! Interruptions : la coquille observe `AVAudioSessionInterruptionNotification` et
//! `AVAudioSessionRouteChangeNotification` (centre de notifications) et les traduit en
//! [`super::Interruption`] pour `AudioService::handle_interruption`.

use objc2_avf_audio::{
    AVAudioSession, AVAudioSessionCategoryOptions, AVAudioSessionCategoryPlayAndRecord, AVAudioSessionCategoryPlayback, AVAudioSessionModeDefault,
    AVAudioSessionModeSpokenAudio,
};

use crate::error::{AudioError, Result};

/// Usage de la session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionUse {
    /// Enregistrement (et lecture simultanée).
    Record,
    /// Lecture seule.
    Playback,
}

/// Configure et active la session audio partagée.
pub fn activate(usage: SessionUse) -> Result<()> {
    // SAFETY: appels Objective-C sur l'instance partagée ; les constantes sont des chaînes
    // statiques du framework.
    unsafe {
        let session = AVAudioSession::sharedInstance();
        let (category, mode, options) = match usage {
            SessionUse::Record => (
                AVAudioSessionCategoryPlayAndRecord,
                AVAudioSessionModeDefault,
                AVAudioSessionCategoryOptions::DefaultToSpeaker | AVAudioSessionCategoryOptions::AllowBluetoothHFP,
            ),
            SessionUse::Playback => (AVAudioSessionCategoryPlayback, AVAudioSessionModeSpokenAudio, AVAudioSessionCategoryOptions::empty()),
        };
        let (Some(category), Some(mode)) = (category, mode) else {
            return Err(AudioError::Unsupported("constantes AVAudioSession absentes"));
        };
        session.setCategory_mode_options_error(category, mode, options).map_err(|e| AudioError::CouldNotStart(e.to_string()))?;
        session.setActive_error(true).map_err(|e| AudioError::CouldNotStart(e.to_string()))?;
    }
    Ok(())
}

/// Désactive la session (fin d'enregistrement et de lecture).
pub fn deactivate() {
    // SAFETY: idem.
    unsafe {
        let _ = AVAudioSession::sharedInstance().setActive_error(false);
    }
}
