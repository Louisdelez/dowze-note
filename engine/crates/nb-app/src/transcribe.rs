//! Transcription des enregistrements (fonction `transcribe`, crate `nb-transcribe`) — écran 27.
//!
//! [`TranscribeController`] est le pendant d'`AudioController` pour la transcription :
//!
//! * commandes [`TranscribeCommand`] : lancer / annuler la transcription d'un enregistrement,
//!   langue (`auto` ou un des 100 codes), modèle, téléchargement / suppression de modèle,
//!   direct (début, fin), « Copier la transcription complète », aller au passage ;
//! * modèle de vue [`TranscriptViewRecord`] : une section par enregistrement (état,
//!   avancement, segments horodatés, **segment en cours pendant la relecture**), section en
//!   direct (texte stable + queue provisoire), langues, modèles et leur téléchargement ;
//! * persistance : chaque transcription est un réglage `transcript/<sha512 de l'audio>` du
//!   magasin (voir `nb_transcribe::persist`) ; export `.ntb` : [`write_ntb_with_transcripts`] ;
//! * recherche : à chaque transcription terminée, les segments sont indexés dans
//!   [`SearchService`] (clé `Transcript { recording, start_ms }`) ;
//!   [`TranscribeController::transcript_hits`] donne, pour une requête, l'instant du mot trouvé.
//!
//! Natif : whisper.cpp sur un fil de calcul (`nb_transcribe::service`), modèles téléchargés
//! dans `<cache>/whisper`. wasm : pas de moteur local ; les commandes répondent « indisponible »
//! et la coquille Web passe par le serveur (`api-serveur.md` §14), les transcriptions reçues
//! entrant par [`TranscribeController::insert_transcript`].

use std::collections::BTreeMap;

use nb_audio::timeline::{file_to_clip, Timeline};
use nb_model::ids::{EntityId, Uuid};
use nb_model::state::NoteState;
use nb_transcribe::live::LiveView;
use nb_transcribe::transcript::format_timestamp;
use nb_transcribe::{lang, models, persist, Transcript};

use crate::commands::{entity_key, parse_entity_key};

/// `nb-transcribe` réexporté (moteurs factices des coquilles, modèles).
pub use nb_transcribe;
use crate::search::SearchService;
use crate::store::LibraryStore;

/// Réglage : langue (`auto` ou code).
pub const PREF_LANGUAGE: &str = "dowzeNote.transcribe.language";
/// Réglage : modèle.
pub const PREF_MODEL: &str = "dowzeNote.transcribe.model";

/// Commande.
#[derive(Clone, Debug, PartialEq)]
pub enum TranscribeCommand {
    /// Transcrire un enregistrement (`"site:compteur"`).
    Start { recording: String },
    /// Annuler.
    Cancel { recording: String },
    /// Langue : `auto` ou un code (`fr`, `en`…).
    SetLanguage { code: String },
    /// Modèle (`base`, `small-q5_1`…).
    SetModel { id: String },
    /// Télécharger un modèle.
    DownloadModel { id: String },
    /// Interrompre un téléchargement (reprise possible).
    CancelDownload { id: String },
    /// Supprimer un modèle du cache.
    DeleteModel { id: String },
    /// Commencer le direct sur le flux en cours d'écriture (`<données>/audio-streams`) de la
    /// note ; `stream_dir` = dossier des flux de `nb-audio`.
    StartLive { stream_dir: String },
    /// Fin de l'enregistrement : `recording` = enregistrement validé (pour rattacher le texte).
    StopLive { recording: Option<String> },
    /// Copier tout (texte de toutes les sections).
    CopyAll,
    /// Aller au passage (`start_ms` = début du segment dans le fichier) → position de la frise.
    SeekTo { recording: String, file_ms: u64 },
}

/// Réponse.
#[derive(Clone, Debug, PartialEq)]
pub enum TranscribeReply {
    Ok,
    /// Texte à mettre dans le presse-papiers.
    Text(String),
    /// Position de lecture (ms de la frise) : la coquille envoie `AudioCommand::Seek`.
    Seek { timeline_ms: u64 },
    Error { message: String },
}

/// État d'une section : 0 rien, 1 en file, 2 téléchargement du modèle, 3 chargement,
/// 4 transcription, 5 prête, 6 aucune parole, 7 échec, 8 annulée.
pub mod section_state {
    pub const NONE: u8 = 0;
    pub const QUEUED: u8 = 1;
    pub const DOWNLOADING: u8 = 2;
    pub const LOADING: u8 = 3;
    pub const PROCESSING: u8 = 4;
    pub const READY: u8 = 5;
    pub const NO_SPEECH: u8 = 6;
    pub const FAILED: u8 = 7;
    pub const CANCELLED: u8 = 8;
}

/// Segment affiché.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TranscriptSegmentRecord {
    /// Début dans le fichier (ms) : à renvoyer dans `SeekTo`.
    pub file_ms: u64,
    /// Début dans l'enregistrement rogné (ms) et libellé `mm:ss`.
    pub clip_ms: u64,
    pub time_label: String,
    pub text: String,
    /// Segment en cours de lecture (surligné, maintenu centré).
    pub active: bool,
    /// Intervenant (`None` : étiquette masquée).
    pub speaker: Option<u32>,
}

/// Section d'un enregistrement.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TranscriptSectionRecord {
    pub recording: String,
    pub title: String,
    pub started_at: i64,
    pub state: u8,
    /// Avancement 0..1 (transcription ou téléchargement du modèle).
    pub progress: f32,
    pub language: String,
    pub error: String,
    pub segments: Vec<TranscriptSegmentRecord>,
}

/// Section en direct.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LiveRecord {
    /// Paragraphes stables (séparés d'une ligne vide).
    pub stable: String,
    /// Mots provisoires (effet machine à écrire).
    pub tail: String,
    pub language: String,
    /// Interrompu (« Transcription en direct interrompue »).
    pub incomplete: bool,
    pub error: String,
}

/// Modèle dans les réglages : 0 absent, 1 partiel, 2 téléchargement, 3 prêt, 4 échec.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ModelRecord {
    pub id: String,
    pub size_mb: u32,
    pub tier: u8,
    pub state: u8,
    pub progress: f32,
    pub selected: bool,
    pub error: String,
}

/// Langue proposée.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LanguageRecord {
    pub code: String,
    pub name: String,
}

/// Modèle de vue du panneau Transcriptions.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct TranscriptViewRecord {
    /// Moteur local disponible (sinon : serveur).
    pub local_engine: bool,
    pub sections: Vec<TranscriptSectionRecord>,
    pub live: Option<LiveRecord>,
    /// `auto` ou code.
    pub language: String,
    pub languages: Vec<LanguageRecord>,
    pub model: String,
    pub models: Vec<ModelRecord>,
    /// (section, segment) en cours de lecture.
    pub current: Option<(usize, usize)>,
}

/// Correspondance de recherche dans une transcription.
#[derive(Clone, Debug, PartialEq)]
pub struct TranscriptHit {
    pub recording: String,
    /// Instant du mot trouvé (ms du fichier) — `SeekTo`.
    pub file_ms: u64,
    pub text: String,
    pub highlight: (u32, u32),
}

#[derive(Clone, Debug, Default, PartialEq)]
struct JobView {
    state: u8,
    progress: f32,
    language: String,
    error: String,
    partial: Option<Transcript>,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct DownloadView {
    progress: f32,
    error: String,
    running: bool,
}

#[cfg(not(target_arch = "wasm32"))]
struct Live {
    session: nb_transcribe::live::LiveSession,
    view: LiveView,
    note: Uuid,
    error: String,
    recording: Option<(EntityId, String)>,
}

#[cfg(target_arch = "wasm32")]
struct Live {
    view: LiveView,
    note: Uuid,
    error: String,
}

/// Contrôleur de la transcription (un par application).
pub struct TranscribeController {
    #[cfg(not(target_arch = "wasm32"))]
    service: Option<nb_transcribe::service::TranscriptionService>,
    language: String,
    model: String,
    transcripts: BTreeMap<String, Transcript>,
    jobs: BTreeMap<String, JobView>,
    /// Audio → (note, enregistrement) pour l'indexation à la fin d'une tâche.
    owners: BTreeMap<String, Vec<(Uuid, EntityId)>>,
    downloads: BTreeMap<String, DownloadView>,
    live: Option<Live>,
    /// Prise PCM de `nb-audio` pour le prochain `StartLive` ([`TranscribeController::set_live_tap`]).
    #[cfg(not(target_arch = "wasm32"))]
    pending_tap: Option<nb_audio::tap::PcmTapReader>,
    /// Source du direct en cours : `true` = prise PCM, `false` = fichier Ogg seul.
    live_tap: bool,
    /// Notes dont une transcription après coup vient de se terminer (notification système).
    finished: Vec<Uuid>,
}

impl std::fmt::Debug for TranscribeController {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TranscribeController").field("language", &self.language).field("model", &self.model).field("transcripts", &self.transcripts.len()).finish_non_exhaustive()
    }
}

fn hash_of(r: &nb_audio::timeline::RecordingInfo) -> String {
    persist::hash_key(&r.asset.hash)
}

impl TranscribeController {
    fn base(store: &dyn LibraryStore) -> Self {
        let get = |k: &str| store.setting(k).ok().flatten().and_then(|v| String::from_utf8(v).ok());
        let language = get(PREF_LANGUAGE).filter(|l| lang::parse_setting(l).is_some() || l == lang::AUTO).unwrap_or_else(|| lang::AUTO.into());
        let model = get(PREF_MODEL).filter(|m| models::find(m).is_some()).unwrap_or_else(|| models::DEFAULT_BATCH_MODEL.into());
        TranscribeController {
            #[cfg(not(target_arch = "wasm32"))]
            service: None,
            language,
            model,
            transcripts: BTreeMap::new(),
            jobs: BTreeMap::new(),
            owners: BTreeMap::new(),
            downloads: BTreeMap::new(),
            live: None,
            #[cfg(not(target_arch = "wasm32"))]
            pending_tap: None,
            live_tap: false,
            finished: Vec::new(),
        }
    }

    /// Prise PCM pour le prochain `StartLive` (`AudioService::subscribe_pcm(
    /// nb_audio::tap::DEFAULT_TAP_CAPACITY)`) : ≈ 13 ms de latence au lieu de ≈ 690 ms par le
    /// fichier Ogg. `None` (pas de prise) : le direct suit le fichier Ogg seul.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn set_live_tap(&mut self, reader: Option<nb_audio::tap::PcmTapReader>) {
        self.pending_tap = reader;
    }

    /// Direct en cours pour `note`.
    pub fn live_active(&self, note: Uuid) -> bool {
        self.live.as_ref().is_some_and(|l| l.note == note)
    }

    /// Le direct en cours lit la prise PCM (sinon le fichier Ogg).
    pub fn live_uses_tap(&self) -> bool {
        self.live.is_some() && self.live_tap
    }

    /// Sans moteur local (Web, ou moteur indisponible) : vue, persistance, recherche.
    pub fn without_engine(store: &dyn LibraryStore) -> Self {
        Self::base(store)
    }

    /// whisper.cpp natif ; modèles et reprises dans `cache_dir` (cache de l'app).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn native(store: &dyn LibraryStore, cache_dir: &std::path::Path) -> Result<Self, String> {
        let factory = nb_transcribe::service::whisper_factory(nb_transcribe::whisper::WhisperOptions::default());
        Self::with_factory(store, cache_dir, factory)
    }

    /// Moteur fourni (tests : moteur factice).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_factory(store: &dyn LibraryStore, cache_dir: &std::path::Path, factory: nb_transcribe::service::RecognizerFactory) -> Result<Self, String> {
        let mut c = Self::base(store);
        c.service = Some(nb_transcribe::service::TranscriptionService::new(cache_dir, factory).map_err(|e| e.to_string())?);
        Ok(c)
    }

    /// Moteur local présent.
    pub fn has_local_engine(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.service.is_some()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    /// Transcription d'un audio (chargée depuis le magasin au besoin).
    pub fn transcript(&mut self, store: &dyn LibraryStore, hash: &str) -> Option<&Transcript> {
        let key = hash.to_ascii_lowercase();
        if !self.transcripts.contains_key(&key) {
            let t = store.setting(&persist::setting_key(&key)).ok().flatten().and_then(|b| Transcript::from_json(&b).ok())?;
            self.transcripts.insert(key.clone(), t);
        }
        self.transcripts.get(&key)
    }

    /// Range une transcription (moteur local, serveur, `.ntb` importé) et l'indexe pour les
    /// enregistrements de `note` qui utilisent cet audio.
    pub fn insert_transcript(&mut self, store: &dyn LibraryStore, search: &mut SearchService, note: Option<(Uuid, &NoteState)>, t: Transcript, now_ms: i64) {
        let key = t.audio_sha512.to_ascii_lowercase();
        let _ = store.set_setting(&persist::setting_key(&key), &t.to_json());
        if let Some((id, state)) = note {
            for r in Timeline::from_state(state).recordings.iter().filter(|r| hash_of(r) == key) {
                let parts = nb_transcribe::search::parts(r.id, &t, &r.kept);
                search.set_transcript(id, r.id, &parts, now_ms);
            }
        }
        for (id, rec) in self.owners.remove(&key).unwrap_or_default() {
            if note.is_none_or(|(n, _)| n != id) {
                let parts = nb_transcribe::search::parts(rec, &t, &[]);
                search.set_transcript(id, rec, &parts, now_ms);
            }
        }
        self.transcripts.insert(key, t);
    }

    /// Notes dont une transcription après coup s'est terminée depuis le dernier appel (la coquille
    /// peut l'annoncer par une notification système « Transcription terminée »).
    pub fn take_finished(&mut self) -> Vec<Uuid> {
        std::mem::take(&mut self.finished)
    }

    /// Exécute une commande. `note` = note affichée (identifiant, état).
    pub fn apply(&mut self, cmd: TranscribeCommand, store: &dyn LibraryStore, note: Option<(Uuid, &NoteState)>, now_ms: i64) -> TranscribeReply {
        let err = |m: &str| TranscribeReply::Error { message: m.to_string() };
        match cmd {
            TranscribeCommand::SetLanguage { code } => {
                let v = match lang::parse_setting(&code) {
                    Some(c) => c.to_string(),
                    None if code.is_empty() || code.eq_ignore_ascii_case(lang::AUTO) => lang::AUTO.to_string(),
                    None => return err(&crate::i18n::t("transcribe-unknown-language")),
                };
                let _ = store.set_setting(PREF_LANGUAGE, v.as_bytes());
                self.language = v;
                TranscribeReply::Ok
            }
            TranscribeCommand::SetModel { id } => {
                if models::find(&id).is_none() {
                    return err(&crate::i18n::t("transcribe-unknown-model"));
                }
                let _ = store.set_setting(PREF_MODEL, id.as_bytes());
                self.model = id;
                TranscribeReply::Ok
            }
            TranscribeCommand::CopyAll => {
                let Some((_, state)) = note else { return err(&crate::i18n::t("transcribe-no-note")) };
                let hashes: Vec<String> = Timeline::from_state(state).recordings.iter().map(hash_of).collect();
                let text: Vec<String> = hashes.iter().filter_map(|h| self.transcript(store, h).map(Transcript::full_text)).filter(|t| !t.is_empty()).collect();
                TranscribeReply::Text(text.join("\n\n"))
            }
            TranscribeCommand::SeekTo { recording, file_ms } => {
                let Some((_, state)) = note else { return err(&crate::i18n::t("transcribe-no-note")) };
                let Some(id) = parse_entity_key(&recording) else { return err(&crate::i18n::t("transcribe-unknown-recording")) };
                let tl = Timeline::from_state(state);
                match tl.index_of(id).and_then(|i| tl.time_of(i, file_ms)) {
                    Some((t, _)) => TranscribeReply::Seek { timeline_ms: t },
                    None => err(&crate::i18n::t("transcribe-cut-passage")),
                }
            }
            other => self.apply_engine(other, store, note, now_ms),
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn apply_engine(&mut self, _cmd: TranscribeCommand, _store: &dyn LibraryStore, _note: Option<(Uuid, &NoteState)>, _now_ms: i64) -> TranscribeReply {
        TranscribeReply::Error { message: crate::i18n::t("transcribe-local-unavailable-web") }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn apply_engine(&mut self, cmd: TranscribeCommand, store: &dyn LibraryStore, note: Option<(Uuid, &NoteState)>, now_ms: i64) -> TranscribeReply {
        use nb_transcribe::service::{AudioInput, JobRequest};
        let err = |m: String| TranscribeReply::Error { message: m };
        let Some(service) = self.service.as_mut() else { return err(crate::i18n::t("transcribe-local-unavailable")) };
        match cmd {
            TranscribeCommand::Start { recording } => {
                let Some((note_id, state)) = note else { return err(crate::i18n::t("transcribe-no-note")) };
                let Some(id) = parse_entity_key(&recording) else { return err(crate::i18n::t("transcribe-unknown-recording")) };
                let tl = Timeline::from_state(state);
                let Some(r) = tl.recordings.iter().find(|r| r.id == id) else { return err(crate::i18n::t("transcribe-unknown-recording")) };
                let key = hash_of(r);
                let Ok(Some(bytes)) = store.asset(&r.asset.hash) else { return err(crate::i18n::t("transcribe-audio-missing")) };
                let mime = if r.asset.mime_type.is_empty() { nb_audio::ogg::MIME_OGG_OPUS.to_string() } else { r.asset.mime_type.clone() };
                self.owners.entry(key.clone()).or_default().push((note_id, id));
                let language = lang::parse_setting(&self.language).map(String::from);
                if service.start(JobRequest { key: key.clone(), audio: AudioInput::Bytes { bytes, mime }, model: self.model.clone(), language, now_ms }) {
                    self.jobs.insert(key, JobView { state: section_state::QUEUED, ..Default::default() });
                }
                TranscribeReply::Ok
            }
            TranscribeCommand::Cancel { recording } => {
                let Some((_, state)) = note else { return err(crate::i18n::t("transcribe-no-note")) };
                let Some(id) = parse_entity_key(&recording) else { return err(crate::i18n::t("transcribe-unknown-recording")) };
                if let Some(r) = Timeline::from_state(state).recordings.iter().find(|r| r.id == id) {
                    service.cancel(&hash_of(r));
                }
                TranscribeReply::Ok
            }
            TranscribeCommand::DownloadModel { id } => match service.download_model(&id) {
                Ok(()) => {
                    self.downloads.insert(id, DownloadView { running: true, ..Default::default() });
                    TranscribeReply::Ok
                }
                Err(e) => err(e.to_string()),
            },
            TranscribeCommand::CancelDownload { id } => {
                service.cancel_download(&id);
                if let Some(d) = self.downloads.get_mut(&id) {
                    d.running = false;
                }
                TranscribeReply::Ok
            }
            TranscribeCommand::DeleteModel { id } => match service.delete_model(&id) {
                Ok(()) => {
                    self.downloads.remove(&id);
                    TranscribeReply::Ok
                }
                Err(e) => err(e.to_string()),
            },
            TranscribeCommand::StartLive { stream_dir } => {
                let Some((note_id, _)) = note else { return err(crate::i18n::t("transcribe-no-note")) };
                // Fichier Ogg du flux en cours d'écriture (secours de la prise, ou source seule).
                let note_key = crate::types::id_of(note_id);
                let ogg = (!stream_dir.is_empty())
                    .then(|| nb_audio::store::FileStreamStore::new(&stream_dir).ok())
                    .flatten()
                    .and_then(|streams| streams.list().ok().and_then(|l| l.into_iter().rev().find(|m| !m.closed && m.note_id == note_key)).map(|m| streams.audio_path(&m.id)));
                if ogg.is_none() && self.pending_tap.is_none() {
                    return err(crate::i18n::t("transcribe-not-recording"));
                }
                let live_model = if service.model_status(&self.model) == nb_transcribe::download::ModelStatus::Ready { self.model.clone() } else { models::DEFAULT_LIVE_MODEL.to_string() };
                let rec = match service.live_recognizer(&live_model) {
                    Ok(r) => r,
                    Err(e) => return err(e.to_string()),
                };
                let opts = nb_transcribe::live::LiveOptions { language: lang::parse_setting(&self.language).map(String::from), ..Default::default() };
                // Prise PCM si la coquille l'a fournie (latence ≈ 13 ms), le fichier Ogg du flux
                // en secours ; sinon le fichier seul.
                let (source, tap) = match (self.pending_tap.take(), ogg) {
                    (Some(reader), fallback) => (nb_transcribe::live::LiveSource::Tap { reader, fallback }, true),
                    (None, Some(ogg)) => (nb_transcribe::live::LiveSource::OggFile(ogg), false),
                    (None, None) => unreachable!("vérifié plus haut"),
                };
                self.live_tap = tap;
                let session = nb_transcribe::live::LiveSession::start(rec, opts, source);
                self.live = Some(Live { session, view: LiveView::default(), note: note_id, error: String::new(), recording: None });
                TranscribeReply::Ok
            }
            TranscribeCommand::StopLive { recording } => {
                let Some(live) = self.live.as_mut() else { return TranscribeReply::Ok };
                let rec = recording.and_then(|k| parse_entity_key(&k)).and_then(|id| {
                    let (_, state) = note?;
                    Timeline::from_state(state).recordings.iter().find(|r| r.id == id).map(|r| (id, hash_of(r)))
                });
                match &rec {
                    Some((_, hash)) => live.session.finish(hash, now_ms),
                    None => live.session.cancel(),
                }
                live.recording = rec;
                TranscribeReply::Ok
            }
            _ => TranscribeReply::Ok,
        }
    }

    /// À chaque tour d'horloge (≈ 4 fois par seconde) : événements des tâches, des
    /// téléchargements et du direct. Renvoie vrai si la vue a changé.
    pub fn tick(&mut self, store: &dyn LibraryStore, search: &mut SearchService, note: Option<(Uuid, &NoteState)>, now_ms: i64) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            use nb_transcribe::service::{JobPhase, ServiceEvent};
            let events = self.service.as_ref().map(|s| s.poll()).unwrap_or_default();
            let changed = !events.is_empty();
            for e in events {
                match e {
                    ServiceEvent::Phase { key, phase } => {
                        let j = self.jobs.entry(key).or_default();
                        (j.state, j.progress) = match phase {
                            JobPhase::Queued => (section_state::QUEUED, 0.0),
                            JobPhase::DownloadingModel(p) => (section_state::DOWNLOADING, p.fraction()),
                            JobPhase::LoadingModel => (section_state::LOADING, 0.0),
                            JobPhase::Transcribing(f) => (section_state::PROCESSING, f),
                        };
                    }
                    ServiceEvent::Language { key, language } => self.jobs.entry(key).or_default().language = language,
                    ServiceEvent::Partial { key, transcript } => self.jobs.entry(key).or_default().partial = Some(transcript),
                    ServiceEvent::Done { key, transcript } => {
                        self.jobs.remove(&key);
                        let k = transcript.audio_sha512.to_ascii_lowercase();
                        let mut ids: Vec<Uuid> = self.owners.get(&k).map(|v| v.iter().map(|(n, _)| *n).collect()).unwrap_or_default();
                        if let Some((id, state)) = note {
                            if !ids.contains(&id) && Timeline::from_state(state).recordings.iter().any(|r| hash_of(r) == k) {
                                ids.push(id);
                            }
                        }
                        for id in ids {
                            if !self.finished.contains(&id) {
                                self.finished.push(id);
                            }
                        }
                        self.insert_transcript(store, search, note, transcript, now_ms);
                    }
                    ServiceEvent::Failed { key, error } => {
                        let j = self.jobs.entry(key).or_default();
                        j.state = section_state::FAILED;
                        j.error = error.to_string();
                    }
                    ServiceEvent::Cancelled { key } => {
                        self.jobs.insert(key, JobView { state: section_state::CANCELLED, ..Default::default() });
                    }
                    ServiceEvent::ModelDownload { model, progress } => {
                        let d = self.downloads.entry(model).or_default();
                        d.progress = progress.fraction();
                        d.running = !progress.verified;
                    }
                    ServiceEvent::ModelReady { model } => {
                        self.downloads.remove(&model);
                    }
                    ServiceEvent::ModelFailed { model, error } => {
                        let d = self.downloads.entry(model).or_default();
                        d.running = false;
                        d.error = if error == nb_transcribe::TranscribeError::Cancelled { String::new() } else { error.to_string() };
                    }
                }
            }
            let mut live_changed = false;
            let mut done: Option<Transcript> = None;
            if let Some(live) = self.live.as_mut() {
                for ev in live.session.poll() {
                    live_changed = true;
                    match ev {
                        nb_transcribe::live::LiveEvent::Update(up) => live.view.apply(&up),
                        nb_transcribe::live::LiveEvent::Stats(_) => live_changed = false,
                        nb_transcribe::live::LiveEvent::Finished(r) => {
                            match r {
                                Ok(t) => done = Some(t),
                                Err(nb_transcribe::TranscribeError::Cancelled) => {}
                                Err(e) => {
                                    live.view.incomplete = true;
                                    live.error = e.to_string();
                                }
                            }
                        }
                    }
                }
            }
            if let Some(t) = done {
                // Le texte du direct devient la transcription de l'enregistrement, puis une
                // transcription après coup (meilleure) le remplace.
                let rec = self.live.as_ref().and_then(|l| l.recording.clone());
                let live_note = self.live.as_ref().map(|l| l.note);
                self.live = None;
                if !t.is_empty() {
                    let n = note.filter(|(id, _)| Some(*id) == live_note);
                    if let Some((rid, _)) = &rec {
                        if let Some(nid) = live_note {
                            self.owners.entry(t.audio_sha512.clone()).or_default().push((nid, *rid));
                        }
                    }
                    self.insert_transcript(store, search, n, t, now_ms);
                }
                if let Some((rid, _)) = rec {
                    let _ = self.apply(TranscribeCommand::Start { recording: entity_key(rid) }, store, note, now_ms);
                }
            }
            changed || live_changed
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (store, search, note, now_ms);
            false
        }
    }

    /// Modèle de vue. `playback_ms` = position de lecture sur la frise (relecture).
    pub fn view(&mut self, store: &dyn LibraryStore, note: Option<(Uuid, &NoteState)>, playback_ms: Option<u64>) -> TranscriptViewRecord {
        let mut v = TranscriptViewRecord {
            local_engine: self.has_local_engine(),
            language: self.language.clone(),
            languages: std::iter::once(LanguageRecord { code: lang::AUTO.into(), name: crate::i18n::t("transcribe-auto-detect") })
                .chain(lang::LANGUAGES.iter().map(|l| LanguageRecord { code: l.code.into(), name: l.name.into() }))
                .collect(),
            model: self.model.clone(),
            models: self.model_records(),
            ..Default::default()
        };
        if let Some((id, state)) = note {
            let tl = Timeline::from_state(state);
            let playing = playback_ms.and_then(|t| tl.locate(t));
            for (i, r) in tl.recordings.iter().enumerate() {
                let key = hash_of(r);
                let mut sec = TranscriptSectionRecord { recording: entity_key(r.id), title: r.display_name(i), started_at: r.start_time, ..Default::default() };
                let job = self.jobs.get(&key).cloned();
                let t = self.transcript(store, &key).cloned().or_else(|| job.as_ref().and_then(|j| j.partial.clone()));
                if let Some(j) = &job {
                    sec.state = j.state;
                    sec.progress = j.progress;
                    sec.error = j.error.clone();
                    sec.language = j.language.clone();
                }
                if let Some(t) = &t {
                    if job.is_none() {
                        sec.state = if t.is_empty() { section_state::NO_SPEECH } else { section_state::READY };
                        sec.progress = 1.0;
                    }
                    sec.language = t.language.clone();
                    let active = playing.filter(|l| l.recording == i).and_then(|l| t.segment_at(l.file_ms));
                    for (si, s) in t.segments.iter().enumerate() {
                        let Some((clip, kept)) = file_to_clip(&r.kept, s.start_ms) else { continue };
                        let in_kept = kept || r.kept.iter().any(|k| s.start_ms < k.end_ms && s.end_ms > k.start_ms);
                        if !in_kept {
                            continue;
                        }
                        if active == Some(si) {
                            v.current = Some((v.sections.len(), sec.segments.len()));
                        }
                        sec.segments.push(TranscriptSegmentRecord { file_ms: s.start_ms, clip_ms: clip, time_label: format_timestamp(clip), text: s.text.clone(), active: active == Some(si), speaker: s.speaker });
                    }
                }
                v.sections.push(sec);
            }
            if let Some(live) = self.live.as_ref().filter(|l| l.note == id) {
                v.live = Some(LiveRecord { stable: live.view.stable_text(), tail: live.view.tail_text(), language: live.view.language.clone(), incomplete: live.view.incomplete, error: live.error.clone() });
            }
        }
        v
    }

    fn model_records(&self) -> Vec<ModelRecord> {
        models::selectable()
            .map(|m| {
                let mut r = ModelRecord { id: m.id.into(), size_mb: m.size_mb(), tier: m.tier, selected: m.id == self.model, ..Default::default() };
                #[cfg(not(target_arch = "wasm32"))]
                if let Some(s) = self.service.as_ref() {
                    use nb_transcribe::download::ModelStatus;
                    match s.model_status(m.id) {
                        ModelStatus::Ready => {
                            r.state = 3;
                            r.progress = 1.0;
                        }
                        ModelStatus::Partial(n) => {
                            r.state = 1;
                            r.progress = n as f32 / m.size as f32;
                        }
                        ModelStatus::Absent => {}
                    }
                }
                if let Some(d) = self.downloads.get(m.id) {
                    if d.running {
                        r.state = 2;
                        r.progress = d.progress;
                    } else if !d.error.is_empty() {
                        r.state = 4;
                        r.error = d.error.clone();
                    }
                }
                r
            })
            .collect()
    }

    /// Correspondances d'une requête dans les transcriptions d'une note, avec l'instant du mot
    /// (pour « clic = lecture à cet instant »).
    pub fn transcript_hits(&mut self, store: &dyn LibraryStore, search: &SearchService, note: Uuid, state: &NoteState, query: &str) -> Vec<TranscriptHit> {
        let Some(doc) = search.doc(note) else { return Vec::new() };
        let q = nb_search::Query::parse(query);
        let tl = Timeline::from_state(state);
        let mut out = Vec::new();
        for h in nb_search::query::find_all(doc, &q) {
            let nb_search::SegmentKey::Transcript { recording, start_ms } = h.key else { continue };
            let Some(r) = tl.recordings.iter().find(|r| r.id == recording) else { continue };
            let key = hash_of(r);
            let Some(t) = self.transcript(store, &key) else { continue };
            let file_ms = nb_transcribe::search::seek_for_hit(t, start_ms, h.range.start).unwrap_or(start_ms);
            let text = t.segments.iter().find(|s| s.start_ms == start_ms).map(|s| s.text.clone()).unwrap_or_default();
            out.push(TranscriptHit { recording: entity_key(recording), file_ms, text, highlight: (h.range.start as u32, h.range.end as u32) });
        }
        out
    }

    /// Transcriptions des enregistrements de la note (export `.ntb`).
    pub fn transcripts_for(&mut self, store: &dyn LibraryStore, state: &NoteState) -> Vec<Transcript> {
        let hashes: Vec<String> = Timeline::from_state(state).recordings.iter().map(hash_of).collect();
        hashes.iter().filter_map(|h| self.transcript(store, h).cloned()).collect()
    }
}

/// Dernier enregistrement de la note (`"site:compteur"`) : celui que `StopLive` rattache.
pub fn latest_recording(state: &NoteState) -> Option<String> {
    Timeline::from_state(state).recordings.iter().max_by_key(|r| r.start_time).map(|r| entity_key(r.id))
}

/// Export `.ntb` avec les assets audio et les transcriptions (`transcripts/<sha512>.json`).
pub fn write_ntb_with_transcripts(note: &nb_model::note::Note, thumbnail: Option<Vec<u8>>, audio_assets: Vec<Vec<u8>>, transcripts: &[Transcript]) -> Result<Vec<u8>, String> {
    let bytes = crate::ntb::write_ntb(note, thumbnail)?;
    let mut f = nb_ntb::read(&bytes).map_err(|e| format!("{e:?}"))?;
    for a in audio_assets {
        f.add_asset(a);
    }
    persist::attach_to_ntb(&mut f, transcripts);
    nb_ntb::write(&f).map_err(|e| format!("{} ({e:?})", crate::i18n::t("export-ntb-failed")))
}

/// Transcriptions contenues dans un `.ntb` (à ranger après l'import par `insert_transcript`).
pub fn read_ntb_transcripts(bytes: &[u8]) -> Vec<Transcript> {
    nb_ntb::read(bytes).map(|f| persist::from_ntb(&f).into_values().collect()).unwrap_or_default()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use nb_model::values::AssetMeta;
    use nb_transcribe::recognizer::{RecognizeRequest, Recognition, Recognizer};
    use nb_transcribe::transcript::{Segment, Word};
    use std::sync::Arc;

    const WORDS: [&str; 5] = ["chlorophylle", "glucose", "atmosphère", "photosynthèse", "feuilles"];

    /// Moteur factice : un mot par seconde d'audio.
    struct Fake;
    impl Recognizer for Fake {
        fn model_id(&self) -> &str {
            "tiny"
        }
        fn recognize(&mut self, req: &RecognizeRequest<'_>, _p: &mut dyn FnMut(f32)) -> nb_transcribe::Result<Recognition> {
            let secs = req.pcm.len() as u64 / 16_000;
            let words: Vec<Word> = (0..secs).map(|i| Word { text: WORDS[((req.offset_ms / 1000 + i) as usize) % WORDS.len()].to_string(), start_ms: req.offset_ms + i * 1000, end_ms: req.offset_ms + i * 1000 + 600, p: 1.0 }).collect();
            Ok(Recognition { language: "fr".into(), segments: words.into_iter().filter_map(|w| Segment::from_words(vec![w], true)).collect() })
        }
        fn detect_language(&mut self, _pcm: &[f32]) -> nb_transcribe::Result<(String, f32)> {
            Ok(("fr".into(), 1.0))
        }
    }

    fn wav_bytes(secs: usize) -> Vec<u8> {
        nb_audio::container::wav_bytes(&nb_audio::pcm::synthetic_voice(48_000, 48_000 * secs, 0.3), 48_000)
    }

    #[test]
    fn start_job_view_search_seek_and_ntb() {
        let srv = crate::store::memory_server();
        let client = srv.client();
        let store: &dyn LibraryStore = &client;
        let dir = tempfile_dir();
        // Modèle « tiny » factice adopté dans le cache (le moteur factice ne le lit pas).
        let factory: nb_transcribe::service::RecognizerFactory = Arc::new(|_, _| Ok(Box::new(Fake) as Box<dyn Recognizer>));
        let mut c = TranscribeController::with_factory(store, &dir, factory).unwrap();
        mark_ready(&dir, "tiny");
        assert_eq!(c.apply(TranscribeCommand::SetModel { id: "tiny".into() }, store, None, 0), TranscribeReply::Ok);
        assert_eq!(c.apply(TranscribeCommand::SetLanguage { code: "fr".into() }, store, None, 0), TranscribeReply::Ok);

        // Note avec un enregistrement de 5 s.
        let audio = wav_bytes(5);
        let hash = store.put_asset(&audio, "audio/wav").unwrap();
        let mut ed = crate::EditorController::blank(nb_model::ids::SiteId(3));
        let asset = AssetMeta { hash, file_name: "a.wav".into(), mime_type: "audio/wav".into(), file_size: audio.len() as u64 };
        let props = nb_model::entities::RecordingProps { asset, start_time: 1_000, end_time: 6_000, name: String::new(), segments: Vec::new(), z: None };
        ed.note.commit(nb_model::op::Payload::CreateRecording(Box::new(props)));
        let note_id = ed.note_id;
        let rec = Timeline::from_state(ed.note.state()).recordings[0].id;
        let mut search = SearchService::default();

        let r = c.apply(TranscribeCommand::Start { recording: entity_key(rec) }, store, Some((note_id, ed.note.state())), 10);
        assert_eq!(r, TranscribeReply::Ok);
        let t0 = std::time::Instant::now();
        loop {
            c.tick(store, &mut search, Some((note_id, ed.note.state())), 20);
            let v = c.view(store, Some((note_id, ed.note.state())), Some(2_100));
            if v.sections[0].state == section_state::READY {
                assert_eq!(v.sections[0].segments.len(), 5);
                assert_eq!(v.sections[0].segments[2].time_label, "00:02");
                assert_eq!(v.current, Some((0, 2)), "segment en cours pendant la relecture");
                break;
            }
            assert!(t0.elapsed().as_secs() < 20, "{:?}", v.sections[0]);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // Persistée dans le magasin.
        assert!(store.setting(&persist::setting_key(&persist::hash_key(&hash))).unwrap().is_some());
        // Recherche → instant du mot → position de la frise.
        let hits = c.transcript_hits(store, &search, note_id, ed.note.state(), "photosynthèse");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].file_ms, 3_000);
        let lib_hits = search.search("photosynthèse", 10, |_| true);
        assert_eq!(lib_hits.len(), 1);
        assert_eq!(c.apply(TranscribeCommand::SeekTo { recording: hits[0].recording.clone(), file_ms: hits[0].file_ms }, store, Some((note_id, ed.note.state())), 0), TranscribeReply::Seek { timeline_ms: 3_000 });
        let TranscribeReply::Text(all) = c.apply(TranscribeCommand::CopyAll, store, Some((note_id, ed.note.state())), 0) else { panic!() };
        assert!(all.starts_with("chlorophylle\nglucose"), "{all}");

        // `.ntb` : la transcription fait l'aller-retour.
        let ts = c.transcripts_for(store, ed.note.state());
        let bytes = write_ntb_with_transcripts(&ed.note, None, vec![audio], &ts).unwrap();
        let back = read_ntb_transcripts(&bytes);
        assert_eq!(back, ts);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Les mêmes opérations par `AppCore::dispatch` (coquilles iOS et Web) : après coup, vue,
    /// recherche → frise, copier ; direct automatique sur la prise PCM pendant la capture.
    #[test]
    fn app_core_transcribe_commands_and_live_tap() {
        use crate::api::{AppCore, Command, Reply};
        let mut core = AppCore::in_memory().unwrap();
        let dir = tempfile_dir();
        let factory: nb_transcribe::service::RecognizerFactory = Arc::new(|_, _| Ok(Box::new(Fake) as Box<dyn Recognizer>));
        let c = TranscribeController::with_factory(&core.lib.store, &dir, factory).unwrap();
        mark_ready(&dir, "tiny");
        core.enable_transcribe(c, None);
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        let Reply::Opened { handle } = core.dispatch(Command::OpenNote { id }) else { panic!() };
        let t = |core: &mut AppCore, cmd| match core.dispatch(Command::Transcribe { handle: Some(handle), cmd }) {
            Reply::Transcribe(r) => r,
            other => panic!("{other:?}"),
        };
        assert_eq!(t(&mut core, TranscribeCommand::SetModel { id: "tiny".into() }), TranscribeReply::Ok);
        assert_eq!(t(&mut core, TranscribeCommand::SetLanguage { code: "auto".into() }), TranscribeReply::Ok);
        assert!(matches!(t(&mut core, TranscribeCommand::SetLanguage { code: "xx-inconnu".into() }), TranscribeReply::Error { .. }));
        assert_eq!(core.transcript_record(Some(handle)).language, "auto");

        // Enregistrement de 5 s dans la note.
        let audio = wav_bytes(5);
        let hash = core.lib.store.put_asset(&audio, "audio/wav").unwrap();
        let asset = AssetMeta { hash, file_name: "a.wav".into(), mime_type: "audio/wav".into(), file_size: audio.len() as u64 };
        let props = nb_model::entities::RecordingProps { asset, start_time: 1_000, end_time: 6_000, name: String::new(), segments: Vec::new(), z: None };
        let ed = core.editors.get_mut(&handle).unwrap();
        ed.note.commit(nb_model::op::Payload::CreateRecording(Box::new(props)));
        let rec = entity_key(Timeline::from_state(ed.note.state()).recordings[0].id);
        assert_eq!(t(&mut core, TranscribeCommand::Start { recording: rec.clone() }), TranscribeReply::Ok);
        let t0 = std::time::Instant::now();
        let mut now = 1_000;
        loop {
            now += 50;
            core.dispatch(Command::Tick { now_ms: now });
            let v = core.transcript_record(Some(handle));
            if v.sections[0].state == section_state::READY {
                assert_eq!(v.sections[0].segments.len(), 5);
                break;
            }
            assert!(t0.elapsed().as_secs() < 20, "{:?}", v.sections[0]);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let Reply::TranscriptHits(hits) = core.dispatch(Command::TranscriptHits { handle, query: "photosynthèse".into() }) else { panic!() };
        assert_eq!(hits.len(), 1);
        assert_eq!((hits[0].file_ms, hits[0].timeline_ms), (3_000, Some(3_000)));
        assert_eq!(t(&mut core, TranscribeCommand::SeekTo { recording: rec, file_ms: 3_000 }), TranscribeReply::Seek { timeline_ms: 3_000 });
        assert!(matches!(t(&mut core, TranscribeCommand::CopyAll), TranscribeReply::Text(s) if s.contains("photosynthèse")));
        assert_eq!(t(&mut core, TranscribeCommand::CancelDownload { id: "base".into() }), TranscribeReply::Ok);

        // Direct automatique : capture synthétique, prise PCM, arrêt → texte rattaché. Les
        // commandes audio datent de l'horloge murale : les tours aussi.
        now = crate::now_ms();
        core.enable_audio(crate::audio::AudioController::synthetic());
        assert_eq!(core.dispatch(Command::SetLiveCaptions { enabled: true }), Reply::Ok);
        let r = core.dispatch(Command::Audio { handle: Some(handle), cmd: crate::audio::AudioCommand::SetCountdown { enabled: false } });
        assert!(matches!(r, Reply::Audio(crate::audio::AudioReply::Ok)), "{r:?}");
        let r = core.dispatch(Command::Audio { handle: Some(handle), cmd: crate::audio::AudioCommand::Record });
        assert!(matches!(r, Reply::Audio(crate::audio::AudioReply::Ok)), "{r:?}");
        let mut saw_live = false;
        for _ in 0..40 {
            now += 100;
            core.dispatch(Command::Tick { now_ms: now });
            std::thread::sleep(std::time::Duration::from_millis(25));
            if core.transcript_record(Some(handle)).live.is_some() {
                saw_live = true;
            }
        }
        assert!(saw_live, "le direct démarre avec la capture");
        assert!(core.transcribe.as_ref().unwrap().live_uses_tap(), "le direct lit la prise PCM");
        let r = core.dispatch(Command::Audio { handle: Some(handle), cmd: crate::audio::AudioCommand::Stop });
        assert!(matches!(r, Reply::Audio(crate::audio::AudioReply::Ok)), "{r:?}");
        let t1 = std::time::Instant::now();
        while Timeline::from_state(core.editors[&handle].note.state()).recordings.len() < 2 || core.audio_record(Some(handle)).recording_state != 0 {
            now += 100;
            core.dispatch(Command::Tick { now_ms: now });
            std::thread::sleep(std::time::Duration::from_millis(10));
            assert!(t1.elapsed().as_secs() < 10, "enregistrement validé : {:?}", core.audio_record(Some(handle)).recording_state);
        }
        // Fin du direct (dernière passe), puis le texte rattaché au nouvel enregistrement.
        let note_id = core.editors[&handle].note_id;
        let t2 = std::time::Instant::now();
        while core.transcribe.as_ref().unwrap().live_active(note_id) {
            now += 100;
            core.dispatch(Command::Tick { now_ms: now });
            std::thread::sleep(std::time::Duration::from_millis(20));
            assert!(t2.elapsed().as_secs() < 15, "direct arrêté avec la capture");
        }
        let v = core.transcript_record(Some(handle));
        assert_eq!(v.sections.len(), 2);
        assert!(v.sections[1].state != section_state::NONE, "transcription du nouvel enregistrement : {:?}", v.sections[1]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn tempfile_dir() -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("nb-app-transcribe-{}", crate::types::id_of(crate::types::new_uuid())));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn mark_ready(dir: &std::path::Path, id: &str) {
        let m = models::find(id).unwrap();
        let p = dir.join("whisper").join(m.file);
        let f = std::fs::File::create(&p).unwrap();
        f.set_len(m.size).unwrap();
        std::fs::write(dir.join("whisper").join(format!("{}.sha256", m.file)), m.sha256).unwrap();
    }
}
