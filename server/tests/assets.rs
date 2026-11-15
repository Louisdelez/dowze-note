//! Assets SHA-512 (§6) : préparation, téléversement signé, déduplication entre notes,
//! `hash_mismatch`, parties + assemblage, lecture par URL signée avec `Range`, `asset_pending`
//! puis op serveur `AssetPersisted`.

mod common;

use common::*;
use nb_model::prelude::*;
use nb_proto::{ErrorCode, OpBatch, OpResults, OpStatus, WireOp};
use reqwest::Method;
use serde_json::json;
use sha2::{Digest, Sha512};

fn sha(b: &[u8]) -> String {
    hex::encode(Sha512::digest(b))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn dedup_upload_download_and_asset_pending() {
    let srv = start().await;
    let u = srv.user("assets@example.com").await;
    let other = srv.user("other@example.com").await;
    let n1 = u.create_note("Un").await;
    let n2 = u.create_note("Deux").await;
    let data: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    let h = sha(&data);

    // Op qui référence l'asset avant son envoi : asset_pending (réessayable).
    let replica = u.post(&format!("/v1/notes/{n1}/replica"), json!({})).await["replica_id"].as_u64().unwrap() as u16;
    let mut m = Note::new(NoteHeader::default(), SiteId(replica));
    m.set_time(1);
    let words: Vec<u64> = (0..8).map(|i| u64::from_str_radix(&h[i * 16..i * 16 + 16], 16).unwrap()).collect();
    let hash = AssetHash(words.try_into().unwrap());
    m.commit(Payload::CreateRecording(Box::new(RecordingProps { asset: AssetMeta { hash, file_name: "a.ogg".into(), mime_type: "audio/ogg".into(), file_size: data.len() as u64 }, ..Default::default() })));
    let ops = m.take_outgoing(10);
    let push = |ops: Vec<Op>| {
        let u = u.clone();
        async move {
            let body = nb_proto::encode_value(&OpBatch { batch_id: 1, replica_id: replica, ops: ops.iter().map(WireOp::from_op).collect() });
            let r = u.req(Method::POST, &format!("/v1/notes/{n1}/ops")).body(body).send().await.unwrap();
            nb_proto::decode_value::<OpResults>(&r.bytes().await.unwrap()).unwrap()
        }
    };
    let res = push(ops.clone()).await;
    assert!(matches!(&res.results[0].status, OpStatus::Rejected { error, .. } if error.code == ErrorCode::AssetPending && error.retryable));

    // Préparation : téléversement demandé, URL signée sans jeton.
    let p = u.post("/v1/assets/prepare", json!({ "sha512": h, "size_bytes": data.len(), "mime": "audio/ogg", "note_id": n1 })).await;
    assert_eq!(p["state"], "upload");
    let url = p["upload"]["url"].as_str().unwrap().to_string();
    assert!(url.contains("sig=") && !url.contains(&u.access));
    // Contenu falsifié : hash_mismatch.
    let r = srv.http.put(&url).body(b"pas le bon contenu".to_vec()).send().await.unwrap();
    assert_eq!(r.status(), 422);
    let r = srv.http.put(&url).body(data.clone()).send().await.unwrap();
    assert_eq!(r.status(), 200, "{}", r.text().await.unwrap());
    let r = u.req(Method::HEAD, &format!("/v1/assets/{h}")).send().await.unwrap();
    assert_eq!(r.headers()["asset-state"], "available");

    // L'op passe maintenant ; le serveur ajoute `AssetPersisted` (site 65535) au journal.
    let res = push(ops).await;
    assert!(matches!(res.results[0].status, OpStatus::Accepted { .. }), "{:?}", res.results);
    let mut persisted = false;
    for _ in 0..50 {
        let r = u.req(Method::GET, &format!("/v1/notes/{n1}/log")).send().await.unwrap();
        let chunk: nb_proto::LogChunk = nb_proto::decode_value(&r.bytes().await.unwrap()).unwrap();
        persisted = chunk.ops.iter().any(|o| o.op.id.site == SiteId::SERVER && matches!(o.to_op().unwrap().payload, Payload::AssetPersisted { hash: x } if x == hash));
        if persisted {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(persisted, "op AssetPersisted absente");

    // Déduplication : la seconde note ne renvoie rien ; un seul objet stocké.
    let p = u.post("/v1/assets/prepare", json!({ "sha512": h, "size_bytes": data.len(), "mime": "audio/ogg", "note_id": n2 })).await;
    assert_eq!(p["state"], "present");
    let n: i64 = sqlx::query_scalar("select count(*) from assets where sha512 = $1").bind(&h).fetch_one(&srv.st.db).await.unwrap();
    let refs: i64 = sqlx::query_scalar("select count(*) from asset_refs where sha512 = $1").bind(&h).fetch_one(&srv.st.db).await.unwrap();
    assert_eq!((n, refs), (1, 2));

    // Lecture : redirection vers une URL signée de 5 min, plage d'octets prise en charge.
    let r = u.req(Method::GET, &format!("/v1/assets/{h}?note_id={n2}")).send().await.unwrap();
    assert_eq!(r.status(), 303);
    let loc = r.headers()["location"].to_str().unwrap().to_string();
    let body = srv.http.get(&loc).send().await.unwrap().bytes().await.unwrap();
    assert_eq!(sha(&body), h);
    let r = srv.http.get(&loc).header("range", "bytes=10-19").send().await.unwrap();
    assert_eq!(r.status(), 206);
    assert_eq!(r.bytes().await.unwrap().as_ref(), &data[10..20]);
    // Accès par référence : un autre compte ne lit pas l'asset.
    let (s, _) = other.status(Method::GET, &format!("/v1/assets/{h}"), None).await;
    assert_eq!(s, 404);
    // URL signée altérée.
    let r = srv.http.get(loc.replace("sig=", "sig=x")).send().await.unwrap();
    assert_eq!(r.status(), 403);
    srv.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn multipart_upload_resume_and_size_cap() {
    let srv = start_with(Options {
        configure: Some(Box::new(|cfg, _| cfg.upload_part_bytes = 5 << 20)),
        ..Default::default()
    })
    .await;
    let u = srv.user("big@example.com").await;
    let note = u.create_note("Gros").await;
    // 4 Gio + 1 : refusé dès la préparation.
    let (s, e) = u.status(Method::POST, "/v1/assets/prepare", Some(json!({ "sha512": "a".repeat(128), "size_bytes": (4u64 << 30) + 1, "mime": "video/mp4", "note_id": note }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (413, Some("asset_too_large")));
    // Fichier de 70 Mio (> 64 Mio) : téléversement par parties.
    let data: Vec<u8> = (0..(70u32 << 20)).map(|i| (i.wrapping_mul(2_654_435_761) >> 24) as u8).collect();
    let h = sha(&data);
    let p = u.post("/v1/assets/prepare", json!({ "sha512": h, "size_bytes": data.len(), "mime": "video/mp4", "note_id": note })).await;
    assert_eq!(p["upload"]["multipart"], true);
    let part = p["upload"]["part_size"].as_u64().unwrap() as usize;
    let parts: Vec<&[u8]> = data.chunks(part).collect();
    // Envoi des parties sauf la dernière, puis reprise d'après HEAD.
    for (i, c) in parts.iter().enumerate().take(parts.len() - 1) {
        let r = u.req(Method::PUT, &format!("/v1/assets/{h}/parts/{}", i + 1)).body(c.to_vec()).send().await.unwrap();
        assert_eq!(r.status(), 204);
    }
    let r = u.req(Method::HEAD, &format!("/v1/assets/{h}")).send().await.unwrap();
    assert_eq!(r.headers()["asset-state"], "uploading");
    let have: Vec<usize> = r.headers()["upload-parts"].to_str().unwrap().split(',').map(|s| s.parse().unwrap()).collect();
    assert_eq!(have.len(), parts.len() - 1);
    let last = parts.len();
    u.req(Method::PUT, &format!("/v1/assets/{h}/parts/{last}")).body(parts[last - 1].to_vec()).send().await.unwrap();
    let c = u.post(&format!("/v1/assets/{h}/complete"), json!({ "parts": (1..=last).collect::<Vec<_>>() })).await;
    assert_eq!(c["state"], "available");
    let r = u.req(Method::GET, &format!("/v1/assets/{h}?direct=true")).send().await.unwrap();
    assert_eq!(sha(&r.bytes().await.unwrap()), h);
    srv.stop().await;
}
