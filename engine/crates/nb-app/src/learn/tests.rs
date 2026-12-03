//! Tests du client Learn / IA contre le faux serveur ([`super::mock`]).

use std::time::{Duration, Instant};

use super::mock::MockLearnServer;
use super::*;

fn service(srv: &MockLearnServer) -> LearnService {
    let mut s = LearnService::default().with_default_transport();
    s.configure(&srv.url, "jeton");
    s
}

/// Fait tourner l'horloge jusqu'à `f` (5 s au plus).
fn until(s: &mut LearnService, mut f: impl FnMut(&LearnService) -> bool) {
    let t0 = Instant::now();
    let mut now = 1_000;
    while !f(s) {
        assert!(t0.elapsed() < Duration::from_secs(8), "délai dépassé ; vue : {:#?}", s.record(None));
        now += 50;
        s.tick(now);
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn job(s: &LearnService, note: &str, k: LearnKind) -> JobRecord {
    s.record(Some(note)).jobs.into_iter().find(|j| j.kind == Some(k)).unwrap_or_default()
}

fn done(s: &LearnService, note: &str, k: LearnKind) -> bool {
    matches!(job(s, note, k).state, JobState::Succeeded | JobState::Failed)
}

fn start(s: &mut LearnService, note: &str, kind: LearnKind) {
    assert_eq!(s.command(LearnCommand::StartJob { note_id: note.into(), kind, length: None, count: None, difficulty: None, language: None }, 1), LearnReply::Ok);
}

#[test]
fn server_off_and_offline() {
    let mut s = LearnService::default().with_default_transport();
    assert!(!s.record(None).enabled);
    let LearnReply::Error(e) = s.command(LearnCommand::StartJob { note_id: "n".into(), kind: LearnKind::Summary, length: None, count: None, difficulty: None, language: None }, 1) else { panic!() };
    assert_eq!(e.code, "server_off");
    assert_eq!(http_base("ws://127.0.0.1:8080/v1/sync"), "http://127.0.0.1:8080");
    assert_eq!(http_base("wss://dowze-note.example/v1/sync"), "https://dowze-note.example");
    // Port fermé : « Pas de connexion ».
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    s.configure(&format!("http://127.0.0.1:{port}"), "");
    start(&mut s, "n", LearnKind::Summary);
    until(&mut s, |s| done(s, "n", LearnKind::Summary));
    assert_eq!(job(&s, "n", LearnKind::Summary).error.unwrap().code, "offline");
}

#[test]
fn summary_streams_then_inserts_in_one_undo_step() {
    let srv = MockLearnServer::start();
    srv.with(|st| st.token = "jeton".into());
    let mut s = service(&srv);
    assert_eq!(s.command(LearnCommand::Refresh, 1), LearnReply::Ok);
    until(&mut s, |s| s.record(None).quota.is_some() && !s.busy());
    let r = s.record(None);
    assert_eq!(r.quota.as_ref().unwrap().badge, "IA : 3 / 20");
    assert!(r.conversion_available);
    assert!(r.library_index.contains("12"));

    start(&mut s, "note-1", LearnKind::Summary);
    assert_eq!(job(&s, "note-1", LearnKind::Summary).status, "En attente…");
    until(&mut s, |s| done(s, "note-1", LearnKind::Summary));
    let j = job(&s, "note-1", LearnKind::Summary);
    assert_eq!(j.state, JobState::Succeeded, "{j:?}");
    assert!(j.markdown.contains("**mitochondries**"));
    assert_eq!(j.key_points.len(), 2);
    assert!(j.can_insert);
    assert_eq!(j.display.lines().next(), Some("Résumé"));
    assert!(j.display.contains("dans les mitochondries ;") && j.display.contains("les chloroplastes."), "{}", j.display);
    assert_eq!(markdown_display("- [ ] Relire\n* point **gras**\n2 * 3"), "☐ Relire\n• point gras\n2 * 3");
    let (md, _) = s.result_markdown("note-1", LearnKind::Summary).unwrap();
    assert!(md.contains("- [ ] Relire le chapitre 3"), "{md}");

    let mut ed = crate::EditorController::blank(nb_model::ids::SiteId(3));
    ed.resize(900.0, 1000.0);
    let undo_before = ed.can_undo();
    let id = insert_markdown(&mut ed, &md).unwrap();
    let text = ed.note.state().text(id).unwrap().plain_text();
    assert!(text.starts_with("Résumé"), "{text}");
    assert!(text.contains("mitochondries"));
    #[cfg(feature = "text")]
    {
        // Gras repris du Markdown.
        let t = ed.note.state().text(id).unwrap();
        assert!(t.runs().iter().any(|r| r.text.contains("mitochondries") && r.style.bold), "gras attendu : {:?}", t.runs());
        assert!(t.paragraphs().iter().any(|p| p.style != nb_model::text::ParagraphStyle::default()), "titre ou liste attendus");
    }
    assert!(ed.can_undo());
    ed.undo();
    assert!(ed.note.state().live_entity(id).is_none(), "une seule étape d'annulation");
    assert_eq!(ed.can_undo(), undo_before);
    // Requêtes : en-têtes et corps de la tâche.
    let reqs = srv.requests();
    assert!(reqs.contains(&"POST /v1/ai/jobs".to_string()));
    assert!(reqs.iter().any(|r| r.starts_with("GET /v1/ai/jobs/") && r.ends_with("/events")));
}

#[test]
fn flashcards_arrive_by_sync_and_finish_notes_need_transcript() {
    let srv = MockLearnServer::start();
    let mut s = service(&srv);
    start(&mut s, "n2", LearnKind::Flashcards);
    until(&mut s, |s| done(s, "n2", LearnKind::Flashcards));
    let j = job(&s, "n2", LearnKind::Flashcards);
    assert!(j.deck_added && j.card_count == 6 && !j.can_insert, "{j:?}");
    assert!(s.take_notices().iter().any(|n| n.text.contains("synchronisation")));
    let body = srv.with(|st| st.bodies.iter().find(|(p, _)| p == "/v1/ai/jobs").map(|(_, b)| b.clone()).unwrap());
    assert_eq!(body["options"]["add_to_note"], json!(true));
    assert_eq!(body["sources"][0], json!({ "type": "note", "ref": "n2" }));

    srv.with(|st| st.transcript = false);
    start(&mut s, "n2", LearnKind::FinishNotes);
    until(&mut s, |s| done(s, "n2", LearnKind::FinishNotes));
    let e = job(&s, "n2", LearnKind::FinishNotes).error.unwrap();
    assert_eq!((e.code.as_str(), e.title.as_str()), ("transcript_missing", "Aucune transcription"));
    srv.with(|st| st.transcript = true);
    start(&mut s, "n2", LearnKind::FinishNotes);
    until(&mut s, |s| done(s, "n2", LearnKind::FinishNotes));
    assert!(job(&s, "n2", LearnKind::FinishNotes).markdown.contains("Notes complétées"));
    let last = srv.with(|st| st.bodies.iter().rev().find(|(p, _)| p == "/v1/ai/jobs").map(|(_, b)| b.clone()).unwrap());
    assert_eq!(last["options"]["add_to_note"], json!(false), "notes complétées insérées par le client");
}

#[test]
fn quiz_session_explain_and_short_notes() {
    let srv = MockLearnServer::start();
    let mut s = service(&srv);
    srv.with(|st| st.short_notes = true);
    start(&mut s, "n3", LearnKind::Quiz);
    until(&mut s, |s| done(s, "n3", LearnKind::Quiz));
    assert_eq!(job(&s, "n3", LearnKind::Quiz).error.unwrap().code, "input_too_short");
    srv.with(|st| st.short_notes = false);
    start(&mut s, "n3", LearnKind::Quiz);
    until(&mut s, |s| done(s, "n3", LearnKind::Quiz));
    assert_eq!(job(&s, "n3", LearnKind::Quiz).questions.len(), 5);
    assert_eq!(s.command(LearnCommand::QuizStart { note_id: "n3".into() }, 2), LearnReply::Ok);
    until(&mut s, |s| !s.busy());
    let q = s.record(Some("n3")).quiz.unwrap();
    assert_eq!((q.index, q.total, q.chosen), (0, 5, None));
    s.command(LearnCommand::QuizAnswer { choice: 0 }, 3);
    s.command(LearnCommand::QuizExplain, 3);
    until(&mut s, |s| s.record(None).quiz.unwrap().extra_explanation.is_some());
    assert!(s.record(None).quiz.unwrap().extra_explanation.unwrap().contains("bonne réponse"));
    s.command(LearnCommand::QuizNext, 4);
    s.command(LearnCommand::QuizAnswer { choice: 2 }, 4);
    s.command(LearnCommand::QuizNext, 4);
    for _ in 0..3 {
        s.command(LearnCommand::QuizSkip, 5);
    }
    let q = s.record(None).quiz.unwrap();
    assert!(q.finished);
    assert_eq!((q.correct, q.incorrect, q.skipped, q.score_percent), (1, 1, 3, 20));
    until(&mut s, |s| !s.busy());
    let reqs = srv.requests();
    assert!(reqs.contains(&"POST /v1/study/sessions".to_string()));
    assert!(reqs.iter().filter(|r| r.starts_with("PATCH /v1/study/sessions/")).count() >= 3);
}

#[test]
fn quota_exhausted_blocks_jobs_and_chat() {
    let srv = MockLearnServer::start();
    srv.with(|st| st.quota_used = 20);
    let mut s = service(&srv);
    s.command(LearnCommand::Refresh, 1);
    until(&mut s, |s| s.record(None).quota.is_some());
    let r = s.record(None);
    assert!(r.quota.unwrap().exhausted && r.chat.quota_blocked && !r.chat.can_send);
    let LearnReply::Error(e) = s.command(LearnCommand::StartJob { note_id: "n".into(), kind: LearnKind::Summary, length: None, count: None, difficulty: None, language: None }, 2) else { panic!() };
    assert!(e.upgrade && e.code == "quota_exceeded");
    assert!(e.detail.contains("renouvelle"), "{e:?}");
    // Le serveur refuse aussi (403) : l'erreur arrive sous le message.
    let mut s2 = service(&srv);
    s2.command(LearnCommand::ChatOpen { note_id: None }, 1);
    s2.command(LearnCommand::ChatSend { text: "Bonjour".into(), selection: None }, 1);
    until(&mut s2, |s| s.record(None).chat.status == ChatStatus::Failed);
    let c = s2.record(None).chat;
    assert!(c.quota_blocked);
    assert_eq!(c.error.unwrap().code, "quota_exceeded");
}

#[test]
fn chat_streams_and_tools_need_approval() {
    let srv = MockLearnServer::start();
    let mut s = service(&srv);
    assert_eq!(s.command(LearnCommand::ChatOpen { note_id: Some("note-c".into()) }, 1), LearnReply::Ok);
    s.command(LearnCommand::ChatSend { text: "Que fait la mitochondrie ?".into(), selection: Some("ATP".into()) }, 1);
    assert_eq!(s.record(None).chat.status_text, "Réflexion…");
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::Idle && !s.busy());
    let c = s.record(None).chat;
    assert_eq!(c.messages.len(), 2);
    assert!(c.messages[1].text.contains("ATP"), "{:?}", c.messages);
    assert_eq!(c.messages[1].citations, vec!["note-c".to_string()]);
    let turn = srv.with(|st| st.bodies.iter().find(|(p, _)| p.ends_with("/turns")).map(|(_, b)| b.clone()).unwrap());
    assert_eq!(turn["context"], json!({ "note_id": "note-c", "selection": "ATP" }));
    assert_eq!(turn["turn_index"], json!(0));

    // Outil exécuté par le client après accord.
    s.command(LearnCommand::ChatSend { text: "Ouvre la note sur la cellule".into(), selection: None }, 2);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::AwaitingTools);
    let t = s.record(None).chat.messages.last().unwrap().tools[0].clone();
    assert_eq!((t.tool.as_str(), t.executor.as_str(), t.state), ("open_note", "client", ToolState::Pending));
    assert_eq!(t.prompt, "Autoriser la discussion à ouvrir une note ?");
    s.command(LearnCommand::ChatAnswerTool { tool_call_id: t.id.clone(), approve: true }, 3);
    let acts = s.take_actions();
    assert!(matches!(&acts[..], [LearnAction::RunTool { tool, note_id: Some(_), .. }] if tool == "open_note"), "{acts:?}");
    s.command(LearnCommand::ChatToolResult { tool_call_id: t.id.clone(), ok: true, text: "Note ouverte".into() }, 4);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::Idle && !s.busy());
    let c = s.record(None).chat;
    assert!(c.messages.last().unwrap().text.contains("C'est fait"));
    let tool = c.messages.iter().flat_map(|m| m.tools.iter()).find(|x| x.id == t.id).unwrap();
    assert_eq!((tool.state, tool.outcome.as_str()), (ToolState::Done, "Note ouverte"));

    // Outil serveur refusé.
    s.command(LearnCommand::ChatSend { text: "Crée un plan".into(), selection: None }, 5);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::AwaitingTools);
    let t = s.record(None).chat.messages.last().unwrap().tools[0].clone();
    assert_eq!(t.prompt, "Autoriser la discussion à créer la note « Plan de révision » ?");
    s.command(LearnCommand::ChatAnswerTool { tool_call_id: t.id.clone(), approve: false }, 6);
    assert!(s.take_actions().is_empty());
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::Idle && !s.busy());
    let c = s.record(None).chat;
    assert!(c.messages.last().unwrap().text.contains("Entendu"));
    assert_eq!(c.messages.iter().flat_map(|m| m.tools.iter()).find(|x| x.id == t.id).unwrap().state, ToolState::Denied);

    // Recherche automatique.
    s.command(LearnCommand::ChatSend { text: "Cherche la photosynthèse".into(), selection: None }, 7);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::Idle && !s.busy());
    assert!(s.record(None).chat.messages.last().unwrap().searched);

    // Fils : liste, rechargement, suppression.
    s.command(LearnCommand::ChatThreads, 8);
    until(&mut s, |s| !s.record(None).threads.is_empty());
    let th = s.record(None).threads[0].clone();
    assert_eq!(th.title, "Que fait la mitochondrie ?");
    s.command(LearnCommand::ChatSelect { thread_id: th.thread_id.clone() }, 9);
    until(&mut s, |s| !s.record(None).chat.messages.is_empty() && !s.busy());
    let c = s.record(None).chat;
    assert_eq!(c.messages.iter().filter(|m| m.role == "user").count(), 4);
    assert!(c.messages.iter().flat_map(|m| m.tools.iter()).all(|t| t.state != ToolState::Pending));
    s.command(LearnCommand::ChatSend { text: "Merci".into(), selection: None }, 10);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::Idle && !s.busy());
    assert!(s.record(None).chat.error.is_none(), "index de tour repris du fil rechargé");
    s.command(LearnCommand::ChatDelete { thread_id: th.thread_id }, 11);
    until(&mut s, |s| !s.busy());
    assert!(s.record(None).threads.is_empty());
}

/// Signalement d'une réponse : rang du tour côté serveur (pas la position dans le fil), réponses
/// 201 / 200 / 429 / 404, motif inconnu refusé, résultat d'une tâche.
#[test]
fn report_answers_with_server_turn_index() {
    let srv = MockLearnServer::start();
    let mut s = service(&srv);
    s.command(LearnCommand::ChatOpen { note_id: Some("note-r".into()) }, 1);
    s.command(LearnCommand::ChatSend { text: "Que fait la mitochondrie ?".into(), selection: None }, 1);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::Idle && !s.busy());
    // Tour avec outil client : user 2, assistant 3 (appel), résultat 4, assistant 5 (texte final).
    s.command(LearnCommand::ChatSend { text: "Ouvre la note sur la cellule".into(), selection: None }, 2);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::AwaitingTools);
    let t = s.record(None).chat.messages.last().unwrap().tools[0].clone();
    assert_eq!(s.record(None).chat.messages.last().unwrap().turn_index, Some(3), "tour de l'appel d'outil");
    s.command(LearnCommand::ChatAnswerTool { tool_call_id: t.id.clone(), approve: true }, 3);
    let _ = s.take_actions();
    s.command(LearnCommand::ChatToolResult { tool_call_id: t.id, ok: true, text: "Note ouverte".into() }, 4);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::Idle && !s.busy());
    let c = s.record(None).chat;
    let turns: Vec<(String, Option<i32>)> = c.messages.iter().map(|m| (m.role.clone(), m.turn_index)).collect();
    // La suite après l'outil est un message à part : position 4 dans la liste, tour 5 au serveur.
    assert_eq!(turns, vec![("user".into(), Some(0)), ("assistant".into(), Some(1)), ("user".into(), Some(2)), ("assistant".into(), Some(3)), ("assistant".into(), Some(5))]);
    let last = c.messages.last().unwrap();
    assert!(last.text.contains("C'est fait"));

    // Signalement : le rang du serveur (5), pas la position (4).
    let report = |reason: &str, turn: Option<i32>| LearnCommand::ReportAnswer { target: ReportTarget::Chat, id: String::new(), turn_index: turn, reason: reason.into(), comment: Some("  Faux : la note n'existe pas.  ".into()) };
    assert_eq!(s.command(report("inaccurate", last.turn_index), 5), LearnReply::Ok);
    assert_eq!(s.record(None).report.state, ReportState::Sending);
    until(&mut s, |s| !s.busy());
    assert_eq!(s.record(None).report.state, ReportState::Sent);
    let body = srv.with(|st| st.bodies.iter().rev().find(|(p, _)| p.ends_with("/ai/reports")).map(|(_, b)| b.clone()).unwrap());
    assert_eq!((body["target"].as_str(), body["turn_index"].as_i64(), body["reason"].as_str()), (Some("chat"), Some(5), Some("inaccurate")));
    assert_eq!(body["comment"], json!("Faux : la note n'existe pas."));
    assert_eq!(body["thread_id"].as_str(), Some(c.thread_id.as_str()));
    assert!(s.take_notices().iter().any(|n| n.text.contains("signalement a été envoyé")));
    // Deuxième fois : déjà signalé (200).
    s.command(report("inaccurate", last.turn_index), 6);
    until(&mut s, |s| !s.busy());
    assert_eq!(s.record(None).report.state, ReportState::AlreadyReported);
    // Rang qui n'est pas un tour de l'assistant (404) ; motif inconnu refusé tout de suite.
    s.command(report("other", Some(4)), 7);
    until(&mut s, |s| !s.busy());
    assert!(matches!(s.record(None).report.state, ReportState::Failed(ref e) if e.code == "not_found"));
    assert!(matches!(s.command(report("boring", Some(5)), 8), LearnReply::Error(_)));
    assert!(matches!(s.command(report("other", None), 8), LearnReply::Error(_)), "réponse sans rang");
    // Limite quotidienne (429).
    srv.with(|st| st.report_limit = Some(1));
    s.command(report("harmful", Some(1)), 9);
    until(&mut s, |s| !s.busy());
    assert!(matches!(s.record(None).report.state, ReportState::Failed(ref e) if e.code == "rate_limited" && e.title == "Trop de signalements"));
    srv.with(|st| st.report_limit = None);

    // Résultat d'une tâche Learn.
    start(&mut s, "note-r", LearnKind::Summary);
    until(&mut s, |s| done(s, "note-r", LearnKind::Summary) && !s.busy());
    let jid = job(&s, "note-r", LearnKind::Summary).job_id;
    s.command(LearnCommand::ReportAnswer { target: ReportTarget::Job, id: jid.clone(), turn_index: None, reason: "copyright".into(), comment: None }, 10);
    until(&mut s, |s| !s.busy());
    assert_eq!(s.record(None).report.state, ReportState::Sent);
    assert!(srv.with(|st| st.reports.contains(&format!("job:{jid}"))));
}

#[test]
fn chat_attachments_conflict_and_cancel() {
    let srv = MockLearnServer::start();
    let mut s = service(&srv);
    s.command(LearnCommand::ChatOpen { note_id: None }, 1);
    let png = |n: u8| {
        let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
        b.extend([n; 32]);
        b
    };
    let LearnReply::Error(e) = s.command(LearnCommand::ChatAttach { bytes: b"%PDF-1.4".to_vec(), name: "doc.pdf".into() }, 1) else { panic!() };
    assert_eq!(e.title, "Images uniquement");
    for i in 0..4 {
        assert_eq!(s.command(LearnCommand::ChatAttach { bytes: png(i), name: format!("i{i}.png") }, 1), LearnReply::Ok);
    }
    let LearnReply::Error(e) = s.command(LearnCommand::ChatAttach { bytes: png(9), name: "trop.png".into() }, 1) else { panic!() };
    assert_eq!(e.code, "attachments_limit");
    until(&mut s, |s| s.record(None).chat.attachments.iter().all(|a| a.state == 1));
    s.command(LearnCommand::ChatRemoveAttachment { index: 3 }, 2);
    s.command(LearnCommand::ChatSend { text: "Que montrent ces images ?".into(), selection: None }, 2);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::Idle && !s.busy());
    let c = s.record(None).chat;
    assert!(c.attachments.is_empty());
    assert_eq!(c.messages[0].attachments, 3);
    assert!(c.messages[1].text.contains("3 image(s)"));

    // Tour en conflit (un autre appareil a écrit) : index attendu relu puis rejoué.
    s.chat.next_turn = 0;
    s.command(LearnCommand::ChatSend { text: "Encore une question".into(), selection: None }, 3);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::Idle && !s.busy());
    assert!(s.record(None).chat.error.is_none());
    assert_eq!(s.chat.next_turn, 4);

    // Annulation pendant une réponse lente.
    s.command(LearnCommand::ChatSend { text: "Réponds lentement (lent)".into(), selection: None }, 4);
    until(&mut s, |s| s.record(None).chat.status == ChatStatus::Streaming);
    s.command(LearnCommand::ChatCancel, 5);
    until(&mut s, |s| !s.busy());
    let c = s.record(None).chat;
    assert_eq!(c.status, ChatStatus::Idle);
    assert!(c.messages.last().unwrap().cancelled);
    assert!(srv.requests().iter().any(|r| r.ends_with("/cancel")));
}

#[test]
fn mcp_consent_youtube_and_office_conversion() {
    let srv = MockLearnServer::start();
    let mut s = service(&srv);
    s.command(LearnCommand::McpOpen { link: "dowze-note://mcp-consent?request_id=0190-r&client=Assistant%20de%20bureau&scope=notes.read+notes.write".into() }, 1);
    let m = s.record(None).mcp.unwrap();
    assert_eq!((m.client_name.as_str(), m.request_id.as_str(), m.write_requested), ("Assistant de bureau", "0190-r", true));
    s.command(LearnCommand::McpAnswer { approve: true, allow_write: false }, 2);
    until(&mut s, |s| s.record(None).mcp.unwrap().state == 2);
    assert!(matches!(&s.take_actions()[..], [LearnAction::OpenUrl { url }] if url.contains("code=")));
    let body = srv.with(|st| st.bodies.iter().find(|(p, _)| p.ends_with("/consent")).map(|(_, b)| b.clone()).unwrap());
    assert_eq!(body, json!({ "request_id": "0190-r", "approve": true, "allow_write": false }));
    s.command(LearnCommand::ConnectedApps, 3);
    until(&mut s, |s| !s.record(None).connected_apps.is_empty());
    let app = s.record(None).connected_apps[0].clone();
    s.command(LearnCommand::RevokeApp { app_id: app.app_id }, 4);
    assert!(s.record(None).connected_apps.is_empty());

    let LearnReply::Error(e) = s.command(LearnCommand::YoutubeImport { url: "https://exemple.fr/video".into(), language: None }, 5) else { panic!() };
    assert_eq!(e.title, "Ce lien YouTube n'est pas valide.");
    s.command(LearnCommand::YoutubeImport { url: "https://www.youtube.com/watch?v=abc".into(), language: Some("fr".into()) }, 5);
    until(&mut s, |s| s.record(None).youtube.state >= 2);
    assert_eq!(s.record(None).youtube.title, "Cours de biologie (YouTube)");
    assert!(s.take_actions().iter().any(|a| matches!(a, LearnAction::NoteCreated { .. })));

    s.command(LearnCommand::ConvertOffice { note_id: "n-o".into(), bytes: b"PK\x03\x04 docx".to_vec(), file_name: "Cours.docx".into() }, 6);
    until(&mut s, |s| s.record(None).conversion.state >= 2);
    let acts = s.take_actions();
    let Some(LearnAction::PdfReady { file_name, bytes, note_id }) = acts.first() else { panic!("{acts:?}") };
    assert_eq!((file_name.as_str(), note_id.as_str()), ("Cours.pdf", "n-o"));
    assert!(bytes.starts_with(b"%PDF"));
    let reqs = srv.requests();
    for r in ["POST /v1/assets/prepare", "POST /v1/conversions"] {
        assert!(reqs.contains(&r.to_string()), "{r}");
    }
    assert!(reqs.iter().any(|r| r.starts_with("PUT /v1/assets/")));
    srv.with(|st| st.conversion = false);
    s.command(LearnCommand::ConvertOffice { note_id: "n-o".into(), bytes: b"x".to_vec(), file_name: "b.docx".into() }, 7);
    until(&mut s, |s| s.record(None).conversion.state == 3);
    assert_eq!(s.record(None).conversion.error.unwrap().code, "converter_unavailable");
}

#[test]
fn study_material_reloads_and_cancel_job() {
    let srv = MockLearnServer::start();
    let mut s = service(&srv);
    start(&mut s, "n5", LearnKind::Summary);
    until(&mut s, |s| done(s, "n5", LearnKind::Summary));
    // Nouveau client (autre appareil) : le matériel déjà produit est relu.
    let mut s2 = service(&srv);
    s2.command(LearnCommand::LoadStudy { note_id: "n5".into() }, 1);
    until(&mut s2, |s| done(s, "n5", LearnKind::Summary));
    assert!(job(&s2, "n5", LearnKind::Summary).markdown.contains("Résumé"));
    start(&mut s2, "n5", LearnKind::KeyPoints);
    s2.command(LearnCommand::CancelJob { note_id: "n5".into(), kind: LearnKind::KeyPoints }, 2);
    assert_eq!(job(&s2, "n5", LearnKind::KeyPoints).state, JobState::Cancelled);
}

/// Contre le vrai serveur (`server/`, fournisseur de démonstration) : voir
/// `scripts/learn-it.sh`. Variables : `DOWZE_NOTE_LEARN_IT_URL`, `DOWZE_NOTE_LEARN_IT_TOKEN`.
#[test]
#[ignore = "demande le serveur Dowze Note et PostgreSQL (scripts/learn-it.sh)"]
fn real_server_learn_and_chat() {
    let url = std::env::var("DOWZE_NOTE_LEARN_IT_URL").expect("DOWZE_NOTE_LEARN_IT_URL");
    let token = std::env::var("DOWZE_NOTE_LEARN_IT_TOKEN").expect("DOWZE_NOTE_LEARN_IT_TOKEN");
    let note = std::env::var("DOWZE_NOTE_LEARN_IT_NOTE").unwrap_or_default();
    let mut s = LearnService::default().with_default_transport();
    s.configure(&url, &token);
    s.command(LearnCommand::Refresh, 1);
    until(&mut s, |s| s.record(None).quota.is_some() && !s.busy());
    let q = s.record(None).quota.unwrap();
    assert!(q.ai_chat && q.ai_summaries, "{q:?}");
    // Chat sur toute la bibliothèque (réponse du fournisseur de démonstration, en flux).
    s.command(LearnCommand::ChatOpen { note_id: None }, 2);
    s.command(LearnCommand::ChatSend { text: "Bonjour, que contiennent mes notes ?".into(), selection: None }, 2);
    until(&mut s, |s| matches!(s.record(None).chat.status, ChatStatus::Idle | ChatStatus::Failed) && !s.busy() && s.record(None).chat.messages.len() >= 2);
    let c = s.record(None).chat;
    assert!(c.error.is_none(), "{c:?}");
    assert!(c.messages[1].text.contains("démonstration"), "{:?}", c.messages[1]);
    s.command(LearnCommand::ChatThreads, 3);
    until(&mut s, |s| !s.record(None).threads.is_empty());
    if !note.is_empty() {
        // Synthèse d'une note du serveur (titre seul : contenu trop court, erreur affichable).
        start(&mut s, &note, LearnKind::Summary);
        until(&mut s, |s| done(s, &note, LearnKind::Summary));
        let j = job(&s, &note, LearnKind::Summary);
        assert!(j.state == JobState::Succeeded || j.error.as_ref().is_some_and(|e| e.code == "input_too_short"), "{j:?}");
        // Notes complétées sans transcription : erreur explicite.
        start(&mut s, &note, LearnKind::FinishNotes);
        until(&mut s, |s| done(s, &note, LearnKind::FinishNotes));
        assert_eq!(job(&s, &note, LearnKind::FinishNotes).error.map(|e| e.code), Some("transcript_missing".into()));
        // Cartes : écrites par le serveur, ajoutées à la note.
        start(&mut s, &note, LearnKind::Flashcards);
        until(&mut s, |s| done(s, &note, LearnKind::Flashcards));
        let j = job(&s, &note, LearnKind::Flashcards);
        assert!(j.state == JobState::Succeeded || j.error.as_ref().is_some_and(|e| e.code == "input_too_short"), "{j:?}");
    }
}
