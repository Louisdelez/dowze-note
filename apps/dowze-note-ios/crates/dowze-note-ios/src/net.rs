//! Exécuteur HTTP unique (`NSURLSession`) :
//!
//! * la file réseau de `nb-app` (`Command::TakeNetRequests` → `NetRequestRecord` → `Command::
//!   NetResponse`) : calendrier, abonnement, synchronisation (relecture de la bibliothèque,
//!   rattrapage de journal, assets par morceaux `Range`, envois multipart) ;
//! * les requêtes propres à la coquille (connexion, compte, signalements).
//!
//! Adresse déduite de celle de la synchronisation, jeton d'accès en `Authorization: Bearer`
//! (sauf flux ICS `external`). Une réponse 401 renouvelle le jeton puis rejoue la requête une
//! fois (`account::reauthorize`). La réponse revient sur le thread principal.

use block2::RcBlock;
use dowze_note_ios_core::net_plan::{self, Plan, PlanError};
use nb_app::net::NetRequestRecord;
use objc2_foundation::{NSData, NSError, NSHTTPURLResponse, NSMutableURLRequest, NSString, NSURLResponse, NSURLSession, NSURL};

use crate::app::state;

/// Réponse : statut (0 = échec réseau), corps, type de contenu.
pub type Done = Box<dyn FnOnce(u16, Vec<u8>, Option<String>)>;

/// Adresse de la synchronisation et jeton d'accès (réglages de `nb-app` ; vides = pas de compte).
pub fn server() -> (String, String) {
    use nb_app::store::LibraryStore;
    state::with(|a| {
        let read = |k: &str| a.core.lib.store.setting(k).ok().flatten().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
        (read(nb_app::sync::URL_KEY), read(nb_app::sync::TOKEN_KEY))
    })
    .unwrap_or_default()
}

/// Compte connecté (serveur et jeton réglés).
pub fn signed_in() -> bool {
    let (url, token) = server();
    !url.trim().is_empty() && !token.is_empty()
}

/// Réponse d'une requête de la file : identifiant, statut, corps, type de contenu.
pub type RecordDone = Box<dyn FnOnce(u64, u16, Vec<u8>, Option<String>)>;

/// Exécute une requête de la file de `nb-app` ; `done(id, statut, corps, type)`.
pub fn execute_record(r: NetRequestRecord, done: RecordDone) {
    let (url, token) = server();
    let id = r.id;
    let external = r.external;
    match net_plan::plan(&r, &url, &token) {
        Err(PlanError::NoServer | PlanError::BadUrl) => done(id, 0, Vec::new(), None),
        Ok(p) => {
            let max = p.max_bytes;
            run(p, Box::new(move |status, body, ct| {
                if net_plan::needs_reauth(status, external) {
                    // Jeton expiré : renouvellement, puis la requête est rejouée une fois.
                    crate::account::reauthorize(Box::new(move |ok| {
                        if !ok {
                            done(id, 401, Vec::new(), None);
                            return;
                        }
                        let (url, token) = server();
                        match net_plan::plan(&r, &url, &token) {
                            Ok(p) => run(p, Box::new(move |s, b, c| done(id, s, b, c))),
                            Err(_) => done(id, 0, Vec::new(), None),
                        }
                    }));
                    return;
                }
                match net_plan::bounded(body, max) {
                    Some(b) => done(id, status, b, ct),
                    None => done(id, 0, Vec::new(), None),
                }
            }));
        }
    }
}

/// Requête propre à la coquille ; `path` relatif au serveur ; `authorized` : avec le jeton.
pub fn request(method: &str, path: &str, body: Option<Vec<u8>>, authorized: bool, done: Done) {
    let (url, token) = server();
    request_to(&url, if authorized { &token } else { "" }, method, path, body, done);
}

/// Requête vers un serveur donné (connexion : le compte n'est pas encore réglé).
pub fn request_to(sync_url: &str, token: &str, method: &str, path: &str, body: Option<Vec<u8>>, done: Done) {
    let rec = NetRequestRecord {
        id: 0,
        source: nb_app::net::NetSource::Sync,
        method: method.to_owned(),
        path: path.to_owned(),
        content_type: body.as_ref().map(|_| "application/json".to_owned()),
        body,
        external: false,
        headers: Vec::new(),
    };
    match net_plan::plan(&rec, sync_url, token) {
        Ok(p) => run(p, done),
        Err(_) => done(0, Vec::new(), None),
    }
}

/// Exécution d'un plan par `NSURLSession`.
fn run(p: Plan, done: Done) {
    let Some(u) = NSURL::URLWithString(&NSString::from_str(&p.url)) else {
        done(0, Vec::new(), None);
        return;
    };
    let req = NSMutableURLRequest::requestWithURL(&u);
    req.setHTTPMethod(&NSString::from_str(&p.method));
    req.setTimeoutInterval(f64::from(p.timeout_s));
    for (k, v) in &p.headers {
        req.setValue_forHTTPHeaderField(Some(&NSString::from_str(v)), &NSString::from_str(k));
    }
    if let Some(b) = &p.body {
        req.setHTTPBody(Some(&NSData::with_bytes(b)));
    }
    let https_only = p.https_redirects_only;
    // Rappel sur une file quelconque : retour au thread principal avec la fermeture.
    let mtm = objc2::MainThreadMarker::new().expect("thread principal");
    let cb = std::sync::Arc::new(dispatch2::MainThreadBound::new(std::sync::Mutex::new(Some(done)), mtm));
    let block = RcBlock::new(move |data: *mut NSData, resp: *mut NSURLResponse, _err: *mut NSError| {
        let bytes = unsafe { data.as_ref() }.map(|d| d.to_vec()).unwrap_or_default();
        let (mut status, ctype, final_url) = unsafe { resp.as_ref() }
            .map(|r| {
                let s = r.downcast_ref::<NSHTTPURLResponse>().map(|h| h.statusCode() as u16).unwrap_or(0);
                (s, r.MIMEType().map(|m| m.to_string()), r.URL().and_then(|u| u.scheme()).map(|s| s.to_string()))
            })
            .unwrap_or((0, None, None));
        // Flux ICS : une redirection vers http (non chiffré) est refusée.
        if https_only && final_url.as_deref().is_some_and(|s| !s.eq_ignore_ascii_case("https")) {
            status = 0;
        }
        let cb = cb.clone();
        dispatch2::DispatchQueue::main().exec_async(move || {
            let mtm = objc2::MainThreadMarker::new().expect("thread principal");
            if let Some(f) = cb.get(mtm).lock().ok().and_then(|mut o| o.take()) {
                f(status, if status == 0 { Vec::new() } else { bytes }, ctype);
            }
        });
    });
    let task = unsafe { NSURLSession::sharedSession().dataTaskWithRequest_completionHandler(&req, &block) };
    task.resume();
}
