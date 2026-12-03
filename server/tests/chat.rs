//! Chat (§13.3) avec le fournisseur factice : flux SSE, outils automatiques et soumis à
//! approbation (serveur et client), refus, pièces jointes, annulation du flux, quotas.

mod common;
mod p4;

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use common::*;
use dowze_note_server::ai::{MockProvider, MockReply};
use p4::*;
use reqwest::Method;
use serde_json::{json, Value};

async fn server(mock: Arc<MockProvider>) -> TestServer {
    start_with(Options { configure: Some(Box::new(move |_, p| p.ai = mock)), ..Default::default() }).await
}

fn kinds(ev: &[(String, Value)]) -> Vec<&str> {
    ev.iter().map(|(t, _)| t.as_str()).filter(|t| *t != "delta").collect()
}

fn done(ev: &[(String, Value)]) -> Value {
    ev.iter().rev().find(|(t, _)| t == "done").map(|e| e.1.clone()).unwrap_or(Value::Null)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn library_chat_with_approved_and_rejected_tools() {
    let mock = Arc::new(MockProvider::default());
    let srv = server(mock.clone()).await;
    let u = srv.user("chat@example.com").await;
    srv.set_plan(u.user_id, "study_max").await;
    let bio = note_with_text(&u, "Biologie cellulaire", 120).await;
    let t = u.post("/v1/chat/threads", json!({ "scope": "library" })).await;
    let thread = t["thread_id"].as_str().unwrap().to_string();

    // Le modèle cherche (outil automatique), puis demande à lire une note (approbation).
    mock.push([
        MockReply::ToolUse { text: "Je cherche.".into(), name: "search_notes".into(), input: json!({ "query": "Biologie" }) },
        MockReply::ToolUse { text: String::new(), name: "read_note".into(), input: json!({ "note_id": bio }) },
    ]);
    let ev = chat_turn(&u, &thread, json!({ "turn_index": 0, "role": "user", "text": "Que disent mes notes sur la cellule ?" })).await;
    assert_eq!(kinds(&ev), vec!["tool_result", "tool_call", "done"], "{ev:?}");
    let call = ev.iter().find(|(t, _)| t == "tool_call").unwrap().1.clone();
    assert_eq!((call["tool"].as_str(), call["executor"].as_str(), call["needs_approval"].as_bool()), (Some("read_note"), Some("server"), Some(true)));
    let d = done(&ev);
    assert_eq!(d["stop_reason"], "tool_call");
    // Le résultat de la recherche a été renvoyé au modèle (titres seulement).
    {
        let reqs = mock.requests.lock();
        let last = reqs.last().unwrap();
        let s = last.messages.last().unwrap().to_string();
        assert!(s.contains("tool_result") && s.contains("Biologie cellulaire"), "{s}");
        assert!(last.tools.iter().any(|t| t.name == "read_note"));
    }
    // Tour en conflit : mauvais indice.
    let (s, e) = u.status(Method::POST, &format!("/v1/chat/threads/{thread}/turns"), Some(json!({ "turn_index": 0, "role": "user", "text": "x" }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (409, Some("turn_conflict")));
    // Approbation : le serveur lit la note et reprend la génération dans le même flux.
    mock.push([MockReply::Text("La cellule contient des mitochondries.".into())]);
    let ev = chat_turn(&u, &thread, json!({ "turn_index": d["next_turn_index"], "role": "tool_result", "tool_call_id": call["tool_call_id"], "approved": true })).await;
    assert_eq!(done(&ev)["stop_reason"], "end_turn", "{ev:?}");
    let text: String = ev.iter().filter(|(t, _)| t == "delta").filter_map(|(_, d)| d["text"].as_str()).collect();
    assert_eq!(text, "La cellule contient des mitochondries.");
    {
        let reqs = mock.requests.lock();
        let s = reqs.last().unwrap().messages.last().unwrap().to_string();
        assert!(s.contains("mitochondries") && s.contains(&call["tool_call_id"].as_str().unwrap().to_string()), "contenu lu transmis au modèle");
    }

    // Refus d'une création de note : aucune note créée, le modèle est informé (is_error).
    let notes_before = u.get("/v1/library").await["notes"].as_array().unwrap().len();
    mock.push([MockReply::ToolUse { text: String::new(), name: "create_note".into(), input: json!({ "title": "Fiche", "content": "contenu" }) }]);
    let next = done(&ev)["next_turn_index"].clone();
    let ev = chat_turn(&u, &thread, json!({ "turn_index": next, "role": "user", "text": "Crée une fiche." })).await;
    let call = ev.iter().find(|(t, _)| t == "tool_call").unwrap().1.clone();
    mock.push([MockReply::Text("D'accord, je ne crée rien.".into())]);
    let ev = chat_turn(&u, &thread, json!({ "turn_index": done(&ev)["next_turn_index"], "role": "tool_result", "tool_call_id": call["tool_call_id"], "approved": false })).await;
    assert_eq!(done(&ev)["stop_reason"], "end_turn");
    assert_eq!(u.get("/v1/library").await["notes"].as_array().unwrap().len(), notes_before);
    assert!(mock.requests.lock().last().unwrap().messages.last().unwrap().to_string().contains("\"is_error\":true"));

    // Création approuvée : la note existe avec son contenu.
    mock.push([MockReply::ToolUse { text: String::new(), name: "create_note".into(), input: json!({ "title": "Fiche ATP", "content": "L'ATP stocke l'énergie." }) }]);
    let ev = chat_turn(&u, &thread, json!({ "turn_index": done(&ev)["next_turn_index"], "role": "user", "text": "Crée la fiche ATP." })).await;
    let call = ev.iter().find(|(t, _)| t == "tool_call").unwrap().1.clone();
    mock.push([MockReply::Text("Fiche créée.".into())]);
    let ev = chat_turn(&u, &thread, json!({ "turn_index": done(&ev)["next_turn_index"], "role": "tool_result", "tool_call_id": call["tool_call_id"], "approved": true })).await;
    assert!(ev.iter().any(|(t, _)| t == "done"));
    let lib = u.get("/v1/library").await;
    let created = lib["notes"].as_array().unwrap().iter().find(|n| n["title"] == "Fiche ATP").expect("note créée").clone();
    let r = u.req(Method::GET, &format!("/v1/notes/{}/snapshot", created["note_id"].as_str().unwrap())).send().await.unwrap();
    let snap = nb_model::note::Snapshot::decode(&r.bytes().await.unwrap()).unwrap();
    assert!(snap.state.live_entities().any(|e| snap.state.text(e.id).is_some_and(|t| t.plain_text() == "L'ATP stocke l'énergie.")));

    // Outil exécuté par le client : le résultat textuel est obligatoire.
    mock.push([MockReply::ToolUse { text: String::new(), name: "open_note".into(), input: json!({ "note_id": bio }) }]);
    let ev = chat_turn(&u, &thread, json!({ "turn_index": done(&ev)["next_turn_index"], "role": "user", "text": "Ouvre la note." })).await;
    let call = ev.iter().find(|(t, _)| t == "tool_call").unwrap().1.clone();
    assert_eq!(call["executor"], "client");
    let next = done(&ev)["next_turn_index"].clone();
    let (s, _) = u.status(Method::POST, &format!("/v1/chat/threads/{thread}/turns"), Some(json!({ "turn_index": next, "role": "tool_result", "tool_call_id": call["tool_call_id"], "approved": true }))).await;
    assert_eq!(s, 400);
    mock.push([MockReply::Text("C'est ouvert.".into())]);
    let ev = chat_turn(&u, &thread, json!({ "turn_index": next, "role": "tool_result", "tool_call_id": call["tool_call_id"], "approved": true, "text": "Note ouverte à l'écran." })).await;
    assert_eq!(done(&ev)["stop_reason"], "end_turn");

    // Historique complet relu.
    let th = u.get(&format!("/v1/chat/threads/{thread}")).await;
    assert!(th["turns"].as_array().unwrap().iter().any(|t| t["role"] == "tool_result" && t["content"]["executor"] == "client"));
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn note_chat_attachments_cancellation_and_quota() {
    let mock = Arc::new(MockProvider::default());
    let srv = server(mock.clone()).await;
    let u = srv.user("chat2@example.com").await;
    srv.set_plan(u.user_id, "study_max").await;
    let note = note_with_text(&u, "Physique", 60).await;
    let t = u.post("/v1/chat/threads", json!({ "scope": "note", "note_id": note })).await;
    let thread = t["thread_id"].as_str().unwrap().to_string();

    // Pièces jointes : image envoyée au modèle ; 5 pièces refusées.
    let png = b"\x89PNG\r\n\x1a\n-image-de-test".to_vec();
    let r = u.req(Method::POST, &format!("/v1/chat/threads/{thread}/attachments")).body(png).send().await.unwrap();
    let sha = r.json::<Value>().await.unwrap()["sha512"].as_str().unwrap().to_string();
    let (s, _) = u.status(Method::POST, &format!("/v1/chat/threads/{thread}/turns"), Some(json!({ "turn_index": 0, "role": "user", "text": "?", "attachments": vec![sha.clone(); 5] }))).await;
    assert_eq!(s, 400);
    let ev = chat_turn(&u, &thread, json!({ "turn_index": 0, "role": "user", "text": "Explique cette image.", "attachments": [sha] })).await;
    assert_eq!(kinds(&ev), vec!["citation", "done"]);
    {
        let reqs = mock.requests.lock();
        let r = reqs.last().unwrap();
        let first = &r.messages[0]["content"];
        assert_eq!(first[0]["type"], "image");
        assert_eq!(first[0]["source"]["media_type"], "image/png");
        assert!(r.system.contains("photosynthèse"), "la note est le contexte");
        assert!(r.tools.iter().all(|t| t.name != "search_notes"), "pas d'outils de bibliothèque dans un fil de note");
    }

    // Annulation par fermeture du flux : la génération est abandonnée, le partiel conservé.
    let aborted = mock.aborted.load(Ordering::SeqCst);
    mock.push([MockReply::Slow { chunks: (0..50).map(|i| format!("mot{i} ")).collect(), delay_ms: 100 }]);
    let mut resp = u.req(Method::POST, &format!("/v1/chat/threads/{thread}/turns")).json(&json!({ "turn_index": 2, "role": "user", "text": "Long" })).send().await.unwrap();
    assert_eq!(resp.status(), 200);
    let first = resp.chunk().await.unwrap().unwrap();
    assert!(String::from_utf8_lossy(&first).contains("delta"));
    drop(resp);
    let t0 = std::time::Instant::now();
    while mock.aborted.load(Ordering::SeqCst) == aborted {
        assert!(t0.elapsed() < Duration::from_secs(5), "génération non interrompue après fermeture du flux");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(Duration::from_millis(200)).await;
    let th = u.get(&format!("/v1/chat/threads/{thread}")).await;
    let last = th["turns"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((last["role"].as_str(), last["content"]["cancelled"].as_bool()), (Some("assistant"), Some(true)));
    assert!(last["content"]["blocks"][0]["text"].as_str().unwrap().starts_with("mot0"));
    assert_eq!(th["active"], false);

    // Annulation explicite : événement `error {code: cancelled}` dans le flux.
    mock.push([MockReply::Slow { chunks: (0..50).map(|i| format!("x{i} ")).collect(), delay_ms: 100 }]);
    let u2 = u.clone();
    let th2 = thread.clone();
    let reader = tokio::spawn(async move {
        let r = u2.req(Method::POST, &format!("/v1/chat/threads/{th2}/turns")).json(&json!({ "turn_index": 4, "role": "user", "text": "Encore" })).send().await.unwrap();
        r.text().await.unwrap()
    });
    tokio::time::sleep(Duration::from_millis(400)).await;
    let (s, _) = u.status(Method::POST, &format!("/v1/chat/threads/{thread}/cancel"), None).await;
    assert_eq!(s, 204);
    let body = tokio::time::timeout(Duration::from_secs(5), reader).await.unwrap().unwrap();
    let ev = sse_events(&body);
    assert!(ev.iter().any(|(t, d)| t == "error" && d["code"] == "cancelled"), "{body}");

    // Quota : plan de test avec 1 action IA par mois.
    sqlx::query(
        "insert into plans (plan, display_name, capabilities, limits, counters) select 'chat_test', 'Test', capabilities,
         limits, '[{\"key\":\"ai_actions\",\"window\":\"monthly\",\"limit\":1}]' from plans where plan = 'study_max'",
    )
    .execute(&srv.st.db)
    .await
    .unwrap();
    srv.st.plans.reload(&srv.st.db).await.unwrap();
    let v = srv.user("chat3@example.com").await;
    srv.set_plan(v.user_id, "chat_test").await;
    let t = v.post("/v1/chat/threads", json!({ "scope": "library" })).await;
    let th = t["thread_id"].as_str().unwrap().to_string();
    let ev = chat_turn(&v, &th, json!({ "turn_index": 0, "role": "user", "text": "Bonjour" })).await;
    assert!(ev.iter().any(|(t, _)| t == "done"));
    let (s, e) = v.status(Method::POST, &format!("/v1/chat/threads/{th}/turns"), Some(json!({ "turn_index": 2, "role": "user", "text": "Encore" }))).await;
    assert_eq!((s, e["error"]["code"].as_str(), e["error"]["details"]["counter"].as_str()), (403, Some("quota_exceeded"), Some("ai_actions")));
    srv.stop().await;
}
