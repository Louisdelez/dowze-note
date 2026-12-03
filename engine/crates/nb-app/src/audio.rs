//! Audio (écran 26) : enregistrement, lecture, relecture synchronisée et montage, par `nb-audio`.
//!
//! Le module est en deux parties :
//!
//! * des **données simples** toujours compilées ([`AudioCommand`], [`AudioReply`], [`AudioRecord`],
//!   [`AudioNotice`]…) : la surface commune aux trois coquilles (`AppCore::dispatch`) ;
//! * [`AudioController`] (fonction `audio`) : enveloppe **l'unique** `nb_audio::AudioService` de
//!   l'application et applique son contrat d'intégration :
//!   - `tick(now)` à chaque image, puis le modèle de vue de la note affichée ([`AudioController::record`]) ;
//!   - relecture : `replay_frame()` + `replay().entity_state(id)` → [`crate::canvas::CanvasView::apply_replay`] ;
//!   - horodatage : `note.set_audio_time(service.audio_time(note, now))` avant les validations
//!     ([`AudioController::stamp`]) ; un trait garde le temps audio du poser du stylet et reçoit
//!     `audio_duration` = levée − poser ([`EditorController::commit_stroke`]) ;
//!   - événements : `CommitRecording` (asset rangé dans `nb-store`, op publiée **sans entrée
//!     d'annulation**, puis `commit_settled`), `Commit(ops)` (`Note::commit_group`), `StoreAsset`
//!     (rangé avant le `Commit` suivant), `Notice` / `DismissNotice` (toasts, clés de la spec) ;
//!   - `guard(action)` avant de quitter, supprimer une note, changer de note ; `recover_streams`
//!     au démarrage ; `open_note` / `note_changed` / `close_note` suivent la note affichée.
//!
//! Fabriques : `CpalFactory` + `RealtimePlayer` en natif ([`AudioController::native`], fonction
//! `audio-native`), `WebFactory` + `ManualPlayer` sur le Web (la coquille construit le service et
//! le passe à [`AudioController::new`]), `SyntheticFactory` + `ManualPlayer` pour les tests, les
//! captures et les démonstrations ([`AudioController::synthetic`]).

use serde::{Deserialize, Serialize};

/// Commande audio (données simples). Les identifiants d'enregistrement et d'entité sont des
/// chaînes `"site:compteur"` ([`crate::commands::entity_key`]) ; les notes, des UUID hexadécimaux.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AudioCommand {
    /// Bouton Enregistrer (⌘R) dans la note affichée.
    Record,
    /// Bouton Arrêter.
    Stop,
    /// Pause de la capture.
    Pause,
    /// Reprise de la capture.
    Resume,
    /// Fermer le rideau du décompte : démarre aussitôt.
    SkipCountdown,
    /// Prochain enregistrement précédé du décompte 3-2-1 (tour guidé).
    SetCountdown { enabled: bool },
    /// Micros disponibles (réponse `Inputs`).
    ListInputs,
    /// Choix du micro (`None` = défaut du système).
    SelectInput { device: Option<String> },
    /// Lecture / pause (Espace).
    TogglePlayback,
    /// Lire un enregistrement de la liste.
    PlayRecording { id: String },
    /// Saut absolu (ms de la frise).
    Seek { ms: u64 },
    /// Saut relatif (±10 s : [`SKIP_MS`]).
    Skip { delta_ms: i64 },
    /// Glisser du curseur (`Some`), relâchement (`None`).
    Scrub { ms: Option<u64> },
    /// Vitesse (0,5–2).
    SetSpeed { speed: f32 },
    /// Amplification de la voix (0..1).
    SetVoiceBoost { amount: f32 },
    /// Égaliseur 5 bandes (dB).
    SetEq { gains: Vec<f32> },
    /// Toucher une entité : lecture à l'instant de sa création.
    TapEntity { id: String },
    /// Toucher un caractère d'un bloc de texte (`index` : rang du caractère).
    TapChar { block: String, index: u32 },
    /// Toucher un point de la vue (outil Main) : caractère ou entité sous le point.
    TapAt { x: f32, y: f32 },
    /// Renommer.
    Rename { id: String, name: String },
    /// Rogner (ms de l'extrait).
    Trim { id: String, from_ms: u64, to_ms: u64 },
    /// Scinder (ms de l'extrait).
    Split { id: String, at_ms: u64 },
    /// Fusionner (refusé avec un audio importé).
    Merge { ids: Vec<String>, name: String },
    /// Supprimer.
    Delete { ids: Vec<String> },
    /// Réordonner (nouvel ordre complet).
    Reorder { ids: Vec<String> },
    /// Exporter : `format` 0 Ogg, 1 WAV, 2 M4A (réponse `File`).
    Export { id: String, format: u8 },
    /// Contenu futur pendant la relecture : atténué (`false`) ou masqué (`true`).
    SetReplayHidden { hidden: bool },
    /// Verdict d'une action soumise aux réservations : `action` 0 changer de note, 1 supprimer
    /// la note `note`, 2 quitter, 3 mise à jour, 4 historique des versions (réponse `Guard`).
    Guard { action: u8, note: Option<String> },
    /// Interruption système (iOS `AVAudioSession`) : `kind` 0 début, 1 fin, 2 changement de
    /// route (`input`), 3 micro coupé, 4 arrière-plan.
    Interruption { kind: u8, should_resume: bool, input: Option<String> },
    /// Sources du prochain enregistrement (Desktop, réunions) : 0 micro, 1 son de
    /// l'ordinateur, 2 les deux. Mémorisé (`dowzeNote.audio.sources`).
    SetSources { sources: u8 },
    /// Mixage micro + son système : gains (dB) ; `headphones` = écouteurs, sans atténuation du
    /// micro (`duck_db` 0), sinon atténuation par défaut (écho des haut-parleurs).
    SetMix { mic_gain_db: f32, system_gain_db: f32, headphones: bool },
    /// État de la capture du son système (réponse `SystemAudio`).
    SystemAudioStatus,
    /// Demande la permission de capturer le son système (réponse `SystemAudio` ; si elle
    /// manque, `settings_url` ouvre le bon réglage du système).
    RequestSystemAudioPermission,
}

/// Saut des boutons ±10 s (écran 26 §4.2).
pub const SKIP_MS: i64 = 10_000;

/// Vitesses du menu (écran 26 §4.2).
pub const SPEEDS: [f32; 5] = [0.7, 1.0, 1.25, 1.5, 2.0];

/// Réponse d'une commande audio.
#[derive(Clone, Debug, PartialEq)]
pub enum AudioReply {
    Ok,
    /// Micros.
    Inputs(Vec<InputRecord>),
    /// Fichier exporté.
    File(crate::formats::ExportFile),
    /// Verdict d'une réservation.
    Guard(GuardRecord),
    /// Toucher : `true` si la lecture a sauté.
    Tapped {
        seeked: bool,
    },
    /// Capture du son système.
    SystemAudio(SystemAudioRecord),
    Error {
        message: String,
    },
}

/// Micro.
#[derive(Clone, Debug, PartialEq)]
pub struct InputRecord {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

/// Verdict d'une action : permise, refusée (`key` / `message`) ou à confirmer.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GuardRecord {
    pub allowed: bool,
    /// Confirmation à demander (continuer arrête l'enregistrement).
    pub confirm: bool,
    pub key: String,
    pub message: String,
}

/// Capture du son de l'ordinateur (réglage « Audio système », barre d'enregistrement).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SystemAudioRecord {
    /// Moteur (`core-audio-tap`, `screencapturekit`, `wasapi-loopback`, `pulse-monitor`, `none`).
    pub backend: String,
    /// 0 accordée, 1 refusée, 2 jamais demandée, 3 non vérifiable (vérifiée par l'audio reçu),
    /// 4 indisponible sur cette plateforme.
    pub permission: u8,
    /// Réglage du système à ouvrir si la permission manque.
    pub settings_url: Option<String>,
    pub detail: String,
}

/// Mixage micro + son système.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MixRecord {
    pub mic_gain_db: f32,
    pub system_gain_db: f32,
    /// Écouteurs : pas d'atténuation du micro quand l'ordinateur parle.
    pub headphones: bool,
    /// Les deux horloges sont calées (file amorcée).
    pub locked: bool,
    /// Correction de dérive (ppm) et file (ms) de la source esclave.
    pub drift_ppm: f32,
    pub latency_ms: f32,
}

/// Segment de la frise (un par enregistrement).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AudioSegmentRecord {
    pub id: String,
    pub start_ms: u64,
    pub end_ms: u64,
    pub label: String,
}

/// Ligne de la liste des enregistrements.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RecordingRecord {
    pub id: String,
    pub name: String,
    pub duration: String,
    pub start_time: i64,
}

/// Modèle de vue audio de la note affichée (recopié à chaque image).
#[derive(Clone, Debug, PartialEq)]
pub struct AudioRecord {
    /// 0 rien, 1 décompte, 2 enregistrement, 3 pause, 4 écriture.
    pub recording_state: u8,
    /// Chiffre du décompte (3, 2, 1).
    pub countdown: u8,
    pub can_record: bool,
    /// Minuteur (`m:ss`).
    pub elapsed_text: String,
    pub elapsed_ms: u64,
    /// Vumètre 0..1 et barres allumées sur `meter_bars`.
    pub level: f32,
    pub level_bars: u32,
    pub meter_bars: u32,
    pub input_device: String,
    /// Note qui enregistre (UUID hexadécimal), toutes notes confondues.
    pub recording_note: Option<String>,
    /// Pilule « Enregistrement en cours dans {titre} » : note qui enregistre si ce n'est pas la
    /// note affichée.
    pub recording_elsewhere: Option<String>,
    /// 0 arrêt, 1 lecture, 2 pause.
    pub playback_state: u8,
    /// Enregistrement courant de la lecture.
    pub playing_recording: Option<String>,
    pub can_play: bool,
    pub position_ms: u64,
    pub scrub_ms: Option<u64>,
    pub duration_ms: u64,
    pub position_text: String,
    pub duration_text: String,
    /// « {pos} sur {total} ».
    pub position_a11y: String,
    pub speed: f32,
    pub voice_boost: f32,
    pub eq: Vec<f32>,
    pub segments: Vec<AudioSegmentRecord>,
    pub recordings: Vec<RecordingRecord>,
    /// Relecture en cours (encre future atténuée ou masquée).
    pub replay_active: bool,
    pub replay_hidden: bool,
    /// Sources : 0 micro, 1 son de l'ordinateur, 2 les deux.
    pub sources: u8,
    /// Vumètres séparés (0..1) ; `system_level` absent sans son système.
    pub mic_level: f32,
    pub system_level: Option<f32>,
    pub mix: MixRecord,
    pub system_audio: SystemAudioRecord,
}

impl Default for AudioRecord {
    fn default() -> Self {
        AudioRecord {
            recording_state: 0,
            countdown: 0,
            can_record: false,
            elapsed_text: "0:00".into(),
            elapsed_ms: 0,
            level: 0.0,
            level_bars: 0,
            meter_bars: 4,
            input_device: String::new(),
            recording_note: None,
            recording_elsewhere: None,
            playback_state: 0,
            playing_recording: None,
            can_play: false,
            position_ms: 0,
            scrub_ms: None,
            duration_ms: 0,
            position_text: "0:00".into(),
            duration_text: "0:00".into(),
            position_a11y: String::new(),
            speed: 1.0,
            voice_boost: 0.0,
            eq: vec![0.0; 5],
            segments: Vec::new(),
            recordings: Vec::new(),
            replay_active: false,
            replay_hidden: false,
            sources: 0,
            mic_level: 0.0,
            system_level: None,
            mix: MixRecord::default(),
            system_audio: SystemAudioRecord { backend: "none".into(), permission: 4, settings_url: None, detail: String::new() },
        }
    }
}

/// Toast audio : clé de la spécification et texte français.
#[derive(Clone, Debug, PartialEq)]
pub struct AudioToast {
    pub key: String,
    pub text: String,
    /// Durée d'affichage (`None` : jusqu'à fermeture ou au prochain toast).
    pub duration_ms: Option<u64>,
    /// Erreur (présentation rouge).
    pub error: bool,
}

/// Message pour la coquille.
#[derive(Clone, Debug, PartialEq)]
pub enum AudioNotice {
    Show(AudioToast),
    /// Fermer le toast de cette clé.
    Dismiss(String),
}

/// Texte d'une clé de la spécification (écran 26 §6, `etats-ui.md` §4.1) dans la langue
/// courante (`nb-i18n`) ; une clé inconnue est rendue telle quelle.
pub fn notice_text(key: &str, args: &[String]) -> String {
    nb_i18n::audio_notice_text(key, args)
}

fn is_error_key(key: &str) -> bool {
    key.starts_with("error") || key == "cannotDeleteNoteWhileRecording"
}

/// Toast d'une clé.
pub fn toast(key: &str, args: &[String], duration_ms: Option<u64>) -> AudioToast {
    AudioToast {
        key: key.to_string(),
        text: notice_text(key, args),
        duration_ms,
        error: is_error_key(key),
    }
}

#[cfg(feature = "audio")]
pub use controller::*;

/// `nb-audio` réexporté (fabriques de capture des coquilles, tests).
#[cfg(feature = "audio")]
pub use nb_audio;

/// Réglage : sources (0 micro, 1 son de l'ordinateur, 2 les deux).
pub const PREF_SOURCES: &str = "dowzeNote.audio.sources";
/// Réglage : mixage `[gain micro, gain système, atténuation]` (dB, JSON).
pub const PREF_MIX: &str = "dowzeNote.audio.mix";

#[cfg(feature = "audio")]
fn sources_of(code: u8) -> nb_audio::capture::mix::SourceSelection {
    use nb_audio::capture::mix::SourceSelection as S;
    match code {
        1 => S::System,
        2 => S::Both,
        _ => S::Microphone,
    }
}

#[cfg(feature = "audio")]
fn sources_code(s: nb_audio::capture::mix::SourceSelection) -> u8 {
    use nb_audio::capture::mix::SourceSelection as S;
    match s {
        S::Microphone => 0,
        S::System => 1,
        S::Both => 2,
    }
}

#[cfg(feature = "audio")]
fn system_audio_record(st: &nb_audio::capture::system::SystemAudioStatus) -> SystemAudioRecord {
    use nb_audio::capture::system::SystemAudioPermission as P;
    SystemAudioRecord {
        backend: st.backend.to_string(),
        permission: match st.permission {
            P::Granted => 0,
            P::Denied => 1,
            P::NotDetermined => 2,
            P::Unverified => 3,
            P::Unsupported => 4,
        },
        settings_url: st.pane.url().map(String::from),
        detail: st.detail.clone().unwrap_or_default(),
    }
}

#[cfg(feature = "audio")]
mod controller {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use nb_audio::capture::RecorderFactory;
    use nb_audio::decode::{AudioReader, FormatHint};
    use nb_audio::platform::{Interruption, KeepAwake};
    use nb_audio::replay::ReplayMode;
    use nb_audio::service::{ManualPlayer, PlayerBackend, PlayerMaker};
    use nb_audio::timeline::RecordingInfo;
    use nb_audio::{AudioEvent, AudioService, Guard, GuardedAction, PlaybackPhase, RecordingPhase};
    use nb_model::ids::{AssetHash, EntityId, OpId, Uuid};
    use nb_model::note::Note;
    use nb_model::op::{Op, Payload};
    use nb_model::values::AssetMeta;

    use super::*;
    use crate::commands::{entity_key, parse_entity_key};
    use crate::store::{LibraryStore, NoteStore};
    use crate::types::{id_of, uuid_of};
    use crate::EditorController;

    type AssetCache = Arc<Mutex<HashMap<AssetHash, Arc<Vec<u8>>>>>;

    fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
        m.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Publie une op locale **sans entrée d'annulation** (l'arrivée d'un enregistrement ne
    /// s'annule pas) et sans temps audio (l'enregistrement est l'objet même de l'op).
    pub fn commit_untracked(note: &mut Note, payload: Payload, now_ms: i64) -> OpId {
        note.set_time(now_ms);
        let audio = note.audio_time();
        note.set_audio_time(None);
        let id = note.commit_untracked(payload);
        note.set_audio_time(audio);
        id
    }

    /// Résultat d'un tour d'horloge.
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct AudioTick {
        /// Toasts à montrer ou fermer.
        pub notices: Vec<AudioNotice>,
        /// Notes modifiées (enregistrement validé, montage).
        pub changed_notes: Vec<Uuid>,
    }

    /// Unique service audio de l'application.
    pub struct AudioController {
        pub service: AudioService,
        /// Note ouverte dans le service (note affichée).
        open: Option<Uuid>,
        /// Longueur du journal déjà vue (`note_changed`).
        seen_log: usize,
        /// Assets audio lus par le lecteur (partagés avec son ouvreur).
        assets: AssetCache,
        notices: Vec<AudioNotice>,
    }

    impl std::fmt::Debug for AudioController {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.debug_struct("AudioController").field("open", &self.open).field("service", &self.service).finish()
        }
    }

    impl AudioController {
        /// Autour d'un service construit par la coquille (Web : `WebFactory` + `ManualPlayer`).
        pub fn new(service: AudioService) -> Self {
            AudioController {
                service,
                open: None,
                seen_log: 0,
                assets: Arc::default(),
                notices: Vec::new(),
            }
        }

        /// Service d'une fabrique avec le lecteur manuel (tests, Web).
        pub fn with_factory(factory: Box<dyn RecorderFactory>, keep_awake: Box<dyn KeepAwake>) -> Self {
            let maker: PlayerMaker = Box::new(|e| Ok(Box::new(ManualPlayer(e)) as Box<dyn PlayerBackend>));
            Self::new(AudioService::new(factory, keep_awake, maker, Box::new(|| id_of(crate::types::new_uuid()))))
        }

        /// Micro synthétique et lecteur manuel : tests, captures, démonstration sans micro.
        pub fn synthetic() -> Self {
            Self::with_factory(Box::<nb_audio::capture::SyntheticFactory>::default(), Box::new(nb_audio::platform::NoKeepAwake))
        }

        /// Capture cpal (flux dans `<data_dir>/audio-streams`), maintien éveillé du système,
        /// lecture temps réel cpal.
        #[cfg(all(feature = "audio-native", not(target_arch = "wasm32")))]
        pub fn native(data_dir: &std::path::Path) -> Result<Self, String> {
            let factory = nb_audio::capture::cpal_backend::CpalFactory::new(data_dir.join("audio-streams")).map_err(|e| e.to_string())?;
            let maker: PlayerMaker = Box::new(|e| Ok(Box::new(nb_audio::output::RealtimePlayer::new(e, None)?) as Box<dyn PlayerBackend>));
            Ok(Self::new(AudioService::new(
                Box::new(factory),
                Box::new(nb_audio::platform::SystemKeepAwake),
                maker,
                Box::new(|| id_of(crate::types::new_uuid())),
            )))
        }

        /// Note ouverte dans le service.
        pub fn open_note_id(&self) -> Option<Uuid> {
            self.open
        }

        /// Temps audio à écrire sur les ops de `note` (`None` hors capture de cette note).
        pub fn audio_time(&self, note: Uuid, now_ms: i64) -> Option<i64> {
            self.service.audio_time(&id_of(note), now_ms)
        }

        /// Avant toute validation dans `ed` : `note.set_audio_time(service.audio_time(note, now))`.
        pub fn stamp(&self, ed: &mut EditorController, now_ms: i64) {
            ed.set_audio_time(self.audio_time(ed.note_id, now_ms));
        }

        /// Assets audio de la note dans le cache du lecteur.
        fn load_assets(&self, note: &Note, store: &dyn LibraryStore) {
            let tl = nb_audio::timeline::Timeline::from_state(note.state());
            let mut cache = lock(&self.assets);
            for r in &tl.recordings {
                if let std::collections::hash_map::Entry::Vacant(v) = cache.entry(r.asset.hash) {
                    if let Ok(Some(b)) = store.asset(&r.asset.hash) {
                        v.insert(Arc::new(b));
                    }
                }
            }
        }

        fn opener(&self) -> Box<dyn nb_audio::player::AudioOpener> {
            let cache = self.assets.clone();
            Box::new(move |r: &RecordingInfo| -> nb_audio::Result<AudioReader> {
                let bytes = lock(&cache).get(&r.asset.hash).cloned().ok_or_else(|| nb_audio::AudioError::InvalidArgument("audio absent".into()))?;
                AudioReader::open_bytes(bytes.as_ref().clone(), &FormatHint::from_mime(&r.asset.mime_type))
            })
        }

        /// La note affichée est `ed` (ouverture, changement de panneau) : ouvre son audio.
        pub fn focus(&mut self, ed: &EditorController, store: &dyn LibraryStore) {
            if self.open == Some(ed.note_id) {
                return;
            }
            self.service.pause_playback();
            self.load_assets(&ed.note, store);
            if self.service.open_note(&id_of(ed.note_id), &ed.note, self.opener()).is_ok() {
                self.open = Some(ed.note_id);
                self.seen_log = ed.note.log().len();
            }
        }

        /// La note `note` est fermée.
        pub fn unfocus(&mut self, note: Uuid) {
            if self.open == Some(note) {
                self.service.close_note();
                self.open = None;
            }
        }

        /// Après des ops (locales ou distantes) dans `ed` : reconstruit frise et relecture si la
        /// note a de l'audio.
        pub fn note_changed(&mut self, ed: &EditorController, store: &dyn LibraryStore) {
            if self.open != Some(ed.note_id) {
                return;
            }
            let len = ed.note.log().len();
            if len == self.seen_log {
                return;
            }
            let has_audio = self.service.replay().is_some_and(|r| !r.timeline().is_empty())
                || ed
                    .note
                    .log()
                    .iter()
                    .skip(self.seen_log.min(len))
                    .any(|o| matches!(o.payload, Payload::CreateRecording(_) | Payload::ModifyRecording { .. } | Payload::SetDeleted { .. }));
            self.seen_log = len;
            if has_audio {
                self.load_assets(&ed.note, store);
                self.service.note_changed(&ed.note);
            }
        }

        /// Toasts accumulés.
        /// Prise PCM de l'enregistrement en cours (transcription en direct) ; erreur hors
        /// enregistrement.
        pub fn subscribe_pcm(&mut self) -> Result<nb_audio::tap::PcmTapReader, String> {
            self.service.subscribe_pcm(nb_audio::tap::DEFAULT_TAP_CAPACITY).map_err(|e| e.to_string())
        }

        pub fn take_notices(&mut self) -> Vec<AudioNotice> {
            std::mem::take(&mut self.notices)
        }

        /// Au démarrage : valide les flux interrompus (plantage) ; renvoie leur nombre.
        pub fn recover<S: LibraryStore + NoteStore>(&mut self, now_ms: i64, editors: &mut [&mut EditorController], store: &S) -> usize {
            let n = self.service.recover_streams(now_ms).unwrap_or(0);
            if n > 0 {
                self.notices.push(AudioNotice::Show(toast("recordingRecovered", &[], Some(4000))));
            }
            self.process_events(now_ms, editors, store);
            n
        }

        /// À chaque image : décompte, capture, avertissements, fin de lecture, événements.
        pub fn tick<S: LibraryStore + NoteStore>(&mut self, now_ms: i64, editors: &mut [&mut EditorController], store: &S) -> AudioTick {
            self.service.tick(now_ms);
            for e in editors.iter_mut() {
                self.stamp(e, now_ms);
            }
            let changed = self.process_events(now_ms, editors, store);
            AudioTick {
                notices: self.take_notices(),
                changed_notes: changed,
            }
        }

        /// Applique les événements du service ; renvoie les notes modifiées.
        fn process_events<S: LibraryStore + NoteStore>(&mut self, now_ms: i64, editors: &mut [&mut EditorController], store: &S) -> Vec<Uuid> {
            let mut changed = Vec::new();
            // `commit_settled` produit lui-même un message : vider jusqu'à épuisement.
            let mut pending = self.service.take_events();
            while !pending.is_empty() {
                for ev in std::mem::take(&mut pending) {
                    match ev {
                        AudioEvent::Notice(n) => self.notices.push(AudioNotice::Show(toast(n.key, &n.args, n.duration_ms))),
                        AudioEvent::DismissNotice(k) => self.notices.push(AudioNotice::Dismiss(k.to_string())),
                        AudioEvent::StoreAsset { asset, bytes } => self.store_asset(&asset, bytes, store),
                        AudioEvent::CommitRecording {
                            note_id,
                            stream_id,
                            asset,
                            bytes,
                            payload,
                            recovered: _,
                        } => {
                            let payload = self.store_recording_asset(&asset, bytes, payload, store);
                            if let Some(u) = uuid_of(&note_id) {
                                let ok = with_note(u, editors, store, now_ms, |note| {
                                    commit_untracked(note, payload.clone(), now_ms);
                                });
                                if ok {
                                    changed.push(u);
                                }
                            }
                            if let Err(e) = self.service.commit_settled(&stream_id) {
                                self.notices.push(AudioNotice::Show(toast("errorRecording", &[e.to_string()], None)));
                            }
                        }
                        AudioEvent::Commit(ops) => {
                            let Some(u) = self.open else { continue };
                            if with_note(u, editors, store, now_ms, |note| {
                                note.commit_group(ops.clone());
                            }) {
                                changed.push(u);
                            }
                        }
                    }
                }
                pending = self.service.take_events();
            }
            // `CommitRecording` apparaît d'abord dans la note puis dans le service (événements
            // du service traités) : frise et relecture à jour.
            for u in &changed {
                if let Some(ed) = editors.iter().find(|e| e.note_id == *u) {
                    self.note_changed(ed, store);
                }
            }
            changed
        }

        fn store_asset(&self, asset: &AssetMeta, bytes: Vec<u8>, store: &dyn LibraryStore) {
            let _ = store.put_asset(&bytes, &asset.mime_type);
            lock(&self.assets).insert(asset.hash, Arc::new(bytes));
        }

        /// Range l'asset d'un enregistrement ; si le stockage le hache autrement (ne devrait pas
        /// arriver : SHA-512 des deux côtés), l'op suit le hachage du stockage.
        fn store_recording_asset(&self, asset: &AssetMeta, bytes: Vec<u8>, payload: Payload, store: &dyn LibraryStore) -> Payload {
            let stored = store.put_asset(&bytes, &asset.mime_type).ok();
            let hash = stored.unwrap_or(asset.hash);
            lock(&self.assets).insert(hash, Arc::new(bytes));
            match payload {
                Payload::CreateRecording(mut p) if hash != asset.hash => {
                    p.asset.hash = hash;
                    Payload::CreateRecording(p)
                }
                p => p,
            }
        }

        /// Verdict d'une action soumise aux réservations.
        pub fn guard(&self, action: &GuardedAction) -> GuardRecord {
            match self.service.guard(action) {
                Guard::Allowed => GuardRecord { allowed: true, ..Default::default() },
                Guard::Blocked(k) => GuardRecord {
                    allowed: false,
                    confirm: false,
                    key: k.into(),
                    message: notice_text(k, &[]),
                },
                Guard::Confirm(k) => GuardRecord {
                    allowed: false,
                    confirm: true,
                    key: k.into(),
                    message: notice_text(k, &[]),
                },
            }
        }

        /// Verdict d'une action par son code (`AudioCommand::Guard`) : 0 changer de note,
        /// 1 supprimer la note `note`, 2 quitter, 3 mise à jour, 4 historique des versions.
        pub fn guard_code(&self, action: u8, note: Option<String>) -> GuardRecord {
            let a = match action {
                0 => GuardedAction::ChangeNote,
                1 => GuardedAction::DeleteNote(note.unwrap_or_default()),
                2 => GuardedAction::Quit,
                3 => GuardedAction::Update,
                _ => GuardedAction::OpenVersionHistory,
            };
            self.guard(&a)
        }

        /// Modèle de vue pour la note affichée.
        pub fn record(&self, displayed: Option<Uuid>) -> AudioRecord {
            let d = displayed.map(id_of);
            let vm = self.service.view_model(d.as_deref());
            let (state, countdown) = match &vm.recording {
                RecordingPhase::Idle => (0, 0),
                RecordingPhase::Countdown { remaining, .. } => (1, *remaining),
                RecordingPhase::Recording { .. } => (2, 0),
                RecordingPhase::Paused { .. } => (3, 0),
                RecordingPhase::Saving { .. } => (4, 0),
            };
            let (pb, playing) = match vm.playback {
                PlaybackPhase::Idle => (0, None),
                PlaybackPhase::Playing { entity } => (1, Some(entity_key(entity))),
                PlaybackPhase::Paused { entity } => (2, Some(entity_key(entity))),
            };
            let replay = self.service.replay().filter(|_| displayed.is_some() && self.open == displayed);
            AudioRecord {
                recording_state: state,
                countdown,
                // Pas d'enregistrement sans note affichée.
                can_record: vm.can_record && displayed.is_some(),
                elapsed_text: vm.elapsed_text,
                elapsed_ms: vm.elapsed_ms,
                level: vm.level,
                level_bars: vm.level_bars as u32,
                meter_bars: nb_audio::service::METER_BARS as u32,
                input_device: vm.input_device,
                recording_note: vm.recording.note_id().map(String::from),
                recording_elsewhere: vm.recording_elsewhere,
                playback_state: pb,
                playing_recording: playing,
                can_play: vm.can_play,
                position_ms: vm.position_ms,
                scrub_ms: vm.scrub_ms,
                duration_ms: vm.duration_ms,
                position_text: vm.position_text,
                duration_text: vm.duration_text,
                position_a11y: vm.position_a11y,
                speed: vm.speed,
                voice_boost: vm.voice_boost,
                eq: vm.eq.to_vec(),
                segments: vm
                    .segments
                    .iter()
                    .map(|s| AudioSegmentRecord {
                        id: entity_key(s.id),
                        start_ms: s.start_ms,
                        end_ms: s.end_ms,
                        label: s.label.clone(),
                    })
                    .collect(),
                recordings: vm
                    .recordings
                    .iter()
                    .map(|r| RecordingRecord {
                        id: entity_key(r.id),
                        name: r.name.clone(),
                        duration: r.duration.clone(),
                        start_time: r.start_time,
                    })
                    .collect(),
                replay_active: pb != 0 && replay.is_some_and(|r| r.is_active()),
                replay_hidden: self.service.prefs().replay_mode == ReplayMode::Hide,
                sources: sources_code(vm.sources),
                mic_level: vm.mic_level,
                system_level: vm.system_level,
                mix: {
                    let m = &self.service.prefs().mix;
                    let st = vm.mix_stats.unwrap_or_default();
                    MixRecord { mic_gain_db: m.mic_gain_db, system_gain_db: m.system_gain_db, headphones: m.duck_db <= 0.0, locked: st.locked, drift_ppm: st.drift_ppm as f32, latency_ms: st.slave_latency_ms as f32 }
                },
                system_audio: system_audio_record(&vm.system_audio),
            }
        }

        /// Reprend les sources et le mixage mémorisés (`dowzeNote.audio.sources`, `dowzeNote.audio.mix`).
        pub fn load_prefs(&mut self, store: &dyn LibraryStore) {
            let mut p = self.service.prefs().clone();
            if let Ok(Some(b)) = store.setting(PREF_SOURCES) {
                if let Some(c) = b.first() {
                    p.sources = sources_of(*c);
                }
            }
            if let Ok(Some(b)) = store.setting(PREF_MIX) {
                if let Ok((mic, sys, duck)) = serde_json::from_slice::<(f32, f32, f32)>(&b) {
                    p.mix.mic_gain_db = mic.clamp(-24.0, 24.0);
                    p.mix.system_gain_db = sys.clamp(-24.0, 24.0);
                    p.mix.duck_db = duck.clamp(0.0, 40.0);
                }
            }
            self.service.set_prefs(p);
        }

        /// Image de relecture pour le canevas de `ed` (note affichée) : contrôleur et image, ou
        /// `None` hors lecture.
        pub fn replay_frame(&mut self, ed: &EditorController) -> Option<nb_audio::replay::ReplayFrame> {
            if self.open != Some(ed.note_id) {
                return None;
            }
            self.service.replay_frame()
        }

        /// Relecture appliquée au canevas de `ed` (à chaque image, avant le rendu).
        #[cfg(feature = "canvas")]
        pub fn render_replay(&mut self, ed: &EditorController, canvas: &mut crate::canvas::CanvasView) {
            let frame = self.replay_frame(ed);
            let ctl = self.service.replay();
            canvas.apply_replay(ed, ctl.zip(frame.as_ref()));
        }

        /// Commande. `ed` : éditeur de la note affichée (nécessaire pour enregistrer, toucher,
        /// monter). Les événements produits sont appliqués aussitôt.
        pub fn apply<S: LibraryStore + NoteStore>(&mut self, cmd: AudioCommand, now_ms: i64, mut ed: Option<&mut EditorController>, store: &S) -> AudioReply {
            if let Some(e) = ed.as_deref() {
                self.focus(e, store);
            }
            let r = self.run(cmd, now_ms, ed.as_deref_mut(), store);
            let mut eds: Vec<&mut EditorController> = ed.into_iter().collect();
            self.process_events(now_ms, &mut eds, store);
            for e in eds {
                self.stamp(e, now_ms);
            }
            r
        }

        fn run<S: LibraryStore + NoteStore>(&mut self, cmd: AudioCommand, now_ms: i64, ed: Option<&mut EditorController>, store: &S) -> AudioReply {
            fn res<T>(r: nb_audio::Result<T>) -> AudioReply {
                match r {
                    Ok(_) => AudioReply::Ok,
                    Err(e) => AudioReply::Error { message: e.to_string() },
                }
            }
            fn ids(v: &[String]) -> Result<Vec<EntityId>, AudioReply> {
                v.iter()
                    .map(|s| {
                        parse_entity_key(s).ok_or(AudioReply::Error {
                            message: format!("{} ({s})", crate::i18n::t("editor-invalid-id")),
                        })
                    })
                    .collect()
            }
            let s = &mut self.service;
            match cmd {
                AudioCommand::Record => {
                    let Some(e) = ed else {
                        return AudioReply::Error {
                            message: crate::i18n::t("editor-no-open-note"),
                        };
                    };
                    if e.read_only {
                        return AudioReply::Error {
                            message: crate::i18n::t("editor-read-only"),
                        };
                    }
                    let r = s.start_recording(&id_of(e.note_id), now_ms);
                    e.set_audio_time(s.audio_time(&id_of(e.note_id), now_ms));
                    res(r)
                }
                AudioCommand::Stop => res(s.stop_recording(now_ms)),
                AudioCommand::Pause => res(s.pause_recording(now_ms)),
                AudioCommand::Resume => res(s.resume_recording(now_ms)),
                AudioCommand::SkipCountdown => res(s.skip_countdown(now_ms)),
                AudioCommand::SetCountdown { enabled } => {
                    let mut p = s.prefs().clone();
                    p.countdown_next = enabled;
                    s.set_prefs(p);
                    AudioReply::Ok
                }
                AudioCommand::ListInputs => match s.input_devices() {
                    Ok(v) => AudioReply::Inputs(
                        v.into_iter()
                            .map(|d| InputRecord {
                                id: d.id,
                                name: d.name,
                                is_default: d.is_default,
                            })
                            .collect(),
                    ),
                    Err(e) => AudioReply::Error { message: e.to_string() },
                },
                AudioCommand::SelectInput { device } => res(s.select_input(device)),
                AudioCommand::TogglePlayback => res(s.toggle_playback()),
                AudioCommand::PlayRecording { id } => match parse_entity_key(&id) {
                    Some(i) => res(s.play_recording(i)),
                    None => AudioReply::Error {
                        message: crate::i18n::t("editor-invalid-id"),
                    },
                },
                AudioCommand::Seek { ms } => res(s.seek(ms)),
                AudioCommand::Skip { delta_ms } => res(s.skip(delta_ms)),
                AudioCommand::Scrub { ms } => res(s.scrub(ms)),
                AudioCommand::SetSpeed { speed } => res(s.set_speed(speed)),
                AudioCommand::SetVoiceBoost { amount } => res(s.set_voice_boost(amount.clamp(0.0, 1.0))),
                AudioCommand::SetEq { gains } => {
                    let mut g = [0.0f32; 5];
                    for (d, v) in g.iter_mut().zip(gains) {
                        *d = v.clamp(-12.0, 12.0);
                    }
                    res(s.set_eq(g))
                }
                AudioCommand::TapEntity { id } => match parse_entity_key(&id).map(|i| s.tap_entity(i)) {
                    Some(Ok(seeked)) => AudioReply::Tapped { seeked },
                    Some(Err(e)) => AudioReply::Error { message: e.to_string() },
                    None => AudioReply::Error {
                        message: crate::i18n::t("editor-invalid-id"),
                    },
                },
                AudioCommand::TapChar { block, index } => {
                    let Some(e) = ed else {
                        return AudioReply::Error {
                            message: crate::i18n::t("editor-no-open-note"),
                        };
                    };
                    let Some(c) = parse_entity_key(&block)
                        .and_then(|b| e.note.state().text(b))
                        .and_then(|t| t.char_range(index as usize, index as usize + 1).first().copied())
                    else {
                        return AudioReply::Tapped { seeked: false };
                    };
                    match s.tap_char(c) {
                        Ok(seeked) => AudioReply::Tapped { seeked },
                        Err(e) => AudioReply::Error { message: e.to_string() },
                    }
                }
                AudioCommand::TapAt { x, y } => {
                    let Some(e) = ed else {
                        return AudioReply::Error {
                            message: crate::i18n::t("editor-no-open-note"),
                        };
                    };
                    let p = e.viewport.screen_to_doc(x, y);
                    let tol = 6.0 / e.viewport.zoom.max(0.05);
                    // Caractère d'un bloc de texte sous le point.
                    #[cfg(feature = "text")]
                    for id in e.entities_at(p, tol) {
                        if let Some(svc) = e.text_service.as_ref() {
                            if let Some(g) = svc.view_geometry(e, id) {
                                let i = g.hit(x, y);
                                if let Some(c) = e.note.state().text(id).and_then(|t| t.char_range(i, i + 1).first().copied()) {
                                    if s.tap_char(c).unwrap_or(false) {
                                        return AudioReply::Tapped { seeked: true };
                                    }
                                }
                            }
                        }
                    }
                    for id in e.entities_at(p, tol) {
                        if s.tap_entity(id).unwrap_or(false) {
                            return AudioReply::Tapped { seeked: true };
                        }
                    }
                    AudioReply::Tapped { seeked: false }
                }
                AudioCommand::Rename { id, name } => match parse_entity_key(&id) {
                    Some(i) => res(s.rename(i, &name)),
                    None => AudioReply::Error {
                        message: crate::i18n::t("editor-invalid-id"),
                    },
                },
                AudioCommand::Trim { id, from_ms, to_ms } => match parse_entity_key(&id) {
                    Some(i) => res(s.trim(i, from_ms, to_ms)),
                    None => AudioReply::Error {
                        message: crate::i18n::t("editor-invalid-id"),
                    },
                },
                AudioCommand::Split { id, at_ms } => match parse_entity_key(&id) {
                    Some(i) => res(s.split(i, at_ms)),
                    None => AudioReply::Error {
                        message: crate::i18n::t("editor-invalid-id"),
                    },
                },
                AudioCommand::Merge { ids: v, name } => match ids(&v) {
                    Ok(v) => {
                        let cache = self.assets.clone();
                        let open = |r: &RecordingInfo| -> nb_audio::Result<AudioReader> {
                            let bytes = lock(&cache).get(&r.asset.hash).cloned().ok_or_else(|| nb_audio::AudioError::InvalidArgument("audio absent".into()))?;
                            AudioReader::open_bytes(bytes.as_ref().clone(), &FormatHint::from_mime(&r.asset.mime_type))
                        };
                        res(self.service.merge(&v, &name, open))
                    }
                    Err(r) => r,
                },
                AudioCommand::Delete { ids: v } => match ids(&v) {
                    Ok(v) => res(s.delete(&v)),
                    Err(r) => r,
                },
                AudioCommand::Reorder { ids: v } => match ids(&v) {
                    Ok(v) => res(s.reorder(&v)),
                    Err(r) => r,
                },
                AudioCommand::Export { id, format } => {
                    let Some(i) = parse_entity_key(&id) else {
                        return AudioReply::Error {
                            message: crate::i18n::t("editor-invalid-id"),
                        };
                    };
                    let Some(info) = s.replay().and_then(|r| r.timeline().index_of(i).map(|k| (k, r.timeline().recordings[k].clone()))) else {
                        return AudioReply::Error {
                            message: crate::i18n::t("audio-unknown-recording"),
                        };
                    };
                    let (k, info) = info;
                    let bytes = lock(&self.assets).get(&info.asset.hash).cloned().or_else(|| store.asset(&info.asset.hash).ok().flatten().map(Arc::new));
                    let Some(bytes) = bytes else { return AudioReply::Error { message: crate::i18n::t("audio-unavailable") } };
                    let fmt = match format {
                        1 => nb_audio::edit::ExportFormat::Wav,
                        2 => nb_audio::edit::ExportFormat::M4a,
                        _ => nb_audio::edit::ExportFormat::Ogg,
                    };
                    let mut reader = match AudioReader::open_bytes(bytes.as_ref().clone(), &FormatHint::from_mime(&info.asset.mime_type)) {
                        Ok(r) => r,
                        Err(e) => return AudioReply::Error { message: e.to_string() },
                    };
                    match self.service.export(i, &mut reader, fmt) {
                        Ok(out) => {
                            let stem: String = info.display_name(k).chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { '_' }).collect();
                            let mime = match fmt {
                                nb_audio::edit::ExportFormat::Wav => "audio/wav",
                                nb_audio::edit::ExportFormat::M4a => "audio/mp4",
                                nb_audio::edit::ExportFormat::Ogg => "audio/ogg",
                            };
                            AudioReply::File(crate::formats::ExportFile {
                                file_name: format!("{}.{}", stem.trim(), fmt.extension()),
                                mime: mime.into(),
                                bytes: out,
                            })
                        }
                        Err(e) => AudioReply::Error { message: e.to_string() },
                    }
                }
                AudioCommand::SetSources { sources } => {
                    s.set_sources(sources_of(sources));
                    let _ = store.set_setting(PREF_SOURCES, &[sources.min(2)]);
                    AudioReply::Ok
                }
                AudioCommand::SetMix { mic_gain_db, system_gain_db, headphones } => {
                    let mut p = s.prefs().clone();
                    p.mix.mic_gain_db = mic_gain_db.clamp(-24.0, 24.0);
                    p.mix.system_gain_db = system_gain_db.clamp(-24.0, 24.0);
                    p.mix.duck_db = if headphones { 0.0 } else { nb_audio::capture::mix::MixConfig::default().duck_db };
                    let saved = (p.mix.mic_gain_db, p.mix.system_gain_db, p.mix.duck_db);
                    s.set_prefs(p);
                    let _ = store.set_setting(PREF_MIX, &serde_json::to_vec(&saved).unwrap_or_default());
                    AudioReply::Ok
                }
                AudioCommand::SystemAudioStatus => AudioReply::SystemAudio(system_audio_record(&s.system_audio_status())),
                AudioCommand::RequestSystemAudioPermission => AudioReply::SystemAudio(system_audio_record(&s.request_system_audio_permission())),
                AudioCommand::SetReplayHidden { hidden } => {
                    let mut p = s.prefs().clone();
                    p.replay_mode = if hidden { ReplayMode::Hide } else { ReplayMode::Dim };
                    s.set_prefs(p);
                    AudioReply::Ok
                }
                AudioCommand::Guard { action, note } => AudioReply::Guard(self.guard_code(action, note)),
                AudioCommand::Interruption { kind, should_resume, input } => {
                    let i = match kind {
                        0 => Interruption::Began,
                        1 => Interruption::Ended { should_resume },
                        2 => Interruption::RouteChanged { input },
                        3 => Interruption::MicMuted,
                        _ => Interruption::Backgrounded,
                    };
                    res(s.handle_interruption(i, now_ms))
                }
            }
        }
    }

    /// Applique `f` à la note `u` : dans l'éditeur ouvert s'il y en a un, sinon ouverte depuis le
    /// stockage le temps d'écrire ses nouvelles ops.
    fn with_note<S: LibraryStore + NoteStore>(u: Uuid, editors: &mut [&mut EditorController], store: &S, now_ms: i64, f: impl FnOnce(&mut Note)) -> bool {
        if let Some(ed) = editors.iter_mut().find(|e| e.note_id == u) {
            ed.note.set_time(now_ms);
            // Les ops audio forment leur propre étape (pas fondues dans un groupe de traits ouvert).
            ed.close_group();
            f(&mut ed.note);
            ed.audio_ops_applied();
            ed.flush(store);
            return true;
        }
        let site = store.allocate_site();
        let Ok(mut note) = store.open_note(u, site) else { return false };
        note.set_time(now_ms);
        let before = note.log().len();
        f(&mut note);
        let ops: Vec<Op> = note.log().iter().skip(before).filter(|o| o.id.site == site).cloned().collect();
        !ops.is_empty() && store.append_ops(u, ops).is_ok()
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::types::{PointerEvent, PointerKind, PointerPhase, PointerSample};
        use nb_model::ids::SiteId;

        const T0: i64 = 1_700_000_000_000;

        fn run(a: &mut AudioController, ed: &mut EditorController, store: &crate::store::Client, from: i64, to: i64) {
            let mut t = from;
            while t < to {
                t += 50;
                a.tick(t, &mut [ed], store);
            }
        }

        fn recordings(ed: &EditorController) -> Vec<RecordingInfo> {
            nb_audio::timeline::Timeline::from_state(ed.note.state()).recordings
        }

        /// Trait au stylet, horodaté sur l'horloge de l'hôte (ms Unix).
        fn stroke(a: &AudioController, ed: &mut EditorController, y: f32, t0: i64, ms: i64) {
            let n = 12;
            for i in 0..=n {
                let t = t0 + ms * i / n;
                a.stamp(ed, t);
                let ph = if i == 0 {
                    PointerPhase::Down
                } else if i == n {
                    PointerPhase::Up
                } else {
                    PointerPhase::Move
                };
                let s = PointerSample {
                    x: 100.0 + i as f32 * 10.0,
                    y,
                    t: t as f64,
                    pressure: 0.8,
                    kind: PointerKind::Pen,
                    ..Default::default()
                };
                ed.pointer(&PointerEvent::single(ph, s), t as f64);
            }
        }

        #[test]
        fn record_stamp_stop_commit_without_undo_then_play_and_edit() {
            let srv = crate::store::memory_server();
            let store = srv.client();
            let mut ed = EditorController::blank(SiteId(4));
            ed.resize(800.0, 1000.0);
            ed.toolbox.activate_kind(crate::toolbox::ToolKind::Pen);
            let mut a = AudioController::synthetic();
            let note = ed.note_id;
            // Enregistrer.
            assert_eq!(a.apply(AudioCommand::Record, T0, Some(&mut ed), &store), AudioReply::Ok);
            assert_eq!(a.record(Some(note)).recording_state, 2);
            assert!(!a.record(Some(note)).can_record);
            // Réservations pendant la capture.
            let AudioReply::Guard(g) = a.apply(AudioCommand::Guard { action: 2, note: None }, T0, None, &store) else {
                panic!()
            };
            assert!(g.confirm && !g.allowed);
            let AudioReply::Guard(g) = a.apply(AudioCommand::Guard { action: 1, note: Some(id_of(note)) }, T0, None, &store) else {
                panic!()
            };
            assert!(!g.allowed && !g.confirm && g.key == "cannotDeleteNoteWhileRecording");
            run(&mut a, &mut ed, &store, T0, T0 + 2_000);
            // Un trait pendant la capture : temps audio du poser, durée levée − poser.
            stroke(&a, &mut ed, 300.0, T0 + 2_000, 300);
            let (at, dur) = ed
                .note
                .log()
                .iter()
                .find_map(|o| match &o.payload {
                    Payload::CreateInk { props, .. } => Some((o.audio_time, props.audio_duration)),
                    _ => None,
                })
                .expect("trait");
            let at = at.expect("temps audio");
            assert!((at - (T0 + 2_000)).abs() <= 100, "{}", at - T0);
            assert_eq!(dur, Some(300));
            let ink = ed.note.state().live_entities().find(|e| matches!(e.body, nb_model::entities::EntityBody::Ink(_))).unwrap().id;
            run(&mut a, &mut ed, &store, T0 + 2_300, T0 + 5_000);
            let vm = a.record(Some(note));
            assert!(vm.elapsed_ms >= 4_800, "{}", vm.elapsed_ms);
            // Arrêter : asset rangé, op publiée sans entrée d'annulation, réservation libérée.
            assert_eq!(a.apply(AudioCommand::Stop, T0 + 5_000, Some(&mut ed), &store), AudioReply::Ok);
            let recs = recordings(&ed);
            assert_eq!(recs.len(), 1);
            assert!(store.asset(&recs[0].asset.hash).unwrap().is_some(), "asset dans nb-store");
            assert_eq!(a.record(Some(note)).recording_state, 0);
            assert!(a.take_notices().iter().any(|n| matches!(n, AudioNotice::Show(t) if t.key == "recordingStopped")));
            assert!(ed.can_undo());
            ed.undo();
            assert_eq!(recordings(&ed).len(), 1, "l'annulation retire le trait, pas l'enregistrement");
            ed.redo();
            // Persisté : relu depuis le stockage.
            let reread = NoteStore::open_note(&store, note, SiteId(9)).unwrap();
            assert_eq!(nb_audio::timeline::Timeline::from_state(reread.state()).recordings.len(), 1);
            // Lecture : la frise et la liste apparaissent.
            let vm = a.record(Some(note));
            assert!(vm.can_play);
            assert!((4_800..=5_200).contains(&vm.duration_ms), "{}", vm.duration_ms);
            assert_eq!(vm.recordings.len(), 1);
            assert_eq!(vm.segments.len(), 1);
            // Toucher le trait : saut à l'instant où il a été écrit, lecture.
            assert_eq!(
                a.apply(AudioCommand::TapEntity { id: entity_key(ink) }, T0 + 6_000, Some(&mut ed), &store),
                AudioReply::Tapped { seeked: true }
            );
            let vm = a.record(Some(note));
            assert_eq!(vm.playback_state, 1);
            assert!((1_900..=2_100).contains(&vm.position_ms), "{}", vm.position_ms);
            // Toucher un point de la vue (outil Main) au milieu du trait (x 100…220 px, y 300).
            assert_eq!(
                a.apply(AudioCommand::TapAt { x: 160.0, y: 300.0 }, T0 + 6_000, Some(&mut ed), &store),
                AudioReply::Tapped { seeked: true }
            );
            assert_eq!(
                a.apply(AudioCommand::TapAt { x: 700.0, y: 900.0 }, T0 + 6_000, Some(&mut ed), &store),
                AudioReply::Tapped { seeked: false }
            );
            // Relecture : avant le trait, il est futur (atténué) ; après, normal.
            a.apply(AudioCommand::Seek { ms: 500 }, T0, Some(&mut ed), &store);
            assert!(a.replay_frame(&ed).is_some());
            let st = a.service.replay().unwrap().entity_state(ink);
            assert!(st.opacity < 0.5, "{st:?}");
            a.apply(AudioCommand::Seek { ms: 4_000 }, T0, Some(&mut ed), &store);
            a.replay_frame(&ed);
            assert_eq!(a.service.replay().unwrap().entity_state(ink), nb_audio::replay::EntityReplayState::NORMAL);
            assert!(a.record(Some(note)).replay_active);
            // Sauts, glisser, vitesse, voix, égaliseur.
            a.apply(AudioCommand::Skip { delta_ms: -SKIP_MS }, T0, Some(&mut ed), &store);
            assert_eq!(a.record(Some(note)).position_ms, 0);
            a.apply(AudioCommand::Scrub { ms: Some(3_000) }, T0, Some(&mut ed), &store);
            assert_eq!(a.record(Some(note)).scrub_ms, Some(3_000));
            a.apply(AudioCommand::Scrub { ms: None }, T0, Some(&mut ed), &store);
            assert_eq!(a.record(Some(note)).position_ms, 3_000);
            a.apply(AudioCommand::SetSpeed { speed: 1.5 }, T0, Some(&mut ed), &store);
            a.apply(AudioCommand::SetVoiceBoost { amount: 0.4 }, T0, Some(&mut ed), &store);
            a.apply(
                AudioCommand::SetEq {
                    gains: vec![3.0, 0.0, 0.0, 0.0, -3.0],
                },
                T0,
                Some(&mut ed),
                &store,
            );
            let vm = a.record(Some(note));
            assert_eq!((vm.speed, vm.voice_boost, vm.eq[0], vm.eq[4]), (1.5, 0.4, 3.0, -3.0));
            assert_eq!(a.apply(AudioCommand::TogglePlayback, T0, Some(&mut ed), &store), AudioReply::Ok);
            assert_eq!(a.record(Some(note)).playback_state, 2);
            // Export WAV.
            let id = vm.recordings[0].id.clone();
            let AudioReply::File(f) = a.apply(AudioCommand::Export { id: id.clone(), format: 1 }, T0, Some(&mut ed), &store) else {
                panic!()
            };
            assert!(f.bytes.starts_with(b"RIFF") && f.file_name.ends_with(".wav"), "{}", f.file_name);
            // Montage : renommer, scinder, fusionner, rogner, supprimer (annulables).
            a.apply(AudioCommand::Rename { id: id.clone(), name: "Cours".into() }, T0, Some(&mut ed), &store);
            assert_eq!(a.record(Some(note)).recordings[0].name, "Cours");
            a.apply(AudioCommand::Split { id: id.clone(), at_ms: 2_500 }, T0, Some(&mut ed), &store);
            let vm = a.record(Some(note));
            assert_eq!(vm.recordings.len(), 2);
            let ids: Vec<String> = vm.recordings.iter().map(|r| r.id.clone()).collect();
            a.apply(
                AudioCommand::Reorder {
                    ids: ids.iter().rev().cloned().collect(),
                },
                T0,
                Some(&mut ed),
                &store,
            );
            assert_eq!(
                a.apply(
                    AudioCommand::Merge {
                        ids: ids.clone(),
                        name: "Cours".into()
                    },
                    T0,
                    Some(&mut ed),
                    &store
                ),
                AudioReply::Ok
            );
            assert_eq!(a.record(Some(note)).recordings.len(), 1);
            let id = a.record(Some(note)).recordings[0].id.clone();
            a.apply(
                AudioCommand::Trim {
                    id: id.clone(),
                    from_ms: 1_000,
                    to_ms: 4_000,
                },
                T0,
                Some(&mut ed),
                &store,
            );
            let d = a.record(Some(note)).duration_ms;
            assert!((2_900..=3_100).contains(&d), "{d}");
            a.apply(AudioCommand::Delete { ids: vec![id] }, T0, Some(&mut ed), &store);
            assert!(!a.record(Some(note)).can_play);
            assert!(a.take_notices().iter().any(|n| matches!(n, AudioNotice::Show(t) if t.key == "recordingHasBeenDeleted")));
            ed.undo();
            a.note_changed(&ed, &store);
            assert_eq!(a.record(Some(note)).recordings.len(), 1, "suppression annulée");
        }

        #[test]
        fn one_capture_in_the_app_and_recording_elsewhere() {
            let srv = crate::store::memory_server();
            let store = srv.client();
            let mut a = AudioController::synthetic();
            let mut n1 = EditorController::blank(SiteId(4));
            let mut n2 = EditorController::blank(SiteId(5));
            a.apply(AudioCommand::Record, T0, Some(&mut n1), &store);
            // Changer de note pendant la capture : permis, la pilule apparaît dans l'autre note.
            let AudioReply::Guard(g) = a.apply(AudioCommand::Guard { action: 0, note: None }, T0, None, &store) else {
                panic!()
            };
            assert!(g.allowed);
            a.focus(&n2, &store);
            let vm = a.record(Some(n2.note_id));
            assert_eq!(vm.recording_elsewhere, Some(id_of(n1.note_id)));
            assert!(!vm.can_record);
            assert!(matches!(a.apply(AudioCommand::Record, T0, Some(&mut n2), &store), AudioReply::Error { .. }));
            assert!(a.take_notices().iter().any(|n| matches!(n, AudioNotice::Show(t) if t.key == "recordingInProgressInAnotherNote")));
            // Ops de l'autre note : pas de temps audio.
            a.stamp(&mut n2, T0 + 100);
            assert_eq!(n2.audio_time, None);
            a.stamp(&mut n1, T0 + 100);
            assert!(n1.audio_time.is_some());
            // Arrêt depuis l'autre note : l'enregistrement va dans sa note (fermée → stockage).
            let mut t = T0;
            while t < T0 + 4_000 {
                t += 50;
                a.tick(t, &mut [&mut n2], &store);
            }
            a.apply(AudioCommand::Stop, T0 + 4_000, Some(&mut n2), &store);
            let reread = NoteStore::open_note(&store, n1.note_id, SiteId(9)).unwrap();
            assert_eq!(nb_audio::timeline::Timeline::from_state(reread.state()).recordings.len(), 1);
            assert!(recordings(&n2).is_empty());
        }

        /// Réunion : sources, mixage, permission du son système, vumètres séparés, mémorisés.
        #[test]
        fn meeting_sources_mix_and_system_permission() {
            use crate::api::{AppCore, Command, Reply};
            let mut core = AppCore::in_memory().unwrap();
            let f = nb_audio::capture::SyntheticFactory { system_permission: Some(nb_audio::capture::SystemAudioPermission::Denied), ..Default::default() };
            core.enable_audio(AudioController::with_factory(Box::new(f), Box::new(nb_audio::platform::NoKeepAwake)));
            let a = |core: &mut AppCore, cmd| match core.dispatch(Command::Audio { handle: None, cmd }) {
                Reply::Audio(r) => r,
                other => panic!("{other:?}"),
            };
            assert_eq!(a(&mut core, AudioCommand::SetSources { sources: 2 }), AudioReply::Ok);
            assert_eq!(a(&mut core, AudioCommand::SetMix { mic_gain_db: 3.0, system_gain_db: -6.0, headphones: true }), AudioReply::Ok);
            let vm = core.audio_record(None);
            assert_eq!(vm.sources, 2);
            assert_eq!((vm.mix.mic_gain_db, vm.mix.system_gain_db, vm.mix.headphones), (3.0, -6.0, true));
            let AudioReply::SystemAudio(st) = a(&mut core, AudioCommand::SystemAudioStatus) else { panic!() };
            assert_eq!(st.permission, 1, "refusée");
            assert!(matches!(a(&mut core, AudioCommand::RequestSystemAudioPermission), AudioReply::SystemAudio(_)));
            // Sans écouteurs : atténuation par défaut.
            a(&mut core, AudioCommand::SetMix { mic_gain_db: 0.0, system_gain_db: 0.0, headphones: false });
            assert!(!core.audio_record(None).mix.headphones);
            a(&mut core, AudioCommand::SetMix { mic_gain_db: 2.0, system_gain_db: 1.0, headphones: true });
            // Mémorisés : un nouveau service les reprend.
            core.enable_audio(AudioController::synthetic());
            let vm = core.audio_record(None);
            assert_eq!((vm.sources, vm.mix.mic_gain_db, vm.mix.headphones), (2, 2.0, true));

            // Capture « micro + ordinateur » sans permission : micro seul et notice.
            let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
            let Reply::Opened { handle } = core.dispatch(Command::OpenNote { id }) else { panic!() };
            let f = nb_audio::capture::SyntheticFactory { system_permission: Some(nb_audio::capture::SystemAudioPermission::Denied), ..Default::default() };
            core.enable_audio(AudioController::with_factory(Box::new(f), Box::new(nb_audio::platform::NoKeepAwake)));
            core.dispatch(Command::Audio { handle: Some(handle), cmd: AudioCommand::SetCountdown { enabled: false } });
            core.dispatch(Command::Audio { handle: Some(handle), cmd: AudioCommand::Record });
            let mut now = T0;
            for _ in 0..20 {
                now += 100;
                core.dispatch(Command::Tick { now_ms: now });
            }
            let vm = core.audio_record(Some(handle));
            assert_eq!(vm.recording_state, 2);
            assert!(vm.mic_level >= 0.0);
            assert!(core.take_audio_notices().iter().any(|n| matches!(n, AudioNotice::Show(t) if t.key == "errorRecordingNoSystemAudioTitle")), "notice son système");
            core.dispatch(Command::Audio { handle: Some(handle), cmd: AudioCommand::Stop });
        }

        #[test]
        fn interrupted_stream_recovered_at_startup_via_app_core() {
            let mut core = crate::api::AppCore::in_memory().unwrap();
            let crate::api::Reply::Created { id } = core.dispatch(crate::api::Command::CreateNote) else {
                panic!()
            };
            // Flux interrompu : 5 s écrites, jamais arrêté.
            let mut sess = nb_audio::session::RecordingSession::start(nb_audio::session::MemoryStream::default(), "lost", &id, T0, 48_000).unwrap();
            sess.push(&nb_audio::pcm::synthetic_voice(48_000, 48_000 * 5, 0.3), 1, T0 + 5_000).unwrap();
            let meta = sess.meta().clone();
            let bytes = sess.storage_mut().all.clone();
            let mut factory = nb_audio::capture::SyntheticFactory::default();
            factory.crashed.insert("lost".into(), (meta, bytes));
            core.enable_audio(AudioController::with_factory(Box::new(factory), Box::new(nb_audio::platform::NoKeepAwake)));
            assert!(core.take_audio_notices().iter().any(|n| matches!(n, AudioNotice::Show(t) if t.key == "recordingRecovered")));
            let crate::api::Reply::Opened { handle } = core.dispatch(crate::api::Command::OpenNote { id }) else {
                panic!()
            };
            let rec = core.editor(handle).unwrap().audio;
            assert!(rec.can_play);
            assert_eq!(rec.recordings.len(), 1);
            // Commandes audio par `AppCore::dispatch`.
            let r = core.dispatch(crate::api::Command::Audio {
                handle: Some(handle),
                cmd: AudioCommand::PlayRecording { id: rec.recordings[0].id.clone() },
            });
            assert_eq!(r, crate::api::Reply::Audio(AudioReply::Ok));
            assert_eq!(core.audio_record(Some(handle)).playback_state, 1);
            let r = core.dispatch(crate::api::Command::Audio {
                handle: None,
                cmd: AudioCommand::ListInputs,
            });
            assert!(matches!(r, crate::api::Reply::Audio(AudioReply::Inputs(v)) if v.len() == 1));
        }

        #[test]
        fn app_core_record_and_guard_delete() {
            let mut core = crate::api::AppCore::in_memory().unwrap();
            core.enable_audio(AudioController::synthetic());
            let crate::api::Reply::Created { id } = core.dispatch(crate::api::Command::CreateNote) else {
                panic!()
            };
            let crate::api::Reply::Opened { handle } = core.dispatch(crate::api::Command::OpenNote { id: id.clone() }) else {
                panic!()
            };
            let r = core.dispatch(crate::api::Command::Audio {
                handle: Some(handle),
                cmd: AudioCommand::Record,
            });
            assert_eq!(r, crate::api::Reply::Audio(AudioReply::Ok));
            assert_eq!(core.editor(handle).unwrap().audio.recording_state, 2);
            // Supprimer la note qui enregistre : refusé.
            assert!(matches!(core.dispatch(crate::api::Command::TrashNote { id }), crate::api::Reply::Error { .. }));
            core.dispatch(crate::api::Command::Audio {
                handle: None,
                cmd: AudioCommand::Stop,
            });
            assert_eq!(core.audio_record(Some(handle)).recording_state, 0);
        }
    }
}
