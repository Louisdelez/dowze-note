//! Learn et Chat (serveur Dowze Note) : tâches d'une note (synthèse, points clés, actions, quiz,
//! fiches, textes à trous, « Compléter mes notes »), insertion, séance de quiz, chat de la note
//! ou de toute la bibliothèque avec accord des outils, quota.

use dowze_note_ios_core::l10n::tk;
use nb_app::api::Command;
use nb_app::billing::Gate;
use nb_app::learn::{ChatStatus, JobState, LearnCommand, LearnKind, LearnRecord, ToolState};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::{UIFontTextStyleBody, UIFontTextStyleCallout, UIFontTextStyleFootnote, UIFontTextStyleSubheadline};

use super::list_panel::ListPanel;
use super::util;
use crate::app::state::{self, Change};
use crate::services;

fn kind_name(k: LearnKind) -> &'static str {
    match k {
        LearnKind::Summary => tk("ios-learn-synthese"),
        LearnKind::KeyPoints => tk("ios-learn-points-cles"),
        LearnKind::ActionItems => tk("ios-learn-actions-mener"),
        LearnKind::Quiz => "Quiz",
        LearnKind::Flashcards => tk("ios-learn-fiches"),
        LearnKind::FillInBlanks => tk("ios-learn-textes-trous"),
        LearnKind::FinishNotes => tk("ios-learn-completer-mes-notes"),
    }
}

fn learn(handle: Option<u64>, cmd: LearnCommand) {
    if let nb_app::api::Reply::Learn(nb_app::learn::LearnReply::Error(e)) = state::dispatch(Command::Learn { handle, cmd }) {
        state::broadcast(&Change::Toast(format!("{} : {}", e.title, e.detail)));
    }
    state::broadcast(&Change::Learn);
}

/// Note du panneau `handle`.
fn note_of(handle: u64) -> Option<String> {
    state::with(|a| a.core.editors.get(&handle).map(|e| nb_app::types::id_of(e.note_id))).flatten()
}

fn record(handle: Option<u64>) -> LearnRecord {
    state::with(|a| a.core.learn_record(handle)).unwrap_or_default()
}

/// Ouvre Learn (note `handle`) ou le chat de la bibliothèque (`None`), après l'accord pour l'IA.
pub fn open_learn(from: &objc2_ui_kit::UIViewController, handle: Option<u64>) {
    let feature = if handle.is_some() { dowze_note_ios_core::consent::AiFeature::Learn } else { dowze_note_ios_core::consent::AiFeature::Chat };
    let w = objc2::rc::Weak::from_retained(&objc2::Message::retain(from));
    crate::account::ai_gate(from, feature, move || {
        if let Some(vc) = w.load() {
            super::features::present_sheet(&vc, &learn_panel(handle, vc.mtm()));
        }
    });
}

/// Panneau Learn d'une note (`handle`) ou chat de toute la bibliothèque (`None`).
pub fn learn_panel(handle: Option<u64>, mtm: MainThreadMarker) -> Retained<ListPanel> {
    let title = if handle.is_some() { "Learn" } else { "Chat" };
    let panel = ListPanel::new(mtm, title, move |p, stack| {
        let r = record(handle);
        if !r.enabled {
            p.text(stack, tk("ios-learn-learn-chat-utilisent-serveur-encre"), unsafe { UIFontTextStyleBody });
            let w = p.weak();
            p.row(stack, tk("account-sign-in"), "", "person.crop.circle", Some(Box::new(move || {
                if let Some(vc) = w.load() {
                    let panel = super::account_ui::sign_in_panel(vc.mtm());
                    match vc.navigationController() {
                        Some(nav) => nav.pushViewController_animated(&panel, true),
                        None => super::features::present_sheet(&vc, &panel),
                    }
                }
            })), None);
            return;
        }
        if let Some(q) = &r.quota {
            if !q.badge.is_empty() {
                p.text(stack, &dowze_note_ios_core::l10n::t_args("ios-learn-quota", &[("plan", q.plan.as_str().into()), ("badge", q.badge.as_str().into())]), unsafe { UIFontTextStyleFootnote });
            }
        }
        let note = handle.and_then(note_of);
        if let Some(note_id) = note.clone() {
            jobs_section(p, stack, handle, &note_id, &r);
            quiz_section(p, stack, handle, &note_id, &r);
        }
        chat_section(p, stack, handle, note, &r);
    });
    panel.reload_on(|c| matches!(c, Change::Learn | Change::Billing));
    learn(handle, LearnCommand::Refresh);
    if let Some(n) = handle.and_then(note_of) {
        learn(handle, LearnCommand::LoadStudy { note_id: n });
    }
    panel
}

fn jobs_section(p: &ListPanel, stack: &objc2_ui_kit::UIStackView, handle: Option<u64>, note_id: &str, r: &LearnRecord) {
    p.header(stack, tk("ios-learn-etudier-cette-note"));
    for kind in LearnKind::ALL {
        let job = r.jobs.iter().find(|j| j.kind == Some(kind));
        let state_line = match job.map(|j| j.state) {
            Some(JobState::Queued | JobState::Running) => job.map(|j| if j.status.is_empty() { kind.progress_label().to_owned() } else { j.status.clone() }).unwrap_or_default(),
            Some(JobState::Succeeded) => tk("ios-learn-pret").into(),
            Some(JobState::Failed) => job.and_then(|j| j.error.as_ref()).map(|e| e.title.clone()).unwrap_or_else(|| "Échec".into()),
            Some(JobState::Cancelled) => tk("ios-learn-annule").into(),
            _ => String::new(),
        };
        let running = matches!(job.map(|j| j.state), Some(JobState::Queued | JobState::Running));
        let weak = p.weak();
        let n = note_id.to_owned();
        p.row(stack, kind_name(kind), &state_line, if running { "hourglass" } else { "sparkles" }, Some(Box::new(move || {
            if running {
                learn(handle, LearnCommand::CancelJob { note_id: n.clone(), kind });
                return;
            }
            let Some(vc) = weak.load() else { return };
            if !services::gate(&vc, Gate::Learn { capability: if matches!(kind, LearnKind::Summary | LearnKind::KeyPoints | LearnKind::ActionItems) { "ai_summaries".into() } else { "ai_study".into() }, counter: "ai_actions".into() }) {
                return;
            }
            learn(handle, LearnCommand::StartJob { note_id: n.clone(), kind, length: None, count: None, difficulty: None, language: None });
        })), None);
        let Some(j) = job else { continue };
        let body = if !j.display.is_empty() {
            j.display.clone()
        } else if !j.key_points.is_empty() {
            j.key_points.iter().map(|k| format!("• {k}")).collect::<Vec<_>>().join("\n")
        } else if !j.action_items.is_empty() {
            j.action_items.iter().map(|k| format!("☐ {k}")).collect::<Vec<_>>().join("\n")
        } else if !j.blanks.is_empty() {
            j.blanks.iter().map(|(s, a)| format!("{s}  →  {a}")).collect::<Vec<_>>().join("\n")
        } else if j.card_count > 0 {
            dowze_note_ios_core::l10n::t_args("ios-learn-deck", &[("name", j.deck_name.as_str().into()), ("count", j.card_count.into()), ("added", (if j.deck_added { tk("ios-learn-ajoute-note") } else { "" }).into())])
        } else {
            j.partial.clone()
        };
        if !body.is_empty() {
            p.text(stack, &body, unsafe { UIFontTextStyleCallout });
            if j.state == JobState::Succeeded && !j.job_id.is_empty() {
                report_row(p, stack, &r.report, Some(dowze_note_ios_core::report::Target::Job { job_id: j.job_id.clone() }));
            }
        }
        if j.can_insert {
            p.row(stack, &dowze_note_ios_core::l10n::t_args("ios-learn-insert", &[("kind", kind_name(kind).into())]), "", "text.insert", Some(Box::new(move || {
                learn(handle, LearnCommand::InsertResult { kind, force: true });
            })), None);
        }
    }
}

/// « Signaler cette réponse » : inactif sans cible (réponse pas encore enregistrée) ; état du
/// dernier signalement du cœur (`LearnRecord::report`) pour cette réponse.
fn report_row(p: &ListPanel, stack: &objc2_ui_kit::UIStackView, rec: &nb_app::learn::ReportRecord, target: Option<dowze_note_ios_core::report::Target>) {
    use nb_app::learn::ReportState;
    let key = target.as_ref().map(dowze_note_ios_core::report::Target::key);
    let mine = key.as_deref() == Some(rec.key.as_str());
    let (sub, done) = match (&rec.state, mine) {
        (ReportState::Sending, true) => (String::new(), true),
        (ReportState::Sent | ReportState::AlreadyReported, true) => (dowze_note_ios_core::l10n::t("report-thanks"), true),
        (ReportState::Failed(e), true) => (e.title.clone(), false),
        _ => (String::new(), false),
    };
    let w = p.weak();
    let enabled = target.is_some() && !done;
    let b = p.row(stack, &dowze_note_ios_core::l10n::t("report-button"), &sub, "flag", Some(Box::new(move || {
        if let (Some(vc), Some(t)) = (w.load(), target.clone()) {
            super::account_ui::present_report(&vc, t);
        }
    })), None);
    b.setEnabled(enabled);
}

fn quiz_section(p: &ListPanel, stack: &objc2_ui_kit::UIStackView, handle: Option<u64>, note_id: &str, r: &LearnRecord) {
    let Some(q) = &r.quiz else {
        if r.jobs.iter().any(|j| j.kind == Some(LearnKind::Quiz) && !j.questions.is_empty()) {
            let n = note_id.to_owned();
            p.row(stack, tk("ios-learn-commencer-quiz"), "", "questionmark.circle", Some(Box::new(move || {
                learn(handle, LearnCommand::QuizStart { note_id: n.clone() });
            })), None);
        }
        return;
    };
    p.header(stack, &dowze_note_ios_core::l10n::t_args("ios-learn-quiz-progress", &[("index", (q.index + 1).into()), ("total", q.total.into())]));
    if q.finished {
        p.text(stack, &dowze_note_ios_core::l10n::t_args("ios-learn-score", &[("percent", q.score_percent.into()), ("correct", q.correct.into()), ("incorrect", q.incorrect.into()), ("skipped", q.skipped.into())]), unsafe { UIFontTextStyleBody });
        p.row(stack, tk("ios-learn-recommencer"), "", "arrow.counterclockwise", Some(Box::new(move || learn(handle, LearnCommand::QuizRestart))), None);
        p.row(stack, tk("ios-learn-fermer-quiz"), "", "xmark", Some(Box::new(move || learn(handle, LearnCommand::QuizClose))), None);
        return;
    }
    p.text(stack, &q.question, unsafe { UIFontTextStyleBody });
    for (i, c) in q.choices.iter().enumerate() {
        let i = i as u32;
        let mark = match q.chosen {
            Some(_) if i == q.answer => "checkmark.circle.fill",
            Some(ch) if ch == i => "xmark.circle.fill",
            _ => "circle",
        };
        let answered = q.chosen.is_some();
        p.row(stack, c, "", mark, Some(Box::new(move || {
            if !answered {
                learn(handle, LearnCommand::QuizAnswer { choice: i });
            }
        })), None);
    }
    if q.chosen.is_some() {
        if !q.explanation.is_empty() {
            p.text(stack, &q.explanation, unsafe { UIFontTextStyleCallout });
        }
        if let Some(x) = &q.extra_explanation {
            p.text(stack, x, unsafe { UIFontTextStyleCallout });
        } else if !q.explaining {
            p.row(stack, tk("ios-learn-explique-moi"), "", "lightbulb", Some(Box::new(move || learn(handle, LearnCommand::QuizExplain))), None);
        }
        p.row(stack, tk("ios-learn-question-suivante"), "", "chevron.right", Some(Box::new(move || learn(handle, LearnCommand::QuizNext))), None);
    } else {
        p.row(stack, tk("ios-learn-passer"), "", "forward", Some(Box::new(move || learn(handle, LearnCommand::QuizSkip))), None);
    }
    if q.index > 0 {
        p.row(stack, tk("ios-learn-question-precedente"), "", "chevron.left", Some(Box::new(move || learn(handle, LearnCommand::QuizPrevious))), None);
    }
    p.row(stack, tk("ios-learn-fermer-quiz"), "", "xmark", Some(Box::new(move || learn(handle, LearnCommand::QuizClose))), None);
}

fn chat_section(p: &ListPanel, stack: &objc2_ui_kit::UIStackView, handle: Option<u64>, note: Option<String>, r: &LearnRecord) {
    let chat = &r.chat;
    let same_scope = chat.note_id == note.clone().unwrap_or_default() && !chat.thread_id.is_empty();
    p.header(stack, if note.is_some() { tk("ios-learn-discuter-cette-note") } else { tk("ios-learn-discuter-toutes-mes-notes") });
    if !same_scope {
        let n = note.clone();
        p.row(stack, tk("ios-learn-nouvelle-conversation"), "", "bubble.left.and.bubble.right", Some(Box::new(move || {
            learn(handle, LearnCommand::ChatOpen { note_id: n.clone() });
        })), None);
    } else {
        for m in &chat.messages {
            let who = if m.role == "user" { tk("ios-learn-vous") } else { "Dowze Note" };
            let mut text = format!("{who} : {}", m.text);
            if m.searched {
                text.push('\n');
                text.push_str(tk("ios-learn-recherche-notes"));
            }
            if m.cancelled {
                text.push('\n');
                text.push_str(tk("ios-learn-interrompu"));
            }
            if let Some(e) = &m.error {
                text.push_str(&format!("\n{} — {}", e.title, e.detail));
            }
            p.text(stack, &text, unsafe { if m.role == "user" { UIFontTextStyleSubheadline } else { UIFontTextStyleBody } });
            if m.role != "user" && !m.text.is_empty() {
                // Numéro du tour sur le serveur ; `None` tant que la réponse arrive (bouton inactif).
                let target = m.turn_index.filter(|_| !m.streaming).map(|turn_index| dowze_note_ios_core::report::Target::Chat { thread_id: chat.thread_id.clone(), turn_index });
                report_row(p, stack, &r.report, target);
            }
            for t in &m.tools {
                match t.state {
                    ToolState::Pending if t.executor != "auto" => {
                        p.text(stack, &t.prompt, unsafe { UIFontTextStyleCallout });
                        let (a, b) = (t.id.clone(), t.id.clone());
                        p.row(stack, tk("ios-learn-autoriser"), &t.tool, "checkmark", Some(Box::new(move || learn(handle, LearnCommand::ChatAnswerTool { tool_call_id: a.clone(), approve: true }))), None);
                        p.row(stack, tk("ios-learn-refuser"), "", "xmark", Some(Box::new(move || learn(handle, LearnCommand::ChatAnswerTool { tool_call_id: b.clone(), approve: false }))), None);
                    }
                    _ if !t.outcome.is_empty() => p.text(stack, &t.outcome, unsafe { UIFontTextStyleFootnote }),
                    _ => {}
                }
            }
        }
        if !chat.status_text.is_empty() {
            p.text(stack, &chat.status_text, unsafe { UIFontTextStyleFootnote });
        }
        match chat.status {
            ChatStatus::Thinking | ChatStatus::Streaming => {
                p.row(stack, tk("ios-learn-arreter"), "", "stop.circle", Some(Box::new(move || learn(handle, LearnCommand::ChatCancel))), None);
            }
            ChatStatus::Failed => {
                p.row(stack, tk("ios-common-reessayer"), "", "arrow.clockwise", Some(Box::new(move || learn(handle, LearnCommand::ChatRetry))), None);
            }
            _ => {}
        }
        if chat.quota_blocked {
            p.text(stack, tk("ios-learn-quota-ia-atteint-cette-periode"), unsafe { UIFontTextStyleCallout });
        } else if chat.can_send {
            let weak = p.weak();
            p.row(stack, tk("ios-learn-ecrire-message"), "", "square.and.pencil", Some(Box::new(move || {
                let Some(vc) = weak.load() else { return };
                if !services::gate(&vc, Gate::Chat) {
                    return;
                }
                util::prompt(&vc, tk("ios-learn-message"), "", tk("ios-learn-envoyer"), move |text| {
                    if !text.trim().is_empty() {
                        learn(handle, LearnCommand::ChatSend { text, selection: None });
                    }
                });
            })), None);
        }
    }
    let others: Vec<_> = r.threads.iter().filter(|t| t.note_id == note.clone().unwrap_or_default() && t.thread_id != chat.thread_id).collect();
    if !others.is_empty() {
        p.header(stack, tk("ios-learn-conversations-precedentes"));
        for t in others {
            let (id, del) = (t.thread_id.clone(), t.thread_id.clone());
            let menu = util::menu("", vec![objc2::rc::Retained::into_super(util::destructive(util::action(tk("ios-common-supprimer"), Some("trash"), p.mtm(), move || learn(handle, LearnCommand::ChatDelete { thread_id: del.clone() }))))], p.mtm());
            p.row(stack, &t.title, &dowze_note_ios_core::l10n::t_args("ios-learn-turns", &[("count", t.turns.into())]), "text.bubble", Some(Box::new(move || learn(handle, LearnCommand::ChatSelect { thread_id: id.clone() }))), Some(menu));
        }
    } else {
        learn_threads_once();
    }
}

thread_local! {
    static THREADS_ASKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Liste des fils demandée une fois par lancement.
fn learn_threads_once() {
    if !THREADS_ASKED.with(|a| a.replace(true)) {
        let _ = state::dispatch(Command::Learn { handle: None, cmd: LearnCommand::ChatThreads });
    }
}
