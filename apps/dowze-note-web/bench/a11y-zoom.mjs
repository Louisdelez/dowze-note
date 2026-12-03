// Agrandissement : zoom du navigateur à 200 % (fenêtre de 1280 × 820 → 640 × 410 px CSS, densité
// ×2) et taille de police du système doublée (police standard 32 px, interface en rem). Pour
// chaque écran : défilement horizontal de la page, textes coupés (contenu plus large que leur
// boîte sans défilement possible), captures dans SHOTS. Chromium sans tête sur PORT (9333).
import fs from "node:fs";
const BASE = process.env.BASE || "http://localhost:8093/";
const PORT = Number(process.env.PORT || 9333);
const SHOTS = process.env.SHOTS;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const t = await (await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: "PUT" })).json();
const ws = new WebSocket(t.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const pend = new Map();
ws.addEventListener("message", (m) => { const d = JSON.parse(m.data); if (d.id && pend.has(d.id)) { pend.get(d.id)(d); pend.delete(d.id); } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; pend.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (e) => { const r = await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true, userGesture: true }); return r.result?.exceptionDetails ? { error: r.result.exceptionDetails.exception?.description } : r.result?.result?.value; };
await send("Page.enable"); await send("Runtime.enable");
const loc = process.env.LOCALE || "fr-FR";
await send("Emulation.setLocaleOverride", { locale: loc });
await send("Emulation.setUserAgentOverride", { userAgent: (await send("Browser.getVersion")).result.userAgent, acceptLanguage: loc });
const ready = async () => { for (let i = 0; i < 300 && !(await ev("!!window.__dowzeNoteTTI")); i++) await sleep(100); await sleep(600); };
const open = (n) => ev(`dowzeNote.a11yOpen(${JSON.stringify(n)})`);
// Textes coupés : feuilles de texte dont le contenu déborde d'une boîte qui ne défile pas
// (les ellipses voulues — titres de notes, onglets — sont signalées à part).
const clipped = () => ev(`(()=>{const out=[]; for (const e of document.querySelectorAll('body *')) { if (!e.offsetParent && getComputedStyle(e).position!=='fixed') continue; if (![...e.childNodes].some(n=>n.nodeType===3&&n.textContent.trim())) continue; const cs=getComputedStyle(e); const ell=cs.textOverflow==='ellipsis'; const ox=e.scrollWidth>e.clientWidth+1 && /hidden|clip/.test(cs.overflowX); const oy=e.scrollHeight>e.clientHeight+2 && /hidden|clip/.test(cs.overflowY); if ((ox||oy)&&!ell) out.push((e.className&&typeof e.className==='string'?'.'+e.className.split(' ')[0]:e.tagName.toLowerCase())+' « '+e.textContent.trim().slice(0,30)+' »'); } return {scroll_h: document.documentElement.scrollWidth>innerWidth+1, coupes: [...new Set(out)].slice(0,12)};})()`);
const shot = async (n) => { if (!SHOTS) return; const r = await send("Page.captureScreenshot", { format: "jpeg", quality: 70 }); fs.writeFileSync(`${SHOTS}/${n}.jpg`, Buffer.from(r.result.data, "base64")); };
const out = {};
const screens = async (mode) => {
  await send("Page.navigate", { url: BASE }); await ready();
  await ev("document.getElementById('welcome-start')?.click(), true"); await sleep(400);
  await open("theme-light");
  if (!(await ev("document.querySelectorAll('.note-card, .note-row').length"))) { await ev("document.getElementById('new-note')?.click(), true"); await sleep(1200); await ev("document.querySelector('.ed-top .icon-btn')?.click(), true"); await sleep(600); }
  const r = {};
  r.bibliotheque = await clipped(); await shot(`${mode}-bibliotheque`);
  await open("settings-appearance"); await sleep(500); r.reglages = await clipped(); await shot(`${mode}-reglages`); await open("close");
  await open("help"); await sleep(400); r.aide = await clipped(); await shot(`${mode}-aide`); await open("close"); await sleep(200);
  await open("open-first"); await sleep(1500); r.editeur = await clipped(); await shot(`${mode}-editeur`);
  await open("move"); await sleep(400); r.fenetre = await clipped(); await shot(`${mode}-fenetre`); await open("close");
  await ev("document.querySelector('.ed-top .icon-btn')?.click(), true"); await sleep(500);
  out[mode] = r;
  console.log(mode, JSON.stringify(r));
};
await send("Emulation.setDeviceMetricsOverride", { width: 640, height: 410, deviceScaleFactor: 2, mobile: false });
await screens("zoom200");
await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 820, deviceScaleFactor: 1, mobile: false });
await send("Page.setFontSizes", { fontSizes: { standard: 32, fixed: 26 } });
await screens("police200");
await send("Page.setFontSizes", { fontSizes: { standard: 16, fixed: 13 } });
// Préférences du système : contraste élevé de Windows (forced-colors), contraste renforcé,
// mouvement réduit (durée d'animation calculée de l'indicateur d'enregistrement).
for (const [mode, features] of [["couleurs-forcees", [{ name: "forced-colors", value: "active" }, { name: "prefers-color-scheme", value: "dark" }]], ["contraste-renforce", [{ name: "prefers-contrast", value: "more" }]], ["mouvement-reduit", [{ name: "prefers-reduced-motion", value: "reduce" }]]]) {
  await send("Emulation.setEmulatedMedia", { features });
  await screens(mode);
  if (mode === "mouvement-reduit") out[mode].transitions = await ev("(()=>{const e=document.querySelector('.btn'); return e ? getComputedStyle(e).transitionDuration : null;})()");
}
await send("Emulation.setEmulatedMedia", { features: [] });
if (process.env.OUT) fs.writeFileSync(process.env.OUT, JSON.stringify(out, null, 1));
process.exit(0);
