// Banc phase 2 de Dowze Note Web par CDP (Chromium sans tête, profil jetable, micro factice) :
// commandes d'édition, rognage, onglets, sélecteur, vue partagée, concentration, présentation,
// modèles, autocollants, image → encre, texte riche (liens, recherche, tableaux, corps sans
// pages), recherche, étude, exports, archive, audio. Captures dans $SHOTS.
import fs from "node:fs";
const PORT = process.env.CDP_PORT || 9333;
const BASE = process.env.BASE || "http://localhost:8093/";
const SHOTS = process.env.SHOTS;
const IMG = process.env.IMG;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function connect(targetId) {
  const tgt = targetId ? { webSocketDebuggerUrl: `ws://127.0.0.1:${PORT}/devtools/page/${targetId}` } : await (await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: "PUT" })).json();
  const ws = new WebSocket(tgt.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener("open", r));
  let id = 0; const pending = new Map(); const logs = [];
  ws.addEventListener("message", (m) => {
    const d = JSON.parse(m.data);
    if (d.id && pending.has(d.id)) { pending.get(d.id)(d); pending.delete(d.id); }
    else if (d.method === "Runtime.consoleAPICalled") { const t = d.params.args.map((a) => a.value ?? a.description).join(" "); logs.push(t); if (/error|panic|erreur|ERROR/i.test(t)) console.log("  [console]", t.slice(0, 300)); }
    else if (d.method === "Runtime.exceptionThrown") { console.log("  [exception]", JSON.stringify(d.params.exceptionDetails).slice(0, 400)); }
  });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (expr) => { const r = await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true, userGesture: true }); if (r.result?.exceptionDetails) return { error: r.result.exceptionDetails.exception?.description || r.result.exceptionDetails.text }; return r.result?.result?.value; };
  return { ws, send, ev, logs };
}

const P = await connect();
const { send, ev } = P;
const shot = async (name, c = P) => { if (!SHOTS) return; const r = await c.send("Page.captureScreenshot", { format: "png" }); fs.writeFileSync(`${SHOTS}/${name}.png`, Buffer.from(r.result.data, "base64")); };
const waitFor = async (expr, t = 15000) => { const t0 = Date.now(); while (Date.now() - t0 < t) { if (await ev(expr)) return true; await sleep(100); } return false; };
const st = async () => JSON.parse(await ev("dowzeNote.state()"));
const click = (label, nth = 0) => ev(`(()=>{const b=[...document.querySelectorAll('[aria-label]')].filter(e=>e.getAttribute('aria-label')===${JSON.stringify(label)}); if(!b[${nth}]) return false; b[${nth}].click(); return true;})()`);
const clickStart = (label) => ev(`(()=>{const b=[...document.querySelectorAll('[aria-label]')].find(e=>e.getAttribute('aria-label').startsWith(${JSON.stringify(label)})); if(!b) return false; b.click(); return true;})()`);
const clickText = (sel, text) => ev(`(()=>{const b=[...document.querySelectorAll(${JSON.stringify(sel)})].find(e=>e.textContent.includes(${JSON.stringify(text)})); if(!b) return false; b.click(); return true;})()`);
const MODS = { alt: 1, ctrl: 2, meta: 4, shift: 8 };
const key = async (k, mods = [], code) => {
  const m = mods.reduce((a, x) => a | MODS[x], 0);
  const p = { key: k, code: code || (k.length === 1 ? `Key${k.toUpperCase()}` : k), modifiers: m, windowsVirtualKeyCode: k.length === 1 ? k.toUpperCase().charCodeAt(0) : ({ Enter: 13, Escape: 27, Tab: 9, Backspace: 8, ArrowDown: 40, ArrowUp: 38 })[k] || 0 };
  await send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...p });
  await send("Input.dispatchKeyEvent", { type: "keyUp", ...p });
};
const type = (text) => send("Input.insertText", { text });
const mouse = async (type, x, y, buttons = 1) => send("Input.dispatchMouseEvent", { type, x, y, button: "left", buttons, clickCount: 1, pointerType: "mouse" });
const drag = async (pts) => { await mouse("mousePressed", pts[0][0], pts[0][1]); for (const p of pts.slice(1)) { await mouse("mouseMoved", p[0], p[1]); await sleep(16); } const l = pts[pts.length - 1]; await mouse("mouseReleased", l[0], l[1], 0); };
const canvasOrigin = async () => JSON.parse(await ev("JSON.stringify((r=>[r.left,r.top])(document.getElementById('ink').getBoundingClientRect()))"));
const tap = async (x, y) => { const [ox, oy] = await canvasOrigin(); await mouse("mousePressed", ox + x, oy + y); await sleep(30); await mouse("mouseReleased", ox + x, oy + y, 0); };
const newNote = async () => { await click("Retour à la bibliothèque"); await sleep(400); await ev("document.getElementById('new-note')?.click(), true"); await waitFor("!!document.querySelector('.editor:not([hidden]) #ink')"); await sleep(800); };
const setTitle = (t) => ev(`(()=>{const i=document.querySelector('.title-input'); i.value=${JSON.stringify(t)}; i.dispatchEvent(new Event('change',{bubbles:true})); return true;})()`);
const tool = (name) => ev(`(()=>{const b=[...document.querySelectorAll('#toolbox [aria-label]')].find(e=>e.getAttribute('aria-label').startsWith(${JSON.stringify(name)})); if(!b) return false; b.click(); return true;})()`);
const waitReplay = () => waitFor("!JSON.parse(dowzeNote.stats()).replaying", 30000);
const out = {};
const step = async (name, f) => { try { out[name] = await f(); } catch (e) { out[name] = { erreur: String(e) }; } console.log(name, JSON.stringify(out[name]).slice(0, 400)); };

await send("Page.enable"); await send("Runtime.enable");
await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 820, deviceScaleFactor: 2, mobile: false });
await send("Page.navigate", { url: BASE });
await waitFor("!!window.__dowzeNoteTTI", 30000);
await sleep(800);
await ev("document.getElementById('welcome-start')?.click(), true");
await sleep(500);

// 1. Commandes d'édition : sélection.
await ev("document.getElementById('new-note')?.click(), true");
await waitFor("!!document.querySelector('.editor:not([hidden]) #ink')");
await sleep(1000);
await setTitle("Alpha phase 2");
await step("selection", async () => {
  await ev("document.getElementById('ink').focus(); dowzeNote.replay(6, true); true"); await sleep(300); await waitReplay(); await sleep(300);
  const before = await st();
  await key("a", ["meta"]);
  await sleep(300);
  const sel = (await st()).selection;
  const r = { traits: before.entities, selection: sel };
  await click("Dupliquer"); await sleep(200); r.apres_dupliquer = (await st()).entities;
  await key("a", ["meta"]); await sleep(150);
  await click("Grouper"); await sleep(200); r.groupe = (await st()).selection;
  await shot("p2-01-selection-groupe");
  await click("Dégrouper"); await sleep(150);
  await click("Premier plan"); await click("Arrière-plan"); await click("Avancer d'un plan"); await click("Reculer d'un plan");
  await ev("[...document.querySelectorAll('.sel-bar .chip')].find(b=>b.textContent==='5')?.click(), true");
  await ev("document.querySelector('.sel-bar .swatch')?.click(), true");
  await sleep(150);
  await click("Couper"); await sleep(200); r.apres_couper = (await st()).entities;
  await key("v", ["meta"]); await sleep(200); r.apres_coller = (await st()).entities;
  await key("a", ["meta"]); await sleep(150);
  await click("Verrouiller (clic droit sur la page pour déverrouiller)"); await sleep(300);
  await key("a", ["meta"]); await sleep(150); r.selection_apres_verrou = (await st()).selection;
  const [ox, oy] = await canvasOrigin();
  await send("Input.dispatchMouseEvent", { type: "mousePressed", x: ox + 300, y: oy + 300, button: "right", buttons: 2, clickCount: 1 });
  await send("Input.dispatchMouseEvent", { type: "mouseReleased", x: ox + 300, y: oy + 300, button: "right", buttons: 0, clickCount: 1 });
  await sleep(400);
  await key("a", ["meta"]); await sleep(150); r.selection_apres_deverrou = (await st()).selection;
  await key("Escape");
  return r;
});

// 2. Pages : insérer, pivoter, signet, dupliquer, déplacer, supprimer ; papier ; disposition.
await step("pages", async () => {
  await click("Gestionnaire de pages"); await sleep(400);
  const r = { avant: (await st()).pages };
  await click("Insérer une page après la page 1"); await sleep(200);
  await click("Faire pivoter la page 2"); await sleep(200);
  await click("Ajouter un signet à la page 1"); await sleep(200);
  await click("Dupliquer la page 2"); await sleep(200);
  let s = await st(); r.apres = { pages: s.pages, signets: s.bookmarks, tailles: s.page_sizes };
  await ev("document.querySelectorAll('.pm-thumb')[2]?.focus(), true");
  await key("ArrowUp", ["alt"], "ArrowUp"); await sleep(200);
  await click("Supprimer la page 3"); await sleep(200);
  s = await st(); r.final = { pages: s.pages, tailles: s.page_sizes };
  await sleep(1500);
  await shot("p2-02-pages");
  await click("Fermer le gestionnaire de pages"); await sleep(200);
  // Papier : carreaux sur toutes les pages.
  await click("Plus d'options"); await sleep(200); await clickText(".menu-item", "Papier de la page"); await sleep(300);
  await ev("[...document.querySelectorAll('.paper-choice')].find(b=>b.textContent.includes('Carreaux'))?.click(), true");
  await ev("[...document.querySelectorAll('.check-row input')][0]?.click(), true");
  await clickText(".modal .btn.primary", "Appliquer"); await sleep(300);
  r.papiers = (await st()).papers;
  return r;
});

// 3. Image : rognage (poignées), rotation, miroir, image → encre.
if (IMG) await step("image", async () => {
  await newNote(); await setTitle("Image phase 2");
  const b64 = fs.readFileSync(IMG).toString("base64");
  await ev(`(async()=>{const b=Uint8Array.from(atob(${JSON.stringify(b64)}),c=>c.charCodeAt(0)); return await dowzeNote.importBytes('photo.png', b, 'note');})()`);
  await sleep(1200);
  await key("a", ["meta"]); await sleep(300);
  const r = { image_seule: (await st()).single_image };
  await click("Rogner l'image"); await sleep(400);
  let s = await st(); r.rognage = s.cropping; r.poignees = s.crop_handles?.length;
  await shot("p2-03-rognage-poignees");
  if (s.crop_handles) {
    const [ox, oy] = await canvasOrigin();
    const h = s.crop_handles[0];
    await drag([[ox + h[0], oy + h[1]], [ox + h[0] + 30, oy + h[1] + 20], [ox + h[0] + 60, oy + h[1] + 40]]);
    await sleep(300);
    await shot("p2-04-rognage-tire");
  }
  await ev("[...document.querySelectorAll('#crop-bar button')].find(b=>b.textContent==='Terminer')?.click(), true"); await sleep(400);
  s = await st(); r.apres_rognage = { rognage: s.cropping, bornes: s.selection_bounds };
  await key("a", ["meta"]); await sleep(200);
  await click("Pivoter d'un quart de tour"); await sleep(300);
  await click("Miroir horizontal"); await sleep(300);
  await click("Miroir vertical"); await sleep(300);
  s = await st(); r.apres_rotation = s.selection_bounds;
  await shot("p2-05-image-pivotee");
  // Image → encre sur un dessin au trait (une photo ne donne pas de tracé), dans une note neuve.
  await newNote(); await setTitle("Dessin phase 2");
  const d64 = fs.readFileSync(IMG.replace("photo.png", "dessin.png")).toString("base64");
  await ev(`(async()=>{const b=Uint8Array.from(atob(${JSON.stringify(d64)}),c=>c.charCodeAt(0)); return await dowzeNote.importBytes('dessin.png', b, 'note');})()`);
  await sleep(1200);
  await key("a", ["meta"]); await sleep(300);
  s = await st();
  const n0 = s.entities;
  r.dessin_seul = s.single_image;
  await click("Convertir l'image en dowze-note"); await sleep(3000);
  s = await st(); r.image_en_encre = { avant: n0, apres: s.entities };
  await shot("p2-06-image-en-encre");
  return r;
});

// 4. Autocollants.
await step("autocollants", async () => {
  await key("a", ["meta"]); await sleep(200);
  await click("Enregistrer comme autocollant"); await sleep(1200);
  await key("Escape");
  const n0 = (await st()).entities;
  await click("Insérer dans la note"); await sleep(400);
  const r = { vignettes: await ev("document.querySelectorAll('.sticker img').length"), autocollants: await ev("document.querySelectorAll('.sticker').length") };
  await shot("p2-07-menu-inserer-autocollants");
  await ev("document.querySelector('.sticker')?.click(), true"); await sleep(400);
  r.entites = { avant: n0, apres: (await st()).entities };
  return r;
});

// 5. Modèles de page.
await step("modeles", async () => {
  const p0 = (await st()).pages;
  await click("Plus d'options"); await sleep(200); await clickText(".menu-item", "Insérer une page modèle"); await sleep(300);
  await waitFor("document.querySelectorAll('.tpl-item img').length >= 6", 20000);
  const r = { apercus: await ev("document.querySelectorAll('.tpl-item img').length"), total: await ev("document.querySelectorAll('.tpl-item').length") };
  await shot("p2-08-modeles");
  await ev("document.querySelectorAll('.tpl-item')[0]?.click(), true"); await sleep(1500);
  r.pages = { avant: p0, apres: (await st()).pages };
  await shot("p2-09-page-modele");
  return r;
});

// 6. Texte riche : zone, mise en forme, lien, recherche/remplacement, tableau, corps sans pages.
await step("texte", async () => {
  await newNote(); await setTitle("Texte phase 2");
  await tool("Texte"); await sleep(200);
  await tap(380, 260); await sleep(400);
  await type("Bonjour Dowze Note, voici un lien et un mot."); await sleep(300);
  const r = { debut: JSON.parse(await ev("dowzeNote.textDebug()")).session };
  await key("a", ["meta"]); await sleep(100);
  await key("b", ["meta"]); await sleep(100);
  await key("k", ["meta"]); await sleep(300);
  r.popover_lien = await ev("!!document.getElementById('link-url')");
  await ev("(()=>{const i=document.getElementById('link-url'); i.value='https://example.org/dowze-note'; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await sleep(100);
  await clickText(".link-pop .btn.primary", "Appliquer"); await sleep(300);
  r.lien = JSON.parse(await ev("dowzeNote.textDebug()"));
  await shot("p2-10-texte-lien");
  await key("Escape"); await sleep(200);
  // Recherche et remplacement.
  await key("f", ["meta"]); await sleep(300);
  await ev("(()=>{const i=document.getElementById('find-input'); i.value='Dowze Note'; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await sleep(300);
  r.recherche = (await st()).find;
  await shot("p2-11-recherche-note");
  await click("Remplacer…"); await sleep(200);
  await ev("(()=>{const i=[...document.querySelectorAll('.find-input')][1]; i.value='Dowze Note Web'; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await clickText(".find-bar .btn", "Tout remplacer"); await sleep(300);
  r.apres_remplacement = JSON.parse(await ev("dowzeNote.textDebug()")).session?.model_blocks;
  await click("Fermer la recherche"); await sleep(200);
  // Tableau.
  await click("Insérer dans la note"); await sleep(300); await clickText(".menu-item", "Tableau"); await sleep(500);
  await type("A1"); await key("Tab", [], "Tab"); await type("B1"); await sleep(300);
  r.tableau = JSON.parse(await ev("dowzeNote.textDebug()")).session;
  await shot("p2-12-tableau");
  await key("Escape"); await sleep(200);
  // Corps sans pages.
  await newNote(); await setTitle("Sans pages phase 2");
  await click("Plus d'options"); await key("Escape");
  await ev("document.querySelector('.ed-top .anchor .btn.ghost')?.click(), true"); await sleep(200);
  await clickText(".menu-item", "Sans pages"); await sleep(200);
  await clickText(".modal .btn.primary", "Continuer sans pages"); await sleep(500);
  await tool("Stylo"); await sleep(100); await tool("Texte"); await sleep(200);
  await tap(300, 70); await sleep(400);
  await type("# Titre du corps"); await key("Enter", [], "Enter"); await type("Le corps de la note sans pages."); await sleep(400);
  r.corps = JSON.parse(await ev("dowzeNote.textDebug()")).session;
  await shot("p2-13-corps-sans-pages");
  await key("Escape");
  return r;
});

// 7. Onglets, sélecteur ⌘K, vue partagée, échange, concentration.
await step("onglets", async () => {
  await click("Retour à la bibliothèque"); await sleep(300);
  await clickStart("Alpha phase 2"); await sleep(1200);
  await key("k", ["meta"]); await sleep(300);
  const r = { selecteur: await ev("!!document.getElementById('switcher-input')") };
  await ev("(()=>{const i=document.getElementById('switcher-input'); i.value='Texte phase'; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await sleep(300);
  await shot("p2-14-selecteur");
  await key("Enter", [], "Enter"); await sleep(1200);
  let s = await st(); r.onglets = s.tabs; r.note = s.title;
  await key("k", ["meta"]); await sleep(300);
  await ev("(()=>{const i=document.getElementById('switcher-input'); i.value='Image phase'; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await sleep(300);
  await key("Enter", ["alt"], "Enter"); await sleep(1500);
  s = await st(); r.vue_partagee = { split: s.split, droite: s.right_focused, titre: s.title };
  await shot("p2-15-vue-partagee");
  await clickStart("Échanger les deux notes"); await sleep(800);
  s = await st(); r.apres_echange = { droite: s.right_focused, titre: s.title };
  await shot("p2-16-vue-partagee-echangee");
  // Écrire dans le panneau de droite (stylo : l'outil Texte est resté actif).
  await tool("Stylo"); await sleep(100);
  await ev("document.getElementById('ink').focus(); dowzeNote.replay(3, true); true"); await sleep(300); await waitReplay(); await sleep(300);
  await click("Mode concentration"); await sleep(500);
  r.concentration = (await st()).focus_mode;
  await shot("p2-17-concentration");
  await key("Escape"); await sleep(300);
  r.apres_echap = (await st()).focus_mode;
  await clickText(".tab-bar .btn", "Vue simple"); await sleep(400);
  r.fermee = !(await st()).split;
  return r;
});

// 8. Présentation (fenêtre surgissante, Window Management API si disponible).
await step("presentation", async () => {
  const before = (await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json()).map((t) => t.id);
  await click("Présentation"); await sleep(1500);
  const list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
  const pop = list.find((t) => !before.includes(t.id) && t.type === "page");
  const r = { presente: (await st()).presenting, fenetre: !!pop, api_ecrans: await ev("'getScreenDetails' in window") };
  if (pop) {
    const Q = await connect(pop.id);
    await Q.send("Page.enable");
    await sleep(800);
    r.video = await Q.ev("(()=>{const v=document.getElementById('v'); return v ? {largeur: v.videoWidth, hauteur: v.videoHeight, pret: v.readyState} : null})()");
    await ev("dowzeNote.replay(2, true), true"); await sleep(300); await waitReplay();
    await shot("p2-18-presentation-fenetre", Q);
    Q.ws.close();
  }
  await click("Présentation"); await sleep(600);
  r.arretee = (await st()).presenting === null;
  return r;
});

// 9. Cartes d'étude : paquet, cartes, révision, import CSV / TXT.
await step("etude", async () => {
  await click("Plus d'options"); await sleep(200); await clickText(".menu-item", "Cartes d'étude"); await sleep(400);
  await ev("(()=>{const i=document.querySelector('.study-panel input[type=text]'); i.value='Vocabulaire'; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await sleep(100); await clickText(".study-panel .btn", "Créer"); await sleep(300);
  for (const [f, b] of [["chat", "cat"], ["chien", "dog"]]) {
    await ev(`(()=>{const t=document.querySelectorAll('.study-add textarea'); t[0].value=${JSON.stringify(f)}; t[0].dispatchEvent(new Event('input',{bubbles:true})); t[1].value=${JSON.stringify(b)}; t[1].dispatchEvent(new Event('input',{bubbles:true})); return true;})()`);
    await sleep(100); await clickText(".study-add .btn", "Ajouter la carte"); await sleep(200);
  }
  const r = { cartes: await ev("document.querySelectorAll('.card-row').length") };
  await shot("p2-19-etude-paquet");
  await clickText(".study-panel .btn.primary", "Réviser"); await sleep(300);
  r.recto = await ev("document.querySelector('.study-front')?.textContent");
  await clickText(".study-panel .btn", "Afficher la réponse"); await sleep(200);
  r.verso = await ev("document.querySelector('.study-back')?.textContent");
  await shot("p2-20-etude-revision");
  await clickText(".study-rates .btn", "Correct"); await sleep(200);
  await clickText(".study-panel .btn", "Afficher la réponse"); await sleep(200);
  await clickText(".study-rates .btn", "Facile"); await sleep(200);
  r.fin = await ev("document.querySelector('.study-card')?.textContent");
  await clickText(".study-panel .btn", "Fermer"); await sleep(200);
  const csv = Buffer.from("recto,verso\nmaison,house\narbre,tree\nlivre,book\n").toString("base64");
  r.import_csv = await ev(`dowzeNote.studyImport('mots.csv', Uint8Array.from(atob('${csv}'),c=>c.charCodeAt(0)))`);
  await sleep(300); r.cartes_csv = await ev("document.querySelectorAll('.card-row').length");
  const txt = Buffer.from("soleil\tsun\nlune\tmoon\n").toString("base64");
  r.import_txt = await ev(`dowzeNote.studyImport('astres.txt', Uint8Array.from(atob('${txt}'),c=>c.charCodeAt(0)))`);
  await sleep(300); r.cartes_txt = await ev("document.querySelectorAll('.card-row').length");
  r.import_apkg = await ev(`dowzeNote.studyImport('paquet.apkg', new Uint8Array([80,75,3,4]))`);
  await shot("p2-21-etude-import");
  await click("Fermer les cartes d'étude");
  return r;
});

// 10. Exports et archive.
await step("exports", async () => {
  const r = {};
  for (const k of ["md", "rtf", "txt", "png", "jpeg", "pdf"]) r[k] = await ev(`dowzeNote.exportTest('${k}')`);
  const zip = await ev("(()=>{const b=dowzeNote.libraryExport(); window.__zip=b; return b.length ?? String(b);})()");
  r.archive_octets = zip;
  r.restauration = await ev("dowzeNote.libraryRestore(window.__zip)");
  return r;
});

// 11. Recherche dans la bibliothèque (extraits surlignés) puis ⌘F dans la note.
await step("recherche", async () => {
  await click("Retour à la bibliothèque"); await sleep(1500);
  await ev("(()=>{const i=document.getElementById('search-input'); i.value='corps'; i.dispatchEvent(new Event('input',{bubbles:true})); return true;})()");
  await waitFor("document.querySelectorAll('.snippet mark').length > 0", 8000);
  const r = { extraits: await ev("[...document.querySelectorAll('.snippet')].map(s=>s.textContent)"), marques: await ev("document.querySelectorAll('.snippet mark').length") };
  await shot("p2-22-recherche-extraits");
  await ev("document.querySelector('.note-card .card-main')?.click(), true"); await sleep(1200);
  r.find_ouvert = (await st()).find;
  await shot("p2-23-recherche-dans-note");
  return r;
});

// 12. Audio : micro factice, enregistrement avec écriture, relecture (encre future masquée).
await step("audio", async () => {
  await newNote(); await setTitle("Audio phase 2");
  await tool("Stylo"); await sleep(100);
  await ev("dowzeNote.audio('record'), true"); await sleep(1500);
  const r = { pendant: JSON.parse(await ev("dowzeNote.audioState()")) };
  await shot("p2-24-audio-enregistrement");
  await ev("document.getElementById('ink').focus(); dowzeNote.replay(8, true); true"); await sleep(300); await waitReplay(); await sleep(300);
  await ev("dowzeNote.audio('stop'), true"); await sleep(1500);
  r.apres = JSON.parse(await ev("dowzeNote.audioState()"));
  await ev("dowzeNote.audio('hide'), true");
  await ev("dowzeNote.audio('seek0'), true");
  await ev("dowzeNote.audio('play'), true"); await sleep(2500);
  r.lecture = JSON.parse(await ev("dowzeNote.audioState()"));
  await shot("p2-25-audio-relecture-masquee");
  await ev("dowzeNote.audio('dim'), true"); await sleep(600);
  await shot("p2-26-audio-relecture-attenuee");
  await ev("dowzeNote.audio('play'), true");
  return r;
});

out.erreurs_console = P.logs.filter((l) => /panic|RuntimeError|unreachable/i.test(l)).slice(0, 5);
console.log(JSON.stringify(out, null, 2));
P.ws.close();
process.exit(0);
