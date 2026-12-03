// Catalogues chargés à l'exécution (nb-app `i18n-runtime`) : langue du navigateur suivie par
// défaut, aucune clé brute affichée, changement de langue par le réglage, démarrage hors ligne
// dans la langue de l'utilisateur (catalogues précachés par le service worker).
// Chromium sans tête sur PORT (9333) ; BASE (http://localhost:8093/).
const BASE = process.env.BASE || "http://localhost:8093/";
const PORT = Number(process.env.PORT || 9333);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function page(locale) {
  const t = await (await fetch(`http://127.0.0.1:${PORT}/json/new?about:blank`, { method: "PUT" })).json();
  const ws = new WebSocket(t.webSocketDebuggerUrl);
  await new Promise((r) => ws.addEventListener("open", r));
  let id = 0; const p = new Map();
  ws.addEventListener("message", (m) => { const d = JSON.parse(m.data); if (d.id && p.has(d.id)) { p.get(d.id)(d); p.delete(d.id); } });
  const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async (e) => { const r = await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true, userGesture: true }); return r.result?.exceptionDetails ? { error: r.result.exceptionDetails.exception?.description } : r.result?.result?.value; };
  await send("Page.enable"); await send("Runtime.enable"); await send("Network.enable");
  await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 820, deviceScaleFactor: 1, mobile: false });
  await send("Emulation.setLocaleOverride", { locale });
  await send("Emulation.setUserAgentOverride", { userAgent: (await send("Browser.getVersion")).result.userAgent, acceptLanguage: locale }); // navigator.language
  const ready = async () => { for (let i = 0; i < 300 && !(await ev("!!window.__dowzeNoteTTI")); i++) await sleep(100); await sleep(500); };
  const go = async (url = BASE) => { const t0 = Date.now(); await send("Page.navigate", { url }); await ready(); return Date.now() - t0; };
  // Texte visible et clés brutes (« web-… », « nb-… ») restées sans traduction.
  const look = async () => ev(`(()=>{const tx=document.body.innerText; const attrs=[...document.querySelectorAll('[title],[aria-label],[placeholder]')].map(e=>[e.title,e.getAttribute('aria-label'),e.placeholder].join(' ')).join(' '); const all=tx+' '+attrs; return {lang:document.documentElement.lang, dir:document.documentElement.dir, keys:[...new Set(all.match(/\\b(?:web|shell|core)-[a-z0-9-]{3,}\\b/g)||[])].slice(0,10), extrait:tx.replace(/\\s+/g,' ').slice(0,160)};})()`);
  return { send, ev, go, look, ready };
}

const out = {};
for (const loc of ["en-US", "fr-FR", "de-DE", "ru-RU", "ar-EG"]) {
  const P = await page(loc);
  await P.go();
  await P.ev("localStorage.removeItem('dowzeNote.locale'), true");
  const ms = await P.go();
  await P.ev("document.getElementById('welcome-start')?.click(), true");
  await sleep(300);
  out[loc] = { tti_ms: ms, navigateur: await P.ev("navigator.language"), polices: JSON.parse(await P.ev("dowzeNote.fontsState()")), ...(await P.look()) };
  if (loc === "en-US") {
    // Réglages ouverts : toutes les sections.
    await P.ev("window.dispatchEvent(new KeyboardEvent('keydown',{key:',',metaKey:true})), true");
    await sleep(500);
    out[loc].reglages = await P.look();
  }
}

// Changement par le réglage puis hors ligne : la langue choisie revient sans réseau.
{
  const P = await page("en-US");
  await P.go();
  await P.ev("document.getElementById('welcome-start')?.click(), true");
  await P.ev("localStorage.setItem('dowzeNote.locale','de'), true");
  await P.go();
  await sleep(1500); // service worker installé, catalogues de, fr, en en cache
  const sw = await P.ev("navigator.serviceWorker.controller ? 'contrôlée' : 'non contrôlée'");
  if (sw !== "contrôlée") { await P.go(); await sleep(1000); }
  await P.go(); // la page envoie CACHE_LOCALE au service worker qui la contrôle
  await sleep(1000);
  const cached = await P.ev("caches.keys().then(async ks=>{const out=[]; for (const k of ks) { const c=await caches.open(k); for (const r of await c.keys()) if (r.url.includes('/i18n/')) out.push(k.slice(0,12)+' '+new URL(r.url).pathname.split('/i18n/')[1]); } return out;})");
  await P.send("Network.emulateNetworkConditions", { offline: true, latency: 0, downloadThroughput: -1, uploadThroughput: -1 });
  const ms = await P.go();
  out.hors_ligne = { controle: await P.ev("navigator.serviceWorker.controller ? 'contrôlée' : 'non contrôlée'"), tti_ms: ms, en_cache: cached, ...(await P.look()) };
  await P.send("Network.emulateNetworkConditions", { offline: false, latency: 0, downloadThroughput: -1, uploadThroughput: -1 });
  // Retour à la langue du navigateur depuis le réglage (la page se recharge).
  await P.ev("document.getElementById('welcome-start')?.click(), true");
  await P.ev("window.dispatchEvent(new KeyboardEvent('keydown',{key:',',metaKey:true})), true");
  await sleep(600);
  await P.ev("document.querySelectorAll('.settings-nav button')[1]?.click(), true");
  await sleep(300);
  const sel = await P.ev(`(()=>{const s=[...document.querySelectorAll('select')].find(s=>[...s.options].some(o=>o.value==='auto')); if(!s) return false; s.value='auto'; s.dispatchEvent(new Event('change',{bubbles:true})); return true;})()`);
  await sleep(1200);
  await P.ready(); // la page se recharge dans la nouvelle langue
  out.reglage_auto = { select: sel, ...(await P.look()) };
}
console.log(JSON.stringify(out, null, 1));
process.exit(0);
