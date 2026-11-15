//! Capture : périphériques d'entrée, enregistreurs actifs et fabriques par plateforme.
//!
//! * [`ActiveRecorder`] : un enregistrement en cours (minuteur, vumètre, pause, arrêt,
//!   changement d'entrée, avertissements) ;
//! * [`RecorderFactory`] : ouvre les enregistreurs, liste les micros, récupère les flux
//!   interrompus et supprime ceux qui ont été validés ;
//! * implémentations : [`cpal_backend`] (macOS, Windows, Linux, iOS, Android : cpal, fil
//!   d'encodage dédié, fichiers), [`web`] (wasm : WebAudio + AudioWorklet, encodage Opus pur
//!   Rust, morceaux en mémoire pour IndexedDB ; MediaRecorder en secours), et
//!   [`SyntheticFactory`] (tests, démonstrations sans micro) ;
//! * [`system`] : capture du son de l'ordinateur (réunions, phase 5).

#[cfg(all(feature = "native-io", not(target_arch = "wasm32")))]
pub mod cpal_backend;
pub mod mix;
pub mod system;
#[cfg(target_arch = "wasm32")]
pub mod web;

use std::collections::HashMap;

use crate::error::{AudioError, Result};
use crate::meter::InputWarning;
use crate::session::{FinishedRecording, MemoryStream, RecordingSession, SessionState};
use crate::tap::PcmTapReader;
pub use mix::{MeetingMixer, MixConfig, MixStats, SourceSelection};
pub use system::{SystemAudioPermission, SystemAudioStatus};

/// Micro disponible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputDeviceInfo {
    /// Identifiant stable (à mémoriser dans les préférences).
    pub id: String,
    /// Nom affiché.
    pub name: String,
    /// Entrée par défaut du système.
    pub is_default: bool,
}

/// Instantané d'un enregistrement en cours.
#[derive(Clone, Debug, PartialEq)]
pub struct RecorderStatus {
    /// État.
    pub state: SessionState,
    /// Durée enregistrée (minuteur).
    pub elapsed_ms: u64,
    /// Niveau du vumètre (0..1).
    pub level: f32,
    /// Début sur l'horloge audio.
    pub start_time: i64,
    /// Instant hôte du dernier bloc reçu (interpolation de l'horloge).
    pub last_push_ms: i64,
    /// Micro utilisé.
    pub device: String,
    /// Sources enregistrées.
    pub sources: SourceSelection,
    /// Vumètre du micro (0..1), avant mixage.
    pub mic_level: f32,
    /// Vumètre du son système (0..1), si capté.
    pub system_level: Option<f32>,
    /// Mesures du mixage (dérive, file, trous) quand les deux sources sont captées.
    pub mix: Option<MixStats>,
}

impl RecorderStatus {
    /// Instantané vide (enregistreur arrêté).
    pub fn stopped(device: &str) -> Self {
        RecorderStatus {
            state: SessionState::Stopped,
            elapsed_ms: 0,
            level: 0.0,
            start_time: 0,
            last_push_ms: 0,
            device: device.to_string(),
            sources: SourceSelection::Microphone,
            mic_level: 0.0,
            system_level: None,
            mix: None,
        }
    }

    /// Horloge audio à `now_ms` (même règle que [`RecordingSession::audio_clock`]).
    pub fn audio_clock(&self, now_ms: i64) -> i64 {
        let base = self.start_time + self.elapsed_ms as i64;
        if self.state == SessionState::Recording {
            base + (now_ms - self.last_push_ms).clamp(0, 100)
        } else {
            base
        }
    }
}

/// Événement d'un enregistreur.
#[derive(Clone, Debug, PartialEq)]
pub enum RecorderEvent {
    /// Avertissement d'entrée (volume faible, aucun son, inactivité).
    Warning(InputWarning),
    /// L'entrée a changé (toast « Enregistrement depuis {nom} »).
    InputSwitched(String),
    /// Micro débranché : la coquille de service tente l'entrée par défaut, sinon arrête.
    DeviceLost,
    /// Erreur d'écriture ou de capture.
    Error(String),
    /// Le son système n'a pas pu être capté (permission, plateforme) : le micro continue
    /// (`errorRecordingNoSystemAudioTitle`).
    SystemAudioUnavailable(String),
}

/// Audio terminé : fiche, durée et octets du fichier (pour le hachage et l'asset).
#[derive(Clone, Debug)]
pub struct CompletedRecording {
    /// Enregistrement terminé.
    pub finished: FinishedRecording,
    /// Octets Ogg Opus.
    pub bytes: Vec<u8>,
}

/// Demande de démarrage.
#[derive(Clone, Debug, PartialEq)]
pub struct StartRequest {
    /// Identifiant du flux (UUID de l'hôte).
    pub stream_id: String,
    /// Note.
    pub note_id: String,
    /// Horloge audio au démarrage (ms Unix).
    pub start_time: i64,
    /// Micro choisi (`None` = défaut du système).
    pub device: Option<String>,
    /// Sources (micro, son système, les deux).
    pub sources: SourceSelection,
    /// Réglages du mixage.
    pub mix: MixConfig,
}

impl StartRequest {
    /// Demande « micro seul » (iPad, Web, tests).
    pub fn mic(stream_id: &str, note_id: &str, start_time: i64, device: Option<String>) -> Self {
        StartRequest { stream_id: stream_id.into(), note_id: note_id.into(), start_time, device, sources: SourceSelection::Microphone, mix: MixConfig::default() }
    }
}

/// Enregistrement en cours.
pub trait ActiveRecorder {
    /// Instantané.
    fn status(&self) -> RecorderStatus;
    /// Pause.
    fn pause(&mut self, now_ms: i64) -> Result<()>;
    /// Reprise.
    fn resume(&mut self, now_ms: i64) -> Result<()>;
    /// À appeler régulièrement (image) : avance la capture et renvoie les événements.
    fn poll(&mut self, now_ms: i64) -> Vec<RecorderEvent>;
    /// Change d'entrée sans interrompre le fichier ; renvoie le nom du micro.
    fn switch_input(&mut self, device: Option<&str>) -> Result<String>;
    /// Arrête et rend l'audio.
    fn stop(self: Box<Self>, now_ms: i64) -> Result<CompletedRecording>;
    /// Abonne une prise PCM en direct (mono 48 kHz, blocs horodatés sur l'horloge de la note ;
    /// voir [`crate::tap`]). Par défaut : non pris en charge.
    fn subscribe_pcm(&mut self, capacity: usize) -> Result<PcmTapReader> {
        let _ = capacity;
        Err(AudioError::Unsupported("prise PCM non disponible pour cet enregistreur"))
    }
    /// Identifiant du flux en cours d'écriture.
    fn stream_id(&self) -> Option<String> {
        None
    }
}

/// Fabrique d'enregistreurs d'une plateforme.
pub trait RecorderFactory {
    /// Micros.
    fn input_devices(&self) -> Result<Vec<InputDeviceInfo>>;
    /// Démarre une capture.
    fn start(&mut self, req: &StartRequest) -> Result<Box<dyn ActiveRecorder>>;
    /// Flux interrompus (plantage) ou fermés mais non validés, prêts à valider.
    fn recover(&mut self, now_ms: i64) -> Result<Vec<CompletedRecording>>;
    /// Le flux est validé (asset écrit, op publiée) ou jeté : libère son stockage.
    fn release(&mut self, stream_id: &str) -> Result<()>;
    /// État de la capture du son système (moteur, permission). Défaut : indisponible.
    fn system_audio_status(&self) -> SystemAudioStatus {
        SystemAudioStatus::unsupported()
    }
    /// Demande la permission de capturer le son système.
    fn request_system_audio_permission(&mut self) -> SystemAudioStatus {
        self.system_audio_status()
    }
}

/// Enregistreur « tiré » : la session est alimentée par [`PolledRecorder::push_input`] (worklet
/// Web) ou par un générateur (tests). Stockage en mémoire.
pub struct PolledRecorder {
    session: Option<RecordingSession<MemoryStream>>,
    device: String,
    generator: Option<Box<dyn FnMut(usize) -> Vec<f32>>>,
    gen_rate: u32,
    system_generator: Option<Box<dyn FnMut(usize) -> Vec<f32>>>,
    system_rate: u32,
    last_poll: i64,
    events: Vec<RecorderEvent>,
    mixer: MeetingMixer,
    mixed: Vec<f32>,
}

impl std::fmt::Debug for PolledRecorder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PolledRecorder").field("session", &self.session).field("device", &self.device).finish()
    }
}

impl PolledRecorder {
    /// Ouvre une session en mémoire.
    pub fn new(req: &StartRequest, device: &str, in_rate: u32) -> Result<Self> {
        // Tout passe par le mixeur, qui rend du mono 48 kHz : la session n'a rien à convertir.
        let session = RecordingSession::start(MemoryStream::default(), &req.stream_id, &req.note_id, req.start_time, crate::pcm::SAMPLE_RATE)?;
        Ok(PolledRecorder {
            session: Some(session),
            device: device.to_string(),
            generator: None,
            gen_rate: in_rate,
            system_generator: None,
            system_rate: crate::pcm::SAMPLE_RATE,
            last_poll: req.start_time,
            events: Vec::new(),
            mixer: MeetingMixer::new(req.sources, req.mix),
            mixed: Vec::new(),
        })
    }

    /// Ajoute un générateur de son système (mono, `rate`), appelé à chaque `poll` (tests,
    /// démonstration). Sa fréquence peut différer légèrement de celle du micro (dérive).
    pub fn with_system_generator(mut self, rate: u32, g: impl FnMut(usize) -> Vec<f32> + 'static) -> Self {
        self.system_rate = rate;
        self.system_generator = Some(Box::new(g));
        self
    }

    /// Pousse du son système reçu (entrelacé).
    pub fn push_system(&mut self, interleaved: &[f32], channels: usize, rate: u32) {
        self.mixer.push_system(interleaved, channels, rate);
    }

    /// Ajoute un générateur (mono, `rate`) appelé à chaque `poll` pour le temps écoulé.
    pub fn with_generator(mut self, rate: u32, g: impl FnMut(usize) -> Vec<f32> + 'static) -> Self {
        self.gen_rate = rate;
        self.generator = Some(Box::new(g));
        self
    }

    fn session(&mut self) -> Result<&mut RecordingSession<MemoryStream>> {
        self.session.as_mut().ok_or_else(|| AudioError::InvalidArgument("enregistrement terminé".into()))
    }

    /// Pousse du PCM reçu (entrelacé).
    pub fn push_input(&mut self, interleaved: &[f32], channels: usize, rate: u32, now_ms: i64) {
        self.mixer.push_mic(interleaved, channels, rate);
        self.flush_mix(now_ms);
    }

    fn flush_mix(&mut self, now_ms: i64) {
        let Some(s) = self.session.as_mut() else { return };
        self.mixed.clear();
        self.mixer.mix(&mut self.mixed);
        if self.mixed.is_empty() {
            return;
        }
        if let Err(e) = s.push(&self.mixed, 1, now_ms) {
            self.events.push(RecorderEvent::Error(e.to_string()));
        }
        self.events.extend(s.take_warnings().into_iter().map(RecorderEvent::Warning));
    }

    /// Morceaux écrits depuis le dernier appel (la coquille Web les range dans IndexedDB).
    pub fn take_chunks(&mut self) -> Vec<Vec<u8>> {
        // Les morceaux sont dans le stockage de la session.
        self.session.as_mut().map(|s| s.storage_mut().take_chunks()).unwrap_or_default()
    }
}

impl ActiveRecorder for PolledRecorder {
    fn status(&self) -> RecorderStatus {
        match &self.session {
            Some(s) => {
                let sel = self.mixer.selection();
                RecorderStatus {
                    state: s.state(),
                    elapsed_ms: s.elapsed_ms(),
                    level: s.meter().level(),
                    start_time: s.meta().start_time,
                    last_push_ms: s.last_push_ms(),
                    device: self.device.clone(),
                    sources: sel,
                    mic_level: self.mixer.mic_level(),
                    system_level: sel.wants_system().then(|| self.mixer.system_level()),
                    mix: (sel == SourceSelection::Both).then(|| self.mixer.stats()),
                }
            }
            None => RecorderStatus::stopped(&self.device),
        }
    }

    fn pause(&mut self, now_ms: i64) -> Result<()> {
        self.session()?.pause(now_ms)
    }

    fn resume(&mut self, now_ms: i64) -> Result<()> {
        self.last_poll = now_ms;
        self.session()?.resume(now_ms)
    }

    fn poll(&mut self, now_ms: i64) -> Vec<RecorderEvent> {
        // Son système d'abord (le micro, horloge maîtresse, déclenche le mixage).
        if let Some(mut g) = self.system_generator.take() {
            let dt = (now_ms - self.last_poll).max(0) as u64;
            let n = (dt * self.system_rate as u64 / 1000) as usize;
            if n > 0 {
                let pcm = g(n);
                let rate = self.system_rate;
                self.push_system(&pcm, 1, rate);
            }
            self.system_generator = Some(g);
        }
        if let Some(mut g) = self.generator.take() {
            let dt = (now_ms - self.last_poll).max(0) as u64;
            let n = (dt * self.gen_rate as u64 / 1000) as usize;
            if n > 0 {
                let pcm = g(n);
                let rate = self.gen_rate;
                self.push_input(&pcm, 1, rate, now_ms);
                self.last_poll = now_ms;
            }
            self.generator = Some(g);
        } else {
            self.flush_mix(now_ms);
            self.last_poll = now_ms;
        }
        std::mem::take(&mut self.events)
    }

    fn switch_input(&mut self, device: Option<&str>) -> Result<String> {
        if let Some(d) = device {
            self.device = d.to_string();
        }
        Ok(self.device.clone())
    }

    fn subscribe_pcm(&mut self, capacity: usize) -> Result<PcmTapReader> {
        Ok(self.session()?.subscribe_pcm(capacity))
    }

    fn stream_id(&self) -> Option<String> {
        self.session.as_ref().map(|s| s.meta().id.clone())
    }

    fn stop(mut self: Box<Self>, now_ms: i64) -> Result<CompletedRecording> {
        let s = self.session.take().ok_or_else(|| AudioError::InvalidArgument("enregistrement terminé".into()))?;
        let (finished, store) = s.stop(now_ms)?;
        Ok(CompletedRecording { finished, bytes: store.all })
    }
}

/// Générateur de PCM mono : rend `n` échantillons à chaque appel.
pub type PcmGenerator = Box<dyn FnMut(usize) -> Vec<f32>>;

/// Fabrique de test : un « micro » qui joue un signal synthétique (voix artificielle par
/// défaut). Garde les flux en mémoire jusqu'à [`RecorderFactory::release`].
#[derive(Default)]
pub struct SyntheticFactory {
    /// Générateur à utiliser pour la prochaine capture (sinon voix synthétique).
    pub next_generator: Option<Box<dyn FnMut(usize) -> Vec<f32>>>,
    /// Flux interrompus simulés : (fiche, octets) rendus par `recover`.
    pub crashed: HashMap<String, (crate::session::StreamMeta, Vec<u8>)>,
    /// Flux libérés.
    pub released: Vec<String>,
    /// Refuser le prochain démarrage (permission micro).
    pub deny_permission: bool,
    /// Générateur du son système et sa fréquence (`None` : pas de son système).
    pub system_generator: Option<(u32, PcmGenerator)>,
    /// Permission du son système annoncée.
    pub system_permission: Option<SystemAudioPermission>,
}

impl std::fmt::Debug for SyntheticFactory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SyntheticFactory").field("released", &self.released).finish()
    }
}

impl RecorderFactory for SyntheticFactory {
    fn input_devices(&self) -> Result<Vec<InputDeviceInfo>> {
        Ok(vec![InputDeviceInfo { id: "synthetic".into(), name: "Micro synthétique".into(), is_default: true }])
    }

    fn start(&mut self, req: &StartRequest) -> Result<Box<dyn ActiveRecorder>> {
        if self.deny_permission {
            return Err(AudioError::PermissionDenied);
        }
        let rate = 48_000;
        let g = self.next_generator.take().unwrap_or_else(|| {
            let mut t = 0usize;
            Box::new(move |n| {
                let out = crate::pcm::synthetic_voice_range(rate, t, n, 0.4);
                t += n;
                out
            })
        });
        let mut req = req.clone();
        let wanted = req.sources;
        let system_ok = self.system_permission == Some(SystemAudioPermission::Granted) && self.system_generator.is_some();
        if req.sources.wants_system() && !system_ok {
            if req.sources == SourceSelection::System {
                return Err(AudioError::PermissionDenied);
            }
            req.sources = SourceSelection::Microphone;
        }
        let mut r = PolledRecorder::new(&req, "Micro synthétique", rate)?;
        if req.sources.wants_mic() {
            r = r.with_generator(rate, g);
        }
        if req.sources.wants_system() {
            if let Some((sr, sg)) = self.system_generator.take() {
                r = r.with_system_generator(sr, sg);
            }
        }
        if !system_ok && wanted == SourceSelection::Both {
            r.events.push(RecorderEvent::SystemAudioUnavailable("permission refusée".into()));
        }
        Ok(Box::new(r))
    }

    fn recover(&mut self, _now_ms: i64) -> Result<Vec<CompletedRecording>> {
        let mut out = Vec::new();
        for (meta, bytes) in self.crashed.values() {
            let mut b = bytes.clone();
            let finished = crate::session::recover_stream(meta, &mut b)?;
            out.push(CompletedRecording { finished, bytes: b });
        }
        Ok(out)
    }

    fn release(&mut self, stream_id: &str) -> Result<()> {
        self.crashed.remove(stream_id);
        self.released.push(stream_id.to_string());
        Ok(())
    }

    fn system_audio_status(&self) -> SystemAudioStatus {
        match self.system_permission {
            Some(permission) => SystemAudioStatus { backend: "synthetic", permission, pane: system::PermissionPane::None, detail: None },
            None => SystemAudioStatus::unsupported(),
        }
    }

    fn request_system_audio_permission(&mut self) -> SystemAudioStatus {
        if self.system_permission == Some(SystemAudioPermission::NotDetermined) {
            self.system_permission = Some(SystemAudioPermission::Granted);
        }
        self.system_audio_status()
    }
}
