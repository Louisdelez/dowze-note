//! « Signaler cette réponse » (Learn et chat) : envoi par `LearnCommand::ReportAnswer` (le cœur
//! fait `POST /v1/ai/reports` et tient `LearnRecord::report`). Le cœur ne garde rien hors ligne :
//! la coquille garde ici une file persistée et renvoie le premier signalement tant que l'échec est
//! passager (hors ligne, serveur indisponible, `rate_limited`) ; un refus définitif (requête
//! invalide, réponse introuvable) l'abandonne.

use nb_app::learn::{LearnCommand, LearnError, ReportState, ReportTarget};
use serde::{Deserialize, Serialize};

/// Longueur maximale du commentaire (caractères, limite du serveur).
pub const COMMENT_MAX: usize = 1000;
/// Signalements gardés au plus en file.
pub const QUEUE_MAX: usize = 50;

/// Motif (valeurs de l'API).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Inaccurate,
    Harmful,
    Offensive,
    Sexual,
    SelfHarm,
    Privacy,
    Copyright,
    Other,
}

impl Reason {
    /// Tous les motifs acceptés par le serveur.
    pub const ALL: [Reason; 8] = [Reason::Inaccurate, Reason::Harmful, Reason::Offensive, Reason::Sexual, Reason::SelfHarm, Reason::Privacy, Reason::Copyright, Reason::Other];

    /// Clé du libellé.
    pub fn key(self) -> &'static str {
        match self {
            Reason::Inaccurate => "report-reason-inaccurate",
            Reason::Harmful => "report-reason-harmful",
            Reason::Offensive => "report-reason-offensive",
            Reason::Sexual => "report-reason-sexual",
            Reason::SelfHarm => "report-reason-self-harm",
            Reason::Privacy => "report-reason-privacy",
            Reason::Copyright => "report-reason-copyright",
            Reason::Other => "report-reason-other",
        }
    }

    /// Valeur de `reason` dans l'API.
    pub fn api(self) -> &'static str {
        match self {
            Reason::Inaccurate => "inaccurate",
            Reason::Harmful => "harmful",
            Reason::Offensive => "offensive",
            Reason::Sexual => "sexual",
            Reason::SelfHarm => "self_harm",
            Reason::Privacy => "privacy",
            Reason::Copyright => "copyright",
            Reason::Other => "other",
        }
    }
}

/// Réponse signalée.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Target {
    /// Tour de l'assistant dans un fil de chat (`ChatMessageRecord::turn_index`, numéro du tour
    /// sur le serveur).
    Chat { thread_id: String, turn_index: i32 },
    /// Résultat d'une tâche Learn.
    Job { job_id: String },
}

/// Signalement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub target: Target,
    pub reason: Reason,
    pub comment: String,
    pub at_ms: i64,
}

impl Report {
    pub fn new(target: Target, reason: Reason, comment: &str, at_ms: i64) -> Report {
        Report { target, reason, comment: comment.trim().chars().take(COMMENT_MAX).collect(), at_ms }
    }

    /// Commande du cœur.
    pub fn command(&self) -> LearnCommand {
        let comment = (!self.comment.is_empty()).then(|| self.comment.clone());
        let reason = self.reason.api().to_owned();
        match &self.target {
            Target::Chat { thread_id, turn_index } => LearnCommand::ReportAnswer { target: ReportTarget::Chat, id: thread_id.clone(), turn_index: Some(*turn_index), reason, comment },
            Target::Job { job_id } => LearnCommand::ReportAnswer { target: ReportTarget::Job, id: job_id.clone(), turn_index: None, reason, comment },
        }
    }

    /// Clé de la réponse dans `ReportRecord::key`.
    pub fn key(&self) -> String {
        self.target.key()
    }
}

impl Target {
    /// Clé de la réponse dans `ReportRecord::key` (`chat:<fil>:<tour>`, `job:<tâche>`).
    pub fn key(&self) -> String {
        match self {
            Target::Chat { thread_id, turn_index } => format!("chat:{thread_id}:{turn_index}"),
            Target::Job { job_id } => format!("job:{job_id}"),
        }
    }
}

/// Suite à donner au signalement en tête de file d'après `LearnRecord::report`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sent {
    /// Pas encore de réponse pour ce signalement.
    Waiting,
    /// Enregistré (201) ou déjà signalé (200 `already_reported`) : retirer de la file.
    Delivered,
    /// Échec passager (hors ligne, serveur, `rate_limited`) : garder et renvoyer plus tard.
    Retry,
    /// Refus définitif : retirer de la file.
    Dropped,
}

/// Échec passager ?
pub fn transient(e: &LearnError) -> bool {
    e.retryable || matches!(e.code.as_str(), "offline" | "server_off" | "rate_limited" | "server_error" | "busy" | "unavailable" | "session" | "unauthorized")
}

/// État du cœur pour le signalement de clé `key`.
pub fn outcome(key: &str, state: &ReportState, record_key: &str) -> Sent {
    if key != record_key {
        return Sent::Waiting;
    }
    match state {
        ReportState::None | ReportState::Sending => Sent::Waiting,
        ReportState::Sent | ReportState::AlreadyReported => Sent::Delivered,
        ReportState::Failed(e) if transient(e) => Sent::Retry,
        ReportState::Failed(_) => Sent::Dropped,
    }
}

/// File d'attente persistée (JSON dans les préférences).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Queue(pub Vec<Report>);

impl Queue {
    pub fn push(&mut self, r: Report) {
        self.0.push(r);
        let n = self.0.len();
        if n > QUEUE_MAX {
            self.0.drain(..n - QUEUE_MAX);
        }
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    pub fn from_json(s: &str) -> Queue {
        serde_json::from_str(s).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports() {
        let long = "x".repeat(COMMENT_MAX + 10);
        let r = Report::new(Target::Chat { thread_id: "t1".into(), turn_index: 3 }, Reason::SelfHarm, &long, 7);
        assert_eq!(r.comment.chars().count(), COMMENT_MAX);
        assert_eq!(r.key(), "chat:t1:3");
        match r.command() {
            LearnCommand::ReportAnswer { target, id, turn_index, reason, comment } => {
                assert_eq!((target, id.as_str(), turn_index, reason.as_str()), (ReportTarget::Chat, "t1", Some(3), "self_harm"));
                assert_eq!(comment.map(|c| c.chars().count()), Some(COMMENT_MAX));
            }
            c => panic!("{c:?}"),
        }
        let j = Report::new(Target::Job { job_id: "j".into() }, Reason::Other, "  ", 1);
        assert_eq!(j.key(), "job:j");
        assert!(matches!(j.command(), LearnCommand::ReportAnswer { target: ReportTarget::Job, turn_index: None, comment: None, .. }));
        assert_eq!(Reason::ALL.map(Reason::api).to_vec(), nb_app::learn::REPORT_REASONS.to_vec());
        let off = LearnError { code: "offline".into(), ..Default::default() };
        let bad = LearnError { code: "invalid_request".into(), ..Default::default() };
        let rate = LearnError { code: "rate_limited".into(), ..Default::default() };
        assert_eq!(outcome("job:j", &ReportState::Sent, "job:k"), Sent::Waiting);
        assert_eq!(outcome("job:j", &ReportState::Sending, "job:j"), Sent::Waiting);
        assert_eq!(outcome("job:j", &ReportState::Sent, "job:j"), Sent::Delivered);
        assert_eq!(outcome("job:j", &ReportState::AlreadyReported, "job:j"), Sent::Delivered);
        assert_eq!(outcome("job:j", &ReportState::Failed(off), "job:j"), Sent::Retry);
        assert_eq!(outcome("job:j", &ReportState::Failed(rate), "job:j"), Sent::Retry);
        assert_eq!(outcome("job:j", &ReportState::Failed(bad), "job:j"), Sent::Dropped);
        let mut q = Queue::default();
        for i in 0..(QUEUE_MAX + 5) {
            q.push(Report::new(Target::Chat { thread_id: "t".into(), turn_index: i as i32 }, Reason::Other, "", 0));
        }
        assert_eq!(q.0.len(), QUEUE_MAX);
        assert_eq!(Queue::from_json(&q.to_json()), q);
        assert_eq!(Queue::from_json("[{\"ancien\": 1}]"), Queue::default());
        for l in nb_app::i18n::LOCALES {
            let i = nb_app::i18n::I18n::new(l);
            assert!(Reason::ALL.iter().all(|r| i.has_own(r.key())), "libellés des motifs en {l}");
        }
    }
}
