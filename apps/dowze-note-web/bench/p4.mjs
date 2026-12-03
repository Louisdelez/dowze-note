// Banc des fonctions branchées sur nb-app (phase 3 web) contre le serveur Dowze Note local et des
// fournisseurs factices (bench/mock/providers.py) : connexion, transcription par le serveur
// (recherche → lecture à l'instant), reconnaissance (écriture → texte, OCR d'une image, graphe),
// Learn (synthèse insérée, quiz) et chat (flux, outils), calendrier (OAuth par redirection,
// « À venir », carte de rappel, note d'événement), abonnement (porte, Stripe Checkout factice,
// retour sur la route de l'app, portail).
// Chromium sans tête : --remote-debugging-port=9333 --use-fake-device-for-media-stream
//   --use-fake-ui-for-media-stream --autoplay-policy=no-user-gesture-required
// Variables : SLOG (journal du serveur), SHOTS (captures), BASE, API, MOCK.
import fs from "node:fs";
const BASE = process.env.BASE || "http://localhost:8093/";
const SLOG = process.env.SLOG;
const SHOTS = process.env.SHOTS;
const PORT = Number(process.env.PORT || 9333);
const ONLY = (process.env.ONLY || "").split(",").filter(Boolean);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const gen = (f) => JSON.parse(fs.readFileSync(new URL(`./gen/${f}`, import.meta.url), "utf8"));

async function page(url = BASE, targetId) {
  const t = targetId ? { webSocketDebuggerUrl: `ws://127.0.0.1:${PORT}/devtools/page/${targetId}`, id: targetId } : await (await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: "PUT" })).json();
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener("open", r));
  let id = 0; const p = new Map(); const logs = [];
  ws.addEventListener("message", (m) => { const d = JSON.parse(m.data); if (d.id && p.has(d.id)) { p.get(d.id)(d); p.delete(d.id); } else if (d.method === "Runtime.consoleAPICalled") { const s = d.params.args.map((a) => a.value ?? a.description).join(" "); logs.push(s); if (/panic|error|erreur|lent/i.test(s)) console.log("  [console]", s.slice(0, 240)); } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (e) => { const r = await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true, userGesture: true }); return r.result?.exceptionDetails ? { error: r.result.exceptionDetails.exception?.description } : r.result?.result?.value; };
  await send("Page.enable"); await send("Runtime.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 820, deviceScaleFactor: 2, mobile: false });
  // Les textes attendus sont en français : langue du navigateur forcée (LOCALE pour une autre).
  const loc = process.env.LOCALE || "fr-FR";
  await send("Emulation.setLocaleOverride", { locale: loc });
  await send("Emulation.setUserAgentOverride", { userAgent: (await send("Browser.getVersion")).result.userAgent, acceptLanguage: loc }); // navigator.language
  const ready = async () => { for (let i = 0; i < 300 && !(await ev("!!window.__dowzeNoteTTI")); i++) await sleep(100); await sleep(600); };
  if (url) {
    await send("Page.navigate", { url });
    await ready();
    await ev("document.getElementById('welcome-start')?.click(), true");
    await sleep(400);
  }
  const st = async () => JSON.parse(await ev("dowzeNote.state()"));
  const J = async (e) => { const v = await ev(e); try { return JSON.parse(v); } catch (_) { return v; } };
  const shot = async (n) => { if (!SHOTS) return; const r = await send("Page.captureScreenshot", { format: "jpeg", quality: 82 }); fs.writeFileSync(`${SHOTS}/${n}.jpg`, Buffer.from(r.result.data, "base64")); };
  const origin = async () => JSON.parse(await ev("JSON.stringify((r=>[r.left,r.top])(document.getElementById('ink').getBoundingClientRect()))"));
  // Stylet (le doigt et la souris font défiler tant que « Écrire avec la souris » est coupé).
  const mouse = (type, x, y, buttons) => send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1, pointerType: "pen", force: buttons ? 0.5 : 0 });
  const draw = async (strokes, dx, dy) => {
    const [ox, oy] = await origin();
    for (const s of strokes) {
      if (!s.length) continue;
      await mouse("mousePressed", ox + dx + s[0][0], oy + dy + s[0][1], 1);
      for (const [x, y] of s.slice(1)) await mouse("mouseMoved", ox + dx + x, oy + dy + y, 1);
      const l = s[s.length - 1];
      await mouse("mouseReleased", ox + dx + l[0], oy + dy + l[1], 0);
    }
  };
  const tool = (name) => ev(`(()=>{const b=[...document.querySelectorAll('#toolbox [aria-label]')].find(e=>e.getAttribute('aria-label').startsWith(${JSON.stringify(name)})); if(!b) return false; b.click(); return true;})()`);
  const closeModals = async () => { for (let i = 0; i < 3; i++) { const c = await ev("(()=>{const b=document.querySelector('.modal [aria-label=\"Fermer\"], .modal [aria-label=\"Fermer les réglages\"]'); if(b){b.click(); return true;} const s=document.querySelector('.scrim'); if(s){s.click(); return true;} return false;})()"); if (!c) break; await sleep(250); } };
  const back = async () => { await closeModals(); await ev("document.querySelector('[aria-label=\"Retour à la bibliothèque\"]')?.click(), true"); await sleep(400); };
  const newNote = async (title) => { await back(); await ev("document.getElementById('new-note')?.click(), true"); await sleep(1200); if (title) await ev(`(()=>{const i=document.querySelector('.title-input'); if(!i) return false; i.value=${JSON.stringify(title)}; i.dispatchEvent(new Event('change',{bubbles:true})); return true;})()`); await sleep(300); };
  const key = (k, meta = false) => ev(`window.dispatchEvent(new KeyboardEvent('keydown',{key:${JSON.stringify(k)},metaKey:${meta},bubbles:true})), true`);
  const click = (sel) => ev(`(()=>{const e=document.querySelector(${JSON.stringify(sel)}); if(!e) return false; e.click(); return true;})()`);
  const clickText = (text, sel = "button") => ev(`(()=>{const e=[...document.querySelectorAll(${JSON.stringify(sel)})].find(b=>b.textContent.includes(${JSON.stringify(text)}) && !b.disabled); if(!e) return false; e.click(); return true;})()`);
  const until = async (f, ms = 15000, step = 200) => { const t0 = Date.now(); for (;;) { let v = null; try { v = await f(); } catch (_) {} if (v) return v; if (Date.now() - t0 > ms) return null; await sleep(step); } };
  const href = async () => String((await ev("location.href")) ?? "");
  return { ws, send, ev, J, st, shot, draw, tool, back, closeModals, mouse, origin, newNote, key, click, clickText, until, ready, href, logs, id: t.id };
}

const out = {};
const step = async (name, f) => {
  if (ONLY.length && !ONLY.includes(name)) return;
  const t0 = Date.now();
  try { out[name] = await f(); } catch (e) { out[name] = { erreur: String((e && e.stack) || e) }; }
  console.log(`${name} (${((Date.now() - t0) / 1000).toFixed(1)} s)`, JSON.stringify(out[name]).slice(0, 900));
};

// 0. Connexion par lien e-mail (le lien s'ouvre dans un nouvel onglet : il devient l'onglet de travail).
let P = await page();
await step("connexion", async () => {
  if (!SLOG) return "SLOG absent";
  const email = `web-p4-${Date.now()}@example.test`;
  await P.key(",", true);
  await sleep(500);
  await P.ev(`(()=>{const i=document.getElementById('login-email'); i.value=${JSON.stringify(email)}; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()`);
  await sleep(200);
  const before = fs.readFileSync(SLOG, "utf8").length;
  await P.click("#login-send");
  const link = await P.until(async () => fs.readFileSync(SLOG, "utf8").slice(before).match(/Some\("(http[^"]+magic-link\/callback[^"]+)"\)/)?.[1], 10000, 100);
  const t = await (await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: "PUT" })).json();
  const L = await page(null, t.id);
  await L.send("Page.navigate", { url: link });
  await L.until(async () => JSON.parse((await L.ev("window.dowzeNote && dowzeNote.state ? dowzeNote.state() : '{}'")) || "{}").account, 20000, 200);
  await sleep(1500);
  P = L;
  return { email, compte: (await P.st()).account };
});

// 1. Abonnement : porte (limite de notes du plan gratuit), Stripe Checkout factice, retour.
await step("abonnement", async () => {
  const b0 = await P.J("dowzeNote.billing()");
  let paywall = null;
  for (let i = 0; i < 7 && !paywall; i++) {
    await P.newNote(`Note ${i + 1}`);
    const b = await P.J("dowzeNote.billing()");
    if (b.paywall) paywall = b.paywall;
  }
  await P.shot("p4-01-incitation");
  const cta = await P.ev("document.getElementById('paywall-primary')?.textContent");
  await P.click("#paywall-primary");
  // Page de paiement de test → « Payer (test) » → retour sur <app>/billing/success → app.
  const onPay = await P.until(async () => (await P.href()).includes("/pay/"), 15000);
  await P.shot("p4-02-paiement-test");
  await P.click("#pay");
  await P.until(async () => (await P.href()).startsWith(BASE) && (await P.ev("!!window.__dowzeNoteTTI")), 20000);
  await P.ready();
  const back = await P.ev("location.href");
  const b1 = await P.until(async () => { const b = await P.J("dowzeNote.billing()"); return b.view?.plan?.paid ? b : null; }, 30000, 1000);
  await sleep(500);
  await P.shot("p4-03-abonne");
  // Portail : URL demandée au serveur, retour sur <app>/billing.
  await P.clickText("Gérer l'abonnement");
  const portal = await P.until(async () => (await P.href()).includes("/portal"), 15000);
  await P.click("#back");
  await P.until(async () => (await P.href()).startsWith(BASE) && (await P.ev("!!window.__dowzeNoteTTI")), 20000);
  await P.ready();
  return { avant: b0.view?.plan?.plan_name, incitation: paywall, bouton: cta, page_paiement: !!onPay, retour: back, apres: b1?.view?.plan?.plan_name, payant: !!b1?.view?.plan?.paid, portail: !!portal, revenu: await P.ev("location.pathname") };
});

// 2. Transcription par le serveur : enregistrement, tâche, segments, recherche → lecture.
await step("transcription", async () => {
  await P.newNote("Cours enregistré");
  await sleep(1500); // note créée sur le serveur (mutation) avant l'envoi de l'asset
  await P.ev("dowzeNote.audio('record'), true");
  await P.until(async () => (await P.J("dowzeNote.audioState()")).recording_state >= 2, 10000);
  await sleep(4000);
  await P.ev("dowzeNote.audio('stop'), true");
  await P.until(async () => (await P.J("dowzeNote.audioState()")).recordings.length > 0, 10000);
  await sleep(1500);
  const t0 = Date.now();
  await P.ev("dowzeNote.transcribe(0), true");
  const tr = await P.until(async () => { const v = await P.J("dowzeNote.transcripts()"); const s = v.sections?.[0]; return s && (s.segments.length || s.state === 7 || s.state === 6) ? v : null; }, 60000, 500);
  const ms = Date.now() - t0;
  await P.click("[aria-label='Enregistrements']");
  await sleep(500);
  await P.ev("(()=>{const i=document.querySelector('.tr-search'); i.value='démonstration'; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await sleep(500);
  await P.shot("p4-04-transcription");
  const hits = await P.J("dowzeNote.transcriptSeek('démonstration')");
  await sleep(1200);
  const a = await P.J("dowzeNote.audioState()");
  await P.ev("dowzeNote.audio('play'), true");
  return { duree_ms: ms, section: tr?.sections?.[0] && { etat: tr.sections[0].state, erreur: tr.sections[0].error, segments: tr.sections[0].segments.slice(0, 2) }, resultats: hits.length, lecture: a.playback_state, position_ms: a.position_ms };
});

// 2b. Transcription en direct (§14.2, WebSocket) : morceaux Ogg toutes les 3 s, segments
// provisoires puis définitifs, transcription rattachée à l'enregistrement à l'arrêt.
await step("direct", async () => {
  await P.newNote("Cours en direct");
  await sleep(1500);
  if (!(await P.J("dowzeNote.liveState()")).enabled) await P.ev("dowzeNote.liveToggle(), true");
  await P.ev("dowzeNote.audio('record'), true");
  await P.until(async () => (await P.J("dowzeNote.audioState()")).recording_state >= 2, 10000);
  const t0 = Date.now();
  const first = await P.until(async () => { const s = await P.J("dowzeNote.liveState()"); return (s.finals?.length || s.partial?.length) ? s : null; }, 20000, 200);
  const first_ms = Date.now() - t0;
  const caption = await P.until(async () => await P.ev("document.querySelector('.live-caption .live-final') ? document.querySelector('.live-caption').textContent : null"), 8000, 200);
  await sleep(5000);
  await P.shot("p4-04b-direct");
  const during = await P.J("dowzeNote.liveState()");
  await P.ev("dowzeNote.audio('stop'), true");
  const fin = await P.until(async () => { const s = await P.J("dowzeNote.liveState()"); return s.stopped || !s.active ? s : null; }, 20000, 300);
  const tr = await P.until(async () => { const v = await P.J("dowzeNote.transcripts()"); const s = v.sections?.[0]; return s && s.segments.length ? v : null; }, 20000, 500);
  return { premier_segment_ms: first && first_ms, pendant: { morceaux: during.chunks, definitifs: during.finals, provisoires: during.partial }, sous_titre: caption, fin, rattachee: tr?.sections?.[0] && { etat: tr.sections[0].state, n: tr.sections[0].segments.length, debut: tr.sections[0].segments.slice(0, 3).map((x) => x[1] ?? x.text) } };
});

// 3. Reconnaissance : écriture → texte (PP-OCRv5 dans le worker), graphe, OCR d'une image.
await step("reconnaissance", async () => {
  await P.newNote("Écriture");
  await P.tool("Stylo");
  await sleep(300);
  await P.draw(gen("ink-bonjour.json"), 120, 120);
  await sleep(500);
  await P.shot("p4-05-ecriture");
  await P.key("a", true);
  await sleep(300);
  const t0 = Date.now();
  await P.ev("dowzeNote.convert('text'), true");
  await P.until(async () => !(await P.J("dowzeNote.recognizeState()")).busy, 120000, 300);
  const conv_ms = Date.now() - t0;
  await sleep(500);
  await P.shot("p4-06-ecriture-texte");
  const s1 = await P.st();
  // Seconde conversion (modèle déjà chargé) : temps de la reconnaissance seule.
  await P.key("z", true);
  await sleep(500);
  await P.key("a", true);
  const t1 = Date.now();
  await P.ev("dowzeNote.convert('text'), true");
  await P.until(async () => !(await P.J("dowzeNote.recognizeState()")).busy, 60000, 100);
  const conv2_ms = Date.now() - t1;
  const texts = await P.ev("dowzeNote.noteText()");
  // Graphe depuis l'écriture.
  await P.newNote("Graphe");
  await P.tool("Stylo");
  await P.draw(gen("ink-graph.json"), 120, 120);
  await P.key("a", true);
  await sleep(300);
  await P.ev("dowzeNote.convert('graph'), true");
  await P.until(async () => !(await P.J("dowzeNote.recognizeState()")).busy, 60000, 300);
  await sleep(800);
  const sg = await P.st();
  await P.shot("p4-07-graphe");
  // Éditeur de graphe : nouveau graphe par l'insertion.
  const g2 = await P.ev("dowzeNote.insertGraph('sin(x)')");
  await sleep(500);
  // OCR d'une image importée dans la note.
  await P.newNote("Image scannée");
  const b64 = fs.readFileSync(new URL("./gen/scan.png", import.meta.url)).toString("base64");
  await P.ev(`dowzeNote.importBytes("scan.png", Uint8Array.from(atob(${JSON.stringify(b64)}), c => c.charCodeAt(0)), "note")`);
  const t2 = Date.now();
  await sleep(800);
  await P.until(async () => !(await P.J("dowzeNote.recognizeState()")).ocr, 120000, 300);
  const ocr_ms = Date.now() - t2;
  await P.back();
  await P.ev("(()=>{const i=document.querySelector('input[type=search]'); i.value='bibliothèque'; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await sleep(1200);
  await P.shot("p4-08-ocr-recherche");
  const found = await P.ev("[...document.querySelectorAll('.note-card, .note-row')].map(e=>e.textContent.slice(0,80))");
  await P.ev("(()=>{const i=document.querySelector('input[type=search]'); i.value=''; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  return { conversion_ms: conv_ms, conversion_cache_chaud_ms: conv2_ms, etat: await P.J("dowzeNote.recognizeState()"), entites_texte: s1.entities, blocs: texts, graphe: sg.entities, graphe_insere: g2, ocr_ms, recherche_ocr: found };
});

// 3a. Plan accessible de la note : l'écriture reconnue par l'index (au repos) y est lue.
await step("plan_ecriture", async () => {
  await P.newNote("Plan accessible");
  await P.tool("Stylo");
  await sleep(300);
  await P.draw(gen("ink-bonjour.json"), 120, 120);
  const t0 = Date.now();
  const txt = await P.until(async () => { const t = await P.ev("document.getElementById('note-outline')?.textContent || ''"); return /reconnue :.*(bon|monde)|handwriting:.*(bon|monde)/i.test(t) ? t : null; }, 90000, 1000);
  return { ms: txt && Date.now() - t0, plan: String(txt || (await P.ev("document.getElementById('note-outline')?.textContent"))).replace(/\s+/g, " ").slice(-160) };
});

// 3b. Reconnaisseur cyrillique chargé à la demande (langue d'écriture russe).
await step("cyrillique", async () => {
  const before = await P.J("dowzeNote.recognizeState()");
  await P.newNote("Конспект");
  const part = await P.ev("dowzeNote.recognizeLanguage('ru')");
  const b64 = fs.readFileSync(new URL("./gen/scan-ru.png", import.meta.url)).toString("base64");
  await P.ev(`dowzeNote.importBytes("scan-ru.png", Uint8Array.from(atob(${JSON.stringify(b64)}), c => c.charCodeAt(0)), "note")`);
  const t0 = Date.now();
  await sleep(800);
  await P.until(async () => !(await P.J("dowzeNote.recognizeState()")).ocr, 120000, 300);
  const ms = Date.now() - t0;
  const after = await P.J("dowzeNote.recognizeState()");
  await P.back();
  await P.ev("(()=>{const i=document.querySelector('input[type=search]'); i.value='библиотеке'; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await sleep(1200);
  const found = await P.ev("[...document.querySelectorAll('.note-card, .note-row')].map(e=>e.textContent.slice(0,80))");
  await P.ev("(()=>{const i=document.querySelector('input[type=search]'); i.value=''; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await P.ev("dowzeNote.recognizeLanguage('fr'), true");
  return { partie: part, charges_avant: before.loaded, charges_apres: after.loaded, ocr_ms: ms, recherche: found };
});

// 4. Learn : synthèse insérée, quiz ; chat en flux avec outils.
await step("learn", async () => {
  await P.newNote("Photosynthèse");
  await P.tool("Texte");
  await sleep(200);
  { const [ox, oy] = await P.origin(); await P.send("Input.dispatchMouseEvent", { type: "mousePressed", x: ox + 150, y: oy + 200, button: "left", buttons: 1, clickCount: 1 }); await P.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: ox + 150, y: oy + 200, button: "left", buttons: 0, clickCount: 1 }); }
  await sleep(500);
  await P.ev("dowzeNote.textInsert && dowzeNote.textInsert('La photosynthèse transforme la lumière en énergie chimique. Les plantes captent le dioxyde de carbone et rejettent du dioxygène. La chlorophylle absorbe surtout le bleu et le rouge. '.repeat(25)), true");
  await sleep(2500);
  await P.ev("dowzeNote.learnCmd('open', ''), true");
  await sleep(800);
  const t0 = Date.now();
  await P.ev("dowzeNote.learnCmd('job', 'summary'), true");
  const sum = await P.until(async () => { const l = await P.J("dowzeNote.learn()"); const j = l.jobs.find((x) => x.kind === "summary"); return j && /succeeded|failed/.test(j.state) ? j : null; }, 60000, 300);
  const sum_ms = Date.now() - t0;
  await P.shot("p4-09-learn-synthese");
  await P.ev("dowzeNote.learnCmd('insert', 'summary'), true");
  await sleep(600);
  await P.ev("dowzeNote.learnCmd('tab', 'quiz'), true");
  await P.ev("dowzeNote.learnCmd('job', 'quiz'), true");
  const quiz = await P.until(async () => { const l = await P.J("dowzeNote.learn()"); const j = l.jobs.find((x) => x.kind === "quiz"); return j && /succeeded|failed/.test(j.state) ? j : null; }, 60000, 300);
  await P.ev("dowzeNote.learnCmd('quiz', ''), true");
  await sleep(400);
  await P.ev("dowzeNote.learnCmd('answer', '0'), true");
  await sleep(400);
  await P.shot("p4-10-quiz");
  const q = (await P.J("dowzeNote.learn()")).quiz;
  // Chat : réservé à l'offre « Étude Max » (porte, puis achat par Stripe Checkout factice).
  const noteL = (await P.st()).note;
  await P.ev("dowzeNote.learnCmd('tab', 'chat'), true");
  await sleep(600);
  await P.ev("dowzeNote.learnCmd('send', 'Bonjour'), true");
  await sleep(400);
  const gate = (await P.J("dowzeNote.billing()")).paywall;
  await P.shot("p4-11a-porte-chat");
  await P.closeModals();
  await P.ev("dowzeNote.buy('study_max', 'monthly'), true");
  await P.until(async () => (await P.href()).includes("/pay/"), 15000);
  await P.click("#pay");
  await P.until(async () => (await P.href()).startsWith(BASE) && (await P.ev("!!window.__dowzeNoteTTI")), 20000);
  await P.ready();
  await P.until(async () => (await P.J("dowzeNote.billing()")).view?.plan?.plan === "study_max", 30000, 1000);
  await P.closeModals();
  await P.ev(`dowzeNote.openNote(${JSON.stringify(noteL)}), true`);
  await sleep(1000);
  await P.ev("dowzeNote.learnCmd('tab', 'chat'), true");
  await sleep(800);
  const t1 = Date.now();
  await P.ev("dowzeNote.learnCmd('send', 'Résume cette note en une phrase puis ouvre-la.'), true");
  let first = null;
  const chat = await P.until(async () => { const l = await P.J("dowzeNote.learn()"); const m = l.chat.messages.filter((x) => x.role === "assistant"); if (!first && m.some((x) => x.text.length)) first = Date.now() - t1; const pending = m.flatMap((x) => x.tools).find((t) => t.state === "pending"); if (pending) return { pending, l }; return l.chat.status === "idle" && m.length && !m.some((x) => x.streaming) ? { l } : null; }, 60000, 150);
  let tool = null;
  if (chat?.pending) {
    await P.shot("p4-11-chat-outil");
    await P.ev(`dowzeNote.learnCmd('approve', ${JSON.stringify(chat.pending.id)}), true`);
    await sleep(2500);
    tool = (await P.J("dowzeNote.learn()")).chat.messages.flatMap((x) => x.tools).find((t) => t.id === chat.pending.id);
  }
  await sleep(500);
  await P.shot("p4-12-chat");
  const l = await P.J("dowzeNote.learn()");
  return { synthese: sum && { etat: sum.state, debut: sum.display.slice(0, 120), erreur: sum.error }, synthese_ms: sum_ms, quiz: quiz && { etat: quiz.state, questions: quiz.questions.length, erreur: quiz.error }, seance: q, premier_texte_ms: first, outil: tool, chat: l.chat.messages.map((m) => ({ role: m.role, text: m.text.slice(0, 100), tools: m.tools.map((t) => `${t.tool}:${t.state}`) })), badge: l.badge, porte_chat: gate, texte_note: (await P.ev("dowzeNote.noteText()")).slice(-200) };
});

// 5. Calendrier : connexion Google (OAuth factice, retour sur l'app), « À venir », rappel.
await step("calendrier", async () => {
  await P.back();
  await P.ev("dowzeNote.calendarCmd(JSON.stringify({cmd:'refresh'}))");
  await P.until(async () => (await P.ev("dowzeNote.calendar()")) !== "null", 20000, 300);
  await sleep(800);
  await P.shot("p4-13-a-venir-vide");
  const ret = (await P.ev("location.origin + location.pathname")) + "?calendar=connected";
  await P.ev(`dowzeNote.calendarCmd(JSON.stringify({cmd:'connect', provider:'google', return_to:${JSON.stringify(ret)}}))`);
  await P.until(async () => (await P.ev("location.search")).includes("calendar=") || (await P.href()).includes("calendar=connected"), 15000, 200);
  await P.until(async () => !!(await P.ev("!!window.__dowzeNoteTTI")), 20000);
  await P.ready();
  const v = await P.until(async () => { const c = await P.J("dowzeNote.calendar()"); return c && c.upcoming?.length ? c : null; }, 30000, 500);
  await P.ev("dowzeNote.calendarCmd(JSON.stringify({cmd:'reminder_tick'}))");
  await sleep(600);
  await P.shot("p4-14-a-venir");
  const card = (await P.J("dowzeNote.calendar()")).reminder;
  await P.clickText("Calendrier", ".upcoming button");
  await sleep(600);
  await P.shot("p4-15-calendrier");
  await P.ev("document.querySelector('.cal-modal [aria-label=\"Jour suivant\"]')?.click(), true");
  await sleep(400);
  const day = (await P.J("dowzeNote.calendar()")).day;
  await P.ev("document.querySelector('.cal-modal [aria-label=\"Fermer\"]')?.click(), true");
  const first = v?.upcoming?.[0]?.occurrence?.event_key;
  const r = await P.ev(`dowzeNote.calendarCmd(JSON.stringify({cmd:'new_note_for_event', event_key:${JSON.stringify(first)}}))`);
  await sleep(1200);
  return { connexion: v?.connection, accueil: v?.home, a_venir: v?.upcoming?.map((u) => `${u.occurrence.title} (${u.timing})`), rappel: card && { titre: card.title, minutes: card.minutes_until_start }, jour_suivant: day && { label: day.label, n: day.items.length }, note: r, titre_note: (await P.st()).title };
});

// 6. Polices chargées à l'exécution : latin au démarrage, puis les paquets que demande le
// texte de la note (cyrillique → extended, hébreu, arabe), CJK sans police livrée.
await step("polices", async () => {
  const start = await P.J("dowzeNote.fontsState()");
  await P.newNote("Polices");
  await P.tool("Texte");
  await sleep(200);
  { const [ox, oy] = await P.origin(); await P.send("Input.dispatchMouseEvent", { type: "mousePressed", x: ox + 150, y: oy + 200, button: "left", buttons: 1, clickCount: 1 }); await P.send("Input.dispatchMouseEvent", { type: "mouseReleased", x: ox + 150, y: oy + 200, button: "left", buttons: 0, clickCount: 1 }); }
  await sleep(500);
  await P.ev("dowzeNote.textInsert('Bonjour — Привет — שלום — مرحبا — 中文'), true");
  const t0 = Date.now();
  const after = await P.until(async () => { const f = await P.J("dowzeNote.fontsState()"); return ["extended", "hebrew", "arabic"].every((p) => f.packs.includes(p)) ? f : null; }, 15000, 200);
  const ms = Date.now() - t0;
  await sleep(800);
  await P.shot("p4-12-polices");
  return { au_demarrage: start, apres: after || (await P.J("dowzeNote.fontsState()")), chargement_ms: after && ms };
});

// 7. Module d'export : catalogues de la page transmis (nom des images d'une note sans titre).
await step("export_langue", async () => {
  await P.ev("document.getElementById('new-note')?.click(), true");
  await sleep(1200);
  const png = await P.ev("dowzeNote.exportTest('png')");
  const pdf = await P.ev("dowzeNote.exportTest('pdf')");
  return { png, pdf, cle_brute: /\b(library|export)-[a-z-]+/.test(String(png) + String(pdf)) };
});

fs.writeFileSync(process.env.OUT || "/dev/stdout", JSON.stringify(out, null, 1));
process.exit(0);
