//! Learn et Chat (`nb_app::learn`, écrans 24, 25, 28 et 53) : panneau latéral de l'éditeur.
//!
//! * **Synthèse** : synthèse, points clés, actions, « Compléter mes notes » (`POST /v1/ai/jobs`
//!   puis flux SSE), insertion du résultat en bloc de texte en une étape d'annulation ;
//! * **Quiz** : génération, séance (choix, passer, précédent, « Explique-moi », score) ;
//! * **Fiches** : générées par le serveur dans les paquets d'étude de la note (arrivent par la
//!   synchronisation, visibles dans « Cartes d'étude ») ;
//! * **Chat** sur la note ou toute la bibliothèque : réponses en flux, outils soumis à accord
//!   (accepter / refuser ; ceux de la coquille — ouvrir une note, enregistrer, ouvrir Learn —
//!   exécutés ici puis leur résultat renvoyé), fils de discussion, annulation, nouvel essai.
//!
//! Le service (`LearnService`, son transport `fetch` et son flux SSE) vit dans le module chargé
//! à la demande [`crate::services`] ; la page garde l'insertion dans la note
//! (`nb_app::learn::insert_markdown`, une étape d'annulation) et l'empreinte du texte.

use std::cell::{Cell, RefCell};

use dioxus::prelude::*;
use dowze_note_views::{ActionV, ErrorV, JobV, LearnCmd, LearnView};
use nb_app::billing::Gate;
use wasm_bindgen::JsValue;

use crate::core::{self, with};
use crate::ui::{use_rev, Icon};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Summary,
    Quiz,
    Cards,
    Chat,
}

thread_local! {
    static OPEN: Cell<bool> = const { Cell::new(false) };
    static TAB: Cell<Tab> = const { Cell::new(Tab::Summary) };
    static LAST: RefCell<Option<LearnView>> = const { RefCell::new(None) };
    static CONFIG: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
    static TIMER: Cell<bool> = const { Cell::new(false) };
}

fn note_id() -> Option<String> {
    core::try_with(|c| c.session.as_ref().map(|s| nb_app::types::id_of(s.ed.note_id))).flatten()
}

fn now() -> JsValue {
    JsValue::from_f64(nb_app::now_ms() as f64)
}

/// Serveur changé (compte, réglages de la synchronisation) : retenu, transmis au module.
pub fn configure(url: &str, token: &str) {
    CONFIG.with(|c| *c.borrow_mut() = Some((url.to_string(), token.to_string())));
    if crate::services::ready() {
        push_config();
        refresh_quota();
    }
}

fn push_config() {
    let cfg = CONFIG.with(|c| c.borrow().clone()).or_else(|| {
        let url = crate::engines::sync_record().map(|r| r.url).unwrap_or_default();
        Some((url, crate::engines::sync_token())).filter(|(u, _)| !u.is_empty())
    });
    if let Some((u, t)) = cfg {
        let _ = crate::services::call("learn_configure", &[JsValue::from_str(&u), JsValue::from_str(&t)]);
    }
}

fn refresh_quota() {
    let _ = crate::services::call_str("learn_command", &[JsValue::from_str(&serde_json::to_string(&LearnCmd::Refresh).unwrap_or_default()), now()]);
}

/// Démarrage : réveil par les réponses du réseau.
pub fn install() {
    crate::services::on_wake(tick);
}

fn start_service() {
    push_config();
    if !TIMER.with(|t| t.replace(true)) {
        crate::util::set_interval(500, || {
            if crate::services::call("learn_busy", &[]).ok().and_then(|v| v.as_bool()).unwrap_or(false) {
                tick();
            }
        });
    }
}

fn reload_view() {
    let v = crate::services::call_str("learn_view", &[note_id().map(JsValue::from).unwrap_or(JsValue::NULL)]).ok().and_then(|s| serde_json::from_str::<LearnView>(&s).ok());
    LAST.with(|l| *l.borrow_mut() = v);
}

fn tick() {
    if !crate::services::ready() {
        return;
    }
    let changed = crate::services::call("learn_tick", &[now()]).ok().and_then(|v| v.as_bool()).unwrap_or(false);
    let actions: Vec<ActionV> = crate::services::call_str("learn_actions", &[]).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let notices: Vec<String> = crate::services::call_str("learn_notices", &[]).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    for n in notices {
        core::toast(n);
    }
    for a in actions {
        run_action(a);
    }
    if changed {
        reload_view();
        core::refresh();
    }
}

fn run_action(a: ActionV) {
    match a {
        ActionV::RunTool { tool_call_id, tool, note_id } => {
            let (ok, text) = match tool.as_str() {
                "open_note" => match note_id {
                    Some(n) => {
                        core::open_note(&n.replace('-', ""));
                        (true, {crate::util::t("web-learn-note-ouverte")}.to_string())
                    }
                    None => (false, {crate::util::t("web-learn-note-inconnue")}.to_string()),
                },
                "start_recording" => {
                    crate::audio::toggle_recording();
                    (true, {crate::util::t("web-learn-enregistrement-demarre")}.into())
                }
                "open_learn" => {
                    TAB.with(|t| t.set(Tab::Summary));
                    open();
                    (true, {crate::util::t("web-learn-learn-ouvert")}.into())
                }
                other => (false, {crate::util::tf("web-learn-outil-indisponible-web", &[("other", other.to_string())])}),
            };
            send(LearnCmd::ChatToolResult { tool_call_id, ok, text });
        }
        ActionV::OpenUrl { url } => {
            let _ = crate::util::window().open_with_url_and_target(&url, "_blank");
        }
        ActionV::PdfReady { file_name, bytes } => crate::pdfimport::insert_bytes(file_name, bytes),
        ActionV::NoteCreated { title } => core::toast(crate::util::tf("web-learn-note-creee-elle-arrive", &[("title", title.to_string())])),
    }
}

fn after() {
    tick();
    reload_view();
    core::refresh();
}

fn show_error(json: &str) {
    if let Ok(e) = serde_json::from_str::<ErrorV>(json) {
        if e.upgrade && crate::billing::paywall_from_response(403, &serde_json::json!({ "error": { "code": e.code } })) {
            return;
        }
        core::toast(e.text());
    }
}

/// Commande du panneau (module chargé à la demande au besoin).
pub fn send(cmd: LearnCmd) {
    if !crate::services::ready() {
        crate::services::ensure(move || {
            start_service();
            send(cmd);
        });
        return;
    }
    if matches!(cmd, LearnCmd::ChatSend { .. }) && !crate::billing::allow(Gate::Chat) {
        return;
    }
    if let Ok(e) = crate::services::call_str("learn_command", &[JsValue::from_str(&serde_json::to_string(&cmd).unwrap_or_default()), now()]) {
        if !e.is_empty() {
            show_error(&e);
        }
    }
    after();
}

/// Lance une tâche sur la note affichée (contexte local : empreinte et mots du texte).
pub fn start_job(kind: &'static str, length: Option<&str>, count: Option<u32>) {
    let (cap, counter) = match kind {
        "summary" | "key_points" | "action_items" => ("ai_summaries", "ai_summaries"),
        _ => ("ai_study", "ai_actions"),
    };
    if !crate::billing::allow(Gate::Learn { capability: cap.into(), counter: counter.into() }) {
        return;
    }
    let length = length.map(str::to_owned);
    crate::services::ensure(move || {
        start_service();
        let Some(note) = note_id() else { return };
        let ctx = with(|c| c.session.as_ref().map(|s| nb_app::learn::job_context(&s.ed))).unwrap_or_default();
        let args = [
            JsValue::from_str(&note),
            JsValue::from_str(kind),
            length.clone().map(JsValue::from).unwrap_or(JsValue::NULL),
            count.map(JsValue::from).unwrap_or(JsValue::NULL),
            ctx.fingerprint.map(|f| JsValue::from(f.to_string())).unwrap_or(JsValue::NULL),
            JsValue::from(ctx.words as u32),
        ];
        if let Ok(e) = crate::services::call_str("learn_start_job", &args) {
            if !e.is_empty() {
                show_error(&e);
            }
        }
        after();
    });
}

/// Insère le résultat (synthèse, notes complétées) en bloc de texte. Vrai si inséré.
pub fn insert(kind: &str, force: bool) -> bool {
    let Some(note) = note_id() else { return false };
    let raw = crate::services::call_str("learn_result", &[JsValue::from_str(&note), JsValue::from_str(kind)]).unwrap_or_default();
    let Ok((md, fp)) = serde_json::from_str::<(String, Option<String>)>(&raw) else {
        core::toast(crate::util::t("web-learn-aucun-resultat-inserer"));
        return false;
    };
    if kind == "finish_notes" && !force {
        let cur = with(|c| c.session.as_ref().and_then(|s| nb_app::learn::job_context(&s.ed).fingerprint)).map(|f| f.to_string());
        if fp.is_some() && fp != cur {
            core::toast(crate::util::t("web-learn-note-change-depuis-demande"));
            return false;
        }
    }
    let r = with(|c| {
        let s = c.session.as_mut()?;
        let r = nb_app::learn::insert_markdown(&mut s.ed, &md);
        s.ed.flush(&c.lib.store);
        Some(r)
    });
    core::after_edit();
    crate::canvas::request_redraw();
    match r {
        Some(Ok(_)) => true,
        Some(Err(m)) => {
            core::toast(m);
            false
        }
        None => false,
    }
}

pub fn open() {
    OPEN.with(|o| o.set(true));
    with(|c| c.ui.close_popovers());
    core::refresh();
    crate::services::ensure(|| {
        start_service();
        refresh_quota();
        after();
    });
}

pub fn is_open() -> bool {
    OPEN.with(|o| o.get())
}

fn close() {
    OPEN.with(|o| o.set(false));
    core::refresh();
    crate::canvas::request_redraw();
}

/// Mesures et tests (`dowzeNote.learn()`, `dowzeNote.learnCmd(nom, arg)`, `dowzeNote.noteText()`).
pub fn expose_hooks() {
    let f = wasm_bindgen::closure::Closure::<dyn Fn() -> String>::new(|| {
        if crate::services::ready() {
            reload_view();
        }
        let r = LAST.with(|l| l.borrow().clone()).unwrap_or_default();
        serde_json::to_string(&r).unwrap_or_default()
    });
    crate::util::expose("learn", f.as_ref());
    f.forget();
    let c = wasm_bindgen::closure::Closure::<dyn Fn(String, String)>::new(|name: String, arg: String| {
        let note = note_id().unwrap_or_default();
        let kind: &'static str = match arg.as_str() {
            "key_points" => "key_points",
            "action_items" => "action_items",
            "quiz" => "quiz",
            "flashcards" => "flashcards",
            "finish_notes" => "finish_notes",
            _ => "summary",
        };
        match name.as_str() {
            "open" => open(),
            "tab" => {
                TAB.with(|t| t.set(match arg.as_str() { "quiz" => Tab::Quiz, "cards" => Tab::Cards, "chat" => Tab::Chat, _ => Tab::Summary }));
                open();
            }
            "job" => start_job(kind, Some("short"), Some(5)),
            "insert" => {
                insert(kind, true);
            }
            "quiz" => send(LearnCmd::QuizStart { note_id: note }),
            "answer" => send(LearnCmd::QuizAnswer { choice: arg.parse().unwrap_or(0) }),
            "next" => send(LearnCmd::QuizNext),
            "chat" => send(LearnCmd::ChatOpen { note_id: (arg != "library").then_some(note) }),
            "send" => send(LearnCmd::ChatSend { text: arg }),
            "approve" | "deny" => send(LearnCmd::ChatAnswerTool { tool_call_id: arg, approve: name == "approve" }),
            _ => {}
        }
    });
    crate::util::expose("learnCmd", c.as_ref());
    c.forget();
    // Texte tapé de la note affichée (corps et blocs de texte).
    let t = wasm_bindgen::closure::Closure::<dyn Fn() -> String>::new(|| with(|c| c.session.as_ref().map(|s| nb_app::learn::note_text(&s.ed))).unwrap_or_default());
    crate::util::expose("noteText", t.as_ref());
    t.forget();
}

#[component]
fn JobBlock(kind: &'static str, label: String, icon: &'static str, rec: LearnView) -> Element {
    let j = rec.job(kind);
    let busy = j.as_ref().is_some_and(JobV::running);
    rsx! {
        div { class: "learn-job",
            div { class: "row",
                Icon { name: icon }
                strong { class: "grow", "{label}" }
                if busy {
                    button { class: "btn small", onclick: move |_| send(LearnCmd::CancelJob { note_id: note_id().unwrap_or_default(), kind: kind.into() }), {crate::util::t("web-calendar-annuler")} }
                } else {
                    button { class: "btn small", disabled: !rec.enabled, onclick: move |_| start_job(kind, Some("medium"), None),
                        if j.as_ref().is_some_and(JobV::done) { {crate::util::t("web-learn-regenerer")} } else { {crate::util::t("web-learn-generer")} }
                    }
                }
            }
            if let Some(j) = j {
                if busy {
                    p { class: "small dim", role: "status", "{j.status}" }
                    if !j.partial.is_empty() { div { class: "learn-text", "{j.partial}" } }
                }
                if let Some(e) = j.error.clone() { p { class: "small danger-text", {e.text()} } }
                if j.done() {
                    if !j.display.is_empty() { div { class: "learn-text", "{j.display}" } }
                    if !j.key_points.is_empty() { ul { class: "small", for (i, k) in j.key_points.iter().enumerate() { li { key: "{i}", "{k}" } } } }
                    if !j.action_items.is_empty() { ul { class: "small", for (i, k) in j.action_items.iter().enumerate() { li { key: "{i}", "{k}" } } } }
                    if j.can_insert {
                        button { class: "btn small", onclick: move |_| { if insert(kind, false) { core::toast(crate::util::t("web-learn-ajoute-note")); } }, Icon { name: "plus" } span { {crate::util::t("web-learn-inserer-note")} } }
                    }
                }
            }
        }
    }
}

#[component]
fn QuizView(rec: LearnView, note: String) -> Element {
    let j = rec.job("quiz");
    let busy = j.as_ref().is_some_and(JobV::running);
    let n = j.as_ref().map(|j| j.questions.len()).unwrap_or(0);
    if let Some(q) = rec.quiz.clone() {
        if q.finished {
            return rsx! {
                div { class: "quiz",
                    h3 { "Score : {q.score_percent} %" }
                    p { class: "small", {crate::util::tn("web-learn-bonnes-reponses-erreurs-passees", &[("correct", crate::util::Arg::from(q.correct)), ("incorrect", crate::util::Arg::from(q.incorrect)), ("skipped", crate::util::Arg::from(q.skipped))])} }
                    div { class: "row",
                        button { class: "btn small primary", onclick: move |_| send(LearnCmd::QuizRestart), {crate::util::t("web-learn-recommencer")} }
                        button { class: "btn small", onclick: move |_| send(LearnCmd::QuizClose), {crate::util::t("web-billing-fermer")} }
                    }
                }
            };
        }
        return rsx! {
            div { class: "quiz", role: "group", "aria-label": crate::util::tf("web-learn-question", &[("v0", format!("{}", q.index + 1)), ("total", q.total.to_string())]),
                div { class: "row small dim", span { class: "grow", "Question {q.index + 1} / {q.total}" } span { "{q.correct} ✓ · {q.incorrect} ✗" } }
                p { class: "quiz-q", "{q.question}" }
                div { class: "quiz-choices",
                    for (i, ch) in q.choices.iter().enumerate() {
                        button { key: "{i}", class: "btn quiz-choice", disabled: q.chosen.is_some(),
                            "data-state": if q.chosen.is_some() && i as u32 == q.answer { "right" } else if q.chosen == Some(i as u32) { "wrong" } else { "" },
                            onclick: move |_| send(LearnCmd::QuizAnswer { choice: i as u32 }), "{ch}" }
                    }
                }
                if q.chosen.is_some() {
                    if !q.explanation.is_empty() { p { class: "small", "{q.explanation}" } }
                    if let Some(x) = q.extra_explanation.clone() { p { class: "small learn-text", "{x}" } }
                }
                div { class: "row",
                    button { class: "btn small", disabled: q.index == 0, onclick: move |_| send(LearnCmd::QuizPrevious), {crate::util::t("web-learn-precedente")} }
                    if q.chosen.is_none() { button { class: "btn small", onclick: move |_| send(LearnCmd::QuizSkip), {crate::util::t("web-learn-passer")} } }
                    if q.chosen.is_some() && q.extra_explanation.is_none() { button { class: "btn small", disabled: q.explaining, onclick: move |_| send(LearnCmd::QuizExplain), if q.explaining { {crate::util::t("web-learn-explication")} } else { "Explique-moi" } } }
                    div { class: "grow" }
                    button { class: "btn small primary", disabled: q.chosen.is_none(), onclick: move |_| send(LearnCmd::QuizNext), if q.index + 1 == q.total { {crate::util::t("web-learn-terminer")} } else { {crate::util::t("web-learn-suivante")} } }
                }
            }
        };
    }
    rsx! {
        div { class: "quiz",
            p { class: "small dim", {crate::util::t("web-learn-quiz-choix-multiples-contenu")} }
            if busy { p { class: "small dim", role: "status", {j.as_ref().map(|j| j.status.clone()).unwrap_or_default()} } }
            if let Some(e) = j.as_ref().and_then(|j| j.error.clone()) { p { class: "small danger-text", {e.text()} } }
            div { class: "row",
                button { class: "btn small", disabled: busy || !rec.enabled, onclick: move |_| start_job("quiz", None, Some(5)), if n > 0 { {crate::util::t("web-learn-nouveau-quiz")} } else { {crate::util::t("web-learn-creer-quiz")} } }
                if n > 0 { button { class: "btn small primary", onclick: { let note = note.clone(); move |_| send(LearnCmd::QuizStart { note_id: note.clone() }) }, {crate::util::tn("web-learn-commencer-questions", &[("n", crate::util::Arg::from(n))])} } }
            }
        }
    }
}

fn send_chat(mut text: Signal<String>) {
    let t = text().trim().to_string();
    if t.is_empty() {
        return;
    }
    text.set(String::new());
    send(LearnCmd::ChatSend { text: t });
}

#[component]
fn ChatView(rec: LearnView, note: String) -> Element {
    let text = use_signal(String::new);
    let chat = rec.chat.clone();
    let scope_note = !chat.note_id.is_empty() || chat.thread_id.is_empty();
    use_effect(move || {
        if let Some(el) = crate::util::document().query_selector(".chat-log").ok().flatten() {
            el.set_scroll_top(el.scroll_height());
        }
    });
    let mut text_w = text;
    rsx! {
        div { class: "chat",
            div { class: "row small",
                div { class: "segmented", role: "radiogroup", "aria-label": crate::util::t("web-learn-portee-discussion"),
                    button { role: "radio", "aria-checked": "{scope_note}", onclick: { let n = note.clone(); move |_| send(LearnCmd::ChatOpen { note_id: Some(n.clone()) }) }, {crate::util::t("web-learn-note")} }
                    button { role: "radio", "aria-checked": "{!scope_note}", onclick: move |_| send(LearnCmd::ChatOpen { note_id: None }), {crate::util::t("web-learn-toutes-notes")} }
                }
                div { class: "grow" }
                if !rec.threads.is_empty() {
                    select { "aria-label": crate::util::t("web-learn-discussions-precedentes"), onchange: move |e: FormEvent| { if !e.value().is_empty() { send(LearnCmd::ChatSelect { thread_id: e.value() }); } },
                        option { value: "", {crate::util::t("web-learn-discussions")} }
                        for t in rec.threads.iter() { option { key: "{t.thread_id}", value: "{t.thread_id}", selected: t.thread_id == chat.thread_id, "{t.title}" } }
                    }
                } else {
                    button { class: "btn small", onclick: move |_| send(LearnCmd::ChatThreads), {crate::util::t("web-learn-historique")} }
                }
            }
            div { class: "chat-log", role: "log", "aria-live": "polite",
                if chat.messages.is_empty() { p { class: "small dim", {crate::util::t("web-learn-posez-question-notes-assistant")} } }
                for (i, m) in chat.messages.iter().enumerate() {
                    div { key: "{i}", class: "chat-msg", "data-role": "{m.role}",
                        div { class: "chat-text", "{m.text}" if m.streaming { span { class: "caret", "▍" } } }
                        if m.searched { div { class: "small dim", {crate::util::t("web-learn-recherche-notes")} } }
                        for t in m.tools.iter().cloned() {
                            div { key: "{t.id}", class: "chat-tool",
                                Icon { name: "wrench" }
                                span { class: "grow small", if t.prompt.is_empty() { "{t.tool}" } else { "{t.prompt}" } }
                                if t.state == "pending" {
                                    button { class: "btn small primary", onclick: { let id = t.id.clone(); move |_| send(LearnCmd::ChatAnswerTool { tool_call_id: id.clone(), approve: true }) }, {crate::util::t("web-learn-autoriser")} }
                                    button { class: "btn small", onclick: { let id = t.id.clone(); move |_| send(LearnCmd::ChatAnswerTool { tool_call_id: id.clone(), approve: false }) }, {crate::util::t("web-learn-refuser")} }
                                } else {
                                    span { class: "small dim", "{t.outcome}" }
                                }
                            }
                        }
                        if !m.citations.is_empty() {
                            div { class: "row small",
                                for c in m.citations.iter().cloned() {
                                    button { key: "{c}", class: "chip small", onclick: { let c = c.clone(); move |_| core::open_note(&c.replace('-', "")) }, Icon { name: "file-text" } span { {crate::util::t("web-learn-note-citee")} } }
                                }
                            }
                        }
                        if let Some(e) = m.error.clone() { p { class: "small danger-text", {e.text()} } }
                    }
                }
            }
            if !chat.status_text.is_empty() { p { class: "small dim", role: "status", "{chat.status_text}" } }
            if let Some(e) = chat.error.clone() {
                div { class: "row small", span { class: "danger-text grow", {e.text()} } button { class: "btn small", onclick: move |_| send(LearnCmd::ChatRetry), {crate::util::t("web-calendar-reessayer")} } }
            }
            form { class: "chat-compose", onsubmit: move |e: FormEvent| { e.prevent_default(); send_chat(text); },
                textarea { rows: "2", placeholder: if chat.quota_blocked { crate::util::t("web-learn-quota-messages-atteint") } else { crate::util::t("web-learn-question-2") }, "aria-label": crate::util::t("web-learn-message"), disabled: chat.quota_blocked, value: "{text}",
                    oninput: move |e: FormEvent| text_w.set(e.value()),
                    onkeydown: move |e: KeyboardEvent| { if e.key() == Key::Enter && !e.modifiers().shift() { e.prevent_default(); send_chat(text); } },
                }
                if matches!(chat.status.as_str(), "streaming" | "thinking") {
                    button { class: "btn small", r#type: "button", onclick: move |_| send(LearnCmd::ChatCancel), {crate::util::t("web-audio-arreter")} }
                } else {
                    button { class: "btn small primary", r#type: "submit", disabled: !chat.can_send && !chat.messages.is_empty(), Icon { name: "send" } span { {crate::util::t("web-learn-envoyer")} } }
                }
            }
        }
    }
}

/// Panneau Learn / Chat de l'éditeur.
#[component]
pub fn LearnPanel() -> Element {
    let _ = use_rev();
    let ready = crate::services::ready();
    let rec = LAST.with(|l| l.borrow().clone()).unwrap_or_default();
    let note = note_id().unwrap_or_default();
    let tab = TAB.with(|t| t.get());
    let set_tab = move |t: Tab| {
        TAB.with(|x| x.set(t));
        if t == Tab::Chat && LAST.with(|l| l.borrow().as_ref().is_none_or(|r| r.chat.thread_id.is_empty() && r.chat.messages.is_empty())) {
            send(LearnCmd::ChatOpen { note_id: note_id() });
        }
        core::refresh();
    };
    let cards = rec.job("flashcards");
    rsx! {
        aside { class: "study-panel learn-panel", "aria-label": crate::util::t("web-learn-learn"),
            div { class: "pm-head",
                h2 { {crate::util::t("web-learn-learn")} }
                if let Some(b) = rec.badge.clone() { span { class: "chip small", title: crate::util::t("web-learn-utilisation-ia"), "{b}" } }
                div { class: "grow" }
                button { class: "icon-btn", "aria-label": crate::util::t("web-learn-fermer-learn"), onclick: move |_| close(), Icon { name: "x" } }
            }
            if !ready {
                p { class: "small dim", role: "status", {crate::util::t("web-learn-chargement-learn")} }
            } else if !rec.enabled {
                p { class: "small", {crate::util::t("web-learn-learn-chat-passent-serveur")} }
                button { class: "btn small", onclick: move |_| { with(|c| c.ui.open_modal(nb_app::ui_state::Modal::Settings(nb_app::ui_state::SettingsSection::Account))); core::refresh(); }, {crate::util::t("web-learn-se-connecter")} }
            } else {
                div { class: "segmented tabs", role: "tablist", "aria-label": crate::util::t("web-learn-learn"),
                    for (t, l) in [(Tab::Summary, {crate::util::t("web-learn-synthese")}), (Tab::Quiz, {crate::util::t("web-learn-quiz")}), (Tab::Cards, {crate::util::t("web-learn-fiches")}), (Tab::Chat, {crate::util::t("web-learn-chat")})] {
                        button { key: "{l}", role: "tab", "aria-selected": "{tab == t}", onclick: move |_| set_tab(t), "{l}" }
                    }
                }
                match tab {
                    Tab::Summary => rsx! {
                        JobBlock { kind: "summary", label: crate::util::t("web-learn-synthese"), icon: "file-text", rec: rec.clone() }
                        JobBlock { kind: "key_points", label: crate::util::t("web-learn-points-cles"), icon: "list", rec: rec.clone() }
                        JobBlock { kind: "action_items", label: crate::util::t("web-learn-actions"), icon: "check-square", rec: rec.clone() }
                        JobBlock { kind: "finish_notes", label: crate::util::t("web-learn-completer-mes-notes"), icon: "pen-line", rec: rec.clone() }
                    },
                    Tab::Quiz => rsx! { QuizView { rec: rec.clone(), note: note.clone() } },
                    Tab::Cards => rsx! {
                        div { class: "learn-job",
                            p { class: "small dim", {crate::util::t("web-learn-fiches-question-reponse-tirees")} }
                            if cards.as_ref().is_some_and(JobV::running) { p { class: "small dim", role: "status", {cards.as_ref().map(|j| j.status.clone()).unwrap_or_default()} } }
                            if let Some(j) = cards.clone().filter(JobV::done) {
                                p { class: "small", {crate::util::tn("web-learn-fiches-2", &[("card_count", crate::util::Arg::from(j.card_count)), ("deck_name", crate::util::Arg::from(j.deck_name.to_string()))])} if !j.deck_added { {crate::util::t("web-learn-cours-synchronisation")} } }
                                button { class: "btn small", onclick: move |_| { close(); crate::ui::study::open(); }, Icon { name: "graduation-cap" } span { {crate::util::t("web-learn-reviser")} } }
                            }
                            if let Some(e) = cards.as_ref().and_then(|j| j.error.clone()) { p { class: "small danger-text", {e.text()} } }
                            button { class: "btn small", disabled: cards.as_ref().is_some_and(JobV::running), onclick: move |_| start_job("flashcards", None, Some(10)), {crate::util::t("web-learn-creer-fiches")} }
                        }
                    },
                    Tab::Chat => rsx! { ChatView { rec: rec.clone(), note: note.clone() } },
                }
            }
        }
    }
}
