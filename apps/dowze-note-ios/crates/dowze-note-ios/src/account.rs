//! Compte Dowze Note côté iOS : session (jetons dans le trousseau, jeton d'accès remis à la
//! synchronisation par `SyncConfigure`), connexion par lien e-mail et par Sign in with Apple
//! (`ASAuthorizationController`), renouvellement, déconnexion, suppression du compte (délai de
//! grâce), profil de confidentialité, accord pour l'IA, file des signalements. La logique pure est
//! dans `dowze_note_ios_core::{auth, consent, report}`.

use std::cell::RefCell;

use dowze_note_ios_core::auth::{self, AppleCredential, Privacy, Request, Tokens};
use dowze_note_ios_core::consent::{self, AiFeature, AiGate, Consent};
use dowze_note_ios_core::l10n::{t, t_args};
use dowze_note_ios_core::report::{self, Queue, Report, Sent};
use nb_app::api::Command;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, AllocAnyThread, MainThreadMarker, MainThreadOnly};
use objc2_authentication_services::{
    ASAuthorization, ASAuthorizationAppleIDCredential, ASAuthorizationAppleIDProvider, ASAuthorizationController, ASAuthorizationControllerDelegate, ASAuthorizationControllerPresentationContextProviding,
    ASAuthorizationRequest, ASAuthorizationScopeEmail, ASAuthorizationScopeFullName,
};
use objc2_foundation::{NSArray, NSError, NSString};

use crate::app::defaults;
use crate::app::state::{self, Change};
use crate::net;

const SERVER_KEY: &str = "ios.server_url";
const EMAIL_KEY: &str = "ios.account_email";
const DELETION_KEY: &str = "ios.deletion_at_ms";
const CONSENT_KEY: &str = "ios.ai_consent";
const REPORTS_KEY: &str = "ios.ai_reports";

type Waiter = Box<dyn FnOnce(bool)>;

#[derive(Default)]
struct Session {
    tokens: Option<Tokens>,
    privacy: Option<Privacy>,
    refreshing: bool,
    waiters: Vec<Waiter>,
    /// Nonce brut de la demande Sign in with Apple en cours.
    apple_nonce: Option<String>,
    apple: Option<(Retained<ASAuthorizationController>, Retained<AppleDelegate>)>,
    last_reports_try: i64,
    /// Clé du signalement envoyé au cœur, en attente de son issue.
    report_in_flight: Option<String>,
}

thread_local! {
    static SESSION: RefCell<Session> = RefCell::new(Session::default());
}

fn with<R>(f: impl FnOnce(&mut Session) -> R) -> R {
    SESSION.with(|s| f(&mut s.borrow_mut()))
}

// ===================================================================== état

/// Rétablit la session enregistrée (lancement).
pub fn init() {
    let tokens = keychain::load().and_then(|s| Tokens::from_json(&s));
    let now = nb_app::now_ms();
    match tokens {
        Some(t) if !t.expired(now) => {
            with(|s| s.tokens = Some(t.clone()));
            let url = server_url();
            if !url.is_empty() {
                state::dispatch(Command::SyncConfigure { url, token: t.access_token });
            }
            fetch_privacy();
        }
        Some(_) => {
            keychain::delete();
        }
        None => {}
    }
}

/// Adresse de la synchronisation retenue (`wss://…/v1/sync`), même déconnecté.
pub fn server_url() -> String {
    defaults::get(SERVER_KEY).filter(|s| !s.is_empty()).unwrap_or_else(|| net::server().0)
}

/// Enregistre l'adresse saisie du serveur ; `Err` : clé du message.
pub fn set_server_url(input: &str) -> Result<String, &'static str> {
    let url = auth::server_sync_url(input)?;
    defaults::set(SERVER_KEY, Some(&url));
    Ok(url)
}

/// Adresse lisible du serveur (`https://hôte`).
pub fn server_label() -> String {
    let u = server_url();
    nb_app::learn::http_base(&u)
}

pub fn signed_in() -> bool {
    with(|s| s.tokens.is_some())
}

pub fn email() -> String {
    defaults::get(EMAIL_KEY).unwrap_or_default()
}

pub fn privacy() -> Option<Privacy> {
    with(|s| s.privacy.clone())
}

/// Suppression du compte demandée (date d'effacement), tant qu'on ne s'est pas reconnecté.
pub fn pending_deletion() -> Option<i64> {
    defaults::get(DELETION_KEY).and_then(|s| s.parse().ok())
}

fn changed() {
    state::broadcast(&Change::Account);
}

// ===================================================================== connexion

fn send(sync_url: &str, token: &str, r: Request, done: net::Done) {
    let body = r.body.map(|b| b.to_string().into_bytes());
    net::request_to(sync_url, if r.authorized { token } else { "" }, r.method, r.path, body, done);
}

/// Lien de connexion par e-mail ; `done(Ok)` quand le serveur l'a envoyé.
pub fn send_magic_link(email: &str, done: impl FnOnce(Result<(), String>) + 'static) {
    let url = server_url();
    if url.is_empty() {
        done(Err(t("auth-server-missing")));
        return;
    }
    let r = match auth::magic_link(email) {
        Ok(r) => r,
        Err(k) => {
            done(Err(t(k)));
            return;
        }
    };
    defaults::set(EMAIL_KEY, Some(email.trim()));
    send(&url, "", r, Box::new(move |status, body, _| {
        if (200..300).contains(&status) {
            done(Ok(()));
        } else {
            done(Err(t(auth::failure_key(status, &body))));
        }
    }));
}

/// Lien `dowze-note://auth/magic?token=…` ouvert : échange contre une session.
pub fn verify_magic(token: &str) {
    let url = server_url();
    if url.is_empty() {
        state::broadcast(&Change::Toast(t("auth-server-missing")));
        return;
    }
    state::broadcast(&Change::Toast(t("auth-signing-in")));
    let u = url.clone();
    send(&url, "", auth::magic_verify(token, None), Box::new(move |status, body, _| finish_login(&u, status, &body)));
}

fn finish_login(sync_url: &str, status: u16, body: &[u8]) {
    let parsed = (200..300).contains(&status).then(|| auth::parse_login(body)).flatten();
    let Some((acct, tokens)) = parsed else {
        state::broadcast(&Change::Toast(t(auth::failure_key(status, body))));
        return;
    };
    keychain::save(&tokens.to_json());
    if !acct.email.is_empty() {
        defaults::set(EMAIL_KEY, Some(&acct.email));
    }
    // Se reconnecter annule une suppression en attente (côté serveur aussi).
    defaults::set(DELETION_KEY, None);
    defaults::set(SERVER_KEY, Some(sync_url));
    with(|s| s.tokens = Some(tokens.clone()));
    state::dispatch(Command::SyncConfigure { url: sync_url.to_owned(), token: tokens.access_token });
    fetch_privacy();
    state::broadcast(&Change::Toast(t_args("auth-signed-in", &[("email", acct.email.as_str().into())])));
    changed();
}

// --------------------------------------------------------------------- Sign in with Apple

define_class!(
    /// Délégué et ancre de présentation de `ASAuthorizationController`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteAppleSignInDelegate"]
    pub struct AppleDelegate;

    unsafe impl NSObjectProtocol for AppleDelegate {}

    unsafe impl ASAuthorizationControllerDelegate for AppleDelegate {
        #[unsafe(method(authorizationController:didCompleteWithAuthorization:))]
        fn completed(&self, _c: &ASAuthorizationController, a: &ASAuthorization) {
            apple_completed(a);
        }

        #[unsafe(method(authorizationController:didCompleteWithError:))]
        fn failed(&self, _c: &ASAuthorizationController, e: &NSError) {
            with(|s| {
                s.apple = None;
                s.apple_nonce = None;
            });
            // 1001 : annulé par l'utilisateur (pas de message).
            if e.code() != 1001 {
                state::broadcast(&Change::Toast(t("auth-apple-failed")));
            }
        }
    }

    unsafe impl ASAuthorizationControllerPresentationContextProviding for AppleDelegate {
        #[unsafe(method_id(presentationAnchorForAuthorizationController:))]
        fn anchor(&self, _c: &ASAuthorizationController) -> Retained<objc2_ui_kit::UIWindow> {
            crate::services::key_window(self.mtm()).unwrap_or_else(|| objc2_ui_kit::UIWindow::new(self.mtm()))
        }
    }
);

/// Octets aléatoires du système (`SecRandomCopyBytes`).
fn random_bytes() -> Vec<u8> {
    let mut b = vec![0u8; 32];
    // SAFETY : tampon valide de 32 octets ; `kSecRandomDefault` = pointeur nul.
    let rc = unsafe { objc2_security::SecRandomCopyBytes(std::ptr::null_mut(), b.len(), std::ptr::NonNull::new_unchecked(b.as_mut_ptr().cast())) };
    if rc != 0 {
        // Repli : deux UUID aléatoires (version 4).
        b = format!("{}{}", objc2_foundation::NSUUID::new().UUIDString(), objc2_foundation::NSUUID::new().UUIDString()).into_bytes();
    }
    b
}

/// « Continuer avec Apple ».
pub fn sign_in_with_apple(mtm: MainThreadMarker) {
    if server_url().is_empty() {
        state::broadcast(&Change::Toast(t("auth-server-missing")));
        return;
    }
    let Some(n) = auth::nonce(&random_bytes()) else { return };
    unsafe {
        let provider = ASAuthorizationAppleIDProvider::new();
        let req = provider.createRequest();
        req.setRequestedScopes(Some(&NSArray::from_slice(&[ASAuthorizationScopeFullName, ASAuthorizationScopeEmail])));
        req.setNonce(Some(&NSString::from_str(&n.hashed)));
        let r: Retained<ASAuthorizationRequest> = Retained::into_super(Retained::into_super(req));
        let controller = ASAuthorizationController::initWithAuthorizationRequests(ASAuthorizationController::alloc(), &NSArray::from_retained_slice(&[r]));
        let d: Retained<AppleDelegate> = msg_send![AppleDelegate::alloc(mtm), init];
        controller.setDelegate(Some(ProtocolObject::from_ref(&*d)));
        controller.setPresentationContextProvider(Some(ProtocolObject::from_ref(&*d)));
        controller.performRequests();
        with(|s| {
            s.apple_nonce = Some(n.raw);
            s.apple = Some((controller, d));
        });
    }
}

fn apple_completed(a: &ASAuthorization) {
    let raw = with(|s| {
        s.apple = None;
        s.apple_nonce.take()
    });
    let cred = unsafe { a.credential() };
    let any: &objc2::runtime::AnyObject = AsRef::as_ref(&*cred);
    let Some(c) = any.downcast_ref::<ASAuthorizationAppleIDCredential>() else {
        state::broadcast(&Change::Toast(t("auth-apple-failed")));
        return;
    };
    let utf8 = |d: Option<Retained<objc2_foundation::NSData>>| d.and_then(|d| String::from_utf8(d.to_vec()).ok());
    let cred = unsafe {
        let name = c.fullName();
        AppleCredential {
            identity_token: utf8(c.identityToken()).unwrap_or_default(),
            authorization_code: utf8(c.authorizationCode()),
            user: c.user().to_string(),
            email: c.email().map(|e| e.to_string()),
            given_name: name.as_ref().and_then(|n| n.givenName()).map(|s| s.to_string()),
            family_name: name.as_ref().and_then(|n| n.familyName()).map(|s| s.to_string()),
        }
    };
    let (Some(raw), url) = (raw, server_url()) else { return };
    // Prénom et nom : fournis par Apple à la première autorisation seulement, envoyés tels quels.
    let bundle = objc2_foundation::NSBundle::mainBundle().bundleIdentifier().map(|s| s.to_string());
    match auth::apple_native(&cred, &raw, bundle.as_deref(), None) {
        Ok(r) => {
            state::broadcast(&Change::Toast(t("auth-signing-in")));
            let u = url.clone();
            send(&url, "", r, Box::new(move |status, body, _| finish_login(&u, status, &body)));
        }
        Err(k) => state::broadcast(&Change::Toast(t(k))),
    }
}

// ===================================================================== jetons

/// Horloge : renouvellement avant expiration, envoi des signalements en attente.
pub fn tick(now: i64) {
    let due = with(|s| s.tokens.as_ref().is_some_and(|t| t.needs_refresh(now)) && !s.refreshing);
    if due {
        reauthorize(Box::new(|_| {}));
    }
    let retry = with(|s| {
        let d = now - s.last_reports_try > 60_000;
        if d {
            s.last_reports_try = now;
        }
        d
    });
    reports_tick();
    if retry && signed_in() {
        flush_reports();
    }
}

/// Renouvelle le jeton d'accès (une seule requête à la fois) puis appelle `then(ok)`.
pub fn reauthorize(then: Waiter) {
    let start = with(|s| {
        s.waiters.push(then);
        let go = !s.refreshing && s.tokens.is_some();
        if go {
            s.refreshing = true;
        }
        (go, s.tokens.clone(), s.refreshing)
    });
    match start {
        (true, Some(tokens), _) => {
            let url = server_url();
            let u = url.clone();
            send(&url, "", auth::refresh(&tokens.refresh_token), Box::new(move |status, body, _| {
                let fresh = (200..300).contains(&status).then(|| auth::parse_refresh(&body)).flatten();
                let ok = match fresh {
                    Some(t) => {
                        keychain::save(&t.to_json());
                        with(|s| s.tokens = Some(t.clone()));
                        state::dispatch(Command::SyncConfigure { url: u, token: t.access_token });
                        true
                    }
                    None if status == 0 || status >= 500 => false,
                    None => {
                        // Jeton long refusé : session terminée.
                        sign_out_local();
                        state::broadcast(&Change::Toast(t("auth-session-expired")));
                        false
                    }
                };
                let waiters = with(|s| {
                    s.refreshing = false;
                    std::mem::take(&mut s.waiters)
                });
                for w in waiters {
                    w(ok);
                }
            }));
        }
        (false, None, false) => {
            let waiters = with(|s| std::mem::take(&mut s.waiters));
            for w in waiters {
                w(false);
            }
        }
        _ => {}
    }
}

/// Déconnexion (révoque la session côté serveur, puis efface la session locale).
pub fn sign_out() {
    if let Some(tk) = with(|s| s.tokens.clone()) {
        let (url, token) = net::server();
        send(&url, &token, auth::logout(&tk.refresh_token), Box::new(|_, _, _| {}));
    }
    sign_out_local();
}

fn sign_out_local() {
    keychain::delete();
    with(|s| {
        s.tokens = None;
        s.privacy = None;
    });
    state::dispatch(Command::SyncConfigure { url: String::new(), token: String::new() });
    changed();
}

// ===================================================================== compte

/// Suppression du compte : `done(Ok(date d'effacement))`.
pub fn delete_account(done: impl FnOnce(Result<i64, String>) + 'static) {
    let (url, token) = net::server();
    send(&url, &token, auth::delete_account(), Box::new(move |status, body, _| {
        match ((200..300).contains(&status), auth::parse_deletion(&body)) {
            (true, Some(at)) => {
                defaults::set(DELETION_KEY, Some(&at.to_string()));
                sign_out_local();
                done(Ok(at));
            }
            _ => done(Err(auth::error_code(&body).unwrap_or_else(|| if status == 0 { t("auth-offline") } else { format!("HTTP {status}") }))),
        }
    }));
}

/// Relit le profil de confidentialité (tranche d'âge, IA permise, suppression en attente).
pub fn fetch_privacy() {
    let (url, token) = net::server();
    send(&url, &token, auth::privacy(), Box::new(|status, body, _| {
        if let Some(p) = (200..300).contains(&status).then(|| auth::parse_privacy(&body)).flatten() {
            with(|s| s.privacy = Some(p));
            changed();
        }
    }));
}

// ===================================================================== accord pour l'IA

pub fn consent() -> Consent {
    defaults::get(CONSENT_KEY).map(|s| Consent::from_json(&s)).unwrap_or_default()
}

pub fn set_consent(c: &Consent) {
    defaults::set(CONSENT_KEY, Some(&c.to_json()));
    changed();
}

/// Avant d'envoyer du contenu à l'IA : `then()` si permis, sinon écran d'accord (ou message).
pub fn ai_gate(vc: &objc2_ui_kit::UIViewController, feature: AiFeature, then: impl Fn() + 'static) {
    let p = privacy();
    match consent::gate(&consent(), p.as_ref()) {
        AiGate::Allowed => then(),
        AiGate::Blocked(k) => crate::ui::util::alert(vc, &t(consent::title_key(feature)), &t(k)),
        g => crate::ui::account_ui::present_consent(vc, feature, matches!(g, AiGate::OffByDefault), then),
    }
}

/// Mineur : active l'IA pour le compte (`PATCH /v1/me`), puis `done(ok)`.
pub fn enable_ai(done: impl FnOnce(bool) + 'static) {
    let (url, token) = net::server();
    send(&url, &token, auth::set_ai_enabled(true), Box::new(move |status, _, _| {
        let ok = (200..300).contains(&status);
        if ok {
            fetch_privacy();
        }
        done(ok);
    }));
}

// ===================================================================== signalements

/// Signale une réponse de l'IA : file persistée, envoi par `LearnCommand::ReportAnswer`.
pub fn report(r: Report) {
    let mut q = Queue::from_json(&defaults::get(REPORTS_KEY).unwrap_or_default());
    q.push(r);
    defaults::set(REPORTS_KEY, Some(&q.to_json()));
    with(|s| s.last_reports_try = 0);
    flush_reports();
}

fn save_queue(q: &Queue) {
    defaults::set(REPORTS_KEY, Some(&q.to_json()));
}

/// Envoie le signalement en tête de file (un seul à la fois ; la réponse est lue par
/// [`reports_tick`] dans `LearnRecord::report`).
fn flush_reports() {
    if with(|s| s.report_in_flight.is_some()) {
        return;
    }
    let mut q = Queue::from_json(&defaults::get(REPORTS_KEY).unwrap_or_default());
    let Some(first) = q.0.first().cloned() else { return };
    match state::dispatch(Command::Learn { handle: None, cmd: first.command() }) {
        nb_app::api::Reply::Learn(nb_app::learn::LearnReply::Error(e)) if !report::transient(&e) => {
            // Refus immédiat (réponse introuvable, motif invalide) : abandonné.
            q.0.remove(0);
            save_queue(&q);
            state::broadcast(&Change::Toast(e.title));
            flush_reports();
        }
        nb_app::api::Reply::Learn(nb_app::learn::LearnReply::Error(_)) => {
            state::broadcast(&Change::Toast(t("report-queued")));
        }
        _ => with(|s| s.report_in_flight = Some(first.key())),
    }
}

/// Lit l'issue du signalement en cours dans `LearnRecord::report` (le cœur affiche lui-même
/// « Merci » ou « déjà signalé ») et passe au suivant, ou le garde pour plus tard.
fn reports_tick() {
    let Some(key) = with(|s| s.report_in_flight.clone()) else { return };
    let Some(rec) = state::with(|a| a.core.learn_record(None).report) else { return };
    match report::outcome(&key, &rec.state, &rec.key) {
        Sent::Waiting => {}
        Sent::Retry => {
            with(|s| s.report_in_flight = None);
            state::broadcast(&Change::Toast(t("report-queued")));
        }
        Sent::Delivered | Sent::Dropped => {
            with(|s| s.report_in_flight = None);
            let mut q = Queue::from_json(&defaults::get(REPORTS_KEY).unwrap_or_default());
            if q.0.first().is_some_and(|r| r.key() == key) {
                q.0.remove(0);
            }
            save_queue(&q);
            flush_reports();
        }
    }
}

// ===================================================================== trousseau

mod keychain {
    //! Jetons de session dans le trousseau (élément « mot de passe générique », accessible après
    //! le premier déverrouillage, jamais sauvegardé hors de l'appareil).
    use objc2::runtime::AnyObject;
    use objc2_core_foundation::{CFDictionary, CFString, CFType};
    use objc2_foundation::{NSData, NSMutableDictionary, NSString};
    use objc2_security::{
        kSecAttrAccessible, kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly, kSecAttrAccount, kSecAttrService, kSecClass, kSecClassGenericPassword, kSecMatchLimit, kSecMatchLimitOne, kSecReturnData, kSecValueData,
        SecItemAdd, SecItemCopyMatching, SecItemDelete,
    };

    const SERVICE: &str = "ch.dowzenote.session";
    const ACCOUNT: &str = "tokens";

    fn key(s: &'static CFString) -> &'static NSString {
        // SAFETY : CFString et NSString sont interchangeables (pont sans frais).
        unsafe { &*(s as *const CFString as *const NSString) }
    }

    fn base() -> objc2::rc::Retained<NSMutableDictionary<NSString, AnyObject>> {
        let d: objc2::rc::Retained<NSMutableDictionary<NSString, AnyObject>> = NSMutableDictionary::new();
        unsafe {
            d.setObject_forKey(key(kSecClassGenericPassword) as &AnyObject, objc2::runtime::ProtocolObject::from_ref(key(kSecClass)));
            d.setObject_forKey(&*NSString::from_str(SERVICE) as &AnyObject, objc2::runtime::ProtocolObject::from_ref(key(kSecAttrService)));
            d.setObject_forKey(&*NSString::from_str(ACCOUNT) as &AnyObject, objc2::runtime::ProtocolObject::from_ref(key(kSecAttrAccount)));
        }
        d
    }

    fn cf(d: &NSMutableDictionary<NSString, AnyObject>) -> &CFDictionary {
        // SAFETY : NSDictionary et CFDictionary sont interchangeables (pont sans frais).
        unsafe { &*(d as *const NSMutableDictionary<NSString, AnyObject> as *const CFDictionary) }
    }

    pub fn save(value: &str) {
        delete();
        let d = base();
        unsafe {
            d.setObject_forKey(&*NSData::with_bytes(value.as_bytes()) as &AnyObject, objc2::runtime::ProtocolObject::from_ref(key(kSecValueData)));
            d.setObject_forKey(key(kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly) as &AnyObject, objc2::runtime::ProtocolObject::from_ref(key(kSecAttrAccessible)));
            let rc = SecItemAdd(cf(&d), std::ptr::null_mut());
            if rc != 0 {
                log::warn!("dowze-note: trousseau, écriture refusée ({rc})");
            }
        }
    }

    pub fn load() -> Option<String> {
        let d = base();
        unsafe {
            d.setObject_forKey(&*objc2_foundation::NSNumber::new_bool(true) as &AnyObject, objc2::runtime::ProtocolObject::from_ref(key(kSecReturnData)));
            d.setObject_forKey(key(kSecMatchLimitOne) as &AnyObject, objc2::runtime::ProtocolObject::from_ref(key(kSecMatchLimit)));
            let mut out: *const CFType = std::ptr::null();
            if SecItemCopyMatching(cf(&d), &mut out) != 0 || out.is_null() {
                return None;
            }
            // Le résultat appartient à l'appelant (règle « Copy ») : repris par `Retained`.
            let data: objc2::rc::Retained<NSData> = objc2::rc::Retained::from_raw(out as *mut NSData)?;
            String::from_utf8(data.to_vec()).ok()
        }
    }

    pub fn delete() {
        let d = base();
        unsafe {
            let _ = SecItemDelete(cf(&d));
        }
    }
}
