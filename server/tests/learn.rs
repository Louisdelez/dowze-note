//! Learn (§13.1, §13.2) avec le fournisseur factice : résumé, quiz, cartes écrites dans les
//! paquets d'étude de la note, « Finish my notes », limites de contenu, quotas, annulation.

mod common;
mod p4;

use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use common::*;
use dowze_note_server::ai::{MockProvider, MockReply, Tier};
use nb_model::note::Snapshot;
use nb_model::study::CardOrigin;
use p4::*;
use reqwest::Method;
use serde_json::json;

async fn server(mock: Arc<MockProvider>) -> TestServer {
    start_with(Options { configure: Some(Box::new(move |_, p| p.ai = mock)), ..Default::default() }).await
}

async fn snapshot(u: &TestUser, note: uuid::Uuid) -> Snapshot {
    let r = u.req(Method::GET, &format!("/v1/notes/{note}/snapshot")).send().await.unwrap();
    Snapshot::decode(&r.bytes().await.unwrap()).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn summary_quiz_flashcards_finish_notes() {
    let mock = Arc::new(MockProvider::default());
    let srv = server(mock.clone()).await;
    let u = srv.user("learn@example.com").await;
    srv.set_plan(u.user_id, "study").await;
    let note = note_with_text(&u, "Biologie", 400).await;

    // Résumé : sortie structurée, modèle principal.
    let s = ai_job(&u, "summary", note, json!({ "length": "short" })).await;
    assert_eq!(s["state"], "succeeded", "{s}");
    assert!(s["result"]["summary_markdown"].as_str().unwrap().contains("photosynthèse"));
    assert!(!s["result"]["key_points"].as_array().unwrap().is_empty());
    {
        let reqs = mock.requests.lock();
        let r = reqs.last().unwrap();
        assert_eq!((r.task.as_str(), r.tier), ("summary", Tier::Main));
        let schema = r.json_schema.as_ref().unwrap();
        assert_eq!(schema["additionalProperties"], false);
        assert!(r.system.contains("100 mots"));
    }
    // Points clés : modèle léger, texte libre.
    let k = ai_job(&u, "key_points", note, json!({})).await;
    assert_eq!(k["state"], "succeeded");
    assert_eq!(mock.requests.lock().last().unwrap().tier, Tier::Cheap);

    // Quiz : 5 questions validées avec identifiants.
    let q = ai_job(&u, "quiz", note, json!({ "count": 5, "difficulty": "hard" })).await;
    let qs = q["result"]["questions"].as_array().unwrap();
    assert_eq!(qs.len(), 5);
    assert!(qs.iter().all(|x| x["question_id"].is_string() && x["answer_index"].as_i64().unwrap() < x["choices"].as_array().unwrap().len() as i64));
    // Session d'étude sur le quiz.
    let sess = u.post("/v1/study/sessions", json!({ "note_id": note, "mode": "practice_choice" })).await;
    let sid = sess["session_id"].as_str().unwrap();
    let p = u
        .req(Method::PATCH, &format!("/v1/study/sessions/{sid}"))
        .json(&json!({ "answers": [{ "question_id": qs[0]["question_id"], "answer": 0, "outcome": "correct" }] }))
        .send()
        .await
        .unwrap();
    assert_eq!(p.json::<serde_json::Value>().await.unwrap()["correct"], 1);

    // Cartes : écrites dans un paquet d'étude de la note (ops du serveur, provenance Generated).
    let f = ai_job(&u, "flashcards", note, json!({ "count": 4, "deck_name": "Révisions" })).await;
    assert_eq!(f["state"], "succeeded", "{f}");
    assert!(f["result"]["deck_id"].as_str().unwrap().starts_with("65535:"));
    let snap = snapshot(&u, note).await;
    let decks = snap.state.decks();
    assert_eq!(decks.len(), 1);
    assert_eq!(decks[0].state.name.value, "Révisions");
    let cards = snap.state.cards(decks[0].id);
    assert_eq!(cards.len(), 4);
    assert!(cards.iter().all(|c| c.state.origin.value == CardOrigin::Generated && !c.state.front.value.text.is_empty()));
    let study = u.get(&format!("/v1/study/notes/{note}")).await;
    assert!(study["flashcards"]["result"]["cards"].is_array());

    // Import de cartes : paquet « importé » dans la note.
    let imp = u.post("/v1/study/imports", json!({ "note_id": note, "deck_name": "Anki", "cards": [{ "term": "ATP", "definition": "molécule d'énergie" }] })).await;
    assert!(imp["deck_id"].is_string());
    let snap = snapshot(&u, note).await;
    let anki = snap.state.decks().into_iter().find(|d| d.state.name.value == "Anki").unwrap();
    assert_eq!(snap.state.cards(anki.id)[0].state.origin.value, CardOrigin::Imported);

    // Finish my notes : transcription exigée, puis note complétée ajoutée à la note.
    let fin = ai_job(&u, "finish_notes", note, json!({ "add_to_note": true })).await;
    assert_eq!((fin["state"].as_str(), fin["error"]["code"].as_str()), (Some("failed"), Some("transcript_missing")));
    let r = u.req(Method::PUT, &format!("/v1/notes/{note}/index/transcript")).header("dowze-note-up-to-seq", "1").body(long_text(80)).send().await.unwrap();
    assert_eq!(r.status(), 204);
    let pages_before = snapshot(&u, note).await.state.page_count();
    let fin = ai_job(&u, "finish_notes", note, json!({ "add_to_note": true })).await;
    assert_eq!(fin["state"], "succeeded", "{fin}");
    assert!(fin["result"]["markdown"].as_str().unwrap().contains("**"));
    assert_eq!(fin["result"]["added_to_note"], true);
    assert_eq!(snapshot(&u, note).await.state.page_count(), pages_before + 1);

    // Limites de contenu : quiz sur une note trop courte.
    let short = note_with_text(&u, "Court", 50).await;
    let q = ai_job(&u, "quiz", short, json!({})).await;
    assert_eq!((q["state"].as_str(), q["error"]["code"].as_str()), (Some("failed"), Some("input_too_short")));
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn quotas_and_job_cancellation_during_stream() {
    let mock = Arc::new(MockProvider::default());
    let srv = server(mock.clone()).await;
    let u = srv.user("quota@example.com").await;
    let note = note_with_text(&u, "Bio", 400).await;
    // Plan gratuit : 3 résumés à vie, puis refus avant toute génération.
    for _ in 0..3 {
        u.post("/v1/ai/jobs", json!({ "kind": "summary", "sources": [{ "type": "note", "ref": note }] })).await;
    }
    let (s, e) = u.status(Method::POST, "/v1/ai/jobs", Some(json!({ "kind": "summary", "sources": [{ "type": "note", "ref": note }] }))).await;
    assert_eq!((s, e["error"]["code"].as_str(), e["error"]["details"]["counter"].as_str()), (403, Some("quota_exceeded"), Some("ai_summaries")));
    // Capacité : YouTube absent du plan gratuit.
    let (s, e) = u.status(Method::POST, "/v1/youtube/imports", Some(json!({ "url": "https://youtu.be/dQw4w9WgXcQ" }))).await;
    assert_eq!((s, e["error"]["details"]["capability"].as_str()), (403, Some("youtube_import")));

    // Annulation d'une tâche en cours de génération : la requête au modèle est abandonnée.
    srv.set_plan(u.user_id, "study").await;
    mock.push([MockReply::Slow { chunks: (0..40).map(|i| format!("morceau {i} ")).collect(), delay_ms: 100 }]);
    let j = u.post("/v1/ai/jobs", json!({ "kind": "key_points", "sources": [{ "type": "note", "ref": note }] })).await;
    let id = j["job_id"].as_str().unwrap().to_string();
    // Attendre le premier morceau diffusé.
    for _ in 0..100 {
        let r = u.req(Method::GET, &format!("/v1/ai/jobs/{id}")).send().await.unwrap().json::<serde_json::Value>().await.unwrap();
        if r["state"] == "running" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(Duration::from_millis(700)).await;
    let aborted_before = mock.aborted.load(Ordering::SeqCst);
    let (s, _) = u.status(Method::DELETE, &format!("/v1/ai/jobs/{id}"), None).await;
    assert_eq!(s, 204);
    let t0 = std::time::Instant::now();
    while mock.aborted.load(Ordering::SeqCst) == aborted_before {
        assert!(t0.elapsed() < Duration::from_secs(3), "génération non interrompue");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let j = u.get(&format!("/v1/ai/jobs/{id}")).await;
    assert_eq!(j["state"], "cancelled");
    let r = u.req(Method::GET, &format!("/v1/ai/jobs/{id}/events")).send().await.unwrap();
    let ev = sse_events(&r.text().await.unwrap());
    assert!(ev.iter().any(|(t, d)| t == "delta" && d["text"].as_str().unwrap().contains("morceau 0")));
    assert!(ev.iter().any(|(t, d)| t == "state" && d["state"] == "cancelled"));
    srv.stop().await;
}
