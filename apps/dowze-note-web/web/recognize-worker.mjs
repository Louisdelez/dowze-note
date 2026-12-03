// Dowze Note Web : reconnaissance hors du fil principal (module wasm « pkg-recognize » : rten,
// PP-OCRv5, Pix2Text MFR sur option). Chargé à la première conversion, au premier OCR ou à
// l'indexation de l'écriture.
// Modèles : lus à l'adresse `base` (réglage, `models/` par défaut) et gardés dans la Cache API
// (« models-dowze-note-v1 ») : téléchargés une seule fois, disponibles hors ligne.
// Messages reçus : ensure {id, base, parts: ["det", "rec:latin", "math"]}, lines {id, group,
//   packed}, ocr {id, w, h, rgb, langs}, math {id, w, h, gray}, cached {id, base, parts}.
// Messages envoyés : progress {id, loaded, total}, ok {id, v}, fail {id, err}.
import init, * as R from "./pkg-recognize/dowze_note_recognize_worker.js?v=__VERSION__";

const ready = init({ module_or_path: new URL("./pkg-recognize/dowze_note_recognize_worker_bg.wasm?v=__VERSION__", import.meta.url) });
// Nom hors du préfixe « encre- » : le service worker supprime les anciens caches « encre-* ».
const CACHE = "models-dowze-note-v1";

const MATH = ["config.json", "generation_config.json", "preprocessor_config.json", "tokenizer.json", "encoder_model.onnx", "decoder_model.onnx"];
function files(part) {
  if (part === "det") return ["ppocrv5/detection/v5-mobile/det.onnx"];
  if (part.startsWith("rec:")) { const g = part.slice(4); return [`ppocrv5/languages/${g}/rec.onnx`, `ppocrv5/languages/${g}/dict.txt`]; }
  if (part === "math") return MATH.map((f) => `pix2text-mfr-1.5/${f}`);
  return [];
}

// Lecture d'un fichier de modèle : cache d'abord, sinon réseau (avec avancement) puis cache.
async function fetchModel(url, onBytes) {
  let cache = null;
  try { cache = await caches.open(CACHE); } catch (_) {}
  if (cache) {
    const hit = await cache.match(url);
    if (hit) { const b = new Uint8Array(await hit.arrayBuffer()); onBytes(b.length, true); return b; }
  }
  const r = await fetch(url);
  if (!r.ok) throw new Error(`${url} : HTTP ${r.status}`);
  const total = Number(r.headers.get("content-length")) || 0;
  const chunks = []; let n = 0;
  const rd = r.body.getReader();
  for (;;) {
    const { value, done } = await rd.read();
    if (done) break;
    chunks.push(value); n += value.length; onBytes(value.length, false, total);
  }
  const b = new Uint8Array(n); let o = 0;
  for (const c of chunks) { b.set(c, o); o += c.length; }
  if (cache) { try { await cache.put(url, new Response(b, { headers: { "content-type": "application/octet-stream" } })); } catch (_) {} }
  return b;
}

const loaded = new Set();
async function ensure(id, base, parts) {
  await ready;
  const todo = parts.filter((p) => !loaded.has(p));
  let got = 0, last = 0;
  const total = todo.reduce((s, p) => s + files(p).length, 0);
  for (const p of todo) {
    const bytes = [];
    for (const f of files(p)) {
      bytes.push(await fetchModel(new URL(f, base).href, (k) => {
        got += k;
        const now = performance.now();
        if (now - last > 150) { last = now; postMessage({ t: "progress", id, loaded: got, files: total }); }
      }));
    }
    if (p === "det") R.add_det(bytes[0]);
    else if (p.startsWith("rec:")) R.add_rec(p.slice(4), bytes[0], bytes[1]);
    else if (p === "math") R.add_math(MATH, bytes);
    loaded.add(p);
  }
  return R.loaded();
}

async function cached(base, parts) {
  let cache = null;
  try { cache = await caches.open(CACHE); } catch (_) { return []; }
  const out = [];
  for (const p of parts) {
    let all = true;
    for (const f of files(p)) if (!(await cache.match(new URL(f, base).href))) { all = false; break; }
    if (all) out.push(p);
  }
  return out;
}

onmessage = async (e) => {
  const m = e.data;
  try {
    let v;
    if (m.t === "ensure") v = await ensure(m.id, m.base, m.parts);
    else if (m.t === "cached") v = await cached(m.base, m.parts);
    else {
      await ready;
      if (m.t === "lines") v = R.read_lines(m.group, m.packed);
      else if (m.t === "ocr") v = R.ocr(m.w, m.h, m.rgb, m.langs);
      else if (m.t === "math") v = R.read_math(m.w, m.h, m.gray);
    }
    postMessage({ t: "ok", id: m.id, v });
  } catch (err) {
    postMessage({ t: "fail", id: m.id, err: String((err && err.message) || err) });
  }
};
