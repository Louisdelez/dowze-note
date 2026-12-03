//! Surface d'API des coquilles (UIKit piloté depuis Rust, Android, DOM ; décision « 100 % Rust »
//! d'ADR-001). Les règles restent celles d'une interface exportable (UniFFI, wasm-bindgen) :
//!
//! * **données simples** : enregistrements (`*Record`) faits de nombres, booléens, chaînes,
//!   vecteurs et énumérations sans références ; identifiants de note et de dossier en texte ;
//! * **commandes** : une énumération [`Command`] traitée par [`AppCore::dispatch`] ;
//! * **rappels** : la coquille fournit un [`AppListener`] qui reçoit
//!   les vues mises à jour ; elle ne lit jamais l'état interne.
//!
//! Le canevas n'y passe pas : chaque coquille crée un `canvas::CanvasView` sur sa surface GPU
//! (CAMetalLayer, SurfaceView, `<canvas>`) et lui donne l'`EditorController` du panneau.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::library::Collection;
use crate::store::{LibraryStore, NoteStore};
use crate::types::{id_of, uuid_of, PointerEvent, PointerKind, PointerPhase, PointerSample};
use crate::ui_state::UiState;
use crate::{EditorController, LibraryController};

/// Ligne de la barre latérale.
#[derive(Clone, Debug, PartialEq)]
pub struct RowRecord {
    pub id: String,
    pub title: String,
    pub emoji: String,
    /// `0xRRGGBBAA`, 0 si aucune.
    pub color: u32,
    pub depth: u32,
    pub count: u32,
    pub selected: bool,
    pub expanded: bool,
}

/// Carte de note.
#[derive(Clone, Debug, PartialEq)]
pub struct CardRecord {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub favorite: bool,
    pub selected: bool,
}

/// Vue de la bibliothèque.
#[derive(Clone, Debug, PartialEq)]
pub struct LibraryRecord {
    pub title: String,
    pub rows: Vec<RowRecord>,
    pub notes: Vec<CardRecord>,
    pub empty_message: String,
    pub grid: bool,
    pub recent_searches: Vec<String>,
}

/// Outil de la boîte.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolRecord {
    pub id: u32,
    pub label: String,
    pub color: u32,
    pub active: bool,
}

/// Vue de l'éditeur.
#[derive(Clone, Debug, PartialEq)]
pub struct EditorRecord {
    pub handle: u64,
    pub title: String,
    pub can_undo: bool,
    pub can_redo: bool,
    pub zoom_percent: f32,
    pub current_page: u32,
    pub page_count: u32,
    pub tools: Vec<ToolRecord>,
    /// Plateau ouvert pour l'outil (0 = aucun).
    pub tray_for: u32,
    /// Audio de la note (enregistrement, lecture, liste, frise).
    pub audio: crate::audio::AudioRecord,
    /// Assets de la note (images, PDF, enregistrements) pas encore téléchargés : la vue affiche
    /// un espace réservé « chargement… » à leur place (empreintes SHA-512 hexadécimales).
    pub missing_assets: Vec<String>,
}

/// Commandes de la coquille.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    SelectCollection { id: String },
    Search { query: Option<String> },
    CreateNote,
    RenameNote { id: String, title: String },
    TrashNote { id: String },
    MoveNote { id: String, folder: Option<String> },
    CreateFolder { parent: Option<String> },
    OpenNote { id: String },
    CloseNote { handle: u64 },
    /// Pointeur en px de la vue du canevas.
    Pointer { handle: u64, phase: u8, x: f32, y: f32, t: f64, pressure: f32, pen: bool },
    Resize { handle: u64, width: f32, height: f32 },
    TapTool { handle: u64, tool: u32 },
    SetColor { handle: u64, rgba: u32 },
    SetWidthStep { handle: u64, step: u32 },
    Undo { handle: u64 },
    Redo { handle: u64 },
    ZoomStep { handle: u64, dir: i32 },
    AddPage { handle: u64 },
    // --- Bibliothèque : notes (identifiants hexadécimaux ; plusieurs = sélection).
    ToggleFavorite { ids: Vec<String> },
    Duplicate { ids: Vec<String> },
    Restore { ids: Vec<String> },
    Purge { ids: Vec<String> },
    EmptyTrash,
    CommitSearch,
    // --- Bibliothèque : dossiers, sujets, séparateurs.
    /// `kind` : 0 dossier, 1 sujet, 2 séparateur.
    CreateOrganizer { parent: Option<String>, kind: u8 },
    RenameFolder { id: String, title: String },
    /// Couleur `0xRRGGBBAA` **ou** émoji (l'un remplace l'autre).
    EditFolder { id: String, title: String, color: Option<u32>, emoji: Option<String> },
    DeleteFolder { id: String },
    /// `position` : 0 avant, 1 dedans, 2 après `target`.
    MoveFolder { id: String, target: String, position: u8 },
    ToggleExpanded { id: String },
    // --- Présentation.
    /// `by` : 0 nom, 1 modification, 2 création.
    SetSort { by: u8, ascending: bool },
    SetView { grid: bool },
    // --- Éditeur : entrées riches et vue.
    /// Événement complet (échantillons fusionnés et prédits, roulis, estimations).
    PointerEvent { handle: u64, event: PointerEvent },
    /// Propriétés définitives d'un échantillon estimé (iOS).
    UpdateEstimated { handle: u64, estimation: u32, pressure: Option<f32>, altitude: Option<f32>, azimuth: Option<f32> },
    /// Marges de contenu (boîte à outils, zone sûre), px logiques.
    SetInsets { handle: u64, top: f32, right: f32, bottom: f32, left: f32 },
    /// Toute commande d'édition du panneau `handle` (même chemin que la coquille de bureau).
    Edit { handle: u64, cmd: crate::commands::EditCommand },
    // --- Recherche (`nb-search`).
    /// Recherche plein texte avec extraits (réponse `Search`) ; la vue de la bibliothèque
    /// (`Search { query }`) donne aussi les extraits sur ses cartes.
    SearchLibrary { query: String, limit: u32 },
    // --- Archive de bibliothèque (`nb-ntb::library`).
    ExportLibrary,
    /// `skip_existing` : ignorer une note déjà présente (sinon restaurée en copie).
    RestoreLibrary { bytes: Vec<u8>, skip_existing: bool },
    // --- Synchronisation (`nb-sync`), désactivée tant que `url` est vide.
    SyncConfigure { url: String, token: String },
    SyncStatus,
    /// Ops locales écrites : les pousser (fait aussi après chaque commande d'édition).
    SyncFlush,
    /// Corps JSON de `GET /v1/library`, lu par la coquille quand
    /// `AppCore::sync.library_resync_needed()` est vrai (relecture complète de la bibliothèque).
    SyncLibrarySnapshot { json: Vec<u8> },
    /// Restaure un dossier mis à la corbeille (`folder.restore`, synchronisation active).
    RestoreFolder { id: String },
    /// Horloge de la coquille (≈ 4 fois par seconde) : synchronisation, recherche au repos ;
    /// audio (décompte, capture, validation des enregistrements) — à chaque image pendant une
    /// capture ou une lecture.
    Tick { now_ms: i64 },
    /// Reconnaissance (fonction `recognize`) : conversion de la sélection et langue de la note
    /// (`handle` requis), langue globale, maths, indexation (`handle` facultatif).
    #[cfg(feature = "recognize")]
    Recognize { handle: Option<u64>, cmd: crate::recognize::RecognizeCommand },
    /// Paquet de modèles (`ppocr`, `mfr`, `ocrs`) : `action` 0 télécharger, 1 annuler,
    /// 2 supprimer. Progression dans `Reply::Recognition` (`RecognitionStatus`).
    #[cfg(feature = "recognize")]
    RecognitionModel { pack: String, action: u8 },
    /// Modèle de vue de la reconnaissance (`handle` : la note dont on montre la langue).
    #[cfg(feature = "recognize")]
    RecognitionStatus { handle: Option<u64> },
    /// Commande audio pour la note du panneau `handle` (qui devient la note affichée de
    /// l'audio) ; `None` : sans note (arrêter, micros, réservations).
    Audio { handle: Option<u64>, cmd: crate::audio::AudioCommand },
    // --- Modèles, autocollants, vignettes (bibliothèque ; les gestes sur la note passent par
    // `Edit` : `SetTitle`, `InsertTemplate`, `SaveSticker`, `InsertSticker`, `InsertImageAsInk`,
    // `ConvertImageToInk`, `ExportPageImages`, `ThumbnailsDue`).
    /// Catalogue des modèles de page (réponse `Templates`).
    TemplateCatalog,
    /// Aperçu PNG d'un modèle, `width` px de large (réponse `File`).
    TemplatePreview { id: String, size: u8, landscape: bool, accent: u32, width: u32 },
    /// Autocollants enregistrés (réponse `Stickers`).
    Stickers,
    RenameSticker { id: String, name: String },
    DeleteSticker { id: String },
    /// Vignette PNG d'un autocollant, rendue par la coquille.
    SetStickerThumbnail { id: String, png: Vec<u8> },
    /// Vignette enregistrée d'une note (réponse `File`, PNG).
    NoteThumbnail { id: String },
    /// Vignette PNG de la note du panneau, rendue par la coquille (`CanvasView`).
    StoreThumbnail { handle: u64, png: Vec<u8> },
    /// Learn et IA (fonction `learn`) : `handle` donne la note ouverte pour `StartJob` (contexte
    /// local) et `InsertResult` (insertion en bloc de texte). Réponse `Learn` ; le modèle de vue
    /// se lit par `AppCore::learn_record`, les actions par `take_learn_actions`.
    #[cfg(feature = "learn")]
    Learn { handle: Option<u64>, cmd: crate::learn::LearnCommand },
    /// Transcription (fonction `transcribe`) de la note du panneau `handle` : après coup,
    /// langue, modèle et téléchargement, direct, copier, aller au passage. Réponse
    /// `Transcribe` ; la vue se lit par `AppCore::transcript_record`. `StartLive` y reçoit la
    /// prise PCM de l'audio (repli sur le fichier Ogg) et le dossier des flux.
    #[cfg(feature = "transcribe")]
    Transcribe { handle: Option<u64>, cmd: crate::transcribe::TranscribeCommand },
    /// Sous-titres en direct pendant les enregistrements (`StartLive` / `StopLive` automatiques
    /// au début et à la fin de la capture). Mémorisé (`dowzeNote.transcribe.live`).
    SetLiveCaptions { enabled: bool },
    /// Correspondances de la recherche dans les transcriptions de la note du panneau, avec
    /// l'instant du mot (réponse `TranscriptHits`) : `Transcribe(SeekTo)` puis
    /// `Audio(Seek)` les rejouent.
    TranscriptHits { handle: u64, query: String },
    // --- Calendrier et abonnement (`net`) : requêtes HTTP par `TakeNetRequests` / `NetResponse`.
    /// Calendrier (fonction `calendar`) : réponse `Calendar` ; vue `AppCore::calendar_view`.
    #[cfg(feature = "calendar")]
    Calendar(crate::calendar::CalendarCommand),
    /// Abonnement (fonction `billing`) : réponse `Billing` ; vue `AppCore::billing_view`.
    #[cfg(feature = "billing")]
    Billing(crate::billing::BillingCommand),
    /// Requêtes HTTP en attente du calendrier et de l'abonnement : réponse `NetRequests`.
    TakeNetRequests,
    /// Réponse d'une requête de `NetRequests` (`status = 0` : échec réseau).
    NetResponse { id: u64, status: u16, body: Vec<u8>, content_type: Option<String> },
}

/// Modèle de page (catalogue).
#[derive(Clone, Debug, PartialEq)]
pub struct TemplateRecord {
    pub id: String,
    pub name: String,
    pub category: String,
}

/// Autocollant enregistré.
#[derive(Clone, Debug, PartialEq)]
pub struct StickerRecord {
    pub id: String,
    pub name: String,
    pub created: i64,
    /// Taille (pt).
    pub width: f32,
    pub height: f32,
    pub thumb_png: Option<Vec<u8>>,
}

/// Résultat d'une commande.
#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
    Ok,
    /// Note ouverte : identifiant du panneau.
    Opened { handle: u64 },
    Created { id: String },
    /// Effet d'un événement de pointeur ou d'une commande de sélection.
    Effect(crate::commands::EffectRecord),
    /// Valeur entière (index de page ajoutée, nombre d'éléments…).
    Index { value: i64 },
    /// Résultat d'une commande de texte (presse-papiers, lien, recherche).
    Text(crate::commands::TextRecord),
    /// Cartes d'étude.
    Study(crate::study::StudyView),
    /// Fichier produit (export).
    File(crate::formats::ExportFile),
    /// Résultats de recherche avec extraits.
    Search(Vec<crate::search::SearchHitView>),
    /// Restauration d'une archive.
    Restored(crate::formats::RestoreSummary),
    /// Synchronisation.
    Sync(crate::sync::SyncRecord),
    /// Audio.
    Audio(crate::audio::AudioReply),
    /// Plusieurs fichiers (images de pages).
    Files(Vec<crate::formats::ExportFile>),
    /// Titre de la note.
    Title { title: String },
    /// Vignettes à refaire.
    Thumbnails(crate::commands::ThumbnailsRecord),
    Templates(Vec<TemplateRecord>),
    Stickers(Vec<StickerRecord>),
    #[cfg(feature = "learn")]
    Learn(crate::learn::LearnReply),
    #[cfg(feature = "transcribe")]
    Transcribe(crate::transcribe::TranscribeReply),
    /// Passages trouvés : (enregistrement, ms du fichier, ms de la frise, texte du segment).
    TranscriptHits(Vec<TranscriptHitRecord>),
    #[cfg(feature = "calendar")]
    Calendar(crate::calendar::CalendarReply),
    #[cfg(feature = "billing")]
    Billing(crate::billing::BillingReply),
    /// Requêtes HTTP à exécuter (`net`).
    NetRequests(Vec<crate::net::NetRequestRecord>),
    /// Éditeur de graphe (fonction `plot`).
    #[cfg(feature = "plot")]
    Graph(Box<crate::graph::GraphRecord>),
    /// Reconnaissance (fonction `recognize`) : langues, moteurs, modèles, index.
    #[cfg(feature = "recognize")]
    Recognition(Box<crate::recognize::RecognitionRecord>),
    Error { message: String },
}

/// Passage d'une transcription trouvé par la recherche.
#[derive(Clone, Debug, PartialEq)]
pub struct TranscriptHitRecord {
    pub recording: String,
    pub file_ms: u64,
    /// Position de la frise où lire (`Audio(Seek)`), `None` si le passage a été rogné.
    pub timeline_ms: Option<u64>,
    pub text: String,
    /// Plage surlignée dans le texte du segment (octets).
    pub highlight: (u32, u32),
}

/// Réglage : sous-titres en direct pendant l'enregistrement.
pub const PREF_LIVE_CAPTIONS: &str = "dowzeNote.transcribe.live";

impl From<crate::commands::EditReply> for Reply {
    fn from(r: crate::commands::EditReply) -> Self {
        use crate::commands::EditReply as E;
        match r {
            E::Ok => Reply::Ok,
            E::Effect(e) => Reply::Effect(e),
            E::Created { id } => Reply::Created { id },
            E::Index { value } => Reply::Index { value },
            E::Files(f) => Reply::Files(f),
            E::Title { title } => Reply::Title { title },
            E::Thumbnails(t) => Reply::Thumbnails(t),
            E::Text(t) => Reply::Text(t),
            E::Study(v) => Reply::Study(v),
            E::File(f) => Reply::File(f),
            #[cfg(feature = "plot")]
            E::Graph(g) => Reply::Graph(g),
            E::Error { message } => Reply::Error { message },
        }
    }
}

/// Rappels vers la coquille (interface de rappel UniFFI).
pub trait AppListener: Send + Sync {
    fn library_changed(&self, view: LibraryRecord);
    fn editor_changed(&self, view: EditorRecord);
}

/// Cœur de l'application pour une fenêtre native.
pub struct AppCore {
    _server: crate::store::Server,
    pub lib: LibraryController<crate::store::Client>,
    pub editors: BTreeMap<u64, EditorController>,
    pub ui: UiState,
    tray_for: BTreeMap<u64, u32>,
    /// Service PDF (modèles, images de pages), créé à la première demande.
    #[cfg(feature = "pdf")]
    pdf: Option<crate::pdf::PdfService>,
    next: u64,
    listener: Option<Arc<dyn AppListener>>,
    #[cfg(feature = "text")]
    text: Option<crate::text::TextService>,
    /// Synchronisation (transport fourni par la coquille : `set_sync_transport`).
    pub sync: crate::sync::SyncService,
    /// Notifications du serveur pour la coquille (`take_server_notifications`).
    server_notifications: Vec<String>,
    /// Audio (fonction `audio`) : un seul service pour l'app (`enable_audio`).
    #[cfg(feature = "audio")]
    pub audio: Option<crate::audio::AudioController>,
    /// Panneau dont la note est la note affichée de l'audio.
    audio_focus: Option<u64>,
    /// Toasts audio à afficher (`take_audio_notices`).
    audio_notices: Vec<crate::audio::AudioNotice>,
    /// Learn et IA (adresse et jeton de la synchronisation ; transport HTTP natif par défaut).
    #[cfg(feature = "learn")]
    pub learn: crate::learn::LearnService,
    /// Transcription (fonction `transcribe`, `enable_transcribe`).
    #[cfg(feature = "transcribe")]
    pub transcribe: Option<crate::transcribe::TranscribeController>,
    /// Dossier des flux audio en cours d'écriture (`<données>/audio-streams`) pour le direct.
    pub audio_stream_dir: Option<String>,
    /// Sous-titres en direct pendant l'enregistrement.
    pub live_captions: bool,
    /// Note dont le direct tourne (démarré automatiquement au début de la capture).
    #[cfg_attr(not(feature = "transcribe"), allow(dead_code))]
    live_note: Option<nb_model::ids::Uuid>,
    /// File des requêtes HTTP du calendrier et de l'abonnement (`net`).
    pub net: crate::net::NetRouter,
    /// Calendrier (fonction `calendar`), créé au premier usage.
    #[cfg(feature = "calendar")]
    pub calendar: Option<crate::calendar::CalendarController>,
    /// Abonnement (fonction `billing`), créé au premier usage.
    #[cfg(feature = "billing")]
    pub billing: Option<crate::billing::BillingController>,
    /// Reconnaissance (fonction `recognize`, natif) : `enable_recognition`.
    #[cfg(all(feature = "recognize", not(target_arch = "wasm32")))]
    pub recognition: Option<crate::recognize::RecognitionRuntime>,
}

fn reply<T>(r: crate::store::StoreResult<T>) -> Reply {
    match r {
        Ok(_) => Reply::Ok,
        Err(e) => Reply::Error { message: e.to_string() },
    }
}

fn rgba(c: Option<crate::types::Color>) -> u32 {
    c.map(|c| c.0).unwrap_or(0)
}

impl AppCore {
    /// Vues ouvertes sur une même note : elles partagent le site de l'appareil et se remettent
    /// leurs nouvelles ops après chaque commande (avant toute autre op locale), si bien que le
    /// journal du site reste contigu et que chaque op n'est écrite (et envoyée) qu'une fois.
    /// L'annulation reste propre à chaque vue (elle n'annule que ses propres gestes).
    fn fan_out_views(&mut self) {
        let mut by_note: BTreeMap<nb_model::ids::Uuid, Vec<u64>> = BTreeMap::new();
        for (h, e) in &self.editors {
            by_note.entry(e.note_id).or_default().push(*h);
        }
        for handles in by_note.into_values().filter(|v| v.len() > 1) {
            let batches: Vec<(u64, Vec<nb_model::op::Op>)> = handles.iter().filter_map(|h| self.editors.get_mut(h).map(|e| (*h, e.take_view_ops()))).collect();
            for (from, ops) in batches.into_iter().filter(|(_, o)| !o.is_empty()) {
                for h in handles.iter().filter(|h| **h != from) {
                    if let Some(e) = self.editors.get_mut(h) {
                        e.receive_from_view(&self.lib.store, ops.clone());
                    }
                }
            }
        }
    }

    fn with_stickers(&mut self, f: impl FnOnce(&mut crate::stickers::StickerBook) -> bool) -> Reply {
        let mut book = crate::stickers::StickerBook::load(&self.lib.store);
        if !f(&mut book) {
            return Reply::Error { message: crate::i18n::t("editor-unknown-sticker") };
        }
        match book.save(&self.lib.store) {
            Ok(()) => Reply::Ok,
            Err(e) => Reply::Error { message: e.to_string() },
        }
    }

    /// Poignées des vues ouvertes sur la note `id` (hexadécimal).
    pub fn views_of(&self, id: &str) -> Vec<u64> {
        let Some(u) = uuid_of(id) else { return Vec::new() };
        self.editors.iter().filter(|(_, e)| e.note_id == u).map(|(h, _)| *h).collect()
    }

    /// Bibliothèque en mémoire (tests, invité) ; `with_database` pour SQLite.
    pub fn in_memory() -> Result<Self, String> {
        Self::with_server(crate::store::memory_server())
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn with_database(path: &str) -> Result<Self, String> {
        Self::with_server(crate::store::sqlite_server(std::path::Path::new(path)).map_err(|e| e.to_string())?)
    }

    fn with_server(server: crate::store::Server) -> Result<Self, String> {
        let lib = LibraryController::new(server.client()).map_err(|e| e.to_string())?;
        Ok(AppCore {
            _server: server,
            lib,
            editors: BTreeMap::new(),
            ui: UiState::default(),
            tray_for: BTreeMap::new(),
            #[cfg(feature = "pdf")]
            pdf: None,
            next: 1,
            listener: None,
            #[cfg(feature = "text")]
            text: None,
            sync: crate::sync::SyncService::default(),
            server_notifications: Vec::new(),
            #[cfg(feature = "audio")]
            audio: None,
            audio_focus: None,
            audio_notices: Vec::new(),
            #[cfg(feature = "learn")]
            learn: crate::learn::LearnService::default().with_default_transport(),
            #[cfg(feature = "transcribe")]
            transcribe: None,
            audio_stream_dir: None,
            live_captions: false,
            live_note: None,
            net: crate::net::NetRouter::default(),
            #[cfg(feature = "calendar")]
            calendar: None,
            #[cfg(feature = "billing")]
            billing: None,
            #[cfg(all(feature = "recognize", not(target_arch = "wasm32")))]
            recognition: None,
        }
        .with_sync())
    }

    /// Commande Learn avec le contexte du panneau.
    #[cfg(feature = "learn")]
    fn learn_command(&mut self, handle: Option<u64>, cmd: crate::learn::LearnCommand) -> Reply {
        use crate::learn::{LearnCommand as L, LearnError, LearnReply};
        let now = crate::now_ms();
        match cmd {
            L::StartJob { note_id, kind, length, count, difficulty, language } => {
                let ctx = handle.and_then(|h| self.editors.get(&h)).map(crate::learn::job_context).unwrap_or_default();
                let opts = crate::learn::JobOptions { length, count, difficulty, language };
                Reply::Learn(match self.learn.start_job(&note_id, kind, opts, ctx) {
                    Ok(()) => LearnReply::Ok,
                    Err(e) => LearnReply::Error(e),
                })
            }
            L::InsertResult { kind, force } => {
                let Some(e) = handle.and_then(|h| self.editors.get_mut(&h)) else { return Reply::Error { message: crate::i18n::t("editor-unknown-panel") } };
                let note = id_of(e.note_id);
                let Some((md, fp)) = self.learn.result_markdown(&note, kind) else { return Reply::Learn(LearnReply::Error(LearnError::from_code("no_result", &serde_json::Value::Null))) };
                if kind == crate::learn::LearnKind::FinishNotes && !force && fp.is_some_and(|fp| Some(fp) != crate::learn::job_context(e).fingerprint) {
                    return Reply::Learn(LearnReply::Error(LearnError::from_code("note_changed", &serde_json::Value::Null)));
                }
                match crate::learn::insert_markdown(e, &md) {
                    Ok(id) => {
                        e.flush(&self.lib.store);
                        Reply::Learn(LearnReply::Inserted { id: format!("{}:{}", id.site.0, id.counter) })
                    }
                    Err(m) => Reply::Error { message: m },
                }
            }
            other => Reply::Learn(self.learn.command(other, now)),
        }
    }

    /// Modèle de vue Learn / IA (tâches et quiz de la note du panneau `handle`).
    #[cfg(feature = "learn")]
    pub fn learn_record(&self, handle: Option<u64>) -> crate::learn::LearnRecord {
        let note = handle.and_then(|h| self.editors.get(&h)).map(|e| id_of(e.note_id));
        self.learn.record(note.as_deref())
    }

    /// Actions Learn à exécuter par la coquille (outils du chat, URL, PDF converti, note créée).
    #[cfg(feature = "learn")]
    pub fn take_learn_actions(&mut self) -> Vec<crate::learn::LearnAction> {
        self.learn.take_actions()
    }

    /// Toasts Learn.
    #[cfg(feature = "learn")]
    pub fn take_learn_notices(&mut self) -> Vec<crate::learn::LearnNotice> {
        self.learn.take_notices()
    }

    /// Bloc de texte en cours d'édition du panneau `handle`, dans le repère de la vue (IME,
    /// Scribble, `UITextInput`).
    #[cfg(feature = "text")]
    pub fn editing_text_geometry(&mut self, handle: u64) -> Option<crate::text::TextViewGeometry> {
        let e = self.editors.get(&handle)?;
        let id = e.editing_text?;
        self.text.get_or_insert_with(crate::text::TextService::new).view_geometry(e, id)
    }

    fn with_sync(mut self) -> Self {
        self.sync = crate::sync::SyncService::load(&self.lib.store);
        #[cfg(feature = "learn")]
        {
            let t = std::mem::take(&mut self.learn);
            self.learn = crate::learn::LearnService::load(&self.lib.store);
            if let Some(tr) = t.into_transport() {
                self.learn.set_transport(tr);
            }
        }
        self
    }

    /// Transport de la synchronisation (WebSocket natif, navigateur).
    pub fn set_sync_transport(&mut self, t: Box<dyn crate::sync::SyncTransport>) {
        self.sync.set_transport(t);
    }

    /// Branche l'unique service audio de l'app (natif : `AudioController::native`, Web : service
    /// `WebFactory`, tests : `synthetic`) et récupère les flux interrompus.
    #[cfg(feature = "audio")]
    pub fn enable_audio(&mut self, mut a: crate::audio::AudioController) {
        let mut eds: Vec<&mut EditorController> = self.editors.values_mut().collect();
        a.recover(crate::now_ms(), &mut eds, &self.lib.store);
        a.load_prefs(&self.lib.store);
        self.audio_notices.extend(a.take_notices());
        self.audio = Some(a);
    }

    /// Branche la transcription (natif : `TranscribeController::native(store, <cache>)`, modèles
    /// téléchargés au premier usage dans `<cache>/whisper` ; Web : `without_engine`).
    /// `stream_dir` = dossier des flux de l'audio (`<données>/audio-streams`) pour le direct.
    #[cfg(feature = "transcribe")]
    pub fn enable_transcribe(&mut self, c: crate::transcribe::TranscribeController, stream_dir: Option<String>) {
        self.transcribe = Some(c);
        self.audio_stream_dir = stream_dir;
        self.live_captions = self.lib.store.setting(PREF_LIVE_CAPTIONS).ok().flatten().is_some_and(|v| v.first() == Some(&1));
    }

    /// Modèle de vue des transcriptions de la note du panneau `handle` (segment en cours pendant
    /// la relecture).
    #[cfg(feature = "transcribe")]
    pub fn transcript_record(&mut self, handle: Option<u64>) -> crate::transcribe::TranscriptViewRecord {
        let audio = self.audio_record(handle);
        let playback = (audio.playback_state != 0).then_some(audio.scrub_ms.unwrap_or(audio.position_ms));
        let Some(t) = self.transcribe.as_mut() else { return Default::default() };
        let e = handle.and_then(|h| self.editors.get(&h));
        t.view(&self.lib.store, e.map(|e| (e.note_id, e.note.state())), playback)
    }

    /// Commande de transcription avec la note du panneau.
    #[cfg(feature = "transcribe")]
    fn transcribe_command(&mut self, handle: Option<u64>, cmd: crate::transcribe::TranscribeCommand) -> crate::transcribe::TranscribeReply {
        use crate::transcribe::{TranscribeCommand as T, TranscribeReply};
        let Some(t) = self.transcribe.as_mut() else { return TranscribeReply::Error { message: crate::i18n::t("transcribe-local-unavailable") } };
        let cmd = match cmd {
            T::StartLive { stream_dir } => {
                // Prise PCM de l'enregistrement en cours ; repli sur le fichier Ogg.
                #[cfg(all(feature = "audio", not(target_arch = "wasm32")))]
                t.set_live_tap(self.audio.as_mut().and_then(|a| a.subscribe_pcm().ok()));
                let dir = if stream_dir.is_empty() { self.audio_stream_dir.clone().unwrap_or_default() } else { stream_dir };
                T::StartLive { stream_dir: dir }
            }
            other => other,
        };
        let e = handle.and_then(|h| self.editors.get(&h));
        let note = e.map(|e| (e.note_id, e.note.state()));
        let r = t.apply(cmd.clone(), &self.lib.store, note, crate::now_ms());
        if let (T::StartLive { .. }, TranscribeReply::Ok, Some((id, _))) = (&cmd, &r, note) {
            self.live_note = Some(id);
        }
        if matches!(cmd, T::StopLive { .. }) {
            self.live_note = None;
        }
        r
    }

    /// Direct automatique : démarré quand la capture commence (sous-titres activés), arrêté
    /// quand elle s'achève, rattaché alors au dernier enregistrement de la note.
    #[cfg(feature = "transcribe")]
    fn drive_live(&mut self) {
        if self.transcribe.is_none() {
            return;
        }
        let handle = self.audio_focus;
        let rec = self.audio_record(handle);
        let note = handle.and_then(|h| self.editors.get(&h)).map(|e| e.note_id);
        let capturing = rec.recording_state == 2 || rec.recording_state == 3;
        match (self.live_note, capturing) {
            (None, true) if self.live_captions && note.is_some() && rec.recording_note.as_deref() == note.map(id_of).as_deref() => {
                let _ = self.transcribe_command(handle, crate::transcribe::TranscribeCommand::StartLive { stream_dir: String::new() });
            }
            (Some(n), false) if rec.recording_state == 0 => {
                // Dernier enregistrement de la note (validé à l'arrêt).
                let h = self.editors.iter().find(|(_, e)| e.note_id == n).map(|(h, _)| *h);
                let last = h.and_then(|h| self.editors.get(&h)).and_then(|e| crate::transcribe::latest_recording(e.note.state()));
                let _ = self.transcribe_command(h, crate::transcribe::TranscribeCommand::StopLive { recording: last });
            }
            _ => {}
        }
    }

    /// Toasts audio en attente (clés de la spécification + texte).
    pub fn take_audio_notices(&mut self) -> Vec<crate::audio::AudioNotice> {
        std::mem::take(&mut self.audio_notices)
    }

    /// Modèle de vue audio pour le panneau `handle` (ou sans note).
    pub fn audio_record(&self, handle: Option<u64>) -> crate::audio::AudioRecord {
        #[cfg(feature = "audio")]
        if let Some(a) = &self.audio {
            return a.record(handle.and_then(|h| self.editors.get(&h)).map(|e| e.note_id));
        }
        let _ = handle;
        crate::audio::AudioRecord::default()
    }

    /// Verdict audio d'une action (`allowed` vrai sans audio).
    #[cfg(feature = "audio")]
    fn audio_guard(&self, action: nb_audio::GuardedAction) -> Option<String> {
        let g = self.audio.as_ref()?.guard(&action);
        (!g.allowed).then_some(g.message)
    }

    /// Reconnaissance (fonction `recognize`, natif) : modèles dans `models_dir` (cache de
    /// l'application, téléchargés à la demande), moteurs de la plateforme, fil de fond,
    /// indexation de l'écriture et lecture des PDF / images au repos (`Command::Tick`).
    #[cfg(all(feature = "recognize", not(target_arch = "wasm32")))]
    pub fn enable_recognition(&mut self, models_dir: &str) {
        let mut rt = crate::recognize::RecognitionRuntime::new(models_dir);
        rt.start(&self.lib.store);
        self.recognition = Some(rt);
    }

    /// Comme `enable_recognition`, avec un service et des moteurs fournis (tests).
    #[cfg(all(feature = "recognize", not(target_arch = "wasm32")))]
    pub fn enable_recognition_with(&mut self, models_dir: &str, svc: crate::recognize::RecognitionService, worker: impl FnOnce() -> crate::recognize_models::Backends + Send + 'static) {
        let mut rt = crate::recognize::RecognitionRuntime::new(models_dir);
        rt.start_with(svc, worker);
        self.recognition = Some(rt);
    }

    pub fn set_listener(&mut self, l: Arc<dyn AppListener>) {
        self.listener = Some(l);
        self.notify_library();
    }

    pub fn library(&mut self) -> LibraryRecord {
        let v = self.lib.view();
        LibraryRecord {
            title: v.title,
            rows: v.rows.iter().map(|r| RowRecord { id: r.id.clone(), title: r.title.clone(), emoji: r.emoji.clone(), color: rgba(r.color), depth: r.depth, count: r.count, selected: r.selected, expanded: r.expanded }).collect(),
            notes: v.notes.iter().map(|n| CardRecord { id: n.id.clone(), title: n.title.clone(), subtitle: format!("{} · {}", n.folder, n.date_label), favorite: n.favorite, selected: n.selected }).collect(),
            empty_message: v.empty.map(|e| e.message()).unwrap_or_default(),
            grid: v.view == crate::prefs::NotesView::Grid,
            recent_searches: v.recent_searches,
        }
    }

    pub fn editor(&self, handle: u64) -> Option<EditorRecord> {
        let e = self.editors.get(&handle)?;
        Some(EditorRecord {
            handle,
            title: e.title(),
            can_undo: e.can_undo(),
            can_redo: e.can_redo(),
            zoom_percent: e.zoom_percent(),
            current_page: e.current_page() as u32,
            page_count: e.pages.len() as u32,
            tools: e.toolbox.slots.iter().map(|t| ToolRecord { id: t.id, label: t.label.clone(), color: t.style.color.0, active: t.id == e.toolbox.active }).collect(),
            tray_for: self.tray_for.get(&handle).copied().unwrap_or(0),
            audio: self.audio_record(Some(handle)),
            missing_assets: self.sync.missing_assets(&self.lib.store, e.note_id).into_iter().map(|m| m.hash.to_string()).collect(),
        })
    }

    fn notify_library(&mut self) {
        if let Some(l) = self.listener.clone() {
            l.library_changed(self.library());
        }
    }

    fn notify_editor(&self, handle: u64) {
        if let (Some(l), Some(v)) = (self.listener.clone(), self.editor(handle)) {
            l.editor_changed(v);
        }
    }

    /// Traite une commande, persiste, prévient la coquille.
    pub fn dispatch(&mut self, cmd: Command) -> Reply {
        let mut lib_changed = false;
        let mut ed_changed = None;
        // Synchronisation de la bibliothèque : état avant une commande qui la modifie, pour en
        // déduire les mutations à envoyer (`nb_sync::library::diff_mutations`).
        let lib_before = if touches_library(&cmd) { self.sync.library_before(&self.lib.store) } else { None };
        // Calendrier et abonnement (`net`) : compte connecté, horloge.
        match &cmd {
            Command::SyncConfigure { url, .. } => self.net_server(!url.is_empty()),
            Command::Tick { now_ms } => self.net_tick(*now_ms),
            _ => {}
        }
        let r = match cmd {
            Command::SelectCollection { id } => {
                self.lib.select_collection(Collection::from_id(&id));
                lib_changed = true;
                Reply::Ok
            }
            Command::Search { query } => {
                self.lib.set_query(query);
                lib_changed = true;
                Reply::Ok
            }
            Command::CreateNote => match self.lib.create_note(None) {
                Ok(id) => {
                    lib_changed = true;
                    Reply::Created { id }
                }
                Err(e) => Reply::Error { message: e.to_string() },
            },
            Command::RenameNote { id, title } => {
                lib_changed = true;
                self.lib.rename_note(&id, &title).map(|_| Reply::Ok).unwrap_or_else(|e| Reply::Error { message: e.to_string() })
            }
            Command::TrashNote { id } => {
                #[cfg(feature = "audio")]
                if let Some(message) = self.audio_guard(nb_audio::GuardedAction::DeleteNote(id.clone())) {
                    return Reply::Error { message };
                }
                lib_changed = true;
                self.lib.trash(&[id]).map(|_| Reply::Ok).unwrap_or_else(|e| Reply::Error { message: e.to_string() })
            }
            Command::MoveNote { id, folder } => {
                lib_changed = true;
                self.lib.move_notes(&[id], folder.as_deref()).map(|_| Reply::Ok).unwrap_or_else(|e| Reply::Error { message: e.to_string() })
            }
            Command::CreateFolder { parent } => match self.lib.create_folder(parent.as_deref(), nb_store::OrganizerKind::Folder) {
                Ok(Some(id)) => {
                    lib_changed = true;
                    Reply::Created { id }
                }
                Ok(None) => Reply::Error { message: crate::i18n::t("library-folder-too-deep") },
                Err(e) => Reply::Error { message: e.to_string() },
            },
            Command::OpenNote { id } => {
                let Some(u) = uuid_of(&id) else { return Reply::Error { message: crate::i18n::t("editor-invalid-id") } };
                #[cfg(feature = "audio")]
                if let Some(message) = self.audio_guard(nb_audio::GuardedAction::ChangeNote) {
                    return Reply::Error { message };
                }
                // Synchronisation active : le réplica attribué par le serveur, s'il est connu ; sinon
                // un site provisoire, réécrit à la première ouverture en ligne (`nb-sync`).
                // Une note déjà ouverte dans une autre vue partage son site : une seule réplique par
                // appareil (les vues s'échangent leurs ops à chaque commande, `fan_out_views`).
                let shared = self.editors.values_mut().find(|e| e.note_id == u).map(|e| {
                    e.flush(&self.lib.store);
                    e.note.site()
                });
                let site = shared.or_else(|| self.sync.known_replica(&self.lib.store, u)).unwrap_or_else(|| crate::sync::SyncService::provisional_site(&self.lib.store));
                match NoteStore::open_note(&self.lib.store, u, site) {
                    Ok(note) => {
                        let p = &self.lib.prefs;
                        let tb = p.toolbox.as_deref().and_then(crate::toolbox::Toolbox::from_json).unwrap_or_else(|| crate::toolbox::Toolbox::new(&nb_ink::InkConstants::default()));
                        let mut ed = EditorController::new(note, tb, p.default_paper, p.default_page_size);
                        let now = crate::now_ms();
                        self.lib.search.index_note(u, ed.note.state(), now);
                        let _ = ed.take_ops_for_index();
                        ed.read_only = self.sync.is_read_only(u);
                        self.sync.command(&self.lib.store, crate::sync::SyncCommand::OpenNote(u), now);
                        let h = self.next;
                        self.next += 1;
                        #[cfg(feature = "audio")]
                        if let Some(a) = self.audio.as_mut() {
                            a.stamp(&mut ed, now);
                            a.focus(&ed, &self.lib.store);
                            self.audio_focus = Some(h);
                        }
                        self.editors.insert(h, ed);
                        self.lib.touch_opened(&id);
                        ed_changed = Some(h);
                        Reply::Opened { handle: h }
                    }
                    Err(e) => Reply::Error { message: e.to_string() },
                }
            }
            Command::CloseNote { handle } => {
                if let Some(mut e) = self.editors.remove(&handle) {
                    #[cfg(feature = "audio")]
                    if let Some(a) = self.audio.as_mut() {
                        a.unfocus(e.note_id);
                    }
                    if self.audio_focus == Some(handle) {
                        self.audio_focus = None;
                    }
                    e.flush(&self.lib.store);
                    let ops = e.take_view_ops();
                    let now = crate::now_ms();
                    self.lib.search.on_editor(&mut e, now);
                    self.sync.command(&self.lib.store, crate::sync::SyncCommand::Flush, now);
                    // Les autres vues de la note reçoivent ses dernières ops ; la note reste
                    // ouverte pour la synchronisation tant qu'une vue l'affiche.
                    let mut others = false;
                    for o in self.editors.values_mut().filter(|o| o.note_id == e.note_id) {
                        o.receive_from_view(&self.lib.store, ops.clone());
                        others = true;
                    }
                    if !others {
                        self.sync.command(&self.lib.store, crate::sync::SyncCommand::CloseNote(e.note_id), now);
                    }
                    let (id, t, n) = (id_of(e.note_id), e.title(), e.pages.len() as u32);
                    self.lib.note_edited(&id, &t, n);
                    lib_changed = true;
                }
                Reply::Ok
            }
            Command::Pointer { handle, phase, x, y, t, pressure, pen } => {
                let Some(e) = self.editors.get_mut(&handle) else { return Reply::Error { message: crate::i18n::t("editor-unknown-panel") } };
                let ph = match phase {
                    0 => PointerPhase::Down,
                    1 => PointerPhase::Move,
                    2 => PointerPhase::Up,
                    _ => PointerPhase::Cancel,
                };
                let s = PointerSample { x, y, t, pressure, kind: if pen { PointerKind::Pen } else { PointerKind::Mouse }, ..Default::default() };
                #[cfg(feature = "audio")]
                if let Some(a) = &self.audio {
                    a.stamp(e, crate::now_ms());
                }
                let r = e.apply(crate::commands::EditCommand::Pointer { event: PointerEvent::single(ph, s) }, t);
                if ph != PointerPhase::Move {
                    ed_changed = Some(handle);
                }
                r.into()
            }
            Command::Resize { handle, width, height } => {
                if let Some(e) = self.editors.get_mut(&handle) {
                    e.resize(width, height);
                    ed_changed = Some(handle);
                }
                Reply::Ok
            }
            Command::TapTool { handle, tool } => {
                // Même chemin que `Edit { TapTool }` : la réponse est l'effet (champ `tap`).
                let Some(e) = self.editors.get_mut(&handle) else { return Reply::Error { message: crate::i18n::t("editor-unknown-panel") } };
                let r = e.apply(crate::commands::EditCommand::TapTool { id: tool }, crate::now_ms() as f64);
                if let crate::commands::EditReply::Effect(fx) = &r {
                    match fx.tap {
                        Some(0) => {
                            self.ui.on_tool_changed();
                            self.tray_for.remove(&handle);
                        }
                        Some(1) => {
                            if self.tray_for.get(&handle) == Some(&tool) {
                                self.tray_for.remove(&handle);
                            } else {
                                self.tray_for.insert(handle, tool);
                            }
                        }
                        _ => {}
                    }
                }
                ed_changed = Some(handle);
                r.into()
            }
            Command::SetColor { handle, rgba } => {
                if let Some(e) = self.editors.get_mut(&handle) {
                    e.toolbox.set_color(crate::types::Color(rgba));
                    self.lib.prefs.push_recent_color(crate::types::Color(rgba));
                    ed_changed = Some(handle);
                }
                Reply::Ok
            }
            Command::SetWidthStep { handle, step } => {
                if let Some(e) = self.editors.get_mut(&handle) {
                    e.toolbox.set_width(nb_ink::WIDTH_STEPS[(step as usize).min(13)].1);
                    ed_changed = Some(handle);
                }
                Reply::Ok
            }
            Command::Undo { handle } | Command::Redo { handle } => {
                let undo = matches!(cmd, Command::Undo { .. });
                if let Some(e) = self.editors.get_mut(&handle) {
                    if undo {
                        e.undo();
                    } else {
                        e.redo();
                    }
                    ed_changed = Some(handle);
                }
                Reply::Ok
            }
            Command::ZoomStep { handle, dir } => {
                if let Some(e) = self.editors.get_mut(&handle) {
                    e.zoom_step(dir);
                    ed_changed = Some(handle);
                }
                Reply::Ok
            }
            #[cfg(feature = "recognize")]
            Command::Recognize { handle, cmd } => {
                use crate::recognize::RecognizeCommand as R;
                let editor = handle.and_then(|h| self.editors.get_mut(&h));
                let r = match (editor, cmd) {
                    (Some(e), cmd) => {
                        let r = crate::recognize::with_service(|s| s.apply(e, cmd));
                        ed_changed = handle;
                        match r {
                            Some(Ok(Some(crate::recognize::ConvertOutcome::Text { block, .. } | crate::recognize::ConvertOutcome::Math { block, .. }))) => Reply::Created { id: crate::commands::entity_key(block) },
                            Some(Ok(None)) => Reply::Ok,
                            Some(Err(e)) => Reply::Error { message: e.to_string() },
                            None => Reply::Error { message: crate::i18n::t("recognize-unavailable") },
                        }
                    }
                    (None, R::SetDefaultLanguage(t)) => {
                        crate::recognize::with_service(|s| {
                            if let Some(l) = nb_recognize::lang::Language::from_tag(&t) {
                                s.settings.default_language = l.tag.into();
                                s.index.invalidate_all();
                            }
                        });
                        Reply::Ok
                    }
                    (None, R::SetMathConversion(on)) => {
                        crate::recognize::with_service(|s| s.settings.math_conversion = on);
                        Reply::Ok
                    }
                    (None, R::SetIndexing(on)) => {
                        crate::recognize::with_service(|s| {
                            s.settings.indexing = on;
                            s.index.paused = !on;
                        });
                        Reply::Ok
                    }
                    (None, _) => Reply::Error { message: crate::i18n::t("editor-unknown-panel") },
                };
                crate::recognize::with_service(|s| s.settings.save(&self.lib.store));
                r
            }
            #[cfg(feature = "recognize")]
            Command::RecognitionModel { pack, action } => {
                #[cfg(not(target_arch = "wasm32"))]
                {
                    match self.recognition.as_mut() {
                        Some(rt) => match action {
                            0 => rt.download(&pack).map(|_| Reply::Ok).unwrap_or_else(|m| Reply::Error { message: m }),
                            1 => {
                                rt.cancel_download(&pack);
                                Reply::Ok
                            }
                            _ => {
                                rt.remove(&pack);
                                Reply::Ok
                            }
                        },
                        None => Reply::Error { message: crate::i18n::t("recognize-unavailable") },
                    }
                }
                #[cfg(target_arch = "wasm32")]
                {
                    let _ = (pack, action);
                    Reply::Error { message: crate::i18n::t("recognize-unavailable") }
                }
            }
            #[cfg(feature = "recognize")]
            Command::RecognitionStatus { handle } => {
                let note = handle.and_then(|h| self.editors.get(&h)).map(|e| e.note_id);
                #[cfg(not(target_arch = "wasm32"))]
                let rec = match self.recognition.as_ref() {
                    Some(rt) => rt.record(note),
                    None => crate::recognize::with_service(|s| s.record(note)).unwrap_or_default(),
                };
                #[cfg(target_arch = "wasm32")]
                let rec = crate::recognize::with_service(|s| s.record(note)).unwrap_or_default();
                Reply::Recognition(Box::new(rec))
            }
            Command::AddPage { handle } => {
                if let Some(e) = self.editors.get_mut(&handle) {
                    e.add_page(None, 0.0);
                    ed_changed = Some(handle);
                }
                Reply::Ok
            }
            Command::ToggleFavorite { ids } => {
                lib_changed = true;
                reply(self.lib.toggle_favorite(&ids))
            }
            Command::Duplicate { ids } => {
                lib_changed = true;
                // Note synchronisée : copie côté serveur (tout l'historique, même compacté
                // localement) ; la copie arrive par la bibliothèque. Sinon copie locale, envoyée
                // ensuite en arrière-plan.
                let (server, local): (Vec<String>, Vec<String>) =
                    ids.into_iter().partition(|id| uuid_of(id).is_some_and(|u| self.sync.enabled() && self.sync.can_duplicate_on_server(&self.lib.store, u)));
                for id in &server {
                    if let Some(u) = uuid_of(id) {
                        self.sync.duplicate_on_server(u);
                    }
                }
                if local.is_empty() {
                    Reply::Ok
                } else {
                    match self.lib.duplicate(&local) {
                        Ok(v) => v.into_iter().next().map(|id| Reply::Created { id }).unwrap_or(Reply::Ok),
                        Err(e) => Reply::Error { message: e.to_string() },
                    }
                }
            }
            Command::Restore { ids } => {
                lib_changed = true;
                reply(self.lib.restore(&ids))
            }
            Command::Purge { ids } => {
                #[cfg(feature = "audio")]
                for id in &ids {
                    if let Some(message) = self.audio_guard(nb_audio::GuardedAction::DeleteNote(id.clone())) {
                        return Reply::Error { message };
                    }
                }
                lib_changed = true;
                reply(self.lib.purge(&ids))
            }
            Command::EmptyTrash => {
                lib_changed = true;
                reply(self.lib.empty_trash())
            }
            Command::CommitSearch => {
                self.lib.commit_search();
                lib_changed = true;
                Reply::Ok
            }
            Command::CreateOrganizer { parent, kind } => {
                let k = match kind {
                    1 => nb_store::OrganizerKind::Subject,
                    2 => nb_store::OrganizerKind::Divider,
                    _ => nb_store::OrganizerKind::Folder,
                };
                match self.lib.create_folder(parent.as_deref(), k) {
                    Ok(Some(id)) => {
                        lib_changed = true;
                        Reply::Created { id }
                    }
                    Ok(None) => Reply::Error { message: crate::i18n::t("library-folder-too-deep") },
                    Err(e) => Reply::Error { message: e.to_string() },
                }
            }
            Command::RenameFolder { id, title } => {
                lib_changed = true;
                match self.lib.rename_folder(&id, &title) {
                    Ok(true) => Reply::Ok,
                    Ok(false) => Reply::Error { message: crate::i18n::t("library-folder-not-found") },
                    Err(e) => Reply::Error { message: e.to_string() },
                }
            }
            Command::EditFolder { id, title, color, emoji } => {
                lib_changed = true;
                reply(self.lib.edit_folder(&id, &title, color.map(crate::types::Color), emoji))
            }
            Command::DeleteFolder { id } => {
                lib_changed = true;
                reply(self.lib.delete_folder(&id))
            }
            Command::MoveFolder { id, target, position } => {
                let pos = match position {
                    0 => crate::library::DropPosition::Before,
                    1 => crate::library::DropPosition::Inside,
                    _ => crate::library::DropPosition::After,
                };
                lib_changed = true;
                match self.lib.move_folder(&id, &target, pos) {
                    Ok(true) => Reply::Ok,
                    Ok(false) => Reply::Error { message: crate::i18n::t("library-move-impossible") },
                    Err(e) => Reply::Error { message: e.to_string() },
                }
            }
            Command::ToggleExpanded { id } => {
                self.lib.toggle_expanded(&id);
                lib_changed = true;
                Reply::Ok
            }
            Command::SetSort { by, ascending } => {
                let by = match by {
                    0 => crate::prefs::SortBy::Name,
                    1 => crate::prefs::SortBy::Modified,
                    _ => crate::prefs::SortBy::Created,
                };
                self.lib.set_sort(by, ascending);
                lib_changed = true;
                Reply::Ok
            }
            Command::SetView { grid } => {
                self.lib.set_view(if grid { crate::prefs::NotesView::Grid } else { crate::prefs::NotesView::List });
                lib_changed = true;
                Reply::Ok
            }
            Command::PointerEvent { handle, event } => {
                let Some(e) = self.editors.get_mut(&handle) else { return Reply::Error { message: crate::i18n::t("editor-unknown-panel") } };
                let now = event.samples.last().map(|s| s.t).unwrap_or(0.0);
                let ph = event.phase;
                #[cfg(feature = "audio")]
                if let Some(a) = &self.audio {
                    a.stamp(e, crate::now_ms());
                }
                let r = e.apply(crate::commands::EditCommand::Pointer { event }, now);
                if ph != PointerPhase::Move {
                    ed_changed = Some(handle);
                }
                r.into()
            }
            Command::SearchLibrary { query, limit } => {
                let live: std::collections::BTreeSet<nb_model::ids::Uuid> = self.lib.view().notes.iter().filter_map(|n| uuid_of(&n.id)).collect();
                let all: std::collections::BTreeSet<nb_model::ids::Uuid> = self
                    .lib
                    .store
                    .notes(&nb_store::NoteFilter { workspace: Some(self.lib.workspace), ..Default::default() }, nb_store::NoteSort::default())
                    .unwrap_or_default()
                    .iter()
                    .map(|n| n.id)
                    .chain(live)
                    .collect();
                Reply::Search(self.lib.search.search(&query, limit.max(1) as usize, |id| all.contains(&id)))
            }
            Command::ExportLibrary => match crate::formats::export_library(&self.lib.store, crate::now_ms()) {
                Ok(f) => Reply::File(f),
                Err(message) => Reply::Error { message },
            },
            Command::RestoreLibrary { bytes, skip_existing } => match crate::formats::restore_library(&self.lib.store, bytes, skip_existing) {
                Ok(r) => {
                    let _ = self.lib.reload();
                    self.lib.search.library_changed();
                    lib_changed = true;
                    Reply::Restored(r)
                }
                Err(message) => Reply::Error { message },
            },
            Command::SyncConfigure { url, token } => {
                self.sync.configure(&self.lib.store, &url, &token);
                #[cfg(feature = "learn")]
                self.learn.configure(&url, &token);
                Reply::Sync(self.sync.record(&self.lib.store))
            }
            Command::SyncStatus => Reply::Sync(self.sync.record(&self.lib.store)),
            Command::RestoreFolder { id } => match uuid_of(&id) {
                Some(f) if self.sync.enabled() => {
                    self.sync.restore_folder(&self.lib.store, f, crate::now_ms());
                    Reply::Ok
                }
                Some(_) => Reply::Error { message: crate::i18n::t("sync-disabled") },
                None => Reply::Error { message: crate::i18n::t("editor-invalid-id") },
            },
            Command::SyncLibrarySnapshot { json } => {
                self.sync.command(&self.lib.store, crate::sync::SyncCommand::LibrarySnapshot(json), crate::now_ms());
                Reply::Ok
            }
            Command::SyncFlush => {
                self.sync.command(&self.lib.store, crate::sync::SyncCommand::Flush, crate::now_ms());
                Reply::Ok
            }
            Command::Tick { now_ms } => {
                #[cfg(feature = "learn")]
                self.learn.tick(now_ms);
                let events = self.sync.tick(&self.lib.store, now_ms);
                for n in self.sync.take_notices() {
                    self.route_server_notice(n);
                }
                for ev in &events {
                    if matches!(ev, crate::sync::NoteEvent::LibraryChanged) {
                        // L'espace privé local a pu prendre l'identifiant de celui du serveur.
                        if let Ok(w) = self.lib.store.private_workspace() {
                            self.lib.workspace = w;
                        }
                        let _ = self.lib.reload();
                        self.lib.search.library_changed();
                        lib_changed = true;
                    }
                    let handles: Vec<u64> = self.editors.keys().copied().collect();
                    for h in handles {
                        if let Some(e) = self.editors.get_mut(&h) {
                            if crate::sync::apply_event(e, &self.lib.store, ev) {
                                ed_changed = Some(h);
                            }
                        }
                    }
                }
                if self.lib.search_idle(now_ms) && self.lib.query.is_some() {
                    lib_changed = true;
                }
                #[cfg(all(feature = "recognize", not(target_arch = "wasm32")))]
                if let Some(rt) = self.recognition.as_mut() {
                    let e = self.audio_focus.and_then(|h| self.editors.get(&h)).or_else(|| self.editors.values().next());
                    let _ = rt.tick(now_ms, e, &mut self.lib.search, &self.lib.store);
                }
                #[cfg(feature = "transcribe")]
                {
                    self.drive_live();
                    let focus = self.audio_focus;
                    if let Some(t) = self.transcribe.as_mut() {
                        let e = focus.and_then(|h| self.editors.get(&h));
                        if t.tick(&self.lib.store, &mut self.lib.search, e.map(|e| (e.note_id, e.note.state())), now_ms) && ed_changed.is_none() {
                            ed_changed = focus;
                        }
                    }
                }
                #[cfg(feature = "audio")]
                if let Some(a) = self.audio.as_mut() {
                    let handles: Vec<(u64, nb_model::ids::Uuid)> = self.editors.iter().map(|(h, e)| (*h, e.note_id)).collect();
                    let mut eds: Vec<&mut EditorController> = self.editors.values_mut().collect();
                    let t = a.tick(now_ms, &mut eds, &self.lib.store);
                    self.audio_notices.extend(t.notices);
                    for (h, n) in handles {
                        if t.changed_notes.contains(&n) {
                            ed_changed = Some(h);
                        }
                    }
                    // La vue audio de la note affichée change à chaque image (minuteur, position).
                    if ed_changed.is_none() {
                        ed_changed = self.audio_focus;
                    }
                }
                Reply::Ok
            }
            Command::Audio { handle, cmd } => {
                #[cfg(feature = "audio")]
                {
                    let Some(a) = self.audio.as_mut() else { return Reply::Error { message: crate::i18n::t("audio-unavailable") } };
                    if let Some(h) = handle {
                        if !self.editors.contains_key(&h) {
                            return Reply::Error { message: crate::i18n::t("editor-unknown-panel") };
                        }
                        self.audio_focus = Some(h);
                    }
                    let ed = handle.and_then(|h| self.editors.get_mut(&h));
                    let r = a.apply(cmd, crate::now_ms(), ed, &self.lib.store);
                    self.audio_notices.extend(a.take_notices());
                    ed_changed = handle.or(self.audio_focus);
                    Reply::Audio(r)
                }
                #[cfg(not(feature = "audio"))]
                {
                    let _ = (handle, cmd);
                    Reply::Error { message: crate::i18n::t("audio-unavailable") }
                }
            }
            Command::TemplateCatalog => Reply::Templates(crate::templates::catalog().into_iter().map(|t| TemplateRecord { id: t.id.into(), name: t.name.into(), category: t.category.into() }).collect()),
            #[cfg(feature = "pdf")]
            Command::TemplatePreview { id, size, landscape, accent, width } => {
                let size = match size {
                    1 => crate::types::PageSize::A4,
                    2 => crate::types::PageSize::Legal,
                    3 => crate::types::PageSize::A5,
                    _ => crate::types::PageSize::Letter,
                };
                let pdf = self.pdf.get_or_insert_with(crate::pdf::PdfService::new);
                let choice = crate::templates::TemplateChoice { id: id.clone(), size, landscape, accent: crate::types::Color(accent) };
                match crate::templates::template_preview(pdf, &choice, width.clamp(16, 2048)).and_then(|(w, h, rgba)| crate::images::encode_png(w, h, &rgba)) {
                    Some(bytes) => Reply::File(crate::formats::ExportFile { file_name: format!("{id}.png"), mime: "image/png".into(), bytes }),
                    None => Reply::Error { message: crate::i18n::t("editor-unknown-template") },
                }
            }
            #[cfg(not(feature = "pdf"))]
            Command::TemplatePreview { .. } => Reply::Error { message: crate::i18n::t("editor-feature-unavailable") },
            Command::Stickers => Reply::Stickers(
                crate::stickers::StickerBook::load(&self.lib.store)
                    .list()
                    .iter()
                    .map(|s| StickerRecord { id: s.id.clone(), name: s.name.clone(), created: s.created, width: s.size.0, height: s.size.1, thumb_png: s.thumb_png.clone() })
                    .collect(),
            ),
            Command::RenameSticker { id, name } => self.with_stickers(|b| b.rename(&id, &name)),
            Command::DeleteSticker { id } => self.with_stickers(|b| b.remove(&id)),
            Command::SetStickerThumbnail { id, png } => self.with_stickers(|b| b.set_thumbnail(&id, png)),
            Command::NoteThumbnail { id } => {
                let Some(u) = uuid_of(&id) else { return Reply::Error { message: crate::i18n::t("editor-invalid-id") } };
                match self.lib.store.thumbnail(u) {
                    Ok(Some(bytes)) => Reply::File(crate::formats::ExportFile { file_name: format!("{id}.png"), mime: "image/png".into(), bytes }),
                    Ok(None) => Reply::Error { message: crate::i18n::t("editor-no-thumbnail") },
                    Err(e) => Reply::Error { message: e.to_string() },
                }
            }
            #[cfg(feature = "learn")]
            Command::Learn { handle, cmd } => self.learn_command(handle, cmd),
            #[cfg(feature = "transcribe")]
            Command::Transcribe { handle, cmd } => {
                ed_changed = handle;
                Reply::Transcribe(self.transcribe_command(handle, cmd))
            }
            Command::SetLiveCaptions { enabled } => {
                self.live_captions = enabled;
                let _ = self.lib.store.set_setting(PREF_LIVE_CAPTIONS, &[u8::from(enabled)]);
                Reply::Ok
            }
            #[cfg(feature = "calendar")]
            Command::Calendar(c) => {
                // Notes et dossiers d'événement, de cours, de syllabus.
                lib_changed = true;
                self.calendar_command(c)
            }
            #[cfg(feature = "billing")]
            Command::Billing(c) => self.billing_command(c),
            Command::TakeNetRequests => Reply::NetRequests(self.take_net_requests()),
            Command::NetResponse { id, status, body, content_type } => {
                let r = self.net_response(id, status, body, content_type);
                #[cfg(feature = "calendar")]
                if matches!(r, Reply::Calendar(_)) {
                    lib_changed = true;
                }
                r
            }
            Command::TranscriptHits { handle, query } => {
                #[cfg(feature = "transcribe")]
                {
                    let Some(e) = self.editors.get(&handle) else { return Reply::Error { message: crate::i18n::t("editor-unknown-panel") } };
                    let Some(t) = self.transcribe.as_mut() else { return Reply::TranscriptHits(Vec::new()) };
                    let (id, state) = (e.note_id, e.note.state());
                    let tl = nb_audio::timeline::Timeline::from_state(state);
                    let hits = t.transcript_hits(&self.lib.store, &self.lib.search, id, state, &query);
                    Reply::TranscriptHits(
                        hits.into_iter()
                            .map(|h| {
                                let timeline_ms = crate::commands::parse_entity_key(&h.recording).and_then(|r| tl.index_of(r)).and_then(|i| tl.time_of(i, h.file_ms)).map(|(t, _)| t);
                                TranscriptHitRecord { recording: h.recording, file_ms: h.file_ms, timeline_ms, text: h.text, highlight: h.highlight }
                            })
                            .collect(),
                    )
                }
                #[cfg(not(feature = "transcribe"))]
                {
                    let _ = (handle, query);
                    Reply::TranscriptHits(Vec::new())
                }
            }
            Command::StoreThumbnail { handle, png } => {
                let Some(e) = self.editors.get_mut(&handle) else { return Reply::Error { message: crate::i18n::t("editor-unknown-panel") } };
                let (u, site) = (e.note_id, e.note.site());
                match self.lib.store.put_thumbnail(u, png, site, 0) {
                    Ok(()) => {
                        e.thumbnail_saved();
                        lib_changed = true;
                        Reply::Ok
                    }
                    Err(err) => Reply::Error { message: err.to_string() },
                }
            }
            Command::Edit { handle, cmd } => {
                let Some(e) = self.editors.get_mut(&handle) else { return Reply::Error { message: crate::i18n::t("editor-unknown-panel") } };
                let quiet = matches!(cmd, crate::commands::EditCommand::Pointer { ref event } if event.phase == PointerPhase::Move);
                let titled = matches!(cmd, crate::commands::EditCommand::SetTitle { .. });
                #[cfg(feature = "audio")]
                if let Some(a) = &self.audio {
                    a.stamp(e, crate::now_ms());
                }
                #[cfg(feature = "pdf")]
                let r = {
                    let pdf = self.pdf.get_or_insert_with(crate::pdf::PdfService::new);
                    pdf.load_note_assets(e.note.state(), &self.lib.store);
                    e.apply_services(cmd, crate::now_ms() as f64, &self.lib.store, pdf)
                };
                #[cfg(not(feature = "pdf"))]
                let r = e.apply_with(cmd, crate::now_ms() as f64, &self.lib.store);
                if titled {
                    let (id, t, n) = (id_of(e.note_id), e.title(), e.pages.len() as u32);
                    self.lib.note_edited(&id, &t, n);
                    lib_changed = true;
                }
                if !quiet {
                    ed_changed = Some(handle);
                }
                r.into()
            }
            Command::UpdateEstimated { handle, estimation, pressure, altitude, azimuth } => match self.editors.get_mut(&handle).map(|e| e.update_estimated(estimation, pressure, altitude, azimuth)) {
                Some(true) => Reply::Ok,
                Some(false) => Reply::Error { message: crate::i18n::t("editor-sample-outside-stroke") },
                None => Reply::Error { message: crate::i18n::t("editor-unknown-panel") },
            },
            Command::SetInsets { handle, top, right, bottom, left } => {
                if let Some(e) = self.editors.get_mut(&handle) {
                    e.set_insets(crate::types::Insets { top, right, bottom, left });
                    ed_changed = Some(handle);
                }
                Reply::Ok
            }
        };
        if let Some(before) = lib_before {
            self.sync.library_changed_locally(&self.lib.store, &before, crate::now_ms());
        }
        let now = crate::now_ms();
        let mut flushed = 0;
        for e in self.editors.values_mut() {
            flushed += e.flush(&self.lib.store);
            #[cfg(feature = "audio")]
            if let Some(a) = self.audio.as_mut() {
                a.note_changed(e, &self.lib.store);
            }
            // Index de recherche : ops locales et distantes appliquées.
            self.lib.search.on_editor(e, now);
        }
        self.fan_out_views();
        if flushed > 0 {
            self.sync.command(&self.lib.store, crate::sync::SyncCommand::Flush, now);
        }
        if lib_changed {
            self.notify_library();
        }
        if let Some(h) = ed_changed {
            self.notify_editor(h);
        }
        r
    }
}

impl AppCore {
    /// Aiguille un message du serveur reçu par la synchronisation : `calendar_changed` au
    /// calendrier, `entitlements.changed` à l'abonnement ; les autres notifications (invitation,
    /// demande d'accès, mention) attendent la coquille (`take_server_notifications`).
    fn route_server_notice(&mut self, n: crate::sync::ServerNotice) {
        match n {
            crate::sync::ServerNotice::Entitlements(json) => {
                #[cfg(feature = "billing")]
                self.billing_command(crate::billing::BillingCommand::EntitlementsPushed { json });
                #[cfg(not(feature = "billing"))]
                let _ = json;
            }
            crate::sync::ServerNotice::Notify(json) => {
                let kind = serde_json::from_str::<serde_json::Value>(&json).ok().and_then(|v| v["type"].as_str().map(String::from)).unwrap_or_default();
                if kind == "calendar_changed" {
                    #[cfg(feature = "calendar")]
                    self.calendar_command(crate::calendar::CalendarCommand::ServerNotify { json });
                } else {
                    self.server_notifications.push(json);
                }
            }
        }
    }

    /// Notifications du serveur pour la coquille (invitation, demande d'accès, mention dans un
    /// commentaire…), JSON avec un champ `type` (vidées).
    pub fn take_server_notifications(&mut self) -> Vec<String> {
        std::mem::take(&mut self.server_notifications)
    }
}

/// Commandes qui peuvent modifier la bibliothèque (notes, dossiers, corbeille, ouverture).
fn touches_library(cmd: &Command) -> bool {
    #[cfg(feature = "calendar")]
    if let Command::Calendar(c) = cmd {
        use crate::calendar::CalendarCommand as C;
        return matches!(c, C::NewNoteForEvent { .. } | C::CourseFolder { .. } | C::ReminderRecord | C::SyllabusSubmit | C::AddCourse { .. });
    }
    matches!(
        cmd,
        Command::CreateNote
            | Command::RenameNote { .. }
            | Command::TrashNote { .. }
            | Command::MoveNote { .. }
            | Command::CreateFolder { .. }
            | Command::OpenNote { .. }
            | Command::CloseNote { .. }
            | Command::ToggleFavorite { .. }
            | Command::Duplicate { .. }
            | Command::Restore { .. }
            | Command::Purge { .. }
            | Command::EmptyTrash
            | Command::CreateOrganizer { .. }
            | Command::RenameFolder { .. }
            | Command::EditFolder { .. }
            | Command::DeleteFolder { .. }
            | Command::MoveFolder { .. }
            | Command::RestoreLibrary { .. }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Rec(Mutex<Vec<String>>);
    impl AppListener for Rec {
        fn library_changed(&self, v: LibraryRecord) {
            self.0.lock().unwrap().push(format!("lib:{}", v.notes.len()));
        }
        fn editor_changed(&self, v: EditorRecord) {
            self.0.lock().unwrap().push(format!("ed:{}:{}", v.can_undo, v.page_count));
        }
    }

    #[test]
    fn commands_and_callbacks() {
        let mut core = AppCore::in_memory().unwrap();
        let rec = Arc::new(Rec::default());
        core.set_listener(rec.clone());
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        let Reply::Opened { handle } = core.dispatch(Command::OpenNote { id: id.clone() }) else { panic!() };
        core.dispatch(Command::Resize { handle, width: 800.0, height: 600.0 });
        for (i, ph) in [0u8, 1, 1, 1, 2].iter().enumerate() {
            core.dispatch(Command::Pointer { handle, phase: *ph, x: 100.0 + i as f32 * 20.0, y: 200.0, t: i as f64 * 10.0, pressure: 1.0, pen: false });
        }
        assert!(core.editor(handle).unwrap().can_undo);
        core.dispatch(Command::AddPage { handle });
        assert_eq!(core.editor(handle).unwrap().page_count, 2);
        core.dispatch(Command::CloseNote { handle });
        let log = rec.0.lock().unwrap().clone();
        assert!(log.iter().any(|l| l == "ed:true:2"));
        assert!(log.last().unwrap().starts_with("lib:1"));
    }

    #[test]
    fn library_commands() {
        let mut core = AppCore::in_memory().unwrap();
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        assert_eq!(core.dispatch(Command::ToggleFavorite { ids: vec![id.clone()] }), Reply::Ok);
        assert!(core.lib.view().notes.iter().any(|n| n.id == id && n.favorite));
        let Reply::Created { id: copy } = core.dispatch(Command::Duplicate { ids: vec![id.clone()] }) else { panic!() };
        assert_ne!(copy, id);
        assert_eq!(core.dispatch(Command::TrashNote { id: copy.clone() }), Reply::Ok);
        assert_eq!(core.dispatch(Command::Restore { ids: vec![copy.clone()] }), Reply::Ok);
        assert_eq!(core.dispatch(Command::TrashNote { id: copy.clone() }), Reply::Ok);
        assert_eq!(core.dispatch(Command::Purge { ids: vec![copy.clone()] }), Reply::Ok);
        let Reply::Created { id: subject } = core.dispatch(Command::CreateOrganizer { parent: None, kind: 1 }) else { panic!() };
        let Reply::Created { id: folder } = core.dispatch(Command::CreateOrganizer { parent: None, kind: 0 }) else { panic!() };
        assert_eq!(core.dispatch(Command::RenameFolder { id: subject.clone(), title: "Chimie".into() }), Reply::Ok);
        assert_eq!(core.dispatch(Command::EditFolder { id: subject.clone(), title: "Chimie".into(), color: None, emoji: Some("⚗️".into()) }), Reply::Ok);
        assert_eq!(core.dispatch(Command::MoveFolder { id: folder.clone(), target: subject.clone(), position: 1 }), Reply::Ok);
        assert_eq!(core.dispatch(Command::ToggleExpanded { id: subject.clone() }), Reply::Ok);
        assert_eq!(core.dispatch(Command::SetSort { by: 0, ascending: true }), Reply::Ok);
        assert_eq!(core.dispatch(Command::SetView { grid: false }), Reply::Ok);
        assert!(!core.library().grid);
        assert_eq!(core.dispatch(Command::DeleteFolder { id: subject }), Reply::Ok);
        assert_eq!(core.dispatch(Command::EmptyTrash), Reply::Ok);
    }

    #[test]
    fn rich_pointer_estimates_and_insets() {
        let mut core = AppCore::in_memory().unwrap();
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        let Reply::Opened { handle } = core.dispatch(Command::OpenNote { id }) else { panic!() };
        core.dispatch(Command::Resize { handle, width: 800.0, height: 600.0 });
        assert_eq!(core.dispatch(Command::SetInsets { handle, top: 50.0, right: 0.0, bottom: 0.0, left: 0.0 }), Reply::Ok);
        let s = |x: f32, t: f64, e: u32| PointerSample { x, y: 200.0, t, pressure: 0.2, kind: PointerKind::Pen, roll: Some(0.3), estimation: Some(e), ..Default::default() };
        core.dispatch(Command::PointerEvent { handle, event: PointerEvent::single(PointerPhase::Down, s(100.0, 0.0, 1)) });
        let mv = PointerEvent { phase: PointerPhase::Move, samples: vec![s(120.0, 8.0, 2), s(140.0, 16.0, 3)], predicted: vec![s(160.0, 24.0, 4)], shift: false, command: false };
        core.dispatch(Command::PointerEvent { handle, event: mv });
        assert_eq!(core.dispatch(Command::UpdateEstimated { handle, estimation: 2, pressure: Some(0.9), altitude: None, azimuth: None }), Reply::Ok);
        core.dispatch(Command::PointerEvent { handle, event: PointerEvent::single(PointerPhase::Up, s(180.0, 32.0, 5)) });
        assert!(core.editors[&handle].can_undo());
        assert!(matches!(core.dispatch(Command::UpdateEstimated { handle, estimation: 3, pressure: Some(0.9), altitude: None, azimuth: None }), Reply::Error { .. }));
    }

    /// Bloc de texte en cours d'édition dans le repère de la vue (IME, Scribble).
    #[cfg(feature = "text")]
    #[test]
    fn editing_text_geometry_in_view_space() {
        let mut core = AppCore::in_memory().unwrap();
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        let Reply::Opened { handle } = core.dispatch(Command::OpenNote { id }) else { panic!() };
        core.dispatch(Command::Resize { handle, width: 800.0, height: 600.0 });
        let e = core.editors.get_mut(&handle).unwrap();
        e.toolbox.activate_kind(crate::toolbox::ToolKind::Text);
        e.tool_changed();
        e.pointer(&PointerEvent::single(PointerPhase::Down, PointerSample::mouse(200.0, 150.0, 0.0)), 0.0);
        e.pointer(&PointerEvent::single(PointerPhase::Up, PointerSample::mouse(200.0, 150.0, 10.0)), 10.0);
        let tid = e.editing_text.expect("zone de texte créée");
        e.set_text(tid, "Bonjour le monde");
        let g = core.editing_text_geometry(handle).expect("géométrie");
        assert_eq!(g.len(), 16);
        let f = g.frame();
        assert!((f.x - 200.0).abs() < 30.0 && (f.y - 150.0).abs() < 40.0, "{f:?}");
        let c0 = g.caret_rect(0);
        let c7 = g.caret_rect(7);
        assert!(c7.x > c0.x && f.contains(crate::types::Point { x: c0.x + 0.5, y: c0.y + 1.0 }), "{c0:?} {c7:?} {f:?}");
        assert_eq!(g.hit(c7.x + 0.2, c7.y + c7.h * 0.5), 7);
        assert_eq!(g.selection_rects(0, 7).len(), 1);
    }

    #[test]
    fn search_study_formats_archive_and_sync_through_dispatch() {
        use crate::commands::EditCommand as E;
        let mut core = AppCore::in_memory().unwrap();
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        let Reply::Opened { handle } = core.dispatch(Command::OpenNote { id: id.clone() }) else { panic!() };
        // Texte tapé → index à jour après la commande ; recherche avec extraits.
        {
            let e = core.editors.get_mut(&handle).unwrap();
            let page = e.pages[0].id;
            let b = e.note.create_text_block(page, nb_model::values::Point::new(30.0, 30.0));
            e.note.insert_text(b, 0, "Les mitochondries produisent l'énergie");
        }
        core.dispatch(Command::Edit { handle, cmd: E::ZoomReset });
        let Reply::Search(hits) = core.dispatch(Command::SearchLibrary { query: "energie".into(), limit: 10 }) else { panic!() };
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, id);
        assert!(!hits[0].snippets[0].highlights.is_empty());
        core.dispatch(Command::Search { query: Some("mitochondries".into()) });
        assert!(!core.library().notes.is_empty());
        assert!(!core.lib.view().notes[0].snippets.is_empty(), "extraits sur les cartes de la bibliothèque");
        // Étude : paquet, carte, séance.
        let Reply::Created { id: deck } = core.dispatch(Command::Edit { handle, cmd: E::StudyCreateDeck { name: "Bio".into() } }) else { panic!() };
        core.dispatch(Command::Edit { handle, cmd: E::StudyAddCard { deck: deck.clone(), front: "ATP".into(), back: "énergie".into() } });
        let Reply::Study(v) = core.dispatch(Command::Edit { handle, cmd: E::StudyStart { deck: deck.clone() } }) else { panic!() };
        assert_eq!(v.review.as_ref().unwrap().card.as_ref().unwrap().front, "ATP");
        let Reply::Study(v) = core.dispatch(Command::Edit { handle, cmd: E::StudyRate { rating: 3 } }) else { panic!() };
        assert_eq!(v.review.unwrap().remaining, 0);
        let Reply::File(csv) = core.dispatch(Command::Edit { handle, cmd: E::StudyExportCsv { deck } }) else { panic!() };
        assert_eq!(csv.file_name, "Bio.csv");
        let Reply::File(md) = core.dispatch(Command::Edit { handle, cmd: E::ExportText { format: 0 } }) else { panic!() };
        assert!(String::from_utf8(md.bytes).unwrap().contains("mitochondries"));
        core.dispatch(Command::CloseNote { handle });
        // Archive : export puis restauration (copie).
        let Reply::File(zip) = core.dispatch(Command::ExportLibrary) else { panic!() };
        let Reply::Restored(r) = core.dispatch(Command::RestoreLibrary { bytes: zip.bytes, skip_existing: false }) else { panic!() };
        assert_eq!(r.restored, 1);
        core.dispatch(Command::Search { query: None });
        assert_eq!(core.library().notes.len(), 2);
        // La copie restaurée est indexée au repos.
        core.dispatch(Command::Tick { now_ms: 1 });
        let Reply::Search(hits) = core.dispatch(Command::SearchLibrary { query: "mitochondries".into(), limit: 10 }) else { panic!() };
        assert_eq!(hits.len(), 2);
        // Synchronisation désactivée par défaut ; l'horloge ne fait rien de visible.
        let Reply::Sync(st) = core.dispatch(Command::SyncStatus) else { panic!() };
        assert_eq!(st.status, crate::sync::SyncStatus::Off);
        assert_eq!(core.dispatch(Command::Tick { now_ms: 10_000 }), Reply::Ok);
    }

    /// Deux vues sur la même note : un seul site, ops échangées après chaque commande, chaque
    /// op écrite une fois, annulation propre à chaque vue.
    #[test]
    fn two_views_share_one_replica() {
        let mut core = AppCore::in_memory().unwrap();
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        let Reply::Opened { handle: h1 } = core.dispatch(Command::OpenNote { id: id.clone() }) else { panic!() };
        let Reply::Opened { handle: h2 } = core.dispatch(Command::OpenNote { id: id.clone() }) else { panic!() };
        assert_ne!(h1, h2);
        assert_eq!(core.views_of(&id), vec![h1, h2]);
        assert_eq!(core.editors[&h1].note.site(), core.editors[&h2].note.site(), "une réplique par appareil");
        for h in [h1, h2] {
            core.dispatch(Command::Resize { handle: h, width: 800.0, height: 600.0 });
        }
        let stroke = |core: &mut AppCore, h: u64, y: f32| {
            for (i, ph) in [0u8, 1, 1, 2].iter().enumerate() {
                core.dispatch(Command::Pointer { handle: h, phase: *ph, x: 100.0 + i as f32 * 30.0, y, t: y as f64 * 10.0 + i as f64 * 10.0, pressure: 1.0, pen: false });
            }
        };
        stroke(&mut core, h1, 200.0);
        stroke(&mut core, h2, 260.0);
        stroke(&mut core, h1, 320.0);
        let inks = |core: &AppCore, h: u64| core.editors[&h].note.state().live_entities().filter(|e| matches!(e.body, nb_model::entities::EntityBody::Ink(_))).count();
        assert_eq!((inks(&core, h1), inks(&core, h2)), (3, 3));
        assert_eq!(core.editors[&h1].note.state(), core.editors[&h2].note.state());
        // Journal stocké : chaque op une seule fois, rangs du site contigus.
        let u = core.editors[&h1].note_id;
        let stored = NoteStore::open_note(&core.lib.store, u, nb_model::ids::SiteId(999)).unwrap();
        assert_eq!(stored.log().len(), core.editors[&h1].note.log().len());
        assert_eq!(stored.state(), core.editors[&h1].note.state());
        // Annulation dans la vue 2 : seul son trait disparaît, dans les deux vues.
        core.dispatch(Command::Undo { handle: h2 });
        assert_eq!((inks(&core, h1), inks(&core, h2)), (2, 2));
        // Fermer une vue laisse l'autre à jour.
        core.dispatch(Command::CloseNote { handle: h2 });
        stroke(&mut core, h1, 380.0);
        assert_eq!(inks(&core, h1), 3);
    }

    /// Modèles, autocollants, vignettes, titre, outil touché : tout passe par `dispatch`.
    #[test]
    fn ios_commands_through_dispatch() {
        use crate::commands::EditCommand as E;
        let mut core = AppCore::in_memory().unwrap();
        let Reply::Templates(t) = core.dispatch(Command::TemplateCatalog) else { panic!() };
        assert!(t.len() >= 8);
        #[cfg(feature = "pdf")]
        {
            let Reply::File(f) = core.dispatch(Command::TemplatePreview { id: t[0].id.clone(), size: 0, landscape: false, accent: 0x1d8582ff, width: 120 }) else { panic!() };
            assert!(f.bytes.starts_with(b"\x89PNG"));
        }
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        let Reply::Opened { handle } = core.dispatch(Command::OpenNote { id: id.clone() }) else { panic!() };
        core.dispatch(Command::Resize { handle, width: 800.0, height: 600.0 });
        assert_eq!(core.dispatch(Command::Edit { handle, cmd: E::SetTitle { title: "Chimie".into() } }), Reply::Ok);
        assert_eq!(core.library().notes.iter().find(|n| n.id == id).unwrap().title, "Chimie", "le titre suit dans la bibliothèque");
        assert_eq!(core.dispatch(Command::Edit { handle, cmd: E::Title }), Reply::Title { title: "Chimie".into() });
        let Reply::Effect(fx) = core.dispatch(Command::TapTool { handle, tool: 1 }) else { panic!() };
        assert!(fx.tap.is_some());
        #[cfg(feature = "pdf")]
        {
            let r = core.dispatch(Command::Edit { handle, cmd: E::InsertTemplate { id: t[0].id.clone(), size: 0, landscape: false, accent: 0, page: None } });
            assert_eq!(r, Reply::Index { value: 1 });
            let Reply::Files(files) = core.dispatch(Command::Edit { handle, cmd: E::ExportPageImages { format: 0, quality: 0, scale: 0.5, pages: None } }) else { panic!() };
            assert_eq!(files.len(), 2);
        }
        // Autocollant : un trait, enregistré, renommé, vignette, posé, supprimé.
        for (i, ph) in [0u8, 1, 1, 2].iter().enumerate() {
            core.dispatch(Command::Pointer { handle, phase: *ph, x: 100.0 + i as f32 * 30.0, y: 200.0, t: i as f64 * 10.0, pressure: 1.0, pen: false });
        }
        core.dispatch(Command::Edit { handle, cmd: E::SelectAll });
        let Reply::Created { id: sid } = core.dispatch(Command::Edit { handle, cmd: E::SaveSticker { name: "Flèche".into() } }) else { panic!() };
        assert_eq!(core.dispatch(Command::RenameSticker { id: sid.clone(), name: "Flèche bleue".into() }), Reply::Ok);
        assert_eq!(core.dispatch(Command::SetStickerThumbnail { id: sid.clone(), png: vec![1, 2, 3] }), Reply::Ok);
        let Reply::Stickers(list) = core.dispatch(Command::Stickers) else { panic!() };
        assert_eq!((list.len(), list[0].name.as_str(), list[0].thumb_png.as_deref()), (1, "Flèche bleue", Some(&[1u8, 2, 3][..])));
        assert!(matches!(core.dispatch(Command::Edit { handle, cmd: E::InsertSticker { id: sid.clone(), at: Some((300.0, 300.0)) } }), Reply::Effect(_)));
        assert_eq!(core.dispatch(Command::DeleteSticker { id: sid.clone() }), Reply::Ok);
        assert!(matches!(core.dispatch(Command::DeleteSticker { id: sid }), Reply::Error { .. }));
        // Vignettes : la coquille rend, nb-app enregistre.
        let Reply::Thumbnails(due) = core.dispatch(Command::Edit { handle, cmd: E::ThumbnailsDue }) else { panic!() };
        assert!(due.note);
        assert!(matches!(core.dispatch(Command::NoteThumbnail { id: id.clone() }), Reply::Error { .. }));
        assert_eq!(core.dispatch(Command::StoreThumbnail { handle, png: vec![0x89, b'P', b'N', b'G'] }), Reply::Ok);
        let Reply::File(f) = core.dispatch(Command::NoteThumbnail { id }) else { panic!() };
        assert_eq!(f.bytes, vec![0x89, b'P', b'N', b'G']);
        let Reply::Thumbnails(due) = core.dispatch(Command::Edit { handle, cmd: E::ThumbnailsDue }) else { panic!() };
        assert!(!due.note);
    }

    /// Learn par `dispatch` : tâche avec le contexte du panneau, insertion en une étape, notes
    /// complétées refusées si la note a changé depuis la demande.
    #[cfg(feature = "learn")]
    #[test]
    fn learn_through_dispatch() {
        use crate::learn::{JobState, LearnCommand as L, LearnKind, LearnReply};
        let srv = crate::learn::mock::MockLearnServer::start();
        let mut core = AppCore::in_memory().unwrap();
        let Reply::Learn(LearnReply::Error(e)) = core.dispatch(Command::Learn { handle: None, cmd: L::Refresh }) else { panic!() };
        assert_eq!(e.code, "server_off");
        core.dispatch(Command::SyncConfigure { url: srv.url.clone(), token: String::new() });
        assert!(core.learn_record(None).enabled);
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        let Reply::Opened { handle } = core.dispatch(Command::OpenNote { id: id.clone() }) else { panic!() };
        core.dispatch(Command::Resize { handle, width: 900.0, height: 800.0 });
        let wait = |core: &mut AppCore, kind: LearnKind| {
            let t0 = std::time::Instant::now();
            while !core.learn_record(Some(handle)).jobs.iter().any(|j| j.kind == Some(kind) && matches!(j.state, JobState::Succeeded | JobState::Failed)) {
                assert!(t0.elapsed().as_secs() < 8);
                core.dispatch(Command::Tick { now_ms: crate::now_ms() });
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        for kind in [LearnKind::Summary, LearnKind::FinishNotes] {
            let r = core.dispatch(Command::Learn { handle: Some(handle), cmd: L::StartJob { note_id: id.clone(), kind, length: Some("short".into()), count: None, difficulty: None, language: None } });
            assert_eq!(r, Reply::Learn(LearnReply::Ok));
            wait(&mut core, kind);
        }
        let Reply::Learn(LearnReply::Inserted { .. }) = core.dispatch(Command::Learn { handle: Some(handle), cmd: L::InsertResult { kind: LearnKind::Summary, force: false } }) else { panic!() };
        // La note a changé (synthèse insérée) : les notes complétées attendent une confirmation.
        let Reply::Learn(LearnReply::Error(e)) = core.dispatch(Command::Learn { handle: Some(handle), cmd: L::InsertResult { kind: LearnKind::FinishNotes, force: false } }) else { panic!() };
        assert_eq!(e.code, "note_changed");
        let Reply::Learn(LearnReply::Inserted { .. }) = core.dispatch(Command::Learn { handle: Some(handle), cmd: L::InsertResult { kind: LearnKind::FinishNotes, force: true } }) else { panic!() };
        let e = &core.editors[&handle];
        let blocks = e.note.state().live_entities().filter(|x| matches!(x.body, nb_model::entities::EntityBody::Block(_))).count();
        assert_eq!(blocks, 2);
        assert!(crate::learn::note_text(e).contains("Notes complétées"));
        let body = srv.with(|st| st.bodies.iter().find(|(p, _)| p == "/v1/ai/jobs").map(|(_, b)| b.clone()).unwrap());
        assert_eq!(body["options"]["length"], serde_json::json!("short"));
        assert!(core.take_learn_actions().is_empty());
    }

    /// Faux transport de synchronisation : trames préparées, trames envoyées ignorées.
    #[cfg(all(feature = "calendar", feature = "billing"))]
    #[derive(Default, Clone)]
    struct Frames(std::sync::Arc<Mutex<Vec<crate::sync::TransportEvent>>>);
    #[cfg(all(feature = "calendar", feature = "billing"))]
    impl crate::sync::SyncTransport for Frames {
        fn connect(&mut self, _url: &str) {
            self.0.lock().unwrap().push(crate::sync::TransportEvent::Opened);
        }
        fn send(&mut self, _frame: Vec<u8>) {}
        fn close(&mut self) {}
        fn poll(&mut self) -> Vec<crate::sync::TransportEvent> {
            std::mem::take(&mut *self.0.lock().unwrap())
        }
    }

    #[cfg(all(feature = "calendar", feature = "billing"))]
    #[test]
    fn server_notify_and_entitlements_reach_calendar_and_billing() {
        let mut core = AppCore::in_memory().unwrap();
        let t = Frames::default();
        core.set_sync_transport(Box::new(t.clone()));
        core.dispatch(Command::SyncConfigure { url: "ws://127.0.0.1:9/v1/sync".into(), token: "jeton".into() });
        let frame = |m: nb_proto::Message| crate::sync::TransportEvent::Frame(nb_proto::encode(&nb_proto::Envelope { msg_id: 1, reply_to: None, body: m }));
        core.dispatch(Command::Tick { now_ms: 10 });
        core.dispatch(Command::Tick { now_ms: 20 });
        t.0.lock().unwrap().push(frame(nb_proto::Message::Welcome { session_id: nb_model::ids::Uuid(1), heartbeat_ms: 25_000, max_frame_bytes: 1 << 20, server_time_ms: 0 }));
        core.dispatch(Command::Tick { now_ms: 30 });
        let _ = core.calendar_view(30);
        let _ = core.take_net_requests();
        // `notify calendar_changed` → le calendrier relit ses événements ; `entitlements.changed` →
        // l'abonnement prend les nouveaux droits ; une mention reste pour la coquille.
        let ent = serde_json::json!({ "plan": "study", "paid": true, "plan_source": "web", "capabilities": {}, "limits": {}, "counters": [] });
        t.0.lock().unwrap().extend([
            frame(nb_proto::Message::Notify { json: serde_json::json!({ "type": "calendar_changed", "seq": 4 }).to_string() }),
            frame(nb_proto::Message::EntitlementsChanged { json: ent.to_string() }),
            frame(nb_proto::Message::Notify { json: serde_json::json!({ "type": "comment_mention", "note_id": "x" }).to_string() }),
        ]);
        core.dispatch(Command::Tick { now_ms: 40 });
        let reqs = core.take_net_requests();
        assert!(reqs.iter().any(|r| r.source == crate::net::NetSource::Calendar && r.method == "GET" && r.path.contains("/v1/calendar/events")), "{reqs:?}");
        assert_eq!(core.billing_view(40).plan.plan, "study");
        let left = core.take_server_notifications();
        assert_eq!(left.len(), 1);
        assert!(left[0].contains("comment_mention"));
    }

    /// Reconnaissance par `dispatch` : langues, conversion de la sélection, graphe depuis
    /// l'écriture, modèles (copie locale refusée si l'empreinte ne correspond pas), fil de fond
    /// mené par `Tick`.
    #[cfg(all(feature = "recognize", feature = "plot", not(target_arch = "wasm32")))]
    #[test]
    fn recognition_and_graph_through_dispatch() {
        use crate::commands::EditCommand as E;
        use crate::recognize::tests::Fake;
        use crate::recognize::RecognizeCommand as R;
        let mut core = AppCore::in_memory().unwrap();
        let tmp = std::env::temp_dir().join(format!("dowze-note-rec-{}-{}", std::process::id(), crate::now_ms()));
        let mut svc = crate::recognize::RecognitionService::default();
        svc.set_backend(Box::new(Fake(vec!["y=", "x²"])));
        core.enable_recognition_with(tmp.join("models").to_str().unwrap(), svc, || crate::recognize_models::Backends { handwriting: Some(Box::new(Fake(vec!["bonjour"]))), ocr: None, math: None });
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        let Reply::Opened { handle } = core.dispatch(Command::OpenNote { id }) else { panic!() };
        core.dispatch(Command::Resize { handle, width: 900.0, height: 700.0 });
        // Encre : trois traits sélectionnés.
        {
            let e = core.editors.get_mut(&handle).unwrap();
            let c = nb_ink::InkConstants::default();
            e.ensure_page();
            let page = e.pages[0].id;
            let mk = |x: f32| nb_ink::Stroke::new(nb_ink::Brush::ballpoint(&c), (0..12).map(|i| nb_ink::StrokePoint::new(nb_ink::vec2(x + i as f32 * 1.5, 100.0 + (i as f32 * 0.9).sin() * 8.0), 2.0)).collect());
            let ids = e.note.commit_group([100.0, 122.0, 200.0].iter().map(|&x| nb_ink::model::create_ink(page, &mk(x), None, None, &c)).collect::<Vec<_>>());
            e.bump();
            e.selection = ids;
        }
        // Langue globale et langue de la note.
        assert_eq!(core.dispatch(Command::Recognize { handle: None, cmd: R::SetDefaultLanguage("fr".into()) }), Reply::Ok);
        assert_eq!(core.dispatch(Command::Recognize { handle: Some(handle), cmd: R::SetNoteLanguage(Some("de".into())) }), Reply::Ok);
        let Reply::Recognition(r) = core.dispatch(Command::RecognitionStatus { handle: Some(handle) }) else { panic!() };
        assert_eq!((r.default_language.as_str(), r.note_language.as_deref()), ("fr", Some("de")));
        assert_eq!(r.backend.as_deref(), Some("Faux"));
        assert!(!r.math_available);
        assert_eq!(r.packs.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), vec!["ppocr", "mfr", "ocrs"]);
        assert_eq!(r.packs.iter().find(|p| p.id == "mfr").unwrap().size_mb, 120);
        // Graphe depuis l'écriture : paramètres et place proposée, puis « Placer ».
        let r = core.dispatch(Command::Edit { handle, cmd: E::GraphFromSelection });
        let Reply::Graph(g) = r else { panic!("{r:?}") };
        assert_eq!(g.spec.functions[0].source, "y= x²");
        let (page, x, y) = g.place.unwrap();
        let Reply::Created { id: gid } = core.dispatch(Command::Edit { handle, cmd: E::InsertGraph { spec: g.spec.clone(), page: Some(page), origin: Some((x, y)) } }) else { panic!() };
        assert!(!gid.is_empty());
        // Convertir → texte par `Recognize`.
        {
            let e = core.editors.get_mut(&handle).unwrap();
            let inks: Vec<_> = e.note.state().live_entities().filter(|x| matches!(x.body, nb_model::entities::EntityBody::Ink(_))).map(|x| x.id).collect();
            e.selection = inks;
        }
        assert!(matches!(core.dispatch(Command::Recognize { handle: Some(handle), cmd: R::ConvertToText }), Reply::Created { .. }));
        // Modèles : copie locale d'un faux fichier → échec d'empreinte, rapporté par la vue.
        if let Some(rt) = core.recognition.as_mut() {
            let src = tmp.join("src");
            std::fs::create_dir_all(src.join("ocrs")).unwrap();
            std::fs::write(src.join("ocrs/text-detection.onnx"), vec![0u8; 2_499_479]).unwrap();
            rt.models_src = Some(src);
        }
        if cfg!(feature = "recognize-download") {
            assert_eq!(core.dispatch(Command::RecognitionModel { pack: "ocrs".into(), action: 0 }), Reply::Ok);
            let t0 = std::time::Instant::now();
            loop {
                core.dispatch(Command::Tick { now_ms: crate::now_ms() });
                let Reply::Recognition(r) = core.dispatch(Command::RecognitionStatus { handle: None }) else { panic!() };
                let p = r.packs.iter().find(|p| p.id == "ocrs").unwrap().clone();
                if p.state == 3 {
                    assert!(p.error.contains("empreinte"), "{}", p.error);
                    break;
                }
                assert!(t0.elapsed() < std::time::Duration::from_secs(10), "{p:?}");
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        } else {
            assert!(matches!(core.dispatch(Command::RecognitionModel { pack: "ocrs".into(), action: 0 }), Reply::Error { .. }));
        }
        let _ = std::fs::remove_dir_all(&tmp);
        crate::recognize::uninstall();
    }
}
