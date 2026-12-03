// Convergence de la synchronisation entre deux profils de navigateur (deux Chromium sans tête,
// deux IndexedDB) et le serveur Dowze Note local. Prépare : compte de test, appareils, note côté
// serveur ; A crée la note et écrit, B restaure l'archive de A (même identifiant de note), puis
// chacun écrit et l'autre doit recevoir les traits.
import fs from "node:fs";
import { execFileSync } from "node:child_process";
const API = process.env.API || "http://127.0.0.1:8094";
const WS = API.replace("http", "ws") + "/v1/sync";
const BASE = process.env.BASE || "http://localhost:8093/";
const DB = process.env.DB || "postgres://dowze_note@127.0.0.1:55432/dowze_note_web_p2";
const SHOTS = process.env.SHOTS;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const H = { "content-type": "application/json", "dowze-note-client": "dowze-note-web/0.1.0 (1)" };
const post = async (path, body, token) => (await fetch(API + path, { method: "POST", headers: token ? { ...H, authorization: `Bearer ${token}` } : H, body: JSON.stringify(body) })).json();
const dashed = (h) => `${h.slice(0, 8)}-${h.slice(8, 12)}-${h.slice(12, 16)}-${h.slice(16, 20)}-${h.slice(20)}`;
const psql = (sql) => execFileSync("psql", [DB, "-tAc", sql]).toString().trim();

async function page(port) {
  const t = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" })).json();
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener("open", r));
  let id = 0; const p = new Map();
  ws.addEventListener("message", (m) => { const d = JSON.parse(m.data); if (d.id && p.has(d.id)) { p.get(d.id)(d); p.delete(d.id); } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (e) => { const r = await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true }); return r.result?.exceptionDetails ? { error: r.result.exceptionDetails.exception?.description } : r.result?.result?.value; };
  await send("Page.enable"); await send("Runtime.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 1100, height: 760, deviceScaleFactor: 1, mobile: false });
  await send("Page.navigate", { url: BASE });
  for (let i = 0; i < 200 && !(await ev("!!window.__dowzeNoteTTI")); i++) await sleep(100);
  await sleep(600);
  await ev("document.getElementById('welcome-start')?.click(), true");
  await sleep(400);
  const shot = async (n) => { if (!SHOTS) return; const r = await send("Page.captureScreenshot", { format: "png" }); fs.writeFileSync(`${SHOTS}/${n}.png`, Buffer.from(r.result.data, "base64")); };
  return { send, ev, shot, st: async () => JSON.parse(await ev("dowzeNote.state()")) };
}

const out = {};
// Compte de test (serveur local de développement).
const email = `web-p2-${Date.now()}@example.test`;
const reg = await post("/v1/auth/register", { email, password: "mot-de-passe-de-test-web" });
const token = reg?.tokens?.access_token;
out.compte = !!token;
const lib = await (await fetch(API + "/v1/library", { headers: { ...H, authorization: `Bearer ${token}` } })).json();
const wsId = lib.workspaces?.[0]?.workspace_id;
const userId = psql(`select user_id from users where email = '${email}'`);

const A = await page(9333);
const B = await page(9334);
// A : nouvelle note avec des traits.
await A.ev("document.getElementById('new-note')?.click(), true");
await sleep(1500);
await A.ev("(()=>{const i=document.querySelector('.title-input'); i.value='Note partagée'; i.dispatchEvent(new Event('change',{bubbles:true})); return true;})()");
await A.ev("document.getElementById('ink').focus(); dowzeNote.replay(3, true); true");
await sleep(3000);
const sa = await A.st();
out.note = sa.note;
// Note créée côté serveur (même identifiant), appareils des deux profils rattachés au compte.
const mut = await post("/v1/library/mutations", { mutations: [{ mutation_id: crypto.randomUUID(), issued_at_ms: Date.now(), type: "note.create", args: { note_id: dashed(sa.note), workspace_id: wsId, title: "Note partagée" } }] }, token);
out.note_serveur = JSON.stringify(mut).slice(0, 160);
// B : archive de A restaurée (même note), ouverte.
const zip = await A.ev("(()=>{const b=dowzeNote.libraryExport(); return Array.from(b);})()");
out.archive = zip.length;
out.restauration_B = await B.ev(`dowzeNote.libraryRestore(new Uint8Array(${JSON.stringify(zip)}))`);
await sleep(800);
await B.ev(`dowzeNote.openNote(${JSON.stringify(sa.note)}), true`);
await sleep(1500);
const sb = await B.st();
out.B_meme_note = sb.note === sa.note;
for (const [n, s] of [["A", sa], ["B", sb]]) {
  psql(`insert into devices (device_id, user_id, name, platform, app_version, created_at_ms, last_seen_ms) values ('${dashed(s.device)}', '${userId}', 'Navigateur ${n}', 'web', '0.1.0', ${Date.now()}, ${Date.now()}) on conflict do nothing`);
}
// Synchronisation activée des deux côtés.
await A.ev(`dowzeNote.configureSync(${JSON.stringify(WS)}, ${JSON.stringify(token)}), true`);
await B.ev(`dowzeNote.configureSync(${JSON.stringify(WS)}, ${JSON.stringify(token)}), true`);
for (let i = 0; i < 60; i++) { const a = JSON.parse(await A.ev("dowzeNote.syncState()")); const b = JSON.parse(await B.ev("dowzeNote.syncState()")); if (a.status === "Synchronisé" && b.status === "Synchronisé") break; await sleep(250); }
out.statut = { A: JSON.parse(await A.ev("dowzeNote.syncState()")), B: JSON.parse(await B.ev("dowzeNote.syncState()")) };
const e0 = { A: (await A.st()).entities, B: (await B.st()).entities };
// A écrit, B doit recevoir ; puis B écrit, A doit recevoir.
await A.ev("document.getElementById('ink').focus(); dowzeNote.replay(4, true); true");
await sleep(4000);
let t0 = Date.now(); let ok = false;
while (Date.now() - t0 < 15000) { if ((await B.st()).entities === (await A.st()).entities) { ok = true; break; } await sleep(200); }
out.A_vers_B = { ok, ms: Date.now() - t0, A: (await A.st()).entities, B: (await B.st()).entities, avant: e0 };
await B.ev("document.getElementById('ink').focus(); dowzeNote.replay(2, true); true");
await sleep(3000);
t0 = Date.now(); ok = false;
while (Date.now() - t0 < 15000) { if ((await B.st()).entities === (await A.st()).entities) { ok = true; break; } await sleep(200); }
out.B_vers_A = { ok, ms: Date.now() - t0, A: (await A.st()).entities, B: (await B.st()).entities };
await A.shot("p2-27-sync-A");
await B.shot("p2-28-sync-B");
out.statut_fin = { A: JSON.parse(await A.ev("dowzeNote.syncState()")), B: JSON.parse(await B.ev("dowzeNote.syncState()")) };
console.log(JSON.stringify(out, null, 2));
process.exit(0);
