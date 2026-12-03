//! Compte Dowze Note : connexion (lien par e-mail, Sign in with Apple), jetons (accès court,
//! renouvellement), suppression du compte (délai de grâce de 30 jours), profil de
//! confidentialité. Requêtes et réponses du serveur (`server/src/auth`, `account.rs`,
//! `compliance.rs`) ; la coquille les exécute et garde le jeton long dans le trousseau.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// `POST` : envoie le lien de connexion par e-mail (réponse 204).
pub const MAGIC_LINK_PATH: &str = "/v1/auth/magic-link";
/// `POST {token}` : échange le jeton du lien contre `{user, tokens}`.
pub const MAGIC_VERIFY_PATH: &str = "/v1/auth/magic-link/verify";
/// `POST {identity_token, authorization_code, nonce, given_name?, family_name?, client_id?,
/// device_id?}` : Sign in with Apple natif → `{user, tokens, apple: {private_email}}`.
pub const APPLE_NATIVE_PATH: &str = "/v1/auth/apple/native";
/// `POST {refresh_token}` → `{tokens}`.
pub const REFRESH_PATH: &str = "/v1/auth/refresh";
/// `POST {refresh_token}` : déconnexion de la session.
pub const LOGOUT_PATH: &str = "/v1/auth/logout";
/// `GET` : compte ; `DELETE` : suppression demandée → `{deletion_at_ms}` ; `PATCH {ai_enabled}`.
pub const ME_PATH: &str = "/v1/me";
/// `GET` : profil de confidentialité (tranche d'âge, IA permise, suppression en attente).
pub const PRIVACY_PATH: &str = "/v1/me/privacy";

/// Marge avant expiration à partir de laquelle le jeton d'accès est renouvelé.
pub const REFRESH_MARGIN_MS: i64 = 120_000;

/// Adresse saisie du serveur (`dowze-note.exemple.ch`, `https://…`, `http://…:8080`, `wss://…/v1/sync`)
/// → URL de la synchronisation (`wss://hôte/v1/sync`) ; `Err` : clé du message.
pub fn server_sync_url(input: &str) -> Result<String, &'static str> {
    let s = input.trim();
    if s.is_empty() || s.contains(char::is_whitespace) {
        return Err("auth-server-missing");
    }
    let (scheme, rest) = match s.split_once("://") {
        Some(("https" | "wss", r)) => ("wss", r),
        Some(("http" | "ws", r)) => ("ws", r),
        Some(_) => return Err("auth-server-missing"),
        None => ("wss", s),
    };
    let host = rest.split('/').next().unwrap_or("");
    if host.is_empty() || host.starts_with(':') || host.contains(':') && !host.rsplit(':').next().unwrap_or("").chars().all(|c| c.is_ascii_digit()) {
        return Err("auth-server-missing");
    }
    Ok(format!("{scheme}://{host}/v1/sync"))
}

/// Requête au serveur (chemin relatif à l'adresse de la synchronisation).
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub method: &'static str,
    pub path: &'static str,
    pub body: Option<Value>,
    /// Avec le jeton d'accès (`Authorization: Bearer`).
    pub authorized: bool,
}

fn post(path: &'static str, body: Value) -> Request {
    Request { method: "POST", path, body: Some(body), authorized: false }
}

/// Lien de connexion envoyé à `email` (le lien rouvre l'app par `dowze-note://auth/magic`).
pub fn magic_link(email: &str) -> Result<Request, &'static str> {
    let e = email.trim();
    let ok = e.len() <= 254 && e.split_once('@').is_some_and(|(u, d)| !u.is_empty() && d.contains('.') && !d.starts_with('.') && !d.ends_with('.')) && !e.contains(char::is_whitespace);
    if !ok {
        return Err("auth-invalid-email");
    }
    Ok(post(MAGIC_LINK_PATH, json!({ "email": e.to_lowercase() })))
}

/// Jeton du lien reçu → session.
pub fn magic_verify(token: &str, device_id: Option<&str>) -> Request {
    post(MAGIC_VERIFY_PATH, json!({ "token": token, "device_id": device_id }))
}

/// Nonce de Sign in with Apple : la valeur brute part au serveur, son SHA-256 (hexadécimal) dans
/// la requête Apple ; le serveur vérifie que la revendication `nonce` du jeton d'identité vaut le
/// hachage de la valeur brute (rejeu impossible).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nonce {
    pub raw: String,
    pub hashed: String,
}

/// Nonce à partir d'au moins 32 octets aléatoires fournis par la coquille.
pub fn nonce(random: &[u8]) -> Option<Nonce> {
    if random.len() < 32 {
        return None;
    }
    let raw: String = random.iter().map(|b| format!("{b:02x}")).collect();
    Some(Nonce { hashed: sha256_hex(raw.as_bytes()), raw })
}

/// SHA-256 en hexadécimal minuscule.
pub fn sha256_hex(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

/// Identifiants rendus par Apple (`ASAuthorizationAppleIDCredential`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppleCredential {
    /// JWT signé par Apple (UTF-8 de `identityToken`).
    pub identity_token: String,
    /// Code d'autorisation à usage unique (révocation à la suppression du compte).
    pub authorization_code: Option<String>,
    /// Identifiant stable de l'utilisateur chez Apple.
    pub user: String,
    /// Fournis à la première autorisation seulement.
    pub email: Option<String>,
    pub given_name: Option<String>,
    pub family_name: Option<String>,
}

/// Sign in with Apple → session. Le prénom et le nom ne sont fournis par Apple qu'à la
/// **première** autorisation : ils partent tels quels (le serveur les garde). `client_id` :
/// identifiant du paquet (audience du jeton d'identité).
pub fn apple_native(c: &AppleCredential, raw_nonce: &str, client_id: Option<&str>, device_id: Option<&str>) -> Result<Request, &'static str> {
    if c.identity_token.split('.').count() != 3 {
        return Err("auth-apple-failed");
    }
    let mut body = json!({ "identity_token": c.identity_token, "nonce": raw_nonce });
    let mut put = |k: &str, v: Option<&str>| {
        if let Some(v) = v.map(str::trim).filter(|v| !v.is_empty()) {
            body[k] = json!(v);
        }
    };
    put("authorization_code", c.authorization_code.as_deref());
    put("given_name", c.given_name.as_deref());
    put("family_name", c.family_name.as_deref());
    put("client_id", client_id);
    put("device_id", device_id);
    Ok(post(APPLE_NATIVE_PATH, body))
}

/// Adresse relais privée d'Apple (« Masquer mon adresse e-mail ») dans la réponse.
pub fn apple_private_email(body: &[u8]) -> bool {
    serde_json::from_slice::<Value>(body).ok().and_then(|v| v.pointer("/apple/private_email").and_then(Value::as_bool)).unwrap_or(false)
}

/// Renouvellement du jeton d'accès.
pub fn refresh(refresh_token: &str) -> Request {
    post(REFRESH_PATH, json!({ "refresh_token": refresh_token }))
}

/// Déconnexion (révoque la session côté serveur).
pub fn logout(refresh_token: &str) -> Request {
    Request { method: "POST", path: LOGOUT_PATH, body: Some(json!({ "refresh_token": refresh_token })), authorized: true }
}

/// Suppression du compte (délai de grâce ; toutes les sessions sont fermées).
pub fn delete_account() -> Request {
    Request { method: "DELETE", path: ME_PATH, body: None, authorized: true }
}

/// Profil de confidentialité.
pub fn privacy() -> Request {
    Request { method: "GET", path: PRIVACY_PATH, body: None, authorized: true }
}

/// IA activée / désactivée pour le compte (`PATCH /v1/me`, refusé sous l'âge permis).
pub fn set_ai_enabled(on: bool) -> Request {
    Request { method: "PATCH", path: ME_PATH, body: Some(json!({ "ai_enabled": on })), authorized: true }
}

/// Jetons d'une session.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tokens {
    pub access_token: String,
    pub access_expires_at_ms: i64,
    pub refresh_token: String,
    pub refresh_expires_at_ms: i64,
}

impl Tokens {
    /// Le jeton d'accès doit être renouvelé (expiré ou sur le point de l'être).
    pub fn needs_refresh(&self, now_ms: i64) -> bool {
        !self.refresh_token.is_empty() && self.access_expires_at_ms - now_ms < REFRESH_MARGIN_MS
    }

    /// Plus de session possible : il faut se reconnecter.
    pub fn expired(&self, now_ms: i64) -> bool {
        self.refresh_token.is_empty() || self.refresh_expires_at_ms <= now_ms
    }

    /// Sérialisation pour le trousseau.
    pub fn to_json(&self) -> String {
        json!({ "access_token": self.access_token, "access_expires_at_ms": self.access_expires_at_ms, "refresh_token": self.refresh_token, "refresh_expires_at_ms": self.refresh_expires_at_ms }).to_string()
    }

    pub fn from_json(s: &str) -> Option<Tokens> {
        tokens_of(&serde_json::from_str::<Value>(s).ok()?)
    }
}

fn tokens_of(v: &Value) -> Option<Tokens> {
    Some(Tokens {
        access_token: v.get("access_token")?.as_str()?.to_owned(),
        access_expires_at_ms: v.get("access_expires_at_ms").and_then(Value::as_i64).unwrap_or(0),
        refresh_token: v.get("refresh_token")?.as_str()?.to_owned(),
        refresh_expires_at_ms: v.get("refresh_expires_at_ms").and_then(Value::as_i64).unwrap_or(0),
    })
}

/// Compte connecté.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Account {
    pub user_id: String,
    pub email: String,
    pub display_name: String,
}

/// Réponse `{user, tokens}` d'une connexion.
pub fn parse_login(body: &[u8]) -> Option<(Account, Tokens)> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let u = v.get("user")?;
    let s = |k: &str| u.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    Some((Account { user_id: s("user_id"), email: s("email"), display_name: s("display_name") }, tokens_of(v.get("tokens")?)?))
}

/// Réponse `{tokens}` d'un renouvellement.
pub fn parse_refresh(body: &[u8]) -> Option<Tokens> {
    tokens_of(serde_json::from_slice::<Value>(body).ok()?.get("tokens")?)
}

/// Date d'effacement définitif après `DELETE /v1/me`.
pub fn parse_deletion(body: &[u8]) -> Option<i64> {
    serde_json::from_slice::<Value>(body).ok()?.get("deletion_at_ms")?.as_i64()
}

/// Profil de confidentialité (`GET /v1/me/privacy`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Privacy {
    /// `child`, `minor`, `adult` ; `None` : non déclarée.
    pub age_band: Option<String>,
    /// IA activée pour le compte (réglage du serveur).
    pub ai_enabled: bool,
    /// Raison d'une interdiction (`ai_disabled_minor`, `ai_disabled_minor_org`…).
    pub ai_restriction: Option<String>,
    pub managed: bool,
    pub deletion_at_ms: Option<i64>,
}

impl Privacy {
    /// Mineur : l'IA est désactivée par défaut (politique du serveur).
    pub fn minor(&self) -> bool {
        matches!(self.age_band.as_deref(), Some("child" | "minor"))
    }
}

pub fn parse_privacy(body: &[u8]) -> Option<Privacy> {
    let v: Value = serde_json::from_slice(body).ok()?;
    let s = |k: &str| v.get(k).and_then(Value::as_str).map(str::to_owned);
    Some(Privacy {
        age_band: s("age_band"),
        ai_enabled: v.get("ai_enabled").and_then(Value::as_bool).unwrap_or(false),
        ai_restriction: s("ai_restriction"),
        managed: s("account_kind").as_deref() == Some("managed"),
        deletion_at_ms: v.get("deletion_at_ms").and_then(Value::as_i64),
    })
}

/// Code d'erreur du serveur (`{"error": {"code": …}}` ou `{"code": …}`), pour les messages.
pub fn error_code(body: &[u8]) -> Option<String> {
    let v: Value = serde_json::from_slice(body).ok()?;
    v.pointer("/error/code").or_else(|| v.get("code")).or_else(|| v.get("error")).and_then(Value::as_str).map(str::to_owned)
}

/// Clé de message (catalogue de la coquille) d'un échec de connexion.
pub fn failure_key(status: u16, body: &[u8]) -> &'static str {
    match (status, error_code(body).as_deref()) {
        (0, _) => "auth-offline",
        (_, Some("invalid_email")) => "auth-invalid-email",
        (_, Some(c)) if c.contains("sso") => "auth-sso-required",
        (401 | 403, _) => "auth-link-expired",
        (404, _) => "auth-not-supported",
        (429, _) => "auth-too-many",
        _ => "auth-failed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn servers() {
        assert_eq!(server_sync_url("dowze-note.exemple.ch").as_deref(), Ok("wss://dowze-note.exemple.ch/v1/sync"));
        assert_eq!(server_sync_url("https://dowze-note.ch/").as_deref(), Ok("wss://dowze-note.ch/v1/sync"));
        assert_eq!(server_sync_url("http://192.168.1.4:8080").as_deref(), Ok("ws://192.168.1.4:8080/v1/sync"));
        assert_eq!(server_sync_url("wss://h/v1/sync").as_deref(), Ok("wss://h/v1/sync"));
        assert!(server_sync_url("").is_err() && server_sync_url("ftp://x").is_err() && server_sync_url("https://").is_err());
    }

    #[test]
    fn requests() {
        assert!(magic_link("pas un e-mail").is_err());
        assert!(magic_link("a@b").is_err());
        let r = magic_link("  Lea@Exemple.CH ").unwrap();
        assert_eq!((r.method, r.path), ("POST", MAGIC_LINK_PATH));
        assert_eq!(r.body.unwrap()["email"], "lea@exemple.ch");
        assert_eq!(magic_verify("t", None).body.unwrap()["token"], "t");
        assert!(delete_account().authorized && delete_account().method == "DELETE");
        assert_eq!(set_ai_enabled(false).body.unwrap()["ai_enabled"], false);
    }

    #[test]
    fn nonce_and_apple() {
        assert!(nonce(&[0u8; 8]).is_none());
        let n = nonce(&[7u8; 32]).unwrap();
        assert_eq!(n.raw.len(), 64);
        assert_eq!(n.hashed, sha256_hex(n.raw.as_bytes()));
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let mut c = AppleCredential { identity_token: "pas-un-jwt".into(), user: "001".into(), ..Default::default() };
        assert!(apple_native(&c, &n.raw, None, None).is_err());
        c.identity_token = "a.b.c".into();
        c.authorization_code = Some("code".into());
        c.given_name = Some("Léa".into());
        c.family_name = Some("Martin".into());
        let r = apple_native(&c, &n.raw, Some("ch.dowzenote.DowzeNote"), Some("d")).unwrap();
        let b = r.body.unwrap();
        assert_eq!(r.path, APPLE_NATIVE_PATH);
        assert_eq!((b["nonce"].as_str(), b["given_name"].as_str(), b["family_name"].as_str()), (Some(n.raw.as_str()), Some("Léa"), Some("Martin")));
        assert_eq!((b["client_id"].as_str(), b["device_id"].as_str(), b["authorization_code"].as_str()), (Some("ch.dowzenote.DowzeNote"), Some("d"), Some("code")));
        // Connexions suivantes : Apple ne redonne pas le nom, les champs sont omis.
        c.given_name = None;
        c.family_name = Some(" ".into());
        let b = apple_native(&c, &n.raw, None, None).unwrap().body.unwrap();
        assert!(b.get("given_name").is_none() && b.get("family_name").is_none() && b.get("client_id").is_none());
        assert!(apple_private_email(br#"{"user":{},"tokens":{},"apple":{"private_email":true}}"#));
        assert!(!apple_private_email(b"{}"));
    }

    #[test]
    fn tokens_and_responses() {
        let body = br#"{"user":{"user_id":"u1","email":"lea@exemple.ch","display_name":"Lea"},"tokens":{"access_token":"A","access_expires_at_ms":1000000,"refresh_token":"R","refresh_expires_at_ms":9000000}}"#;
        let (a, t) = parse_login(body).unwrap();
        assert_eq!(a.email, "lea@exemple.ch");
        assert!(!t.needs_refresh(0));
        assert!(t.needs_refresh(1_000_000 - 60_000));
        assert!(!t.expired(1_000_000));
        assert!(t.expired(9_000_000));
        assert_eq!(Tokens::from_json(&t.to_json()), Some(t.clone()));
        assert_eq!(parse_refresh(br#"{"tokens":{"access_token":"B","refresh_token":"R2"}}"#).unwrap().access_token, "B");
        assert_eq!(parse_deletion(br#"{"deletion_at_ms":42,"cancel":"..."}"#), Some(42));
        let p = parse_privacy(br#"{"age_band":"minor","ai_enabled":false,"ai_restriction":null,"account_kind":"personal","deletion_at_ms":null}"#).unwrap();
        assert!(p.minor() && !p.ai_enabled && !p.managed);
        assert_eq!(failure_key(0, b""), "auth-offline");
        assert_eq!(failure_key(400, br#"{"error":{"code":"invalid_email"}}"#), "auth-invalid-email");
        assert_eq!(failure_key(401, b""), "auth-link-expired");
        assert_eq!(failure_key(404, b""), "auth-not-supported");
    }
}
