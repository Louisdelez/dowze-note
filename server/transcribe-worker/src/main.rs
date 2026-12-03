//! Service de transcription : `POST /v1/audio/transcriptions` (multipart `file`, `language`,
//! `response_format=verbose_json`) → `{language, duration, segments:[{start, end, text}], text}`.
//!
//! Variables : `TRANSCRIBE_BIND` (défaut `127.0.0.1:8090`), `TRANSCRIBE_TOKEN` (jeton exigé si
//! défini), `TRANSCRIBE_MODEL_DIR` (cache des modèles whisper, défaut `./models`),
//! `TRANSCRIBE_MODEL` (défaut `base`), `TRANSCRIBE_MAX_BYTES` (défaut 300 Mio).
//! Le serveur Dowze Note l'utilise avec `DOWZE_NOTE_TRANSCRIBE_URL=http://hôte:8090/v1/audio/transcriptions`.

use axum::extract::{DefaultBodyLimit, Multipart, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};

#[derive(Clone)]
struct Cfg {
    token: Option<String>,
    model_dir: std::path::PathBuf,
    model: String,
}

fn err(s: StatusCode, code: &str) -> Response {
    (s, Json(json!({ "error": { "code": code } }))).into_response()
}

#[cfg(feature = "whisper")]
fn run(cfg: &Cfg, audio: Vec<u8>, mime: &str, language: Option<String>) -> Result<Value, String> {
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    use nb_transcribe::batch::{transcribe, BatchOptions};
    use sha2::{Digest, Sha512};
    use nb_transcribe::pcm::{AudioSource, EncodedAudio};
    let info = nb_transcribe::models::find(&cfg.model).ok_or("modèle inconnu")?;
    let cache = nb_transcribe::download::ModelCache::new(&cfg.model_dir).map_err(|e| e.to_string())?;
    let cancel = AtomicBool::new(false);
    let path = cache.ensure(info, &mut |_| {}, &cancel).map_err(|e| e.to_string())?;
    let factory = nb_transcribe::service::whisper_factory(Default::default());
    let mut rec = factory(info, &path).map_err(|e| e.to_string())?;
    let sha = hex::encode(Sha512::digest(&audio));
    let mut src = EncodedAudio::open_bytes(audio, mime).map_err(|e| e.to_string())?;
    let duration = src.duration_ms();
    let opts = BatchOptions { language: language.filter(|l| l != "auto"), ..Default::default() };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let t = transcribe(rec.as_mut(), &mut src, &sha, &opts, None, now, Arc::new(AtomicBool::new(false)), &mut |_| {}).map_err(|e| e.to_string())?;
    let segments: Vec<Value> = t.segments.iter().map(|s| json!({ "start": s.start_ms as f64 / 1000.0, "end": s.end_ms as f64 / 1000.0, "text": s.text })).collect();
    let text = t.segments.iter().map(|s| s.text.trim()).collect::<Vec<_>>().join(" ");
    Ok(json!({ "language": t.language, "duration": duration as f64 / 1000.0, "segments": segments, "text": text }))
}

#[cfg(not(feature = "whisper"))]
fn run(cfg: &Cfg, _audio: Vec<u8>, _mime: &str, _language: Option<String>) -> Result<Value, String> {
    Err(format!("moteur whisper non compilé (fonction `whisper`) ; modèle {} attendu dans {}", cfg.model, cfg.model_dir.display()))
}

async fn transcriptions(State(cfg): State<Cfg>, headers: HeaderMap, mut mp: Multipart) -> Response {
    if let Some(t) = &cfg.token {
        let ok = headers.get("authorization").and_then(|v| v.to_str().ok()) == Some(format!("Bearer {t}").as_str());
        if !ok {
            return err(StatusCode::UNAUTHORIZED, "unauthenticated");
        }
    }
    let (mut audio, mut mime, mut language) = (None, "audio/ogg".to_string(), None);
    while let Ok(Some(f)) = mp.next_field().await {
        match f.name() {
            Some("file") => {
                if let Some(ct) = f.content_type() {
                    mime = ct.to_string();
                }
                audio = f.bytes().await.ok().map(|b| b.to_vec());
            }
            Some("language") => language = f.text().await.ok(),
            _ => {}
        }
    }
    let Some(audio) = audio else { return err(StatusCode::BAD_REQUEST, "file_missing") };
    let cfg2 = cfg.clone();
    match tokio::task::spawn_blocking(move || run(&cfg2, audio, &mime, language)).await {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => {
            eprintln!("transcription en échec : {e}");
            err(StatusCode::UNPROCESSABLE_ENTITY, "audio_unreadable")
        }
        Err(_) => err(StatusCode::SERVICE_UNAVAILABLE, "busy"),
    }
}

#[tokio::main]
async fn main() {
    let cfg = Cfg {
        token: std::env::var("TRANSCRIBE_TOKEN").ok().filter(|s| !s.is_empty()),
        model_dir: std::env::var("TRANSCRIBE_MODEL_DIR").unwrap_or_else(|_| "./models".into()).into(),
        model: std::env::var("TRANSCRIBE_MODEL").unwrap_or_else(|_| "base".into()),
    };
    let max: usize = std::env::var("TRANSCRIBE_MAX_BYTES").ok().and_then(|v| v.parse().ok()).unwrap_or(300 << 20);
    let bind = std::env::var("TRANSCRIBE_BIND").unwrap_or_else(|_| "127.0.0.1:8090".into());
    let app = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/v1/audio/transcriptions", post(transcriptions).layer(DefaultBodyLimit::max(max)))
        .with_state(cfg);
    let l = tokio::net::TcpListener::bind(&bind).await.expect("écoute");
    eprintln!("service de transcription sur {bind}");
    axum::serve(l, app).await.expect("serveur");
}
