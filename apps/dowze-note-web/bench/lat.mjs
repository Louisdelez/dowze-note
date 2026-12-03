const t = await (await fetch(`http://127.0.0.1:9333/json/new?about:blank`, { method: "PUT" })).json();
const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise(r => ws.addEventListener("open", r));
let id = 0; const p = new Map(); ws.addEventListener("message", m => { const d = JSON.parse(m.data); if (d.id) p.get(d.id)?.(d); });
const send = (method, params = {}) => new Promise(r => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (e) => (await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true })).result?.result?.value;
const sleep = (ms) => new Promise(r => setTimeout(r, ms));
await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 820, deviceScaleFactor: 2, mobile: false });
await send("Page.navigate", { url: "http://localhost:8093/" }); await sleep(3000);
await ev("document.getElementById('welcome-start')?.click(); document.querySelector('[aria-label=\"Utiliser ici\"]'); [...document.querySelectorAll('button')].find(b=>b.textContent.includes('Utiliser ici'))?.click(), true"); await sleep(2000);
await ev("document.getElementById('new-note').click(), true"); await sleep(2500);
for (const run of [1, 2]) {
  await ev("document.getElementById('ink').focus(); dowzeNote.resetStats(); dowzeNote.replay(40, true); true");
  await sleep(12000);
  const s = JSON.parse(await ev("dowzeNote.stats()"));
  console.log(run, JSON.stringify({ lat: s.latency_ms, cpu: s.cpu_ms, long: s.long_gaps }));
}
process.exit(0);
