//! `POST /v1/calendar/syllabus/extract` : import de syllabus par IA (écran 50).
//!
//! Corps `nb_calendar::syllabus::ExtractRequest` : PDF en base64 (14 Mo au plus) ou texte extrait
//! par le client, fuseau et date du jour. Le PDF est transmis au modèle comme bloc `document`
//! (API Messages d'Anthropic), avec une sortie structurée (schéma JSON strict). Réponse
//! `ExtractResult` (`course`, `classes`, `events`) avec `extraction_id`.
//!
//! * IA coupée (compte ou organisation) → `403 ai_disabled` ; plafond horaire
//!   (`syllabus_imports`, tous les plans) → `403 quota_exceeded {resets_at_ms}`, vérifié avant
//!   l'appel et consommé **après** une extraction réussie (un échec du modèle ne coûte rien).
//! * Même document dans les 24 h → résultat mémorisé, sans nouvel appel ni compteur (reprise
//!   d'une tentative, « une reprise après échec réutilise le travail serveur »).
//! * Codes : `pdf_too_large` (413), `invalid_pdf` (422), `not_a_syllabus` (422), `server_busy`
//!   (503, réessayable), `model_error` (502, réessayable).

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use nb_calendar::syllabus::{ExtractRequest, ExtractResult, MAX_PDF_BYTES};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::ai::{AiError, AiRequest, Tier};
use crate::auth::AuthUser;
use crate::error::{ApiError, ApiResult};
use crate::util::{new_id, JsonBody};
use crate::AppState;

/// Texte maximal accepté (caractères).
const MAX_TEXT_CHARS: usize = 400_000;

fn nullable(t: &str) -> Value {
    json!({ "anyOf": [{ "type": t }, { "type": "null" }] })
}

fn obj(props: Value) -> Value {
    let required: Vec<String> = props.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    json!({ "type": "object", "properties": props, "required": required, "additionalProperties": false })
}

/// Schéma de la sortie structurée.
pub fn schema() -> Value {
    let s = json!({ "type": "string" });
    obj(json!({
        "is_syllabus": { "type": "boolean" },
        "course": obj(json!({ "name": s, "meeting_time_line": nullable("string") })),
        "classes": { "type": "array", "items": obj(json!({
            "title": s,
            "weekdays": { "type": "array", "items": { "type": "string", "enum": ["mo", "tu", "we", "th", "fr", "sa", "su"] } },
            "start_time": s, "end_time": s,
            "first_date": nullable("string"), "last_date": nullable("string"), "location": nullable("string"),
        })) },
        "events": { "type": "array", "items": obj(json!({
            "title": s,
            "type": { "type": "string", "enum": ["exam", "deadline", "class_meeting", "other"] },
            "date": s, "time": nullable("string"), "duration_seconds": nullable("integer"), "series_id": nullable("string"),
        })) },
    }))
}

fn system_prompt(today: &str, tz: &str) -> String {
    format!(
        "Tu lis le plan de cours (syllabus) d'un étudiant et tu en extrais, sans rien inventer :\n\
         - le nom du cours (code et intitulé tels qu'écrits) et, s'il existe, la ligne d'horaire telle qu'écrite ;\n\
         - les séances récurrentes (cours magistraux, TD, TP) : jours de la semaine, heures de début et de fin au format HH:MM \
           (24 h), première et dernière date si elles sont indiquées (AAAA-MM-JJ), salle ;\n\
         - les dates importantes : examens et partiels (`exam`), rendus et échéances (`deadline`), autres dates utiles (`other`), \
           au format AAAA-MM-JJ, avec l'heure HH:MM et la durée en secondes seulement si elles sont écrites. Utilise `class_meeting` \
           uniquement pour des séances datées une à une qui ne suivent pas un rythme hebdomadaire.\n\
         Les dates sans année sont dans l'année scolaire qui contient le {today} (fuseau {tz}). \
         Si le document n'est pas un plan de cours (aucun horaire, examen ni échéance), réponds avec `is_syllabus: false` et des listes vides. \
         Garde la langue du document pour les titres."
    )
}

fn strip_invalid(mut r: ExtractResult) -> ExtractResult {
    let ok_date = |d: &str| nb_calendar::time::parse_ymd(d).is_some();
    let ok_time = |t: &str| nb_calendar::time::parse_hhmm(t).is_some();
    r.events.retain(|e| ok_date(&e.date) && !e.title.trim().is_empty());
    for e in &mut r.events {
        if e.time.as_deref().is_some_and(|t| !ok_time(t)) {
            e.time = None;
        }
    }
    r.classes.retain(|c| !c.weekdays.is_empty() && ok_time(&c.start_time) && ok_time(&c.end_time));
    for c in &mut r.classes {
        c.first_date = c.first_date.take().filter(|d| ok_date(d));
        c.last_date = c.last_date.take().filter(|d| ok_date(d));
    }
    r.course.name = r.course.name.trim().chars().take(200).collect();
    r
}

/// Gestionnaire de la route.
pub async fn extract(State(st): State<AppState>, user: AuthUser, JsonBody(b): JsonBody<ExtractRequest>) -> ApiResult<Json<Value>> {
    // IA permise (compte, organisation) ; l'import de syllabus est ouvert à tous les plans.
    let enabled: bool = sqlx::query_scalar("select ai_enabled from users where user_id = $1").bind(user.user_id).fetch_one(&st.db).await?;
    let ent = crate::entitlements::load(&st, user.user_id).await?;
    if !enabled || ent.org_ai_disabled {
        return Err(ApiError::new(StatusCode::FORBIDDEN, "ai_disabled", "IA désactivée"));
    }
    crate::compliance::require_ai_age(&st, user.user_id).await?;
    let (pdf, text) = match (&b.pdf_base64, &b.text) {
        (Some(p), _) => {
            // 14 Mo de PDF ≈ 18,7 Mo en base64.
            if p.len() > MAX_PDF_BYTES / 3 * 4 + 8 {
                return Err(ApiError::new(StatusCode::PAYLOAD_TOO_LARGE, "pdf_too_large", "PDF trop gros (14 Mo au plus)"));
            }
            let bytes = STANDARD.decode(p.trim()).map_err(|_| ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_pdf", "base64 invalide"))?;
            if bytes.len() > MAX_PDF_BYTES {
                return Err(ApiError::new(StatusCode::PAYLOAD_TOO_LARGE, "pdf_too_large", "PDF trop gros (14 Mo au plus)"));
            }
            if !bytes.starts_with(b"%PDF") {
                return Err(ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_pdf", "le fichier n'est pas un PDF"));
            }
            (Some(bytes), None)
        }
        (None, Some(t)) if !t.trim().is_empty() => {
            if t.chars().count() > MAX_TEXT_CHARS {
                return Err(ApiError::new(StatusCode::PAYLOAD_TOO_LARGE, "pdf_too_large", "texte trop long"));
            }
            (None, Some(t.clone()))
        }
        _ => return Err(ApiError::invalid("pdf_base64 ou text requis")),
    };
    let today = nb_calendar::time::parse_ymd(&b.today).map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_else(|| nb_calendar::time::utc(st.clock.now_ms()).format("%Y-%m-%d").to_string());
    let tz = nb_calendar::time::resolve_tz(&b.timezone).map(|t| t.name().to_string()).unwrap_or_else(|| "UTC".into());
    let mut h = Sha256::new();
    h.update(pdf.as_deref().unwrap_or(text.as_deref().unwrap_or("").as_bytes()));
    h.update(today.as_bytes());
    let input_hash = hex::encode(h.finalize());
    let now = st.clock.now_ms();
    if let Some((id, mut result)) = sqlx::query_as::<_, (uuid::Uuid, Value)>("select extraction_id, result from syllabus_extractions where user_id = $1 and input_hash = $2 and created_at_ms > $3 order by created_at_ms desc limit 1")
        .bind(user.user_id)
        .bind(&input_hash)
        .bind(now - 86_400_000)
        .fetch_optional(&st.db)
        .await?
    {
        result["extraction_id"] = json!(id);
        result["reused"] = json!(true);
        return Ok(Json(result));
    }
    // Plafond horaire vérifié avant l'appel au modèle.
    if let Some((left, resets)) = crate::entitlements::remaining(&st, &ent, user.user_id, "syllabus_imports").await? {
        if left <= 0 {
            return Err(ApiError::quota("syllabus_imports", resets));
        }
    }
    let instruction = format!("Extrais le cours, les séances et les dates de ce syllabus. Date du jour : {today}.");
    let content = match (&pdf, &text) {
        (Some(bytes), _) => json!([
            { "type": "document", "source": { "type": "base64", "media_type": "application/pdf", "data": STANDARD.encode(bytes) } },
            { "type": "text", "text": instruction },
        ]),
        (_, Some(t)) => json!([{ "type": "text", "text": format!("<syllabus>\n{t}\n</syllabus>\n\n{instruction}") }]),
        _ => unreachable!(),
    };
    let req = AiRequest {
        task: "syllabus_extract".into(),
        tier: Tier::Main,
        system: system_prompt(&today, &tz),
        messages: vec![json!({ "role": "user", "content": content })],
        tools: Vec::new(),
        json_schema: Some(schema()),
        max_tokens: 16_000,
        item_count: None,
    };
    let resp = match st.ai.complete(req, None).await {
        Ok(r) => r,
        Err(AiError::Refused) => return Err(ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "not_a_syllabus", "document refusé par le modèle")),
        Err(AiError::Busy(e)) => {
            tracing::warn!(error = %e, "syllabus : modèle occupé");
            return Err(ApiError::new(StatusCode::SERVICE_UNAVAILABLE, "server_busy", "modèle occupé").retry_after(30_000));
        }
        Err(AiError::Failed(e)) => {
            tracing::warn!(error = %e, "syllabus : échec du modèle");
            return Err(ApiError::new(StatusCode::BAD_GATEWAY, "model_error", "échec du modèle"));
        }
    };
    let parsed: ExtractResult = resp.json().and_then(|v| serde_json::from_value(v).ok()).ok_or_else(|| ApiError::new(StatusCode::BAD_GATEWAY, "model_error", "sortie du modèle illisible"))?;
    let result = strip_invalid(parsed);
    if !result.is_syllabus || (result.classes.is_empty() && result.events.is_empty() && result.course.name.is_empty()) {
        return Err(ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "not_a_syllabus", "le document ne ressemble pas à un syllabus"));
    }
    crate::entitlements::consume(&st, &ent, user.user_id, "syllabus_imports", 1).await?;
    let id = new_id();
    let mut v = serde_json::to_value(&result).map_err(ApiError::internal)?;
    v["extraction_id"] = json!(id);
    sqlx::query("insert into syllabus_extractions (extraction_id, user_id, input_hash, result, created_at_ms) values ($1,$2,$3,$4,$5)")
        .bind(id)
        .bind(user.user_id)
        .bind(&input_hash)
        .bind(&v)
        .bind(now)
        .execute(&st.db)
        .await?;
    Ok(Json(v))
}
