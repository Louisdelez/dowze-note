// Démarrage de Dowze Note Web : module wasm, mesures de démarrage, service worker (mise à jour).
import init from "./pkg/dowze_note_web.js?v=__VERSION__";

performance.mark("dowze-note-boot");
init({ module_or_path: new URL("./pkg/dowze_note_web_bg.wasm?v=__VERSION__", import.meta.url) })
  .then(() => performance.mark("dowze-note-wasm-ready"))
  .catch((e) => {
    console.error(e);
    const b = document.getElementById("boot");
    if (b) b.innerHTML = '<div class="boot-error"><h1>Dowze Note ne peut pas démarrer</h1><p>Ce navigateur doit prendre en charge WebAssembly.</p></div>';
  });

// Temps jusqu'à l'interactivité : premier rendu de l'interface (marque posée par le wasm).
new PerformanceObserver((list) => {
  for (const e of list.getEntries()) {
    if (e.name === "dowze-note-ui-mounted") {
      const nav = performance.getEntriesByType("navigation")[0];
      window.__dowzeNoteTTI = { ui_mounted_ms: Math.round(e.startTime), dom_content_loaded_ms: nav ? Math.round(nav.domContentLoadedEventEnd) : null };
      document.getElementById("boot")?.remove();
    }
  }
}).observe({ type: "mark", buffered: true });

// Service worker : cache des ressources, hors ligne, invite de mise à jour.
if ("serviceWorker" in navigator && location.protocol !== "file:") {
  window.addEventListener("load", async () => {
    try {
      const reg = await navigator.serviceWorker.register("sw.mjs", { scope: "./", type: "module", updateViaCache: "none" });
      const ready = (w) => {
        window.__dowzeNoteUpdateReady = true;
        window.__dowzeNoteWaiting = w;
        window.dispatchEvent(new Event("dowze-note-update"));
      };
      if (reg.waiting && navigator.serviceWorker.controller) ready(reg.waiting);
      reg.addEventListener("updatefound", () => {
        const w = reg.installing;
        w && w.addEventListener("statechange", () => {
          if (w.state === "installed" && navigator.serviceWorker.controller) ready(w);
        });
      });
      let reloading = false;
      navigator.serviceWorker.addEventListener("controllerchange", () => {
        if (reloading || !window.__dowzeNoteApplying) return;
        reloading = true;
        location.reload();
      });
      window.__dowzeNoteApplyUpdate = () => {
        window.__dowzeNoteApplying = true;
        (window.__dowzeNoteWaiting || reg.waiting)?.postMessage({ type: "SKIP_WAITING" });
      };
      setInterval(() => reg.update().catch(() => {}), 30 * 60 * 1000);
    } catch (e) {
      console.warn("service worker :", e);
    }
  });
}
