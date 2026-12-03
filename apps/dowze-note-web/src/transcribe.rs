//! Transcription des enregistrements par le **serveur** (`docs/specs/api-serveur.md` §14 ;
//! pas de whisper en wasm, voir le README de nb-transcribe) :
//!
//! 1. l'audio de l'enregistrement devient un asset du serveur (`POST /v1/assets/prepare`, puis
//!    `PUT` du fichier Ogg s'il n'y est pas déjà) ;
//! 2. `POST /v1/transcriptions {recording_sha512, note_id, language}` → `job_id`, puis
//!    `GET /v1/transcriptions/{job_id}` toutes les 1,5 s jusqu'à `succeeded` / `failed` ;
//! 3. le résultat devient un `nb_transcribe::Transcript` (`producer.engine = "server"`) passé à
//!    `TranscribeController::insert_transcript` : persistance (`transcript/<sha512>`), recherche
//!    (bibliothèque et note) et vue du panneau, comme les autres coquilles.
//!
//! Le panneau Audio montre la transcription de chaque enregistrement (segment en cours surligné
//! pendant la lecture) et une recherche dans les transcriptions : un clic sur un segment ou sur
//! un résultat relance la lecture à cet instant (`SeekTo` → `AudioCommand::Seek`).

use std::cell::RefCell;
use std::collections::BTreeMap;

use dioxus::prelude::*;
use nb_app::transcribe::{section_state, TranscribeCommand, TranscribeController, TranscribeReply, TranscriptHit, TranscriptViewRecord};
use nb_audio::timeline::Timeline;
use nb_transcribe::transcript::{Completeness, Producer, Segment};
use nb_transcribe::Transcript;

use crate::core::{self, with};
use crate::ui::{use_rev, Icon};

/// Tâche du serveur suivie par la page (le contrôleur n'a pas de moteur sur le Web).
#[derive(Clone, Debug, Default)]
struct Job {
    state: u8,
    progress: f32,
    error: String,
}

thread_local! {
    static CTRL: RefCell<Option<TranscribeController>> = const { RefCell::new(None) };
    /// Enregistrement (`site:compteur`) → tâche en cours ou en échec.
    static JOBS: RefCell<BTreeMap<String, Job>> = const { RefCell::new(BTreeMap::new()) };
    static QUERY: RefCell<String> = const { RefCell::new(String::new()) };
}

fn with_ctrl<R>(f: impl FnOnce(&mut TranscribeController, &mut core::Core) -> R) -> Option<R> {
    core::try_with(|c| {
        CTRL.with(|t| {
            let mut t = t.borrow_mut();
            let t = t.get_or_insert_with(|| TranscribeController::without_engine(&c.lib.store));
            f(t, c)
        })
    })
}

/// Vue du panneau pour la note affichée (`playback_ms` : position de lecture).
pub fn view(playback_ms: Option<u64>) -> TranscriptViewRecord {
    let mut v = with_ctrl(|t, c| {
        let note = c.session.as_ref().map(|s| (s.ed.note_id, s.ed.note.state()));
        t.view(&c.lib.store, note, playback_ms)
    })
    .unwrap_or_default();
    JOBS.with(|j| {
        let j = j.borrow();
        for s in v.sections.iter_mut() {
            if let Some(job) = j.get(&s.recording) {
                s.state = job.state;
                s.progress = job.progress;
                s.error = job.error.clone();
            }
        }
    });
    v
}

fn hits(query: &str) -> Vec<TranscriptHit> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    with_ctrl(|t, c| {
        let Some(s) = c.session.as_ref() else { return Vec::new() };
        t.transcript_hits(&c.lib.store, &c.lib.search, s.ed.note_id, s.ed.note.state(), query)
    })
    .unwrap_or_default()
}

/// Langue de transcription réglée (`auto` ou code).
pub fn language() -> String {
    with_ctrl(|t, c| t.view(&c.lib.store, None, None).language).unwrap_or_else(|| "auto".into())
}

/// Transcription en direct terminée : rattachée au dernier enregistrement de la note `note`
/// (affichée). Faux si l'enregistrement n'est pas encore validé.
pub fn attach_latest(note: &str, v: &serde_json::Value) -> bool {
    let found = with(|c| {
        let s = c.session.as_ref().filter(|s| nb_app::types::id_of(s.ed.note_id) == note.replace('-', ""))?;
        let tl = Timeline::from_state(s.ed.note.state());
        let r = tl.recordings.iter().max_by_key(|r| r.start_time)?;
        Some((nb_app::commands::entity_key(r.id), nb_transcribe::persist::hash_key(&r.asset.hash)))
    });
    match found {
        Some((rec, sha)) => {
            finish(&rec, &sha, v);
            true
        }
        None => false,
    }
}

/// Aller au passage : position de la frise, puis lecture.
pub fn seek(recording: &str, file_ms: u64) {
    let r = with_ctrl(|t, c| {
        let note = c.session.as_ref().map(|s| (s.ed.note_id, s.ed.note.state()));
        t.apply(TranscribeCommand::SeekTo { recording: recording.to_string(), file_ms }, &c.lib.store, note, nb_app::now_ms())
    });
    match r {
        Some(TranscribeReply::Seek { timeline_ms }) => crate::audio::seek_and_play(timeline_ms),
        Some(TranscribeReply::Error { message }) => core::toast(message),
        _ => {}
    }
}

fn set_job(rec: &str, state: u8, progress: f32, error: &str) {
    JOBS.with(|j| {
        let mut j = j.borrow_mut();
        if state == section_state::NONE {
            j.remove(rec);
        } else {
            j.insert(rec.to_string(), Job { state, progress, error: error.to_string() });
        }
    });
    core::refresh();
}

fn error_text(code: &str) -> String {
    match code {
        "no_speech" => {crate::util::t("web-transcribe-aucune-parole-detectee")}.into(),
        "audio_unreadable" => {crate::util::t("web-transcribe-audio-illisible-serveur")}.into(),
        "quota_exceeded" => {crate::util::t("web-transcribe-quota-transcription-epuise")}.into(),
        "attempts_exhausted" => {crate::util::t("web-transcribe-serveur-pu-transcrire-cet")}.into(),
        "busy" => {crate::util::t("web-transcribe-serveur-occupe-reessayez-plus")}.into(),
        "" => {crate::util::t("web-transcribe-echec-transcription")}.into(),
        c => {crate::util::tf("web-transcribe-echec-transcription-2", &[("c", c.to_string())])},
    }
}

fn dashed(u: &str) -> String {
    let h = u.replace('-', "");
    if h.len() != 32 {
        return h;
    }
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// Erreur du serveur : incitation (droits, quota) ou message.
fn server_error(status: u16, body: &serde_json::Value) -> String {
    if crate::billing::paywall_from_response(status, body) {
        return String::new();
    }
    let code = body["error"]["code"].as_str().or(body["code"].as_str()).unwrap_or_default();
    let msg = body["error"]["message"].as_str().or(body["message"].as_str()).unwrap_or_default();
    match (status, code) {
        (0, _) => {crate::util::t("web-transcribe-serveur-injoignable")}.into(),
        (404, _) => {crate::util::t("web-transcribe-note-absente-serveur-attendez")}.into(),
        (_, "") => {crate::util::tf("web-transcribe-erreur-serveur", &[("status", status.to_string())])},
        _ => format!("{} ({status})", if msg.is_empty() { code } else { msg }),
    }
}

/// Lance la transcription d'un enregistrement (`site:compteur`) sur le serveur.
pub fn start(recording: String) {
    let Some((base, token)) = crate::net::account() else {
        core::toast(crate::util::t("web-transcribe-connectez-vous-compte-encre"));
        return;
    };
    // Audio de l'enregistrement : empreinte, octets, note.
    let found = with(|c| {
        let s = c.session.as_ref()?;
        let id = nb_app::commands::parse_entity_key(&recording)?;
        let tl = Timeline::from_state(s.ed.note.state());
        let r = tl.recordings.iter().find(|r| r.id == id)?;
        let bytes = nb_app::store::LibraryStore::asset(&c.lib.store, &r.asset.hash).ok().flatten()?;
        let mime = if r.asset.mime_type.is_empty() { "audio/ogg".to_string() } else { r.asset.mime_type.clone() };
        Some((nb_transcribe::persist::hash_key(&r.asset.hash), bytes, mime, nb_app::types::id_of(s.ed.note_id)))
    });
    let Some((sha, bytes, mime, note)) = found else {
        core::toast(crate::util::t("web-transcribe-audio-enregistrement-introuvable-cet"));
        return;
    };
    let language = with_ctrl(|t, c| t.view(&c.lib.store, None, None).language).unwrap_or_else(|| "auto".into());
    set_job(&recording, section_state::QUEUED, 0.0, "");
    wasm_bindgen_futures::spawn_local(async move {
        let note_id = dashed(&note);
        let fail = |m: String| {
            if m.is_empty() {
                set_job(&recording, section_state::NONE, 0.0, "");
            } else {
                set_job(&recording, section_state::FAILED, 0.0, &m);
            }
        };
        // 1. Asset audio.
        let prep = serde_json::json!({ "sha512": sha, "size_bytes": bytes.len(), "mime": mime, "note_id": note_id });
        let Some((st, v)) = crate::net::api("POST", "/v1/assets/prepare", Some(prep)).await else { return fail({crate::util::t("web-transcribe-compte-deconnecte")}.into()) };
        if st != 200 {
            return fail(server_error(st, &v));
        }
        if v["state"].as_str() == Some("upload") {
            set_job(&recording, section_state::QUEUED, 0.05, "");
            let url = v["upload"]["url"].as_str().unwrap_or_default();
            let url = if url.starts_with('/') { format!("{base}{url}") } else if url.is_empty() { format!("{base}/v1/assets/{sha}") } else { url.to_string() };
            let mut h = crate::net::headers(&token, false);
            h.push(("Content-Type".into(), mime.clone()));
            let (st, body) = crate::net::request(v["upload"]["method"].as_str().unwrap_or("PUT"), &url, h, Some(bytes)).await;
            if !(200..300).contains(&st) {
                return fail(server_error(st, &serde_json::from_slice(&body).unwrap_or_default()));
            }
        }
        // 2. Tâche.
        let body = serde_json::json!({ "recording_sha512": sha, "note_id": note_id, "language": language });
        let Some((st, v)) = crate::net::api("POST", "/v1/transcriptions", Some(body)).await else { return fail({crate::util::t("web-transcribe-compte-deconnecte")}.into()) };
        if !(200..300).contains(&st) {
            return fail(server_error(st, &v));
        }
        let Some(job) = v["job_id"].as_str().map(str::to_owned) else { return fail({crate::util::t("web-transcribe-reponse-serveur-illisible")}.into()) };
        // 3. Suivi.
        let mut tries = 0u32;
        loop {
            crate::util::sleep_ms(if tries < 4 { 700 } else { 1500 }).await;
            tries += 1;
            let Some((st, v)) = crate::net::api("GET", &format!("/v1/transcriptions/{job}"), None).await else { return fail({crate::util::t("web-transcribe-compte-deconnecte")}.into()) };
            if st != 200 {
                if st == 0 && tries < 200 {
                    continue;
                }
                return fail(server_error(st, &v));
            }
            match v["state"].as_str().unwrap_or_default() {
                "succeeded" => {
                    finish(&recording, &sha, &v);
                    return;
                }
                "failed" | "cancelled" => {
                    let code = v["error"]["code"].as_str().unwrap_or_default();
                    if code == "no_speech" {
                        finish(&recording, &sha, &serde_json::json!({ "segments": [], "language": language }));
                        return;
                    }
                    return fail(error_text(code));
                }
                "running" => set_job(&recording, section_state::PROCESSING, 0.5, ""),
                _ => set_job(&recording, section_state::QUEUED, 0.1, ""),
            }
            if tries > 800 {
                return fail({crate::util::t("web-transcribe-delai-depasse")}.into());
            }
        }
    });
}

/// Résultat du serveur → transcription rangée, indexée et affichée.
fn finish(recording: &str, sha: &str, v: &serde_json::Value) {
    let now = nb_app::now_ms();
    let mut t = Transcript::new(sha, Producer { engine: "server".into(), model: String::new() }, now);
    let lang = v["language"].as_str().unwrap_or_default();
    t.language = if lang.is_empty() || lang == "auto" { String::new() } else { lang.to_string() };
    t.language_detected = true;
    t.completeness = Completeness::Complete;
    let mut speakers: Vec<String> = Vec::new();
    for s in v["segments"].as_array().cloned().unwrap_or_default() {
        let text = s["text"].as_str().unwrap_or_default().trim().to_string();
        if text.is_empty() {
            continue;
        }
        let speaker = s["speaker"].as_str().map(|sp| {
            if !speakers.iter().any(|x| x == sp) {
                speakers.push(sp.to_string());
            }
            speakers.iter().position(|x| x == sp).unwrap_or(0) as u32
        });
        let start = s["start_ms"].as_i64().unwrap_or(0).max(0) as u64;
        let end = (s["end_ms"].as_i64().unwrap_or(0).max(0) as u64).max(start);
        t.segments.push(Segment { start_ms: start, end_ms: end, text, words: Vec::new(), speaker });
    }
    t.segments.sort_by_key(|s| s.start_ms);
    t.duration_ms = t.segments.last().map(|s| s.end_ms).unwrap_or(0);
    // Un seul intervenant : étiquettes masquées.
    if speakers.len() < 2 {
        for s in t.segments.iter_mut() {
            s.speaker = None;
        }
    }
    let n = t.segments.len();
    with_ctrl(|ctl, c| {
        let note = c.session.as_ref().map(|s| (s.ed.note_id, s.ed.note.state()));
        ctl.insert_transcript(&c.lib.store, &mut c.lib.search, note, t, now);
    });
    set_job(recording, section_state::NONE, 1.0, "");
    core::toast(if n == 0 { {crate::util::t("web-transcribe-transcription-terminee-aucune-parole")}.to_string() } else { crate::util::tn("web-transcribe-transcription-terminee-segments", &[("n", crate::util::Arg::from(n))]) });
}

fn copy_all() {
    let r = with_ctrl(|t, c| {
        let note = c.session.as_ref().map(|s| (s.ed.note_id, s.ed.note.state()));
        t.apply(TranscribeCommand::CopyAll, &c.lib.store, note, nb_app::now_ms())
    });
    if let Some(TranscribeReply::Text(s)) = r {
        let _ = crate::util::window().navigator().clipboard().write_text(&s);
        core::toast(crate::util::t("web-transcribe-transcription-copiee"));
    }
}

fn set_language(code: String) {
    with_ctrl(|t, c| t.apply(TranscribeCommand::SetLanguage { code }, &c.lib.store, None, nb_app::now_ms()));
    core::refresh();
}

/// Mesures et tests (`dowzeNote.transcripts()`, `dowzeNote.transcribe(i)`, `dowzeNote.transcriptSeek(q)`).
pub fn expose_hooks() {
    let f = wasm_bindgen::closure::Closure::<dyn Fn() -> String>::new(|| {
        let v = view(None);
        serde_json::json!({
            "sections": v.sections.iter().map(|s| serde_json::json!({
                "recording": s.recording, "state": s.state, "error": s.error, "language": s.language,
                "segments": s.segments.iter().map(|g| serde_json::json!([g.file_ms, g.text])).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
        })
        .to_string()
    });
    crate::util::expose("transcripts", f.as_ref());
    f.forget();
    let s = wasm_bindgen::closure::Closure::<dyn Fn(u32)>::new(|i: u32| {
        if let Some(sec) = view(None).sections.get(i as usize) {
            start(sec.recording.clone());
        }
    });
    crate::util::expose("transcribe", s.as_ref());
    s.forget();
    let q = wasm_bindgen::closure::Closure::<dyn Fn(String) -> String>::new(|q: String| {
        let h = hits(&q);
        if let Some(first) = h.first() {
            seek(&first.recording, first.file_ms);
        }
        serde_json::json!(h.iter().map(|x| serde_json::json!({ "recording": x.recording, "file_ms": x.file_ms, "text": x.text })).collect::<Vec<_>>()).to_string()
    });
    crate::util::expose("transcriptSeek", q.as_ref());
    q.forget();
}

/// Panneau des transcriptions (sous la liste des enregistrements).
#[component]
pub fn TranscriptPanel(position_ms: u64, playing: bool) -> Element {
    let _ = use_rev();
    let v = view(Some(position_ms).filter(|_| playing));
    let query = QUERY.with(|q| q.borrow().clone());
    let found = hits(&query);
    let any = v.sections.iter().any(|s| !s.segments.is_empty());
    rsx! {
        div { class: "transcripts", role: "region", "aria-label": crate::util::t("web-transcribe-transcriptions"),
            div { class: "row tr-head",
                h3 { class: "grow", {crate::util::t("web-transcribe-transcription")} }
                select { "aria-label": crate::util::t("web-transcribe-langue-transcription"), onchange: move |e: FormEvent| set_language(e.value()),
                    for l in v.languages.iter().take(101) { option { key: "{l.code}", value: "{l.code}", selected: l.code == v.language, "{l.name}" } }
                }
                if any {
                    button { class: "icon-btn small", title: crate::util::t("web-transcribe-copier-toute-transcription"), "aria-label": crate::util::t("web-transcribe-copier-toute-transcription"), onclick: move |_| copy_all(), Icon { name: "copy" } }
                }
            }
            if any {
                input { class: "tr-search", r#type: "search", placeholder: crate::util::t("web-transcribe-rechercher-transcription"), "aria-label": crate::util::t("web-transcribe-rechercher-transcription"), value: "{query}",
                    oninput: move |e: FormEvent| { QUERY.with(|q| *q.borrow_mut() = e.value()); core::refresh(); } }
            }
            if !query.trim().is_empty() {
                ul { class: "tr-hits", "aria-label": crate::util::t("web-transcribe-resultats"),
                    if found.is_empty() { li { class: "dim small", {crate::util::t("web-transcribe-aucun-passage-trouve")} } }
                    for (i, h) in found.into_iter().enumerate() {
                        li { key: "{i}",
                            button { class: "tr-hit", onclick: { let r = h.recording.clone(); move |_| seek(&r, h.file_ms) },
                                span { class: "kbd", "{nb_transcribe::transcript::format_timestamp(h.file_ms)}" }
                                span { class: "grow", "{h.text}" }
                            }
                        }
                    }
                }
            }
            for s in v.sections.clone() {
                section { key: "{s.recording}", class: "tr-section", "aria-label": "{s.title}",
                    div { class: "row",
                        span { class: "grow small", strong { "{s.title}" } if !s.language.is_empty() { span { class: "dim", " · {s.language}" } } }
                        match s.state {
                            section_state::QUEUED | section_state::DOWNLOADING | section_state::LOADING => rsx! { span { class: "small dim", role: "status", {crate::util::t("web-transcribe-file-serveur")} } },
                            section_state::PROCESSING => rsx! { span { class: "small dim", role: "status", {crate::util::t("web-transcribe-transcription-cours")} } },
                            section_state::FAILED => rsx! {
                                span { class: "small danger-text", "{s.error}" }
                                button { class: "btn small", onclick: { let r = s.recording.clone(); move |_| start(r.clone()) }, {crate::util::t("web-calendar-reessayer")} }
                            },
                            section_state::NO_SPEECH => rsx! { span { class: "small dim", {crate::util::t("web-transcribe-aucune-parole-detectee")} } },
                            section_state::READY => rsx! {},
                            _ => rsx! { button { class: "btn small", onclick: { let r = s.recording.clone(); move |_| start(r.clone()) }, Icon { name: "file-text" } span { {crate::util::t("web-audio-transcrire")} } } },
                        }
                    }
                    if !s.segments.is_empty() {
                        ol { class: "tr-segments",
                            for (i, g) in s.segments.iter().enumerate() {
                                li { key: "{i}", "data-active": "{g.active}",
                                    button { class: "tr-seg", title: crate::util::tf("web-transcribe-lire-partir", &[("time_label", g.time_label.to_string())]), onclick: { let r = s.recording.clone(); let ms = g.file_ms; move |_| seek(&r, ms) },
                                        span { class: "kbd", "{g.time_label}" }
                                        if let Some(sp) = g.speaker { span { class: "dim small", "Intervenant {sp + 1} · " } }
                                        span { "{g.text}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
