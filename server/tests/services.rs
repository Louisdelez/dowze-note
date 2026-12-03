//! Bibliothèque (mutations LWW, deltas, idempotence), droits et compteurs, IA (tâche + SSE),
//! transcription, facturation (webhook signé), calendrier, miniatures, recherche, idempotence
//! des `POST`, limitation de débit.

mod common;

use std::time::Duration;

use common::*;
use reqwest::Method;
use serde_json::{json, Value};
use uuid::Uuid;

fn mutation(ty: &str, issued: i64, args: Value) -> Value {
    json!({ "mutation_id": Uuid::now_v7(), "issued_at_ms": issued, "type": ty, "args": args })
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn library_mutations_lww_deltas_and_ws() {
    let srv = start().await;
    let u = srv.user("lib@example.com").await;
    let ws = u.private_workspace().await;
    let lib0 = u.get("/v1/library").await;
    let seq0 = lib0["seq"].as_i64().unwrap();
    let mut wsc = u.ws().await;
    wsc.send(nb_proto::Message::LibraryWatch { after_seq: seq0 as u64 }).await;

    let f1 = Uuid::now_v7();
    let f2 = Uuid::now_v7();
    let note = Uuid::now_v7();
    let m_create = mutation("folder.create", 10, json!({ "folder_id": f1, "workspace_id": ws, "title": "Cours" }));
    let r = u
        .post("/v1/library/mutations", json!({ "mutations": [
            m_create.clone(),
            mutation("folder.create", 11, json!({ "folder_id": f2, "workspace_id": ws, "parent_id": f1, "title": "Maths" })),
            mutation("note.create", 12, json!({ "note_id": note, "workspace_id": ws, "folder_id": f2, "title": "Algèbre" })),
            // Cycle refusé, sans interrompre les suivantes.
            mutation("folder.move", 13, json!({ "folder_id": f1, "parent_id": f2 })),
            mutation("note.rename", 20, json!({ "note_id": note, "title": "Algèbre linéaire" })),
            // Renommage plus ancien : perd l'arbitrage LWW.
            mutation("note.rename", 15, json!({ "note_id": note, "title": "Ancien titre" })),
            mutation("note.favorite", 21, json!({ "note_id": note, "favorite": true })),
        ] }))
        .await;
    let st: Vec<&str> = r["results"].as_array().unwrap().iter().map(|x| x["status"].as_str().unwrap()).collect();
    assert_eq!(st, vec!["applied", "applied", "applied", "rejected", "applied", "applied", "applied"]);
    // Rejeu idempotent.
    let r2 = u.post("/v1/library/mutations", json!({ "mutations": [m_create] })).await;
    assert_eq!(r2["results"][0]["status"], "already_applied");

    let d = u.get(&format!("/v1/library/changes?after_seq={seq0}")).await;
    let n = d["upserts"]["notes"].as_array().unwrap().iter().find(|n| n["note_id"] == note.to_string()).unwrap().clone();
    assert_eq!(n["title"], "Algèbre linéaire");
    assert_eq!(n["favorite"], true);
    assert_eq!(n["folder_id"], f2.to_string());
    assert_eq!(d["upserts"]["folders"].as_array().unwrap().len(), 2);
    // Delta poussé par WebSocket.
    let e = wsc.wait_for(|m| matches!(m, nb_proto::Message::LibraryDelta { upserts, .. } if upserts.iter().any(|i| matches!(i, nb_proto::LibraryItem::Note { title, .. } if title == "Algèbre linéaire")))).await;
    assert!(matches!(e.body, nb_proto::Message::LibraryDelta { .. }));
    // Mutation par WebSocket.
    wsc.send(nb_proto::Message::LibraryMutate {
        mutations: vec![nb_proto::LibraryMutation { mutation_id: nb(Uuid::now_v7()), issued_at_ms: 30, kind: nb_proto::MutationKind::NoteTrash { note_id: nb(note) } }],
    })
    .await;
    let r = wsc.wait_for(|m| matches!(m, nb_proto::Message::LibraryMutateResult { .. })).await;
    assert!(matches!(&r.body, nb_proto::Message::LibraryMutateResult { results, .. } if results[0].status == nb_proto::MutationStatus::Applied));
    // Suppression de dossier : contenu à la corbeille.
    let r = u.post("/v1/library/mutations", json!({ "mutations": [mutation("note.restore", 31, json!({ "note_id": note })), mutation("folder.delete", 32, json!({ "folder_id": f1 }))] })).await;
    assert_eq!(r["results"][1]["status"], "applied");
    let lib = u.get("/v1/library").await;
    assert!(lib["notes"].as_array().unwrap().iter().any(|n| n["note_id"] == note.to_string() && !n["trashed_at_ms"].is_null()));
    // Séquence trop ancienne (journal purgé) : 410 resync_required.
    sqlx::query("delete from library_log where user_id = $1 and seq <= $2").bind(u.user_id).bind(seq0 + 2).execute(&srv.st.db).await.unwrap();
    let (s, e) = u.status(Method::GET, &format!("/v1/library/changes?after_seq={seq0}"), None).await;
    assert_eq!((s, e["error"]["code"].as_str()), (410, Some("resync_required")));
    wsc.close().await;
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ai_jobs_quotas_sse_transcription_search() {
    let srv = start().await;
    let u = srv.user("ai@example.com").await;
    let note = u.create_note("Biologie").await;
    // Index de recherche fourni par le client.
    let r = u
        .req(Method::PUT, &format!("/v1/notes/{note}/index/text"))
        .header("dowze-note-up-to-seq", "3")
        .body("La photosynthèse transforme la lumière en énergie chimique dans les chloroplastes des cellules végétales. ".repeat(20))
        .send()
        .await
        .unwrap();
    assert_eq!(r.status(), 204);
    let r = u.req(Method::PUT, &format!("/v1/notes/{note}/index/text")).header("dowze-note-up-to-seq", "2").body("vieux").send().await.unwrap();
    assert_eq!(r.status(), 409, "index plus ancien refusé (stale)");
    let s = u.get("/v1/search?q=chloroplastes").await;
    assert_eq!(s["items"][0]["note_id"], note.to_string());
    assert!(s["items"][0]["snippets"][0]["text"].as_str().unwrap().contains("chloroplastes"));

    // Résumé : plan gratuit, 3 résumés à vie.
    let mut last = None;
    for _ in 0..3 {
        let j = u.post("/v1/ai/jobs", json!({ "kind": "summary", "sources": [{ "type": "note", "ref": note }] })).await;
        last = Some(j["job_id"].as_str().unwrap().to_string());
    }
    let (s, e) = u.status(Method::POST, "/v1/ai/jobs", Some(json!({ "kind": "summary", "sources": [{ "type": "note", "ref": note }] }))).await;
    assert_eq!((s, e["error"]["code"].as_str(), e["error"]["details"]["counter"].as_str()), (403, Some("quota_exceeded"), Some("ai_summaries")));
    let ent = u.get("/v1/me/entitlements").await;
    let c = ent["counters"].as_array().unwrap().iter().find(|c| c["key"] == "ai_summaries").unwrap().clone();
    assert_eq!((c["used"].as_i64(), c["limit"].as_i64(), c["window"].as_str()), (Some(3), Some(3), Some("lifetime")));
    // Les deux premières tâches sont remplacées par la plus récente (`superseded`) ; la dernière
    // aboutit, suivie par SSE.
    let job = last.unwrap();
    let r = u.req(Method::GET, &format!("/v1/ai/jobs/{job}/events")).send().await.unwrap();
    assert_eq!(r.headers()["content-type"], "text/event-stream");
    let body = tokio::time::timeout(Duration::from_secs(20), r.text()).await.unwrap().unwrap();
    assert!(body.contains("event: delta") && body.contains("event: result") && body.contains("succeeded"), "{body}");
    let j = u.get(&format!("/v1/ai/jobs/{job}")).await;
    assert!(j["result"]["summary_markdown"].as_str().unwrap().contains("photosynthèse"));
    // Reprise avec Last-Event-ID : seulement les événements suivants.
    let r = u.req(Method::GET, &format!("/v1/ai/jobs/{job}/events")).header("last-event-id", "2").send().await.unwrap();
    let body2 = r.text().await.unwrap();
    assert!(!body2.contains("id: 1\n") && !body2.contains("id: 2\n"));
    // Quiz (JSON structuré) et IA désactivée par l'utilisateur.
    let q = u.post("/v1/ai/jobs", json!({ "kind": "quiz", "sources": [{ "type": "note", "ref": note }] })).await;
    let qid = q["job_id"].as_str().unwrap().to_string();
    let mut quiz = Value::Null;
    for _ in 0..100 {
        quiz = u.get(&format!("/v1/ai/jobs/{qid}")).await;
        if quiz["state"] == "succeeded" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(!quiz["result"]["questions"].as_array().unwrap().is_empty());
    let r = u.req(Method::PATCH, "/v1/me").json(&json!({ "ai_enabled": false })).send().await.unwrap();
    assert_eq!(r.status(), 200);
    let (s, e) = u.status(Method::POST, "/v1/ai/jobs", Some(json!({ "kind": "quiz", "sources": [{ "type": "note", "ref": note }] }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (403, Some("ai_disabled")));
    // Chat : capacité absente du plan gratuit.
    u.req(Method::PATCH, "/v1/me").json(&json!({ "ai_enabled": true })).send().await.unwrap();
    let (s, e) = u.status(Method::POST, "/v1/chat/threads", Some(json!({ "scope": "library" }))).await;
    assert_eq!((s, e["error"]["details"]["capability"].as_str()), (403, Some("ai_chat")));
    srv.set_plan(u.user_id, "study_max").await;
    let t = u.post("/v1/chat/threads", json!({ "scope": "note", "note_id": note })).await;
    let tid = t["thread_id"].as_str().unwrap();
    let r = u.req(Method::POST, &format!("/v1/chat/threads/{tid}/turns")).json(&json!({ "turn_index": 0, "role": "user", "text": "De quoi parle la note ?" })).send().await.unwrap();
    let body = r.text().await.unwrap();
    assert!(body.contains("event: done"), "{body}");
    let (s, e) = u.status(Method::POST, &format!("/v1/chat/threads/{tid}/turns"), Some(json!({ "turn_index": 0, "role": "user", "text": "encore" }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (409, Some("turn_conflict")));

    // Transcription d'un enregistrement (fournisseur de démonstration).
    let audio = vec![7u8; 80_000];
    let h = hex::encode(<sha2::Sha512 as sha2::Digest>::digest(&audio));
    let p = u.post("/v1/assets/prepare", json!({ "sha512": h, "size_bytes": audio.len(), "mime": "audio/ogg", "note_id": note })).await;
    srv.http.put(p["upload"]["url"].as_str().unwrap()).body(audio).send().await.unwrap();
    let t = u.post("/v1/transcriptions", json!({ "recording_sha512": h, "note_id": note })).await;
    let tj = t["job_id"].as_str().unwrap();
    let mut tr = Value::Null;
    for _ in 0..100 {
        tr = u.get(&format!("/v1/transcriptions/{tj}")).await;
        if tr["state"] == "succeeded" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(tr["state"], "succeeded", "{tr}");
    assert!(!tr["segments"].as_array().unwrap().is_empty());
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn billing_calendar_thumbnails_idempotency_rate_limit() {
    let srv = start_with(Options { configure: Some(Box::new(|cfg, _| cfg.rate_limit_per_minute = 400)), ..Default::default() }).await;
    let u = srv.user("pay@example.com").await;
    // Paiement web (prestataire factice, webhooks au format Stripe signés).
    let c = u.post("/v1/billing/checkout", json!({ "plan": "study", "period": "yearly" })).await;
    assert!(c["checkout_url"].as_str().unwrap().contains("plan=study"));
    let ev = json!({ "id": "evt_1", "type": "checkout.session.completed", "data": { "object": {
        "client_reference_id": u.user_id, "subscription": "sub_1", "metadata": { "plan": "study", "period": "yearly" } } } });
    let body = serde_json::to_vec(&ev).unwrap();
    let now_s = srv.st.clock.now_ms() / 1000;
    let bad = srv.http.post(srv.url("/v1/billing/webhooks/fake")).header("stripe-signature", "t=1,v1=00").body(body.clone()).send().await.unwrap();
    assert_eq!(bad.status(), 400);
    let sig = dowze_note_server::billing::stripe_signature("whsec_test", &body, now_s);
    let ok = srv.http.post(srv.url("/v1/billing/webhooks/fake")).header("stripe-signature", sig).body(body).send().await.unwrap();
    assert_eq!(ok.status(), 200);
    let e = u.get("/v1/me/entitlements").await;
    assert_eq!((e["plan"].as_str(), e["capabilities"]["unlimited_notes"].as_bool(), e["limits"]["history_days"].as_i64()), (Some("study"), Some(true), Some(30)));
    // Résiliation reçue par webhook : retour au gratuit.
    let ev = json!({ "id": "evt_2", "type": "customer.subscription.deleted", "data": { "object": { "id": "sub_1", "status": "canceled", "metadata": {} } } });
    let body = serde_json::to_vec(&ev).unwrap();
    let sig = dowze_note_server::billing::stripe_signature("whsec_test", &body, now_s);
    srv.http.post(srv.url("/v1/billing/webhooks/fake")).header("stripe-signature", sig).body(body).send().await.unwrap();
    assert_eq!(u.get("/v1/me/entitlements").await["plan"], "free");
    // Reçu de magasin et essai unique.
    let r = u.post("/v1/billing/receipts/fake", json!({ "receipt": "fake:study_max:monthly:30" })).await;
    assert_eq!(r["plan"], "study_max");
    let (s, _) = u.status(Method::POST, "/v1/billing/trial", Some(json!({}))).await;
    assert_eq!(s, 409);
    // Parrainage.
    let ref1 = u.get("/v1/billing/referral").await;
    let v = srv.user("filleul@example.com").await;
    let r = v.post("/v1/billing/codes/redeem", json!({ "code": ref1["code"] })).await;
    assert_eq!(r["kind"], "referral");
    assert_eq!(v.get("/v1/me/entitlements").await["plan"], "study");

    // Calendrier (fournisseur factice) + événements créés dans Dowze Note.
    u.post("/v1/calendar/connections/fake/start", json!({})).await;
    let day = 86_400_000i64;
    let from = (srv.st.clock.now_ms() / day) * day;
    u.post("/v1/calendar/manual-events", json!({ "title": "Révisions", "start_ms": from + 18 * 3_600_000, "end_ms": from + 19 * 3_600_000, "recurrence": "daily" })).await;
    let ev = u.get(&format!("/v1/calendar/events?from_ms={from}&to_ms={}", from + 3 * day)).await;
    let titles: Vec<&str> = ev["items"].as_array().unwrap().iter().map(|e| e["title"].as_str().unwrap()).collect();
    assert_eq!(titles.iter().filter(|t| **t == "Révisions").count(), 3);
    assert_eq!(titles.iter().filter(|t| **t == "Cours de démonstration").count(), 3);

    // Miniature : PNG, rang serveur, `stale` si plus ancienne.
    let note = u.create_note("Vignette").await;
    let png = b"\x89PNG\r\n\x1a\nfake".to_vec();
    let r = u.req(Method::PUT, &format!("/v1/notes/{note}/thumbnail")).header("dowze-note-up-to-seq", "5").body(png.clone()).send().await.unwrap();
    assert_eq!(r.status(), 204);
    let r = u.req(Method::PUT, &format!("/v1/notes/{note}/thumbnail")).header("dowze-note-up-to-seq", "4").body(png.clone()).send().await.unwrap();
    assert_eq!(r.status(), 409);
    let r = u.req(Method::GET, &format!("/v1/notes/{note}/thumbnail")).send().await.unwrap();
    assert_eq!(r.headers()["dowze-note-up-to-seq"], "5");

    // Idempotency-Key : la même création n'est faite qu'une fois.
    let key = Uuid::new_v4().to_string();
    let w1: Value = u.req(Method::POST, "/v1/devices").header("idempotency-key", &key).json(&json!({ "name": "x", "platform": "p", "app_version": "1" })).send().await.unwrap().json().await.unwrap();
    let r = u.req(Method::POST, "/v1/devices").header("idempotency-key", &key).json(&json!({ "name": "x", "platform": "p", "app_version": "1" })).send().await.unwrap();
    assert_eq!(r.headers()["idempotent-replayed"], "true");
    let w2: Value = r.json().await.unwrap();
    assert_eq!(w1["device_id"], w2["device_id"]);

    // Limitation de débit : 400 / min par groupe de routes.
    let mut limited = None;
    for i in 0..500 {
        let r = u.req(Method::GET, "/v1/devices").send().await.unwrap();
        if r.status() == 429 {
            assert!(r.headers().contains_key("retry-after"));
            limited = Some(i);
            break;
        }
        assert!(r.headers().contains_key("ratelimit-remaining"));
    }
    assert!(limited.is_some_and(|i| i > 300), "{limited:?}");
    srv.stop().await;
}
