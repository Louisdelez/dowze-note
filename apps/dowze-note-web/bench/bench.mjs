// Banc Dowze Note Web par CDP (Chromium sans tête, profil jetable) : TTI, import 200 pages,
// mémoire, latence entrée → présentation (rejeu), hors ligne (service worker), mise à jour.
import fs from "node:fs";
const PORT = process.env.CDP_PORT || 9333;
const BASE = process.env.BASE || "http://localhost:8093/";
const PDF = process.env.PDF;
const SHOTS = process.env.SHOTS;
const DIST = process.env.DIST;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const tgt = await (await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: "PUT" })).json();
const ws = new WebSocket(tgt.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const pending = new Map(); const events = [];
ws.addEventListener("message", (m) => {
  const d = JSON.parse(m.data);
  if (d.id && pending.has(d.id)) { pending.get(d.id)(d); pending.delete(d.id); }
  else if (d.method) { events.push(d); if (d.method === "Runtime.consoleAPICalled") console.log("  [console]", d.params.args.map((a) => a.value ?? a.description).join(" ").slice(0, 200)); }
});
const send = (method, params = {}) => new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (expr) => { const r = await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true }); if (r.result?.exceptionDetails) return { error: r.result.exceptionDetails.exception?.description || r.result.exceptionDetails.text }; return r.result?.result?.value; };
const shot = async (name) => { if (!SHOTS) return; const r = await send("Page.captureScreenshot", { format: "jpeg", quality: 80 }); fs.writeFileSync(`${SHOTS}/${name}.jpg`, Buffer.from(r.result.data, "base64")); };
const waitFor = async (expr, t = 30000) => { const t0 = Date.now(); while (Date.now() - t0 < t) { if (await ev(expr)) return true; await sleep(100); } return false; };

await send("Page.enable"); await send("Runtime.enable");
await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 820, deviceScaleFactor: 2, mobile: false });
const out = {};
// 1. Premier chargement (réseau, cache vide) puis second chargement (service worker / cache).
for (const pass of ["froid", "chaud"]) {
  await send("Page.navigate", { url: BASE });
  await waitFor("!!window.__dowzeNoteTTI");
  out[`tti_${pass}`] = await ev("({...window.__dowzeNoteTTI, wasm_ready: Math.round(performance.getEntriesByName('dowze-note-wasm-ready')[0]?.startTime||0), core_ready: Math.round(performance.getEntriesByName('dowze-note-core-ready')[0]?.startTime||0), transfer_ko: Math.round(performance.getEntriesByType('resource').reduce((a,e)=>a+(e.transferSize||0),0)/1024)})");
  await sleep(1500);
}
out.sw = await ev("navigator.serviceWorker.getRegistration().then(r => ({registered: !!r, active: !!(r && r.active), controller: !!navigator.serviceWorker.controller}))");
await ev("document.getElementById('welcome-start')?.click(), true");
await sleep(500);
await shot("13-headless-bibliotheque");
// 2. Import d'un PDF de 200 pages.
if (PDF) {
  const b64 = fs.readFileSync(PDF).toString("base64");
  out.mem_avant = await ev("({wasm_mo: +(dowzeNote.wasmMemory()/1048576).toFixed(1), js_mo: +(performance.memory?.usedJSHeapSize/1048576||0).toFixed(1)})");
  out.import_200p = await ev(`(async()=>{const b=Uint8Array.from(atob(${JSON.stringify(b64)}),c=>c.charCodeAt(0)); return await dowzeNote.importBytes('Cours 200 pages.pdf', b);})()`);
  await sleep(500);
  out.mem_apres_import = await ev("({wasm_mo: +(dowzeNote.wasmMemory()/1048576).toFixed(1), js_mo: +(performance.memory?.usedJSHeapSize/1048576||0).toFixed(1)})");
  const t0 = Date.now();
  await ev("[...document.querySelectorAll('.card-main')].find(b => b.getAttribute('aria-label').startsWith('Cours 200 pages'))?.click(), true");
  await waitFor("!!document.querySelector('.editor:not([hidden]) .page-field')");
  await sleep(1500);
  out.ouverture_200p_ms = Date.now() - t0;
  out.pages = await ev("document.querySelector('.page-field')?.getAttribute('aria-label')");
  // Parcours : 40 pages par la barre de navigation, puis mémoire.
  await ev("dowzeNote.resetStats(), true");
  for (let i = 0; i < 40; i++) { await ev("document.querySelector('[aria-label=\"Page suivante\"]')?.click(), true"); await sleep(250); }
  await sleep(1500);
  { const st = JSON.parse(await ev("dowzeNote.stats()")); out.parcours_images = { cpu_ms: st.cpu_ms, ecart_ms: st.frame_gap_ms, ecarts_longs: st.long_gaps, worker: st.pdf_worker }; }
  out.images_lentes_parcours = events.filter((e) => e.method === "Runtime.consoleAPICalled" && JSON.stringify(e.params.args).includes("image lente")).length;
  out.page_courante = await ev("document.querySelector('.page-field')?.value");
  await ev("document.querySelector('[aria-label=\"Gestionnaire de pages\"]')?.click(), true");
  for (let i = 0; i < 20 && (await ev("document.querySelectorAll('.pm-img').length")) < 3; i++) await sleep(500);
  out.vignettes_pages_ms = Date.now();
  out.vignettes_pages = await ev("document.querySelectorAll('.pm-img').length");
  await shot("18-headless-gestionnaire-vignettes");
  await ev("document.querySelector('[aria-label=\"Gestionnaire de pages\"]')?.click(), true");
  await sleep(500);
  out.mem_apres_parcours = await ev("({wasm_mo: +(dowzeNote.wasmMemory()/1048576).toFixed(1), js_mo: +(performance.memory?.usedJSHeapSize/1048576||0).toFixed(1)})");
  await shot("14-headless-pdf-200-pages");
  // 3. Latence : rejeu synthétique (stylet 240 Hz) par-dessus la page PDF.
  await ev("document.getElementById('ink').focus(); window.dispatchEvent(new KeyboardEvent('keydown',{key:'p'})); dowzeNote.resetStats(); dowzeNote.replay(40, true); true");
  await sleep(12000);
  out.latence = JSON.parse(await ev("dowzeNote.stats()"));
  out.mem_apres_rejeu = await ev("({wasm_mo: +(dowzeNote.wasmMemory()/1048576).toFixed(1)})");
  await shot("15-headless-rejeu");
  if (process.env.IMG) {
    const ib = fs.readFileSync(process.env.IMG).toString("base64");
    out.import_image = await ev(`(async()=>{const b=Uint8Array.from(atob(${JSON.stringify(ib)}),c=>c.charCodeAt(0)); return await dowzeNote.importBytes('photo.png', b, 'note');})()`);
    await sleep(1500);
    await shot("19-headless-image-inseree");
  }
  out.export_pdf = await ev("dowzeNote.exportTest('pdf')");
  out.export_ntb = await ev("dowzeNote.exportTest('ntb')");
  await ev("document.querySelector('[aria-label=\"Retour à la bibliothèque\"]')?.click(), true");
  await sleep(2500);
  out.vignette_note = await ev("[...document.querySelectorAll('.note-card')].some(c => c.textContent.includes('Cours 200 pages') && c.querySelector('.thumb img'))");
}
// 4. Hors ligne : rechargement sans réseau (service worker).
await send("Network.enable");
await send("Network.emulateNetworkConditions", { offline: true, latency: 0, downloadThroughput: -1, uploadThroughput: -1 });
await send("Page.navigate", { url: BASE });
out.hors_ligne = await waitFor("!!document.querySelector('.library') && !document.getElementById('boot')", 15000);
out.hors_ligne_notes = await ev("document.querySelectorAll('.note-card').length");
await sleep(800);
await shot("16-headless-hors-ligne");
await send("Network.emulateNetworkConditions", { offline: false, latency: 0, downloadThroughput: -1, uploadThroughput: -1 });
// 5. Mise à jour : nouvelle version du service worker → invite « Mettre à jour ».
if (DIST) {
  const p = `${DIST}/sw.mjs`;
  const src = fs.readFileSync(p, "utf8");
  fs.writeFileSync(p, src.replace(/const VERSION = "([^"]+)"/, (m, v) => `const VERSION = "${v}-maj"`));
  await ev("navigator.serviceWorker.getRegistration().then(r => r && r.update()).then(() => true)");
  out.invite_maj = await waitFor("!!document.querySelector('.banner.info')", 15000);
  await shot("17-headless-mise-a-jour");
  if (out.invite_maj) {
    await ev("[...document.querySelectorAll('.banner.info button')][0]?.click(), true");
    out.maj_appliquee = await waitFor("!document.querySelector('.banner.info') && !!window.__dowzeNoteTTI", 15000);
  }
  fs.writeFileSync(p, src);
}
console.log(JSON.stringify(out, null, 2));
ws.close();
process.exit(0);
