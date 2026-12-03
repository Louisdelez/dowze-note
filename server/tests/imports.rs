//! Import YouTube (sources factices) et conversions Office → PDF (convertisseurs factices :
//! `soffice` n'est pas installé sur la machine de développement ; voir README).

mod common;
mod p4;

use std::sync::Arc;
use std::time::Duration;

use common::*;
use dowze_note_server::youtube::MockYouTube;
use p4::*;
use reqwest::Method;
use serde_json::{json, Value};

async fn yt_server(captions: bool, allow_audio: bool) -> TestServer {
    start_with(Options { configure: Some(Box::new(move |_, p| p.youtube = Arc::new(MockYouTube { captions, allow_audio }))), ..Default::default() }).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn youtube_import_captions_audio_and_refusals() {
    let srv = yt_server(true, false).await;
    let u = srv.user("yt@example.com").await;
    srv.set_plan(u.user_id, "study").await;
    let (s, _) = u.status(Method::POST, "/v1/youtube/imports", Some(json!({ "url": "https://example.com/video" }))).await;
    assert_eq!(s, 400);
    let j = u.post("/v1/youtube/imports", json!({ "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ" })).await;
    assert_eq!(j["video_id"], "dQw4w9WgXcQ");
    let r = wait_job(&u, &format!("/v1/ai/jobs/{}", j["job_id"].as_str().unwrap())).await;
    assert_eq!(r["state"], "succeeded", "{r}");
    assert_eq!(r["result"]["source"], "captions");
    let note = r["result"]["note_id"].as_str().unwrap().to_string();
    // Note créée : titre de la vidéo, transcription horodatée.
    let n = u.get(&format!("/v1/notes/{note}")).await;
    assert_eq!(n["title"], "Vidéo dQw4w9WgXcQ");
    let snap = u.req(Method::GET, &format!("/v1/notes/{note}/snapshot")).send().await.unwrap().bytes().await.unwrap();
    let snap = nb_model::note::Snapshot::decode(&snap).unwrap();
    let text: String = snap.state.live_entities().filter_map(|e| snap.state.text(e.id)).map(|t| t.plain_text()).collect();
    assert!(text.contains("[00:00] Bienvenue dans ce cours.") && text.contains("[01:05] La mitochondrie produit l'énergie."), "{text}");
    assert!(text.contains("youtube.com/watch?v=dQw4w9WgXcQ"));
    // Recherche dans la transcription, compteur consommé.
    let s = u.get("/v1/search?q=mitochondrie").await;
    assert!(s["items"].as_array().unwrap().iter().any(|i| i["note_id"] == note.as_str()));
    let e = u.get("/v1/me/entitlements").await;
    assert_eq!(e["counters"].as_array().unwrap().iter().find(|c| c["key"] == "youtube_imports").unwrap()["used"], 1);
    srv.stop().await;

    // Sans sous-titres et sans téléchargement autorisé (défaut) : échec explicite.
    let srv = yt_server(false, false).await;
    let u = srv.user("yt2@example.com").await;
    srv.set_plan(u.user_id, "study").await;
    let j = u.post("/v1/ai/jobs", json!({ "kind": "youtube_import", "sources": [{ "type": "youtube", "ref": "https://youtu.be/dQw4w9WgXcQ" }] })).await;
    let r = wait_job(&u, &format!("/v1/ai/jobs/{}", j["job_id"].as_str().unwrap())).await;
    assert_eq!((r["state"].as_str(), r["error"]["code"].as_str()), (Some("failed"), Some("captions_unavailable")));
    srv.stop().await;

    // Téléchargement de l'audio autorisé : transcription par le service (factice).
    let srv = yt_server(false, true).await;
    let u = srv.user("yt3@example.com").await;
    srv.set_plan(u.user_id, "study").await;
    let j = u.post("/v1/youtube/imports", json!({ "url": "https://youtu.be/dQw4w9WgXcQ" })).await;
    let r = wait_job(&u, &format!("/v1/ai/jobs/{}", j["job_id"].as_str().unwrap())).await;
    assert_eq!((r["state"].as_str(), r["result"]["source"].as_str()), (Some("succeeded"), Some("audio")), "{r}");
    // Organisation qui coupe le Web Clip (et YouTube).
    let org = u.post("/v1/orgs", json!({ "name": "École" })).await["org_id"].as_str().unwrap().to_string();
    let (s, _) = u.status(Method::PUT, &format!("/v1/orgs/{org}/controls"), Some(json!({ "web_clip": false }))).await;
    assert_eq!(s, 200);
    srv.set_plan(u.user_id, "team_max").await;
    let (s, e) = u.status(Method::POST, "/v1/youtube/imports", Some(json!({ "url": "https://youtu.be/dQw4w9WgXcQ" }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (403, Some("blocked_by_org")));
    srv.stop().await;
}

/// Convertisseur factice (script shell) qui se comporte comme `soffice --convert-to pdf`.
fn fake_soffice(dir: &std::path::Path, name: &str, body: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let p = dir.join(name);
    std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    p.to_string_lossy().to_string()
}

const DOCX_MIME: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

async fn convert(u: &TestUser, sha: &str, note: uuid::Uuid) -> Value {
    let j = u.post("/v1/conversions", json!({ "sha512": sha, "note_id": note, "file_name": "cours.docx" })).await;
    wait_job(u, &format!("/v1/conversions/{}", j["job_id"].as_str().unwrap())).await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn office_conversion_success_timeout_missing_and_limits() {
    let dir = std::env::temp_dir().join(format!("dowze-note-fake-soffice-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    // Succès : écrit `<outdir>/input.pdf`.
    let ok = fake_soffice(
        &dir,
        "soffice-ok",
        r#"while [ $# -gt 1 ]; do if [ "$1" = "--outdir" ]; then out="$2"; fi; shift; done
printf '%%PDF-1.7\n%% faux PDF de test\n' > "$out/input.pdf""#,
    );
    let pidfile = dir.join("pid");
    let slow = fake_soffice(&dir, "soffice-slow", &format!("echo $$ > {}\nsleep 30", pidfile.display()));
    let garbage = fake_soffice(&dir, "soffice-garbage", r#"while [ $# -gt 1 ]; do if [ "$1" = "--outdir" ]; then out="$2"; fi; shift; done
echo 'pas un pdf' > "$out/input.pdf""#);
    let soffice = Arc::new(parking_lot::Mutex::new(ok.clone()));
    let s2 = soffice.clone();
    let srv = start_with(Options {
        configure: Some(Box::new(move |cfg, _| {
            cfg.soffice_path = s2.lock().clone();
            cfg.convert_timeout_secs = 30;
            cfg.convert_max_input_bytes = 64 << 10;
        })),
        ..Default::default()
    })
    .await;
    let u = srv.user("office@example.com").await;
    let note = u.create_note("Import Office").await;
    let caps = u.get("/v1/conversions/capabilities").await;
    assert_eq!(caps["available"], true);
    assert!(caps["formats"].as_array().unwrap().iter().any(|f| f == "pptx"));
    let sha = upload(&srv, &u, note, b"PK\x03\x04 faux docx", DOCX_MIME).await;

    // Succès : le PDF devient un asset de la note.
    let r = convert(&u, &sha, note).await;
    assert_eq!(r["state"], "succeeded", "{r}");
    let pdf = r["result"]["pdf_sha512"].as_str().unwrap().to_string();
    let g = u.req(Method::GET, &format!("/v1/assets/{pdf}?note_id={note}&direct=true")).send().await.unwrap();
    assert!(g.bytes().await.unwrap().starts_with(b"%PDF"));

    // Délai dépassé : le processus est tué.
    let cfg = dowze_note_server::convert::ConvertConfig { soffice: slow, timeout: Duration::from_secs(3), max_input_bytes: 1 << 20, max_output_bytes: 1 << 20, sandbox: vec![] };
    let t0 = std::time::Instant::now();
    let e = dowze_note_server::convert::convert(&cfg, b"x", "docx").await.unwrap_err();
    assert_eq!(e, dowze_note_server::convert::ConvertError::Timeout);
    assert!(t0.elapsed() < Duration::from_secs(10));
    // Sous forte charge, le script peut être tué avant d'avoir écrit son pid.
    if let Ok(pid) = std::fs::read_to_string(&pidfile) {
        let pid: i32 = pid.trim().parse().unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_ne!(unsafe { libc::kill(pid, 0) }, 0, "processus de conversion encore vivant");
    }
    // Sortie qui n'est pas un PDF.
    let cfg2 = dowze_note_server::convert::ConvertConfig { soffice: garbage, ..cfg.clone() };
    assert!(matches!(dowze_note_server::convert::convert(&cfg2, b"x", "docx").await, Err(dowze_note_server::convert::ConvertError::Failed(_))));
    // Binaire absent (cas de cette machine sans LibreOffice).
    let cfg3 = dowze_note_server::convert::ConvertConfig { soffice: "/nonexistent/soffice".into(), ..cfg.clone() };
    assert_eq!(dowze_note_server::convert::convert(&cfg3, b"x", "docx").await.unwrap_err(), dowze_note_server::convert::ConvertError::Unavailable);
    // Entrée trop grosse.
    let cfg4 = dowze_note_server::convert::ConvertConfig { max_input_bytes: 1, ..cfg };
    assert_eq!(dowze_note_server::convert::convert(&cfg4, b"xx", "docx").await.unwrap_err(), dowze_note_server::convert::ConvertError::InputTooLarge);

    // Côté API : format refusé, taille refusée.
    let exe = upload(&srv, &u, note, b"MZ binaire", "application/octet-stream").await;
    let (s, _) = u.status(Method::POST, "/v1/conversions", Some(json!({ "sha512": exe, "note_id": note, "file_name": "x.exe" }))).await;
    assert_eq!(s, 422);
    let big = upload(&srv, &u, note, &vec![b'a'; 100 << 10], DOCX_MIME).await;
    let (s, e) = u.status(Method::POST, "/v1/conversions", Some(json!({ "sha512": big, "note_id": note, "file_name": "gros.docx" }))).await;
    assert_eq!((s, e["error"]["code"].as_str()), (413, Some("asset_too_large")));
    srv.stop().await;

    // Serveur configuré sans LibreOffice : la tâche échoue avec `converter_unavailable`.
    *soffice.lock() = "/nonexistent/soffice".into();
    let s3 = soffice.clone();
    let srv = start_with(Options { configure: Some(Box::new(move |cfg, _| cfg.soffice_path = s3.lock().clone())), ..Default::default() }).await;
    let u = srv.user("office2@example.com").await;
    let note = u.create_note("Sans soffice").await;
    assert_eq!(u.get("/v1/conversions/capabilities").await["available"], false);
    let sha = upload(&srv, &u, note, b"PK\x03\x04 docx", DOCX_MIME).await;
    let r = convert(&u, &sha, note).await;
    assert_eq!((r["state"].as_str(), r["error"]["code"].as_str()), (Some("failed"), Some("converter_unavailable")));
    srv.stop().await;
    let _ = std::fs::remove_dir_all(&dir);
}
