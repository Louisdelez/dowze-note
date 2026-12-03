//! Module chargé à la demande des services du serveur de Dowze Note Web (`pkg-services`) :
//!
//! * **calendrier** : `nb_app::calendar::CalendarController` (nb-calendar, fuseaux chrono-tz :
//!   plusieurs centaines de Ko hors du module principal). Le contrôleur travaille sur la
//!   bibliothèque **de la page** par un magasin mandataire synchrone ([`Host`]) : chaque appel
//!   de `LibraryStore` / `NoteStore` passe par `globalThis.__dowzeNoteHost(méthode, octets)`, servi
//!   par le module principal sur son magasin (postcard aller et retour) ;
//! * **Learn et chat** : `nb_app::learn::LearnService`, transport `fetch` (corps SSE lu en flux),
//!   vues et commandes en JSON (`dowze-note-views`).
//!
//! La page appelle ces fonctions de façon synchrone une fois le module chargé ; les réponses du
//! réseau réveillent la page par `globalThis.__dowzeNoteWake()`.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use dowze_note_views as v;
use nb_app::calendar::{CalendarCommand, CalendarController};
use nb_app::learn::{HttpEvent, HttpRequest, LearnCommand, LearnKind, LearnService, LearnTransport};
use nb_app::store::{LibraryStore, NoteStore, StoreEvent, StoreResult};
use nb_app::LibraryController;
use nb_model::ids::{SiteId, Uuid};
use nb_store::{NoteFilter, NoteSort, NoteSummary, Organizer, StoreError};
use serde::de::DeserializeOwned;
use serde::Serialize;
use wasm_bindgen::prelude::*;

// ------------------------------------------------------------------ magasin mandataire

#[wasm_bindgen(inline_js = r#"
export function host_call(m, a) { return globalThis.__dowzeNoteHost(m, a); }
export function wake() { try { globalThis.__dowzeNoteWake && globalThis.__dowzeNoteWake(); } catch (_) {} }
export function http_start(id, method, url, headers, body, sse, cb) {
  const ctl = new AbortController();
  const h = {};
  for (let i = 0; i + 1 < headers.length; i += 2) h[headers[i]] = headers[i + 1];
  (async () => {
    try {
      const r = await fetch(url, { method, headers: h, body: body ?? undefined, signal: ctl.signal });
      const ct = r.headers.get("content-type") || "";
      if (sse && r.ok && ct.includes("text/event-stream") && r.body) {
        cb(id, 1, r.status, "", null, null);
        const rd = r.body.pipeThrough(new TextDecoderStream()).getReader();
        let buf = "", ev = "", data = [], lid = null;
        for (;;) {
          const { value, done } = await rd.read();
          if (done) break;
          buf += value;
          let i;
          while ((i = buf.indexOf("\n")) >= 0) {
            let line = buf.slice(0, i);
            buf = buf.slice(i + 1);
            if (line.endsWith("\r")) line = line.slice(0, -1);
            if (line === "") {
              if (data.length || ev) cb(id, 2, 0, ev || "message", data.join("\n"), lid);
              ev = ""; data = []; lid = null;
            } else if (!line.startsWith(":")) {
              const c = line.indexOf(":");
              const f = c < 0 ? line : line.slice(0, c);
              let v = c < 0 ? "" : line.slice(c + 1);
              if (v.startsWith(" ")) v = v.slice(1);
              if (f === "event") ev = v; else if (f === "data") data.push(v); else if (f === "id") lid = v;
            }
          }
        }
        cb(id, 3, 0, "", null, null);
      } else {
        cb(id, 0, r.status, "", new Uint8Array(await r.arrayBuffer()), null);
      }
    } catch (e) {
      if (!e || e.name !== "AbortError") cb(id, 4, 0, String((e && e.message) || e), null, null);
    }
  })();
  return ctl;
}
export function http_abort(ctl) { try { ctl.abort(); } catch (_) {} }
"#)]
extern "C" {
    fn host_call(m: &str, a: &[u8]) -> Vec<u8>;
    fn wake();
    fn http_start(id: f64, method: &str, url: &str, headers: js_sys::Array, body: JsValue, sse: bool, cb: &js_sys::Function) -> JsValue;
    fn http_abort(ctl: &JsValue);
}

fn call<A: Serialize, R: DeserializeOwned>(m: &str, a: &A) -> StoreResult<R> {
    let bytes = postcard::to_allocvec(a).map_err(|e| StoreError::Corrupt(e.to_string()))?;
    let out = host_call(m, &bytes);
    let r: Result<R, String> = postcard::from_bytes(&out).map_err(|e| StoreError::Corrupt(format!("{m} : {e}")))?;
    r.map_err(StoreError::Backend)
}

fn unsupported<T>(what: &'static str) -> StoreResult<T> {
    Err(StoreError::NotFound(what))
}

/// Magasin de la page vu depuis ce module (seules les opérations dont le calendrier a besoin
/// sont servies ; les autres répondent « introuvable »).
#[derive(Clone, Copy, Default)]
pub struct Host;

impl LibraryStore for Host {
    fn private_workspace(&self) -> StoreResult<Uuid> {
        call("private_workspace", &())
    }
    fn organizers(&self) -> StoreResult<Vec<Organizer>> {
        call("organizers", &())
    }
    fn put_organizer(&self, o: &Organizer) -> StoreResult<()> {
        call("put_organizer", o)
    }
    fn delete_organizer(&self, _id: Uuid, _now: i64) -> StoreResult<()> {
        unsupported("suppression de dossier")
    }
    fn notes(&self, _filter: &NoteFilter, _sort: NoteSort) -> StoreResult<Vec<NoteSummary>> {
        call("notes", &())
    }
    fn note(&self, id: Uuid) -> StoreResult<Option<NoteSummary>> {
        call("note", &id)
    }
    fn put_note(&self, n: &NoteSummary) -> StoreResult<()> {
        call("put_note", n)
    }
    fn purge_note(&self, _id: Uuid) -> StoreResult<()> {
        unsupported("purge")
    }
    fn thumbnail(&self, _id: Uuid) -> StoreResult<Option<Vec<u8>>> {
        Ok(None)
    }
    fn put_thumbnail(&self, _id: Uuid, _png: Vec<u8>, _site: SiteId, _timestamp: u32) -> StoreResult<()> {
        Ok(())
    }
    fn setting(&self, key: &str) -> StoreResult<Option<Vec<u8>>> {
        call("setting", &key)
    }
    fn set_setting(&self, key: &str, value: &[u8]) -> StoreResult<()> {
        call("set_setting", &(key, value))
    }
    fn put_asset(&self, _bytes: &[u8], _mime: &str) -> StoreResult<nb_model::ids::AssetHash> {
        unsupported("asset")
    }
    fn asset(&self, _hash: &nb_model::ids::AssetHash) -> StoreResult<Option<Vec<u8>>> {
        Ok(None)
    }
    fn copy_content(&self, _from: Uuid, _to: Uuid) -> StoreResult<()> {
        unsupported("copie")
    }
    fn announce_library_changed(&self) {
        let _: StoreResult<()> = call("announce", &());
    }
    fn poll_events(&self) -> Vec<StoreEvent> {
        Vec::new()
    }
    fn append_review(&self, _note: Uuid, _r: nb_model::study::Review) -> StoreResult<()> {
        unsupported("révision")
    }
    fn reviews(&self, _note: Uuid) -> StoreResult<Vec<nb_model::study::Review>> {
        Ok(Vec::new())
    }
    fn reset_reviews(&self, _note: Uuid, _cards: Option<Vec<nb_model::ids::EntityId>>) -> StoreResult<usize> {
        Ok(0)
    }
    fn settings_with_prefix(&self, prefix: &str) -> StoreResult<Vec<(String, Vec<u8>)>> {
        call("settings_with_prefix", &prefix)
    }
    fn delete_setting(&self, key: &str) -> StoreResult<()> {
        call("delete_setting", &key)
    }
    fn pending_ops_count(&self, _note: Uuid) -> StoreResult<usize> {
        Ok(0)
    }
    fn shared_workspaces(&self) -> StoreResult<Vec<Uuid>> {
        call("shared_workspaces", &())
    }
}

impl NoteStore for Host {
    fn open_note(&self, _id: Uuid, _site: SiteId) -> StoreResult<nb_model::note::Note> {
        unsupported("ouverture de note")
    }
    fn append_ops(&self, id: Uuid, ops: Vec<nb_model::op::Op>) -> StoreResult<usize> {
        call("append_ops", &(id, ops))
    }
    fn compact(&self, _id: Uuid, _note: &nb_model::note::Note, _now: i64) -> StoreResult<bool> {
        Ok(false)
    }
    fn allocate_site(&self) -> SiteId {
        call("allocate_site", &()).unwrap_or(SiteId(1))
    }
}

/// Langue de l'interface (celle de la page) pour les textes du calendrier et de Learn.
#[wasm_bindgen]
pub fn svc_set_locale(tag: &str) {
    nb_app::i18n::set_locale(tag);
}

/// Catalogue Fluent transmis par la page (nb-app `i18n-runtime` : aucun catalogue intégré ;
/// la page donne le texte déjà téléchargé, sans second téléchargement).
#[wasm_bindgen]
pub fn svc_add_catalog(l: &str, ns: &str, ftl: &str) -> Result<(), JsValue> {
    nb_app::i18n::add_catalog(l, ns, ftl).map_err(|e| JsValue::from_str(&format!("{e:?}")))
}

// ------------------------------------------------------------------ calendrier

thread_local! {
    static CAL: RefCell<Option<(CalendarController, LibraryController<Host>)>> = const { RefCell::new(None) };
}

fn with_cal<R>(f: impl FnOnce(&mut CalendarController, &mut LibraryController<Host>) -> R) -> Result<R, JsValue> {
    CAL.with(|c| {
        let mut c = c.borrow_mut();
        if c.is_none() {
            let lib = LibraryController::new(Host).map_err(|e| JsValue::from_str(&e.to_string()))?;
            let cal = CalendarController::load(&lib.store);
            *c = Some((cal, lib));
        }
        let (cal, lib) = c.as_mut().ok_or_else(|| JsValue::from_str("calendrier indisponible"))?;
        Ok(f(cal, lib))
    })
}

fn js_err(e: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&e.to_string())
}

/// Commande (JSON de `CalendarCommand`) → réponse (JSON de `CalendarReply`).
#[wasm_bindgen]
pub fn cal_dispatch(json: &str, now: f64) -> Result<String, JsValue> {
    let cmd: CalendarCommand = serde_json::from_str(json).map_err(js_err)?;
    let r = with_cal(|cal, lib| cal.dispatch(lib, cmd, now as i64))?;
    serde_json::to_string(&r).map_err(js_err)
}

/// Réponse HTTP d'une requête du calendrier.
#[wasm_bindgen]
pub fn cal_http(id: f64, status: u16, body: Vec<u8>, content_type: Option<String>, now: f64) -> Result<String, JsValue> {
    let r = with_cal(|cal, lib| cal.dispatch(lib, CalendarCommand::HttpResponse { id: id as u64, status, body, content_type }, now as i64))?;
    serde_json::to_string(&r).map_err(js_err)
}

/// Import de syllabus (PDF ou texte).
#[wasm_bindgen]
pub fn cal_syllabus(file_name: String, bytes: Vec<u8>, now: f64) -> Result<String, JsValue> {
    let source = nb_calendar::syllabus::ImportSource::Settings;
    let r = with_cal(|cal, lib| cal.dispatch(lib, CalendarCommand::SyllabusStart { source, file_name, bytes }, now as i64))?;
    serde_json::to_string(&r).map_err(js_err)
}

/// Vue (JSON de `CalendarView`), requêtes à exécuter et avis.
#[wasm_bindgen]
pub fn cal_view(now: f64) -> Result<String, JsValue> {
    let v = with_cal(|cal, _| cal.view(now as i64))?;
    serde_json::to_string(&v).map_err(js_err)
}

#[wasm_bindgen]
pub fn cal_revision() -> Result<f64, JsValue> {
    with_cal(|cal, _| cal.revision as f64)
}

#[wasm_bindgen]
pub fn cal_requests() -> Result<String, JsValue> {
    let r = with_cal(|cal, _| cal.take_requests())?;
    serde_json::to_string(&r).map_err(js_err)
}

#[wasm_bindgen]
pub fn cal_notices() -> Result<String, JsValue> {
    let r = with_cal(|cal, _| cal.take_notices())?;
    serde_json::to_string(&r).map_err(js_err)
}

#[wasm_bindgen]
pub fn cal_export_ics(course_id: &str) -> Result<Option<String>, JsValue> {
    with_cal(|cal, _| cal.export_course_ics(course_id))
}

// ------------------------------------------------------------------ Learn : transport

type Events = BTreeMap<u64, Vec<HttpEvent>>;

thread_local! {
    static NEXT: Cell<u64> = const { Cell::new(1) };
    static EVENTS: RefCell<Events> = const { RefCell::new(BTreeMap::new()) };
    static CONTROLLERS: RefCell<BTreeMap<u64, JsValue>> = const { RefCell::new(BTreeMap::new()) };
    static CALLBACK: js_sys::Function = {
        let f = Closure::<dyn Fn(f64, u32, u16, String, JsValue, Option<String>)>::new(on_event);
        let r = f.as_ref().clone().into();
        f.forget();
        r
    };
    static LEARN: RefCell<Option<LearnService>> = const { RefCell::new(None) };
}

fn on_event(id: f64, kind: u32, status: u16, text: String, data: JsValue, last_id: Option<String>) {
    let id = id as u64;
    let ev = match kind {
        0 => HttpEvent::Response { status, body: js_sys::Uint8Array::new(&data).to_vec() },
        1 => HttpEvent::SseOpen { status },
        2 => HttpEvent::Sse { event: text, data: data.as_string().unwrap_or_default(), id: last_id },
        3 => HttpEvent::SseEnd,
        _ => HttpEvent::Failed(text),
    };
    if ev.is_final() {
        CONTROLLERS.with(|c| c.borrow_mut().remove(&id));
    }
    EVENTS.with(|e| e.borrow_mut().entry(id).or_default().push(ev));
    wake();
}

#[derive(Default)]
struct Fetch {
    ids: Vec<u64>,
}

impl LearnTransport for Fetch {
    fn start(&mut self, req: HttpRequest) -> u64 {
        let id = NEXT.with(|n| {
            let v = n.get();
            n.set(v + 1);
            v
        });
        let headers = js_sys::Array::new();
        for (k, v) in &req.headers {
            headers.push(&k.into());
            headers.push(&v.into());
        }
        let body = req.body.as_deref().map(|b| JsValue::from(js_sys::Uint8Array::from(b))).unwrap_or(JsValue::NULL);
        let ctl = CALLBACK.with(|cb| http_start(id as f64, &req.method, &req.url, headers, body, req.sse, cb));
        CONTROLLERS.with(|c| c.borrow_mut().insert(id, ctl));
        self.ids.push(id);
        id
    }
    fn poll(&mut self) -> Vec<(u64, HttpEvent)> {
        let mut out = Vec::new();
        EVENTS.with(|e| {
            let mut e = e.borrow_mut();
            for id in &self.ids {
                if let Some(v) = e.remove(id) {
                    out.extend(v.into_iter().map(|x| (*id, x)));
                }
            }
        });
        let done: Vec<u64> = out.iter().filter(|(_, e)| e.is_final()).map(|(i, _)| *i).collect();
        self.ids.retain(|i| !done.contains(i));
        out
    }
    fn cancel(&mut self, id: u64) {
        if let Some(c) = CONTROLLERS.with(|c| c.borrow_mut().remove(&id)) {
            http_abort(&c);
        }
        EVENTS.with(|e| e.borrow_mut().remove(&id));
        self.ids.retain(|i| *i != id);
    }
}

fn with_learn<R>(f: impl FnOnce(&mut LearnService) -> R) -> R {
    LEARN.with(|l| {
        let mut l = l.borrow_mut();
        let s = l.get_or_insert_with(|| {
            let mut s = LearnService::default();
            s.set_transport(Box::<Fetch>::default());
            s.set_client_header("web/0.1.0 (1)");
            s
        });
        f(s)
    })
}

// ------------------------------------------------------------------ Learn : vues

fn err_v(e: &nb_app::learn::LearnError) -> v::ErrorV {
    v::ErrorV { code: e.code.clone(), title: e.title.clone(), detail: e.detail.clone(), upgrade: e.upgrade }
}

fn state_name<T: std::fmt::Debug>(s: T) -> String {
    let d = format!("{s:?}");
    let mut out = String::new();
    for (i, c) in d.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn view(r: nb_app::learn::LearnRecord) -> v::LearnView {
    v::LearnView {
        enabled: r.enabled,
        badge: r.quota.as_ref().map(|q| q.badge.clone()).filter(|b| !b.is_empty()),
        jobs: r
            .jobs
            .into_iter()
            .map(|j| v::JobV {
                kind: j.kind.map(|k| k.api().to_string()).unwrap_or_default(),
                state: state_name(j.state),
                status: j.status,
                partial: j.partial,
                display: j.display,
                key_points: j.key_points,
                action_items: j.action_items,
                questions: j.questions.into_iter().map(|q| v::QuestionV { question: q.question, choices: q.choices }).collect(),
                deck_name: j.deck_name,
                card_count: j.card_count,
                deck_added: j.deck_added,
                error: j.error.as_ref().map(err_v),
                can_insert: j.can_insert,
            })
            .collect(),
        quiz: r.quiz.map(|q| v::QuizV {
            index: q.index,
            total: q.total,
            question: q.question,
            choices: q.choices,
            chosen: q.chosen,
            answer: q.answer,
            explanation: q.explanation,
            extra_explanation: q.extra_explanation,
            explaining: q.explaining,
            correct: q.correct,
            incorrect: q.incorrect,
            skipped: q.skipped,
            finished: q.finished,
            score_percent: q.score_percent,
        }),
        chat: v::ChatV {
            thread_id: r.chat.thread_id,
            note_id: r.chat.note_id,
            messages: r
                .chat
                .messages
                .into_iter()
                .map(|m| v::MessageV {
                    role: m.role,
                    text: m.text,
                    tools: m.tools.into_iter().map(|t| v::ToolV { id: t.id, tool: t.tool, state: state_name(t.state), prompt: t.prompt, outcome: t.outcome }).collect(),
                    citations: m.citations,
                    searched: m.searched,
                    streaming: m.streaming,
                    error: m.error.as_ref().map(err_v),
                })
                .collect(),
            status: state_name(r.chat.status),
            status_text: r.chat.status_text,
            error: r.chat.error.as_ref().map(err_v),
            quota_blocked: r.chat.quota_blocked,
            can_send: r.chat.can_send,
        },
        threads: r.threads.into_iter().map(|t| v::ThreadV { thread_id: t.thread_id, title: t.title }).collect(),
    }
}

fn kind(s: &str) -> LearnKind {
    LearnKind::from_api(s).unwrap_or(LearnKind::Summary)
}

// ------------------------------------------------------------------ Learn : fonctions

/// Serveur (adresse de la synchronisation ou HTTP) et jeton.
#[wasm_bindgen]
pub fn learn_configure(url: &str, token: &str) {
    with_learn(|s| s.configure(url, token));
}

/// Commande (JSON de `dowze_note_views::LearnCmd`) → erreur éventuelle (JSON de `ErrorV`) ou vide.
#[wasm_bindgen]
pub fn learn_command(json: &str, now: f64) -> Result<String, JsValue> {
    let c: v::LearnCmd = serde_json::from_str(json).map_err(js_err)?;
    let cmd = match c {
        v::LearnCmd::Refresh => LearnCommand::Refresh,
        v::LearnCmd::CancelJob { note_id, kind: k } => LearnCommand::CancelJob { note_id, kind: kind(&k) },
        v::LearnCmd::QuizStart { note_id } => LearnCommand::QuizStart { note_id },
        v::LearnCmd::QuizAnswer { choice } => LearnCommand::QuizAnswer { choice },
        v::LearnCmd::QuizSkip => LearnCommand::QuizSkip,
        v::LearnCmd::QuizPrevious => LearnCommand::QuizPrevious,
        v::LearnCmd::QuizNext => LearnCommand::QuizNext,
        v::LearnCmd::QuizExplain => LearnCommand::QuizExplain,
        v::LearnCmd::QuizRestart => LearnCommand::QuizRestart,
        v::LearnCmd::QuizClose => LearnCommand::QuizClose,
        v::LearnCmd::ChatOpen { note_id } => LearnCommand::ChatOpen { note_id },
        v::LearnCmd::ChatThreads => LearnCommand::ChatThreads,
        v::LearnCmd::ChatSelect { thread_id } => LearnCommand::ChatSelect { thread_id },
        v::LearnCmd::ChatSend { text } => LearnCommand::ChatSend { text, selection: None },
        v::LearnCmd::ChatAnswerTool { tool_call_id, approve } => LearnCommand::ChatAnswerTool { tool_call_id, approve },
        v::LearnCmd::ChatToolResult { tool_call_id, ok, text } => LearnCommand::ChatToolResult { tool_call_id, ok, text },
        v::LearnCmd::ChatCancel => LearnCommand::ChatCancel,
        v::LearnCmd::ChatRetry => LearnCommand::ChatRetry,
    };
    let r = with_learn(|s| s.command(cmd, now as i64));
    Ok(match r {
        nb_app::learn::LearnReply::Error(e) => serde_json::to_string(&err_v(&e)).map_err(js_err)?,
        _ => String::new(),
    })
}

/// Lance une tâche (contexte local : empreinte et mots du texte de la note, calculés par la page).
#[wasm_bindgen]
pub fn learn_start_job(note_id: &str, kind_api: &str, length: Option<String>, count: Option<u32>, fingerprint: Option<String>, words: u32) -> Result<String, JsValue> {
    let ctx = nb_app::learn::JobContext { fingerprint: fingerprint.and_then(|f| f.parse().ok()), words: words as usize };
    let opts = nb_app::learn::JobOptions { length, count, difficulty: None, language: None };
    Ok(match with_learn(|s| s.start_job(note_id, kind(kind_api), opts, ctx)) {
        Ok(()) => String::new(),
        Err(e) => serde_json::to_string(&err_v(&e)).map_err(js_err)?,
    })
}

/// Résultat à insérer : `[markdown, empreinte|null]` (JSON) ou vide.
#[wasm_bindgen]
pub fn learn_result(note_id: &str, kind_api: &str) -> String {
    with_learn(|s| s.result_markdown(note_id, kind(kind_api))).map(|(md, fp)| serde_json::json!([md, fp.map(|f| f.to_string())]).to_string()).unwrap_or_default()
}

/// Horloge : vrai si la vue a changé.
#[wasm_bindgen]
pub fn learn_tick(now: f64) -> bool {
    with_learn(|s| s.tick(now as i64))
}

#[wasm_bindgen]
pub fn learn_busy() -> bool {
    with_learn(|s| s.busy())
}

/// Vue (JSON de `dowze_note_views::LearnView`) pour la note `note_id`.
#[wasm_bindgen]
pub fn learn_view(note_id: Option<String>) -> Result<String, JsValue> {
    let r = with_learn(|s| s.record(note_id.as_deref()));
    serde_json::to_string(&view(r)).map_err(js_err)
}

/// Actions (JSON de `Vec<dowze_note_views::ActionV>`) et toasts (JSON de `Vec<String>`).
#[wasm_bindgen]
pub fn learn_actions() -> Result<String, JsValue> {
    let a: Vec<v::ActionV> = with_learn(|s| s.take_actions())
        .into_iter()
        .map(|a| match a {
            nb_app::learn::LearnAction::RunTool { tool_call_id, tool, note_id } => v::ActionV::RunTool { tool_call_id, tool, note_id },
            nb_app::learn::LearnAction::OpenUrl { url } => v::ActionV::OpenUrl { url },
            nb_app::learn::LearnAction::PdfReady { file_name, bytes, .. } => v::ActionV::PdfReady { file_name, bytes },
            nb_app::learn::LearnAction::NoteCreated { title, .. } => v::ActionV::NoteCreated { title },
        })
        .collect();
    serde_json::to_string(&a).map_err(js_err)
}

#[wasm_bindgen]
pub fn learn_notices() -> Result<String, JsValue> {
    let n: Vec<String> = with_learn(|s| s.take_notices()).into_iter().map(|n| n.text).collect();
    serde_json::to_string(&n).map_err(js_err)
}
