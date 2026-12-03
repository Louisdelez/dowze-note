// Dowze Note Web : rendu des tuiles PDF hors du fil principal (module wasm « pkg-pdf », nb-pdf/hayro).
// Messages reçus : open {doc, bytes (ArrayBuffer transféré)}, close {doc}, info {req, bytes},
//   preview {req, bytes, width}, page {req, doc, page, bg, max} (page entière pour l'OCR),
//   tile {key, doc, page, bg (Uint8Array), level, x, y, prio}, retain {keys}, budget {bytes}.
// Messages envoyés : ready, opened {doc, pages}, tile {key, w, h, buf (transféré), ms}, fail {key, err}.
import init, * as pdf from "./pkg-pdf/dowze_note_pdf_worker.js?v=__VERSION__";

const ready = init({ module_or_path: new URL("./pkg-pdf/dowze_note_pdf_worker_bg.wasm?v=__VERSION__", import.meta.url) });
let queue = [];
let seq = 0;
let scheduled = false;

ready.then(() => postMessage({ t: "ready" }));

self.onmessage = async (e) => {
  const m = e.data;
  await ready;
  switch (m.t) {
    case "open":
      try {
        postMessage({ t: "opened", doc: m.doc, pages: pdf.open_doc(m.doc, new Uint8Array(m.bytes)) });
      } catch (err) {
        postMessage({ t: "fail", doc: m.doc, err: String(err) });
      }
      break;
    case "close":
      pdf.close_doc(m.doc);
      queue = queue.filter((q) => q.doc !== m.doc);
      break;
    case "tile":
      if (!queue.some((q) => q.key === m.key)) queue.push({ ...m, seq: seq++ });
      schedule();
      break;
    case "retain": {
      // Pages quittées (défilement rapide) : leurs demandes en attente sont abandonnées.
      const keep = new Set(m.keys);
      queue = queue.filter((q) => keep.has(q.key));
      break;
    }
    case "page":
      try {
        const v = pdf.page_image(m.doc, m.page, m.bg, m.max);
        postMessage({ t: "page", req: m.req, buf: v.buffer }, [v.buffer]);
      } catch (err) {
        postMessage({ t: "page", req: m.req, err: String(err) });
      }
      break;
    case "budget":
      pdf.set_cache_budget(m.bytes);
      break;
    // Import et modèles : géométrie des pages, aperçu de la première page (le fil principal ne
    // lie pas le moteur de rendu PDF).
    case "info":
      try {
        const v = pdf.page_infos(new Uint8Array(m.bytes));
        postMessage({ t: "info", req: m.req, pages: v }, [v.buffer]);
      } catch (err) {
        postMessage({ t: "info", req: m.req, err: String(err) });
      }
      break;
    case "preview":
      try {
        const v = pdf.first_page_preview(new Uint8Array(m.bytes), m.width);
        postMessage({ t: "preview", req: m.req, buf: v.buffer }, [v.buffer]);
      } catch (err) {
        postMessage({ t: "preview", req: m.req, err: String(err) });
      }
      break;
  }
};

function schedule() {
  if (scheduled) return;
  scheduled = true;
  // Une tuile par tâche : les annulations (retain) passent entre deux tuiles.
  setTimeout(step, 0);
}

function step() {
  scheduled = false;
  if (!queue.length) return;
  // Priorité (aperçu basse résolution d'abord), puis la demande la plus récente.
  queue.sort((a, b) => a.prio - b.prio || b.seq - a.seq);
  const m = queue.shift();
  const t0 = performance.now();
  try {
    const px = pdf.render_tile(m.doc, m.page, m.bg, m.level, m.x, m.y);
    postMessage({ t: "tile", key: m.key, w: 512, h: 512, buf: px.buffer, ms: performance.now() - t0, cache: pdf.cache_bytes() }, [px.buffer]);
  } catch (err) {
    postMessage({ t: "fail", key: m.key, err: String(err) });
  }
  schedule();
}
