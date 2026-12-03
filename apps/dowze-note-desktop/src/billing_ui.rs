//! Abonnement dans la coquille (écran 43) : Réglages ▸ Abonnement, feuille d'incitation aux portes
//! de l'offre, paiement Stripe Checkout dans le navigateur et retour par le lien
//! `dowze-note://billing/success` (ou `…/cancel`), activation puis confirmation « Bienvenue dans … »,
//! portail client pour gérer l'abonnement.
//!
//! Module enfant de `window.rs`. La logique est dans `nb-app` (`billing::BillingController`, sans
//! E/S) ; ce module exécute ses requêtes HTTP sur des fils (ureq, serveur Dowze Note avec le jeton de la
//! synchronisation), rend les réponses par `HttpResponse`, applique les réponses (`OpenUrl` →
//! navigateur) et pousse la vue dans le global `Bill` de chaque fenêtre.
//!
//! **Sans compte** (aucun serveur indiqué), aucune porte n'est appliquée : Dowze Note fonctionne sur
//! l'appareil sans limite de notes, et les fonctions qui demandent le serveur (IA, synchro) le
//! disent elles-mêmes. Avec un compte, le serveur reste l'autorité ; les portes servent à
//! proposer la montée en gamme avant l'appel.

use std::collections::BTreeMap;
use std::sync::mpsc;

use super::*;
use nb_app::billing::gates::{Manage, RenewalLine};
use nb_app::billing::{BillingCommand as B, BillingController, BillingReply, BillingRequest, BillingView, Decision, Gate, Paywall, Product, PurchaseError, PurchaseState, StoreKind};

/// Réponse d'une requête : (identifiant, statut — 0 = échec réseau —, corps).
type NetResult = (u64, u16, Vec<u8>);

/// Requête du catalogue des offres (`GET /v1/billing/plans`), hors du contrôleur.
const PLANS_REQUEST: u64 = 1 << 62;
/// Pendant l'activation Stripe : relecture des droits toutes les 3 s ; « toujours en cours »
/// après 20 s.
const ACTIVATION_POLL_MS: i64 = 3_000;
const ACTIVATION_SLOW_MS: i64 = 20_000;

/// Offres proposées à l'achat sur ordinateur (identifiants du serveur, sans prix codé en dur :
/// les prix viennent du catalogue du serveur quand il répond).
const OFFERED: &[&str] = &["notes", "study", "study_max"];

struct BillState {
    ctrl: BillingController,
    tx: mpsc::Sender<NetResult>,
    rx: mpsc::Receiver<NetResult>,
    base: String,
    token: String,
    /// Compte connecté (serveur indiqué) : portes et achats actifs.
    server: bool,
    /// Prix du catalogue : (offre, période) → prix affiché.
    prices: BTreeMap<(String, String), String>,
    plans_asked: bool,
    period: i32,
    last_rev: u64,
    last_config_check: i64,
    last_poll: i64,
    last_purchase: PurchaseState,
    /// Captures : pas de réseau ; les requêtes attendent ici une réponse du script, les URL ne
    /// s'ouvrent pas.
    offline: bool,
    parked: Vec<BillingRequest>,
    opened: Vec<String>,
}

thread_local! {
    static BILL: RefCell<Option<BillState>> = const { RefCell::new(None) };
    static LAST_TICK: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

fn t(key: &str) -> String {
    nb_app::i18n::t(key)
}

fn t1(key: &str, name: &str, v: nb_app::i18n::Arg) -> String {
    nb_app::i18n::t_args(key, &[(name, v)])
}

fn text_setting(store: &Store, key: &str) -> String {
    LibraryStore::setting(store, key).ok().flatten().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default().trim().to_string()
}

/// Base HTTP du serveur (l'URL de la synchronisation peut être en `ws(s)://…/v1/sync`).
pub(super) fn http_base(sync_url: &str) -> String {
    let u = sync_url.trim();
    let u = if let Some(r) = u.strip_prefix("wss://") {
        format!("https://{r}")
    } else if let Some(r) = u.strip_prefix("ws://") {
        format!("http://{r}")
    } else {
        u.to_string()
    };
    u.trim_end_matches('/').trim_end_matches("/v1/sync").trim_end_matches('/').to_string()
}

fn products() -> Vec<Product> {
    OFFERED.iter().flat_map(|p| ["monthly", "yearly"].into_iter().map(move |period| Product { product_id: String::new(), plan: (*p).into(), period: period.into(), display_price: None })).collect()
}

/// Crée le contrôleur au premier usage (derniers droits connus, magasin Stripe).
fn ensure(win: &mut Win) {
    if BILL.with(|c| c.borrow().is_some()) {
        return;
    }
    let now = nb_app::now_ms();
    let mut ctrl = BillingController::load(&win.lib.store);
    let base = http_base(&text_setting(&win.lib.store, nb_app::sync::URL_KEY));
    let token = text_setting(&win.lib.store, nb_app::sync::TOKEN_KEY);
    let offline = crate::shots::active();
    let server = !base.is_empty() && !offline;
    ctrl.dispatch(&win.lib.store, B::SetStore { store: StoreKind::Stripe, products: products() }, now);
    if server {
        ctrl.dispatch(&win.lib.store, B::SetServerEnabled { enabled: true }, now);
    }
    let (tx, rx) = mpsc::channel();
    let st = BillState {
        ctrl,
        tx,
        rx,
        base,
        token,
        server,
        prices: BTreeMap::new(),
        plans_asked: false,
        period: 1,
        last_rev: u64::MAX,
        last_config_check: now,
        last_poll: now,
        last_purchase: PurchaseState::Idle,
        offline,
        parked: Vec::new(),
        opened: Vec::new(),
    };
    BILL.with(|c| *c.borrow_mut() = Some(st));
    flush_requests();
}

fn with_state<R>(f: impl FnOnce(&mut BillState) -> R) -> Option<R> {
    BILL.with(|c| c.borrow_mut().as_mut().map(f))
}

/// Exécute une commande de l'abonnement, ses requêtes, puis applique la réponse.
fn run(w: &Rc<RefCell<Win>>, cmd: B) -> BillingReply {
    let now = nb_app::now_ms();
    let reply = {
        let mut win = w.borrow_mut();
        ensure(&mut win);
        let store = &win.lib.store;
        with_state(|s| s.ctrl.dispatch(store, cmd, now)).unwrap_or(BillingReply::Ok)
    };
    flush_requests();
    apply_reply(w, &reply);
    push_all(w);
    reply
}

// ------------------------------------------------------------------ requêtes HTTP

fn flush_requests() {
    let jobs = with_state(|s| {
        let mut reqs = s.ctrl.take_requests();
        if s.server && !s.plans_asked {
            s.plans_asked = true;
            reqs.push(BillingRequest { id: PLANS_REQUEST, method: "GET".into(), path: "/v1/billing/plans".into(), body: None });
        }
        if s.offline {
            s.parked.extend(reqs);
            return Vec::new();
        }
        reqs.into_iter().map(|r| (r, s.base.clone(), s.token.clone(), s.tx.clone())).collect::<Vec<_>>()
    })
    .unwrap_or_default();
    for (req, base, token, tx) in jobs {
        std::thread::Builder::new()
            .name("dowze-note-abonnement".into())
            .spawn(move || {
                let (status, body) = execute(&base, &token, &req.method, &req.path, req.body.as_deref());
                let _ = tx.send((req.id, status, body));
                let _ = slint::invoke_from_event_loop(|| {});
            })
            .ok();
    }
}

/// Requête au serveur Dowze Note (bloquant ; sur un fil). Statut 0 : échec réseau.
pub(super) fn execute(base: &str, token: &str, method: &str, path: &str, body: Option<&[u8]>) -> (u16, Vec<u8>) {
    let url = format!("{}{}", base.trim_end_matches('/'), path);
    let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).timeout_global(Some(std::time::Duration::from_secs(30))).build().into();
    let auth = (!token.is_empty()).then(|| format!("Bearer {token}"));
    let resp = match method.to_uppercase().as_str() {
        "GET" => {
            let r = agent.get(&url).header("Accept", "application/json");
            match &auth {
                Some(a) => r.header("Authorization", a.as_str()).call(),
                None => r.call(),
            }
        }
        "POST" => {
            let r = agent.post(&url).header("Accept", "application/json").header("Content-Type", "application/json");
            let r = match &auth {
                Some(a) => r.header("Authorization", a.as_str()),
                None => r,
            };
            r.send(body.unwrap_or(b"{}"))
        }
        _ => return (0, Vec::new()),
    };
    match resp {
        Ok(mut r) => {
            let status = r.status().as_u16();
            match r.body_mut().with_config().limit(4 * 1024 * 1024).read_to_vec() {
                Ok(b) => (status, b),
                Err(_) => (0, Vec::new()),
            }
        }
        Err(_) => (0, Vec::new()),
    }
}

/// Réponse d'une requête (fils de requête, ou script des captures).
fn deliver(w: &Rc<RefCell<Win>>, id: u64, status: u16, body: Vec<u8>) {
    if id == PLANS_REQUEST {
        if (200..300).contains(&status) {
            let prices = parse_prices(&body);
            if !prices.is_empty() {
                with_state(|s| s.prices = prices);
            }
        }
        return;
    }
    let reply = {
        let win = w.borrow();
        let store = &win.lib.store;
        with_state(|s| s.ctrl.dispatch(store, B::HttpResponse { id, status, body }, nb_app::now_ms())).unwrap_or(BillingReply::Ok)
    };
    flush_requests();
    apply_reply(w, &reply);
}

/// Catalogue `[{plan, periods:[{period, price, currency}]}]` → prix affichés.
pub(super) fn parse_prices(body: &[u8]) -> BTreeMap<(String, String), String> {
    let mut out = BTreeMap::new();
    let v: serde_json::Value = serde_json::from_slice(body).unwrap_or_default();
    let list = v.as_array().cloned().or_else(|| v["plans"].as_array().cloned()).unwrap_or_default();
    for p in list {
        let Some(plan) = p["plan"].as_str() else { continue };
        for per in p["periods"].as_array().cloned().unwrap_or_default() {
            let Some(period) = per["period"].as_str() else { continue };
            let price = match &per["price"] {
                serde_json::Value::String(s) => s.clone(),
                serde_json::Value::Number(n) => n.as_f64().map(|x| format!("{x:.2}").replace('.', ",")).unwrap_or_default(),
                _ => continue,
            };
            let currency = match per["currency"].as_str().unwrap_or("").to_uppercase().as_str() {
                "EUR" => "€".to_string(),
                "USD" => "$".to_string(),
                "GBP" => "£".to_string(),
                c => c.to_string(),
            };
            let unit = if period == "yearly" { t("desktop-billing-per-year") } else { t("desktop-billing-per-month") };
            out.insert((plan.to_string(), period.to_string()), format!("{price}\u{a0}{currency} {unit}").trim().to_string());
        }
    }
    out
}

// ------------------------------------------------------------------ réponses et liens

/// Lien `dowze-note://billing/…` → commande du contrôleur (`None` : lien inconnu).
pub(super) fn link_command(url: &str) -> Option<B> {
    let rest = url.strip_prefix("dowze-note://").unwrap_or(url);
    (rest.starts_with("billing/success") || rest.starts_with("billing/cancel")).then(|| B::StripeReturned { url: url.to_string() })
}

/// `dowze-note://billing/success…` ou `…/cancel` (aiguillé par `sys_ui::open_link`).
pub(super) fn stripe_returned(w: &Rc<RefCell<Win>>, url: &str) {
    match link_command(url) {
        Some(cmd) => {
            let cancelled = url.contains("billing/cancel");
            run(w, cmd);
            if cancelled {
                w.borrow_mut().toast(&t("purchase-error-cancelled"));
            }
        }
        None => w.borrow_mut().toast(&t("desktop-billing-link-unknown")),
    }
}

fn apply_reply(w: &Rc<RefCell<Win>>, r: &BillingReply) {
    match r {
        BillingReply::OpenUrl { url } => {
            let offline = with_state(|s| {
                if s.offline {
                    s.opened.push(url.clone());
                }
                s.offline
            })
            .unwrap_or(false);
            if offline {
                return;
            }
            match crate::platform::open_url(url) {
                Ok(()) => w.borrow_mut().toast(&t("desktop-billing-browser-opened")),
                Err(e) => w.borrow_mut().toast(&e),
            }
        }
        BillingReply::ContactAdmin => w.borrow_mut().toast(&t("billing-contact-admin")),
        BillingReply::Error { message } if !message.is_empty() => w.borrow_mut().toast(message),
        _ => {}
    }
}

fn purchase_error_text(e: &PurchaseError) -> String {
    match e {
        PurchaseError::Cancelled => t("purchase-error-cancelled"),
        PurchaseError::NotAllowed => t("purchase-error-not-allowed"),
        PurchaseError::ProductUnavailable => t("purchase-error-unavailable"),
        PurchaseError::LinkedToOtherAccount => t("purchase-error-other-account"),
        PurchaseError::InvalidReceipt => t("purchase-error-invalid"),
        PurchaseError::StoreUnavailable => t("purchase-error-store"),
        PurchaseError::Network => t("purchase-error-network"),
        PurchaseError::SessionExpired => t("purchase-error-session-expired"),
        PurchaseError::Other { code } => t1("desktop-billing-error-other", "code", code.as_str().into()),
    }
}

// ------------------------------------------------------------------ portes

/// Porte de l'offre avant une action. `true` : permise. Sinon la feuille d'incitation (ou un
/// avis) s'affiche dans la fenêtre de `win`. Sans compte, tout est permis.
pub(super) fn allow(win: &mut Win, gate: Gate) -> bool {
    ensure(win);
    let owned = win.lib.owned_note_count();
    let gate = match gate {
        Gate::CreateNotes { count, .. } => Gate::CreateNotes { count, owned },
        Gate::RestoreNotes { count, .. } => Gate::RestoreNotes { count, owned },
        g => g,
    };
    let decision = with_state(|s| if s.server { s.ctrl.check(&gate) } else { Decision::Allowed }).unwrap_or(Decision::Allowed);
    match decision {
        Decision::Allowed => true,
        Decision::Hidden => {
            win.toast(&t("desktop-billing-hidden"));
            false
        }
        Decision::Paywall { paywall, contact_admin, upgrade } => {
            if let Some(a) = win.app() {
                let view = with_state(|s| s.ctrl.view(owned, nb_app::now_ms()));
                if let Some(v) = view {
                    push_to(&a, &v);
                }
                show_paywall(&a, &paywall, contact_admin, upgrade);
            }
            false
        }
    }
}

/// Refus du serveur (`quota_exceeded`, `capability_required`, `note_limit_reached`) : feuille
/// d'incitation correspondante. Sans effet sans compte ou pour un autre code.
pub(super) fn server_refusal(w: &Rc<RefCell<Win>>, code: &str) {
    if !matches!(code, "quota_exceeded" | "capability_required" | "note_limit_reached") {
        return;
    }
    let body = serde_json::to_vec(&serde_json::json!({ "error": { "code": code, "details": {} } })).unwrap_or_default();
    let decision = with_state(|s| if s.server { s.ctrl.from_error(403, &body) } else { None }).flatten();
    if let Some(Decision::Paywall { paywall, contact_admin, upgrade }) = decision {
        push_all(w);
        if let Ok(b) = w.try_borrow() {
            if let Some(a) = b.app() {
                show_paywall(&a, &paywall, contact_admin, upgrade);
            }
        }
    }
}

/// Titre et texte d'une incitation.
pub(super) fn paywall_texts(p: &Paywall) -> (String, String) {
    use nb_app::i18n::Arg;
    match p {
        Paywall::NoteLimit { allowed, .. } => (t("paywall-note-limit-title"), t1("paywall-note-limit-body", "allowed", Arg::Num(*allowed as f64))),
        Paywall::RecoverBlocked { .. } => (t("paywall-note-limit-title"), t("paywall-recover-blocked")),
        Paywall::Capability { capability } => (t("paywall-capability-title"), capability_text(capability)),
        Paywall::Quota { window, resets_at_ms, .. } => (
            t("desktop-billing-quota-title"),
            match (window.as_str(), resets_at_ms) {
                ("lifetime", _) => t("paywall-quota-lifetime"),
                (_, Some(at)) => t1("paywall-quota-monthly", "date", date_label(*at).as_str().into()),
                _ => t("paywall-quota-lifetime"),
            },
        ),
        Paywall::HistoryLocked { unlocked_days } => (t("paywall-capability-title"), t1("paywall-history-locked", "days", Arg::Num(*unlocked_days as f64))),
        Paywall::FlashcardLimit { remaining } => (t("desktop-billing-quota-title"), t1("paywall-flashcard-limit", "remaining", Arg::Num(*remaining as f64))),
    }
}

fn capability_text(cap: &str) -> String {
    let key = format!("desktop-billing-cap-{}", cap.replace('_', "-"));
    let s = t(&key);
    if s == key {
        t("desktop-billing-cap-generic")
    } else {
        s
    }
}

fn show_paywall(a: &AppWindow, p: &Paywall, contact_admin: bool, upgrade: bool) {
    let (title, body) = paywall_texts(p);
    let g = a.global::<crate::Bill>();
    g.set_pw_title(title.into());
    g.set_pw_body(body.into());
    g.set_pw_admin(contact_admin);
    g.set_pw_upgrade(upgrade);
    g.set_error("".into());
    g.set_modal("paywall".into());
}

/// « Passer à l'offre supérieure » (réglages, cartes d'incitation).
fn show_upgrade(a: &AppWindow) {
    let g = a.global::<crate::Bill>();
    g.set_pw_title(t("billing-upgrade").into());
    g.set_pw_body(t("desktop-billing-upgrade-body").into());
    g.set_pw_admin(false);
    g.set_pw_upgrade(true);
    g.set_error("".into());
    g.set_modal("paywall".into());
}

// ------------------------------------------------------------------ vue

fn set_all(f: impl Fn(&AppWindow)) {
    for win in WINDOWS.with(|ws| ws.borrow().clone()) {
        if let Ok(b) = win.try_borrow() {
            if let Some(a) = b.app() {
                f(&a);
            }
        }
    }
}

/// Date locale (« 12 déc. 2026 ») d'un instant en ms.
pub(super) fn date_label(ms: i64) -> String {
    let local = ms + nb_app::library::utc_offset_minutes() as i64 * 60_000;
    let days = local.div_euclid(86_400_000);
    let (y, m, d) = civil_from_days(days);
    let weekday = ((days + 3).rem_euclid(7)) as u32 + 1; // 1 = lundi
    nb_app::i18n::format_date(y, m, d, weekday, nb_app::i18n::DateStyle::Long)
}

/// Jours depuis 1970-01-01 → (année, mois, jour) (algorithme de H. Hinnant).
fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((if m <= 2 { y + 1 } else { y }) as i32, m, d)
}

/// Nom localisé d'une offre (clés `plan-*` de nb-app ; repli sur le nom du serveur).
fn plan_name(plan: &str) -> String {
    nb_app::billing::plan_name(plan, None)
}

fn plan_bullets(plan: &str) -> Vec<SharedString> {
    let key = format!("desktop-billing-bullets-{}", plan.replace('_', "-"));
    let s = t(&key);
    if s == key {
        return Vec::new();
    }
    s.split(" | ").map(|b| SharedString::from(b.trim())).collect()
}

fn push_to(a: &AppWindow, v: &BillingView) {
    let (server, prices, period) = with_state(|s| (s.server, s.prices.clone(), s.period)).unwrap_or((false, BTreeMap::new(), 1));
    let g = a.global::<crate::Bill>();
    let p = &v.plan;
    g.set_server(server);
    g.set_plan_name(if p.plan_name.is_empty() { plan_name(&p.plan) } else { p.plan_name.clone() }.into());
    g.set_paid(p.paid);
    g.set_plan_desc(
        if p.paid {
            String::new()
        } else if let Some(n) = &p.note_limit {
            t1("desktop-billing-free-desc", "limit", nb_app::i18n::Arg::Num(n.limit as f64))
        } else {
            t("desktop-billing-free-desc-unlimited")
        }
        .into(),
    );
    let (renewal, warn) = match &p.renewal {
        RenewalLine::Renews { at_ms } => (t1("billing-renews-on", "date", date_label(*at_ms).as_str().into()), false),
        RenewalLine::Expires { at_ms } => (t1("billing-expires-on", "date", date_label(*at_ms).as_str().into()), false),
        RenewalLine::Ends { at_ms } => (t1("billing-ends-on", "date", date_label(*at_ms).as_str().into()), true),
        RenewalLine::TrialEnds { days_left, .. } if *days_left <= 0 => (t("billing-trial-ends-today"), true),
        RenewalLine::TrialEnds { days_left, .. } => (t1("billing-trial-ends", "count", nb_app::i18n::Arg::Num(*days_left as f64)), false),
        RenewalLine::PaymentIssue { grace_until_ms } => (t1("billing-payment-issue", "date", date_label(*grace_until_ms).as_str().into()), true),
        RenewalLine::None => (String::new(), false),
    };
    g.set_renewal(renewal.into());
    g.set_renewal_warning(warn);
    let (manage, manage_text) = match p.manage {
        Manage::Portal => (1, String::new()),
        Manage::AppStore => (2, t("billing-managed-by-apple")),
        Manage::PlayStore => (3, t("billing-managed-by-google")),
        Manage::ContactAdmin => (4, t("billing-contact-admin")),
        Manage::None => (0, String::new()),
    };
    g.set_manage(manage);
    g.set_manage_text(manage_text.into());
    match &p.note_limit {
        Some(n) => {
            g.set_note_show(true);
            g.set_note_label(format!("{} · {}", t("billing-note-limit"), t_args_counts(n.used, n.limit)).into());
            g.set_note_pct(n.percent as f32 / 100.0);
            g.set_note_reached(n.reached);
        }
        None => g.set_note_show(false),
    }
    match &p.ai_usage {
        Some(u) => {
            g.set_ai_show(true);
            g.set_ai_label(format!("{} · {}", t("billing-ai-usage"), t1("billing-ai-usage-percent", "percent", nb_app::i18n::Arg::Num(u.percent as f64))).into());
            g.set_ai_pct(u.percent as f32 / 100.0);
            g.set_ai_legend(
                match (u.window.as_str(), u.resets_at_ms) {
                    ("lifetime", _) => t("billing-ai-never-resets"),
                    (_, Some(at)) => t1("billing-ai-resets-on", "date", date_label(at).as_str().into()),
                    _ => String::new(),
                }
                .into(),
            );
        }
        None => g.set_ai_show(false),
    }
    g.set_show_upgrade(p.show_upgrade && v.can_purchase);
    g.set_can_purchase(v.can_purchase && server);
    g.set_org_inactive(p.org_inactive);
    g.set_org_text(
        if p.org_role.as_deref() == Some("owner") {
            format!("{} {} {}", t("billing-org-inactive-title"), t("billing-org-inactive-owner"), t("billing-org-inactive-notes"))
        } else {
            format!("{} {} {}", t("billing-org-inactive-title"), t("billing-org-inactive-member"), t("billing-org-inactive-notes"))
        }
        .into(),
    );
    // Cartes d'offre de la période choisie.
    let per = if period == 0 { "monthly" } else { "yearly" };
    let plans: Vec<crate::BillPlan> = OFFERED
        .iter()
        .map(|id| crate::BillPlan {
            plan: (*id).into(),
            name: if p.plan == *id && !p.plan_name.is_empty() { p.plan_name.clone() } else { plan_name(id) }.into(),
            price: prices.get(&((*id).to_string(), per.to_string())).cloned().unwrap_or_else(|| t("desktop-billing-price-at-checkout")).into(),
            bullets: ModelRc::new(VecModel::from(plan_bullets(id))),
            current: p.plan == *id,
            featured: *id == "study",
        })
        .collect();
    g.set_plans(ModelRc::new(VecModel::from(plans)));
    g.set_period(period);
    // Parcours d'achat.
    let (code, text, busy) = match &v.purchase {
        PurchaseState::Idle => (0, String::new(), String::new()),
        PurchaseState::Starting { plan, .. } => (1, t("desktop-billing-opening-checkout"), plan.clone()),
        PurchaseState::Verifying => (2, t("desktop-billing-verifying"), String::new()),
        PurchaseState::Activating { .. } => (3, t("billing-activating"), String::new()),
        PurchaseState::Pending => (4, t("billing-pending"), String::new()),
        PurchaseState::Failed { error } => (5, purchase_error_text(error), String::new()),
        PurchaseState::Succeeded { .. } => (6, String::new(), String::new()),
    };
    g.set_purchase(code);
    g.set_purchase_text(text.as_str().into());
    g.set_busy_plan(busy.into());
    if code == 5 && g.get_modal() == "paywall" {
        g.set_error(text.into());
    }
}

fn t_args_counts(used: i64, limit: i64) -> String {
    use nb_app::i18n::Arg;
    nb_app::i18n::t_args("billing-note-count", &[("used", Arg::Num(used as f64)), ("limit", Arg::Num(limit as f64))])
}

/// Vue poussée dans toutes les fenêtres (aucun emprunt mutable de fenêtre en cours).
pub(super) fn push_all(w: &Rc<RefCell<Win>>) {
    let Ok(owned) = w.try_borrow().map(|b| b.lib.owned_note_count()) else { return };
    let now = nb_app::now_ms();
    let Some(v) = with_state(|s| {
        s.last_rev = s.ctrl.revision;
        s.ctrl.view(owned, now)
    }) else {
        return;
    };
    set_all(|a| push_to(a, &v));
    purchase_transition(w, &v, now);
}

/// Modales selon le parcours : activation (retour de Stripe), confirmation, échec.
fn purchase_transition(w: &Rc<RefCell<Win>>, v: &BillingView, now: i64) {
    let prev = with_state(|s| std::mem::replace(&mut s.last_purchase, v.purchase.clone())).unwrap_or(PurchaseState::Idle);
    match &v.purchase {
        PurchaseState::Activating { since_ms } => {
            let slow = now - since_ms > ACTIVATION_SLOW_MS;
            set_all(|a| {
                let g = a.global::<crate::Bill>();
                g.set_activation_slow(slow);
                g.set_modal("activating".into());
            });
        }
        PurchaseState::Succeeded { plan } if !matches!(prev, PurchaseState::Succeeded { .. }) => {
            let name = if v.plan.plan == *plan { v.plan.plan_name.clone() } else { plan_name(plan) };
            let renewal = match v.plan.renewal {
                RenewalLine::Renews { at_ms } => t1("billing-renews-on", "date", date_label(at_ms).as_str().into()),
                _ => String::new(),
            };
            let body = {
                let key = format!("desktop-billing-welcome-{}", plan.replace('_', "-"));
                let s = t(&key);
                if s == key {
                    t("desktop-billing-welcome-generic")
                } else {
                    s
                }
            };
            set_all(|a| {
                let g = a.global::<crate::Bill>();
                g.set_welcome_title(t1("billing-subscribed-title", "plan", name.as_str().into()).into());
                g.set_welcome_body(body.as_str().into());
                g.set_welcome_renewal(renewal.as_str().into());
                g.set_modal("subscribed".into());
            });
        }
        PurchaseState::Failed { error } if prev != v.purchase => {
            let msg = purchase_error_text(error);
            set_all(|a| {
                let g = a.global::<crate::Bill>();
                if g.get_modal() == "activating" {
                    g.set_modal("".into());
                }
            });
            if let Ok(mut b) = w.try_borrow_mut() {
                b.toast(&msg);
            }
        }
        PurchaseState::Idle if matches!(prev, PurchaseState::Activating { .. }) => {
            set_all(|a| {
                let g = a.global::<crate::Bill>();
                if g.get_modal() == "activating" {
                    g.set_modal("".into());
                }
            });
        }
        _ => {}
    }
}

// ------------------------------------------------------------------ tour d'horloge

/// Tour d'horloge : réponses arrivées, réglages du serveur changés, relecture pendant
/// l'activation, vue rafraîchie quand le contrôleur a changé.
pub(super) fn tick(w: &Rc<RefCell<Win>>) {
    let now_f = mono_ms();
    if now_f - LAST_TICK.with(|c| c.get()) < 200.0 {
        return;
    }
    LAST_TICK.with(|c| c.set(now_f));
    {
        let Ok(mut win) = w.try_borrow_mut() else { return };
        ensure(&mut win);
    }
    let now = nb_app::now_ms();
    let arrived: Vec<NetResult> = with_state(|s| s.rx.try_iter().collect()).unwrap_or_default();
    for (id, status, body) in arrived {
        deliver(w, id, status, body);
    }
    // Réglages du serveur (toutes les 5 s).
    if with_state(|s| now - s.last_config_check > 5_000).unwrap_or(false) {
        let (base, token) = {
            let win = w.borrow();
            (http_base(&text_setting(&win.lib.store, nb_app::sync::URL_KEY)), text_setting(&win.lib.store, nb_app::sync::TOKEN_KEY))
        };
        let changed = with_state(|s| {
            s.last_config_check = now;
            let moved = s.base != base || s.token != token;
            s.base = base.clone();
            s.token = token.clone();
            moved && !s.offline
        })
        .unwrap_or(false);
        if changed {
            let enabled = !base.is_empty();
            with_state(|s| {
                s.server = enabled;
                s.plans_asked = false;
            });
            run(w, B::SetServerEnabled { enabled });
        }
    }
    // Activation Stripe : relecture des droits jusqu'à leur arrivée.
    let poll = with_state(|s| {
        let due = matches!(s.ctrl.view(0, now).purchase, PurchaseState::Activating { .. }) && now - s.last_poll > ACTIVATION_POLL_MS && !s.offline;
        if due {
            s.last_poll = now;
        }
        due
    })
    .unwrap_or(false);
    if poll {
        run(w, B::Refresh);
        return;
    }
    let stale = with_state(|s| s.last_rev != s.ctrl.revision || matches!(s.last_purchase, PurchaseState::Activating { .. })).unwrap_or(false);
    if stale {
        push_all(w);
    }
}

/// Réglages ▸ Abonnement ouverts : droits relus.
pub(super) fn settings_opened(w: &Rc<RefCell<Win>>) {
    let server = {
        let mut win = w.borrow_mut();
        ensure(&mut win);
        with_state(|s| s.server).unwrap_or(false)
    };
    if server {
        run(w, B::Refresh);
    } else {
        push_all(w);
    }
}

// ------------------------------------------------------------------ gestes

fn act(w: &Rc<RefCell<Win>>, verb: &str, arg: &str) {
    match verb {
        "period" => {
            with_state(|s| s.period = arg.parse().unwrap_or(1).clamp(0, 1));
            push_all(w);
        }
        "buy" => {
            let period = with_state(|s| if s.period == 0 { "monthly" } else { "yearly" }).unwrap_or("yearly");
            run(w, B::BeginPurchase { plan: arg.to_string(), period: period.to_string() });
        }
        "upgrade" => {
            push_all(w);
            if let Some(a) = w.borrow().app() {
                show_upgrade(&a);
            }
        }
        "manage" => {
            run(w, B::Manage { action: None });
        }
        "refresh" => {
            run(w, B::Refresh);
            w.borrow_mut().toast(&t("desktop-billing-refreshing"));
        }
        "trial" => {
            run(w, B::StartTrial);
        }
        "redeem" => {
            let code = arg.trim().to_string();
            if !code.is_empty() {
                run(w, B::RedeemCode { code });
                if let Some(a) = w.borrow().app() {
                    a.global::<crate::Bill>().set_code("".into());
                }
            }
        }
        "dismiss" => {
            run(w, B::Dismiss);
            set_all(|a| a.global::<crate::Bill>().set_modal("".into()));
        }
        "close" => {
            if let Some(a) = w.borrow().app() {
                a.global::<crate::Bill>().set_modal("".into());
            }
            // Un échec affiché dans la feuille est oublié avec elle.
            let failed = with_state(|s| matches!(s.ctrl.view(0, 0).purchase, PurchaseState::Failed { .. })).unwrap_or(false);
            if failed {
                run(w, B::Dismiss);
            }
        }
        _ => {}
    }
}

pub(super) fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let g = app.global::<crate::Bill>();
    on!(g, on_act, win, |verb, arg| act(&win, verb.as_str(), arg.as_str()));
    {
        let mut w = win.borrow_mut();
        ensure(&mut w);
    }
    let owned = win.borrow().lib.owned_note_count();
    if let Some(v) = with_state(|s| s.ctrl.view(owned, nb_app::now_ms())) {
        push_to(app, &v);
    }
}

// ------------------------------------------------------------------ captures (--shots)

/// Captures : compte « connecté » sans réseau, droits gratuits avec limite atteinte.
pub(crate) fn shot_free(w: &Rc<RefCell<Win>>, owned_limit: i64) {
    {
        let mut win = w.borrow_mut();
        ensure(&mut win);
    }
    with_state(|s| {
        s.server = true;
        s.prices = parse_prices(br#"[{"plan":"notes","periods":[{"period":"monthly","price":"2,99","currency":"EUR"},{"period":"yearly","price":"14,99","currency":"EUR"}]},{"plan":"study","periods":[{"period":"monthly","price":"4,99","currency":"EUR"},{"period":"yearly","price":"29,99","currency":"EUR"}]},{"plan":"study_max","periods":[{"period":"monthly","price":"11,99","currency":"EUR"},{"period":"yearly","price":"89,99","currency":"EUR"}]}]"#);
    });
    run(w, B::SetServerEnabled { enabled: true });
    let json = format!(
        r#"{{"plan":"free","plan_name":"Gratuit","paid":false,"plan_source":"none","capabilities":{{"live_transcription":false}},"limits":{{"max_notes":{owned_limit},"history_days":7}},"counters":[{{"key":"ai_actions","used":14,"limit":20,"window":"monthly","resets_at_ms":{}}}]}}"#,
        nb_app::now_ms() + 12 * 86_400_000
    );
    run(w, B::EntitlementsPushed { json });
    answer_parked(w, 200, b"{}");
}

/// Captures : répond aux requêtes en attente (chemin → corps).
pub(crate) fn answer_parked(w: &Rc<RefCell<Win>>, status: u16, body: &[u8]) {
    let parked = with_state(|s| std::mem::take(&mut s.parked)).unwrap_or_default();
    for r in parked {
        let b = match r.path.as_str() {
            "/v1/billing/checkout" => br#"{"checkout_url":"https://paiement.exemple/session"}"#.to_vec(),
            _ => body.to_vec(),
        };
        if r.path == "/v1/me/entitlements" && b == b"{}" {
            // Pas de droits fournis : la requête reste sans effet.
            deliver(w, r.id, 204, Vec::new());
        } else {
            deliver(w, r.id, status, b);
        }
    }
    push_all(w);
}

/// Captures : achat de « study » jusqu'à la confirmation.
pub(crate) fn shot_purchase(w: &Rc<RefCell<Win>>, step: u8) {
    match step {
        0 => {
            act(w, "buy", "study");
            answer_parked(w, 200, b"{}");
            run(w, B::StripeReturned { url: "dowze-note://billing/success?session_id=cs_test".into() });
        }
        _ => {
            let paid = format!(
                r#"{{"plan":"study","plan_name":"Étude","paid":true,"plan_source":"stripe","renews_at_ms":{},"capabilities":{{"ai_summaries":true,"ai_study":true,"transcription":true,"unlimited_notes":true}},"limits":{{"history_days":30}},"counters":[{{"key":"ai_actions","used":14,"limit":400,"window":"monthly","resets_at_ms":{}}}]}}"#,
                nb_app::now_ms() + 365 * 86_400_000,
                nb_app::now_ms() + 12 * 86_400_000
            );
            answer_parked(w, 200, paid.as_bytes());
        }
    }
}

/// Captures : URL que l'app aurait ouvertes.
#[allow(dead_code)]
pub(crate) fn shot_opened() -> Vec<String> {
    with_state(|s| s.opened.clone()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn billing_links_route_to_stripe_returned() {
        assert_eq!(link_command("dowze-note://billing/success?session_id=cs_1"), Some(B::StripeReturned { url: "dowze-note://billing/success?session_id=cs_1".into() }));
        assert!(matches!(link_command("dowze-note://billing/cancel"), Some(B::StripeReturned { .. })));
        assert_eq!(link_command("dowze-note://billing/other"), None);
        assert_eq!(link_command("dowze-note://calendar-connected"), None);
    }

    #[test]
    fn http_base_from_sync_url() {
        assert_eq!(http_base("wss://dowze-note.exemple/v1/sync"), "https://dowze-note.exemple");
        assert_eq!(http_base("ws://127.0.0.1:8080/v1/sync/"), "http://127.0.0.1:8080");
        assert_eq!(http_base("https://dowze-note.exemple/"), "https://dowze-note.exemple");
        assert_eq!(http_base(""), "");
    }

    #[test]
    fn catalogue_prices_and_dates() {
        let p = parse_prices(br#"{"plans":[{"plan":"study","periods":[{"period":"yearly","price":29.99,"currency":"eur"}]}]}"#);
        let s = p.get(&("study".to_string(), "yearly".to_string())).unwrap();
        assert!(s.starts_with("29,99\u{a0}€"), "{s}");
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_771), (2026, 11, 14));
    }
}
