// Synchronisation de la bibliothèque et des assets entre deux navigateurs (deux profils
// Chromium, ports 9333 et 9334) et le serveur Dowze Note local : même compte (lien e-mail) ; A crée
// une note avec une image, une page PDF, un enregistrement et des traits ; B doit voir la note
// arriver dans sa bibliothèque, l'ouvrir avec des espaces réservés, puis recevoir les assets.
// Variables : SLOG (journal du serveur, lien de connexion), SHOTS, BASE.
import fs from "node:fs";
const BASE = process.env.BASE || "http://localhost:8093/";
const SLOG = process.env.SLOG;
const SHOTS = process.env.SHOTS;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const file = (f) => fs.readFileSync(new URL(`./gen/${f}`, import.meta.url)).toString("base64");

async function page(port, url = BASE, targetId) {
  const t = targetId ? { webSocketDebuggerUrl: `ws://127.0.0.1:${port}/devtools/page/${targetId}`, id: targetId } : await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" })).json();
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener("open", r));
  let id = 0; const p = new Map();
  ws.addEventListener("message", (m) => { const d = JSON.parse(m.data); if (d.id && p.has(d.id)) { p.get(d.id)(d); p.delete(d.id); } else if (d.method === "Runtime.consoleAPICalled") { const s = d.params.args.map((a) => a.value ?? a.description).join(" "); if (/panic|error|erreur/i.test(s)) console.log(`  [${port}]`, s.slice(0, 300)); } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (e) => { const r = await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true, userGesture: true }); return r.result?.exceptionDetails ? { error: r.result.exceptionDetails.exception?.description } : r.result?.result?.value; };
  await send("Page.enable"); await send("Runtime.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 820, deviceScaleFactor: 1, mobile: false });
  // Les textes attendus sont en français : langue du navigateur forcée (LOCALE pour une autre).
  const loc = process.env.LOCALE || "fr-FR";
  await send("Emulation.setLocaleOverride", { locale: loc });
  await send("Emulation.setUserAgentOverride", { userAgent: (await send("Browser.getVersion")).result.userAgent, acceptLanguage: loc }); // navigator.language
  const ready = async () => { for (let i = 0; i < 300 && !(await ev("!!window.__dowzeNoteTTI")); i++) await sleep(100); await sleep(600); };
  if (url) { await send("Page.navigate", { url }); await ready(); await ev("document.getElementById('welcome-start')?.click(), true"); await sleep(300); }
  const st = async () => JSON.parse(await ev("dowzeNote.state()"));
  const shot = async (n) => { if (!SHOTS) return; const r = await send("Page.captureScreenshot", { format: "jpeg", quality: 82 }); fs.writeFileSync(`${SHOTS}/${n}.jpg`, Buffer.from(r.result.data, "base64")); };
  const until = async (f, ms = 20000, stp = 250) => { const t0 = Date.now(); for (;;) { const v = await f(); if (v) return v; if (Date.now() - t0 > ms) return null; await sleep(stp); } };
  return { send, ev, st, shot, until, ready, id: t.id, port };
}

async function login(port, email) {
  const P = await page(port);
  await P.ev("window.dispatchEvent(new KeyboardEvent('keydown',{key:',',metaKey:true})), true");
  await sleep(500);
  await P.ev(`(()=>{const i=document.getElementById('login-email'); i.value=${JSON.stringify(email)}; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()`);
  await sleep(200);
  const before = fs.readFileSync(SLOG, "utf8").length;
  await P.ev("document.getElementById('login-send')?.click(), true");
  const link = await P.until(async () => fs.readFileSync(SLOG, "utf8").slice(before).match(/Some\("(http[^"]+magic-link\/callback[^"]+)"\)/)?.[1], 10000, 100);
  const t = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" })).json();
  const L = await page(port, null, t.id);
  await L.send("Page.navigate", { url: link });
  await L.until(async () => JSON.parse((await L.ev("window.dowzeNote && dowzeNote.state ? dowzeNote.state() : '{}'")) || "{}").account, 20000);
  await L.until(async () => { const s = JSON.parse(await L.ev("dowzeNote.syncState()")) || {}; return s.enabled && /jour|Synchronisé/.test(s.status); }, 20000);
  return L;
}

const out = {};
const email = `web-sync4-${Date.now()}@example.test`;
const A = await login(9333, email);
const B = await login(9334, email);
out.connexion = { A: JSON.parse(await A.ev("dowzeNote.syncState()")).status, B: JSON.parse(await B.ev("dowzeNote.syncState()")).status };

// A : note avec image, page PDF, enregistrement et traits.
await A.ev("document.getElementById('new-note')?.click(), true");
await sleep(1200);
await A.ev(`(()=>{const i=document.querySelector('.title-input'); i.value='Partage multimédia'; i.dispatchEvent(new Event('change',{bubbles:true})); return true;})()`);
await sleep(300);
const noteId = (await A.st()).note;
out.import_image = await A.ev(`dowzeNote.importBytes("photo.png", Uint8Array.from(atob(${JSON.stringify(file("photo.png"))}), c => c.charCodeAt(0)), "note")`);
out.import_pdf = await A.ev(`dowzeNote.importBytes("page1.pdf", Uint8Array.from(atob(${JSON.stringify(file("page1.pdf"))}), c => c.charCodeAt(0)), "note")`);
await A.ev("document.getElementById('ink').focus(); dowzeNote.replay(2, true); true");
await sleep(2500);
await A.ev("dowzeNote.audio('record'), true");
await A.until(async () => JSON.parse(await A.ev("dowzeNote.audioState()")).recording_state >= 2, 10000);
await sleep(3500);
await A.ev("dowzeNote.audio('stop'), true");
await A.until(async () => JSON.parse(await A.ev("dowzeNote.audioState()")).recordings.length > 0, 10000);
const sa = await A.st();
out.A = { entites: sa.entities, pages: sa.pages, enregistrements: JSON.parse(await A.ev("dowzeNote.audioState()")).recordings.length };
const t0 = Date.now();
await A.until(async () => { const s = JSON.parse(await A.ev("dowzeNote.syncState()")); return s.enabled && !s.pending && !s.error; }, 30000, 200);
out.A_envoye_ms = Date.now() - t0;
await A.shot("sync4-A");

// B : la note arrive dans la bibliothèque, puis les assets.
const t1 = Date.now();
const seen = await B.until(async () => (await B.st()).note_titles?.includes("Partage multimédia"), 30000, 300);
out.B_bibliotheque_ms = seen ? Date.now() - t1 : null;
// Réseau lent pour B le temps de voir les espaces réservés des assets.
await B.send("Network.enable");
await B.send("Network.emulateNetworkConditions", { offline: false, latency: 1500, downloadThroughput: 16000, uploadThroughput: 16000 });
await B.ev(`dowzeNote.openNote(${JSON.stringify(noteId)}), true`);
await sleep(800);
const first = await B.st();
out.B_ouverture = { entites: first.entities, pages: first.pages, assets_manquants: first.missing_assets };
await B.shot("sync4-B-reserves");
await B.send("Network.emulateNetworkConditions", { offline: false, latency: 0, downloadThroughput: -1, uploadThroughput: -1 });
const done = await B.until(async () => { const s = await B.st(); return s.entities >= sa.entities && (s.missing_assets || []).length === 0 ? s : null; }, 60000, 300);
out.B_assets_ms = done ? Date.now() - t1 : null;
await sleep(1500);
const sb = await B.st();
const ab = JSON.parse(await B.ev("dowzeNote.audioState()"));
out.B = { entites: sb.entities, pages: sb.pages, assets_manquants: sb.missing_assets, enregistrements: ab.recordings.length };
await B.ev("dowzeNote.audio('playFirst'), true");
await sleep(1500);
out.B_lecture = JSON.parse(await B.ev("dowzeNote.audioState()")).playback_state;
await B.shot("sync4-B");
out.meme_contenu = sb.entities === sa.entities && sb.pages === sa.pages && out.B.enregistrements === out.A.enregistrements;
// Statut de synchronisation sans erreur restée affichée (ancien « NotFound » à la création).
out.etat_sync = { A: (({ status, error, pending }) => ({ status, error, pending }))(JSON.parse(await A.ev("dowzeNote.syncState()"))), B: (({ status, error, pending }) => ({ status, error, pending }))(JSON.parse(await B.ev("dowzeNote.syncState()"))) };
console.log(JSON.stringify(out, null, 1));
process.exit(0);
