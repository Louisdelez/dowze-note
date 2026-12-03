// Dowze Note Web : encodage de l'enregistrement hors du fil principal (module wasm « pkg-audio » :
// session nb-audio, Opus pur Rust, pages Ogg) et écriture au fil de l'eau dans IndexedDB.
// Messages reçus : start {id, note, start, rate, port (MessagePort du worklet)}, pause {now},
//   resume {now}, stop {now}, abort.
// Messages envoyés : ready, status {s (JSON)}, chunk {bytes}, done {meta, duration, bytes},
//   fail {err}.
// IndexedDB « dowze-note-audio », magasin « streams » : `<id>|meta` (fiche texte) et `<id>|<n°>`
// (pages Ogg de chaque seconde) ; supprimés par la page une fois l'enregistrement validé.
import init, { Encoder } from "./pkg-audio/dowze_note_audio_worker.js?v=__VERSION__";

const ready = init({ module_or_path: new URL("./pkg-audio/dowze_note_audio_worker_bg.wasm?v=__VERSION__", import.meta.url) });
ready.then(() => postMessage({ t: "ready" }));

let enc = null, port = null, id = null, seq = 0, timer = null, lastFlush = 0, dbp = null;

function db() {
  if (!dbp) {
    dbp = new Promise((res, rej) => {
      const r = indexedDB.open("dowze-note-audio", 1);
      r.onupgradeneeded = () => r.result.createObjectStore("streams");
      r.onsuccess = () => res(r.result);
      r.onerror = () => rej(r.error);
    });
  }
  return dbp;
}

async function put(entries) {
  const d = await db();
  await new Promise((res, rej) => {
    const tx = d.transaction("streams", "readwrite");
    const s = tx.objectStore("streams");
    for (const [k, v] of entries) s.put(v, k);
    tx.oncomplete = res;
    tx.onerror = () => rej(tx.error);
  });
}

// Nouvelles pages + la fiche, en une transaction (comme l'écrivain natif de nb-audio).
async function flush() {
  if (!enc) return;
  const bytes = enc.take_chunks();
  const entries = [[`${id}|meta`, enc.meta_text()]];
  if (bytes.length) {
    entries.push([`${id}|${String(seq++).padStart(6, "0")}`, bytes]);
    postMessage({ t: "chunk", bytes: bytes.slice() });
  }
  try { await put(entries); } catch (e) { postMessage({ t: "fail", err: "IndexedDB : " + e }); }
}

function tick() {
  if (!enc) return;
  postMessage({ t: "status", s: enc.status() });
  const now = Date.now();
  // Pages écrites dès qu'elles existent (au plus 250 ms d'attente) : une prise interrompue
  // perd au plus la seconde en cours d'encodage.
  if (now - lastFlush >= 250) {
    lastFlush = now;
    flush();
  }
}

self.onmessage = async (e) => {
  const m = e.data;
  await ready;
  try {
    switch (m.t) {
      case "start":
        enc = new Encoder(m.id, m.note, m.start, m.rate);
        id = m.id; seq = 0; lastFlush = Date.now();
        port = m.port;
        port.onmessage = (ev) => { if (enc) enc.push(ev.data, Date.now()); };
        await put([[`${id}|meta`, enc.meta_text()]]);
        timer = setInterval(tick, 50);
        break;
      case "pause": enc && enc.pause(m.now); tick(); break;
      case "resume": enc && enc.resume(m.now); tick(); break;
      case "stop": {
        if (!enc) { postMessage({ t: "fail", err: "aucun enregistrement" }); break; }
        clearInterval(timer);
        if (port) port.onmessage = null;
        await flush();
        const [meta, duration, bytes] = enc.stop(m.now);
        enc.free(); enc = null;
        await put([[`${id}|meta`, meta]]);
        postMessage({ t: "done", id, meta, duration, bytes }, [bytes.buffer]);
        break;
      }
      case "abort":
        clearInterval(timer);
        if (port) port.onmessage = null;
        if (enc) { await flush(); enc.free(); enc = null; }
        break;
    }
  } catch (err) {
    postMessage({ t: "fail", err: String(err) });
  }
};
