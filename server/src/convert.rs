//! Conversion Office → PDF (Word, PowerPoint, Excel, OpenDocument, RTF) par LibreOffice
//! sans interface (`soffice --headless --convert-to pdf`), dans un processus isolé :
//!
//! * répertoire temporaire propre à la tâche (profil LibreOffice, `HOME`, `TMPDIR`) ;
//! * environnement vidé, nouveau groupe de processus (`setsid`), limites `setrlimit` (temps CPU,
//!   taille de fichier, descripteurs ; mémoire sous Linux) ;
//! * délai maximal : le groupe entier est tué (`SIGKILL`) au-delà ;
//! * tailles maximales en entrée et en sortie ; la sortie doit commencer par `%PDF` ;
//! * préfixe d'isolation facultatif `DOWZE_NOTE_CONVERT_SANDBOX` (par exemple
//!   `bwrap --unshare-all --die-with-parent --ro-bind / / --tmpfs /tmp --bind {dir} {dir}` ou
//!   `firejail --net=none --quiet`), `{dir}` étant remplacé par le répertoire de la tâche.
//!
//! Le PDF produit devient un asset (SHA-512) référencé par la note.

use std::path::{Path as FsPath, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use bytes::Bytes;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::jobs::Job;
use crate::storage::{asset_key, sha512_hex};
use crate::util::{JsonBody, Role};
use crate::AppState;

/// Extensions acceptées.
pub const FORMATS: &[&str] = &["doc", "docx", "odt", "rtf", "ppt", "pptx", "odp", "xls", "xlsx", "ods", "csv"];

/// Paramètres du convertisseur.
#[derive(Clone, Debug)]
pub struct ConvertConfig {
    /// Binaire `soffice`.
    pub soffice: String,
    /// Délai maximal.
    pub timeout: Duration,
    /// Taille maximale en entrée.
    pub max_input_bytes: u64,
    /// Taille maximale du PDF.
    pub max_output_bytes: u64,
    /// Préfixe d'isolation (commande et arguments).
    pub sandbox: Vec<String>,
}

/// Échec de conversion (code stable).
#[derive(Debug, PartialEq, Eq)]
pub enum ConvertError {
    /// `soffice` introuvable.
    Unavailable,
    /// Délai dépassé (processus tué).
    Timeout,
    /// Entrée trop grosse.
    InputTooLarge,
    /// Sortie trop grosse.
    OutputTooLarge,
    /// LibreOffice a échoué ou n'a pas produit de PDF.
    Failed(String),
}

impl ConvertError {
    /// Code du catalogue.
    pub fn code(&self) -> &'static str {
        match self {
            ConvertError::Unavailable => "converter_unavailable",
            ConvertError::Timeout => "timeout",
            ConvertError::InputTooLarge => "input_too_large",
            ConvertError::OutputTooLarge => "output_too_large",
            ConvertError::Failed(_) => "conversion_failed",
        }
    }
}

/// Cherche un exécutable dans `PATH` (ou vérifie un chemin explicite).
pub fn find_binary(name: &str) -> Option<PathBuf> {
    if name.contains('/') {
        let p = PathBuf::from(name);
        return p.is_file().then_some(p);
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).map(|d| d.join(name)).find(|p| p.is_file())
}

/// Convertit `input` (extension `ext`) en PDF.
pub async fn convert(cfg: &ConvertConfig, input: &[u8], ext: &str) -> Result<Vec<u8>, ConvertError> {
    if input.len() as u64 > cfg.max_input_bytes {
        return Err(ConvertError::InputTooLarge);
    }
    let soffice = find_binary(&cfg.soffice).ok_or(ConvertError::Unavailable)?;
    let dir = std::env::temp_dir().join(format!("dowze-note-convert-{}", Uuid::new_v4().simple()));
    std::fs::create_dir_all(dir.join("out")).map_err(|e| ConvertError::Failed(e.to_string()))?;
    let r = run(cfg, &soffice, &dir, input, ext).await;
    let _ = std::fs::remove_dir_all(&dir);
    r
}

async fn run(cfg: &ConvertConfig, soffice: &FsPath, dir: &FsPath, input: &[u8], ext: &str) -> Result<Vec<u8>, ConvertError> {
    let src = dir.join(format!("input.{ext}"));
    std::fs::write(&src, input).map_err(|e| ConvertError::Failed(e.to_string()))?;
    let d = dir.to_string_lossy().to_string();
    let mut argv: Vec<String> = cfg.sandbox.iter().map(|a| a.replace("{dir}", &d)).collect();
    argv.push(soffice.to_string_lossy().to_string());
    argv.extend([
        "--headless".into(),
        "--norestore".into(),
        "--nologo".into(),
        "--nolockcheck".into(),
        "--nodefault".into(),
        format!("-env:UserInstallation=file://{d}/profile"),
        "--convert-to".into(),
        "pdf".into(),
        "--outdir".into(),
        format!("{d}/out"),
        src.to_string_lossy().to_string(),
    ]);
    let mut cmd = tokio::process::Command::new(&argv[0]);
    cmd.args(&argv[1..])
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".into()))
        .env("HOME", &d)
        .env("TMPDIR", &d)
        .env("LANG", "C.UTF-8")
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    let cpu = cfg.timeout.as_secs() + 10;
    let fsize = cfg.max_output_bytes.max(64 << 20) * 8;
    // SAFETY : seuls des appels async-signal-safe (setsid, setrlimit) entre fork et exec.
    unsafe {
        cmd.pre_exec(move || {
            libc::setsid();
            let lim = |res, v: u64| {
                let r = libc::rlimit { rlim_cur: v as libc::rlim_t, rlim_max: v as libc::rlim_t };
                libc::setrlimit(res, &r);
            };
            lim(libc::RLIMIT_CPU, cpu);
            lim(libc::RLIMIT_FSIZE, fsize);
            lim(libc::RLIMIT_NOFILE, 1024);
            #[cfg(target_os = "linux")]
            lim(libc::RLIMIT_AS, 4 << 30);
            Ok(())
        });
    }
    let mut child = cmd.spawn().map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { ConvertError::Unavailable } else { ConvertError::Failed(e.to_string()) })?;
    let pid = child.id();
    let status = match tokio::time::timeout(cfg.timeout, child.wait()).await {
        Ok(s) => s.map_err(|e| ConvertError::Failed(e.to_string()))?,
        Err(_) => {
            if let Some(p) = pid {
                // Tout le groupe (LibreOffice lance des processus fils).
                unsafe {
                    libc::kill(-(p as i32), libc::SIGKILL);
                }
            }
            let _ = child.kill().await;
            metrics::counter!("dowze_note_conversions_timeout_total").increment(1);
            return Err(ConvertError::Timeout);
        }
    };
    let out = dir.join("out/input.pdf");
    let meta = std::fs::metadata(&out).map_err(|_| ConvertError::Failed(format!("aucun PDF produit ({status})")))?;
    if meta.len() > cfg.max_output_bytes {
        return Err(ConvertError::OutputTooLarge);
    }
    let pdf = std::fs::read(&out).map_err(|e| ConvertError::Failed(e.to_string()))?;
    if !pdf.starts_with(b"%PDF") {
        return Err(ConvertError::Failed("sortie non PDF".into()));
    }
    Ok(pdf)
}

fn ext_of(name: Option<&str>, mime: &str) -> Option<String> {
    let from_name = name.and_then(|n| n.rsplit_once('.')).map(|(_, e)| e.to_lowercase()).filter(|e| FORMATS.contains(&e.as_str()));
    from_name.or_else(|| {
        Some(
            match mime {
                "application/msword" => "doc",
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => "docx",
                "application/vnd.ms-powerpoint" => "ppt",
                "application/vnd.openxmlformats-officedocument.presentationml.presentation" => "pptx",
                "application/vnd.ms-excel" => "xls",
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => "xlsx",
                "application/vnd.oasis.opendocument.text" => "odt",
                "application/vnd.oasis.opendocument.presentation" => "odp",
                "application/vnd.oasis.opendocument.spreadsheet" => "ods",
                "application/rtf" | "text/rtf" => "rtf",
                "text/csv" => "csv",
                _ => return None,
            }
            .to_string(),
        )
    })
}

#[derive(Deserialize)]
struct ConvertBody {
    sha512: String,
    note_id: Uuid,
    file_name: Option<String>,
}

async fn create(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<ConvertBody>) -> ApiResult<(StatusCode, Json<Value>)> {
    crate::library::require_note_role(&st.db, user.user_id, b.note_id, Role::Editor).await?;
    let sha = b.sha512.to_lowercase();
    if !crate::assets::can_read_asset(&st, user.user_id, &sha, Some(b.note_id)).await? {
        return Err(ApiError::not_found());
    }
    let row: Option<(i64, String, String)> = sqlx::query_as("select size_bytes, mime, state from assets where sha512 = $1").bind(&sha).fetch_optional(&st.db).await?;
    let (size, mime, state) = row.ok_or_else(ApiError::not_found)?;
    if state != "available" {
        return Err(ApiError::conflict("conflict_retry", "asset en cours de téléversement").retry_after(2000));
    }
    let ext = ext_of(b.file_name.as_deref(), &mime).ok_or_else(|| ApiError::unprocessable("invalid_request", format!("format non pris en charge ({})", FORMATS.join(", "))))?;
    if size as u64 > st.cfg.convert_max_input_bytes {
        return Err(ApiError::too_large("asset_too_large").with_details(json!({ "max_input_bytes": st.cfg.convert_max_input_bytes })));
    }
    let id = crate::jobs::enqueue(&st, "convert", "office_pdf", Some(user.user_id), json!({ "sha512": sha, "note_id": b.note_id, "ext": ext })).await?;
    Ok((StatusCode::ACCEPTED, Json(json!({ "job_id": id, "state": "queued" }))))
}

async fn get_one(State(st): State<AppState>, user: AuthUser, Path(id): Path<Uuid>) -> ApiResult<Json<Value>> {
    let row: Option<(String, Option<Value>, Option<Value>)> =
        sqlx::query_as("select state, result, error from jobs where job_id = $1 and user_id = $2 and queue = 'convert'").bind(id).bind(user.user_id).fetch_optional(&st.db).await?;
    let (state, result, error) = row.ok_or_else(ApiError::not_found)?;
    Ok(Json(json!({ "job_id": id, "state": state, "result": result, "error": error })))
}

async fn capabilities(State(st): State<AppState>, _user: AuthUser) -> Json<Value> {
    let c = st.convert_config();
    Json(json!({ "available": find_binary(&c.soffice).is_some(), "formats": FORMATS, "timeout_secs": c.timeout.as_secs(),
        "max_input_bytes": c.max_input_bytes, "max_output_bytes": c.max_output_bytes, "sandboxed": !c.sandbox.is_empty() }))
}

/// Exécute une conversion (file `convert`).
pub async fn run_job(st: &AppState, job: &Job) -> Result<Value, (String, bool)> {
    let sha = job.input["sha512"].as_str().ok_or(("source_missing".to_string(), false))?.to_string();
    let note: Uuid = job.input["note_id"].as_str().and_then(|s| s.parse().ok()).ok_or(("source_missing".to_string(), false))?;
    let ext = job.input["ext"].as_str().unwrap_or("docx").to_string();
    let input = st.store.get(&asset_key(&sha)).await.map_err(|_| ("source_missing".to_string(), false))?;
    let cfg = st.convert_config();
    let t0 = std::time::Instant::now();
    let pdf = convert(&cfg, &input, &ext).await.map_err(|e| {
        tracing::warn!(error = ?e, "conversion Office en échec");
        (e.code().to_string(), false)
    })?;
    let out = sha512_hex(&pdf);
    let size = pdf.len() as i64;
    st.store.put(&asset_key(&out), Bytes::from(pdf)).await.map_err(|e| (e.to_string(), true))?;
    let now = st.clock.now_ms();
    let err = |e: sqlx::Error| (e.to_string(), true);
    sqlx::query("insert into assets (sha512, size_bytes, mime, state, object_key, created_by, created_at_ms, available_at_ms) values ($1,$2,'application/pdf','available',$3,$4,$5,$5) on conflict do nothing")
        .bind(&out)
        .bind(size)
        .bind(asset_key(&out))
        .bind(job.user_id)
        .bind(now)
        .execute(&st.db)
        .await
        .map_err(err)?;
    sqlx::query("insert into asset_refs (sha512, note_id, created_at_ms) values ($1,$2,$3) on conflict do nothing").bind(&out).bind(note).bind(now).execute(&st.db).await.map_err(err)?;
    metrics::counter!("dowze_note_conversions_total").increment(1);
    Ok(json!({ "pdf_sha512": out, "size_bytes": size, "source_sha512": sha, "ms": t0.elapsed().as_millis() as u64 }))
}

/// Routeur.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/v1/conversions", post(create))
        .route("/v1/conversions/capabilities", get(capabilities))
        .route("/v1/conversions/{id}", get(get_one))
}
