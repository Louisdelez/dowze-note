//! Import YouTube (§13.1 `youtube_import`) : une note avec la transcription horodatée de la
//! vidéo.
//!
//! Respect des conditions de YouTube :
//!
//! 1. métadonnées par l'API YouTube Data v3 (`videos.list`, clé `DOWZE_NOTE_YOUTUBE_API_KEY`) ;
//! 2. sous-titres officiels par l'API (`captions.list` puis `captions.download`). Le
//!    téléchargement exige un jeton OAuth (`DOWZE_NOTE_YOUTUBE_OAUTH_TOKEN`) d'un compte autorisé
//!    sur la vidéo : pour une vidéo tierce, l'API ne fournit en général pas le texte ;
//! 3. **téléchargement de l'audio** (outil `yt-dlp`) puis transcription : seulement si
//!    `DOWZE_NOTE_YOUTUBE_ALLOW_AUDIO_DOWNLOAD=1`, **désactivé par défaut**, car contraire aux
//!    conditions d'utilisation de YouTube sauf autorisation du titulaire des droits.
//!
//! Sans sous-titres accessibles ni téléchargement autorisé, la tâche échoue avec
//! `captions_unavailable`. La transcription de l'audio passe par le trait
//! [`crate::transcription::Transcriber`] (le crate `nb-transcribe` n'existait pas encore).

use std::process::Stdio;
use std::time::Duration;

use async_trait::async_trait;
use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use bytes::Bytes;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::io::AsyncReadExt;
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::jobs::Job;
use crate::transcription::Segment;
use crate::util::{JsonBody, Role};
use crate::AppState;

/// Métadonnées d'une vidéo.
#[derive(Clone, Debug)]
pub struct VideoMeta {
    /// Titre.
    pub title: String,
    /// Chaîne.
    pub channel: String,
    /// Durée (ms).
    pub duration_ms: i64,
}

/// Erreur de source.
#[derive(Debug)]
pub enum YtError {
    /// Vidéo introuvable ou privée.
    NotFound,
    /// Pas de clé d'API configurée.
    NotConfigured,
    /// Téléchargement de l'audio désactivé.
    AudioDisabled,
    /// Erreur réseau ou outil (réessayable).
    Busy(String),
}

/// Source YouTube.
#[async_trait]
pub trait YouTubeSource: Send + Sync + 'static {
    /// Métadonnées.
    async fn metadata(&self, video: &str) -> Result<VideoMeta, YtError>;
    /// Sous-titres officiels accessibles (`None` : aucun téléchargeable).
    async fn captions(&self, video: &str, language: Option<&str>) -> Result<Option<(String, Vec<Segment>)>, YtError>;
    /// Audio (si autorisé par la configuration).
    async fn audio(&self, video: &str) -> Result<(Bytes, String), YtError>;
}

/// API YouTube Data v3 (+ `yt-dlp` pour l'audio si autorisé).
pub struct YouTubeDataApi {
    /// Client.
    pub http: reqwest::Client,
    /// Clé d'API.
    pub api_key: Option<String>,
    /// Jeton OAuth (téléchargement des sous-titres).
    pub oauth_token: Option<String>,
    /// Téléchargement de l'audio permis.
    pub allow_audio_download: bool,
    /// Chemin de `yt-dlp`.
    pub ytdlp: String,
    /// Taille maximale de l'audio.
    pub max_audio_bytes: usize,
}

/// Durée ISO 8601 (`PT1H2M3S`) en ms.
pub fn iso_duration_ms(s: &str) -> i64 {
    let mut total = 0i64;
    let mut num = String::new();
    let mut in_time = false;
    for c in s.chars() {
        match c {
            'T' => in_time = true,
            '0'..='9' | '.' => num.push(c),
            'D' | 'H' | 'M' | 'S' => {
                let v: f64 = num.parse().unwrap_or(0.0);
                num.clear();
                total += (v * match (c, in_time) {
                    ('D', _) => 86_400_000.0,
                    ('H', _) => 3_600_000.0,
                    ('M', true) => 60_000.0,
                    ('S', _) => 1000.0,
                    _ => 0.0,
                }) as i64;
            }
            _ => num.clear(),
        }
    }
    total
}

fn vtt_time(s: &str) -> Option<i64> {
    let s = s.trim().replace(',', ".");
    let parts: Vec<&str> = s.split(':').collect();
    let (h, m, sec) = match parts.as_slice() {
        [h, m, s] => (h.parse::<i64>().ok()?, m.parse::<i64>().ok()?, s.parse::<f64>().ok()?),
        [m, s] => (0, m.parse::<i64>().ok()?, s.parse::<f64>().ok()?),
        _ => return None,
    };
    Some(h * 3_600_000 + m * 60_000 + (sec * 1000.0) as i64)
}

/// Lit des sous-titres WebVTT (ou SRT) en segments.
pub fn parse_vtt(text: &str) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(l) = lines.next() {
        let Some((a, b)) = l.split_once("-->") else { continue };
        let (Some(start), Some(end)) = (vtt_time(a), vtt_time(b.split_whitespace().next().unwrap_or(""))) else { continue };
        let mut t = Vec::new();
        while let Some(n) = lines.peek() {
            if n.trim().is_empty() {
                break;
            }
            // Balises de style (<c>, <00:00:01.000>) retirées.
            let mut clean = String::new();
            let mut depth = 0;
            for ch in n.chars() {
                match ch {
                    '<' => depth += 1,
                    '>' if depth > 0 => depth -= 1,
                    _ if depth == 0 => clean.push(ch),
                    _ => {}
                }
            }
            t.push(clean.trim().to_string());
            lines.next();
        }
        let text = t.join(" ").trim().to_string();
        if !text.is_empty() && out.last().is_none_or(|p: &Segment| p.text != text) {
            out.push(Segment { start_ms: start, end_ms: end, text, speaker: None, confidence: None });
        }
    }
    out
}

#[async_trait]
impl YouTubeSource for YouTubeDataApi {
    async fn metadata(&self, video: &str) -> Result<VideoMeta, YtError> {
        let key = self.api_key.as_deref().ok_or(YtError::NotConfigured)?;
        let v: Value = self
            .http
            .get("https://www.googleapis.com/youtube/v3/videos")
            .query(&[("part", "snippet,contentDetails"), ("id", video), ("key", key)])
            .send()
            .await
            .map_err(|e| YtError::Busy(e.to_string()))?
            .json()
            .await
            .map_err(|e| YtError::Busy(e.to_string()))?;
        let item = v["items"].get(0).ok_or(YtError::NotFound)?;
        Ok(VideoMeta {
            title: item["snippet"]["title"].as_str().unwrap_or("Vidéo YouTube").into(),
            channel: item["snippet"]["channelTitle"].as_str().unwrap_or("").into(),
            duration_ms: iso_duration_ms(item["contentDetails"]["duration"].as_str().unwrap_or("")),
        })
    }

    async fn captions(&self, video: &str, language: Option<&str>) -> Result<Option<(String, Vec<Segment>)>, YtError> {
        let (Some(key), Some(token)) = (self.api_key.as_deref(), self.oauth_token.as_deref()) else { return Ok(None) };
        let list: Value = self
            .http
            .get("https://www.googleapis.com/youtube/v3/captions")
            .query(&[("part", "snippet"), ("videoId", video), ("key", key)])
            .send()
            .await
            .map_err(|e| YtError::Busy(e.to_string()))?
            .json()
            .await
            .map_err(|e| YtError::Busy(e.to_string()))?;
        let tracks = list["items"].as_array().cloned().unwrap_or_default();
        let pick = tracks
            .iter()
            .find(|t| language.is_some_and(|l| t["snippet"]["language"].as_str().is_some_and(|x| x.starts_with(l))))
            .or_else(|| tracks.iter().find(|t| t["snippet"]["trackKind"] != "asr"))
            .or_else(|| tracks.first());
        let Some(track) = pick else { return Ok(None) };
        let id = track["id"].as_str().unwrap_or("");
        let resp = self
            .http
            .get(format!("https://www.googleapis.com/youtube/v3/captions/{id}"))
            .query(&[("tfmt", "vtt")])
            .bearer_auth(token)
            .send()
            .await
            .map_err(|e| YtError::Busy(e.to_string()))?;
        // 403 : la vidéo n'appartient pas au compte autorisé (cas courant d'une vidéo tierce).
        if !resp.status().is_success() {
            return Ok(None);
        }
        let text = resp.text().await.map_err(|e| YtError::Busy(e.to_string()))?;
        let lang = track["snippet"]["language"].as_str().unwrap_or("und").to_string();
        Ok(Some((lang, parse_vtt(&text))))
    }

    async fn audio(&self, video: &str) -> Result<(Bytes, String), YtError> {
        if !self.allow_audio_download {
            return Err(YtError::AudioDisabled);
        }
        let mut child = tokio::process::Command::new(&self.ytdlp)
            .args(["--no-playlist", "--quiet", "-f", "bestaudio", "-o", "-", &format!("https://www.youtube.com/watch?v={video}")])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| YtError::Busy(format!("yt-dlp : {e}")))?;
        let mut out = child.stdout.take().ok_or_else(|| YtError::Busy("yt-dlp".into()))?;
        let mut buf = Vec::new();
        let read = async {
            let mut chunk = vec![0u8; 64 << 10];
            loop {
                let n = out.read(&mut chunk).await?;
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() > self.max_audio_bytes {
                    return Err(std::io::Error::other("audio trop gros"));
                }
            }
            Ok::<(), std::io::Error>(())
        };
        match tokio::time::timeout(Duration::from_secs(600), read).await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(YtError::Busy(e.to_string())),
            Err(_) => return Err(YtError::Busy("délai dépassé".into())),
        }
        let _ = child.wait().await;
        if buf.is_empty() {
            return Err(YtError::NotFound);
        }
        Ok((Bytes::from(buf), "audio/webm".into()))
    }
}

/// Source factice (tests) : sous-titres fixes, audio refusé sauf autorisation.
pub struct MockYouTube {
    /// Sous-titres disponibles.
    pub captions: bool,
    /// Téléchargement autorisé.
    pub allow_audio: bool,
}

#[async_trait]
impl YouTubeSource for MockYouTube {
    async fn metadata(&self, video: &str) -> Result<VideoMeta, YtError> {
        if video == "notfound0000" {
            return Err(YtError::NotFound);
        }
        Ok(VideoMeta { title: format!("Vidéo {video}"), channel: "Chaîne de test".into(), duration_ms: 95_000 })
    }
    async fn captions(&self, _video: &str, _language: Option<&str>) -> Result<Option<(String, Vec<Segment>)>, YtError> {
        if !self.captions {
            return Ok(None);
        }
        let vtt = "WEBVTT\n\n00:00:00.000 --> 00:00:04.000\nBienvenue dans ce cours.\n\n00:01:05.500 --> 00:01:09.000\nLa <c>mitochondrie</c> produit l'énergie.\n";
        Ok(Some(("fr".into(), parse_vtt(vtt))))
    }
    async fn audio(&self, _video: &str) -> Result<(Bytes, String), YtError> {
        if !self.allow_audio {
            return Err(YtError::AudioDisabled);
        }
        Ok((Bytes::from(vec![1u8; 16_000]), "audio/webm".into()))
    }
}

/// Identifiant de vidéo d'une URL ou d'un identifiant brut.
pub fn video_id(input: &str) -> Option<String> {
    let s = input.trim();
    let ok = |id: &str| id.len() == 11 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if ok(s) {
        return Some(s.to_string());
    }
    let u = url::Url::parse(s).ok()?;
    let host = u.host_str()?.trim_start_matches("www.").trim_start_matches("m.");
    let id = match host {
        "youtu.be" => u.path_segments()?.next()?.to_string(),
        "youtube.com" | "music.youtube.com" | "youtube-nocookie.com" => {
            let segs: Vec<&str> = u.path_segments()?.collect();
            match segs.as_slice() {
                ["watch"] => u.query_pairs().find(|(k, _)| k == "v")?.1.to_string(),
                ["shorts" | "embed" | "live" | "v", id, ..] => id.to_string(),
                _ => return None,
            }
        }
        _ => return None,
    };
    ok(&id).then_some(id)
}

fn stamp(ms: i64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

/// Crée la tâche d'import (vérifie capacité, contrôle d'organisation, compteur, limite de notes).
pub async fn create(st: &AppState, user: AuthUser, sources: Vec<Value>, language: Option<String>, options: Value) -> ApiResult<(StatusCode, Json<Value>)> {
    let url = sources
        .iter()
        .find(|s| s["type"] == "youtube")
        .and_then(|s| s["ref"].as_str())
        .ok_or_else(|| ApiError::invalid("source youtube attendue"))?;
    let vid = video_id(url).ok_or_else(|| ApiError::invalid("lien YouTube invalide"))?;
    let ent = crate::entitlements::require_ai(st, user.user_id, "youtube_import").await?;
    if let Some(org) = ent.org_id {
        let allowed: Option<bool> = sqlx::query_scalar("select (controls->>'web_clip')::boolean from orgs where org_id = $1").bind(org).fetch_one(&st.db).await?;
        if allowed == Some(false) {
            return Err(ApiError::new(StatusCode::FORBIDDEN, "blocked_by_org", "YouTube désactivé par l'organisation"));
        }
    }
    let ws: Uuid = match options["workspace_id"].as_str().and_then(|s| s.parse().ok()) {
        Some(w) => {
            if crate::library::workspace_role(&st.db, user.user_id, w).await?.is_none_or(|r| r < Role::Editor) {
                return Err(ApiError::forbidden());
            }
            w
        }
        None => sqlx::query_scalar("select workspace_id from workspaces where owner_id = $1 and kind = 'private'").bind(user.user_id).fetch_one(&st.db).await?,
    };
    crate::entitlements::check_note_limit(st, user.user_id, 1).await?;
    crate::entitlements::consume(st, &ent, user.user_id, "youtube_imports", 1).await?;
    let input = json!({ "video_id": vid, "language": language, "workspace_id": ws, "folder_id": options["folder_id"], "sources": sources });
    let id = crate::jobs::enqueue(st, "ai", "youtube_import", Some(user.user_id), input).await?;
    Ok((StatusCode::ACCEPTED, Json(json!({ "job_id": id, "state": "queued", "video_id": vid }))))
}

#[derive(Deserialize)]
struct ImportBody {
    url: String,
    language: Option<String>,
    workspace_id: Option<Uuid>,
    folder_id: Option<Uuid>,
}

async fn post_import(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<ImportBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    create(&st, user, vec![json!({ "type": "youtube", "ref": b.url })], b.language, json!({ "workspace_id": b.workspace_id, "folder_id": b.folder_id })).await
}

/// Exécute l'import (file `ai`, type `youtube_import`).
pub async fn run_job(st: &AppState, job: &Job) -> Result<Value, (String, bool)> {
    let user = job.user_id.ok_or(("source_missing".to_string(), false))?;
    let vid = job.input["video_id"].as_str().ok_or(("source_missing".to_string(), false))?.to_string();
    let lang = job.input["language"].as_str().map(String::from);
    let meta = match st.youtube.metadata(&vid).await {
        Ok(m) => m,
        Err(YtError::NotFound) => return Err(("source_missing".into(), false)),
        Err(YtError::NotConfigured) => return Err(("youtube_not_configured".into(), false)),
        Err(e) => return Err((format!("busy: {e:?}"), true)),
    };
    let (source, language, segments) = match st.youtube.captions(&vid, lang.as_deref()).await {
        Ok(Some((l, s))) if !s.is_empty() => ("captions", l, s),
        Ok(_) => match st.youtube.audio(&vid).await {
            Ok((audio, mime)) => match st.transcriber.transcribe(audio, &mime, lang.as_deref(), false).await {
                Ok(t) => ("audio", t.language, t.segments),
                Err(crate::transcription::TranscribeError::Busy) => return Err(("busy".into(), true)),
                Err(_) => return Err(("transcript_missing".into(), false)),
            },
            Err(YtError::AudioDisabled) => return Err(("captions_unavailable".into(), false)),
            Err(e) => return Err((format!("busy: {e:?}"), true)),
        },
        Err(e) => return Err((format!("busy: {e:?}"), true)),
    };
    let lines: Vec<String> = segments.iter().map(|s| format!("[{}] {}", stamp(s.start_ms), s.text)).collect();
    let body = format!("Vidéo : https://www.youtube.com/watch?v={vid}\nChaîne : {}\n\n{}", meta.channel, lines.join("\n"));
    let ws: Uuid = job.input["workspace_id"].as_str().and_then(|s| s.parse().ok()).ok_or(("source_missing".to_string(), false))?;
    let folder: Option<Uuid> = job.input["folder_id"].as_str().and_then(|s| s.parse().ok());
    let note = crate::util::new_id();
    let err = |e: ApiError| (e.code.to_string(), e.retryable);
    crate::library::create_note(st, user, note, ws, folder, &meta.title, st.clock.now_ms()).await.map_err(err)?;
    crate::ai::learn::append_text_page(st, note, body).await.map_err(err)?;
    let transcript = segments.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
    let _ = sqlx::query("insert into search_indexes (note_id, kind, up_to_seq, content, updated_at_ms) values ($1,'transcript',0,$2,$3) on conflict (note_id, kind) do update set content = excluded.content")
        .bind(note)
        .bind(&transcript)
        .bind(st.clock.now_ms())
        .execute(&st.db)
        .await;
    Ok(json!({ "note_id": note, "video_id": vid, "title": meta.title, "duration_ms": meta.duration_ms, "source": source, "language": language,
        "segments": segments }))
}

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new().route("/v1/youtube/imports", post(post_import))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_durations_and_vtt() {
        for u in ["dQw4w9WgXcQ", "https://youtu.be/dQw4w9WgXcQ", "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=3", "https://m.youtube.com/shorts/dQw4w9WgXcQ"] {
            assert_eq!(video_id(u).as_deref(), Some("dQw4w9WgXcQ"), "{u}");
        }
        assert!(video_id("https://example.com/watch?v=dQw4w9WgXcQ").is_none());
        assert_eq!(iso_duration_ms("PT1H2M3S"), 3_723_000);
        assert_eq!(iso_duration_ms("PT45S"), 45_000);
        let s = parse_vtt("WEBVTT\n\n00:00:01.000 --> 00:00:02.500 align:start\nBonjour <c>tout</c> le monde\n\n01:02.000 --> 01:03.000\nSuite\n");
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].text, "Bonjour tout le monde");
        assert_eq!((s[1].start_ms, s[1].end_ms), (62_000, 63_000));
        assert_eq!(stamp(3_723_000), "1:02:03");
    }
}
