//! Modèles de vue et commandes de Learn échangés en JSON entre la page (module principal) et le
//! module des services chargé à la demande (`pkg-services`, qui contient `nb_app::learn`).
//! Miroirs simplifiés de `nb_app::learn::{LearnRecord, LearnCommand}` : la page n'a pas besoin
//! de lier le service Learn pour l'afficher.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ErrorV {
    pub code: String,
    pub title: String,
    pub detail: String,
    pub upgrade: bool,
}

impl ErrorV {
    /// Texte affiché (titre — détail).
    pub fn text(&self) -> String {
        match (self.title.is_empty(), self.detail.is_empty()) {
            (_, true) => self.title.clone(),
            (true, false) => self.detail.clone(),
            _ => format!("{} — {}", self.title, self.detail),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QuestionV {
    pub question: String,
    pub choices: Vec<String>,
}

/// Tâche d'une note : `kind` = nom de l'API (`summary`, `quiz`…), `state` = `idle`, `queued`,
/// `running`, `succeeded`, `failed`, `cancelled`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct JobV {
    pub kind: String,
    pub state: String,
    pub status: String,
    pub partial: String,
    pub display: String,
    pub key_points: Vec<String>,
    pub action_items: Vec<String>,
    pub questions: Vec<QuestionV>,
    pub deck_name: String,
    pub card_count: u32,
    pub deck_added: bool,
    pub error: Option<ErrorV>,
    pub can_insert: bool,
}

impl JobV {
    pub fn running(&self) -> bool {
        matches!(self.state.as_str(), "queued" | "running")
    }
    pub fn done(&self) -> bool {
        self.state == "succeeded"
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QuizV {
    pub index: u32,
    pub total: u32,
    pub question: String,
    pub choices: Vec<String>,
    pub chosen: Option<u32>,
    pub answer: u32,
    pub explanation: String,
    pub extra_explanation: Option<String>,
    pub explaining: bool,
    pub correct: u32,
    pub incorrect: u32,
    pub skipped: u32,
    pub finished: bool,
    pub score_percent: u32,
}

/// Appel d'outil : `state` = `pending`, `running`, `done`, `denied`, `failed`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ToolV {
    pub id: String,
    pub tool: String,
    pub state: String,
    pub prompt: String,
    pub outcome: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MessageV {
    pub role: String,
    pub text: String,
    pub tools: Vec<ToolV>,
    pub citations: Vec<String>,
    pub searched: bool,
    pub streaming: bool,
    pub error: Option<ErrorV>,
}

/// Discussion : `status` = `idle`, `thinking`, `streaming`, `awaiting_tools`, `failed`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ChatV {
    pub thread_id: String,
    pub note_id: String,
    pub messages: Vec<MessageV>,
    pub status: String,
    pub status_text: String,
    pub error: Option<ErrorV>,
    pub quota_blocked: bool,
    pub can_send: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ThreadV {
    pub thread_id: String,
    pub title: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LearnView {
    pub enabled: bool,
    pub badge: Option<String>,
    pub jobs: Vec<JobV>,
    pub quiz: Option<QuizV>,
    pub chat: ChatV,
    pub threads: Vec<ThreadV>,
}

impl LearnView {
    pub fn job(&self, kind: &str) -> Option<JobV> {
        self.jobs.iter().find(|j| j.kind == kind).cloned()
    }
}

/// Action à exécuter par la page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ActionV {
    RunTool { tool_call_id: String, tool: String, note_id: Option<String> },
    OpenUrl { url: String },
    PdfReady { file_name: String, bytes: Vec<u8> },
    NoteCreated { title: String },
}

/// Commandes de la page (hors `StartJob` / `InsertResult`, qui passent par des fonctions dédiées).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum LearnCmd {
    Refresh,
    CancelJob { note_id: String, kind: String },
    QuizStart { note_id: String },
    QuizAnswer { choice: u32 },
    QuizSkip,
    QuizPrevious,
    QuizNext,
    QuizExplain,
    QuizRestart,
    QuizClose,
    ChatOpen { note_id: Option<String> },
    ChatThreads,
    ChatSelect { thread_id: String },
    ChatSend { text: String },
    ChatAnswerTool { tool_call_id: String, approve: bool },
    ChatToolResult { tool_call_id: String, ok: bool, text: String },
    ChatCancel,
    ChatRetry,
}
