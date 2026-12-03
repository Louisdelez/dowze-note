//! Exécuteur unique de la file réseau de `nb-app` (`Command::TakeNetRequests` →
//! `NetRequestRecord`, réponse `Command::NetResponse`) : calendrier, abonnement,
//! synchronisation (relecture de la bibliothèque, rattrapage de journal, assets par morceaux
//! `Range`, envois multipart). Ici, la traduction d'une requête en requête HTTP concrète ; la
//! coquille l'exécute avec `NSURLSession`.

use nb_app::net::NetRequestRecord;

use crate::links::request_url;

/// Délai d'une requête au serveur (s).
pub const SERVER_TIMEOUT_S: f64 = 60.0;
/// Délai d'un flux ICS lu par le client (s).
pub const EXTERNAL_TIMEOUT_S: f64 = 20.0;
/// Taille maximale d'un flux ICS (octets).
pub const EXTERNAL_MAX_BYTES: usize = 5 * 1024 * 1024;
/// Délai d'un transfert d'asset (morceau `Range` ou envoi) (s).
pub const ASSET_TIMEOUT_S: f64 = 300.0;

/// Requête HTTP prête à exécuter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub id: u64,
    pub url: String,
    pub method: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
    pub timeout_s: u32,
    /// Corps de réponse tronqué au-delà (0 : sans limite).
    pub max_bytes: usize,
    /// Redirections permises seulement vers https (flux ICS).
    pub https_redirects_only: bool,
}

/// Erreur de préparation : rendre `NetResponse { status: 0 }` aussitôt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanError {
    /// Pas de serveur configuré (ou adresse invalide).
    NoServer,
    /// URL externe non http(s).
    BadUrl,
}

/// Plan d'une requête de la file ; `sync_url` / `token` : réglages de la synchronisation.
pub fn plan(r: &NetRequestRecord, sync_url: &str, token: &str) -> Result<Plan, PlanError> {
    let url = request_url(sync_url, &r.path, r.external).ok_or(if r.external { PlanError::BadUrl } else { PlanError::NoServer })?;
    let mut headers: Vec<(String, String)> = Vec::new();
    if !r.external && !token.is_empty() {
        headers.push(("Authorization".into(), format!("Bearer {token}")));
    }
    if r.body.is_some() {
        headers.push(("Content-Type".into(), r.content_type.clone().unwrap_or_else(|| "application/json".into())));
    }
    if !r.external {
        headers.push(("Accept".into(), "application/json".into()));
    }
    for (k, v) in &r.headers {
        // Les en-têtes de la file l'emportent (`Accept` d'un téléchargement, `Range`).
        headers.retain(|(h, _)| !h.eq_ignore_ascii_case(k));
        headers.push((k.clone(), v.clone()));
    }
    let asset = r.path.contains("/assets") || r.headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("range"));
    let timeout = if r.external {
        EXTERNAL_TIMEOUT_S
    } else if asset {
        ASSET_TIMEOUT_S
    } else {
        SERVER_TIMEOUT_S
    };
    Ok(Plan {
        id: r.id,
        url,
        method: r.method.clone(),
        headers,
        body: r.body.clone(),
        timeout_s: timeout as u32,
        max_bytes: if r.external { EXTERNAL_MAX_BYTES } else { 0 },
        https_redirects_only: r.external,
    })
}

/// Réponse 401 d'une requête au serveur : renouveler le jeton puis la rejouer (une fois).
pub fn needs_reauth(status: u16, external: bool) -> bool {
    status == 401 && !external
}

/// Corps borné à `max` octets (0 : sans limite) ; `None` si trop gros (rendu comme un échec).
pub fn bounded(body: Vec<u8>, max: usize) -> Option<Vec<u8>> {
    (max == 0 || body.len() <= max).then_some(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_app::net::NetSource;

    fn rec(path: &str, external: bool, body: Option<&[u8]>, headers: &[(&str, &str)]) -> NetRequestRecord {
        NetRequestRecord {
            id: 9,
            source: NetSource::Sync,
            method: "GET".into(),
            path: path.into(),
            body: body.map(<[u8]>::to_vec),
            content_type: None,
            external,
            headers: headers.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
        }
    }

    #[test]
    fn plans() {
        let p = plan(&rec("/v1/library", false, None, &[]), "wss://dowze-note.ch/v1/sync", "T").unwrap();
        assert_eq!(p.url, "https://dowze-note.ch/v1/library");
        assert!(p.headers.contains(&("Authorization".into(), "Bearer T".into())));
        assert_eq!(p.timeout_s, 60);
        let p = plan(&rec("/v1/assets/abc", false, None, &[("Range", "bytes=0-1023"), ("Accept", "*/*")]), "ws://h:8080/v1/sync", "T").unwrap();
        assert!(p.headers.contains(&("Range".into(), "bytes=0-1023".into())));
        assert_eq!(p.headers.iter().filter(|(k, _)| k == "Accept").count(), 1);
        assert_eq!(p.timeout_s, 300);
        let up = rec("/v1/assets", false, Some(b"--x"), &[("Content-Type", "multipart/form-data; boundary=x")]);
        let p = plan(&up, "ws://h/v1/sync", "T").unwrap();
        assert_eq!(p.headers.iter().filter(|(k, _)| k.eq_ignore_ascii_case("content-type")).map(|(_, v)| v.as_str()).collect::<Vec<_>>(), vec!["multipart/form-data; boundary=x"]);
        let ics = plan(&rec("https://cal.example/a.ics", true, None, &[]), "", "T").unwrap();
        assert!(ics.headers.iter().all(|(k, _)| k != "Authorization"));
        assert_eq!((ics.max_bytes, ics.timeout_s, ics.https_redirects_only), (EXTERNAL_MAX_BYTES, 20, true));
        assert_eq!(plan(&rec("/v1/me", false, None, &[]), "", "T"), Err(PlanError::NoServer));
        assert_eq!(plan(&rec("file:///etc/passwd", true, None, &[]), "", ""), Err(PlanError::BadUrl));
        let json = plan(&rec("/v1/billing", false, Some(b"{}"), &[]), "ws://h/v1/sync", "").unwrap();
        assert!(json.headers.contains(&("Content-Type".into(), "application/json".into())));
        assert!(needs_reauth(401, false) && !needs_reauth(401, true) && !needs_reauth(403, false));
        assert_eq!(bounded(vec![0; 10], 5), None);
        assert_eq!(bounded(vec![0; 10], 0).map(|b| b.len()), Some(10));
    }
}
