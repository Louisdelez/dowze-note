// Service worker de Dowze Note : l'application fonctionne entièrement hors ligne après la première
// visite. Cache versionné (une version par construction) ; ressources en cache d'abord ;
// navigation (page) en réseau d'abord avec repli sur le cache ; la nouvelle version attend
// l'accord de l'utilisateur (« Mettre à jour ») avant de prendre la main.
const VERSION = "__VERSION__";
const CACHE = `dowze-note-${VERSION}`;
const SHELL = __SHELL__;
// Catalogues de la langue de l'utilisateur (fr et en sont dans SHELL) : la page envoie leur
// liste (message CACHE_LOCALE) ; elle est retenue hors version pour l'installation suivante.
const PREFS = "prefs-dowze-note";
const reload = (p) => new Request(p, { cache: "reload" });
async function localePaths() {
  const r = await (await caches.open(PREFS)).match("locale-paths");
  return r ? r.json() : [];
}

self.addEventListener("install", (e) => {
  e.waitUntil(caches.open(CACHE).then(async (c) => {
    await c.addAll(SHELL.map(reload));
    const extra = (await localePaths().catch(() => [])).filter((p) => !SHELL.includes(p));
    await Promise.all(extra.map((p) => c.add(reload(p)).catch(() => {})));
  }));
});

self.addEventListener("activate", (e) => {
  e.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k.startsWith("dowze-note-") && k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

self.addEventListener("message", (e) => {
  if (e.data && e.data.type === "SKIP_WAITING") self.skipWaiting();
  if (e.data && e.data.type === "CACHE_LOCALE" && Array.isArray(e.data.paths)) {
    const paths = e.data.paths.filter((p) => typeof p === "string" && /^i18n\/[a-z]+\/[A-Za-z-]+\.ftl$/.test(p));
    e.waitUntil((async () => {
      await (await caches.open(PREFS)).put("locale-paths", new Response(JSON.stringify(paths)));
      const c = await caches.open(CACHE);
      for (const p of paths) if (!(await c.match(p, { ignoreSearch: true }))) await c.add(reload(p)).catch(() => {});
    })());
  }
});

self.addEventListener("fetch", (e) => {
  const req = e.request;
  if (req.method !== "GET") return;
  const url = new URL(req.url);
  if (url.origin !== location.origin) return;
  // Modèles de reconnaissance : gardés par le worker dans leur propre cache (hors version).
  if (url.pathname.includes("/models/")) return;
  if (req.mode === "navigate") {
    // Seule la page de l'app est gardée comme coquille (pas les pages de retour billing/…).
    const shell = url.pathname === new URL("./", location.href).pathname || url.pathname.endsWith("/index.html") && !url.pathname.includes("/billing/");
    e.respondWith(
      fetch(req)
        .then((res) => {
          if (res.ok && shell) { const copy = res.clone(); caches.open(CACHE).then((c) => c.put("./", copy)); }
          return res;
        })
        .catch(() => (shell ? caches.match("./", { ignoreSearch: true }) : caches.match(req, { ignoreSearch: true })).then((r) => r || caches.match("index.html", { ignoreSearch: true })))
    );
    return;
  }
  e.respondWith(
    caches.open(CACHE).then((c) =>
      c.match(req).then((hit) => hit || c.match(req, { ignoreSearch: true }).then((h2) => h2 || fetch(req).then((res) => {
        if (res.ok && res.type === "basic") c.put(req, res.clone());
        return res;
      })))
    )
  );
});
