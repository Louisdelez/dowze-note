const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const t = await (await fetch(`http://127.0.0.1:9333/json/new?about:blank`, { method: "PUT" })).json();
const ws = new WebSocket(t.webSocketDebuggerUrl); await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const p = new Map(); ws.addEventListener("message", (m) => { const d = JSON.parse(m.data); if (d.id && p.has(d.id)) { p.get(d.id)(d); p.delete(d.id); } });
const send = (method, params = {}) => new Promise((r) => { const i = ++id; p.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (e) => (await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true })).result?.result?.value;
await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 820, deviceScaleFactor: 2, mobile: false });
for (const pass of ["froid", "chaud", "chaud2"]) {
  await send("Page.navigate", { url: "http://localhost:8093/" });
  for (let i = 0; i < 300 && !(await ev("!!window.__dowzeNoteTTI")); i++) await sleep(50);
  console.log(pass, JSON.stringify(await ev("({...window.__dowzeNoteTTI, wasm_ready: Math.round(performance.getEntriesByName('dowze-note-wasm-ready')[0]?.startTime||0), transfer_ko: Math.round(performance.getEntriesByType('resource').reduce((a,e)=>a+(e.transferSize||0),0)/1024)})")));
  await sleep(1500);
}
process.exit(0);
