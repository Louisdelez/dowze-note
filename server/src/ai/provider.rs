//! Fournisseurs de modèle derrière [`AiProvider`].
//!
//! * [`AnthropicProvider`] : API Messages en HTTP brut, flux SSE, sorties structurées
//!   (`output_config.format` avec schéma JSON) et outils stricts (`strict: true`). La clé
//!   vient uniquement de `ANTHROPIC_API_KEY`. Modèles : `claude-sonnet-5-5` pour la qualité,
//!   `claude-haiku-5-5` pour les tâches légères. Aucun repli côté serveur (`fallbacks`) : la
//!   spécification ne le demande pas, un refus est rendu au client.
//! * [`MockProvider`] : réponses déterministes ou scénarisées, sans réseau (tests, démo).
//!
//! Les blocs de contenu de l'assistant (texte, `tool_use`, `thinking` avec signature) sont
//! reconstitués depuis le flux et conservés tels quels pour être renvoyés au tour suivant.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use futures::StreamExt;
use parking_lot::Mutex;
use serde_json::{json, Value};
use tokio::sync::mpsc;

/// Palier de modèle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// Qualité (`claude-sonnet-5-5`).
    Main,
    /// Tâches légères (`claude-haiku-5-5`).
    Cheap,
}

/// Outil proposé au modèle.
#[derive(Clone, Debug)]
pub struct ToolSpec {
    /// Nom.
    pub name: String,
    /// Description.
    pub description: String,
    /// Schéma JSON des arguments (`additionalProperties: false`).
    pub input_schema: Value,
}

/// Requête au modèle.
#[derive(Clone, Debug)]
pub struct AiRequest {
    /// Tâche (journaux, fournisseur factice).
    pub task: String,
    /// Palier.
    pub tier: Tier,
    /// Consignes système.
    pub system: String,
    /// Messages au format de l'API (`{role, content}`), en commençant par `user`.
    pub messages: Vec<Value>,
    /// Outils.
    pub tools: Vec<ToolSpec>,
    /// Sortie JSON contrainte par ce schéma.
    pub json_schema: Option<Value>,
    /// Plafond de sortie.
    pub max_tokens: u32,
    /// Nombre d'éléments demandés (indication pour le fournisseur factice ; déjà dans la consigne).
    pub item_count: Option<u32>,
}

impl AiRequest {
    /// Requête simple : un message utilisateur.
    pub fn simple(task: &str, tier: Tier, system: String, user: String, max_tokens: u32) -> Self {
        AiRequest {
            task: task.into(),
            tier,
            system,
            messages: vec![json!({ "role": "user", "content": user })],
            tools: Vec::new(),
            json_schema: None,
            max_tokens,
            item_count: None,
        }
    }
}

/// Événement de flux.
#[derive(Clone, Debug, PartialEq)]
pub enum AiEvent {
    /// Morceau de texte.
    TextDelta(String),
    /// Appel d'outil complet.
    ToolUse {
        /// Identifiant.
        id: String,
        /// Outil.
        name: String,
        /// Arguments.
        input: Value,
    },
}

/// Réponse complète.
#[derive(Clone, Debug, Default)]
pub struct AiResponse {
    /// Blocs de contenu de l'assistant, à renvoyer tels quels.
    pub content: Vec<Value>,
    /// Motif d'arrêt (`end_turn`, `tool_use`, `max_tokens`…).
    pub stop_reason: String,
}

impl AiResponse {
    /// Texte concaténé des blocs `text`.
    pub fn text(&self) -> String {
        self.content.iter().filter(|b| b["type"] == "text").filter_map(|b| b["text"].as_str()).collect::<Vec<_>>().join("")
    }
    /// Appels d'outils `(id, nom, arguments)`.
    pub fn tool_uses(&self) -> Vec<(String, String, Value)> {
        self.content
            .iter()
            .filter(|b| b["type"] == "tool_use")
            .map(|b| (b["id"].as_str().unwrap_or("").to_string(), b["name"].as_str().unwrap_or("").to_string(), b["input"].clone()))
            .collect()
    }
    /// Sortie structurée (premier objet JSON du texte).
    pub fn json(&self) -> Option<Value> {
        let t = self.text();
        serde_json::from_str(&t).ok().or_else(|| {
            let s = t.find('{')?;
            let e = t.rfind('}')?;
            serde_json::from_str(&t[s..=e]).ok()
        })
    }
}

/// Erreur du fournisseur.
#[derive(Debug)]
pub enum AiError {
    /// Refus du modèle (`stop_reason: refusal`).
    Refused,
    /// Limité ou surchargé (réessayable).
    Busy(String),
    /// Autre erreur.
    Failed(String),
}

/// Fournisseur de modèle.
#[async_trait]
pub trait AiProvider: Send + Sync + 'static {
    /// Complète ; envoie les événements au fil de l'eau si `events` est fourni. Abandonner le
    /// futur interrompt la génération (annulation).
    async fn complete(&self, req: AiRequest, events: Option<mpsc::Sender<AiEvent>>) -> Result<AiResponse, AiError>;
    /// Nom (journaux).
    fn name(&self) -> &'static str;
}

// ---------------------------------------------------------------------------------------------
// Anthropic

/// API Messages d'Anthropic.
pub struct AnthropicProvider {
    http: reqwest::Client,
    key: String,
    base: String,
    model: String,
    cheap_model: String,
}

impl AnthropicProvider {
    /// Nouveau fournisseur (clé lue dans l'environnement par l'appelant).
    pub fn new(http: reqwest::Client, key: String, base: String, model: String, cheap_model: String) -> Self {
        AnthropicProvider { http, key, base, model, cheap_model }
    }

    /// Corps de requête (visible pour les tests de forme).
    pub fn body(&self, req: &AiRequest) -> Value {
        let model = if req.tier == Tier::Main { &self.model } else { &self.cheap_model };
        let mut output_config = json!({ "effort": if req.tier == Tier::Main { "medium" } else { "low" } });
        if let Some(schema) = &req.json_schema {
            output_config["format"] = json!({ "type": "json_schema", "schema": schema });
        }
        let mut body = json!({
            "model": model, "max_tokens": req.max_tokens, "system": req.system, "messages": req.messages,
            "stream": true, "output_config": output_config,
        });
        if !req.tools.is_empty() {
            body["tools"] = Value::Array(
                req.tools
                    .iter()
                    .map(|t| json!({ "name": t.name, "description": t.description, "input_schema": t.input_schema, "strict": true }))
                    .collect(),
            );
            body["tool_choice"] = json!({ "type": "auto" });
        }
        body
    }
}

/// Reconstitue les blocs de contenu d'un flux SSE de l'API Messages.
#[derive(Default)]
pub struct StreamAssembler {
    blocks: Vec<Value>,
    partial_json: Vec<String>,
    /// Motif d'arrêt.
    pub stop_reason: Option<String>,
}

impl StreamAssembler {
    /// Traite un événement ; renvoie les événements à transmettre.
    pub fn on_event(&mut self, v: &Value) -> Result<Vec<AiEvent>, AiError> {
        let mut out = Vec::new();
        match v["type"].as_str() {
            Some("content_block_start") => {
                let i = v["index"].as_u64().unwrap_or(self.blocks.len() as u64) as usize;
                while self.blocks.len() <= i {
                    self.blocks.push(Value::Null);
                    self.partial_json.push(String::new());
                }
                self.blocks[i] = v["content_block"].clone();
            }
            Some("content_block_delta") => {
                let i = v["index"].as_u64().unwrap_or(0) as usize;
                let Some(b) = self.blocks.get_mut(i) else { return Ok(out) };
                let d = &v["delta"];
                match d["type"].as_str() {
                    Some("text_delta") => {
                        let t = d["text"].as_str().unwrap_or("");
                        let cur = b["text"].as_str().unwrap_or("").to_string();
                        b["text"] = Value::String(cur + t);
                        out.push(AiEvent::TextDelta(t.to_string()));
                    }
                    Some("input_json_delta") => self.partial_json[i].push_str(d["partial_json"].as_str().unwrap_or("")),
                    Some("thinking_delta") => {
                        let cur = b["thinking"].as_str().unwrap_or("").to_string();
                        b["thinking"] = Value::String(cur + d["thinking"].as_str().unwrap_or(""));
                    }
                    Some("signature_delta") => b["signature"] = d["signature"].clone(),
                    _ => {}
                }
            }
            Some("content_block_stop") => {
                let i = v["index"].as_u64().unwrap_or(0) as usize;
                if let Some(b) = self.blocks.get_mut(i) {
                    if b["type"] == "tool_use" {
                        let raw = std::mem::take(&mut self.partial_json[i]);
                        let input = if raw.trim().is_empty() { json!({}) } else { serde_json::from_str(&raw).map_err(|e| AiError::Failed(format!("arguments d'outil illisibles : {e}")))? };
                        b["input"] = input.clone();
                        out.push(AiEvent::ToolUse { id: b["id"].as_str().unwrap_or("").into(), name: b["name"].as_str().unwrap_or("").into(), input });
                    }
                }
            }
            Some("message_delta") => {
                if let Some(r) = v["delta"]["stop_reason"].as_str() {
                    self.stop_reason = Some(r.to_string());
                }
            }
            Some("error") => {
                let ty = v["error"]["type"].as_str().unwrap_or("error");
                return Err(if matches!(ty, "overloaded_error" | "rate_limit_error" | "api_error") { AiError::Busy(ty.into()) } else { AiError::Failed(ty.into()) });
            }
            _ => {}
        }
        Ok(out)
    }

    /// Réponse finale.
    pub fn finish(self) -> Result<AiResponse, AiError> {
        let stop = self.stop_reason.unwrap_or_else(|| "end_turn".into());
        if stop == "refusal" {
            return Err(AiError::Refused);
        }
        Ok(AiResponse { content: self.blocks.into_iter().filter(|b| !b.is_null()).collect(), stop_reason: stop })
    }
}

#[async_trait]
impl AiProvider for AnthropicProvider {
    async fn complete(&self, req: AiRequest, events: Option<mpsc::Sender<AiEvent>>) -> Result<AiResponse, AiError> {
        let body = self.body(&req);
        let resp = self
            .http
            .post(format!("{}/v1/messages", self.base.trim_end_matches('/')))
            .header("x-api-key", &self.key)
            .header("anthropic-version", "2026-10-21")
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| AiError::Busy(e.to_string()))?;
        let status = resp.status();
        if status.as_u16() == 429 || status.as_u16() == 529 || status.is_server_error() {
            return Err(AiError::Busy(format!("HTTP {status}")));
        }
        if !status.is_success() {
            let t = resp.text().await.unwrap_or_default();
            return Err(AiError::Failed(format!("HTTP {status}: {}", t.chars().take(300).collect::<String>())));
        }
        let mut stream = resp.bytes_stream();
        let mut buf = String::new();
        let mut asm = StreamAssembler::default();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| AiError::Busy(e.to_string()))?;
            buf.push_str(&String::from_utf8_lossy(&chunk));
            while let Some(pos) = buf.find("\n\n") {
                let event: String = buf.drain(..pos + 2).collect();
                let data: String = event.lines().filter_map(|l| l.strip_prefix("data:")).map(str::trim).collect::<Vec<_>>().join("");
                let Ok(v) = serde_json::from_str::<Value>(&data) else { continue };
                for e in asm.on_event(&v)? {
                    if let Some(tx) = &events {
                        let _ = tx.send(e).await;
                    }
                }
            }
        }
        asm.finish()
    }

    fn name(&self) -> &'static str {
        "anthropic"
    }
}

// ---------------------------------------------------------------------------------------------
// Fournisseur factice

/// Réponse scénarisée.
#[derive(Clone, Debug)]
pub enum MockReply {
    /// Texte.
    Text(String),
    /// Texte facultatif puis appel d'outil.
    ToolUse {
        /// Texte avant l'appel.
        text: String,
        /// Outil.
        name: String,
        /// Arguments.
        input: Value,
    },
    /// Texte envoyé morceau par morceau avec une pause (annulation).
    Slow {
        /// Morceaux.
        chunks: Vec<String>,
        /// Pause entre deux morceaux.
        delay_ms: u64,
    },
    /// Erreur.
    Fail(String),
}

/// Fournisseur sans réseau : réponses scénarisées (file) sinon déterministes selon la tâche.
#[derive(Default)]
pub struct MockProvider {
    script: Mutex<VecDeque<MockReply>>,
    /// Requêtes reçues (vérifications des tests).
    pub requests: Mutex<Vec<AiRequest>>,
    /// Générations interrompues (futur abandonné avant la fin).
    pub aborted: AtomicU64,
    /// Générations terminées.
    pub completed: AtomicU64,
    ids: AtomicU64,
}

impl MockProvider {
    /// Ajoute des réponses scénarisées (consommées dans l'ordre).
    pub fn push(&self, replies: impl IntoIterator<Item = MockReply>) {
        self.script.lock().extend(replies);
    }

    fn default_reply(&self, req: &AiRequest) -> MockReply {
        let input: String = req
            .messages
            .iter()
            .rev()
            .find(|m| m["role"] == "user")
            .map(|m| match &m["content"] {
                Value::String(s) => s.clone(),
                Value::Array(a) => a.iter().filter_map(|b| b["text"].as_str().or(b["content"].as_str())).collect::<Vec<_>>().join(" "),
                _ => String::new(),
            })
            .unwrap_or_default();
        let words: Vec<String> = input
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.chars().count() > 4)
            .map(String::from)
            .collect();
        let pick = |i: usize| words.get(i % words.len().max(1)).cloned().unwrap_or_else(|| "notion".into());
        let n = req.item_count.unwrap_or(3) as usize;
        let text = match req.task.as_str() {
            "summary" => json!({ "summary_markdown": format!("## Résumé\n\n{}", input.chars().take(200).collect::<String>()),
                "key_points": [pick(0), pick(1)], "action_items": [format!("Revoir {}", pick(2))] })
            .to_string(),
            "quiz" => json!({ "questions": (0..n).map(|i| json!({
                "question": format!("Que désigne « {} » ?", pick(i)), "choices": [pick(i), pick(i + 1), pick(i + 2), "aucune"],
                "answer_index": 0, "explanation": format!("« {} » est défini dans la note.", pick(i)), "difficulty": "medium" })).collect::<Vec<_>>() })
            .to_string(),
            "flashcards" => json!({ "deck_name": "Cartes générées", "cards": (0..n).map(|i| json!({
                "front": pick(i), "back": format!("Définition de {}", pick(i)) })).collect::<Vec<_>>() })
            .to_string(),
            "fill_in_blanks" => json!({ "items": (0..n).map(|i| json!({ "text_with_blank": format!("Le mot ___ apparaît : {}", pick(i)), "answer": pick(i) })).collect::<Vec<_>>() }).to_string(),
            "finish_notes" => json!({ "markdown": format!("# Notes complétées\n\n**{}**\n\nComplément tiré de la transcription.", pick(0)) }).to_string(),
            "syllabus_to_calendar" => json!({ "events": [] }).to_string(),
            "key_points" | "action_items" => format!("- {}\n- {}", pick(0), pick(1)),
            _ => format!("Réponse de démonstration : {}", input.chars().take(160).collect::<String>()),
        };
        MockReply::Text(text)
    }
}

struct AbortGuard<'a> {
    p: &'a MockProvider,
    done: bool,
}

impl Drop for AbortGuard<'_> {
    fn drop(&mut self) {
        if self.done {
            self.p.completed.fetch_add(1, Ordering::SeqCst);
        } else {
            self.p.aborted.fetch_add(1, Ordering::SeqCst);
        }
    }
}

#[async_trait]
impl AiProvider for MockProvider {
    async fn complete(&self, req: AiRequest, events: Option<mpsc::Sender<AiEvent>>) -> Result<AiResponse, AiError> {
        let mut guard = AbortGuard { p: self, done: false };
        self.requests.lock().push(req.clone());
        let reply = self.script.lock().pop_front().unwrap_or_else(|| self.default_reply(&req));
        let send = |e: AiEvent| {
            let tx = events.clone();
            async move {
                if let Some(tx) = tx {
                    let _ = tx.send(e).await;
                }
            }
        };
        let r = match reply {
            MockReply::Text(t) => {
                let mid = t.char_indices().nth(t.chars().count() / 2).map(|(i, _)| i).unwrap_or(0);
                send(AiEvent::TextDelta(t[..mid].to_string())).await;
                send(AiEvent::TextDelta(t[mid..].to_string())).await;
                AiResponse { content: vec![json!({ "type": "text", "text": t })], stop_reason: "end_turn".into() }
            }
            MockReply::ToolUse { text, name, input } => {
                let id = format!("toolu_mock_{}", self.ids.fetch_add(1, Ordering::SeqCst));
                let mut content = Vec::new();
                if !text.is_empty() {
                    send(AiEvent::TextDelta(text.clone())).await;
                    content.push(json!({ "type": "text", "text": text }));
                }
                send(AiEvent::ToolUse { id: id.clone(), name: name.clone(), input: input.clone() }).await;
                content.push(json!({ "type": "tool_use", "id": id, "name": name, "input": input }));
                AiResponse { content, stop_reason: "tool_use".into() }
            }
            MockReply::Slow { chunks, delay_ms } => {
                let mut text = String::new();
                for c in chunks {
                    send(AiEvent::TextDelta(c.clone())).await;
                    text.push_str(&c);
                    tokio::time::sleep(Duration::from_millis(delay_ms)).await;
                }
                AiResponse { content: vec![json!({ "type": "text", "text": text })], stop_reason: "end_turn".into() }
            }
            MockReply::Fail(e) => {
                guard.done = true;
                return Err(AiError::Busy(e));
            }
        };
        guard.done = true;
        Ok(r)
    }

    fn name(&self) -> &'static str {
        "mock"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembles_text_tool_use_and_thinking_from_sse_events() {
        let mut a = StreamAssembler::default();
        let evs = [
            json!({ "type": "content_block_start", "index": 0, "content_block": { "type": "thinking", "thinking": "" } }),
            json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "thinking_delta", "thinking": "je " } }),
            json!({ "type": "content_block_delta", "index": 0, "delta": { "type": "signature_delta", "signature": "sig" } }),
            json!({ "type": "content_block_stop", "index": 0 }),
            json!({ "type": "content_block_start", "index": 1, "content_block": { "type": "text", "text": "" } }),
            json!({ "type": "content_block_delta", "index": 1, "delta": { "type": "text_delta", "text": "Bon" } }),
            json!({ "type": "content_block_delta", "index": 1, "delta": { "type": "text_delta", "text": "jour" } }),
            json!({ "type": "content_block_stop", "index": 1 }),
            json!({ "type": "content_block_start", "index": 2, "content_block": { "type": "tool_use", "id": "t1", "name": "read_note", "input": {} } }),
            json!({ "type": "content_block_delta", "index": 2, "delta": { "type": "input_json_delta", "partial_json": "{\"note_id\":" } }),
            json!({ "type": "content_block_delta", "index": 2, "delta": { "type": "input_json_delta", "partial_json": "\"x\"}" } }),
            json!({ "type": "content_block_stop", "index": 2 }),
            json!({ "type": "message_delta", "delta": { "stop_reason": "tool_use" } }),
        ];
        let mut out = Vec::new();
        for e in &evs {
            out.extend(a.on_event(e).unwrap());
        }
        assert_eq!(out[0], AiEvent::TextDelta("Bon".into()));
        assert!(matches!(&out[2], AiEvent::ToolUse { name, input, .. } if name == "read_note" && input["note_id"] == "x"));
        let r = a.finish().unwrap();
        assert_eq!(r.text(), "Bonjour");
        assert_eq!(r.content[0]["signature"], "sig");
        assert_eq!(r.stop_reason, "tool_use");
        let mut refusal = StreamAssembler::default();
        refusal.on_event(&json!({ "type": "message_delta", "delta": { "stop_reason": "refusal" } })).unwrap();
        assert!(matches!(refusal.finish(), Err(AiError::Refused)));
    }

    #[test]
    fn anthropic_body_uses_structured_output_strict_tools_and_no_fallback() {
        let p = AnthropicProvider::new(reqwest::Client::new(), "k".into(), "http://x".into(), "claude-sonnet-5-5".into(), "claude-haiku-5-5".into());
        let mut r = AiRequest::simple("quiz", Tier::Main, "s".into(), "u".into(), 100);
        r.json_schema = Some(json!({ "type": "object" }));
        r.tools = vec![ToolSpec { name: "t".into(), description: "d".into(), input_schema: json!({ "type": "object" }) }];
        let b = p.body(&r);
        assert_eq!(b["model"], "claude-sonnet-5-5");
        assert_eq!(b["output_config"]["format"]["type"], "json_schema");
        assert_eq!(b["tools"][0]["strict"], true);
        assert!(b.get("fallbacks").is_none());
        r.tier = Tier::Cheap;
        assert_eq!(p.body(&r)["model"], "claude-haiku-5-5");
    }
}
