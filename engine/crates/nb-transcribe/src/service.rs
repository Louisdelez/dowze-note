//! Service de transcription (natif) : file de tâches sur un fil de calcul, téléchargement des
//! modèles, annulation, reprise après plantage, direct.
//!
//! ```text
//! hôte (nb-app)                         fil « nb-transcribe »
//!   start(JobRequest) ─────────────▶   modèle prêt ? sinon téléchargement (événements)
//!   cancel(clé)        drapeau ───▶    chargement (une fois, gardé en mémoire)
//!   poll() ◀── ServiceEvent ─────────  batch::transcribe → points de reprise (JobStore)
//!                                       Done / Failed / Cancelled
//! ```
//!
//! Une tâche est identifiée par l'empreinte SHA-512 de l'audio (comme les tâches `asr` de
//! l'app de référence) : deux enregistrements sur le même asset (scission) partagent une tâche.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};

use crate::batch::{self, BatchEvent, BatchOptions};
use crate::download::{DownloadProgress, ModelCache, ModelStatus};
use crate::error::{Result, TranscribeError};
use crate::jobs::JobStore;
use crate::models::{self, ModelInfo};
use crate::pcm::{AudioSource, EncodedAudio};
use crate::recognizer::Recognizer;
use crate::transcript::Transcript;

/// Fabrique de moteurs : (modèle, chemin du fichier) → moteur. Permet de tester le service sans
/// modèle, et de partager les poids chargés entre le direct et l'après coup.
pub type RecognizerFactory = Arc<dyn Fn(&ModelInfo, &Path) -> Result<Box<dyn Recognizer>> + Send + Sync>;

/// Fabrique whisper.cpp : garde en mémoire le dernier modèle chargé.
#[cfg(feature = "whisper")]
pub fn whisper_factory(opts: crate::whisper::WhisperOptions) -> RecognizerFactory {
    let loaded: Arc<Mutex<Option<crate::whisper::WhisperModel>>> = Arc::new(Mutex::new(None));
    Arc::new(move |m: &ModelInfo, path: &Path| {
        let mut g = loaded.lock().map_err(|_| TranscribeError::Engine("verrou du modèle".into()))?;
        let model = match g.as_ref().filter(|x| x.id() == m.id) {
            Some(x) => x.clone(),
            None => {
                let x = crate::whisper::WhisperModel::load(path, m.id, &opts)?;
                *g = Some(x.clone());
                x
            }
        };
        Ok(Box::new(model.recognizer(opts.clone())?) as Box<dyn Recognizer>)
    })
}

/// Audio d'une tâche.
#[derive(Clone, Debug)]
pub enum AudioInput {
    /// Octets de l'asset et type MIME.
    Bytes {
        /// Octets.
        bytes: Vec<u8>,
        /// Type MIME (`audio/ogg; codecs=opus`…).
        mime: String,
    },
    /// Fichier.
    File(PathBuf),
}

impl AudioInput {
    fn open(self) -> Result<EncodedAudio> {
        match self {
            AudioInput::Bytes { bytes, mime } => EncodedAudio::open_bytes(bytes, &mime),
            AudioInput::File(p) => EncodedAudio::open_file(&p),
        }
    }
}

/// Demande de transcription.
#[derive(Clone, Debug)]
pub struct JobRequest {
    /// Empreinte SHA-512 (hexadécimal) de l'audio : identifiant de la tâche.
    pub key: String,
    /// Audio.
    pub audio: AudioInput,
    /// Modèle (`base`…).
    pub model: String,
    /// Langue imposée (`None` = détection).
    pub language: Option<String>,
    /// Date (ms Unix).
    pub now_ms: i64,
}

/// Phase d'une tâche.
#[derive(Clone, Debug, PartialEq)]
pub enum JobPhase {
    /// En file.
    Queued,
    /// Téléchargement du modèle.
    DownloadingModel(DownloadProgress),
    /// Chargement du modèle.
    LoadingModel,
    /// Transcription (avancement 0..1).
    Transcribing(f32),
}

/// Événement du service.
#[derive(Clone, Debug, PartialEq)]
pub enum ServiceEvent {
    /// Changement de phase.
    Phase {
        /// Tâche.
        key: String,
        /// Phase.
        phase: JobPhase,
    },
    /// Langue retenue.
    Language {
        /// Tâche.
        key: String,
        /// Code.
        language: String,
    },
    /// Transcription partielle (après chaque morceau) : l'interface peut l'afficher.
    Partial {
        /// Tâche.
        key: String,
        /// Transcription partielle.
        transcript: Transcript,
    },
    /// Terminé.
    Done {
        /// Tâche.
        key: String,
        /// Résultat.
        transcript: Transcript,
    },
    /// Échec.
    Failed {
        /// Tâche.
        key: String,
        /// Erreur.
        error: TranscribeError,
    },
    /// Annulée.
    Cancelled {
        /// Tâche.
        key: String,
    },
    /// Téléchargement d'un modèle (réglages).
    ModelDownload {
        /// Modèle.
        model: String,
        /// Progression.
        progress: DownloadProgress,
    },
    /// Modèle prêt.
    ModelReady {
        /// Modèle.
        model: String,
    },
    /// Téléchargement échoué ou annulé.
    ModelFailed {
        /// Modèle.
        model: String,
        /// Erreur.
        error: TranscribeError,
    },
}

struct Queue {
    jobs: VecDeque<(JobRequest, Arc<AtomicBool>)>,
    shutdown: bool,
}

/// Service de transcription.
pub struct TranscriptionService {
    cache: ModelCache,
    store: JobStore,
    factory: RecognizerFactory,
    queue: Arc<(Mutex<Queue>, Condvar)>,
    cancels: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    downloads: HashMap<String, Arc<AtomicBool>>,
    tx: Sender<ServiceEvent>,
    rx: Receiver<ServiceEvent>,
    worker: Option<std::thread::JoinHandle<()>>,
    batch_options: Arc<Mutex<BatchOptions>>,
}

impl std::fmt::Debug for TranscriptionService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TranscriptionService").field("cache", &self.cache).field("store", &self.store).finish_non_exhaustive()
    }
}

impl TranscriptionService {
    /// Nouveau service : modèles dans `<cache_dir>/whisper`, reprises dans
    /// `<cache_dir>/transcribe-jobs`.
    pub fn new(cache_dir: &Path, factory: RecognizerFactory) -> Result<Self> {
        let cache = ModelCache::new(cache_dir.join("whisper"))?;
        let store = JobStore::new(cache_dir.join("transcribe-jobs"))?;
        Self::with_parts(cache, store, factory)
    }

    /// Service sur un cache et un dossier de reprise donnés.
    pub fn with_parts(cache: ModelCache, store: JobStore, factory: RecognizerFactory) -> Result<Self> {
        let (tx, rx) = channel();
        let queue = Arc::new((Mutex::new(Queue { jobs: VecDeque::new(), shutdown: false }), Condvar::new()));
        let cancels: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>> = Arc::default();
        let mut s = TranscriptionService { cache, store, factory, queue, cancels, downloads: HashMap::new(), tx, rx, worker: None, batch_options: Arc::default() };
        s.spawn_worker();
        Ok(s)
    }

    fn spawn_worker(&mut self) {
        let queue = self.queue.clone();
        let tx = self.tx.clone();
        let cache = self.cache.clone();
        let store = self.store.clone();
        let factory = self.factory.clone();
        let cancels = self.cancels.clone();
        let opts = self.batch_options.clone();
        self.worker = std::thread::Builder::new()
            .name("nb-transcribe".into())
            .spawn(move || loop {
                let (job, cancel) = {
                    let (m, cv) = &*queue;
                    let Ok(mut q) = m.lock() else { return };
                    loop {
                        if q.shutdown {
                            return;
                        }
                        if let Some(j) = q.jobs.pop_front() {
                            break j;
                        }
                        q = match cv.wait(q) {
                            Ok(q) => q,
                            Err(_) => return,
                        };
                    }
                };
                let key = job.key.clone();
                let o = opts.lock().map(|o| o.clone()).unwrap_or_default();
                let r = run_job(job, &cancel, &cache, &store, &factory, &o, &tx);
                if let Ok(mut c) = cancels.lock() {
                    c.remove(&key);
                }
                let ev = match r {
                    Ok(t) => {
                        let _ = store.remove(&key);
                        ServiceEvent::Done { key, transcript: t }
                    }
                    Err(TranscribeError::Cancelled) => {
                        // L'annulation est un choix : pas de reprise automatique.
                        let _ = store.remove(&key);
                        ServiceEvent::Cancelled { key }
                    }
                    Err(e) => ServiceEvent::Failed { key, error: e },
                };
                let _ = tx.send(ev);
            })
            .ok();
    }

    /// Réglages des tâches suivantes (taille des morceaux…).
    pub fn set_batch_options(&self, o: BatchOptions) {
        if let Ok(mut g) = self.batch_options.lock() {
            *g = o;
        }
    }

    /// Cache des modèles.
    pub fn models(&self) -> &ModelCache {
        &self.cache
    }

    /// Points de reprise.
    pub fn job_store(&self) -> &JobStore {
        &self.store
    }

    /// État d'un modèle.
    pub fn model_status(&self, id: &str) -> ModelStatus {
        models::find(id).map_or(ModelStatus::Absent, |m| self.cache.status(m))
    }

    /// Met une tâche en file (une tâche déjà en cours pour le même audio est ignorée).
    pub fn start(&self, req: JobRequest) -> bool {
        let Ok(mut c) = self.cancels.lock() else { return false };
        if c.contains_key(&req.key) {
            return false;
        }
        let flag = Arc::new(AtomicBool::new(false));
        c.insert(req.key.clone(), flag.clone());
        drop(c);
        let _ = self.tx.send(ServiceEvent::Phase { key: req.key.clone(), phase: JobPhase::Queued });
        let (m, cv) = &*self.queue;
        if let Ok(mut q) = m.lock() {
            q.jobs.push_back((req, flag));
            cv.notify_one();
        }
        true
    }

    /// Tâche en cours ou en file.
    pub fn is_running(&self, key: &str) -> bool {
        self.cancels.lock().map(|c| c.contains_key(key)).unwrap_or(false)
    }

    /// Annule une tâche (en file ou en cours) ; l'événement `Cancelled` suit.
    pub fn cancel(&self, key: &str) {
        if let Ok(c) = self.cancels.lock() {
            if let Some(f) = c.get(key) {
                f.store(true, Ordering::Relaxed);
            }
        }
    }

    /// Tâches interrompues par un plantage : relance celles dont `open` retrouve l'audio.
    /// Renvoie les clés relancées.
    pub fn resume_pending(&self, mut open: impl FnMut(&str) -> Option<(AudioInput, Option<String>)>, now_ms: i64) -> Vec<String> {
        let mut out = Vec::new();
        for c in self.store.pending() {
            let key = c.transcript.audio_sha512.clone();
            match open(&key) {
                Some((audio, language)) => {
                    let req = JobRequest { key: key.clone(), audio, model: c.transcript.producer.model.clone(), language, now_ms };
                    if self.start(req) {
                        out.push(key);
                    }
                }
                None => {
                    let _ = self.store.remove(&key);
                }
            }
        }
        out
    }

    /// Télécharge un modèle en arrière-plan (réglages, « Télécharger »).
    #[cfg(feature = "download")]
    pub fn download_model(&mut self, id: &str) -> Result<()> {
        let m = models::find(id).ok_or_else(|| TranscribeError::ModelMissing(id.into()))?;
        if self.downloads.get(id).is_some_and(|f| !f.load(Ordering::Relaxed)) && self.cache.status(m) != ModelStatus::Ready {
            return Ok(());
        }
        let flag = Arc::new(AtomicBool::new(false));
        self.downloads.insert(id.to_string(), flag.clone());
        let cache = self.cache.clone();
        let tx = self.tx.clone();
        std::thread::Builder::new()
            .name("nb-transcribe-download".into())
            .spawn(move || {
                let id = m.id.to_string();
                let r = cache.ensure(m, &mut |p| {
                    let _ = tx.send(ServiceEvent::ModelDownload { model: id.clone(), progress: p });
                }, &flag);
                let _ = tx.send(match r {
                    Ok(_) => ServiceEvent::ModelReady { model: id },
                    Err(error) => ServiceEvent::ModelFailed { model: id, error },
                });
                flag.store(true, Ordering::Relaxed);
            })
            .map_err(|e| TranscribeError::Io(e.to_string()))?;
        Ok(())
    }

    /// Annule un téléchargement (le fichier partiel est gardé pour reprendre plus tard).
    pub fn cancel_download(&mut self, id: &str) {
        if let Some(f) = self.downloads.remove(id) {
            f.store(true, Ordering::Relaxed);
        }
    }

    /// Supprime un modèle du cache.
    pub fn delete_model(&mut self, id: &str) -> Result<()> {
        let m = models::find(id).ok_or_else(|| TranscribeError::ModelMissing(id.into()))?;
        self.cache.remove(m)
    }

    /// Moteur prêt pour le direct (le modèle doit être téléchargé).
    pub fn live_recognizer(&self, model: &str) -> Result<Box<dyn Recognizer>> {
        let m = models::find(model).ok_or_else(|| TranscribeError::ModelMissing(model.into()))?;
        let path = self.cache.ready_path(m).ok_or_else(|| TranscribeError::ModelMissing(model.into()))?;
        (self.factory)(m, &path)
    }

    /// Événements arrivés depuis le dernier appel.
    pub fn poll(&self) -> Vec<ServiceEvent> {
        self.rx.try_iter().collect()
    }

    /// Attend un événement (tests).
    pub fn wait(&self, timeout: std::time::Duration) -> Option<ServiceEvent> {
        self.rx.recv_timeout(timeout).ok()
    }
}

impl Drop for TranscriptionService {
    fn drop(&mut self) {
        if let Ok(c) = self.cancels.lock() {
            for f in c.values() {
                f.store(true, Ordering::Relaxed);
            }
        }
        for f in self.downloads.values() {
            f.store(true, Ordering::Relaxed);
        }
        let (m, cv) = &*self.queue;
        if let Ok(mut q) = m.lock() {
            q.shutdown = true;
            cv.notify_all();
        }
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }
}

fn run_job(job: JobRequest, cancel: &Arc<AtomicBool>, cache: &ModelCache, store: &JobStore, factory: &RecognizerFactory, opts: &BatchOptions, tx: &Sender<ServiceEvent>) -> Result<Transcript> {
    let key = job.key.clone();
    if cancel.load(Ordering::Relaxed) {
        return Err(TranscribeError::Cancelled);
    }
    let m = models::find(&job.model).ok_or_else(|| TranscribeError::ModelMissing(job.model.clone()))?;
    let path = match cache.ready_path(m) {
        Some(p) => p,
        None => {
            #[cfg(feature = "download")]
            {
                cache.ensure(m, &mut |p| {
                    let _ = tx.send(ServiceEvent::Phase { key: key.clone(), phase: JobPhase::DownloadingModel(p) });
                }, cancel)?
            }
            #[cfg(not(feature = "download"))]
            {
                return Err(TranscribeError::ModelMissing(m.id.into()));
            }
        }
    };
    let _ = tx.send(ServiceEvent::Phase { key: key.clone(), phase: JobPhase::LoadingModel });
    let mut rec = factory(m, &path)?;
    let mut src = job.audio.open()?;
    crate::pcm::ensure_audio(&src)?;
    let resume = store.load(&key);
    let mut o = opts.clone();
    o.language = job.language.clone();
    let mut last_frac = -1.0f32;
    let t = batch::transcribe(rec.as_mut(), &mut src as &mut dyn AudioSource, &key, &o, resume, job.now_ms, cancel.clone(), &mut |e| match e {
        BatchEvent::Language(l, _) => {
            let _ = tx.send(ServiceEvent::Language { key: key.clone(), language: l });
        }
        BatchEvent::Progress(f) => {
            if f - last_frac >= 0.01 || f >= 1.0 {
                last_frac = f;
                let _ = tx.send(ServiceEvent::Phase { key: key.clone(), phase: JobPhase::Transcribing(f) });
            }
        }
        BatchEvent::Checkpoint(c) => {
            let _ = store.save(&c);
            let _ = tx.send(ServiceEvent::Partial { key: key.clone(), transcript: c.transcript });
        }
    })?;
    Ok(t)
}
