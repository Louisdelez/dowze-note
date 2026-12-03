//! Couche plateforme : horloge, stockage persistant, export de fichiers et
//! ponts JavaScript (audio, transcription, minuterie) communs au web, au
//! bureau et au mobile (Dioxus exécute le même JS dans chaque vue web).

use dioxus::prelude::*;
use dowze_note_core::{Asset, Library, Note};
use serde::{de::DeserializeOwned, Serialize};

// ---------------------------------------------------------------------------
// Horloge
// ---------------------------------------------------------------------------

pub fn now_ms() -> i64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now() as i64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
    }
}

/// Attente asynchrone portable (via le moteur JS de la vue).
pub async fn sleep_ms(ms: u32) {
    let _ = document::eval(&format!("await new Promise(r => setTimeout(r, {ms})); return 0;")).join::<i32>().await;
}

pub fn format_date(ms: i64) -> String {
    // Conversion jour civil (algorithme de Howard Hinnant), heure UTC+locale non gérée.
    let secs = ms / 1000;
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{d:02}.{m:02}.{y} {:02}:{:02}", tod / 3600, (tod % 3600) / 60)
}

pub fn format_duration(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s % 3600) / 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

// ---------------------------------------------------------------------------
// Stockage clé/valeur : fichiers (natif) ou IndexedDB (web)
// ---------------------------------------------------------------------------

#[cfg(target_arch = "wasm32")]
const IDB_INIT: &str = r#"
window.__dowze_note = window.__dowze_note || (() => {
  let dbp = null;
  const db = () => dbp || (dbp = new Promise((res, rej) => {
    const r = indexedDB.open('dowze-note', 1);
    r.onupgradeneeded = () => r.result.createObjectStore('kv');
    r.onsuccess = () => res(r.result);
    r.onerror = () => rej(r.error);
  }));
  const tx = async (mode, fn) => {
    const d = await db();
    return new Promise((res, rej) => {
      const t = d.transaction('kv', mode);
      const req = fn(t.objectStore('kv'));
      t.oncomplete = () => res(req.result);
      t.onerror = () => rej(t.error);
    });
  };
  if (navigator.storage && navigator.storage.persist) navigator.storage.persist();
  return {
    get: k => tx('readonly', s => s.get(k)),
    put: (k, v) => tx('readwrite', s => s.put(v, k)),
    del: k => tx('readwrite', s => s.delete(k)),
  };
})();
"#;

#[cfg(target_arch = "wasm32")]
async fn kv_get(key: &str) -> Option<String> {
    let mut e = document::eval(&format!("{IDB_INIT} const k = await dioxus.recv(); const v = await window.__dowze_note.get(k); return v === undefined ? null : v;"));
    e.send(key).ok()?;
    e.join::<Option<String>>().await.ok().flatten()
}

#[cfg(target_arch = "wasm32")]
async fn kv_put(key: &str, value: String) {
    let mut e = document::eval(&format!("{IDB_INIT} const [k, v] = await dioxus.recv(); await window.__dowze_note.put(k, v); return true;"));
    if e.send((key, value)).is_ok() {
        let _ = e.join::<bool>().await;
    }
}

#[cfg(target_arch = "wasm32")]
async fn kv_del(key: &str) {
    let mut e = document::eval(&format!("{IDB_INIT} const k = await dioxus.recv(); await window.__dowze_note.del(k); return true;"));
    if e.send(key).is_ok() {
        let _ = e.join::<bool>().await;
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn data_dir() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("DOWZE_NOTE_DATA_DIR") {
        return p.into();
    }
    #[cfg(target_os = "android")]
    {
        return std::path::PathBuf::from("/data/data/ch.dowzenote.app/files");
    }
    #[allow(unreachable_code)]
    directories::ProjectDirs::from("ch", "Dowze Note", "Dowze Note")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| std::env::temp_dir().join("dowze-note"))
}

#[cfg(not(target_arch = "wasm32"))]
fn key_path(key: &str) -> std::path::PathBuf {
    let safe: String = key.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' || c == '.' { c } else { '_' }).collect();
    let sub = key.split(':').next().unwrap_or("misc");
    data_dir().join(sub).join(safe)
}

#[cfg(not(target_arch = "wasm32"))]
async fn kv_get(key: &str) -> Option<String> {
    std::fs::read_to_string(key_path(key)).ok()
}

#[cfg(not(target_arch = "wasm32"))]
async fn kv_put(key: &str, value: String) {
    let p = key_path(key);
    if let Some(d) = p.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    // Écriture atomique : fichier temporaire puis renommage.
    let tmp = p.with_extension("tmp");
    if std::fs::write(&tmp, value).is_ok() {
        let _ = std::fs::rename(&tmp, &p);
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn kv_del(key: &str) {
    let _ = std::fs::remove_file(key_path(key));
}

async fn get_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_str(&kv_get(key).await?).ok()
}

async fn put_json<T: Serialize>(key: &str, v: &T) {
    if let Ok(s) = serde_json::to_string(v) {
        kv_put(key, s).await;
    }
}

pub async fn load_library() -> Library {
    get_json("library:index").await.unwrap_or_default()
}

pub async fn save_library(lib: &Library) {
    put_json("library:index", lib).await;
}

/// Enregistre une note : document sans binaires + assets séparés (une seule
/// écriture par asset, les suivantes sont ignorées s'il existe déjà).
pub async fn save_note(note: &Note, known_assets: &mut std::collections::BTreeSet<String>) {
    let mut light = note.clone();
    for (id, a) in &note.assets {
        if !known_assets.contains(id) {
            put_json(&format!("asset:{id}"), a).await;
            known_assets.insert(id.clone());
        }
    }
    for a in light.assets.values_mut() {
        a.data_b64.clear();
    }
    put_json(&format!("note:{}", note.id), &light).await;
}

pub async fn load_note(id: &str) -> Option<Note> {
    let mut note: Note = get_json(&format!("note:{id}")).await?;
    let ids: Vec<String> = note.assets.keys().cloned().collect();
    for aid in ids {
        if let Some(a) = get_json::<Asset>(&format!("asset:{aid}")).await {
            note.assets.insert(aid, a);
        }
    }
    Some(note)
}

pub async fn delete_note(note_id: &str, asset_ids: &[String]) {
    kv_del(&format!("note:{note_id}")).await;
    for a in asset_ids {
        kv_del(&format!("asset:{a}")).await;
    }
}

// ---------------------------------------------------------------------------
// Export de fichiers
// ---------------------------------------------------------------------------

/// Enregistre un fichier pour l'utilisateur. Renvoie un message à afficher.
pub async fn save_file(name: &str, mime: &str, bytes: Vec<u8>) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = mime;
        let dir = directories::UserDirs::new()
            .and_then(|u| u.download_dir().map(|d| d.to_path_buf()).or_else(|| u.document_dir().map(|d| d.to_path_buf())))
            .unwrap_or_else(|| data_dir().join("exports"));
        let _ = std::fs::create_dir_all(&dir);
        let mut path = dir.join(name);
        let mut k = 1;
        while path.exists() {
            let stem = std::path::Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or("note");
            let ext = std::path::Path::new(name).extension().and_then(|s| s.to_str()).unwrap_or("bin");
            path = dir.join(format!("{stem} ({k}).{ext}"));
            k += 1;
        }
        match std::fs::write(&path, bytes) {
            Ok(_) => format!("Exporté : {}", path.display()),
            Err(e) => format!("Échec de l'export : {e}"),
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let mut e = document::eval(
            r#"const [name, mime, b64] = await dioxus.recv();
               const bin = atob(b64); const arr = new Uint8Array(bin.length);
               for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
               const url = URL.createObjectURL(new Blob([arr], { type: mime }));
               const a = document.createElement('a'); a.href = url; a.download = name;
               document.body.appendChild(a); a.click(); a.remove();
               setTimeout(() => URL.revokeObjectURL(url), 4000);
               return true;"#,
        );
        let _ = e.send((name, mime, b64));
        let _ = e.join::<bool>().await;
        format!("Téléchargé : {name}")
    }
}

// ---------------------------------------------------------------------------
// Audio : enregistrement, transcription en direct, lecture
// ---------------------------------------------------------------------------

/// Script d'enregistrement : envoie {type:"started"}, {type:"transcript"},
/// {type:"level"} puis {type:"done", mime, data, duration} ou {type:"error"}.
pub const RECORD_JS: &str = r#"
const [lang, live] = await dioxus.recv();
try {
  const stream = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true } });
  const types = ['audio/webm;codecs=opus', 'audio/webm', 'audio/mp4', 'audio/ogg;codecs=opus', 'audio/ogg'];
  const mime = (window.MediaRecorder && types.find(t => MediaRecorder.isTypeSupported(t))) || '';
  const rec = new MediaRecorder(stream, mime ? { mimeType: mime } : {});
  const chunks = [];
  rec.ondataavailable = e => { if (e.data && e.data.size) chunks.push(e.data); };
  const t0 = Date.now();
  let active = true;
  rec.start(1000);
  dioxus.send({ type: 'started', t0 });
  // Niveau sonore pour le vumètre.
  try {
    const ctx = new (window.AudioContext || window.webkitAudioContext)();
    const src = ctx.createMediaStreamSource(stream);
    const an = ctx.createAnalyser(); an.fftSize = 512; src.connect(an);
    const buf = new Uint8Array(an.fftSize);
    (async () => { while (active) { an.getByteTimeDomainData(buf); let m = 0; for (const v of buf) m = Math.max(m, Math.abs(v - 128)); dioxus.send({ type: 'level', v: m / 128 }); await new Promise(r => setTimeout(r, 120)); } ctx.close(); })();
  } catch (_) {}
  const SR = window.SpeechRecognition || window.webkitSpeechRecognition;
  let sr = null;
  if (SR && live) {
    try {
      sr = new SR(); sr.lang = lang; sr.continuous = true; sr.interimResults = false;
      let segStart = 0;
      sr.onresult = ev => {
        for (let i = ev.resultIndex; i < ev.results.length; i++) {
          if (ev.results[i].isFinal) {
            const now = Date.now() - t0;
            dioxus.send({ type: 'transcript', start: segStart, end: now, text: ev.results[i][0].transcript });
            segStart = now;
          }
        }
      };
      sr.onend = () => { if (active) { try { sr.start(); } catch (_) {} } };
      sr.start();
    } catch (_) { sr = null; }
  }
  await new Promise(r => { window.__dowzeNoteRecStop = r; });
  active = false;
  if (sr) { try { sr.stop(); } catch (_) {} }
  await new Promise(r => { rec.onstop = r; rec.stop(); });
  stream.getTracks().forEach(t => t.stop());
  const blob = new Blob(chunks, { type: rec.mimeType || mime || 'audio/webm' });
  const b64 = await new Promise(r => { const fr = new FileReader(); fr.onload = () => r(String(fr.result).split(',')[1] || ''); fr.readAsDataURL(blob); });
  dioxus.send({ type: 'done', mime: blob.type || 'audio/webm', data: b64, duration: Date.now() - t0 });
} catch (err) {
  dioxus.send({ type: 'error', message: String(err && err.message || err) });
}
"#;

pub fn stop_recording() {
    document::eval("if (window.__dowzeNoteRecStop) { window.__dowzeNoteRecStop(); window.__dowzeNoteRecStop = null; } return 0;");
}

/// Charge un audio et renvoie périodiquement {t, playing, dur}.
pub const PLAYER_JS: &str = r#"
const [b64, mime, gen] = await dioxus.recv();
window.__dowzeNoteAudioGen = gen;
if (window.__dowzeNoteAudio) { window.__dowzeNoteAudio.pause(); }
const bin = atob(b64); const arr = new Uint8Array(bin.length);
for (let i = 0; i < bin.length; i++) arr[i] = bin.charCodeAt(i);
const url = URL.createObjectURL(new Blob([arr], { type: mime }));
const a = new Audio(url); a.preload = 'auto';
window.__dowzeNoteAudio = a;
let last = -1;
while (window.__dowzeNoteAudioGen === gen) {
  let d = a.duration; if (!isFinite(d)) d = 0;
  const t = a.currentTime * 1000;
  if (t !== last || !a.paused) dioxus.send({ t, playing: !a.paused, dur: d * 1000, ended: a.ended });
  last = t;
  await new Promise(r => setTimeout(r, 100));
}
a.pause(); URL.revokeObjectURL(url);
"#;

pub fn player_cmd(js: &str) {
    document::eval(&format!("const a = window.__dowzeNoteAudio; if (a) {{ {js} }} return 0;"));
}

pub fn player_close() {
    document::eval("window.__dowzeNoteAudioGen = -1; if (window.__dowzeNoteAudio) window.__dowzeNoteAudio.pause(); return 0;");
}

/// Largeur de la fenêtre (pour ajuster le zoom à l'écran).
pub async fn viewport_width() -> f32 {
    document::eval("return window.innerWidth;").join::<f32>().await.unwrap_or(1024.0)
}
