//! Capture du son de l'ordinateur (réunions en visio sans robot, Desktop, phase 5).
//!
//! | Plateforme | Moteur | Permission |
//! |---|---|---|
//! | macOS 14.2+ | **prise de processus Core Audio** (`AudioHardwareCreateProcessTap` + appareil agrégé privé), tout le son sauf celui de Dowze Note | « Enregistrement audio du système » (`NSAudioCaptureUsageDescription`) ; aucune API publique pour la consulter : état `Unverified`, vérifié au premier démarrage |
//! | macOS 13+ (secours) | **ScreenCaptureKit** audio seul (`SCStream`, `capturesAudio`, `excludesCurrentProcessAudio`, vidéo réduite à 2×2 px à 1 i/s) | « Enregistrement de l'écran » : `CGPreflightScreenCaptureAccess` / `CGRequestScreenCaptureAccess` |
//! | Windows 10+ | **WASAPI en boucle** (`AUDCLNT_STREAMFLAGS_LOOPBACK`) sur la sortie par défaut | aucune |
//! | Linux | **source « monitor »** du puits par défaut via le protocole PulseAudio (natif ou `pipewire-pulse`), par cpal | aucune |
//! | iOS, Android, Web | indisponible : micro seul | — |
//!
//! Les données arrivent sur un fil du système ([`DataCallback`], `f32` entrelacé) ; la coquille de
//! capture les range dans un tampon sans verrou puis les mixe avec le micro
//! ([`super::mix::MeetingMixer`]).

#[cfg(all(target_os = "linux", feature = "native-io"))]
mod linux;
#[cfg(target_os = "macos")]
mod macos_sck;
#[cfg(target_os = "macos")]
mod macos_tap;
#[cfg(target_os = "windows")]
mod wasapi;

use crate::error::{AudioError, Result};

/// Rappel de données : PCM entrelacé `f32`, canaux, fréquence. Appelé sur un fil du système :
/// ne doit ni bloquer ni allouer.
pub type DataCallback = Box<dyn FnMut(&[f32], u16, u32) + Send>;

/// État de la permission de capture du son système.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemAudioPermission {
    /// Accordée.
    Granted,
    /// Refusée : l'utilisateur doit l'accorder dans les réglages du système.
    Denied,
    /// Jamais demandée : le premier démarrage affichera la demande du système.
    NotDetermined,
    /// Le système ne permet pas de la consulter (prise Core Audio) : vérifiée par l'audio reçu.
    Unverified,
    /// Pas de son système sur cette plateforme.
    Unsupported,
}

/// Réglage système à ouvrir quand la permission manque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionPane {
    /// macOS : Confidentialité et sécurité → Enregistrement de l'écran et audio du système.
    ScreenAndSystemAudioRecording,
    /// Aucun.
    None,
}

impl PermissionPane {
    /// URL à ouvrir (macOS).
    pub fn url(self) -> Option<&'static str> {
        match self {
            PermissionPane::ScreenAndSystemAudioRecording => Some("x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"),
            PermissionPane::None => None,
        }
    }
}

/// État présenté à l'interface (réglage « Audio système », écran d'accueil Desktop).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemAudioStatus {
    /// Moteur (`core-audio-tap`, `screencapturekit`, `wasapi-loopback`, `pulse-monitor`, `none`).
    pub backend: &'static str,
    /// Permission.
    pub permission: SystemAudioPermission,
    /// Réglage à ouvrir si la permission manque.
    pub pane: PermissionPane,
    /// Précision (erreur du dernier démarrage, version du système…).
    pub detail: Option<String>,
}

impl SystemAudioStatus {
    /// Plateforme sans son système.
    pub fn unsupported() -> Self {
        SystemAudioStatus { backend: "none", permission: SystemAudioPermission::Unsupported, pane: PermissionPane::None, detail: None }
    }
}

/// Flux de capture du son système en cours.
pub trait SystemAudioStream {
    /// Format délivré (fréquence, canaux).
    fn format(&self) -> (u32, u16);
    /// Arrête la capture.
    fn stop(&mut self);
}

/// Capture du son de l'ordinateur.
pub trait SystemAudioCapture {
    /// État (moteur, permission).
    fn status(&self) -> SystemAudioStatus;
    /// Demande la permission (affiche la demande du système si elle n'a jamais été posée).
    fn request_permission(&mut self) -> SystemAudioStatus {
        self.status()
    }
    /// Démarre ; `on_data` est appelé sur un fil du système.
    fn start(&mut self, on_data: DataCallback) -> Result<Box<dyn SystemAudioStream>>;
}

/// Capture de la plateforme courante (voir le tableau du module).
pub fn platform_system_audio() -> Box<dyn SystemAudioCapture> {
    #[cfg(target_os = "macos")]
    {
        Box::new(MacSystemAudio::default())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(wasapi::WasapiLoopback)
    }
    #[cfg(all(target_os = "linux", feature = "native-io"))]
    {
        Box::new(linux::PulseMonitor)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", all(target_os = "linux", feature = "native-io"))))]
    {
        Box::new(NoSystemAudio)
    }
}

/// macOS : permission « Enregistrement de l'écran » (secours ScreenCaptureKit), sans invite.
#[cfg(target_os = "macos")]
pub fn macos_screen_recording_permission() -> SystemAudioPermission {
    macos_sck::permission()
}

/// Pas de son système (iOS, Android, Web, tests).
#[derive(Debug, Default, Clone, Copy)]
pub struct NoSystemAudio;

impl SystemAudioCapture for NoSystemAudio {
    fn status(&self) -> SystemAudioStatus {
        SystemAudioStatus::unsupported()
    }

    fn start(&mut self, _on_data: DataCallback) -> Result<Box<dyn SystemAudioStream>> {
        Err(AudioError::Unsupported("son système indisponible sur cette plateforme"))
    }
}

/// macOS : prise Core Audio (14.2+), sinon ScreenCaptureKit.
#[cfg(target_os = "macos")]
#[derive(Debug, Default)]
pub struct MacSystemAudio {
    last_error: Option<String>,
    used: Option<&'static str>,
    /// Un échantillon non nul a été reçu : la permission est donc accordée.
    heard: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

#[cfg(target_os = "macos")]
impl MacSystemAudio {
    fn tap_available() -> bool {
        macos_tap::is_available()
    }
}

#[cfg(target_os = "macos")]
impl SystemAudioCapture for MacSystemAudio {
    fn status(&self) -> SystemAudioStatus {
        let pane = PermissionPane::ScreenAndSystemAudioRecording;
        if Self::tap_available() && self.used != Some(macos_sck::BACKEND) {
            // Pas d'API publique pour cette permission : refusée, la prise ne livre que des zéros.
            let permission = if self.heard.load(std::sync::atomic::Ordering::Relaxed) { SystemAudioPermission::Granted } else { SystemAudioPermission::Unverified };
            SystemAudioStatus { backend: macos_tap::BACKEND, permission, pane, detail: self.last_error.clone() }
        } else {
            SystemAudioStatus { backend: macos_sck::BACKEND, permission: macos_sck::permission(), pane, detail: self.last_error.clone() }
        }
    }

    fn request_permission(&mut self) -> SystemAudioStatus {
        if !Self::tap_available() {
            macos_sck::request_permission();
        }
        self.status()
    }

    fn start(&mut self, on_data: DataCallback) -> Result<Box<dyn SystemAudioStream>> {
        let shared = std::sync::Arc::new(std::sync::Mutex::new(on_data));
        if Self::tap_available() {
            let s = shared.clone();
            let heard = self.heard.clone();
            match macos_tap::TapStream::start(Box::new(move |d, c, r| {
                if !heard.load(std::sync::atomic::Ordering::Relaxed) && d.iter().any(|x| *x != 0.0) {
                    heard.store(true, std::sync::atomic::Ordering::Relaxed);
                }
                if let Ok(mut f) = s.try_lock() {
                    f(d, c, r)
                }
            })) {
                Ok(t) => {
                    self.used = Some(macos_tap::BACKEND);
                    self.last_error = None;
                    return Ok(Box::new(t));
                }
                Err(e) => self.last_error = Some(format!("prise Core Audio : {e}")),
            }
        }
        let s = shared;
        match macos_sck::SckStream::start(Box::new(move |d, c, r| {
            if let Ok(mut f) = s.try_lock() {
                f(d, c, r)
            }
        })) {
            Ok(t) => {
                self.used = Some(macos_sck::BACKEND);
                Ok(Box::new(t))
            }
            Err(e) => {
                self.used = Some(macos_sck::BACKEND);
                self.last_error = Some(e.to_string());
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_backend_reports_state() {
        let mut n = NoSystemAudio;
        assert_eq!(n.status().permission, SystemAudioPermission::Unsupported);
        assert!(n.start(Box::new(|_, _, _| {})).is_err());
        assert!(PermissionPane::ScreenAndSystemAudioRecording.url().is_some());
        // La plateforme courante répond sans planter ni demander quoi que ce soit.
        let p = platform_system_audio();
        let st = p.status();
        assert!(!st.backend.is_empty());
    }
}
