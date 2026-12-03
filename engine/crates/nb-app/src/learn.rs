//! Learn et IA côté client (fonction `learn`) : synthèse, points clés, quiz, fiches générées,
//! « Compléter mes notes », chat sur une note ou toute la bibliothèque (flux, outils soumis à
//! accord, 4 images au plus), quotas, consentement MCP, import YouTube, conversion Office par le
//! serveur. Routes : `docs/specs/api-serveur.md` §3 et §13, écrans 24, 25, 28 et 53.
//!
//! * **Désactivé** tant que l'adresse du serveur (réglage de la synchronisation) est vide : les
//!   commandes répondent `server_off` et les coquilles grisent les entrées.
//! * **Sans E/S propres** : les requêtes passent par un [`LearnTransport`] fourni par la coquille
//!   ([`http::HttpThreadTransport`] en natif, `fetch` dans le navigateur). Les réponses arrivent
//!   par [`LearnService::tick`] (horloge de la coquille) ; le modèle de vue se lit par
//!   [`LearnService::record`].
//! * **Cartes générées** : écrites par le serveur dans les paquets d'étude de la note (ops
//!   `Payload::Study` du réplica serveur) ; elles arrivent par la synchronisation, le client ne
//!   les insère pas. La synthèse et « Compléter mes notes » s'insèrent en bloc de texte (une
//!   étape d'annulation, [`insert_markdown`]).
//! * **Outils du chat** : `search_notes` est automatique ; `read_note` / `create_note` sont
//!   exécutés par le serveur après accord ; `open_note`, `start_recording` et `open_learn` sont
//!   exécutés par la coquille après accord ([`LearnAction::RunTool`]), qui renvoie le résultat
//!   ([`LearnCommand::ChatToolResult`]).

use std::collections::{BTreeMap, HashMap};

use serde_json::{json, Value};

use crate::store::LibraryStore;

#[cfg(not(target_arch = "wasm32"))]
pub mod http;
#[cfg(not(target_arch = "wasm32"))]
pub mod mock;

/// Images jointes au plus par message.
pub const MAX_ATTACHMENTS: usize = 4;
/// Poids maximal d'une image jointe (20 Mio).
pub const MAX_ATTACHMENT_BYTES: usize = 20 << 20;
/// Mots au moins pour un quiz ou des fiches (contrôle du serveur).
pub const MIN_STUDY_WORDS: usize = 250;
/// Mots au plus pris en compte par le serveur.
pub const MAX_INPUT_WORDS: usize = 20_000;
/// En-tête `Dowze-Note-Client`.
pub const CLIENT_HEADER: &str = "desktop/0.1.0 (1)";

// ------------------------------------------------------------------ transport

/// Requête HTTP.
#[derive(Clone, Debug, PartialEq)]
pub struct HttpRequest {
    pub method: String,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    /// Réponse attendue en flux SSE.
    pub sse: bool,
}

/// Événement d'une requête.
#[derive(Clone, Debug, PartialEq)]
pub enum HttpEvent {
    /// Réponse entière (JSON, octets, erreur).
    Response { status: u16, body: Vec<u8> },
    /// Flux SSE ouvert.
    SseOpen { status: u16 },
    /// Événement du flux.
    Sse { event: String, data: String, id: Option<String> },
    /// Fin du flux.
    SseEnd,
    /// Échec réseau (hors ligne, adresse invalide…).
    Failed(String),
}

impl HttpEvent {
    /// Dernier événement d'une requête.
    pub fn is_final(&self) -> bool {
        matches!(self, HttpEvent::Response { .. } | HttpEvent::SseEnd | HttpEvent::Failed(_))
    }
}

/// Transport fourni par la coquille. `start` ne bloque pas ; les événements sont relus par
/// `poll` sur le fil de l'interface.
pub trait LearnTransport {
    fn start(&mut self, req: HttpRequest) -> u64;
    fn poll(&mut self) -> Vec<(u64, HttpEvent)>;
    fn cancel(&mut self, id: u64);
}

/// Adresse HTTP de base à partir de l'adresse de synchronisation (`ws://hôte/v1/sync` →
/// `http://hôte`).
pub fn http_base(sync_url: &str) -> String {
    let u = sync_url.trim().trim_end_matches('/');
    if u.is_empty() {
        return String::new();
    }
    let u = if let Some(r) = u.strip_prefix("wss://") {
        format!("https://{r}")
    } else if let Some(r) = u.strip_prefix("ws://") {
        format!("http://{r}")
    } else {
        u.to_string()
    };
    match u.find("/v1") {
        Some(i) => u[..i].to_string(),
        None => u,
    }
}

// ------------------------------------------------------------------ erreurs

/// Erreur affichable (codes de §21, textes de l'application).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LearnError {
    pub code: String,
    pub title: String,
    pub detail: String,
    pub retryable: bool,
    /// Proposer l'offre supérieure.
    pub upgrade: bool,
}

fn date_label(ms: i64) -> String {
    let days = ms.div_euclid(86_400_000);
    // Algorithme civil (jours depuis 1970 → année, mois, jour).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{d:02}/{m:02}/{y}")
}

impl LearnError {
    /// Erreur d'après un code du serveur (et ses détails).
    pub fn from_code(code: &str, details: &Value) -> LearnError {
        use crate::i18n::{t, t_args};
        let pair = |k: &str| (t(&format!("{k}-title")), t(&format!("{k}-body")));
        let ((title, detail), retryable, upgrade): ((String, String), bool, bool) = match code {
            "server_off" => (pair("ai-error-server-missing"), false, false),
            "offline" => (pair("ai-error-offline"), true, false),
            "unauthenticated" | "invalid_credentials" => (pair("ai-error-session"), false, false),
            "quota_exceeded" => {
                let when = details["resets_at_ms"].as_i64().filter(|t| *t > 0).map(|ms| t_args("ai-error-quota-resets", &[("date", date_label(ms).into())])).unwrap_or_else(|| t("ai-error-quota-lifetime"));
                ((t("ai-error-quota-title"), when), false, true)
            }
            "capability_required" => (pair("ai-error-capability"), false, true),
            "ai_disabled" | "blocked_by_org" => (pair("ai-error-disabled"), false, false),
            "not_enough_context" => (pair("ai-error-context"), false, false),
            "input_too_short" => ((t("ai-error-too-short-title"), t_args("ai-error-too-short-body", &[("count", (MIN_STUDY_WORDS as i64).into())])), false, false),
            "input_too_long" => ((t("ai-error-too-long-title"), t_args("ai-error-too-long-body", &[("count", (MAX_INPUT_WORDS as i64).into())])), false, false),
            "transcript_missing" => (pair("ai-error-no-transcript"), false, false),
            "source_missing" | "not_found" => (pair("ai-error-note-missing"), true, false),
            "model_error" => (pair("ai-error-model"), true, false),
            "superseded" => (pair("ai-error-superseded"), false, false),
            "cancelled" => ((t("ai-error-cancelled"), String::new()), true, false),
            "rate_limited" | "server_busy" | "unavailable" | "conflict_retry" | "busy" => ((t("ai-error-busy-title"), t("ai-error-busy")), true, false),
            "turn_conflict" => (pair("ai-error-turn-conflict"), true, false),
            "stream_interrupted" => (pair("ai-error-interrupted"), true, false),
            "captions_unavailable" => (pair("ai-error-no-captions"), false, false),
            "youtube_not_configured" => (pair("ai-error-youtube-off"), false, false),
            "converter_unavailable" => (pair("ai-error-convert-off"), false, false),
            "asset_too_large" => ((t("ai-error-too-large-title"), String::new()), false, false),
            "note_changed" => (pair("ai-error-stale"), true, false),
            "attachments_limit" => ((t("ai-error-max-images"), String::new()), false, false),
            "attachment_type" => (pair("ai-error-images-only"), false, false),
            "attachment_too_large" => (pair("ai-error-image-too-large"), false, false),
            "attachment_pending" => (pair("ai-error-uploading"), true, false),
            "no_result" => (pair("ai-error-nothing-to-insert"), false, false),
            "client_outdated" => (pair("ai-error-outdated"), false, false),
            _ => ((t("ai-error-generic-title"), t_args("ai-error-generic-body", &[("code", code.into())])), true, false),
        };
        LearnError { code: code.to_string(), title, detail, retryable: retryable || details["retryable"].as_bool().unwrap_or(false), upgrade }
    }

    fn of(code: &str) -> LearnError {
        LearnError::from_code(code, &Value::Null)
    }

    /// Erreur d'une réponse HTTP (corps `{error: {...}}`).
    fn from_response(status: u16, body: &[u8]) -> LearnError {
        let v: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        let code = v["error"]["code"].as_str().map(String::from).unwrap_or_else(|| match status {
            401 => "unauthenticated".into(),
            404 => "not_found".into(),
            429 => "rate_limited".into(),
            503 => "unavailable".into(),
            _ => format!("http_{status}"),
        });
        let mut e = LearnError::from_code(&code, &v["error"]["details"]);
        if v["error"]["retryable"].as_bool() == Some(true) {
            e.retryable = true;
        }
        e
    }
}

// ------------------------------------------------------------------ modèle de vue

/// Type de tâche Learn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LearnKind {
    Summary,
    KeyPoints,
    ActionItems,
    Quiz,
    Flashcards,
    FillInBlanks,
    FinishNotes,
}

impl LearnKind {
    pub const ALL: [LearnKind; 7] = [LearnKind::Summary, LearnKind::KeyPoints, LearnKind::ActionItems, LearnKind::Quiz, LearnKind::Flashcards, LearnKind::FillInBlanks, LearnKind::FinishNotes];

    /// Nom de l'API (`kind`).
    pub fn api(self) -> &'static str {
        match self {
            LearnKind::Summary => "summary",
            LearnKind::KeyPoints => "key_points",
            LearnKind::ActionItems => "action_items",
            LearnKind::Quiz => "quiz",
            LearnKind::Flashcards => "flashcards",
            LearnKind::FillInBlanks => "fill_in_blanks",
            LearnKind::FinishNotes => "finish_notes",
        }
    }

    pub fn from_api(s: &str) -> Option<LearnKind> {
        LearnKind::ALL.into_iter().find(|k| k.api() == s)
    }

    /// Libellé pendant la génération.
    pub fn progress_label(self) -> String {
        crate::i18n::t(match self {
            LearnKind::Summary => "ai-progress-summary",
            LearnKind::KeyPoints => "ai-progress-key-points",
            LearnKind::ActionItems => "ai-progress-actions",
            LearnKind::Quiz => "ai-progress-quiz",
            LearnKind::Flashcards => "ai-progress-flashcards",
            LearnKind::FillInBlanks => "ai-progress-blanks",
            LearnKind::FinishNotes => "ai-progress-finish",
        })
    }

}

/// État d'une tâche.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum JobState {
    #[default]
    Idle,
    Queued,
    Running,
    Succeeded,
    Failed,
    Cancelled,
}

/// Question de quiz.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct QuizQuestion {
    pub id: String,
    pub question: String,
    pub choices: Vec<String>,
    pub answer: u32,
    pub explanation: String,
    pub difficulty: String,
}

/// Tâche Learn d'une note.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct JobRecord {
    pub kind: Option<LearnKind>,
    pub job_id: String,
    pub state: JobState,
    /// Libellé d'état (« Création de la synthèse… »).
    pub status: String,
    /// Texte reçu en flux.
    pub partial: String,
    /// Résultat en Markdown (synthèse, points clés, actions, notes complétées).
    pub markdown: String,
    /// Le même résultat en texte lisible (titres, listes et emphases sans balisage).
    pub display: String,
    pub key_points: Vec<String>,
    pub action_items: Vec<String>,
    pub questions: Vec<QuizQuestion>,
    /// Fiches : nom du paquet, nombre, ajoutées à la note (arrivent par la synchronisation).
    pub deck_name: String,
    pub card_count: u32,
    pub deck_added: bool,
    /// Textes à trous : (phrase, réponse).
    pub blanks: Vec<(String, String)>,
    pub error: Option<LearnError>,
    /// Le résultat peut s'insérer dans la note.
    pub can_insert: bool,
}

/// Séance de quiz en cours.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct QuizRecord {
    pub note_id: String,
    pub index: u32,
    pub total: u32,
    pub question: String,
    pub choices: Vec<String>,
    /// Réponse choisie (la bonne réponse et l'explication s'affichent alors).
    pub chosen: Option<u32>,
    pub answer: u32,
    pub explanation: String,
    /// Explication détaillée demandée (« Explique-moi »).
    pub extra_explanation: Option<String>,
    pub explaining: bool,
    pub correct: u32,
    pub incorrect: u32,
    pub skipped: u32,
    pub finished: bool,
    pub score_percent: u32,
}

/// État d'un appel d'outil.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToolState {
    #[default]
    Pending,
    /// Accepté, en cours (exécution par la coquille ou le serveur).
    Running,
    Done,
    Denied,
    Failed,
}

/// Appel d'outil proposé par l'assistant.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ToolCallRecord {
    pub id: String,
    pub tool: String,
    /// `server`, `client` ou `auto`.
    pub executor: String,
    pub state: ToolState,
    /// Question d'autorisation.
    pub prompt: String,
    /// Ligne d'état après le choix.
    pub outcome: String,
    /// Arguments (JSON).
    pub args: String,
}

/// Message du chat.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ChatMessageRecord {
    /// `user` ou `assistant`.
    pub role: String,
    pub text: String,
    pub attachments: u32,
    pub tools: Vec<ToolCallRecord>,
    /// Notes citées (identifiants).
    pub citations: Vec<String>,
    /// Recherche automatique dans les notes faite pendant la réponse.
    pub searched: bool,
    pub streaming: bool,
    pub cancelled: bool,
    pub error: Option<LearnError>,
    /// Rang du tour côté serveur (`turn_index`) : celui à citer dans
    /// [`LearnCommand::ReportAnswer`]. `None` tant que le serveur ne l'a pas confirmé (réponse en
    /// cours). Pour une réponse faite de plusieurs tours (outils automatiques), c'est le dernier
    /// tour de l'assistant, celui qui porte le texte final.
    pub turn_index: Option<i32>,
}

/// Ce que l'on signale : une réponse du chat ou le résultat d'une tâche Learn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReportTarget {
    /// `id` = fil de discussion (vide : le fil ouvert) ; `turn_index` requis.
    Chat,
    /// `id` = identifiant de la tâche (`JobRecord::job_id`).
    Job,
}

/// Motifs de signalement acceptés par le serveur (`POST /v1/ai/reports`).
pub const REPORT_REASONS: [&str; 8] = ["inaccurate", "harmful", "offensive", "sexual", "self_harm", "privacy", "copyright", "other"];

/// Libellé français d'un motif de signalement.
pub fn report_reason_label(reason: &str) -> String {
    let r = if REPORT_REASONS.contains(&reason) { reason } else { "other" };
    crate::i18n::t(&format!("ai-report-reason-{}", r.replace('_', "-")))
}

/// État du dernier signalement.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum ReportState {
    #[default]
    None,
    Sending,
    /// Enregistré (`201`).
    Sent,
    /// Déjà signalé par ce compte (`200 already_reported`).
    AlreadyReported,
    Failed(LearnError),
}

/// Dernier signalement envoyé (modèle de vue).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ReportRecord {
    pub state: ReportState,
    /// `chat:<fil>:<tour>` ou `job:<tâche>` : la réponse concernée.
    pub key: String,
}

/// Pièce jointe du composeur.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AttachmentRecord {
    pub name: String,
    pub size: u32,
    /// 0 envoi, 1 envoyée, 2 échec.
    pub state: u8,
}

/// État du tour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ChatStatus {
    #[default]
    Idle,
    /// Message envoyé, rien reçu encore (« Réflexion… »).
    Thinking,
    Streaming,
    /// Accord attendu pour un ou plusieurs outils.
    AwaitingTools,
    Failed,
}

/// Conversation affichée.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ChatRecord {
    pub thread_id: String,
    /// Note de la conversation (vide : toute la bibliothèque).
    pub note_id: String,
    pub title: String,
    pub messages: Vec<ChatMessageRecord>,
    pub status: ChatStatus,
    /// Ligne d'état (« Réflexion… », « Recherche dans vos notes… »).
    pub status_text: String,
    pub attachments: Vec<AttachmentRecord>,
    pub error: Option<LearnError>,
    /// Quota épuisé : le composeur affiche le message de quota.
    pub quota_blocked: bool,
    pub can_send: bool,
}

/// Fil de conversation (liste).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ThreadRecord {
    pub thread_id: String,
    pub title: String,
    pub note_id: String,
    pub turns: u32,
}

/// Compteur d'usage.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct CounterRecord {
    pub key: String,
    pub label: String,
    pub used: i64,
    /// `None` : illimité.
    pub limit: Option<i64>,
    pub window: String,
    pub resets_at_ms: i64,
}

/// Droits et quotas.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct QuotaRecord {
    pub plan: String,
    pub counters: Vec<CounterRecord>,
    /// Badge « IA : 12 / 20 ».
    pub badge: String,
    pub exhausted: bool,
    pub ai_summaries: bool,
    pub ai_study: bool,
    pub ai_chat: bool,
    pub youtube_import: bool,
}

/// Consentement MCP en cours.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct McpRecord {
    pub request_id: String,
    pub client_name: String,
    /// Droits montrés (liste fixe de l'écran 53).
    pub grants: Vec<String>,
    pub write_requested: bool,
    /// 0 question, 1 envoi, 2 autorisé, 3 refusé, 4 échec.
    pub state: u8,
    pub redirect: String,
    pub error: Option<LearnError>,
}

/// App d'IA connectée.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ConnectedAppRecord {
    pub app_id: String,
    pub name: String,
    pub scopes: String,
}

/// Import YouTube ou conversion Office en cours.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct RemoteTaskRecord {
    /// 0 rien, 1 en cours, 2 terminé, 3 échec.
    pub state: u8,
    pub label: String,
    pub title: String,
    pub note_id: String,
    pub error: Option<LearnError>,
}

/// Modèle de vue complet.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct LearnRecord {
    pub enabled: bool,
    pub server: String,
    pub quota: Option<QuotaRecord>,
    pub conversion_available: bool,
    pub conversion_formats: Vec<String>,
    pub library_index: String,
    /// Tâches de la note demandée.
    pub jobs: Vec<JobRecord>,
    pub quiz: Option<QuizRecord>,
    pub chat: ChatRecord,
    pub threads: Vec<ThreadRecord>,
    pub mcp: Option<McpRecord>,
    pub connected_apps: Vec<ConnectedAppRecord>,
    pub youtube: RemoteTaskRecord,
    pub conversion: RemoteTaskRecord,
    /// Dernier signalement d'une réponse.
    pub report: ReportRecord,
}

/// Toast.
#[derive(Clone, Debug, PartialEq)]
pub struct LearnNotice {
    pub text: String,
}

/// Action à exécuter par la coquille.
#[derive(Clone, Debug, PartialEq)]
pub enum LearnAction {
    /// Outil du chat accepté, exécuté par la coquille (`open_note`, `start_recording`,
    /// `open_learn`) : répondre par [`LearnCommand::ChatToolResult`].
    RunTool { tool_call_id: String, tool: String, note_id: Option<String> },
    /// Ouvrir une adresse dans le navigateur (retour du consentement MCP).
    OpenUrl { url: String },
    /// PDF converti par le serveur, à insérer dans la note.
    PdfReady { note_id: String, file_name: String, bytes: Vec<u8> },
    /// Note créée côté serveur (YouTube, outil) : elle arrive par la synchronisation.
    NoteCreated { note_id: String, title: String },
}

/// Commandes (données simples, par `AppCore::dispatch` → `Command::Learn`).
#[derive(Clone, Debug, PartialEq)]
pub enum LearnCommand {
    /// Relit droits, quotas, capacités de conversion et état de l'index.
    Refresh,
    /// Lance une tâche sur une note (déjà synchronisée).
    StartJob { note_id: String, kind: LearnKind, length: Option<String>, count: Option<u32>, difficulty: Option<String>, language: Option<String> },
    CancelJob { note_id: String, kind: LearnKind },
    /// Matériel d'étude déjà produit pour la note.
    LoadStudy { note_id: String },
    /// Insère la synthèse ou les notes complétées en bloc de texte (demande un panneau) ;
    /// `force` : même si la note a changé depuis la demande.
    InsertResult { kind: LearnKind, force: bool },
    QuizStart { note_id: String },
    QuizAnswer { choice: u32 },
    QuizSkip,
    QuizPrevious,
    QuizNext,
    QuizExplain,
    QuizRestart,
    QuizClose,
    /// Nouvelle conversation (note ou toute la bibliothèque).
    ChatOpen { note_id: Option<String> },
    ChatThreads,
    ChatSelect { thread_id: String },
    ChatDelete { thread_id: String },
    ChatAttach { bytes: Vec<u8>, name: String },
    ChatRemoveAttachment { index: u32 },
    ChatSend { text: String, selection: Option<String> },
    ChatAnswerTool { tool_call_id: String, approve: bool },
    ChatToolResult { tool_call_id: String, ok: bool, text: String },
    ChatCancel,
    ChatRetry,
    /// Lien `dowze-note://mcp-consent?request_id=…[&client=…&scope=…]`.
    McpOpen { link: String },
    McpAnswer { approve: bool, allow_write: bool },
    McpClose,
    ConnectedApps,
    RevokeApp { app_id: String },
    YoutubeImport { url: String, language: Option<String> },
    ConvertOffice { note_id: String, bytes: Vec<u8>, file_name: String },
    /// Signale une réponse de l'IA (`POST /v1/ai/reports`). `reason` ∈ [`REPORT_REASONS`] ;
    /// `comment` ≤ 1 000 caractères (tronqué). Chat : `turn_index` du message
    /// ([`ChatMessageRecord::turn_index`]), jamais sa position dans le fil.
    ReportAnswer { target: ReportTarget, id: String, turn_index: Option<i32>, reason: String, comment: Option<String> },
}

/// Réponse immédiate.
#[derive(Clone, Debug, PartialEq)]
pub enum LearnReply {
    Ok,
    /// Bloc inséré (`site:compteur`).
    Inserted { id: String },
    Error(LearnError),
}

// ------------------------------------------------------------------ service

#[derive(Clone, Debug)]
enum Req {
    Entitlements,
    ConversionCaps,
    LibraryIndex,
    JobCreate { note: String, kind: LearnKind },
    JobEvents { note: String, kind: LearnKind },
    JobGet { note: String, kind: LearnKind },
    Fire,
    Study { note: String },
    Session,
    Explain { index: usize },
    ThreadCreate { then: AfterThread },
    Threads,
    ThreadLoad,
    ThreadDelete,
    Attachment { index: usize },
    Turn { body: Value, retried: bool },
    McpConsent,
    Apps,
    YoutubeCreate,
    YoutubeGet,
    ConvertPrepare,
    ConvertUpload,
    ConvertCreate,
    ConvertGet,
    ConvertDownload,
    Report,
}

#[derive(Clone, Debug)]
enum AfterThread {
    Send { text: String, selection: Option<String> },
    Upload,
}

#[derive(Default)]
struct NoteJobs {
    jobs: BTreeMap<LearnKind, JobRecord>,
    /// Empreinte du texte de la note au moment de la demande (« Compléter mes notes »).
    fingerprints: HashMap<LearnKind, u64>,
}

#[derive(Default)]
struct Quiz {
    note: String,
    questions: Vec<QuizQuestion>,
    index: usize,
    chosen: Vec<Option<u32>>,
    skipped: Vec<bool>,
    session: Option<String>,
    extra: HashMap<usize, String>,
    explaining: bool,
    finished: bool,
}

struct Pending {
    bytes: Vec<u8>,
    rec: AttachmentRecord,
    sha: Option<String>,
}

#[derive(Default)]
struct Chat {
    rec: ChatRecord,
    next_turn: i64,
    attachments: Vec<Pending>,
    /// Flux en cours (requête).
    stream: Option<u64>,
    /// Prochain texte reçu : nouveau message de l'assistant.
    new_assistant: bool,
    last_send: Option<(String, Option<String>)>,
}

#[derive(Default)]
struct Convert {
    note: String,
    file_name: String,
    sha: String,
    job: String,
    bytes: Vec<u8>,
}

/// Service Learn / IA : un par application.
pub struct LearnService {
    base: String,
    token: String,
    client: String,
    transport: Option<Box<dyn LearnTransport>>,
    reqs: HashMap<u64, Req>,
    notes: HashMap<String, NoteJobs>,
    job_ids: HashMap<String, (String, LearnKind)>,
    last_event: HashMap<String, String>,
    quiz: Option<Quiz>,
    chat: Chat,
    threads: Vec<ThreadRecord>,
    quota: Option<QuotaRecord>,
    conversion_available: bool,
    conversion_formats: Vec<String>,
    library_index: String,
    mcp: Option<McpRecord>,
    apps: Vec<ConnectedAppRecord>,
    youtube: RemoteTaskRecord,
    youtube_job: String,
    conversion: RemoteTaskRecord,
    report: ReportRecord,
    convert: Convert,
    notices: Vec<LearnNotice>,
    actions: Vec<LearnAction>,
    /// Tâches suivies par interrogation (flux coupé) : prochaine relecture (ms).
    polling: HashMap<String, i64>,
    now: i64,
    changed: bool,
}

impl Default for LearnService {
    fn default() -> Self {
        LearnService {
            base: String::new(),
            token: String::new(),
            client: CLIENT_HEADER.to_string(),
            transport: None,
            reqs: HashMap::new(),
            notes: HashMap::new(),
            job_ids: HashMap::new(),
            last_event: HashMap::new(),
            quiz: None,
            chat: Chat::default(),
            threads: Vec::new(),
            quota: None,
            conversion_available: false,
            conversion_formats: Vec::new(),
            library_index: String::new(),
            mcp: None,
            apps: Vec::new(),
            youtube: RemoteTaskRecord::default(),
            youtube_job: String::new(),
            conversion: RemoteTaskRecord::default(),
            report: ReportRecord::default(),
            convert: Convert::default(),
            notices: Vec::new(),
            actions: Vec::new(),
            polling: HashMap::new(),
            now: 0,
            changed: false,
        }
    }
}

fn text_setting(store: &dyn LibraryStore, key: &str) -> String {
    store.setting(key).ok().flatten().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default()
}

fn tool_prompt(tool: &str, args: &Value) -> String {
    match tool {
        "start_recording" => crate::i18n::t("ai-approve-record"),
        "open_note" => crate::i18n::t("ai-approve-open-note"),
        "create_note" => match args["title"].as_str() {
            Some(t) => crate::i18n::t_args("ai-approve-create-note-named", &[("title", t.into())]),
            None => crate::i18n::t("ai-approve-create-note"),
        },
        "read_note" => crate::i18n::t("ai-approve-read-note"),
        "open_learn" => crate::i18n::t("ai-approve-open-study"),
        other => crate::i18n::t_args("ai-approve-tool", &[("tool", other.into())]),
    }
}

fn tool_outcome(tool: &str, approved: bool) -> String {
    let (yes, no) = match tool {
        "start_recording" => ("ai-tool-record-ok", "ai-tool-record-denied"),
        "open_note" => ("ai-tool-open-ok", "ai-tool-open-denied"),
        "create_note" => ("ai-tool-create-ok", "ai-tool-create-denied"),
        "read_note" => ("ai-tool-read-ok", "ai-tool-read-denied"),
        "open_learn" => ("ai-tool-study-ok", "ai-tool-open-denied"),
        _ => ("ai-tool-ok", "ai-tool-denied"),
    };
    crate::i18n::t(if approved { yes } else { no })
}

fn counter_label(key: &str) -> String {
    crate::i18n::t(match key {
        "ai_actions" => "ai-usage-actions",
        "ai_summaries" => "ai-usage-summaries",
        "ai_question_uploads" => "ai-usage-uploads",
        "youtube_imports" => "ai-usage-youtube",
        "flashcard_imports" => "ai-usage-flashcards",
        "transcription_seconds" => "ai-usage-transcription",
        _ => "ai-usage-other",
    })
}

fn hex_sha512(bytes: &[u8]) -> String {
    nb_store::sha512(bytes).to_string()
}

fn office_mime(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "doc" => "application/msword",
        "ppt" => "application/vnd.ms-powerpoint",
        "xls" => "application/vnd.ms-excel",
        "odt" => "application/vnd.oasis.opendocument.text",
        "odp" => "application/vnd.oasis.opendocument.presentation",
        "ods" => "application/vnd.oasis.opendocument.spreadsheet",
        "rtf" => "application/rtf",
        "csv" => "text/csv",
        _ => "application/octet-stream",
    }
}

fn image_mime(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG") {
        Some("image/png")
    } else if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if b.starts_with(b"GIF8") {
        Some("image/gif")
    } else if b.len() > 12 && &b[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

impl LearnService {
    /// Service lu dans les réglages de la synchronisation (adresse et jeton).
    pub fn load(store: &dyn LibraryStore) -> Self {
        let mut s = LearnService::default();
        s.configure(&text_setting(store, crate::sync::URL_KEY), &text_setting(store, crate::sync::TOKEN_KEY));
        s
    }

    /// Change le serveur (adresse de synchronisation ou HTTP) et le jeton.
    pub fn configure(&mut self, url: &str, token: &str) {
        let base = http_base(url);
        if base != self.base {
            if let Some(t) = self.transport.as_mut() {
                for id in self.reqs.keys() {
                    t.cancel(*id);
                }
            }
            self.reqs.clear();
            self.quota = None;
            self.threads.clear();
            self.chat = Chat::default();
        }
        self.base = base;
        self.token = token.trim().to_string();
        self.changed = true;
    }

    /// En-tête `Dowze-Note-Client` (plateforme de la coquille).
    pub fn set_client_header(&mut self, h: &str) {
        self.client = h.to_string();
    }

    pub fn set_transport(&mut self, t: Box<dyn LearnTransport>) {
        self.transport = Some(t);
    }

    /// Rend le transport (changement de réglages).
    pub fn into_transport(self) -> Option<Box<dyn LearnTransport>> {
        self.transport
    }

    /// Transport par défaut de la plateforme (natif : fils HTTP).
    pub fn with_default_transport(self) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut s = self;
            s.transport = Some(Box::new(http::HttpThreadTransport::default()));
            s
        }
        #[cfg(target_arch = "wasm32")]
        self
    }

    /// Serveur réglé.
    pub fn enabled(&self) -> bool {
        !self.base.is_empty()
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    fn send(&mut self, method: &str, path: &str, body: Option<Value>, sse: bool, req: Req) -> Result<u64, LearnError> {
        let bytes = body.map(|b| b.to_string().into_bytes());
        self.send_raw(method, path, bytes, "application/json", sse, req, None)
    }

    #[allow(clippy::too_many_arguments)]
    fn send_raw(&mut self, method: &str, path: &str, body: Option<Vec<u8>>, content_type: &str, sse: bool, req: Req, last_event: Option<String>) -> Result<u64, LearnError> {
        if !self.enabled() {
            return Err(LearnError::of("server_off"));
        }
        let Some(t) = self.transport.as_mut() else { return Err(LearnError::of("offline")) };
        let mut headers = vec![("Dowze-Note-Client".to_string(), self.client.clone())];
        if !self.token.is_empty() {
            headers.push(("Authorization".into(), format!("Bearer {}", self.token)));
        }
        if body.is_some() {
            headers.push(("Content-Type".into(), content_type.to_string()));
        }
        if let Some(l) = last_event {
            headers.push(("Last-Event-ID".into(), l));
        }
        let id = t.start(HttpRequest { method: method.into(), url: format!("{}{}", self.base, path), headers, body, sse });
        self.reqs.insert(id, req);
        Ok(id)
    }

    fn notice(&mut self, text: impl Into<String>) {
        self.notices.push(LearnNotice { text: text.into() });
    }

    /// Toasts en attente.
    pub fn take_notices(&mut self) -> Vec<LearnNotice> {
        std::mem::take(&mut self.notices)
    }

    /// Actions en attente pour la coquille.
    pub fn take_actions(&mut self) -> Vec<LearnAction> {
        std::mem::take(&mut self.actions)
    }

    /// Requêtes en vol ou tâches suivies par interrogation.
    pub fn busy(&self) -> bool {
        !self.reqs.is_empty() || !self.polling.is_empty()
    }

    // ------------------------------------------------------------- commandes

    /// Exécute une commande (sans contexte de note pour `StartJob` / `InsertResult` : voir
    /// [`LearnService::start_job`] et [`LearnService::result_markdown`]).
    pub fn command(&mut self, cmd: LearnCommand, now: i64) -> LearnReply {
        self.now = now;
        self.changed = true;
        let r = self.run_command(cmd);
        match r {
            Ok(()) => LearnReply::Ok,
            Err(e) => LearnReply::Error(e),
        }
    }

    fn run_command(&mut self, cmd: LearnCommand) -> Result<(), LearnError> {
        match cmd {
            LearnCommand::Refresh => {
                self.send("GET", "/v1/me/entitlements", None, false, Req::Entitlements)?;
                self.send("GET", "/v1/conversions/capabilities", None, false, Req::ConversionCaps)?;
                self.send("GET", "/v1/chat/library-index", None, false, Req::LibraryIndex)?;
            }
            LearnCommand::StartJob { note_id, kind, length, count, difficulty, language } => {
                self.start_job(&note_id, kind, JobOptions { length, count, difficulty, language }, JobContext::default())?;
            }
            LearnCommand::CancelJob { note_id, kind } => {
                let job = self.notes.get(&note_id).and_then(|n| n.jobs.get(&kind)).map(|j| j.job_id.clone()).unwrap_or_default();
                let streams: Vec<u64> = self.reqs.iter().filter(|(_, r)| matches!(r, Req::JobEvents { note, kind: k } if *note == note_id && *k == kind)).map(|(id, _)| *id).collect();
                for s in streams {
                    self.reqs.remove(&s);
                    if let Some(t) = self.transport.as_mut() {
                        t.cancel(s);
                    }
                }
                if !job.is_empty() {
                    self.polling.remove(&job);
                    self.send("DELETE", &format!("/v1/ai/jobs/{job}"), None, false, Req::Fire)?;
                }
                if let Some(j) = self.notes.get_mut(&note_id).and_then(|n| n.jobs.get_mut(&kind)) {
                    j.state = JobState::Cancelled;
                    j.status.clear();
                    j.partial.clear();
                }
            }
            LearnCommand::LoadStudy { note_id } => {
                let path = format!("/v1/study/notes/{note_id}");
                self.send("GET", &path, None, false, Req::Study { note: note_id })?;
            }
            LearnCommand::InsertResult { .. } => return Err(LearnError::of("no_result")),
            LearnCommand::QuizStart { note_id } => {
                let qs = self.notes.get(&note_id).and_then(|n| n.jobs.get(&LearnKind::Quiz)).map(|j| j.questions.clone()).unwrap_or_default();
                if qs.is_empty() {
                    return Err(LearnError::of("no_result"));
                }
                let n = qs.len();
                self.quiz = Some(Quiz { note: note_id.clone(), questions: qs, chosen: vec![None; n], skipped: vec![false; n], ..Default::default() });
                let _ = self.send("POST", "/v1/study/sessions", Some(json!({ "note_id": note_id, "mode": "practice_choice" })), false, Req::Session);
            }
            LearnCommand::QuizAnswer { choice } => {
                let Some(q) = self.quiz.as_mut() else { return Err(LearnError::of("no_result")) };
                let i = q.index;
                if q.chosen.get(i).copied().flatten().is_some() || i >= q.questions.len() {
                    return Ok(());
                }
                q.chosen[i] = Some(choice);
                q.skipped[i] = false;
                let qq = &q.questions[i];
                let outcome = if choice == qq.answer { "correct" } else { "incorrect" };
                let body = json!({ "answers": [{ "question_id": qq.id, "answer": qq.choices.get(choice as usize).cloned().unwrap_or_default(), "outcome": outcome }] });
                if let Some(s) = q.session.clone() {
                    let _ = self.send("PATCH", &format!("/v1/study/sessions/{s}"), Some(body), false, Req::Fire);
                }
            }
            LearnCommand::QuizSkip => {
                if let Some(q) = self.quiz.as_mut() {
                    let i = q.index;
                    if i < q.questions.len() && q.chosen[i].is_none() {
                        q.skipped[i] = true;
                        let id = q.questions[i].id.clone();
                        if let Some(s) = q.session.clone() {
                            let _ = self.send("PATCH", &format!("/v1/study/sessions/{s}"), Some(json!({ "answers": [{ "question_id": id, "outcome": "skipped" }] })), false, Req::Fire);
                        }
                    }
                    self.quiz_next();
                }
            }
            LearnCommand::QuizNext => self.quiz_next(),
            LearnCommand::QuizPrevious => {
                if let Some(q) = self.quiz.as_mut() {
                    q.index = q.index.saturating_sub(1);
                    q.finished = false;
                }
            }
            LearnCommand::QuizExplain => {
                let Some(q) = self.quiz.as_mut() else { return Err(LearnError::of("no_result")) };
                let i = q.index;
                let Some(qq) = q.questions.get(i).cloned() else { return Ok(()) };
                q.explaining = true;
                let given = q.chosen[i].and_then(|c| qq.choices.get(c as usize).cloned()).unwrap_or_default();
                let body = json!({ "question": qq.question, "answer": given, "correct_answer": qq.choices.get(qq.answer as usize).cloned().unwrap_or_default() });
                self.send("POST", &format!("/v1/study/questions/{}/explain", qq.id), Some(body), false, Req::Explain { index: i })?;
            }
            LearnCommand::QuizRestart => {
                if let Some(q) = self.quiz.as_mut() {
                    let n = q.questions.len();
                    q.index = 0;
                    q.chosen = vec![None; n];
                    q.skipped = vec![false; n];
                    q.finished = false;
                    q.extra.clear();
                }
            }
            LearnCommand::QuizClose => {
                if let Some(q) = self.quiz.take() {
                    if let Some(s) = q.session {
                        let _ = self.send("PATCH", &format!("/v1/study/sessions/{s}"), Some(json!({ "answers": [], "state": "done" })), false, Req::Fire);
                    }
                }
            }
            LearnCommand::ChatOpen { note_id } => {
                if let Some(s) = self.chat.stream.take() {
                    self.reqs.remove(&s);
                    if let Some(t) = self.transport.as_mut() {
                        t.cancel(s);
                    }
                }
                self.chat = Chat::default();
                self.chat.rec.note_id = note_id.unwrap_or_default();
                if !self.enabled() {
                    return Err(LearnError::of("server_off"));
                }
            }
            LearnCommand::ChatThreads => {
                self.send("GET", "/v1/chat/threads", None, false, Req::Threads)?;
            }
            LearnCommand::ChatSelect { thread_id } => {
                self.chat = Chat::default();
                self.chat.rec.thread_id = thread_id.clone();
                self.send("GET", &format!("/v1/chat/threads/{thread_id}"), None, false, Req::ThreadLoad)?;
            }
            LearnCommand::ChatDelete { thread_id } => {
                self.threads.retain(|t| t.thread_id != thread_id);
                if self.chat.rec.thread_id == thread_id {
                    let note = self.chat.rec.note_id.clone();
                    self.chat = Chat::default();
                    self.chat.rec.note_id = note;
                }
                self.send("DELETE", &format!("/v1/chat/threads/{thread_id}"), None, false, Req::ThreadDelete)?;
            }
            LearnCommand::ChatAttach { bytes, name } => {
                if self.chat.attachments.len() >= MAX_ATTACHMENTS {
                    return Err(LearnError::of("attachments_limit"));
                }
                if image_mime(&bytes).is_none() {
                    return Err(LearnError::of("attachment_type"));
                }
                if bytes.len() > MAX_ATTACHMENT_BYTES {
                    return Err(LearnError::of("attachment_too_large"));
                }
                if !self.enabled() {
                    return Err(LearnError::of("server_off"));
                }
                let sha = hex_sha512(&bytes);
                if self.chat.attachments.iter().any(|a| a.sha.as_deref() == Some(sha.as_str()) || hex_sha512(&a.bytes) == sha) {
                    return Ok(());
                }
                let rec = AttachmentRecord { name, size: bytes.len() as u32, state: 0 };
                self.chat.attachments.push(Pending { bytes, rec, sha: None });
                if self.chat.rec.thread_id.is_empty() {
                    if !self.reqs.values().any(|r| matches!(r, Req::ThreadCreate { .. })) {
                        self.create_thread(AfterThread::Upload)?;
                    }
                } else {
                    self.upload_pending()?;
                }
            }
            LearnCommand::ChatRemoveAttachment { index } => {
                if (index as usize) < self.chat.attachments.len() {
                    self.chat.attachments.remove(index as usize);
                }
            }
            LearnCommand::ChatSend { text, selection } => {
                if text.trim().is_empty() && self.chat.attachments.is_empty() {
                    return Ok(());
                }
                if self.chat.stream.is_some() || self.chat.rec.status == ChatStatus::Thinking {
                    return Err(LearnError::of("busy"));
                }
                if self.chat.attachments.iter().any(|a| a.rec.state == 0) {
                    return Err(LearnError::of("attachment_pending"));
                }
                if self.chat.rec.thread_id.is_empty() {
                    self.chat.rec.status = ChatStatus::Thinking;
                    self.chat.rec.status_text = crate::i18n::t("ai-progress-thinking");
                    self.create_thread(AfterThread::Send { text, selection })?;
                } else {
                    self.send_user_turn(text, selection)?;
                }
            }
            LearnCommand::ChatAnswerTool { tool_call_id, approve } => {
                let Some((executor, tool, args)) = self.find_tool(&tool_call_id).map(|t| (t.executor.clone(), t.tool.clone(), t.args.clone())) else {
                    return Err(LearnError::of("not_found"));
                };
                if let Some(t) = self.find_tool_mut(&tool_call_id) {
                    t.state = if approve { ToolState::Running } else { ToolState::Denied };
                    t.outcome = if approve { String::new() } else { tool_outcome(&tool, false) };
                }
                if approve && executor == "client" {
                    let args: Value = serde_json::from_str(&args).unwrap_or(Value::Null);
                    self.actions.push(LearnAction::RunTool { tool_call_id, tool, note_id: args["note_id"].as_str().map(String::from) });
                } else {
                    self.post_tool_result(&tool_call_id, approve, None)?;
                }
            }
            LearnCommand::ChatToolResult { tool_call_id, ok, text } => {
                let tool = self.find_tool(&tool_call_id).map(|t| t.tool.clone()).unwrap_or_default();
                if let Some(t) = self.find_tool_mut(&tool_call_id) {
                    t.state = if ok { ToolState::Done } else { ToolState::Failed };
                    t.outcome = if ok { tool_outcome(&tool, true) } else { crate::i18n::t_args("ai-failed", &[("detail", text.clone().into())]) };
                }
                self.post_tool_result(&tool_call_id, true, Some(if ok { text } else { crate::i18n::t_args("ai-failed", &[("detail", text.clone().into())]) }))?;
            }
            LearnCommand::ChatCancel => {
                if let Some(s) = self.chat.stream.take() {
                    self.reqs.remove(&s);
                    if let Some(t) = self.transport.as_mut() {
                        t.cancel(s);
                    }
                }
                if let Some(m) = self.chat.rec.messages.iter_mut().rev().find(|m| m.role == "assistant") {
                    if m.streaming {
                        m.streaming = false;
                        m.cancelled = true;
                    }
                }
                self.chat.rec.status = ChatStatus::Idle;
                self.chat.rec.status_text.clear();
                let tid = self.chat.rec.thread_id.clone();
                if !tid.is_empty() {
                    let _ = self.send("POST", &format!("/v1/chat/threads/{tid}/cancel"), None, false, Req::Fire);
                }
            }
            LearnCommand::ChatRetry => {
                let Some((text, sel)) = self.chat.last_send.clone() else { return Ok(()) };
                // Le message en échec et la réponse incomplète sont retirés avant de rejouer.
                while self.chat.rec.messages.last().is_some_and(|m| m.role == "assistant" && (m.error.is_some() || m.cancelled || m.text.is_empty())) {
                    self.chat.rec.messages.pop();
                }
                if self.chat.rec.messages.last().is_some_and(|m| m.role == "user") {
                    self.chat.rec.messages.pop();
                }
                self.chat.rec.error = None;
                self.send_user_turn(text, sel)?;
            }
            LearnCommand::McpOpen { link } => {
                let q = link.split_once('?').map(|(_, q)| q).unwrap_or(link.as_str());
                let mut rec = McpRecord {
                    client_name: crate::i18n::t("ai-connector-default-name"),
                    grants: vec![crate::i18n::t("ai-connector-scope-search"), crate::i18n::t("ai-connector-scope-read"), crate::i18n::t("ai-connector-scope-transcripts")],
                    ..Default::default()
                };
                for kv in q.split('&') {
                    let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
                    let v = percent_decode(v);
                    match k {
                        "request_id" => rec.request_id = v,
                        "client" | "client_name" => rec.client_name = v,
                        "scope" => rec.write_requested = v.split([' ', '+']).any(|s| s == "notes.write"),
                        _ => {}
                    }
                }
                if rec.request_id.is_empty() {
                    return Err(LearnError::from_code("invalid_request", &Value::Null));
                }
                self.mcp = Some(rec);
            }
            LearnCommand::McpAnswer { approve, allow_write } => {
                let Some(m) = self.mcp.as_mut() else { return Ok(()) };
                m.state = 1;
                let body = json!({ "request_id": m.request_id, "approve": approve, "allow_write": allow_write && m.write_requested });
                self.send("POST", "/v1/mcp/oauth/consent", Some(body), false, Req::McpConsent)?;
            }
            LearnCommand::McpClose => self.mcp = None,
            LearnCommand::ConnectedApps => {
                self.send("GET", "/v1/me/connected-apps", None, false, Req::Apps)?;
            }
            LearnCommand::RevokeApp { app_id } => {
                self.apps.retain(|a| a.app_id != app_id);
                self.send("DELETE", &format!("/v1/me/connected-apps/{app_id}"), None, false, Req::Fire)?;
            }
            LearnCommand::ReportAnswer { target, id, turn_index, reason, comment } => {
                if !REPORT_REASONS.contains(&reason.as_str()) {
                    return Err(LearnError { code: "invalid_request".into(), title: crate::i18n::t("ai-report-unknown-reason"), ..Default::default() });
                }
                let comment: Option<String> = comment.map(|c| c.trim().chars().take(1000).collect::<String>()).filter(|c| !c.is_empty());
                let (body, key) = match target {
                    ReportTarget::Chat => {
                        let thread = if id.is_empty() { self.chat.rec.thread_id.clone() } else { id };
                        let Some(turn) = turn_index.filter(|_| !thread.is_empty()) else {
                            return Err(LearnError { code: "invalid_request".into(), title: crate::i18n::t("ai-report-answer-missing-title"), detail: crate::i18n::t("ai-report-answer-missing-body"), ..Default::default() });
                        };
                        (json!({ "target": "chat", "thread_id": thread, "turn_index": turn, "reason": reason, "comment": comment }), format!("chat:{thread}:{turn}"))
                    }
                    ReportTarget::Job => {
                        if id.is_empty() {
                            return Err(LearnError { code: "invalid_request".into(), title: crate::i18n::t("ai-report-result-missing"), ..Default::default() });
                        }
                        (json!({ "target": "job", "job_id": id, "reason": reason, "comment": comment }), format!("job:{id}"))
                    }
                };
                self.report = ReportRecord { state: ReportState::Sending, key };
                self.send("POST", "/v1/ai/reports", Some(body), false, Req::Report)?;
            }
            LearnCommand::YoutubeImport { url, language } => {
                if !(url.contains("youtube.com/") || url.contains("youtu.be/")) {
                    return Err(LearnError { code: "invalid_request".into(), title: crate::i18n::t("ai-youtube-invalid"), ..Default::default() });
                }
                self.youtube = RemoteTaskRecord { state: 1, label: crate::i18n::t("ai-progress-youtube"), ..Default::default() };
                self.send("POST", "/v1/youtube/imports", Some(json!({ "url": url, "language": language })), false, Req::YoutubeCreate)?;
            }
            LearnCommand::ConvertOffice { note_id, bytes, file_name } => {
                let sha = hex_sha512(&bytes);
                let body = json!({ "sha512": sha, "size_bytes": bytes.len(), "mime": office_mime(&file_name), "note_id": note_id });
                self.convert = Convert { note: note_id, file_name: file_name.clone(), sha, job: String::new(), bytes };
                self.conversion = RemoteTaskRecord { state: 1, label: crate::i18n::t("ai-progress-upload"), title: file_name, ..Default::default() };
                self.send("POST", "/v1/assets/prepare", Some(body), false, Req::ConvertPrepare)?;
            }
        }
        Ok(())
    }

    fn quiz_next(&mut self) {
        if let Some(q) = self.quiz.as_mut() {
            if q.index + 1 < q.questions.len() {
                q.index += 1;
            } else {
                q.finished = true;
                if let Some(s) = q.session.clone() {
                    let _ = self.send("PATCH", &format!("/v1/study/sessions/{s}"), Some(json!({ "answers": [], "state": "done" })), false, Req::Fire);
                }
            }
        }
    }

    /// Lance une tâche avec le contexte de la note (empreinte du texte, nombre de mots).
    pub fn start_job(&mut self, note_id: &str, kind: LearnKind, opts: JobOptions, ctx: JobContext) -> Result<(), LearnError> {
        if !self.enabled() {
            return Err(LearnError::of("server_off"));
        }
        if self.quota.as_ref().is_some_and(|q| q.exhausted) {
            let e = LearnError::of("quota_exceeded");
            self.set_job_error(note_id, kind, e.clone());
            return Err(e);
        }
        if ctx.words > MAX_INPUT_WORDS {
            self.notice(LearnError::of("input_too_long").detail);
        }
        let mut options = json!({});
        if let Some(l) = &opts.length {
            options["length"] = json!(l);
        }
        if let Some(c) = opts.count {
            options["count"] = json!(c.clamp(1, 200));
        }
        if let Some(d) = &opts.difficulty {
            options["difficulty"] = json!(d);
        }
        // Fiches : écrites par le serveur dans la note (synchronisation). Notes complétées :
        // insérées par le client (une étape d'annulation, contrôle des modifications).
        match kind {
            LearnKind::Flashcards => options["add_to_note"] = json!(true),
            LearnKind::FinishNotes => options["add_to_note"] = json!(false),
            _ => {}
        }
        let body = json!({ "kind": kind.api(), "sources": [{ "type": "note", "ref": note_id }], "language": opts.language, "options": options });
        let nj = self.notes.entry(note_id.to_string()).or_default();
        if let Some(fp) = ctx.fingerprint {
            nj.fingerprints.insert(kind, fp);
        }
        nj.jobs.insert(kind, JobRecord { kind: Some(kind), state: JobState::Queued, status: crate::i18n::t("ai-progress-waiting"), ..Default::default() });
        self.changed = true;
        match self.send("POST", "/v1/ai/jobs", Some(body), false, Req::JobCreate { note: note_id.to_string(), kind }) {
            Ok(_) => Ok(()),
            Err(e) => {
                self.set_job_error(note_id, kind, e.clone());
                Err(e)
            }
        }
    }

    fn set_job_error(&mut self, note: &str, kind: LearnKind, e: LearnError) {
        let j = self.notes.entry(note.to_string()).or_default().jobs.entry(kind).or_insert_with(|| JobRecord { kind: Some(kind), ..Default::default() });
        j.state = JobState::Failed;
        j.status.clear();
        if e.code == "quota_exceeded" {
            if let Some(q) = self.quota.as_mut() {
                q.exhausted = true;
            }
        }
        j.error = Some(e);
    }

    /// Erreur d'insertion (p. ex. `note_changed`) attachée au résultat, qui reste affiché.
    pub fn mark_insert_error(&mut self, note_id: &str, kind: LearnKind, e: Option<LearnError>) {
        if let Some(j) = self.notes.get_mut(note_id).and_then(|n| n.jobs.get_mut(&kind)) {
            j.error = e;
            self.changed = true;
        }
    }

    /// Markdown à insérer pour un résultat (synthèse, notes complétées, points clés, actions) et
    /// empreinte de la note au moment de la demande.
    pub fn result_markdown(&self, note_id: &str, kind: LearnKind) -> Option<(String, Option<u64>)> {
        let nj = self.notes.get(note_id)?;
        let j = nj.jobs.get(&kind).filter(|j| j.state == JobState::Succeeded)?;
        let md = match kind {
            LearnKind::Summary => {
                let mut md = j.markdown.clone();
                if !j.action_items.is_empty() && !md.contains(&crate::i18n::t("ai-todo")) {
                    md.push_str(&format!("\n\n### {}\n\n", crate::i18n::t("ai-todo")));
                    for a in &j.action_items {
                        md.push_str(&format!("- [ ] {a}\n"));
                    }
                }
                md
            }
            _ => j.markdown.clone(),
        };
        (!md.trim().is_empty()).then_some((md, nj.fingerprints.get(&kind).copied()))
    }

    fn create_thread(&mut self, then: AfterThread) -> Result<(), LearnError> {
        let note = self.chat.rec.note_id.clone();
        let body = if note.is_empty() { json!({ "scope": "library" }) } else { json!({ "scope": "note", "note_id": note }) };
        self.send("POST", "/v1/chat/threads", Some(body), false, Req::ThreadCreate { then })?;
        Ok(())
    }

    fn upload_pending(&mut self) -> Result<(), LearnError> {
        let tid = self.chat.rec.thread_id.clone();
        let todo: Vec<(usize, Vec<u8>)> = self
            .chat
            .attachments
            .iter()
            .enumerate()
            .filter(|(_, a)| a.rec.state == 0 && !self.reqs.values().any(|r| matches!(r, Req::Attachment { .. })))
            .map(|(i, a)| (i, a.bytes.clone()))
            .collect();
        for (i, b) in todo {
            let mime = image_mime(&b).unwrap_or("application/octet-stream");
            self.send_raw("POST", &format!("/v1/chat/threads/{tid}/attachments"), Some(b), mime, false, Req::Attachment { index: i }, None)?;
        }
        Ok(())
    }

    fn send_user_turn(&mut self, text: String, selection: Option<String>) -> Result<(), LearnError> {
        let tid = self.chat.rec.thread_id.clone();
        let shas: Vec<String> = self.chat.attachments.iter().filter_map(|a| a.sha.clone()).collect();
        let mut ctx = json!({});
        if !self.chat.rec.note_id.is_empty() {
            ctx["note_id"] = json!(self.chat.rec.note_id);
        }
        if let Some(s) = &selection {
            ctx["selection"] = json!(s);
        }
        let body = json!({ "turn_index": self.chat.next_turn, "role": "user", "text": text, "attachments": shas, "context": ctx });
        self.chat.last_send = Some((text.clone(), selection));
        let turn = i32::try_from(self.chat.next_turn).ok();
        self.chat.rec.messages.push(ChatMessageRecord { role: "user".into(), text, attachments: shas.len() as u32, turn_index: turn, ..Default::default() });
        self.chat.attachments.clear();
        self.chat.rec.error = None;
        self.chat.rec.status = ChatStatus::Thinking;
        self.chat.rec.status_text = crate::i18n::t("ai-progress-thinking");
        self.chat.new_assistant = true;
        let path = format!("/v1/chat/threads/{tid}/turns");
        let id = self.send("POST", &path, Some(body.clone()), true, Req::Turn { body, retried: false })?;
        self.chat.stream = Some(id);
        Ok(())
    }

    fn post_tool_result(&mut self, call: &str, approved: bool, text: Option<String>) -> Result<(), LearnError> {
        let tid = self.chat.rec.thread_id.clone();
        let mut body = json!({ "turn_index": self.chat.next_turn, "role": "tool_result", "tool_call_id": call, "approved": approved });
        if let Some(t) = text {
            body["text"] = json!(t);
        }
        self.chat.new_assistant = true;
        self.chat.rec.status = ChatStatus::Thinking;
        self.chat.rec.status_text = crate::i18n::t("ai-progress-thinking");
        let path = format!("/v1/chat/threads/{tid}/turns");
        let id = self.send("POST", &path, Some(body.clone()), true, Req::Turn { body, retried: false })?;
        self.chat.stream = Some(id);
        Ok(())
    }

    fn find_tool(&self, id: &str) -> Option<&ToolCallRecord> {
        self.chat.rec.messages.iter().flat_map(|m| m.tools.iter()).find(|t| t.id == id)
    }

    fn find_tool_mut(&mut self, id: &str) -> Option<&mut ToolCallRecord> {
        self.chat.rec.messages.iter_mut().flat_map(|m| m.tools.iter_mut()).find(|t| t.id == id)
    }

    fn assistant(&mut self) -> &mut ChatMessageRecord {
        if self.chat.new_assistant || !self.chat.rec.messages.last().is_some_and(|m| m.role == "assistant") {
            self.chat.new_assistant = false;
            self.chat.rec.messages.push(ChatMessageRecord { role: "assistant".into(), streaming: true, ..Default::default() });
        }
        self.chat.rec.messages.last_mut().expect("message")
    }

    // ------------------------------------------------------------- horloge

    /// Lit les réponses ; vrai si le modèle de vue a changé.
    pub fn tick(&mut self, now: i64) -> bool {
        self.now = now;
        let events = self.transport.as_mut().map(|t| t.poll()).unwrap_or_default();
        for (id, ev) in events {
            let Some(req) = self.reqs.get(&id).cloned() else { continue };
            if ev.is_final() {
                self.reqs.remove(&id);
            }
            self.changed = true;
            self.handle(id, req, ev);
        }
        // Tâches sans flux (coupé, ou transport sans SSE) : relecture toutes les 2 s.
        let due: Vec<String> = self.polling.iter().filter(|(_, t)| now >= **t).map(|(j, _)| j.clone()).collect();
        for job in due {
            self.polling.insert(job.clone(), now + 2000);
            if let Some((note, kind)) = self.job_ids.get(&job).cloned() {
                if !self.reqs.values().any(|r| matches!(r, Req::JobGet { note: n, kind: k } if *n == note && *k == kind)) {
                    let path = format!("/v1/ai/jobs/{job}");
                    let _ = self.send("GET", &path, None, false, Req::JobGet { note, kind });
                }
            } else if job == self.youtube_job {
                let _ = self.send("GET", &format!("/v1/ai/jobs/{job}"), None, false, Req::YoutubeGet);
            } else if job == self.convert.job {
                let _ = self.send("GET", &format!("/v1/conversions/{job}"), None, false, Req::ConvertGet);
            }
        }
        std::mem::take(&mut self.changed)
    }

    fn handle(&mut self, id: u64, req: Req, ev: HttpEvent) {
        let (status, body) = match &ev {
            HttpEvent::Response { status, body } => (*status, body.clone()),
            HttpEvent::Failed(e) => {
                self.failed(id, req, LearnError { detail: e.clone(), ..LearnError::of("offline") });
                return;
            }
            HttpEvent::SseOpen { .. } => return,
            HttpEvent::Sse { event, data, id: eid } => {
                let v: Value = serde_json::from_str(data).unwrap_or(Value::Null);
                self.sse(id, &req, event, v, eid.clone());
                return;
            }
            HttpEvent::SseEnd => {
                self.sse_end(id, &req);
                return;
            }
        };
        if !(200..300).contains(&status) {
            let e = LearnError::from_response(status, &body);
            // Conflit de tour : relire l'index attendu et rejouer une fois.
            if let (Req::Turn { mut body, retried: false }, Some(next)) = (req.clone(), serde_json::from_slice::<Value>(&body).ok().and_then(|v| v["error"]["details"]["expected_turn_index"].as_i64())) {
                if e.code == "turn_conflict" {
                    self.chat.next_turn = next;
                    body["turn_index"] = json!(next);
                    let tid = self.chat.rec.thread_id.clone();
                    if let Ok(s) = self.send("POST", &format!("/v1/chat/threads/{tid}/turns"), Some(body.clone()), true, Req::Turn { body, retried: true }) {
                        self.chat.stream = Some(s);
                        return;
                    }
                }
            }
            self.failed(id, req, e);
            return;
        }
        let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        match req {
            Req::Entitlements => self.entitlements(&v),
            Req::ConversionCaps => {
                self.conversion_available = v["available"].as_bool().unwrap_or(false);
                self.conversion_formats = v["formats"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            }
            Req::LibraryIndex => {
                self.library_index = match v["state"].as_str() {
                    Some("building") => crate::i18n::t("ai-progress-indexing"),
                    Some("ready") => crate::i18n::t_args("ai-index-ready", &[("count", v["indexed_notes"].as_i64().unwrap_or(0).into())]),
                    _ => String::new(),
                };
            }
            Req::JobCreate { note, kind } => {
                let job = v["job_id"].as_str().unwrap_or("").to_string();
                self.job_ids.insert(job.clone(), (note.clone(), kind));
                if let Some(j) = self.notes.get_mut(&note).and_then(|n| n.jobs.get_mut(&kind)) {
                    j.job_id = job.clone();
                }
                let path = format!("/v1/ai/jobs/{job}/events");
                if self.send("GET", &path, None, true, Req::JobEvents { note, kind }).is_err() {
                    self.polling.insert(job, self.now + 1000);
                }
                if let Some(q) = self.quota.as_mut() {
                    if let Some(c) = q.counters.iter_mut().find(|c| c.key == "ai_actions") {
                        c.used += 1;
                    }
                }
            }
            Req::JobGet { note, kind } => {
                let state = v["state"].as_str().unwrap_or("");
                if matches!(state, "succeeded" | "failed" | "cancelled") {
                    self.polling.remove(v["job_id"].as_str().unwrap_or(""));
                    if state == "succeeded" {
                        self.job_result(&note, kind, &v["result"], true);
                    } else if state == "failed" {
                        self.set_job_error(&note, kind, LearnError::from_code(v["error"]["code"].as_str().unwrap_or("model_error"), &v["error"]));
                    } else if let Some(j) = self.notes.get_mut(&note).and_then(|n| n.jobs.get_mut(&kind)) {
                        j.state = JobState::Cancelled;
                    }
                } else if let Some(j) = self.notes.get_mut(&note).and_then(|n| n.jobs.get_mut(&kind)) {
                    j.state = if state == "running" { JobState::Running } else { JobState::Queued };
                    j.status = if state == "running" { kind.progress_label() } else { crate::i18n::t("ai-progress-waiting") };
                }
            }
            Req::Study { note } => {
                for kind in LearnKind::ALL {
                    if let Some(r) = v.get(kind.api()).map(|x| &x["result"]).filter(|r| !r.is_null()) {
                        let busy = self.notes.get(&note).and_then(|n| n.jobs.get(&kind)).is_some_and(|j| matches!(j.state, JobState::Queued | JobState::Running));
                        if !busy {
                            self.job_result(&note, kind, r, false);
                        }
                    }
                }
            }
            Req::Session => {
                if let Some(q) = self.quiz.as_mut() {
                    q.session = v["session_id"].as_str().map(String::from);
                }
            }
            Req::Explain { index } => {
                if let Some(q) = self.quiz.as_mut() {
                    q.explaining = false;
                    q.extra.insert(index, v["explanation"].as_str().unwrap_or("").to_string());
                }
            }
            Req::ThreadCreate { then } => {
                self.chat.rec.thread_id = v["thread_id"].as_str().unwrap_or("").to_string();
                self.chat.next_turn = 0;
                let _ = self.upload_pending();
                if let AfterThread::Send { text, selection } = then {
                    if let Err(e) = self.send_user_turn(text, selection) {
                        self.chat.rec.error = Some(e);
                        self.chat.rec.status = ChatStatus::Failed;
                    }
                }
            }
            Req::Threads => {
                self.threads = v["items"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .map(|t| ThreadRecord {
                                thread_id: t["thread_id"].as_str().unwrap_or("").into(),
                                title: t["title"].as_str().filter(|s| !s.is_empty()).map(String::from).unwrap_or_else(|| crate::i18n::t("ai-new-conversation")),
                                note_id: t["note_id"].as_str().unwrap_or("").into(),
                                turns: t["turns"].as_u64().unwrap_or(0) as u32,
                            })
                            .collect()
                    })
                    .unwrap_or_default();
            }
            Req::ThreadLoad => self.load_thread(&v),
            Req::Report => {
                let already = v["already_reported"].as_bool().unwrap_or(false);
                self.report.state = if already { ReportState::AlreadyReported } else { ReportState::Sent };
                self.notice(crate::i18n::t(if already { "ai-report-already" } else { "ai-report-sent" }));
            }
            Req::ThreadDelete | Req::Fire => {}
            Req::Attachment { index } => {
                if let Some(a) = self.chat.attachments.get_mut(index) {
                    a.sha = v["sha512"].as_str().map(String::from);
                    a.rec.state = 1;
                }
                let _ = self.upload_pending();
            }
            Req::Turn { .. } => {
                // Réponse non SSE (impossible avec le vrai serveur) : rien à afficher.
                self.chat.stream = None;
                self.chat.rec.status = ChatStatus::Idle;
            }
            Req::McpConsent => {
                if let Some(m) = self.mcp.as_mut() {
                    m.redirect = v["redirect"].as_str().unwrap_or("").to_string();
                    m.state = if m.redirect.contains("error=") { 3 } else { 2 };
                    if !m.redirect.is_empty() {
                        self.actions.push(LearnAction::OpenUrl { url: m.redirect.clone() });
                    }
                }
            }
            Req::Apps => {
                self.apps = v["items"]
                    .as_array()
                    .map(|a| a.iter().map(|x| ConnectedAppRecord { app_id: x["app_id"].as_str().unwrap_or("").into(), name: x["name"].as_str().unwrap_or("").into(), scopes: x["scopes"].as_str().unwrap_or("").into() }).collect())
                    .unwrap_or_default();
            }
            Req::YoutubeCreate => {
                self.youtube_job = v["job_id"].as_str().unwrap_or("").to_string();
                self.youtube.label = crate::i18n::t("ai-progress-captions");
                self.polling.insert(self.youtube_job.clone(), self.now + 500);
            }
            Req::YoutubeGet => match v["state"].as_str() {
                Some("succeeded") => {
                    self.polling.remove(&self.youtube_job);
                    let r = &v["result"];
                    self.youtube = RemoteTaskRecord { state: 2, label: crate::i18n::t("ai-youtube-imported"), title: r["title"].as_str().unwrap_or("").into(), note_id: r["note_id"].as_str().unwrap_or("").into(), error: None };
                    self.notice(crate::i18n::t_args("ai-youtube-imported-body", &[("title", self.youtube.title.clone().into())]));
                    self.actions.push(LearnAction::NoteCreated { note_id: self.youtube.note_id.clone(), title: self.youtube.title.clone() });
                }
                Some("failed") | Some("cancelled") => {
                    self.polling.remove(&self.youtube_job);
                    let e = LearnError::from_code(v["error"]["code"].as_str().unwrap_or("model_error"), &v["error"]);
                    self.youtube = RemoteTaskRecord { state: 3, label: e.title.clone(), error: Some(e), ..Default::default() };
                }
                _ => {}
            },
            Req::ConvertPrepare => {
                if v["state"].as_str() == Some("present") {
                    self.convert_create();
                } else {
                    let (sha, bytes) = (self.convert.sha.clone(), std::mem::take(&mut self.convert.bytes));
                    if let Err(e) = self.send_raw("PUT", &format!("/v1/assets/{sha}"), Some(bytes), "application/octet-stream", false, Req::ConvertUpload, None) {
                        self.conversion_failed(e);
                    }
                }
            }
            Req::ConvertUpload => self.convert_create(),
            Req::ConvertCreate => {
                self.convert.job = v["job_id"].as_str().unwrap_or("").to_string();
                self.conversion.label = crate::i18n::t("ai-progress-convert");
                self.polling.insert(self.convert.job.clone(), self.now + 500);
            }
            Req::ConvertGet => match v["state"].as_str() {
                Some("succeeded") => {
                    self.polling.remove(&self.convert.job);
                    let pdf = v["result"]["pdf_sha512"].as_str().unwrap_or("").to_string();
                    let note = self.convert.note.clone();
                    self.conversion.label = crate::i18n::t("ai-progress-download");
                    if let Err(e) = self.send("GET", &format!("/v1/assets/{pdf}?direct=true&note_id={note}"), None, false, Req::ConvertDownload) {
                        self.conversion_failed(e);
                    }
                }
                Some("failed") | Some("cancelled") => {
                    self.polling.remove(&self.convert.job);
                    self.conversion_failed(LearnError::from_code(v["error"]["code"].as_str().unwrap_or("converter_unavailable"), &v["error"]));
                }
                _ => {}
            },
            Req::ConvertDownload => {
                if body.starts_with(b"%PDF") {
                    self.conversion.state = 2;
                    self.conversion.label = crate::i18n::t("ai-document-converted");
                    let name = format!("{}.pdf", self.convert.file_name.rsplit_once('.').map(|(s, _)| s).unwrap_or(&self.convert.file_name));
                    self.actions.push(LearnAction::PdfReady { note_id: self.convert.note.clone(), file_name: name, bytes: body });
                } else {
                    self.conversion_failed(LearnError::of("converter_unavailable"));
                }
            }
            Req::JobEvents { .. } => {}
        }
    }

    fn convert_create(&mut self) {
        let body = json!({ "sha512": self.convert.sha, "note_id": self.convert.note, "file_name": self.convert.file_name });
        self.conversion.label = crate::i18n::t("ai-progress-convert");
        if let Err(e) = self.send("POST", "/v1/conversions", Some(body), false, Req::ConvertCreate) {
            self.conversion_failed(e);
        }
    }

    fn conversion_failed(&mut self, e: LearnError) {
        self.conversion = RemoteTaskRecord { state: 3, label: e.title.clone(), title: self.convert.file_name.clone(), error: Some(e), ..Default::default() };
    }

    fn failed(&mut self, id: u64, req: Req, e: LearnError) {
        match req {
            Req::Report => {
                let e = if e.code == "rate_limited" {
                    LearnError { title: crate::i18n::t("ai-report-rate-title"), detail: crate::i18n::t("ai-report-rate-body"), retryable: false, ..e }
                } else {
                    e
                };
                self.notice(e.title.clone());
                self.report.state = ReportState::Failed(e);
            }
            Req::JobCreate { note, kind } => self.set_job_error(&note, kind, e),
            Req::JobEvents { note, kind } => {
                // Flux coupé : on interroge la tâche.
                if let Some(job) = self.notes.get(&note).and_then(|n| n.jobs.get(&kind)).map(|j| j.job_id.clone()).filter(|j| !j.is_empty()) {
                    self.polling.insert(job, self.now + 1000);
                } else {
                    self.set_job_error(&note, kind, e);
                }
            }
            Req::JobGet { .. } => {}
            Req::Explain { .. } => {
                if let Some(q) = self.quiz.as_mut() {
                    q.explaining = false;
                }
                self.notice(e.title);
            }
            Req::Turn { .. } | Req::ThreadCreate { .. } => {
                if self.chat.stream == Some(id) {
                    self.chat.stream = None;
                }
                if e.code == "quota_exceeded" {
                    self.chat.rec.quota_blocked = true;
                    if let Some(q) = self.quota.as_mut() {
                        q.exhausted = true;
                    }
                }
                if let Some(m) = self.chat.rec.messages.last_mut() {
                    m.streaming = false;
                }
                // L'erreur s'affiche sous le dernier message de l'utilisateur.
                if let Some(m) = self.chat.rec.messages.iter_mut().rev().find(|m| m.role == "user") {
                    m.error = Some(e.clone());
                }
                self.chat.rec.error = Some(e);
                self.chat.rec.status = ChatStatus::Failed;
                self.chat.rec.status_text.clear();
            }
            Req::Attachment { index } => {
                if let Some(a) = self.chat.attachments.get_mut(index) {
                    a.rec.state = 2;
                }
                self.notice(e.title);
            }
            Req::McpConsent => {
                if let Some(m) = self.mcp.as_mut() {
                    m.state = 4;
                    m.error = Some(e);
                }
            }
            Req::YoutubeCreate | Req::YoutubeGet => {
                self.polling.remove(&self.youtube_job);
                self.youtube = RemoteTaskRecord { state: 3, label: e.title.clone(), error: Some(e), ..Default::default() };
            }
            Req::ConvertPrepare | Req::ConvertUpload | Req::ConvertCreate | Req::ConvertGet | Req::ConvertDownload => self.conversion_failed(e),
            Req::Entitlements | Req::ConversionCaps | Req::LibraryIndex => {
                if req_is_entitlements(&req) && matches!(e.code.as_str(), "unauthenticated" | "offline") {
                    self.notice(crate::i18n::t_args("ai-notice-prefix", &[("text", e.title.clone().into())]));
                }
            }
            Req::Study { .. } | Req::Session | Req::Threads | Req::ThreadLoad | Req::ThreadDelete | Req::Apps | Req::Fire => {
                if !matches!(req, Req::Fire | Req::Session) {
                    self.notice(e.title);
                }
            }
        }
    }

    fn entitlements(&mut self, v: &Value) {
        let caps = &v["capabilities"];
        let counters: Vec<CounterRecord> = v["counters"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|c| {
                        let key = c["key"].as_str().unwrap_or("").to_string();
                        CounterRecord { label: counter_label(&key), key, used: c["used"].as_i64().unwrap_or(0), limit: c["limit"].as_i64(), window: c["window"].as_str().unwrap_or("").into(), resets_at_ms: c["resets_at_ms"].as_i64().unwrap_or(0) }
                    })
                    .collect()
            })
            .unwrap_or_default();
        let ai = counters.iter().find(|c| c.key == "ai_actions");
        let badge = match ai {
            Some(c) => match c.limit {
                Some(l) => crate::i18n::t_args("ai-usage-badge", &[("used", c.used.min(l).into()), ("limit", l.into())]),
                None => crate::i18n::t("ai-usage-unlimited"),
            },
            None => String::new(),
        };
        let exhausted = ai.is_some_and(|c| c.limit.is_some_and(|l| c.used >= l));
        self.quota = Some(QuotaRecord {
            plan: v["plan"].as_str().unwrap_or("").into(),
            badge,
            exhausted,
            ai_summaries: caps["ai_summaries"].as_bool().unwrap_or(false),
            ai_study: caps["ai_study"].as_bool().unwrap_or(false),
            ai_chat: caps["ai_chat"].as_bool().unwrap_or(false),
            youtube_import: caps["youtube_import"].as_bool().unwrap_or(false),
            counters,
        });
        self.chat.rec.quota_blocked = exhausted;
    }

    fn job_result(&mut self, note: &str, kind: LearnKind, r: &Value, announce: bool) {
        let j = self.notes.entry(note.to_string()).or_default().jobs.entry(kind).or_insert_with(|| JobRecord { kind: Some(kind), ..Default::default() });
        j.state = JobState::Succeeded;
        j.status.clear();
        j.error = None;
        let strs = |v: &Value| -> Vec<String> { v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() };
        match kind {
            LearnKind::Summary => {
                j.markdown = r["summary_markdown"].as_str().unwrap_or("").to_string();
                j.key_points = strs(&r["key_points"]);
                j.action_items = strs(&r["action_items"]);
            }
            LearnKind::KeyPoints | LearnKind::ActionItems => j.markdown = r["text"].as_str().unwrap_or("").to_string(),
            LearnKind::Quiz => {
                j.questions = r["questions"]
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .enumerate()
                            .map(|(i, q)| QuizQuestion {
                                id: q["question_id"].as_str().map(String::from).unwrap_or_else(|| format!("q{}", i + 1)),
                                question: q["question"].as_str().unwrap_or("").into(),
                                choices: strs(&q["choices"]),
                                answer: q["answer_index"].as_u64().unwrap_or(0) as u32,
                                explanation: q["explanation"].as_str().unwrap_or("").into(),
                                difficulty: q["difficulty"].as_str().unwrap_or("").into(),
                            })
                            .collect()
                    })
                    .unwrap_or_default();
            }
            LearnKind::Flashcards => {
                j.deck_name = r["deck_name"].as_str().map(String::from).unwrap_or_else(|| crate::i18n::t("ai-deck-default-name"));
                j.card_count = r["cards"].as_array().map_or(0, Vec::len) as u32;
                j.deck_added = r.get("deck_id").is_some_and(|d| !d.is_null());
            }
            LearnKind::FillInBlanks => {
                j.blanks = r["items"].as_array().map(|a| a.iter().map(|x| (x["text_with_blank"].as_str().unwrap_or("").into(), x["answer"].as_str().unwrap_or("").into())).collect()).unwrap_or_default();
            }
            LearnKind::FinishNotes => j.markdown = r["markdown"].as_str().unwrap_or("").to_string(),
        }
        j.partial.clear();
        j.display = markdown_display(&j.markdown);
        j.can_insert = matches!(kind, LearnKind::Summary | LearnKind::KeyPoints | LearnKind::ActionItems | LearnKind::FinishNotes) && !j.markdown.trim().is_empty();
        if announce && kind == LearnKind::Flashcards && j.deck_added {
            let msg = crate::i18n::t_args("ai-deck-added", &[("deck", j.deck_name.clone().into()), ("count", (j.card_count as i64).into())]);
            self.notice(msg);
        }
    }

    fn sse(&mut self, id: u64, req: &Req, event: &str, v: Value, eid: Option<String>) {
        match req {
            Req::JobEvents { note, kind } => {
                if let (Some(e), Some(job)) = (eid, self.notes.get(note).and_then(|n| n.jobs.get(kind)).map(|j| j.job_id.clone())) {
                    self.last_event.insert(job, e);
                }
                let (note, kind) = (note.clone(), *kind);
                match event {
                    "state" => {
                        let st = v["state"].as_str().unwrap_or("");
                        if let Some(j) = self.notes.get_mut(&note).and_then(|n| n.jobs.get_mut(&kind)) {
                            match st {
                                "queued" if j.state != JobState::Failed => {
                                    j.state = JobState::Queued;
                                    j.status = crate::i18n::t(if v["retry_in_ms"].is_null() { "ai-progress-waiting" } else { "ai-progress-retry" });
                                }
                                "running" => {
                                    j.state = JobState::Running;
                                    j.status = kind.progress_label();
                                }
                                "cancelled" => {
                                    j.state = JobState::Cancelled;
                                    j.status.clear();
                                }
                                _ => {}
                            }
                        }
                    }
                    "delta" => {
                        if let Some(j) = self.notes.get_mut(&note).and_then(|n| n.jobs.get_mut(&kind)) {
                            j.partial.push_str(v["text"].as_str().unwrap_or(""));
                            j.state = JobState::Running;
                        }
                    }
                    "result" => self.job_result(&note, kind, &v, true),
                    "error" => self.set_job_error(&note, kind, LearnError::from_code(v["code"].as_str().unwrap_or("model_error"), &v)),
                    _ => {}
                }
            }
            Req::Turn { .. } => {
                if self.chat.stream != Some(id) {
                    return;
                }
                match event {
                    "delta" => {
                        let t = v["text"].as_str().unwrap_or("").to_string();
                        self.chat.rec.status = ChatStatus::Streaming;
                        self.chat.rec.status_text.clear();
                        let m = self.assistant();
                        m.text.push_str(&t);
                        m.streaming = true;
                    }
                    "tool_call" => {
                        let tool = v["tool"].as_str().unwrap_or("").to_string();
                        let rec = ToolCallRecord {
                            id: v["tool_call_id"].as_str().unwrap_or("").into(),
                            prompt: tool_prompt(&tool, &v["args"]),
                            executor: v["executor"].as_str().unwrap_or("client").into(),
                            args: v["args"].to_string(),
                            tool,
                            state: ToolState::Pending,
                            outcome: String::new(),
                        };
                        self.assistant().tools.push(rec);
                    }
                    "tool_result" => {
                        let call = v["tool_call_id"].as_str().unwrap_or("").to_string();
                        if let Some(t) = self.find_tool_mut(&call) {
                            let ok = v["approved"].as_bool().unwrap_or(true) && !v["is_error"].as_bool().unwrap_or(false);
                            if t.state != ToolState::Denied {
                                t.state = if ok { ToolState::Done } else { ToolState::Failed };
                                if t.outcome.is_empty() {
                                    t.outcome = tool_outcome(&t.tool.clone(), ok);
                                }
                            }
                        } else if v["tool"].as_str() == Some("search_notes") {
                            self.chat.rec.status_text = crate::i18n::t("ai-progress-searching");
                            self.assistant().searched = true;
                        }
                    }
                    "citation" => {
                        let n = v["note_id"].as_str().unwrap_or("").to_string();
                        let m = self.assistant();
                        if !n.is_empty() && !m.citations.contains(&n) {
                            m.citations.push(n);
                        }
                    }
                    "done" => {
                        if let Some(n) = v["next_turn_index"].as_i64() {
                            self.chat.next_turn = n;
                        }
                        // Le dernier tour écrit par le serveur est la réponse de l'assistant.
                        let last_turn = v["next_turn_index"].as_i64().and_then(|n| i32::try_from(n - 1).ok());
                        if let Some(m) = self.chat.rec.messages.last_mut() {
                            m.streaming = false;
                            if m.role == "assistant" {
                                m.turn_index = last_turn.or(m.turn_index);
                            }
                        }
                        let pending = matches!(v["stop_reason"].as_str(), Some("tool_call" | "awaiting_tools"));
                        self.chat.rec.status = if pending { ChatStatus::AwaitingTools } else { ChatStatus::Idle };
                        self.chat.rec.status_text.clear();
                        self.chat.stream = None;
                        if v["stop_reason"].as_str() == Some("end_turn") && self.chat.rec.title.is_empty() {
                            self.chat.rec.title = self.chat.rec.messages.iter().find(|m| m.role == "user").map(|m| m.text.chars().take(60).collect()).unwrap_or_default();
                        }
                    }
                    "error" => {
                        let code = v["code"].as_str().unwrap_or("model_error").to_string();
                        let e = LearnError::from_code(&code, &v);
                        if let Some(m) = self.chat.rec.messages.last_mut() {
                            m.streaming = false;
                            if code == "cancelled" {
                                m.cancelled = true;
                            } else {
                                m.error = Some(e.clone());
                            }
                        }
                        if code != "cancelled" {
                            if code == "quota_exceeded" {
                                self.chat.rec.quota_blocked = true;
                            }
                            self.chat.rec.error = Some(e);
                            self.chat.rec.status = ChatStatus::Failed;
                        } else {
                            self.chat.rec.status = ChatStatus::Idle;
                        }
                        self.chat.rec.status_text.clear();
                        self.chat.stream = None;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn sse_end(&mut self, id: u64, req: &Req) {
        match req {
            Req::JobEvents { note, kind } => {
                let j = self.notes.get(note).and_then(|n| n.jobs.get(kind)).cloned();
                if let Some(j) = j.filter(|j| matches!(j.state, JobState::Queued | JobState::Running) && !j.job_id.is_empty()) {
                    // Flux fermé avant la fin : relecture de la tâche.
                    self.polling.insert(j.job_id, self.now + 500);
                }
            }
            Req::Turn { .. } if self.chat.stream == Some(id) => {
                self.chat.stream = None;
                if matches!(self.chat.rec.status, ChatStatus::Thinking | ChatStatus::Streaming) {
                    let e = LearnError::of("stream_interrupted");
                    if let Some(m) = self.chat.rec.messages.last_mut() {
                        m.streaming = false;
                        m.error = Some(e.clone());
                    }
                    self.chat.rec.error = Some(e);
                    self.chat.rec.status = ChatStatus::Failed;
                }
            }
            _ => {}
        }
    }

    fn load_thread(&mut self, v: &Value) {
        let mut msgs: Vec<ChatMessageRecord> = Vec::new();
        let turns = v["turns"].as_array().cloned().unwrap_or_default();
        for t in &turns {
            let c = &t["content"];
            match t["role"].as_str().unwrap_or("") {
                "user" => msgs.push(ChatMessageRecord { role: "user".into(), text: c["text"].as_str().unwrap_or("").into(), attachments: c["attachments"].as_array().map_or(0, Vec::len) as u32, turn_index: t["turn_index"].as_i64().and_then(|i| i32::try_from(i).ok()), ..Default::default() }),
                "assistant" => {
                    let turn = t["turn_index"].as_i64().and_then(|i| i32::try_from(i).ok());
                    let mut m = ChatMessageRecord { role: "assistant".into(), cancelled: c["cancelled"].as_bool().unwrap_or(false), turn_index: turn, ..Default::default() };
                    for b in c["blocks"].as_array().cloned().unwrap_or_default() {
                        match b["type"].as_str() {
                            Some("text") => m.text.push_str(b["text"].as_str().unwrap_or("")),
                            Some("tool_use") => {
                                let tool = b["name"].as_str().unwrap_or("").to_string();
                                let executor = match tool.as_str() {
                                    "search_notes" => "auto",
                                    "read_note" | "create_note" => "server",
                                    _ => "client",
                                };
                                if executor == "auto" {
                                    m.searched = true;
                                    continue;
                                }
                                m.tools.push(ToolCallRecord { id: b["id"].as_str().unwrap_or("").into(), prompt: tool_prompt(&tool, &b["input"]), executor: executor.into(), args: b["input"].to_string(), tool, ..Default::default() });
                            }
                            _ => {}
                        }
                    }
                    // Tours successifs de l'assistant séparés par une recherche automatique : un
                    // seul message (comme pendant la diffusion), au rang du dernier tour.
                    match msgs.last_mut() {
                        Some(prev) if prev.role == "assistant" && prev.text.trim().is_empty() && prev.tools.is_empty() => {
                            prev.text = m.text;
                            prev.tools = m.tools;
                            prev.searched |= m.searched;
                            prev.cancelled = m.cancelled;
                            prev.turn_index = m.turn_index;
                        }
                        _ => msgs.push(m),
                    }
                }
                "tool_result" => {
                    let call = c["tool_call_id"].as_str().unwrap_or("");
                    let approved = c["approved"].as_bool().unwrap_or(false);
                    if let Some(tr) = msgs.iter_mut().flat_map(|m| m.tools.iter_mut()).find(|x| x.id == call) {
                        tr.state = if !approved { ToolState::Denied } else if c["is_error"].as_bool().unwrap_or(false) { ToolState::Failed } else { ToolState::Done };
                        tr.outcome = tool_outcome(&tr.tool.clone(), approved);
                    }
                }
                _ => {}
            }
        }
        let pending = msgs.iter().flat_map(|m| m.tools.iter()).any(|t| t.state == ToolState::Pending);
        self.chat.rec.messages = msgs;
        self.chat.rec.thread_id = v["thread_id"].as_str().unwrap_or("").into();
        self.chat.rec.note_id = v["note_id"].as_str().unwrap_or("").into();
        self.chat.rec.title = v["title"].as_str().unwrap_or("").into();
        self.chat.rec.status = if pending { ChatStatus::AwaitingTools } else { ChatStatus::Idle };
        self.chat.next_turn = turns.iter().filter_map(|t| t["turn_index"].as_i64()).max().map_or(0, |m| m + 1);
    }

    // ------------------------------------------------------------- vue

    /// Modèle de vue ; `note` : la note dont on montre les tâches et le quiz.
    pub fn record(&self, note: Option<&str>) -> LearnRecord {
        let jobs = note.and_then(|n| self.notes.get(n)).map(|nj| nj.jobs.values().cloned().collect()).unwrap_or_default();
        let quiz = self.quiz.as_ref().filter(|q| note.is_none_or(|n| n == q.note)).map(|q| {
            let i = q.index.min(q.questions.len().saturating_sub(1));
            let qq = q.questions.get(i).cloned().unwrap_or_default();
            let correct = q.chosen.iter().zip(&q.questions).filter(|(c, x)| c.is_some_and(|c| c == x.answer)).count() as u32;
            let answered = q.chosen.iter().filter(|c| c.is_some()).count() as u32;
            QuizRecord {
                note_id: q.note.clone(),
                index: i as u32,
                total: q.questions.len() as u32,
                question: qq.question,
                choices: qq.choices,
                chosen: q.chosen.get(i).copied().flatten(),
                answer: qq.answer,
                explanation: qq.explanation,
                extra_explanation: q.extra.get(&i).cloned(),
                explaining: q.explaining,
                correct,
                incorrect: answered - correct,
                skipped: q.skipped.iter().filter(|s| **s).count() as u32,
                finished: q.finished,
                score_percent: if q.questions.is_empty() { 0 } else { correct * 100 / q.questions.len() as u32 },
            }
        });
        let mut chat = self.chat.rec.clone();
        chat.attachments = self.chat.attachments.iter().map(|a| a.rec.clone()).collect();
        chat.can_send = self.enabled() && !chat.quota_blocked && self.chat.stream.is_none() && chat.status != ChatStatus::Thinking && chat.attachments.iter().all(|a| a.state != 0);
        LearnRecord {
            enabled: self.enabled(),
            server: self.base.clone(),
            quota: self.quota.clone(),
            conversion_available: self.enabled() && self.conversion_available,
            conversion_formats: self.conversion_formats.clone(),
            library_index: self.library_index.clone(),
            jobs,
            quiz,
            chat,
            threads: self.threads.clone(),
            mcp: self.mcp.clone(),
            connected_apps: self.apps.clone(),
            youtube: self.youtube.clone(),
            conversion: self.conversion.clone(),
            report: self.report.clone(),
        }
    }
}

fn req_is_entitlements(r: &Req) -> bool {
    matches!(r, Req::Entitlements)
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
                out.push(b'%');
            }
            b'+' => out.push(b' '),
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Markdown en texte lisible pour l'affichage (le Markdown d'origine sert à l'insertion).
pub fn markdown_display(md: &str) -> String {
    let mut out = Vec::new();
    for line in md.lines() {
        let t = line.trim_start();
        let t = t.trim_start_matches('#').trim_start();
        let t = if let Some(r) = t.strip_prefix("- [ ] ").or_else(|| t.strip_prefix("* [ ] ")) {
            format!("☐ {r}")
        } else if let Some(r) = t.strip_prefix("- [x] ").or_else(|| t.strip_prefix("- [X] ")) {
            format!("☑ {r}")
        } else if let Some(r) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).or_else(|| t.strip_prefix("+ ")) {
            format!("• {r}")
        } else {
            t.to_string()
        };
        let t = t.replace("**", "").replace("__", "").replace('`', "");
        // Italique `*mot*` (un astérisque seul de part et d'autre).
        let t: String = {
            let chars: Vec<char> = t.chars().collect();
            chars
                .iter()
                .enumerate()
                .filter(|(i, c)| {
                    if **c != '*' {
                        return true;
                    }
                    let prev = i.checked_sub(1).and_then(|p| chars.get(p)).copied().unwrap_or(' ');
                    let next = chars.get(i + 1).copied().unwrap_or(' ');
                    prev.is_whitespace() && next.is_whitespace()
                })
                .map(|(_, c)| *c)
                .collect()
        };
        out.push(t);
    }
    let mut s = out.join("\n");
    while s.contains("\n\n\n") {
        s = s.replace("\n\n\n", "\n\n");
    }
    s.trim().to_string()
}

/// Options d'une tâche.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct JobOptions {
    /// `short`, `medium`, `long` (synthèse).
    pub length: Option<String>,
    pub count: Option<u32>,
    pub difficulty: Option<String>,
    pub language: Option<String>,
}

/// Contexte local d'une tâche.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct JobContext {
    /// Empreinte du texte de la note (contrôle avant insertion).
    pub fingerprint: Option<u64>,
    /// Mots du texte tapé.
    pub words: usize,
}

// ------------------------------------------------------------------ note

/// Texte tapé de la note (corps et blocs de texte), pour l'empreinte et le compte de mots.
pub fn note_text(ed: &crate::EditorController) -> String {
    let st = ed.note.state();
    let mut s = String::new();
    if let Some(t) = st.text(nb_model::op::BODY_TEXT) {
        s.push_str(&t.plain_text());
    }
    for e in st.live_entities() {
        if let nb_model::entities::EntityBody::Block(b) = &e.body {
            if b.state.kind.value == nb_model::values::BlockKind::Text {
                if let Some(t) = st.text(e.id) {
                    s.push('\n');
                    s.push_str(&t.plain_text());
                }
            }
        }
    }
    s
}

/// Contexte d'une tâche pour la note de l'éditeur.
pub fn job_context(ed: &crate::EditorController) -> JobContext {
    use std::hash::{Hash, Hasher};
    let t = note_text(ed);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    t.hash(&mut h);
    JobContext { fingerprint: Some(h.finish()), words: t.split_whitespace().count() }
}

/// Insère du Markdown en bloc de texte sur la page visible (titre, listes, gras, italique,
/// liens), en **une** étape d'annulation. Renvoie l'entité créée.
pub fn insert_markdown(ed: &mut crate::EditorController, md: &str) -> Result<nb_model::ids::EntityId, String> {
    use nb_model::entities::BlockProps;
    use nb_model::values::{BlockKind, Point, Size};
    if ed.pages.is_empty() {
        ed.ensure_page();
    }
    let v = ed.viewport.visible();
    let center = nb_ink::vec2((v.min.x + v.max.x) * 0.5, v.min.y + (v.max.y - v.min.y) * 0.25);
    let i = ed.page_at_doc(center);
    let Some(page) = ed.pages.get(i).cloned() else { return Err("aucune page".into()) };
    let r = page.rect;
    let margin = 48.0f32.min(r.width() * 0.08);
    let width = (r.width() - 2.0 * margin).max(120.0);
    let top = (v.min.y.max(r.min.y) - r.min.y + 24.0).clamp(24.0, (r.height() - 120.0).max(24.0));
    ed.close_group();
    ed.note.undo_manager().begin_group();
    let id = ed.note.create_block(page.id, Point::new(margin, top), BlockProps { kind: BlockKind::Text, size: Size::new(width, 120.0), ..Default::default() }, None);
    write_markdown(&mut ed.note, id, md);
    ed.note.undo_manager().end_group();
    ed.bump();
    Ok(id)
}

#[cfg(feature = "text")]
fn write_markdown(note: &mut nb_model::note::Note, id: nb_model::ids::EntityId, md: &str) {
    use nb_model::text::{CharStylePatch, ParagraphStylePatch};
    let frag = nb_text::markdown::parse_markdown(md);
    let text = frag.plain_text();
    if text.is_empty() {
        return;
    }
    note.insert_text(id, 0, &text);
    let default = nb_model::text::CharStyle::default();
    let pdefault = nb_model::text::ParagraphStyle::default();
    let mut at = 0usize;
    for p in &frag.paragraphs {
        let len = p.char_len();
        if p.style != pdefault {
            let ps: ParagraphStylePatch = p.style.clone().into();
            note.set_paragraph_style(id, at..at + 1, ps);
        }
        let mut run_at = at;
        for r in &p.runs {
            let n = r.text.chars().count();
            if n > 0 && r.style != default {
                let patch: CharStylePatch = r.style.clone().into();
                if !patch.is_empty() {
                    note.set_char_style(id, run_at..run_at + n, patch);
                }
            }
            run_at += n;
        }
        at += len + 1;
    }
}

#[cfg(not(feature = "text"))]
fn write_markdown(note: &mut nb_model::note::Note, id: nb_model::ids::EntityId, md: &str) {
    if !md.is_empty() {
        note.insert_text(id, 0, md);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests;
