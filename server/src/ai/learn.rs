//! Learn (§13.1) : résumés, points clés, actions, quiz, cartes, textes à trous, « Finish my
//! notes », import de syllabus — sorties structurées (schéma JSON) du modèle.
//!
//! Les cartes générées rejoignent les **paquets d'étude de la note** (`Payload::Study` de
//! `nb-model`, mêmes paquets que `nb-app`) : le serveur écrit `CreateDeck` + `CreateCard`
//! (provenance `Generated`) dans le journal, sur son réplica, et elles se synchronisent comme
//! toute op.

use std::time::Duration;

use nb_model::note::Note;
use nb_model::op::BODY_TEXT;
use nb_model::prelude::Point;
use nb_model::study::{CardFace, CardOrigin, CardProps, DeckProps};
use serde_json::{json, Value};
use tokio::sync::mpsc;
use uuid::Uuid;

use super::provider::{AiError, AiEvent, AiRequest, Tier};
use crate::error::ApiResult;
use crate::jobs::Job;
use crate::AppState;

/// Types de tâches.
pub const KINDS: &[&str] = &[
    "summary", "key_points", "action_items", "quiz", "flashcards", "fill_in_blanks", "finish_notes", "realtime_notes", "syllabus_to_calendar", "youtube_import",
];

/// Capacité, compteur, palier de modèle et sortie structurée d'un type de tâche.
pub fn kind_rules(kind: &str) -> (&'static str, &'static str, Tier, bool) {
    match kind {
        "summary" => ("ai_summaries", "ai_summaries", Tier::Main, true),
        "key_points" | "action_items" => ("ai_summaries", "ai_actions", Tier::Cheap, false),
        "quiz" | "flashcards" | "fill_in_blanks" => ("ai_study", "ai_actions", Tier::Main, true),
        "finish_notes" => ("ai_summaries", "ai_actions", Tier::Main, true),
        "realtime_notes" => ("ai_realtime_notes", "ai_actions", Tier::Cheap, false),
        "syllabus_to_calendar" => ("ai_summaries", "syllabus_imports", Tier::Main, true),
        _ => ("youtube_import", "youtube_imports", Tier::Main, false),
    }
}

fn obj(props: Value) -> Value {
    let required: Vec<String> = props.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
    json!({ "type": "object", "properties": props, "required": required, "additionalProperties": false })
}

fn arr(items: Value) -> Value {
    json!({ "type": "array", "items": items })
}

fn s() -> Value {
    json!({ "type": "string" })
}

/// Schéma JSON de la sortie structurée.
pub fn schema(kind: &str) -> Option<Value> {
    Some(match kind {
        "summary" => obj(json!({ "summary_markdown": s(), "key_points": arr(s()), "action_items": arr(s()) })),
        "quiz" => obj(json!({ "questions": arr(obj(json!({
            "question": s(), "choices": arr(s()), "answer_index": { "type": "integer" }, "explanation": s(),
            "difficulty": { "type": "string", "enum": ["easy", "medium", "hard"] } }))) })),
        "flashcards" => obj(json!({ "deck_name": s(), "cards": arr(obj(json!({ "front": s(), "back": s() }))) })),
        "fill_in_blanks" => obj(json!({ "items": arr(obj(json!({ "text_with_blank": s(), "answer": s() }))) })),
        "finish_notes" => obj(json!({ "markdown": s() })),
        "syllabus_to_calendar" => obj(json!({ "events": arr(obj(json!({ "title": s(), "start": s(), "end": s(), "all_day": { "type": "boolean" } }))) })),
        _ => return None,
    })
}

fn system_prompt(kind: &str, language: &str, opts: &Value, count: u32) -> String {
    let lang = format!("Langue de sortie : {language}.");
    let grounded = "Appuie-toi uniquement sur le contenu fourni ; n'invente aucun fait.";
    match kind {
        "summary" => {
            let len = match opts["length"].as_str() {
                Some("short") => "environ 100 mots",
                Some("long") => "environ 600 mots, avec des sections",
                _ => "environ 250 mots",
            };
            format!("Tu résumes des notes de cours ou de réunion en Markdown clair ({len}), puis tu listes les points clés et les actions à faire. {grounded} {lang}")
        }
        "key_points" => format!("Tu extrais les points clés des notes, en une liste à puces concise. {grounded} {lang}"),
        "action_items" => format!("Tu extrais les actions à faire (qui, quoi, quand si connu), en liste à puces. {grounded} {lang}"),
        "quiz" => {
            let diff = opts["difficulty"].as_str().unwrap_or("progressive");
            format!(
                "Tu crées un quiz de {count} questions à choix multiple (4 choix, une seule bonne réponse, `answer_index` de 0 à 3) sur les notes, difficulté « {diff} » \
                 (progressive = de plus en plus difficile). Chaque question a une courte explication. {grounded} {lang}"
            )
        }
        "flashcards" => format!("Tu crées {count} cartes mémoire : recto = terme ou question courte, verso = définition ou réponse concise. Donne un nom au paquet. {grounded} {lang}"),
        "fill_in_blanks" => format!("Tu crées {count} phrases à trous (le trou est noté ___) avec leur réponse. {grounded} {lang}"),
        "finish_notes" => format!(
            "Tu complètes les notes de l'utilisateur avec la transcription de l'enregistrement pour produire une note complète en Markdown. \
             Reprends le texte écrit par l'utilisateur **en gras**, ajoute le reste en texte normal. {grounded} {lang}"
        ),
        "realtime_notes" => format!("Tu tiens des notes synthétiques à jour pendant un enregistrement en cours, en puces. {grounded} {lang}"),
        "syllabus_to_calendar" => format!("Tu extrais d'un plan de cours les séances et examens datés (dates ISO 8601). {grounded}"),
        _ => lang,
    }
}

/// Texte d'une note pour l'IA : titre, texte tapé (matérialisé), index (écriture, PDF,
/// transcription) et transcriptions terminées.
pub async fn note_text(st: &AppState, note: Uuid) -> ApiResult<(String, bool)> {
    let (title, head): (String, i64) = sqlx::query_as("select title, head_seq from notes where note_id = $1").bind(note).fetch_one(&st.db).await?;
    let idx: Vec<(String, String)> = sqlx::query_as("select kind, content from search_indexes where note_id = $1 order by kind").bind(note).fetch_all(&st.db).await?;
    let transcripts: Vec<Value> = sqlx::query_scalar("select result from jobs where queue = 'transcription' and state = 'succeeded' and input->>'note_id' = $1")
        .bind(note.to_string())
        .fetch_all(&st.db)
        .await?;
    let mut s = format!("# {title}\n");
    if head > 0 && !idx.iter().any(|(k, _)| k == "text") {
        if let Ok((model, _, _)) = crate::sync::compact::materialize(st, note, head as u64, false).await {
            let state = model.state();
            let mut typed = String::new();
            if let Some(t) = state.text(BODY_TEXT) {
                typed.push_str(&t.plain_text());
            }
            for e in state.live_entities() {
                if let Some(t) = state.text(e.id) {
                    typed.push('\n');
                    typed.push_str(&t.plain_text());
                }
            }
            if !typed.trim().is_empty() {
                s.push_str(&format!("\n[texte]\n{}\n", typed.trim()));
            }
        }
    }
    let mut has_transcript = false;
    for (k, c) in idx {
        has_transcript |= k == "transcript";
        s.push_str(&format!("\n[{k}]\n{c}\n"));
    }
    for t in transcripts {
        if let Some(segs) = t["segments"].as_array() {
            has_transcript = true;
            s.push_str("\n[transcription]\n");
            for seg in segs {
                s.push_str(seg["text"].as_str().unwrap_or(""));
                s.push(' ');
            }
        }
    }
    Ok((s, has_transcript))
}

/// Ajoute à une note une page avec un bloc de texte (ops du serveur).
pub async fn append_text_page(st: &AppState, note: Uuid, text: String) -> ApiResult<usize> {
    let ops = st
        .hub
        .server_ops(note, move |n: &mut Note| {
            let page = n.append_page();
            let block = n.create_text_block(page, Point::new(36.0, 36.0));
            n.insert_text(block, 0, &text);
        })
        .await?;
    Ok(ops.len())
}

/// Écrit un paquet de cartes générées dans la note ; renvoie l'identifiant du paquet.
pub async fn add_deck(st: &AppState, note: Uuid, name: String, language: Option<String>, origin: CardOrigin, cards: Vec<(String, String)>) -> ApiResult<String> {
    let ops = st
        .hub
        .server_ops(note, move |n: &mut Note| {
            let description = if origin == CardOrigin::Generated { "Générées par Learn" } else { "Importées" }.to_string();
            let deck = n.create_deck(DeckProps { name, description, language, order: None });
            n.create_cards(cards.into_iter().enumerate().map(|(i, (f, b))| CardProps {
                deck,
                front: CardFace::plain(f),
                back: CardFace::plain(b),
                origin,
                suspended: false,
                order: Some(i as f64),
            }));
        })
        .await?;
    let deck = ops.first().map(|(id, _)| format!("{}:{}", id.site.0, id.counter)).unwrap_or_default();
    Ok(deck)
}

fn word_count(s: &str) -> usize {
    s.split_whitespace().count()
}

fn truncate_words(s: &str, max: usize) -> String {
    s.split_whitespace().take(max).collect::<Vec<_>>().join(" ")
}

/// Attend l'annulation d'une tâche (`DELETE /v1/ai/jobs/{id}`).
pub async fn wait_cancelled(st: &AppState, job: Uuid) {
    loop {
        if crate::jobs::cancelled(st, job).await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Exécute une tâche Learn (file `ai`).
pub async fn run_job(st: &AppState, job: &Job) -> Result<Value, (String, bool)> {
    let kind = job.kind.as_str();
    if kind == "youtube_import" {
        return crate::youtube::run_job(st, job).await;
    }
    let (_, _, tier, structured) = kind_rules(kind);
    let opts = job.input["options"].clone();
    let mut text = String::new();
    let mut has_transcript = false;
    for src in job.input["sources"].as_array().cloned().unwrap_or_default() {
        match src["type"].as_str() {
            Some("note") | Some("recording") | Some("pdf_asset") => {
                let Some(n) = src["ref"].as_str().or(job.input["note_id"].as_str()).and_then(|s| s.parse().ok()) else {
                    return Err(("source_missing".into(), false));
                };
                let (t, tr) = note_text(st, n).await.map_err(|_| ("source_missing".to_string(), false))?;
                has_transcript |= tr;
                text.push_str(&t);
            }
            Some("text") => text.push_str(src["ref"].as_str().unwrap_or("")),
            _ => return Err(("source_missing".into(), false)),
        }
    }
    if kind == "finish_notes" && !has_transcript {
        return Err(("transcript_missing".into(), false));
    }
    let min_words = match kind {
        "quiz" | "flashcards" | "fill_in_blanks" => 250,
        "summary" | "finish_notes" => 30,
        _ => 5,
    };
    if word_count(&text) < min_words {
        return Err(("input_too_short".into(), false));
    }
    let text = truncate_words(&text, 20_000);
    let count = opts["count"].as_u64().unwrap_or(match kind {
        "quiz" => 10,
        "flashcards" => 15,
        _ => 8,
    })
    .clamp(1, 200) as u32;
    let language = job.input["language"].as_str().unwrap_or("la langue des notes").to_string();
    let mut req = AiRequest::simple(kind, tier, system_prompt(kind, &language, &opts, count), text, if tier == Tier::Main { 16_000 } else { 2_000 });
    if structured {
        req.json_schema = schema(kind);
    }
    req.item_count = Some(count);

    let (tx, mut rx) = mpsc::channel::<AiEvent>(256);
    let st2 = st.clone();
    let job_id = job.job_id;
    // Les morceaux de texte sont regroupés toutes les 250 ms dans le journal d'événements (SSE).
    let forward = tokio::spawn(async move {
        let mut pending = String::new();
        let mut last = tokio::time::Instant::now();
        loop {
            match tokio::time::timeout(Duration::from_millis(250), rx.recv()).await {
                Ok(Some(AiEvent::TextDelta(t))) => pending.push_str(&t),
                Ok(Some(_)) => {}
                Ok(None) => break,
                Err(_) => {}
            }
            if !pending.is_empty() && last.elapsed() >= Duration::from_millis(250) {
                let _ = crate::jobs::add_event(&st2, job_id, "delta", json!({ "text": std::mem::take(&mut pending) })).await;
                last = tokio::time::Instant::now();
            }
        }
        if !pending.is_empty() {
            let _ = crate::jobs::add_event(&st2, job_id, "delta", json!({ "text": pending })).await;
        }
    });
    let r = tokio::select! {
        r = st.ai.complete(req, Some(tx)) => r,
        _ = wait_cancelled(st, job_id) => {
            forward.abort();
            return Err(("cancelled".into(), false));
        }
    };
    let _ = forward.await;
    let resp = match r {
        Ok(r) => r,
        Err(AiError::Refused) => return Err(("not_enough_context".into(), false)),
        Err(AiError::Busy(_)) => return Err(("model_error".into(), true)),
        Err(AiError::Failed(e)) => {
            tracing::warn!(error = %e, "IA en échec");
            return Err(("model_error".into(), true));
        }
    };
    if !structured {
        return Ok(json!({ "text": resp.text() }));
    }
    let mut v = resp.json().ok_or(("model_error".to_string(), true))?;
    let note: Option<Uuid> = job.input["note_id"].as_str().and_then(|s| s.parse().ok());
    let add = job.input["add_to_note"].as_bool().unwrap_or(false);
    match kind {
        "quiz" => {
            let qs: Vec<Value> = v["questions"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|q| {
                    let n = q["choices"].as_array().map_or(0, Vec::len) as i64;
                    q["answer_index"].as_i64().is_some_and(|i| i >= 0 && i < n) && n >= 2
                })
                .take(count as usize)
                .enumerate()
                .map(|(i, mut q)| {
                    q["question_id"] = json!(format!("{}-q{}", job.job_id.simple(), i + 1));
                    q
                })
                .collect();
            if qs.is_empty() {
                return Err(("model_error".into(), true));
            }
            v = json!({ "questions": qs });
        }
        "flashcards" => {
            let cards: Vec<(String, String)> = v["cards"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .iter()
                .filter_map(|c| Some((c["front"].as_str()?.trim().to_string(), c["back"].as_str()?.trim().to_string())))
                .filter(|(f, b)| !f.is_empty() && !b.is_empty())
                .take(count as usize)
                .collect();
            if cards.is_empty() {
                return Err(("model_error".into(), true));
            }
            let name = opts["deck_name"].as_str().map(String::from).or_else(|| v["deck_name"].as_str().map(String::from)).unwrap_or_else(|| "Cartes".into());
            v = json!({ "deck_name": name, "cards": cards.iter().map(|(f, b)| json!({ "front": f, "back": b })).collect::<Vec<_>>() });
            if let (true, Some(n)) = (add, note) {
                let lang = job.input["language"].as_str().map(String::from);
                match add_deck(st, n, name, lang, CardOrigin::Generated, cards).await {
                    Ok(deck) => v["deck_id"] = json!(deck),
                    Err(e) => tracing::warn!(error = %e, "paquet non ajouté à la note"),
                }
            }
        }
        "finish_notes" => {
            if let (true, Some(n), Some(md)) = (add, note, v["markdown"].as_str()) {
                if append_text_page(st, n, md.to_string()).await.is_ok() {
                    v["added_to_note"] = json!(true);
                }
            }
        }
        _ => {}
    }
    Ok(v)
}
