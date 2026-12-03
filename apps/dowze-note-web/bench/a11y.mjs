// Accessibilité : axe-core (WCAG 2.0/2.1/2.2 A et AA + bonnes pratiques) sur chaque écran
// principal de la coquille, en thème clair puis sombre, dans Chromium sans tête (port PORT,
// 9333). AXE = chemin de axe.min.js (sinon bench/node_modules/axe-core/axe.min.js :
// `npm install --prefix bench axe-core@4.10.3`). Sortie : violations par écran et par
// gravité ; OUT=<fichier.json> pour le détail. Sans serveur : l'app en mode local.
import fs from "node:fs";
const BASE = process.env.BASE || "http://localhost:8093/";
const PORT = Number(process.env.PORT || 9333);
const AXE = process.env.AXE || new URL("./node_modules/axe-core/axe.min.js", import.meta.url).pathname;
const axeSrc = fs.readFileSync(AXE, "utf8");
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const t = await (await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: "PUT" })).json();
const ws = new WebSocket(t.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const pend = new Map();
ws.addEventListener("message", (m) => { const d = JSON.parse(m.data); if (d.id && pend.has(d.id)) { pend.get(d.id)(d); pend.delete(d.id); } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; pend.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (e) => { const r = await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true, userGesture: true }); return r.result?.exceptionDetails ? { error: r.result.exceptionDetails.exception?.description } : r.result?.result?.value; };
await send("Page.enable"); await send("Runtime.enable");
await send("Emulation.setDeviceMetricsOverride", { width: Number(process.env.W || 1280), height: Number(process.env.H || 820), deviceScaleFactor: 1, mobile: false });
const loc = process.env.LOCALE || "fr-FR";
await send("Emulation.setLocaleOverride", { locale: loc });
await send("Emulation.setUserAgentOverride", { userAgent: (await send("Browser.getVersion")).result.userAgent, acceptLanguage: loc });
const ready = async () => { for (let i = 0; i < 300 && !(await ev("!!window.__dowzeNoteTTI")); i++) await sleep(100); await sleep(600); };
const open = (n) => ev(`dowzeNote.a11yOpen(${JSON.stringify(n)})`);
const click = (sel) => ev(`(()=>{const e=document.querySelector(${JSON.stringify(sel)}); if(!e) return false; e.click(); return true;})()`);
const clickLabel = (l) => ev(`(()=>{const e=[...document.querySelectorAll('[aria-label]')].find(b=>b.getAttribute('aria-label').startsWith(${JSON.stringify(l)})); if(!e) return false; e.click(); return true;})()`);
const back = async () => { await open("close"); await click(".ed-top .icon-btn"); };
const key = async (k, mods = 0) => { const code = { Tab: "Tab", Escape: "Escape", Enter: "Enter" }[k] || k; const vk = { Tab: 9, Escape: 27, Enter: 13 }[k] || 0; await send("Input.dispatchKeyEvent", { type: "keyDown", key: k, code, windowsVirtualKeyCode: vk, modifiers: mods, ...(k === "Enter" ? { text: "\r" } : {}) }); await send("Input.dispatchKeyEvent", { type: "keyUp", key: k, code, windowsVirtualKeyCode: vk, modifiers: mods }); };
// Élément actif : description courte et anneau de focus visible (contour ou ombre calculés).
const active = () => ev(`(()=>{const a=document.activeElement; if(!a||a===document.body) return null; const cs=getComputedStyle(a); const ring=(parseFloat(cs.outlineWidth)>0&&cs.outlineStyle!=='none')||cs.boxShadow!=='none'; return {el:(a.id?'#'+a.id:a.tagName.toLowerCase()+(a.className&&typeof a.className==='string'?'.'+a.className.split(' ')[0]:'')), nom:(a.getAttribute('aria-label')||a.textContent||'').trim().slice(0,40), anneau:ring};})()`);

const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa", "best-practice"];
const out = {};
async function audit(name) {
  if (!(await ev("!!window.axe"))) await ev(axeSrc + ";true");
  await sleep(250);
  const r = await ev(`axe.run(document, { runOnly: { type: "tag", values: ${JSON.stringify(TAGS)} }, resultTypes: ["violations"] }).then(r => r.violations.map(v => ({ id: v.id, impact: v.impact, help: v.help, n: v.nodes.length, cibles: v.nodes.slice(0, 4).map(n => n.target.join(" ") + " — " + (n.failureSummary || "").split("\\n").slice(1, 2).join("").trim().slice(0, 140)) })))`);
  out[name] = r;
  const by = {};
  for (const v of Array.isArray(r) ? r : []) by[v.impact] = (by[v.impact] || 0) + v.n;
  console.log(name.padEnd(28), JSON.stringify(by), Array.isArray(r) ? r.map((v) => `${v.id}(${v.impact[0]}${v.n})`).join(" ") : JSON.stringify(r).slice(0, 200));
}

await send("Page.navigate", { url: BASE });
await ready();
await audit("accueil");
await ev("document.getElementById('welcome-start')?.click(), true");
await sleep(500);
await audit("bibliotheque-vide");
// Trois notes, dont une avec du texte.
for (const title of ["Biologie", "Histoire", "Chimie"]) {
  await click("#new-note"); await sleep(900);
  await ev(`(()=>{const i=document.querySelector('.title-input'); if(!i) return false; i.value=${JSON.stringify(title)}; i.dispatchEvent(new Event('change',{bubbles:true})); return true;})()`);
  await sleep(300);
  await back(); await sleep(600);
}
const themes = (process.env.THEMES || "light,dark").split(",");
for (const theme of themes) {
  await open(`theme-${theme}`); await sleep(400);
  const s = (n) => `${n}${theme === "dark" ? "·sombre" : ""}`;
  await audit(s("bibliotheque"));
  if (await click(".card-more")) { await sleep(300); await audit(s("menu-note")); await open("close"); await sleep(200); }
  for (const m of ["rename", "move", "delete", "empty-trash", "error"]) { await open(m); await sleep(350); await audit(s(`fenetre-${m}`)); await open("close"); await sleep(200); }
  for (const sec of ["account", "appearance", "editor", "handwriting", "library", "trash", "sync", "about"]) { await open(`settings-${sec}`); await sleep(400); await audit(s(`reglages-${sec}`)); }
  await open("close"); await sleep(200);
  await open("switcher"); await sleep(300); await audit(s("selecteur-notes")); await open("close");
  await open("calendar"); await sleep(1500); await audit(s("calendrier")); await ev("document.querySelector('.cal-modal [aria-label=\"Fermer\"]')?.click(), true"); await sleep(300);
  if (await open("help")) { await sleep(300); await audit(s("aide-raccourcis")); await ev("document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}))"); await open("close"); await sleep(200); }
  // Éditeur.
  await open("open-first"); await sleep(1500);
  await audit(s("editeur"));
  await ev("(()=>{const b=[...document.querySelectorAll('#toolbox [aria-label]')].find(e=>e.getAttribute('aria-pressed')==='true'); b?.click(); return !!b;})()"); await sleep(400);
  await audit(s("editeur-reglage-outil")); await open("close"); await sleep(200);
  for (const m of ["customise", "paper", "templates"]) { await open(m); await sleep(400); await audit(s(`fenetre-${m}`)); await open("close"); await sleep(200); }
  await open("find"); await sleep(400); await audit(s("recherche-note")); await ev("document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true}))"); await sleep(200);
  await open("pages"); await sleep(600); await audit(s("gestionnaire-pages")); await open("pages"); await sleep(200);
  await open("learn"); await sleep(1500); await audit(s("learn")); await open("learn"); await sleep(300);
  await open("study"); await sleep(600); await audit(s("etude")); await open("study"); await sleep(300);
  await open("graph"); await sleep(600); await audit(s("graphique")); await ev("document.querySelector('[aria-labelledby=graph-title] .btn')?.click(), true"); await sleep(300);
  // Enregistrement : barre audio pendant la prise, puis liste.
  await ev("dowzeNote.audio('record'), true"); await sleep(2500);
  await audit(s("enregistrement"));
  await ev("dowzeNote.audio('stop'), true"); await sleep(1500);
  await clickLabel("Enregistrements"); await sleep(400);
  await audit(s("liste-enregistrements"));
  await clickLabel("Enregistrements"); await sleep(200);
  await back(); await sleep(600);
}
// Clavier : ordre de tabulation (bibliothèque puis éditeur), anneau visible, sortie du canevas,
// retour du focus après une fenêtre.
const clavier = {};
await open("theme-light"); await sleep(300);
await ev("document.activeElement?.blur(), document.body.focus(), true");
const seq = [];
for (let i = 0; i < 18; i++) { await key("Tab"); await sleep(60); seq.push(await active()); }
clavier.bibliotheque = seq;
clavier.sans_anneau = seq.filter((x) => x && !x.anneau).map((x) => x.el + " " + x.nom);
// Retour du focus : bouton « Raccourcis clavier » → fenêtre → Échap.
await ev("document.querySelector('[aria-label=\"Raccourcis clavier\"],[aria-label=\"Keyboard shortcuts\"]')?.focus(), true");
const avant = await active();
await key("Enter"); await sleep(400);
const dedans = await active();
for (let i = 0; i < 30; i++) await key("Tab");
const piege = await ev("!!document.getElementById('help-dialog')?.contains(document.activeElement)");
await key("Escape"); await sleep(400);
clavier.fenetre = { ouvreur: avant, focus_dans_fenetre: dedans, reste_dans_fenetre_apres_30_tab: piege, rendu_a: await active() };
// Canevas : Tab entre et ressort (pas de piège).
await open("open-first"); await sleep(1500);
await ev("document.getElementById('ink')?.focus(), true");
const c0 = await active();
await key("Tab"); await sleep(80);
const c1 = await active();
clavier.canevas = { canevas: c0, apres_tab: c1, resume: await ev("document.getElementById('note-summary')?.textContent") };
// Plan de la note : bloc de texte ajouté au clavier, traits, objet sélectionné depuis le plan.
{
  const btn = (txt) => `[...document.querySelectorAll('#note-outline button')].find(b=>b.textContent.includes(${JSON.stringify(txt)}))`;
  await ev(`(()=>{const b=${btn("Ajouter un bloc")}||${btn("Add a text")}; b?.focus(); return !!b;})()`);
  const visible = await ev("(()=>{const r=document.getElementById('note-outline').getBoundingClientRect(); return r.width>100&&r.height>50;})()");
  await key("Enter"); await sleep(600);
  await ev("dowzeNote.textInsert('Bonjour le plan accessible'), true"); await sleep(200);
  await key("Escape"); await sleep(300);
  await ev("document.getElementById('ink').focus(); dowzeNote.replay(2, true); true"); await sleep(4000);
  await sleep(1300);
  const plan = await ev("document.getElementById('note-outline')?.innerText");
  await ev(`(()=>{const b=[...document.querySelectorAll('#note-outline .outline-objects .menu-item')][0]; b?.click(); return !!b;})()`); await sleep(400);
  clavier.plan = { visible_au_focus: visible, texte: String(plan).replace(/\s+/g, " ").slice(0, 400), selection: JSON.parse(await ev("dowzeNote.state()")).selection, resume: await ev("document.getElementById('note-summary')?.textContent") };
}
// Arbre d'accessibilité de Chromium (ce que lit un lecteur d'écran) : contrôles sans nom,
// repères, résumé du canevas.
await send("Accessibility.enable");
const ax = (await send("Accessibility.getFullAXTree")).result?.nodes || [];
const val = (x) => x?.value ?? "";
const live = ax.filter((n) => !n.ignored);
const interactive = ["button", "link", "textbox", "combobox", "checkbox", "switch", "radio", "tab", "menuitem", "option", "slider", "spinbutton", "searchbox", "treeitem"];
clavier.arbre = {
  noeuds: live.length,
  sans_nom: live.filter((n) => interactive.includes(val(n.role)) && !String(val(n.name)).trim()).map((n) => `${val(n.role)} #${n.backendDOMNodeId}`).slice(0, 10),
  reperes: live.filter((n) => ["main", "navigation", "banner", "region", "search", "complementary", "contentinfo"].includes(val(n.role))).map((n) => `${val(n.role)}: ${String(val(n.name)).slice(0, 40)}`),
  canevas: live.filter((n) => val(n.role) === "application").map((n) => ({ nom: val(n.name), description: String(val(n.description)).slice(0, 200) })),
};
console.log("CLAVIER", JSON.stringify(clavier, null, 1));
out.__clavier = clavier;

const tot = {};
const audits = Object.entries(out).filter(([k]) => !k.startsWith("__")).map(([, v]) => v);
for (const v of audits.flat()) if (v && v.impact) tot[v.impact] = (tot[v.impact] || 0) + v.n;
const rules = {};
for (const v of audits.flat()) if (v && v.id) rules[`${v.id} (${v.impact})`] = (rules[`${v.id} (${v.impact})`] || 0) + v.n;
console.log("TOTAL", JSON.stringify(tot));
console.log("RÈGLES", JSON.stringify(rules, null, 1));
if (process.env.OUT) fs.writeFileSync(process.env.OUT, JSON.stringify(out, null, 1));
process.exit(0);
