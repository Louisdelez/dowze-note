//! Learn et IA dans la coquille (écrans 24 Étude, 25 Discussion, 28 Compléter mes notes, 53
//! consentement MCP) : panneau d'étude, discussion (note ou bibliothèque), import YouTube,
//! conversion Office par le serveur, apps d'IA connectées.
//!
//! Module enfant de `window.rs` (partage `Win`). La logique est dans `nb-app` (`learn`) ; ce
//! module relaie les gestes en `LearnCommand`, exécute les actions demandées par le service
//! (outils du chat acceptés, ouverture d'adresses, PDF convertis) et pousse le modèle de vue.

use std::cell::Cell;

use super::*;
use nb_app::learn::{ChatStatus, JobState, LearnAction, LearnCommand, LearnKind, LearnRecord, LearnReply, LearnService, ToolState};

thread_local! {
    /// Service Learn : un par processus (un seul serveur, plusieurs fenêtres).
    static LEARN: RefCell<Option<LearnService>> = const { RefCell::new(None) };
    /// Dernier modèle de vue poussé (on ne repousse que s'il change).
    static LAST: RefCell<Option<(Option<String>, LearnRecord)>> = const { RefCell::new(None) };
    /// Section « IA et apps d'IA » des réglages affichée (le cœur ne la connaît pas).
    static AI_SETTINGS: Cell<bool> = const { Cell::new(false) };
    /// Faux serveur des captures (`--shots`).
    static MOCK: RefCell<Option<nb_app::learn::mock::MockLearnServer>> = const { RefCell::new(None) };
}

fn client_header() -> &'static str {
    if cfg!(target_os = "macos") {
        "mac/0.1.0 (1)"
    } else if cfg!(windows) {
        "windows/0.1.0 (1)"
    } else {
        "linux/0.1.0 (1)"
    }
}

fn with_learn<R>(store: &Store, f: impl FnOnce(&mut LearnService) -> R) -> R {
    LEARN.with(|l| {
        let mut l = l.borrow_mut();
        let svc = l.get_or_insert_with(|| {
            let mut s = LearnService::load(store).with_default_transport();
            s.set_client_header(client_header());
            s
        });
        f(svc)
    })
}

/// Nouveaux réglages du serveur (adresse de synchronisation, jeton).
pub(super) fn configure(store: &Store, url: &str, token: &str) {
    with_learn(store, |s| s.configure(url, token));
}

/// Captures : faux serveur IA local, branché sur le service.
pub(crate) fn start_mock(store: &Store) -> String {
    let srv = nb_app::learn::mock::MockLearnServer::start();
    let url = srv.url.clone();
    with_learn(store, |s| s.configure(&url, ""));
    MOCK.with(|m| *m.borrow_mut() = Some(srv));
    url
}

/// Modifie l'état du faux serveur des captures.
pub(crate) fn with_mock(f: impl FnOnce(&mut nb_app::learn::mock::MockState)) {
    MOCK.with(|m| {
        if let Some(srv) = m.borrow().as_ref() {
            srv.with(f);
        }
    });
}

/// Captures : fait tourner le service jusqu'à la fin des requêtes en vol (3 s au plus).
pub(crate) fn pump(w: &Rc<RefCell<Win>>) {
    let t0 = std::time::Instant::now();
    loop {
        tick(w);
        let busy = with_learn(&w.borrow().lib.store, |s| s.busy());
        if !busy || t0.elapsed() > std::time::Duration::from_secs(3) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    tick(w);
}

/// Section de réglages « IA » (sinon la section suit le modèle du cœur).
pub(super) fn settings_section_override() -> Option<&'static str> {
    AI_SETTINGS.with(|c| c.get()).then_some("ai")
}

pub(super) fn set_ai_settings(on: bool) {
    AI_SETTINGS.with(|c| c.set(on));
}

fn note_of(win: &Win) -> Option<String> {
    win.pane().map(|p| nb_app::types::id_of(p.ed.note_id))
}

fn kind_of(i: i32) -> LearnKind {
    LearnKind::ALL.get(i.clamp(0, 6) as usize).copied().unwrap_or(LearnKind::Summary)
}

/// Porte de l'offre d'une commande Learn (discussion, génération, import YouTube).
fn learn_gate(cmd: &LearnCommand) -> Option<nb_app::billing::Gate> {
    use nb_app::billing::Gate;
    let learn = |cap: &str, counter: &str| Some(Gate::Learn { capability: cap.into(), counter: counter.into() });
    match cmd {
        LearnCommand::ChatSend { .. } => Some(Gate::Chat),
        LearnCommand::YoutubeImport { .. } => Some(Gate::YouTubeImport),
        LearnCommand::StartJob { kind, .. } => match kind {
            LearnKind::Summary | LearnKind::KeyPoints | LearnKind::ActionItems => learn("ai_summaries", "ai_summaries"),
            LearnKind::Quiz | LearnKind::Flashcards | LearnKind::FillInBlanks => learn("ai_study", "ai_actions"),
            LearnKind::FinishNotes => learn("ai_realtime_notes", "ai_actions"),
        },
        _ => None,
    }
}

fn run(w: &Rc<RefCell<Win>>, cmd: LearnCommand) -> LearnReply {
    if let Some(gate) = learn_gate(&cmd) {
        let allowed = super::billing_ui::allow(&mut w.borrow_mut(), gate);
        if !allowed {
            return LearnReply::Error(nb_app::learn::LearnError { code: "paywall".into(), title: String::new(), detail: String::new(), retryable: false, upgrade: true });
        }
    }
    let r = {
        let win = w.borrow();
        with_learn(&win.lib.store, |s| s.command(cmd, nb_app::now_ms()))
    };
    if let LearnReply::Error(e) = &r {
        if e.code != "busy" {
            w.borrow_mut().toast(&e.title);
        }
        // Refus du serveur (quota, fonction absente) : feuille d'incitation.
        super::billing_ui::server_refusal(w, &e.code);
    }
    push(w, true);
    r
}

fn state_int(s: JobState) -> i32 {
    match s {
        JobState::Idle => 0,
        JobState::Queued => 1,
        JobState::Running => 2,
        JobState::Succeeded => 3,
        JobState::Failed => 4,
        JobState::Cancelled => 5,
    }
}

fn strings(v: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.iter().map(SharedString::from).collect::<Vec<_>>()))
}

/// Pousse le modèle de vue dans `Ai` (seulement s'il a changé, sauf `force`).
pub(super) fn push(w: &Rc<RefCell<Win>>, force: bool) {
    let win = w.borrow();
    let Some(a) = win.app() else { return };
    let note = note_of(&win);
    let rec = with_learn(&win.lib.store, |s| s.record(note.as_deref()));
    let same = LAST.with(|l| l.borrow().as_ref().is_some_and(|(n, r)| *n == note && *r == rec));
    if same && !force {
        return;
    }
    LAST.with(|l| *l.borrow_mut() = Some((note.clone(), rec.clone())));
    let g = a.global::<crate::Ai>();
    g.set_enabled(rec.enabled);
    g.set_server(rec.server.clone().into());
    let q = rec.quota.clone().unwrap_or_default();
    g.set_badge(q.badge.clone().into());
    g.set_exhausted(q.exhausted);
    if rec.quota.is_some() {
        g.set_can_summaries(q.ai_summaries);
        g.set_can_study(q.ai_study);
        g.set_can_chat(q.ai_chat);
        g.set_can_youtube(q.youtube_import);
    }
    g.set_can_convert(rec.conversion_available && note.is_some());
    g.set_index_status(rec.library_index.clone().into());
    let jobs: Vec<crate::AiJob> = LearnKind::ALL
        .iter()
        .map(|k| {
            let j = rec.jobs.iter().find(|j| j.kind == Some(*k)).cloned().unwrap_or_default();
            let e = j.error.clone().unwrap_or_default();
            crate::AiJob {
                state: state_int(j.state),
                status: j.status.into(),
                partial: j.partial.into(),
                markdown: j.display.into(),
                points: strings(&j.key_points),
                actions: strings(&j.action_items),
                deck: j.deck_name.into(),
                cards: j.card_count as i32,
                added: j.deck_added,
                questions: j.questions.len() as i32,
                err_title: e.title.into(),
                err_detail: e.detail.into(),
                err_retry: e.retryable,
                err_upgrade: e.upgrade,
                err_code: e.code.into(),
                can_insert: j.can_insert,
                job_id: j.job_id.clone().into(),
            }
        })
        .collect();
    crate::window::sync_model(g.get_jobs(), jobs, |m| g.set_jobs(m));
    match &rec.quiz {
        Some(qz) => {
            g.set_quiz_active(true);
            g.set_quiz_index(qz.index as i32);
            g.set_quiz_total(qz.total as i32);
            g.set_quiz_question(qz.question.clone().into());
            g.set_quiz_choices(strings(&qz.choices));
            g.set_quiz_chosen(qz.chosen.map_or(-1, |c| c as i32));
            g.set_quiz_answer(qz.answer as i32);
            g.set_quiz_explanation(qz.explanation.clone().into());
            g.set_quiz_extra(qz.extra_explanation.clone().unwrap_or_default().into());
            g.set_quiz_explaining(qz.explaining);
            g.set_quiz_finished(qz.finished);
            g.set_quiz_score(qz.score_percent as i32);
            g.set_quiz_correct(qz.correct as i32);
            g.set_quiz_incorrect(qz.incorrect as i32);
            g.set_quiz_skipped(qz.skipped as i32);
        }
        None => g.set_quiz_active(false),
    }
    let c = &rec.chat;
    g.set_chat_title(c.title.clone().into());
    let msgs: Vec<crate::AiMsg> = c
        .messages
        .iter()
        .map(|m| crate::AiMsg {
            user: m.role == "user",
            text: m.text.clone().into(),
            attachments: m.attachments as i32,
            tools: ModelRc::new(VecModel::from(
                m.tools
                    .iter()
                    .map(|t| crate::AiTool {
                        id: t.id.clone().into(),
                        prompt: t.prompt.clone().into(),
                        state: match t.state {
                            ToolState::Pending => 0,
                            ToolState::Running => 1,
                            ToolState::Done => 2,
                            ToolState::Denied => 3,
                            ToolState::Failed => 4,
                        },
                        outcome: t.outcome.clone().into(),
                    })
                    .collect::<Vec<_>>(),
            )),
            citations: m.citations.len() as i32,
            searched: m.searched,
            streaming: m.streaming,
            cancelled: m.cancelled,
            err: m.error.as_ref().map(|e| if e.detail.is_empty() { e.title.clone() } else { format!("{} — {}", e.title, e.detail) }).unwrap_or_default().into(),
            err_retry: m.error.as_ref().is_some_and(|e| e.retryable),
            turn: m.turn_index.unwrap_or(-1),
        })
        .collect();
    crate::window::sync_model(g.get_messages(), msgs, |m| g.set_messages(m));
    // Signalement en cours.
    use nb_app::learn::ReportState;
    let (st, err) = match &rec.report.state {
        ReportState::None => (0, String::new()),
        ReportState::Sending => (1, String::new()),
        ReportState::Sent => (2, String::new()),
        ReportState::AlreadyReported => (3, String::new()),
        ReportState::Failed(e) => (4, if e.detail.is_empty() { e.title.clone() } else { format!("{} — {}", e.title, e.detail) }),
    };
    if g.get_report_state() != 0 || st == 1 {
        g.set_report_state(st);
        g.set_report_error(err.into());
    }
    g.set_chat_status(match c.status {
        ChatStatus::Idle => 0,
        ChatStatus::Thinking => 1,
        ChatStatus::Streaming => 2,
        ChatStatus::AwaitingTools => 3,
        ChatStatus::Failed => 4,
    });
    g.set_chat_status_text(c.status_text.clone().into());
    crate::window::sync_model(g.get_attachments(), c.attachments.iter().map(|x| crate::AiAttach { name: x.name.clone().into(), state: x.state as i32 }).collect::<Vec<_>>(), |m| g.set_attachments(m));
    g.set_can_send(c.can_send);
    g.set_quota_blocked(c.quota_blocked);
    g.set_chat_error(c.error.as_ref().map(|e| e.title.clone()).unwrap_or_default().into());
    crate::window::sync_model(g.get_threads(), rec.threads
            .iter()
            .map(|t| crate::AiThread { id: t.thread_id.clone().into(), title: t.title.clone().into(), note: !t.note_id.is_empty(), current: t.thread_id == c.thread_id })
            .collect::<Vec<_>>(), |m| g.set_threads(m));
    match &rec.mcp {
        Some(m) => {
            g.set_mcp_client(m.client_name.clone().into());
            g.set_mcp_grants(strings(&m.grants));
            g.set_mcp_write(m.write_requested);
            g.set_mcp_state(m.state as i32);
            g.set_mcp_error(m.error.as_ref().map(|e| e.title.clone()).unwrap_or_default().into());
        }
        None => {
            if g.get_modal() == "mcp" {
                g.set_modal("".into());
            }
        }
    }
    crate::window::sync_model(g.get_apps(), rec.connected_apps.iter().map(|x| crate::AiApp { id: x.app_id.clone().into(), name: x.name.clone().into(), scopes: x.scopes.clone().into() }).collect::<Vec<_>>(), |m| g.set_apps(m));
    g.set_yt_state(rec.youtube.state as i32);
    g.set_yt_label(if rec.youtube.state == 2 { tr1("desktop-learn-importee-note-arrive-synchronisation", &rec.youtube.title) } else { rec.youtube.label.clone() }.into());
    g.set_convert_state(rec.conversion.state as i32);
    g.set_convert_label(rec.conversion.label.clone().into());
}

/// Horloge (minuteur de la fenêtre) : réponses, actions, toasts.
pub(super) fn tick(w: &Rc<RefCell<Win>>) {
    let (actions, notices) = {
        let win = w.borrow();
        with_learn(&win.lib.store, |s| {
            s.tick(nb_app::now_ms());
            (s.take_actions(), s.take_notices())
        })
    };
    for n in notices {
        w.borrow_mut().toast(&n.text);
    }
    for a in actions {
        action(w, a);
    }
    push(w, false);
}

fn action(w: &Rc<RefCell<Win>>, a: LearnAction) {
    match a {
        LearnAction::RunTool { tool_call_id, tool, note_id } => {
            let (ok, text) = match tool.as_str() {
                "open_note" | "open_learn" => {
                    let local = note_id.as_deref().and_then(uuid_of).is_some_and(|u| w.borrow().lib.store.note(u).ok().flatten().is_some());
                    match (note_id, local) {
                        (Some(id), true) => {
                            w.borrow_mut().open_note(&id, 0);
                            if tool == "open_learn" {
                                open_learn(w);
                            }
                            (true, if tool == "open_learn" { tr("ai-tool-study-ok") } else { tr("ai-tool-open-ok") })
                        }
                        (None, _) if tool == "open_learn" => {
                            open_learn(w);
                            (true, tr("ai-tool-study-ok"))
                        }
                        _ => (false, tr("desktop-learn-note-n-pas-encore-cet")),
                    }
                }
                "start_recording" => {
                    if w.borrow().pane().is_none() {
                        (false, tr("web-io-aucune-note-ouverte"))
                    } else {
                        audio_ui::toggle_record(w);
                        (true, tr("web-learn-enregistrement-demarre"))
                    }
                }
                other => (false, format!("outil « {other} » non pris en charge")),
            };
            run(w, LearnCommand::ChatToolResult { tool_call_id, ok, text });
        }
        LearnAction::OpenUrl { url } => {
            if let Err(e) = crate::platform::open_in_viewer(std::path::Path::new(&url)) {
                w.borrow_mut().toast(&tr1("desktop-learn-ouverture-impossible", e));
            }
        }
        LearnAction::PdfReady { note_id, file_name, bytes } => {
            let mut win = w.borrow_mut();
            let pdf = win.pdf.clone();
            let res = {
                let Win { panes, lib, focused, .. } = &mut *win;
                let pane = [*focused, 0, 1].into_iter().find(|i| panes[*i].as_ref().is_some_and(|p| nb_app::types::id_of(p.ed.note_id) == note_id));
                match pane.and_then(|i| panes[i].as_mut()) {
                    Some(p) => pdf.insert_into(&mut p.ed, &lib.store, bytes, &file_name).map(|n| tr2("desktop-learn-page-s-ajoutee-s-depuis", n, &file_name)),
                    None => pdf.import_as_note(lib, bytes, &file_name).map(|_| tr1("desktop-learn-importe-nouvelle-note", &file_name)),
                }
            };
            match res {
                Ok(msg) => {
                    win.toast(&msg);
                    win.after_edit();
                    win.push_library();
                }
                Err(e) => win.error(&tr("desktop-learn-conversion-office"), &e),
            }
        }
        LearnAction::NoteCreated { title, .. } => {
            w.borrow_mut().toast(&tr1("desktop-learn-creee-serveur-elle-arrive-synchronisation", &title));
        }
    }
}

fn close_other_panels(w: &Rc<RefCell<Win>>) {
    if let Some(a) = w.borrow().app() {
        let e = a.global::<crate::Eng>();
        if e.get_study_open() {
            e.set_study_open(false);
        }
        let au = a.global::<crate::Au>();
        if au.get_panel() {
            au.set_panel(false);
        }
    }
}

fn open_learn(w: &Rc<RefCell<Win>>) {
    let note = note_of(&w.borrow());
    close_other_panels(w);
    if let Some(a) = w.borrow().app() {
        let g = a.global::<crate::Ai>();
        g.set_chat_open(false);
        g.set_learn_open(true);
    }
    if with_learn(&w.borrow().lib.store, |s| s.enabled()) {
        run(w, LearnCommand::Refresh);
        if let Some(n) = note {
            run(w, LearnCommand::LoadStudy { note_id: n });
        }
    }
    push(w, true);
}

fn open_chat(w: &Rc<RefCell<Win>>, library: bool) {
    let (note, in_library) = {
        let win = w.borrow();
        let in_library = win.app().is_some_and(|a| a.global::<Ui>().get_screen() == 0);
        (note_of(&win), in_library)
    };
    let library = library || in_library || note.is_none();
    if let Some(a) = w.borrow().app() {
        let g = a.global::<crate::Ai>();
        g.set_learn_open(false);
        g.set_chat_library(library);
        g.set_chat_open(true);
        g.set_threads_open(false);
    }
    close_other_panels(w);
    let enabled = with_learn(&w.borrow().lib.store, |s| s.enabled());
    if enabled {
        run(w, LearnCommand::ChatOpen { note_id: if library { None } else { note } });
        run(w, LearnCommand::Refresh);
    }
    push(w, true);
}

/// Réglages ▸ « IA et apps d'IA » : apps connectées et usage.
pub(super) fn settings_opened(w: &Rc<RefCell<Win>>) {
    set_ai_settings(true);
    if with_learn(&w.borrow().lib.store, |s| s.enabled()) {
        run(w, LearnCommand::ConnectedApps);
        run(w, LearnCommand::Refresh);
    }
    push(w, true);
}

fn start(w: &Rc<RefCell<Win>>, i: i32) {
    let kind = kind_of(i);
    let len = w.borrow().app().map(|a| a.global::<crate::Ai>().get_summary_length()).unwrap_or(1);
    let r = {
        let win = w.borrow();
        let Some(p) = win.pane() else {
            drop(win);
            w.borrow_mut().toast(&tr("desktop-learn-ouvrez-abord-note"));
            return;
        };
        let note = nb_app::types::id_of(p.ed.note_id);
        let ctx = nb_app::learn::job_context(&p.ed);
        let opts = nb_app::learn::JobOptions { length: (kind == LearnKind::Summary).then(|| ["short", "medium", "long"][len.clamp(0, 2) as usize].to_string()), ..Default::default() };
        with_learn(&win.lib.store, |s| {
            s.mark_insert_error(&note, kind, None);
            s.start_job(&note, kind, opts, ctx)
        })
    };
    if let Err(e) = r {
        if e.code != "quota_exceeded" {
            w.borrow_mut().toast(&e.title);
        }
    }
    push(w, true);
}

fn insert(w: &Rc<RefCell<Win>>, i: i32, force: bool) {
    let kind = kind_of(i);
    let mut win = w.borrow_mut();
    let Some(note) = note_of(&win) else { return };
    let Some((md, fp)) = with_learn(&win.lib.store, |s| s.result_markdown(&note, kind)) else { return };
    let changed = {
        let Some(p) = win.pane() else { return };
        kind == LearnKind::FinishNotes && fp.is_some_and(|fp| Some(fp) != nb_app::learn::job_context(&p.ed).fingerprint)
    };
    if changed && !force {
        with_learn(&win.lib.store, |s| s.mark_insert_error(&note, kind, Some(nb_app::learn::LearnError::from_code("note_changed", &Default::default()))));
        drop(win);
        push(w, true);
        return;
    }
    let res = match win.pane_mut() {
        Some(p) => nb_app::learn::insert_markdown(&mut p.ed, &md),
        None => return,
    };
    match res {
        Ok(_) => {
            with_learn(&win.lib.store, |s| s.mark_insert_error(&note, kind, None));
            win.after_edit();
            win.toast(&if kind == LearnKind::FinishNotes { tr("desktop-learn-texte-transcriptions-reunis-notes-completes") } else { tr("desktop-learn-synthese-inseree-note-z-annuler") });
        }
        Err(e) => win.toast(&e),
    }
    drop(win);
    push(w, true);
}

fn copy(w: &Rc<RefCell<Win>>, i: i32) {
    let win = w.borrow();
    let Some(note) = note_of(&win) else { return };
    let md = with_learn(&win.lib.store, |s| s.result_markdown(&note, kind_of(i)));
    drop(win);
    if let Some((md, _)) = md {
        if let Ok(mut c) = arboard::Clipboard::new() {
            let _ = c.set_text(md);
        }
        w.borrow_mut().toast(&tr("desktop-learn-copie-presse-papiers-markdown"));
    }
}

fn attach(w: &Rc<RefCell<Win>>) {
    let Some(paths) = rfd::FileDialog::new().set_title(tr("desktop-learn-joindre-images")).add_filter(tr("desktop-learn-images"), &["png", "jpg", "jpeg", "gif", "webp"]).pick_files() else { return };
    for p in paths {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("image").to_string();
        match std::fs::read(&p) {
            Ok(bytes) => {
                if let LearnReply::Error(e) = run(w, LearnCommand::ChatAttach { bytes, name }) {
                    if e.code == "attachments_limit" {
                        break;
                    }
                }
            }
            Err(e) => w.borrow_mut().toast(&tr1("desktop-learn-lecture-impossible", e)),
        }
    }
}

fn convert_office(w: &Rc<RefCell<Win>>) {
    let Some(note) = note_of(&w.borrow()) else {
        w.borrow_mut().toast(&tr("desktop-learn-ouvrez-abord-note-qui-recevra"));
        return;
    };
    let Some(path) = rfd::FileDialog::new()
        .set_title(tr("desktop-learn-convertir-document-office-serveur"))
        .add_filter(tr("desktop-learn-documents"), &["doc", "docx", "odt", "rtf", "ppt", "pptx", "odp", "xls", "xlsx", "ods", "csv"])
        .pick_file()
    else {
        return;
    };
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("document").to_string();
    match std::fs::read(&path) {
        Ok(bytes) => {
            run(w, LearnCommand::ConvertOffice { note_id: note, bytes, file_name: name.clone() });
            w.borrow_mut().toast(&tr1("desktop-learn-conversion-serveur", &name));
        }
        Err(e) => w.borrow_mut().toast(&tr1("desktop-learn-lecture-impossible", e)),
    }
}

pub(super) fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let g = app.global::<crate::Ai>();
    on!(g, on_toggle_learn, win, | | {
        let open = win.borrow().app().is_some_and(|a| a.global::<crate::Ai>().get_learn_open());
        if open {
            if let Some(a) = win.borrow().app() {
                a.global::<crate::Ai>().set_learn_open(false);
            }
        } else {
            open_learn(&win);
        }
    });
    on!(g, on_toggle_chat, win, | | {
        let open = win.borrow().app().is_some_and(|a| a.global::<crate::Ai>().get_chat_open());
        if open {
            if let Some(a) = win.borrow().app() {
                a.global::<crate::Ai>().set_chat_open(false);
            }
        } else {
            open_chat(&win, false);
        }
    });
    on!(g, on_refresh, win, | | {
        run(&win, LearnCommand::Refresh);
    });
    on!(g, on_start, win, |i| start(&win, i));
    on!(g, on_cancel, win, |i| {
        let note = note_of(&win.borrow());
        if let Some(note) = note {
            run(&win, LearnCommand::CancelJob { note_id: note, kind: kind_of(i) });
        }
    });
    on!(g, on_insert, win, |i, force| insert(&win, i, force));
    on!(g, on_copy, win, |i| copy(&win, i));
    on!(g, on_open_cards, win, | | {
        let app = win.borrow().app();
        if let Some(a) = app {
            a.global::<crate::Ai>().set_learn_open(false);
            let e = a.global::<crate::Eng>();
            if !e.get_study_open() {
                e.invoke_study_toggle();
            }
        }
    });
    on!(g, on_quiz_start, win, | | {
        let note = note_of(&win.borrow());
        if let Some(note) = note {
            run(&win, LearnCommand::QuizStart { note_id: note });
        }
    });
    on!(g, on_quiz_choose, win, |i| {
        run(&win, LearnCommand::QuizAnswer { choice: i.max(0) as u32 });
    });
    on!(g, on_quiz_next, win, | | {
        run(&win, LearnCommand::QuizNext);
    });
    on!(g, on_quiz_prev, win, | | {
        run(&win, LearnCommand::QuizPrevious);
    });
    on!(g, on_quiz_skip, win, | | {
        run(&win, LearnCommand::QuizSkip);
    });
    on!(g, on_quiz_explain, win, | | {
        run(&win, LearnCommand::QuizExplain);
    });
    on!(g, on_quiz_restart, win, | | {
        run(&win, LearnCommand::QuizRestart);
    });
    on!(g, on_quiz_close, win, | | {
        run(&win, LearnCommand::QuizClose);
    });
    on!(g, on_chat_scope, win, |library| open_chat(&win, library));
    on!(g, on_chat_new, win, | | {
        let library = win.borrow().app().is_some_and(|a| a.global::<crate::Ai>().get_chat_library());
        open_chat(&win, library);
    });
    on!(g, on_chat_threads, win, | | {
        let open = win.borrow().app().map(|a| {
            let g = a.global::<crate::Ai>();
            g.set_threads_open(!g.get_threads_open());
            g.get_threads_open()
        });
        if open == Some(true) {
            run(&win, LearnCommand::ChatThreads);
        }
    });
    on!(g, on_chat_select, win, |id| {
        if let Some(a) = win.borrow().app() {
            a.global::<crate::Ai>().set_threads_open(false);
        }
        run(&win, LearnCommand::ChatSelect { thread_id: id.to_string() });
    });
    on!(g, on_chat_delete, win, |id| {
        run(&win, LearnCommand::ChatDelete { thread_id: id.to_string() });
    });
    on!(g, on_chat_attach, win, | | attach(&win));
    on!(g, on_chat_remove, win, |i| {
        run(&win, LearnCommand::ChatRemoveAttachment { index: i.max(0) as u32 });
    });
    on!(g, on_chat_send, win, |text| {
        let r = run(&win, LearnCommand::ChatSend { text: text.to_string(), selection: None });
        if r == LearnReply::Ok {
            if let Some(a) = win.borrow().app() {
                a.global::<crate::Ai>().set_draft("".into());
            }
        }
    });
    on!(g, on_chat_tool, win, |id, ok| {
        run(&win, LearnCommand::ChatAnswerTool { tool_call_id: id.to_string(), approve: ok });
        tick(&win);
    });
    on!(g, on_chat_cancel, win, | | {
        run(&win, LearnCommand::ChatCancel);
    });
    on!(g, on_chat_retry, win, | | {
        run(&win, LearnCommand::ChatRetry);
    });
    on!(g, on_mcp_open, win, |link| {
        if run(&win, LearnCommand::McpOpen { link: link.to_string() }) == LearnReply::Ok {
            if let Some(a) = win.borrow().app() {
                let g = a.global::<crate::Ai>();
                g.set_mcp_allow_write(false);
                g.set_modal("mcp".into());
            }
        }
    });
    on!(g, on_mcp_answer, win, |ok| {
        let allow = win.borrow().app().is_some_and(|a| a.global::<crate::Ai>().get_mcp_allow_write());
        run(&win, LearnCommand::McpAnswer { approve: ok, allow_write: allow });
    });
    on!(g, on_mcp_close, win, | | {
        run(&win, LearnCommand::McpClose);
        let app = win.borrow().app();
        if let Some(a) = app {
            a.global::<crate::Ai>().set_modal("".into());
        }
    });
    on!(g, on_apps_refresh, win, | | {
        run(&win, LearnCommand::ConnectedApps);
    });
    on!(g, on_app_revoke, win, |id| {
        run(&win, LearnCommand::RevokeApp { app_id: id.to_string() });
    });
    g.set_report_reasons(ModelRc::new(VecModel::from(nb_app::learn::REPORT_REASONS.iter().map(|r| SharedString::from(nb_app::learn::report_reason_label(r))).collect::<Vec<_>>())));
    on!(g, on_report_open, win, |target, id, turn| {
        let app = win.borrow().app();
        if let Some(a) = app {
            let g = a.global::<crate::Ai>();
            g.set_report_target(target);
            g.set_report_id(id);
            g.set_report_turn(turn);
            g.set_report_reason(-1);
            g.set_report_comment("".into());
            g.set_report_state(0);
            g.set_report_error("".into());
            g.set_modal("report".into());
        }
    });
    on!(g, on_report_send, win, | | {
        let app = win.borrow().app();
        let Some(a) = app else { return };
        let g = a.global::<crate::Ai>();
        let Some(reason) = usize::try_from(g.get_report_reason()).ok().and_then(|i| nb_app::learn::REPORT_REASONS.get(i)) else { return };
        let target = if g.get_report_target() == "job" { nb_app::learn::ReportTarget::Job } else { nb_app::learn::ReportTarget::Chat };
        let turn = g.get_report_turn();
        let comment = g.get_report_comment().to_string();
        let cmd = LearnCommand::ReportAnswer { target, id: g.get_report_id().to_string(), turn_index: (turn >= 0).then_some(turn), reason: (*reason).to_string(), comment: (!comment.trim().is_empty()).then_some(comment) };
        g.set_report_state(1);
        match run(&win, cmd) {
            LearnReply::Error(e) => {
                g.set_report_state(4);
                g.set_report_error(e.title.into());
            }
            _ => push(&win, false),
        }
    });
    on!(g, on_yt_import, win, |url| {
        run(&win, LearnCommand::YoutubeImport { url: url.trim().to_string(), language: None });
    });
    on!(g, on_convert_office, win, | | convert_office(&win));
    on!(g, on_open_settings, win, | | {
        set_ai_settings(false);
        super::engines_ui::ui_action(&win, "settings:sync");
    });
    // Premier état : serveur réglé ou non, droits.
    push(win, true);
    if with_learn(&win.borrow().lib.store, |s| s.enabled()) {
        let _ = with_learn(&win.borrow().lib.store, |s| s.command(LearnCommand::Refresh, nb_app::now_ms()));
    }
}

/// Lien `dowze-note://mcp-consent?…` reçu au lancement (argument de la ligne de commande).
pub(crate) fn open_link(w: &Rc<RefCell<Win>>, link: &str) {
    if link.starts_with("dowze-note://mcp-consent") {
        if let Some(a) = w.borrow().app() {
            a.global::<crate::Ai>().invoke_mcp_open(link.into());
        }
    }
}
