//! Aides communes aux tests de la phase 4 (IA, MCP, YouTube, conversions).
#![allow(dead_code)]

use std::time::Duration;

use reqwest::Method;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::common::{TestServer, TestUser};

/// Texte d'environ `n` mots sur la biologie cellulaire.
pub fn long_text(n: usize) -> String {
    let base = "La cellule eucaryote contient un noyau des mitochondries et un réticulum endoplasmique. \
                La photosynthèse transforme la lumière en énergie chimique dans les chloroplastes. \
                La respiration cellulaire libère l'énergie du glucose sous forme d'ATP. ";
    let words: Vec<&str> = base.split_whitespace().collect();
    (0..n).map(|i| words[i % words.len()]).collect::<Vec<_>>().join(" ")
}

/// Note avec un index de texte.
pub async fn note_with_text(u: &TestUser, title: &str, words: usize) -> Uuid {
    let note = u.create_note(title).await;
    let r = u.req(Method::PUT, &format!("/v1/notes/{note}/index/text")).header("dowze-note-up-to-seq", "1").body(long_text(words)).send().await.unwrap();
    assert_eq!(r.status(), 204);
    note
}

/// Attend la fin d'une tâche (`GET path`), état final renvoyé.
pub async fn wait_job(u: &TestUser, path: &str) -> Value {
    for _ in 0..200 {
        let v = u.get(path).await;
        if matches!(v["state"].as_str(), Some("succeeded" | "failed" | "cancelled")) {
            return v;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("tâche {path} non terminée");
}

/// Crée une tâche IA et attend son résultat.
pub async fn ai_job(u: &TestUser, kind: &str, note: Uuid, options: Value) -> Value {
    let j = u.post("/v1/ai/jobs", json!({ "kind": kind, "sources": [{ "type": "note", "ref": note }], "options": options })).await;
    wait_job(u, &format!("/v1/ai/jobs/{}", j["job_id"].as_str().unwrap())).await
}

/// Téléverse un asset dans une note ; renvoie son SHA-512.
pub async fn upload(srv: &TestServer, u: &TestUser, note: Uuid, data: &[u8], mime: &str) -> String {
    let h = hex::encode(<sha2::Sha512 as sha2::Digest>::digest(data));
    let p = u.post("/v1/assets/prepare", json!({ "sha512": h, "size_bytes": data.len(), "mime": mime, "note_id": note })).await;
    if p["state"] == "upload" {
        let r = srv.http.put(p["upload"]["url"].as_str().unwrap()).body(data.to_vec()).send().await.unwrap();
        assert_eq!(r.status(), 200);
    }
    h
}

/// Événements SSE `(type, données)` d'un corps complet.
pub fn sse_events(body: &str) -> Vec<(String, Value)> {
    body.split("\n\n")
        .filter_map(|chunk| {
            let ev = chunk.lines().find_map(|l| l.strip_prefix("event: ").or_else(|| l.strip_prefix("event:")))?.trim().to_string();
            let data: String = chunk.lines().filter_map(|l| l.strip_prefix("data: ").or_else(|| l.strip_prefix("data:"))).collect::<Vec<_>>().join("\n");
            Some((ev, serde_json::from_str(&data).unwrap_or(Value::Null)))
        })
        .collect()
}

/// Envoie un tour de chat et lit tout le flux.
pub async fn chat_turn(u: &TestUser, thread: &str, body: Value) -> Vec<(String, Value)> {
    let r = u.req(Method::POST, &format!("/v1/chat/threads/{thread}/turns")).json(&body).send().await.unwrap();
    assert_eq!(r.status(), 200, "tour refusé : {}", r.text().await.unwrap());
    sse_events(&r.text().await.unwrap())
}
