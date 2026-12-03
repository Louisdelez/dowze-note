// Site vitrine de Dowze Note : téléchargements, installation de la PWA, compte (Supabase via /v1/auth).
const RELEASE = "https://github.com/Louisdelez/dowze-note/releases/latest/download/";
// Noms stables des fichiers de la release GitHub (workflow .github/workflows/release.yml).
const FILES = {
  macos: "dowze-note-macos.dmg",
  windows: "dowze-note-windows-x86_64-setup.exe",
  linux: "dowze-note-linux-x86_64.AppImage",
  android: "dowze-note-android.apk",
};
const CLIENT = "dowze-note-site/0.1.0 (1)";
const $ = (s) => document.querySelector(s);

// Téléchargements : lien direct, plateforme de l'utilisateur mise en avant.
const ua = navigator.userAgent;
const mine = /Android/i.test(ua) ? "android" : /Mac/i.test(ua) && !/iPhone|iPad/i.test(ua) ? "mac" : /Win/i.test(ua) ? "windows" : /Linux/i.test(ua) ? "linux" : "";
for (const a of document.querySelectorAll(".dl")) {
  a.href = RELEASE + FILES[a.dataset.file];
  if (a.dataset.os === mine) a.classList.add("mine");
}

// Installation de la PWA (Chrome, Edge, Android) ; consignes ailleurs (iPhone, Safari, Firefox).
let deferred = null;
addEventListener("beforeinstallprompt", (e) => { e.preventDefault(); deferred = e; });
addEventListener("appinstalled", () => { deferred = null; hint("Dowze Note est installée."); });
$("#install").addEventListener("click", async () => {
  if (deferred) {
    deferred.prompt();
    await deferred.userChoice;
    deferred = null;
    return;
  }
  if (matchMedia("(display-mode: standalone)").matches) return hint("L'app est déjà installée.");
  if (/iPhone|iPad|iPod/.test(ua) || (/Mac/.test(ua) && navigator.maxTouchPoints > 1)) return hint("Dans Safari : Partager, puis « Sur l'écran d'accueil ».");
  if (/Safari/.test(ua) && !/Chrome|Chromium|Edg/.test(ua)) return hint("Dans Safari : Fichier, puis « Ajouter au Dock ».");
  hint("Ouvrez l'app web, puis utilisez « Installer » dans le menu du navigateur.");
});
function hint(text) { const h = $("#install-hint"); h.textContent = text; h.hidden = false; }

// Compte : la session est transmise à l'app web (même origine) par dowzeNote.handoff.
const store = {
  get: (k) => { try { return localStorage.getItem(k); } catch { return null; } },
  set: (k, v) => { try { v == null ? localStorage.removeItem(k) : localStorage.setItem(k, v); } catch {} },
};
function renderAccount() {
  const email = store.get("dowzeNote.site.email");
  const box = $("#account");
  box.replaceChildren();
  if (email) {
    const who = Object.assign(document.createElement("span"), { className: "who", textContent: email, title: email });
    const out = Object.assign(document.createElement("button"), { className: "btn ghost", type: "button", textContent: "Se déconnecter" });
    out.addEventListener("click", () => { store.set("dowzeNote.site.email", null); store.set("dowzeNote.handoff", null); renderAccount(); });
    box.append(who, out);
  } else {
    const b = Object.assign(document.createElement("button"), { className: "btn ghost", type: "button", textContent: "Se connecter" });
    b.addEventListener("click", () => openAuth(false));
    box.append(b);
  }
}

const dlg = $("#auth"), form = $("#auth-form");
let registering = false;
function setMode(reg) {
  registering = reg;
  $("#tab-login").setAttribute("aria-selected", String(!reg));
  $("#tab-register").setAttribute("aria-selected", String(reg));
  $("#name-field").hidden = !reg;
  $("#auth-title").textContent = reg ? "Créer un compte" : "Connexion";
  $("#auth-submit").textContent = reg ? "Créer mon compte" : "Se connecter";
  form.password.autocomplete = reg ? "new-password" : "current-password";
  $("#auth-error").hidden = true;
}
function openAuth(reg) { setMode(reg); dlg.showModal(); (reg ? form.name : form.email).focus(); }
$("#tab-login").addEventListener("click", () => setMode(false));
$("#tab-register").addEventListener("click", () => setMode(true));
$("#auth-close").addEventListener("click", () => dlg.close());
dlg.addEventListener("click", (e) => { if (e.target === dlg) dlg.close(); });

function fail(msg) { const e = $("#auth-error"); e.textContent = msg; e.hidden = false; }
const MESSAGES = {
  invalid_credentials: "E-mail ou mot de passe incorrect.",
  email_exists: "Un compte existe déjà avec cette adresse : connectez-vous.",
  rate_limited: "Trop de tentatives. Réessayez dans quelques minutes.",
  email_not_confirmed: "Adresse e-mail pas encore confirmée.",
};
form.addEventListener("submit", async (e) => {
  e.preventDefault();
  const email = form.email.value.trim(), password = form.password.value;
  if (!/^\S+@\S+\.\S+$/.test(email)) return fail("Adresse e-mail invalide.");
  if (password.length < 8) return fail("Le mot de passe doit faire 8 caractères au moins.");
  const btn = $("#auth-submit");
  btn.disabled = true;
  try {
    const body = registering ? { email, password, display_name: form.name.value.trim() } : { email, password };
    const r = await fetch(registering ? "/v1/auth/register" : "/v1/auth/login", {
      method: "POST",
      headers: { "content-type": "application/json", "dowze-note-client": CLIENT },
      body: JSON.stringify(body),
    });
    const data = await r.json().catch(() => ({}));
    if (!r.ok) {
      const code = data?.error?.code || data?.code;
      return fail(MESSAGES[code] || data?.error?.message || data?.message || "Connexion impossible. Réessayez.");
    }
    const user = data.user?.email || email;
    store.set("dowzeNote.site.email", user);
    store.set("dowzeNote.handoff", JSON.stringify({ email: user, refresh_token: data.tokens?.refresh_token }));
    form.reset();
    dlg.close();
    renderAccount();
  } catch {
    fail("Serveur injoignable. Vérifiez votre connexion.");
  } finally {
    btn.disabled = false;
  }
});
renderAccount();
