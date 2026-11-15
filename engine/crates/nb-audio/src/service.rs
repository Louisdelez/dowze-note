//! `AudioService` : façade unique pour `nb-app` (une instance par application).
//!
//! Règles (`etats-ui.md` §4.1, écran 26) :
//! * **une seule capture dans toute l'app** : démarrer pendant une capture (même dans une autre
//!   note) est refusé (`recordingInProgressInAnotherNote`) ;
//! * premier enregistrement du tour guidé : décompte **3 → 2 → 1** (1 s chacun) ; fermer le
//!   rideau démarre aussitôt ;
//! * **réservation** pendant l'écriture : de l'arrêt à la validation de l'asset et de l'op
//!   (`commit_settled`), changer de note, supprimer la note, quitter ou mettre à jour l'app est
//!   refusé ; pendant la capture, quitter demande confirmation, supprimer la note qui enregistre
//!   est refusé ;
//! * arrêts automatiques : 15 min sans son, micro débranché sans remplaçant, note supprimée,
//!   fin de réunion ; avertissements : volume faible, aucun son (remplace « volume faible »,
//!   20 s), changement d'entrée ;
//! * lecture : `idle → playing{entité, temps, scrub} ⇄ paused → idle` ; relancer la même entité
//!   reprend, une autre repart de 0 ;
//! * relecture synchronisée et « toucher pour sauter » via [`ReplayController`].
//!
//! Le temps est toujours passé par l'hôte (`now_ms`, ms Unix) : le service est déterministe.

use nb_model::ids::{CharId, EntityId};
use nb_model::note::Note;
use nb_model::op::Payload;
use nb_model::values::AssetMeta;

use crate::capture::{ActiveRecorder, CompletedRecording, InputDeviceInfo, MixConfig, MixStats, RecorderEvent, RecorderFactory, SourceSelection, StartRequest, SystemAudioStatus};
use crate::edit::{self, ExportFormat, MergePlan};
use crate::error::{AudioError, Result};
use crate::meter::{InputWarning, NO_AUDIO_TOAST_MS};
use crate::pcm::format_clock;
use crate::platform::{Interruption, KeepAwake, KeepAwakeToken};
use crate::player::{AudioOpener, PlaybackEngine};
use crate::replay::{ReplayController, ReplayFrame, ReplayMode};
use crate::session::{asset_meta, SessionState};
use crate::stretch::{MAX_SPEED, MIN_SPEED};
use crate::timeline::Timeline;

/// Durée de chaque chiffre du décompte (ms).
pub const COUNTDOWN_STEP_MS: i64 = 1000;
/// Nombre de barres du vumètre iPad.
pub const METER_BARS: usize = 4;

/// Phase de la capture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordingPhase {
    /// Rien.
    Idle,
    /// Rideau « Préparez-vous » : chiffre affiché (3, 2, 1).
    Countdown {
        /// Note.
        note_id: String,
        /// Chiffre.
        remaining: u8,
    },
    /// Capture en cours.
    Recording {
        /// Note.
        note_id: String,
    },
    /// En pause.
    Paused {
        /// Note.
        note_id: String,
    },
    /// Arrêtée, audio en cours de validation (réservation active).
    Saving {
        /// Note.
        note_id: String,
        /// Flux à libérer par [`AudioService::commit_settled`].
        stream_id: String,
    },
}

impl RecordingPhase {
    /// Note concernée.
    pub fn note_id(&self) -> Option<&str> {
        match self {
            RecordingPhase::Idle => None,
            RecordingPhase::Countdown { note_id, .. } | RecordingPhase::Recording { note_id } | RecordingPhase::Paused { note_id } | RecordingPhase::Saving { note_id, .. } => Some(note_id),
        }
    }
}

/// État de la lecture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlaybackPhase {
    /// Arrêtée.
    Idle,
    /// En lecture.
    Playing {
        /// Enregistrement courant.
        entity: EntityId,
    },
    /// En pause.
    Paused {
        /// Enregistrement courant.
        entity: EntityId,
    },
}

/// Message à afficher (clé de traduction de la spécification + arguments).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    /// Clé (ex. `recordingLowVolumeWarningTitle`).
    pub key: &'static str,
    /// Arguments (`{nom}`, `{titre}`…).
    pub args: Vec<String>,
    /// Durée d'affichage (`None` = jusqu'à fermeture).
    pub duration_ms: Option<u64>,
}

impl Notice {
    fn new(key: &'static str) -> Self {
        Notice { key, args: Vec::new(), duration_ms: None }
    }

    fn with(key: &'static str, arg: impl Into<String>) -> Self {
        Notice { key, args: vec![arg.into()], duration_ms: None }
    }
}

/// Événement pour l'hôte.
#[derive(Clone, Debug)]
pub enum AudioEvent {
    /// Afficher un message.
    Notice(Notice),
    /// Fermer le message de cette clé (le son est revenu).
    DismissNotice(&'static str),
    /// Audio prêt : ranger l'asset (`bytes` sous `asset.hash`), publier `payload` **sans entrée
    /// d'annulation** dans la note `note_id`, puis appeler [`AudioService::commit_settled`].
    CommitRecording {
        /// Note.
        note_id: String,
        /// Flux.
        stream_id: String,
        /// Asset.
        asset: AssetMeta,
        /// Octets audio.
        bytes: Vec<u8>,
        /// Op `CreateRecording`.
        payload: Payload,
        /// Récupéré après plantage.
        recovered: bool,
    },
    /// Ops de montage à valider dans la note ouverte (`Note::commit_group`, annulables).
    Commit(Vec<Payload>),
    /// Nouvel asset à ranger avant les ops (`Commit`) qui suivent (fusion).
    StoreAsset {
        /// Asset.
        asset: AssetMeta,
        /// Octets.
        bytes: Vec<u8>,
    },
}

/// Action soumise aux réservations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuardedAction {
    /// Ouvrir une autre note.
    ChangeNote,
    /// Supprimer une note.
    DeleteNote(String),
    /// Fermer la fenêtre / quitter.
    Quit,
    /// Installer une mise à jour.
    Update,
    /// Ouvrir l'historique des versions.
    OpenVersionHistory,
}

/// Verdict d'une action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Guard {
    /// Permise.
    Allowed,
    /// Refusée (message).
    Blocked(&'static str),
    /// Confirmation (titre) ; continuer arrête l'enregistrement.
    Confirm(&'static str),
}

/// Ligne de la liste des enregistrements.
#[derive(Clone, Debug, PartialEq)]
pub struct RecordingRow {
    /// Entité.
    pub id: EntityId,
    /// Nom affiché.
    pub name: String,
    /// Durée conservée (`m:ss`).
    pub duration: String,
    /// Début (ms Unix).
    pub start_time: i64,
}

/// Segment de la frise Web (un par enregistrement).
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineSegment {
    /// Entité.
    pub id: EntityId,
    /// Début (ms de lecture).
    pub start_ms: u64,
    /// Fin.
    pub end_ms: u64,
    /// Bulle « Enregistrement N ».
    pub label: String,
}

/// Modèle de vue audio, à recopier dans le modèle de vue de `nb-app` à chaque image.
#[derive(Clone, Debug, PartialEq)]
pub struct AudioViewModel {
    /// Phase de capture.
    pub recording: RecordingPhase,
    /// Bouton Enregistrer actif (aucune capture ailleurs, note modifiable).
    pub can_record: bool,
    /// Minuteur (`m:ss` / `h:mm:ss`).
    pub elapsed_text: String,
    /// Durée enregistrée (ms).
    pub elapsed_ms: u64,
    /// Vumètre 0..1.
    pub level: f32,
    /// Barres allumées sur [`METER_BARS`].
    pub level_bars: usize,
    /// Micro utilisé.
    pub input_device: String,
    /// Sources de l'enregistrement en cours (sinon préférence).
    pub sources: SourceSelection,
    /// Vumètre du micro (0..1).
    pub mic_level: f32,
    /// Vumètre du son système (0..1), s'il est capté.
    pub system_level: Option<f32>,
    /// Mixage micro + système : dérive corrigée, file, trous.
    pub mix_stats: Option<MixStats>,
    /// Capture du son système : moteur, permission, réglage à ouvrir.
    pub system_audio: SystemAudioStatus,
    /// Pilule « Enregistrement en cours dans {titre} » : note qui enregistre si ce n'est pas la
    /// note affichée.
    pub recording_elsewhere: Option<String>,
    /// Lecture.
    pub playback: PlaybackPhase,
    /// Bouton Lecture visible (au moins un enregistrement).
    pub can_play: bool,
    /// Position (ms).
    pub position_ms: u64,
    /// Glisser du curseur en cours (séparé de la position).
    pub scrub_ms: Option<u64>,
    /// Durée totale (ms).
    pub duration_ms: u64,
    /// « 0:42 » / « 12:10 ».
    pub position_text: String,
    /// Durée totale formatée.
    pub duration_text: String,
    /// Valeur accessible « {pos} sur {total} ».
    pub position_a11y: String,
    /// Vitesse.
    pub speed: f32,
    /// Amplification de la voix.
    pub voice_boost: f32,
    /// Égaliseur.
    pub eq: [f32; 5],
    /// Segments de la frise.
    pub segments: Vec<TimelineSegment>,
    /// Liste des enregistrements.
    pub recordings: Vec<RecordingRow>,
}

/// Lecteur d'une plateforme.
pub trait PlayerBackend {
    /// Exécute une commande sur le moteur (et vide les tampons de sortie).
    fn control(&mut self, f: &mut dyn FnMut(&mut PlaybackEngine));
    /// Position audible (ms).
    fn position_ms(&self) -> u64;
    /// Lecture en cours.
    fn is_playing(&self) -> bool;
    /// Durée (ms).
    fn duration_ms(&self) -> u64;
    /// Vitesse, amplification, égaliseur.
    fn settings(&self) -> (f32, f32, [f32; 5]);
}

/// Lecteur piloté à la main (Web : le rappel WebAudio appelle `render` ; tests).
#[derive(Debug)]
pub struct ManualPlayer(pub PlaybackEngine);

impl PlayerBackend for ManualPlayer {
    fn control(&mut self, f: &mut dyn FnMut(&mut PlaybackEngine)) {
        f(&mut self.0)
    }
    fn position_ms(&self) -> u64 {
        self.0.position_ms()
    }
    fn is_playing(&self) -> bool {
        self.0.is_playing()
    }
    fn duration_ms(&self) -> u64 {
        self.0.duration_ms()
    }
    fn settings(&self) -> (f32, f32, [f32; 5]) {
        (self.0.speed(), self.0.voice_boost(), self.0.eq())
    }
}

#[cfg(all(feature = "native-io", not(target_arch = "wasm32")))]
impl PlayerBackend for crate::output::RealtimePlayer {
    fn control(&mut self, f: &mut dyn FnMut(&mut PlaybackEngine)) {
        crate::output::RealtimePlayer::control(self, |e| f(e))
    }
    fn position_ms(&self) -> u64 {
        crate::output::RealtimePlayer::position_ms(self)
    }
    fn is_playing(&self) -> bool {
        self.engine().is_playing()
    }
    fn duration_ms(&self) -> u64 {
        self.engine().duration_ms()
    }
    fn settings(&self) -> (f32, f32, [f32; 5]) {
        let e = self.engine();
        (e.speed(), e.voice_boost(), e.eq())
    }
}

/// Crée le lecteur d'une note.
pub type PlayerMaker = Box<dyn FnMut(PlaybackEngine) -> Result<Box<dyn PlayerBackend>>>;

/// Réglages du service (préférences).
#[derive(Clone, Debug, PartialEq)]
pub struct AudioPrefs {
    /// Décompte 3-2-1 avant le prochain enregistrement (premier enregistrement du tour guidé).
    pub countdown_next: bool,
    /// Rester éveillé pendant l'enregistrement (`preferencesKeepAwakeWhileRecording`).
    pub keep_awake: bool,
    /// Micro préféré (`None` = défaut système).
    pub input_device: Option<String>,
    /// Présentation du contenu futur pendant la relecture.
    pub replay_mode: ReplayMode,
    /// Sources enregistrées (Desktop : « micro + son de l'ordinateur » pour les réunions).
    /// Sur le Web, l'iPad et l'iPhone, seul le micro est disponible.
    pub sources: SourceSelection,
    /// Gains, atténuation du micro (écho) et file du mixage.
    pub mix: MixConfig,
}

impl Default for AudioPrefs {
    fn default() -> Self {
        AudioPrefs { countdown_next: false, keep_awake: true, input_device: None, replay_mode: ReplayMode::Dim, sources: SourceSelection::Microphone, mix: MixConfig::default() }
    }
}

/// Note ouverte (lecture et relecture).
struct OpenNote {
    note_id: String,
    player: Box<dyn PlayerBackend>,
    replay: ReplayController,
    phase: PlaybackPhase,
    scrub_ms: Option<u64>,
}

/// Service audio de l'application.
pub struct AudioService {
    factory: Box<dyn RecorderFactory>,
    keep_awake: Box<dyn KeepAwake>,
    make_player: PlayerMaker,
    new_id: Box<dyn FnMut() -> String>,
    prefs: AudioPrefs,
    phase: RecordingPhase,
    countdown_started: i64,
    recorder: Option<Box<dyn ActiveRecorder>>,
    awake: Option<Box<dyn KeepAwakeToken>>,
    paused_by_interruption: bool,
    open: Option<OpenNote>,
    events: Vec<AudioEvent>,
    no_audio_shown: bool,
}

impl std::fmt::Debug for AudioService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AudioService").field("phase", &self.phase).field("prefs", &self.prefs).finish()
    }
}

impl AudioService {
    /// Service avec une fabrique d'enregistreurs, un maintien éveillé, un créateur de lecteur
    /// et un générateur d'identifiants (UUID de l'hôte).
    pub fn new(factory: Box<dyn RecorderFactory>, keep_awake: Box<dyn KeepAwake>, make_player: PlayerMaker, new_id: Box<dyn FnMut() -> String>) -> Self {
        AudioService {
            factory,
            keep_awake,
            make_player,
            new_id,
            prefs: AudioPrefs::default(),
            phase: RecordingPhase::Idle,
            countdown_started: 0,
            recorder: None,
            awake: None,
            paused_by_interruption: false,
            open: None,
            events: Vec::new(),
            no_audio_shown: false,
        }
    }

    /// Préférences.
    pub fn prefs(&self) -> &AudioPrefs {
        &self.prefs
    }

    /// Modifie les préférences.
    pub fn set_prefs(&mut self, prefs: AudioPrefs) {
        if let Some(o) = &mut self.open {
            o.replay.set_mode(prefs.replay_mode);
        }
        self.prefs = prefs;
    }

    /// Phase de capture.
    pub fn phase(&self) -> &RecordingPhase {
        &self.phase
    }

    /// Événements produits depuis le dernier appel.
    pub fn take_events(&mut self) -> Vec<AudioEvent> {
        std::mem::take(&mut self.events)
    }

    /// Choix des sources (micro, son de l'ordinateur, les deux). Pris en compte au prochain
    /// enregistrement.
    pub fn set_sources(&mut self, sources: SourceSelection) {
        self.prefs.sources = sources;
    }

    /// Capture du son système : moteur et permission (réglage « Audio système », écran de
    /// configuration Desktop).
    pub fn system_audio_status(&self) -> SystemAudioStatus {
        self.factory.system_audio_status()
    }

    /// Demande la permission de capturer le son système (invite du système si possible ; sinon
    /// `pane` indique le réglage à ouvrir).
    pub fn request_system_audio_permission(&mut self) -> SystemAudioStatus {
        self.factory.request_system_audio_permission()
    }

    /// Micros disponibles (`recordingInputDevice` ; liste vide → `recordingInputNoneFound`).
    pub fn input_devices(&self) -> Result<Vec<InputDeviceInfo>> {
        self.factory.input_devices()
    }

    // ----------------------------------------------------------------------------------------
    // Enregistrement

    /// Bouton Enregistrer (⌘R) dans `note_id`.
    pub fn start_recording(&mut self, note_id: &str, now_ms: i64) -> Result<()> {
        if self.phase != RecordingPhase::Idle {
            if self.phase.note_id() != Some(note_id) {
                self.events.push(AudioEvent::Notice(Notice::new("recordingInProgressInAnotherNote")));
            }
            return Err(AudioError::AlreadyRecording);
        }
        if self.prefs.countdown_next {
            self.phase = RecordingPhase::Countdown { note_id: note_id.to_string(), remaining: 3 };
            self.countdown_started = now_ms;
            return Ok(());
        }
        self.begin(note_id, now_ms)
    }

    /// Fermer le rideau pendant le décompte : démarre aussitôt.
    pub fn skip_countdown(&mut self, now_ms: i64) -> Result<()> {
        if let RecordingPhase::Countdown { note_id, .. } = self.phase.clone() {
            return self.begin(&note_id, now_ms);
        }
        Ok(())
    }

    fn begin(&mut self, note_id: &str, now_ms: i64) -> Result<()> {
        let req = StartRequest {
            stream_id: (self.new_id)(),
            note_id: note_id.to_string(),
            start_time: now_ms,
            device: self.prefs.input_device.clone(),
            sources: self.prefs.sources,
            mix: self.prefs.mix,
        };
        match self.factory.start(&req) {
            Ok(r) => {
                self.recorder = Some(r);
                self.phase = RecordingPhase::Recording { note_id: note_id.to_string() };
                self.prefs.countdown_next = false;
                self.no_audio_shown = false;
                if self.prefs.keep_awake {
                    self.awake = Some(self.keep_awake.acquire("Enregistrement audio en cours"));
                }
                #[cfg(target_os = "ios")]
                let _ = crate::platform::ios::activate(crate::platform::ios::SessionUse::Record);
                Ok(())
            }
            Err(e) => {
                self.phase = RecordingPhase::Idle;
                let key = match e {
                    AudioError::PermissionDenied => "errorRecordingNoPermissionsTitle",
                    AudioError::NoInputDevice => "errorRecordingNoMicrophoneTitle",
                    AudioError::DeviceBusy => "errorRecordingMicInUse",
                    AudioError::UnsupportedFormat(_) => "errorRecordingFormatNotSupported",
                    _ => "errorRecordingCouldNotStart",
                };
                self.events.push(AudioEvent::Notice(Notice::new(key)));
                Err(e)
            }
        }
    }

    /// Pause de la capture.
    pub fn pause_recording(&mut self, now_ms: i64) -> Result<()> {
        if let (RecordingPhase::Recording { note_id }, Some(r)) = (self.phase.clone(), self.recorder.as_mut()) {
            r.pause(now_ms)?;
            self.phase = RecordingPhase::Paused { note_id };
        }
        Ok(())
    }

    /// Reprise de la capture.
    pub fn resume_recording(&mut self, now_ms: i64) -> Result<()> {
        if let (RecordingPhase::Paused { note_id }, Some(r)) = (self.phase.clone(), self.recorder.as_mut()) {
            r.resume(now_ms)?;
            self.phase = RecordingPhase::Recording { note_id };
            self.paused_by_interruption = false;
        }
        Ok(())
    }

    /// Bouton Arrêter. L'audio est validé par [`AudioEvent::CommitRecording`].
    pub fn stop_recording(&mut self, now_ms: i64) -> Result<()> {
        let note_id = match &self.phase {
            RecordingPhase::Countdown { .. } => {
                self.phase = RecordingPhase::Idle;
                return Ok(());
            }
            RecordingPhase::Recording { note_id } | RecordingPhase::Paused { note_id } => note_id.clone(),
            _ => return Ok(()),
        };
        let Some(rec) = self.recorder.take() else {
            self.phase = RecordingPhase::Idle;
            return Ok(());
        };
        self.awake = None;
        let done = rec.stop(now_ms);
        match done {
            Ok(c) => {
                self.submit(note_id, c);
                Ok(())
            }
            Err(e) => {
                self.phase = RecordingPhase::Idle;
                self.events.push(AudioEvent::Notice(Notice::new("errorRecording")));
                Err(e)
            }
        }
    }

    fn submit(&mut self, note_id: String, c: CompletedRecording) {
        let stream_id = c.finished.meta.id.clone();
        if c.finished.should_discard() {
            // ≤ 3 s : jeté (persistance §8.2).
            let _ = self.factory.release(&stream_id);
            if self.phase.note_id() == Some(note_id.as_str()) {
                self.phase = RecordingPhase::Idle;
            }
            return;
        }
        let asset = asset_meta(&c.bytes, &c.finished.file_name(), &c.finished.meta.mime);
        let payload = c.finished.create_payload(asset.clone(), "");
        if !c.finished.recovered {
            self.phase = RecordingPhase::Saving { note_id: note_id.clone(), stream_id: stream_id.clone() };
        }
        self.events.push(AudioEvent::CommitRecording { note_id, stream_id, asset, bytes: c.bytes, payload, recovered: c.finished.recovered });
    }

    /// L'hôte a rangé l'asset et publié l'op (`recordingCommitSettled`) : libère la réservation.
    pub fn commit_settled(&mut self, stream_id: &str) -> Result<()> {
        self.factory.release(stream_id)?;
        if matches!(&self.phase, RecordingPhase::Saving { stream_id: s, .. } if s == stream_id) {
            self.phase = RecordingPhase::Idle;
            self.events.push(AudioEvent::Notice(Notice::new("recordingStopped")));
        }
        Ok(())
    }

    /// Au démarrage de l'app : valide les flux interrompus (plantage) depuis plus de 30 s.
    pub fn recover_streams(&mut self, now_ms: i64) -> Result<usize> {
        let found = self.factory.recover(now_ms)?;
        let n = found.len();
        for c in found {
            let note = c.finished.meta.note_id.clone();
            self.submit(note, c);
        }
        Ok(n)
    }

    /// Change d'entrée (préférence et capture en cours).
    pub fn select_input(&mut self, device: Option<String>) -> Result<()> {
        self.prefs.input_device = device.clone();
        if let Some(r) = self.recorder.as_mut() {
            let name = r.switch_input(device.as_deref())?;
            self.events.push(AudioEvent::Notice(Notice::with("recordingInputSwitched", name)));
        }
        Ok(())
    }

    /// Temps audio à écrire sur les ops de `note_id` à l'instant hôte `now_ms` (`None` hors
    /// capture de cette note) : `note.set_audio_time(service.audio_time(note, now))`.
    pub fn audio_time(&self, note_id: &str, now_ms: i64) -> Option<i64> {
        match &self.phase {
            RecordingPhase::Recording { note_id: n } | RecordingPhase::Paused { note_id: n } if n == note_id => self.recorder.as_ref().map(|r| r.status().audio_clock(now_ms)),
            _ => None,
        }
    }

    /// Abonne une prise PCM en direct à l'enregistrement en cours (transcription en direct) :
    /// blocs mono 48 kHz horodatés (position de fichier, horloge de la note), sans allocation
    /// côté capture ; blocs jetés et comptés si l'abonné prend du retard. `capacity` en
    /// échantillons ([`crate::tap::DEFAULT_TAP_CAPACITY`] = 10 s).
    pub fn subscribe_pcm(&mut self, capacity: usize) -> Result<crate::tap::PcmTapReader> {
        match (&self.phase, self.recorder.as_mut()) {
            (RecordingPhase::Recording { .. } | RecordingPhase::Paused { .. }, Some(r)) => r.subscribe_pcm(capacity),
            _ => Err(AudioError::InvalidArgument("aucun enregistrement en cours".into())),
        }
    }

    /// Flux en cours d'écriture (identifiant du fichier `<id>.ogg`) et sa note.
    pub fn recording_stream(&self) -> Option<(String, String)> {
        let note = self.phase.note_id()?.to_string();
        self.recorder.as_ref().and_then(|r| r.stream_id()).map(|id| (id, note))
    }

    /// La note `note_id` a été supprimée (ailleurs, par un pair) : arrêt et sauvegarde.
    pub fn note_deleted(&mut self, note_id: &str, now_ms: i64) -> Result<()> {
        if self.phase.note_id() == Some(note_id) && matches!(self.phase, RecordingPhase::Recording { .. } | RecordingPhase::Paused { .. }) {
            self.stop_recording(now_ms)?;
            self.events.push(AudioEvent::Notice(Notice::new("recordingStoppedNoteDeleted")));
        }
        Ok(())
    }

    /// Fin de réunion détectée (phase 5) : arrêt et sauvegarde.
    pub fn meeting_ended(&mut self, now_ms: i64) -> Result<()> {
        if matches!(self.phase, RecordingPhase::Recording { .. } | RecordingPhase::Paused { .. }) {
            self.stop_recording(now_ms)?;
            self.events.push(AudioEvent::Notice(Notice::new("recordingMeetingEnded")));
        }
        Ok(())
    }

    /// Interruption système (appel, route audio).
    pub fn handle_interruption(&mut self, i: Interruption, now_ms: i64) -> Result<()> {
        match i {
            Interruption::Began => {
                if matches!(self.phase, RecordingPhase::Recording { .. }) {
                    self.pause_recording(now_ms)?;
                    self.paused_by_interruption = true;
                }
                self.pause_playback();
            }
            Interruption::Ended { should_resume } => {
                if should_resume && self.paused_by_interruption {
                    self.resume_recording(now_ms)?;
                }
            }
            Interruption::RouteChanged { input } => {
                if let (Some(name), Some(_)) = (input, self.recorder.as_ref()) {
                    self.events.push(AudioEvent::Notice(Notice::with("recordingInputSwitched", name)));
                }
            }
            Interruption::MicMuted => self.events.push(AudioEvent::Notice(Notice::new("errorRecordingMicMuted"))),
            Interruption::Backgrounded => {}
        }
        Ok(())
    }

    /// Verdict pour une action soumise aux réservations.
    pub fn guard(&self, action: &GuardedAction) -> Guard {
        let saving = matches!(self.phase, RecordingPhase::Saving { .. });
        let capturing = matches!(self.phase, RecordingPhase::Recording { .. } | RecordingPhase::Paused { .. });
        match action {
            GuardedAction::ChangeNote if saving => Guard::Blocked("errorNoteChangeWhileRecording"),
            GuardedAction::DeleteNote(n) if (saving || capturing) && self.phase.note_id() == Some(n.as_str()) => Guard::Blocked("cannotDeleteNoteWhileRecording"),
            GuardedAction::Quit if saving => Guard::Blocked("errorNoteChangeWhileRecording"),
            GuardedAction::Quit if capturing => Guard::Confirm("desktopRecordingDiscardTitle"),
            GuardedAction::Update if saving || capturing => Guard::Blocked("desktopUpdateRecordingInProgressBody"),
            GuardedAction::OpenVersionHistory if capturing => Guard::Confirm("versionHistoryRecordingInProgress"),
            _ => Guard::Allowed,
        }
    }

    // ----------------------------------------------------------------------------------------
    // Note ouverte, lecture, relecture

    /// Ouvre l'audio d'une note (à l'ouverture de l'éditeur). `opener` lit les assets.
    pub fn open_note(&mut self, note_id: &str, note: &Note, opener: Box<dyn AudioOpener>) -> Result<()> {
        let mut replay = ReplayController::from_note(note);
        replay.set_mode(self.prefs.replay_mode);
        let engine = PlaybackEngine::new(replay.timeline().clone(), opener, 48_000);
        let player = (self.make_player)(engine)?;
        self.open = Some(OpenNote { note_id: note_id.to_string(), player, replay, phase: PlaybackPhase::Idle, scrub_ms: None });
        Ok(())
    }

    /// Ferme la note (arrête la lecture ; la capture continue ailleurs).
    pub fn close_note(&mut self) {
        self.open = None;
    }

    /// La note a changé (ops locales ou distantes) : reconstruit frise et index de relecture.
    pub fn note_changed(&mut self, note: &Note) {
        if let Some(o) = &mut self.open {
            o.replay.rebuild(note);
            let tl = o.replay.timeline().clone();
            o.player.control(&mut |e| e.set_timeline(tl.clone()));
        }
    }

    fn open_mut(&mut self) -> Result<&mut OpenNote> {
        self.open.as_mut().ok_or_else(|| AudioError::InvalidArgument("aucune note ouverte".into()))
    }

    fn current_entity(o: &OpenNote) -> Option<EntityId> {
        let t = o.player.position_ms();
        let tl = o.replay.timeline();
        tl.locate(t).map(|l| tl.recordings[l.recording].id)
    }

    /// Espace / bouton Lecture-Pause.
    pub fn toggle_playback(&mut self) -> Result<()> {
        let o = self.open_mut()?;
        if o.player.is_playing() {
            o.player.control(&mut |e| e.pause());
            if let Some(entity) = Self::current_entity(o) {
                o.phase = PlaybackPhase::Paused { entity };
            }
        } else {
            o.player.control(&mut |e| e.play());
            if let Some(entity) = Self::current_entity(o) {
                o.phase = PlaybackPhase::Playing { entity };
            }
        }
        #[cfg(target_os = "ios")]
        let _ = crate::platform::ios::activate(crate::platform::ios::SessionUse::Playback);
        Ok(())
    }

    /// Pause (interruption, changement de note).
    pub fn pause_playback(&mut self) {
        if let Some(o) = &mut self.open {
            if o.player.is_playing() {
                o.player.control(&mut |e| e.pause());
                if let PlaybackPhase::Playing { entity } = o.phase {
                    o.phase = PlaybackPhase::Paused { entity };
                }
            }
        }
    }

    /// Lire un enregistrement de la liste : la même entité reprend, une autre repart de 0.
    pub fn play_recording(&mut self, id: EntityId) -> Result<()> {
        let o = self.open_mut()?;
        let same = matches!(o.phase, PlaybackPhase::Playing { entity } | PlaybackPhase::Paused { entity } if entity == id);
        if same {
            o.player.control(&mut |e| e.play());
        } else {
            let mut ok = false;
            o.player.control(&mut |e| ok = e.play_recording(id));
            if !ok {
                return Err(AudioError::InvalidArgument("enregistrement inconnu".into()));
            }
        }
        o.phase = PlaybackPhase::Playing { entity: id };
        Ok(())
    }

    /// Saut absolu (frise, Début/Fin).
    pub fn seek(&mut self, t_ms: u64) -> Result<()> {
        let o = self.open_mut()?;
        o.player.control(&mut |e| e.seek_ms(t_ms));
        o.scrub_ms = None;
        Ok(())
    }

    /// Saut relatif (±10 s boutons, ±5 s / ±30 s clavier).
    pub fn skip(&mut self, delta_ms: i64) -> Result<()> {
        let o = self.open_mut()?;
        o.player.control(&mut |e| e.skip(delta_ms));
        Ok(())
    }

    /// Glisser du curseur (`Some`) ; `None` au relâchement applique le saut.
    pub fn scrub(&mut self, t_ms: Option<u64>) -> Result<()> {
        let o = self.open_mut()?;
        match (t_ms, o.scrub_ms) {
            (Some(t), _) => o.scrub_ms = Some(t),
            (None, Some(t)) => {
                o.scrub_ms = None;
                o.player.control(&mut |e| e.seek_ms(t));
            }
            (None, None) => {}
        }
        Ok(())
    }

    /// Vitesse (0,5–2×).
    pub fn set_speed(&mut self, speed: f32) -> Result<()> {
        let s = speed.clamp(MIN_SPEED, MAX_SPEED);
        self.open_mut()?.player.control(&mut |e| e.set_speed(s));
        Ok(())
    }

    /// Amplification de la voix (0..1).
    pub fn set_voice_boost(&mut self, amount: f32) -> Result<()> {
        self.open_mut()?.player.control(&mut |e| e.set_voice_boost(amount));
        Ok(())
    }

    /// Égaliseur (dB).
    pub fn set_eq(&mut self, gains: [f32; 5]) -> Result<()> {
        self.open_mut()?.player.control(&mut |e| e.set_eq(gains));
        Ok(())
    }

    /// Toucher une entité avec l'outil Main : saute au moment de sa création et lance la lecture.
    /// Renvoie `false` si l'entité n'est liée à aucun enregistrement.
    pub fn tap_entity(&mut self, id: EntityId) -> Result<bool> {
        let o = self.open_mut()?;
        let Some(t) = o.replay.seek_time_for_entity(id) else { return Ok(false) };
        o.player.control(&mut |e| {
            e.seek_ms(t);
            e.play();
        });
        if let Some(entity) = Self::current_entity(o) {
            o.phase = PlaybackPhase::Playing { entity };
        }
        Ok(true)
    }

    /// Toucher un mot : idem, d'après le caractère.
    pub fn tap_char(&mut self, c: CharId) -> Result<bool> {
        let o = self.open_mut()?;
        let Some(t) = o.replay.seek_time_for_char(c) else { return Ok(false) };
        o.player.control(&mut |e| {
            e.seek_ms(t);
            e.play();
        });
        Ok(true)
    }

    /// Relecture à afficher pour cette image (position interpolée du lecteur).
    pub fn replay_frame(&mut self) -> Option<ReplayFrame> {
        let o = self.open.as_mut()?;
        if o.phase == PlaybackPhase::Idle {
            return None;
        }
        let t = o.scrub_ms.unwrap_or_else(|| o.player.position_ms());
        Some(o.replay.update(t))
    }

    /// Contrôleur de relecture (rendu par entité : `entity_state`).
    pub fn replay(&self) -> Option<&ReplayController> {
        self.open.as_ref().map(|o| &o.replay)
    }

    // ----------------------------------------------------------------------------------------
    // Montage

    fn recording(&self, id: EntityId) -> Result<crate::timeline::RecordingInfo> {
        let o = self.open.as_ref().ok_or_else(|| AudioError::InvalidArgument("aucune note ouverte".into()))?;
        let tl = o.replay.timeline();
        tl.index_of(id).map(|i| tl.recordings[i].clone()).ok_or_else(|| AudioError::InvalidArgument("enregistrement inconnu".into()))
    }

    /// Renommer.
    pub fn rename(&mut self, id: EntityId, name: &str) -> Result<()> {
        self.recording(id)?;
        self.events.push(AudioEvent::Commit(vec![edit::rename(id, name)]));
        Ok(())
    }

    /// Rogner (temps d'extrait).
    pub fn trim(&mut self, id: EntityId, from_ms: u64, to_ms: u64) -> Result<()> {
        let r = self.recording(id)?;
        self.events.push(AudioEvent::Commit(vec![edit::trim(&r, from_ms, to_ms)?]));
        Ok(())
    }

    /// Scinder (temps d'extrait).
    pub fn split(&mut self, id: EntityId, at_ms: u64) -> Result<()> {
        let r = self.recording(id)?;
        let name = if r.name.is_empty() { String::new() } else { format!("{} (2)", r.name) };
        self.events.push(AudioEvent::Commit(edit::split(&r, at_ms, &name)?));
        Ok(())
    }

    /// Supprimer.
    pub fn delete(&mut self, ids: &[EntityId]) -> Result<()> {
        self.events.push(AudioEvent::Commit(vec![edit::delete(ids)]));
        self.events.push(AudioEvent::Notice(Notice::new("recordingHasBeenDeleted")));
        Ok(())
    }

    /// Réordonner.
    pub fn reorder(&mut self, ids: &[EntityId]) -> Result<()> {
        self.events.push(AudioEvent::Commit(edit::reorder(ids)));
        Ok(())
    }

    /// Fusionner (refusé avec un audio importé). `open` lit les assets si un nouvel audio doit
    /// être produit.
    pub fn merge(&mut self, ids: &[EntityId], name: &str, open: impl FnMut(&crate::timeline::RecordingInfo) -> Result<crate::decode::AudioReader>) -> Result<()> {
        let recs = ids.iter().map(|&i| self.recording(i)).collect::<Result<Vec<_>>>()?;
        match edit::plan_merge(&recs, edit::looks_imported)? {
            MergePlan::Segments(ops) => self.events.push(AudioEvent::Commit(ops)),
            MergePlan::Render(sorted) => {
                let m = edit::render_merge(&sorted, name, open)?;
                self.events.push(AudioEvent::StoreAsset { asset: m.asset, bytes: m.bytes });
                self.events.push(AudioEvent::Commit(m.payloads));
            }
        }
        Ok(())
    }

    /// Exporter un enregistrement (partie conservée).
    pub fn export(&self, id: EntityId, reader: &mut crate::decode::AudioReader, format: ExportFormat) -> Result<Vec<u8>> {
        let r = self.recording(id)?;
        edit::export(&r, reader, format)
    }

    // ----------------------------------------------------------------------------------------
    // Image

    /// À appeler à chaque image (ou toutes les 50–100 ms) : décompte, capture, avertissements,
    /// arrêts automatiques, fin de lecture.
    pub fn tick(&mut self, now_ms: i64) {
        if let RecordingPhase::Countdown { note_id, remaining } = self.phase.clone() {
            let left = 3 - ((now_ms - self.countdown_started) / COUNTDOWN_STEP_MS).clamp(0, 3) as u8;
            if left == 0 {
                let _ = self.begin(&note_id, now_ms);
            } else if left != remaining {
                self.phase = RecordingPhase::Countdown { note_id, remaining: left };
            }
        }
        let events = self.recorder.as_mut().map(|r| r.poll(now_ms)).unwrap_or_default();
        for e in events {
            match e {
                RecorderEvent::Warning(InputWarning::LowVolume) if !self.no_audio_shown => self.events.push(AudioEvent::Notice(Notice::new("recordingLowVolumeWarningTitle"))),
                RecorderEvent::Warning(InputWarning::LowVolume) => {}
                RecorderEvent::Warning(InputWarning::NoAudio) => {
                    self.no_audio_shown = true;
                    self.events.push(AudioEvent::DismissNotice("recordingLowVolumeWarningTitle"));
                    self.events.push(AudioEvent::Notice(Notice { key: "recordingNoAudioTitle", args: Vec::new(), duration_ms: Some(NO_AUDIO_TOAST_MS) }));
                }
                RecorderEvent::Warning(InputWarning::AudioRestored) => {
                    self.no_audio_shown = false;
                    self.events.push(AudioEvent::DismissNotice("recordingNoAudioTitle"));
                }
                RecorderEvent::Warning(InputWarning::InactivityTimeout) => {
                    if self.stop_recording(now_ms).is_ok() {
                        self.events.push(AudioEvent::Notice(Notice::new("recordingInactiveStopped")));
                    }
                }
                RecorderEvent::InputSwitched(name) => self.events.push(AudioEvent::Notice(Notice::with("recordingInputSwitched", name))),
                RecorderEvent::DeviceLost => {
                    let switched = self.recorder.as_mut().map(|r| r.switch_input(None));
                    match switched {
                        Some(Ok(name)) => self.events.push(AudioEvent::Notice(Notice::with("recordingInputSwitched", name))),
                        _ => {
                            let _ = self.stop_recording(now_ms);
                            self.events.push(AudioEvent::Notice(Notice::new("errorRecordingMicUnavailable")));
                        }
                    }
                }
                RecorderEvent::Error(m) => self.events.push(AudioEvent::Notice(Notice::with("errorRecording", m))),
                RecorderEvent::SystemAudioUnavailable(m) => self.events.push(AudioEvent::Notice(Notice::with("errorRecordingNoSystemAudioTitle", m))),
            }
        }
        if let Some(o) = &mut self.open {
            if !o.player.is_playing() {
                if let PlaybackPhase::Playing { entity } = o.phase {
                    // Fin de frise : retour à l'arrêt.
                    o.phase = if o.player.position_ms() >= o.player.duration_ms() { PlaybackPhase::Idle } else { PlaybackPhase::Paused { entity } };
                }
            } else if let Some(entity) = Self::current_entity(o) {
                o.phase = PlaybackPhase::Playing { entity };
            }
        }
    }

    /// Modèle de vue pour la note affichée `displayed_note`.
    pub fn view_model(&self, displayed_note: Option<&str>) -> AudioViewModel {
        let status = self.recorder.as_ref().map(|r| r.status());
        let (elapsed_ms, level, device) = status.as_ref().map(|s| (s.elapsed_ms, s.level, s.device.clone())).unwrap_or((0, 0.0, String::new()));
        let rec_note = self.phase.note_id().map(String::from);
        let recording_elsewhere = match (&rec_note, displayed_note) {
            (Some(n), Some(d)) if n != d => Some(n.clone()),
            (Some(n), None) => Some(n.clone()),
            _ => None,
        };
        let mut vm = AudioViewModel {
            recording: self.phase.clone(),
            can_record: self.phase == RecordingPhase::Idle,
            elapsed_text: format_clock(elapsed_ms),
            elapsed_ms,
            level,
            level_bars: (level * METER_BARS as f32).round() as usize,
            input_device: device,
            sources: status.as_ref().map(|s| s.sources).unwrap_or(self.prefs.sources),
            mic_level: status.as_ref().map(|s| s.mic_level).unwrap_or(0.0),
            system_level: status.as_ref().and_then(|s| s.system_level),
            mix_stats: status.as_ref().and_then(|s| s.mix),
            system_audio: self.factory.system_audio_status(),
            recording_elsewhere,
            playback: PlaybackPhase::Idle,
            can_play: false,
            position_ms: 0,
            scrub_ms: None,
            duration_ms: 0,
            position_text: format_clock(0),
            duration_text: format_clock(0),
            position_a11y: String::new(),
            speed: 1.0,
            voice_boost: 0.0,
            eq: [0.0; 5],
            segments: Vec::new(),
            recordings: Vec::new(),
        };
        if let Some(o) = self.open.as_ref().filter(|o| Some(o.note_id.as_str()) == displayed_note) {
            let tl: &Timeline = o.replay.timeline();
            let pos = o.scrub_ms.unwrap_or_else(|| o.player.position_ms());
            let (speed, boost, eq) = o.player.settings();
            vm.playback = o.phase.clone();
            vm.can_play = !tl.is_empty();
            vm.position_ms = pos;
            vm.scrub_ms = o.scrub_ms;
            vm.duration_ms = tl.total_ms();
            vm.position_text = format_clock(pos);
            vm.duration_text = format_clock(tl.total_ms());
            vm.position_a11y = format!("{} sur {}", vm.position_text, vm.duration_text);
            vm.speed = speed;
            vm.voice_boost = boost;
            vm.eq = eq;
            let mut rows: Vec<(usize, &crate::timeline::RecordingInfo)> = tl.recordings.iter().enumerate().collect();
            vm.segments = rows
                .iter()
                .filter_map(|(i, r)| tl.recording_span(*i).map(|(a, b)| TimelineSegment { id: r.id, start_ms: a, end_ms: b, label: r.display_name(*i) }))
                .collect();
            rows.sort_by_key(|(_, r)| r.start_time);
            vm.recordings = rows
                .into_iter()
                .map(|(i, r)| RecordingRow { id: r.id, name: r.display_name(i), duration: format_clock(r.duration_ms()), start_time: r.start_time })
                .collect();
        }
        vm
    }

    /// Vrai si une capture est active (état `recording` de la présence d'un pair).
    pub fn is_capturing(&self) -> bool {
        self.recorder.as_ref().is_some_and(|r| r.status().state != SessionState::Stopped)
    }
}
