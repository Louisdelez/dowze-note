// Banc des correctifs de la phase 2 (Chromium sans tête, micro factice) : début
// d'enregistrement sans à-coups, reprise après fermeture de l'onglet, premières touches,
// import .apkg, pipette (repli), puis connexion par lien e-mail et synchronisation (deux profils).
import fs from "node:fs";
const BASE = process.env.BASE || "http://localhost:8093/";
const API = process.env.API || "http://127.0.0.1:8094";
const SLOG = process.env.SLOG;
const SHOTS = process.env.SHOTS;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function page(port, url = BASE, targetId) {
  const t = targetId ? { webSocketDebuggerUrl: `ws://127.0.0.1:${port}/devtools/page/${targetId}`, id: targetId } : await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" })).json();
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener("open", r));
  let id = 0; const p = new Map(); const logs = [];
  ws.addEventListener("message", (m) => { const d = JSON.parse(m.data); if (d.id && p.has(d.id)) { p.get(d.id)(d); p.delete(d.id); } else if (d.method === "Runtime.consoleAPICalled") { const s = d.params.args.map((a) => a.value ?? a.description).join(" "); logs.push(s); if (/panic|error|erreur|lente/i.test(s)) console.log(`  [${port} console]`, s.slice(0, 220)); } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (e) => { const r = await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true, userGesture: true }); return r.result?.exceptionDetails ? { error: r.result.exceptionDetails.exception?.description } : r.result?.result?.value; };
  await send("Page.enable"); await send("Runtime.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 820, deviceScaleFactor: 2, mobile: false });
  if (url) {
    await send("Page.navigate", { url });
    for (let i = 0; i < 300 && !(await ev("!!window.__dowzeNoteTTI")); i++) await sleep(100);
    await sleep(600);
    await ev("document.getElementById('welcome-start')?.click(), true");
    await sleep(400);
  }
  const st = async () => JSON.parse(await ev("dowzeNote.state()"));
  const shot = async (n) => { if (!SHOTS) return; const r = await send("Page.captureScreenshot", { format: "png" }); fs.writeFileSync(`${SHOTS}/${n}.png`, Buffer.from(r.result.data, "base64")); };
  const origin = async () => JSON.parse(await ev("JSON.stringify((r=>[r.left,r.top])(document.getElementById('ink').getBoundingClientRect()))"));
  const tap = async (x, y) => { const [ox, oy] = await origin(); await send("Input.dispatchMouseEvent", { type: "mousePressed", x: ox + x, y: oy + y, button: "left", buttons: 1, clickCount: 1 }); await send("Input.dispatchMouseEvent", { type: "mouseReleased", x: ox + x, y: oy + y, button: "left", buttons: 0, clickCount: 1 }); };
  const tool = (name) => ev(`(()=>{const b=[...document.querySelectorAll('#toolbox [aria-label]')].find(e=>e.getAttribute('aria-label').startsWith(${JSON.stringify(name)})); if(!b) return false; b.click(); return true;})()`);
  const newNote = async (title) => { await ev("document.querySelector('[aria-label=\"Retour à la bibliothèque\"]')?.click(), true"); await sleep(400); await ev("document.getElementById('new-note')?.click(), true"); await sleep(1200); if (title) await ev(`(()=>{const i=document.querySelector('.title-input'); i.value=${JSON.stringify(title)}; i.dispatchEvent(new Event('change',{bubbles:true})); return true;})()`); await sleep(200); };
  const waitReplay = async () => { for (let i = 0; i < 400; i++) { const v = await ev("window.dowzeNote && dowzeNote.stats ? dowzeNote.stats() : '{}'"); if (typeof v !== "string" || !JSON.parse(v).replaying) break; await sleep(100); } };
  return { ws, send, ev, st, shot, tap, tool, newNote, waitReplay, logs, id: t.id };
}

const out = {};
const step = async (name, f) => { try { out[name] = await f(); } catch (e) { out[name] = { erreur: String(e && e.stack || e) }; } console.log(name, JSON.stringify(out[name]).slice(0, 700)); };

if (!process.env.ONLY_LOGIN) {
  const A = await page(9333);
  await A.newNote("Audio sans à-coups");
  await A.tool("Stylo");

  // 1. Début d'enregistrement : images pendant la première seconde (écriture en cours).
  await step("debut_enregistrement", async () => {
    const r = [];
    await sleep(1500);
    r.push({ prechauffe: JSON.parse(await A.ev("dowzeNote.audioState()")).prepared });
    for (let k = 0; k < 3; k++) {
      await A.ev("document.getElementById('ink').focus(); dowzeNote.replay(12, true); true");
      await sleep(700);
      await A.ev("dowzeNote.resetStats(); dowzeNote.audio('record'), true");
      await sleep(1200);
      const s = JSON.parse(await A.ev("dowzeNote.stats()"));
      r.push({ essai: k + 1, ecart_images: s.frame_gap_ms, cpu: s.cpu_ms, latence: s.latency_ms, ecarts_longs: s.long_gaps, etat: JSON.parse(await A.ev("dowzeNote.audioState()")).recording_state });
      await A.waitReplay();
      await A.ev("dowzeNote.audio('stop'), true");
      await sleep(1800);
    }
    r.push({ enregistrements: JSON.parse(await A.ev("dowzeNote.audioState()")).recordings });
    return r;
  });

  // 2. Fermeture de l'onglet pendant une prise : reprise au démarrage suivant.
  await step("reprise_apres_fermeture", async () => {
    await A.newNote("Prise interrompue");
    const note = (await A.st()).note;
    await A.ev("dowzeNote.audio('record'), true");
    // Plus de 3 s : nb-audio écarte les prises de 3 s ou moins.
    await sleep(6200);
    const pendant = JSON.parse(await A.ev("dowzeNote.audioState()"));
    await A.send("Page.navigate", { url: "about:blank" });
    await sleep(800);
    const B = await page(9333);
    await sleep(2500);
    await B.ev(`dowzeNote.openNote(${JSON.stringify(note)}), true`);
    await sleep(1500);
    const apres = JSON.parse(await B.ev("dowzeNote.audioState()"));
    await B.shot("p3-01-prise-recuperee");
    A.ws.close();
    globalThis.A2 = B;
    return { pendant_ms: pendant.elapsed_ms, recuperes: apres.recordings, duree_ms: apres.duration_ms, toasts: B.logs.filter((l) => /récupér/i.test(l)).slice(0, 2) };
  });
  const P = globalThis.A2;

  // 3. Premières touches juste après la création d'une zone de texte (sans attendre).
  await step("premieres_touches", async () => {
    await P.newNote("Touches rapides");
    await P.tool("Texte");
    await sleep(150);
    await P.tap(320, 260);
    await P.send("Input.insertText", { text: "Vite" });
    await P.send("Input.insertText", { text: " écrit" });
    await sleep(800);
    const d = JSON.parse(await P.ev("dowzeNote.textDebug()")).session;
    await P.shot("p3-02-premieres-touches");
    return { texte: d?.model_blocks, edition: d?.editing };
  });

  // 4. Import .apkg (lecteur SQLite pur Rust).
  await step("apkg", async () => {
    await P.ev("window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'})), true");
    const b64 = fs.readFileSync(new URL("./gen/paquet.apkg", import.meta.url)).toString("base64");
    const r = await P.ev(`dowzeNote.studyImport('paquet.apkg', Uint8Array.from(atob('${b64}'),c=>c.charCodeAt(0)))`);
    await sleep(500);
    const cartes = await P.ev("document.querySelectorAll('.card-row').length");
    const premieres = await P.ev("[...document.querySelectorAll('.card-row')].slice(0,3).map(r=>r.textContent.slice(0,60))");
    await P.shot("p3-03-apkg");
    await P.ev("document.querySelector('[aria-label=\"Fermer les cartes d\\'étude\"]')?.click(), true");
    return { deck: r, cartes, premieres };
  });

  // 5. Pipette : API du navigateur détectée ; repli par pixel du canevas.
  await step("pipette", async () => {
    await P.newNote("Pipette");
    const b64 = fs.readFileSync(new URL("./gen/photo.png", import.meta.url)).toString("base64");
    await P.ev(`(async()=>{const b=Uint8Array.from(atob(${JSON.stringify(b64)}),c=>c.charCodeAt(0)); return await dowzeNote.importBytes('photo.png', b, 'note');})()`);
    await sleep(1200);
    await P.ev("window.dispatchEvent(new KeyboardEvent('keydown',{key:'a',metaKey:true})), true");
    await sleep(300);
    const b = (await P.st()).selection_bounds;
    await P.ev("window.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape'})), true");
    await P.tool("Stylo");
    const avant = (await P.st()).tool_color;
    await P.ev("dowzeNote.armPick(), true");
    await P.tap((b[0] + b[2]) / 2, b[1] + 12);
    await sleep(1000);
    const apres = (await P.st()).tool_color;
    return { api_eyedropper: await P.ev("'EyeDropper' in window"), avant, apres };
  });
  P.ws.close();
}

// 6. Connexion par lien e-mail et synchronisation entre deux profils.
if (SLOG) await step("connexion_sync", async () => {
  const email = `web-${Date.now()}@example.test`;
  const login = async (Q, port) => {
    await Q.ev("document.querySelector('[aria-label=\"Retour à la bibliothèque\"]')?.click(), true");
    await sleep(300);
    await Q.ev("window.dispatchEvent(new KeyboardEvent('keydown',{key:',',metaKey:true})), true");
    await sleep(500);
    await Q.ev(`(()=>{const i=document.getElementById('login-email'); i.value=${JSON.stringify(email)}; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()`);
    await sleep(200);
    const before = fs.readFileSync(SLOG, "utf8").length;
    await Q.ev("document.getElementById('login-send')?.click(), true");
    let link = null;
    for (let i = 0; i < 100 && !link; i++) { await sleep(100); const m = fs.readFileSync(SLOG, "utf8").slice(before).match(/Some\("(http[^"]+magic-link\/callback[^"]+)"\)/); if (m) link = m[1]; }
    const sent = await Q.ev("document.getElementById('login-sent')?.textContent");
    await Q.shot(`p3-04-connexion-${port}`);
    // Le lien s'ouvre dans un nouvel onglet du même navigateur (comme depuis la messagerie).
    const t = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: "PUT" })).json();
    const L = await page(port, null, t.id);
    await L.send("Page.navigate", { url: link });
    for (let i = 0; i < 200; i++) { if (JSON.parse((await L.ev("window.dowzeNote && dowzeNote.state ? dowzeNote.state() : '{}'")) || "{}").account) break; await sleep(150); }
    await sleep(1500);
    return { L, link: !!link, sent };
  };
  const A = await page(9333);
  await A.newNote("Note du compte A");
  await A.tool("Stylo");
  await A.ev("document.getElementById('ink').focus(); dowzeNote.replay(3, true); true");
  await A.waitReplay();
  const noteA = (await A.st()).note;
  const la = await login(A, 9333);
  const SA = la.L;
  const B = await page(9334);
  const lb = await login(B, 9334);
  const SB = lb.L;
  await sleep(2000);
  const titresB = (await SB.st()).note_titles;
  await SA.ev(`dowzeNote.openNote(${JSON.stringify(noteA)}), true`);
  await sleep(1500);
  await SB.ev(`dowzeNote.openNote(${JSON.stringify(noteA)}), true`);
  console.log("  A:", JSON.stringify(await SA.st()).slice(0, 400));
  console.log("  B:", JSON.stringify(await SB.st()).slice(0, 400));
  console.log("  syncA:", await SA.ev("dowzeNote.syncState()"), "syncB:", await SB.ev("dowzeNote.syncState()"));
  let conv = null;
  for (let i = 0; i < 100; i++) { const a = await SA.st(), b = await SB.st(); if (a.entities && a.entities === b.entities) { conv = [a.entities, b.entities, i * 150]; break; } await sleep(150); }
  await SB.tool("Stylo");
  await SB.ev("document.getElementById('ink').focus(); dowzeNote.replay(2, true); true");
  await SB.waitReplay();
  let conv2 = null;
  for (let i = 0; i < 100; i++) { const a = await SA.st(), b = await SB.st(); if (a.entities === b.entities) { conv2 = [a.entities, b.entities, i * 150]; break; } await sleep(150); }
  await SA.shot("p3-05-compte-A"); await SB.shot("p3-06-compte-B");
  return {
    lien_A: la.link, lien_B: lb.link, envoye: la.sent,
    compte_A: (await SA.st()).account, compte_B: (await SB.st()).account,
    sync_A: JSON.parse(await SA.ev("dowzeNote.syncState()")), sync_B: JSON.parse(await SB.ev("dowzeNote.syncState()")),
    titres_B: titresB, convergence_A_vers_B: conv, convergence_B_vers_A: conv2,
  };
});
console.log(JSON.stringify(out, null, 2));
process.exit(0);
