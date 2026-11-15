//! Client OpenID Connect générique (Apple, Google, Microsoft, ou tout émetteur conforme).
//!
//! Parcours « code d'autorisation » avec PKCE et `nonce`, découverte
//! (`/.well-known/openid-configuration`), validation de l'`id_token` par les clés JWKS
//! (RS256/ES256), secret client Apple fabriqué en JWT ES256. Testé contre un fournisseur
//! simulé (`tests/auth.rs`).

use std::collections::HashMap;
use std::sync::Arc;

use jsonwebtoken::{decode, decode_header, jwk::JwkSet, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use parking_lot::RwLock;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::config::OidcProviderConfig;
use crate::util::b64;

/// Document de découverte (champs utiles).
#[derive(Clone, Debug, Deserialize)]
pub struct Discovery {
    /// Émetteur.
    pub issuer: String,
    /// Autorisation.
    pub authorization_endpoint: String,
    /// Jetons.
    pub token_endpoint: String,
    /// Clés.
    pub jwks_uri: String,
    /// Révocation (Apple : `/auth/revoke`).
    #[serde(default)]
    pub revocation_endpoint: Option<String>,
}

/// Identité vérifiée.
#[derive(Clone, Debug)]
pub struct VerifiedIdentity {
    /// Sujet stable chez le fournisseur.
    pub subject: String,
    /// E-mail.
    pub email: Option<String>,
    /// E-mail vérifié par le fournisseur.
    pub email_verified: bool,
    /// Nom.
    pub name: Option<String>,
    /// Jeton de rafraîchissement (calendrier).
    pub refresh_token: Option<String>,
    /// Jeton d'accès (calendrier).
    pub access_token: Option<String>,
    /// Apple : adresse de relais privé (`is_private_email`).
    pub private_email: bool,
}

/// Fournisseur prêt à l'emploi.
pub struct OidcProvider {
    /// Configuration.
    pub cfg: OidcProviderConfig,
    http: reqwest::Client,
    discovery: RwLock<Option<Discovery>>,
    jwks: RwLock<Option<JwkSet>>,
}

#[derive(Deserialize)]
struct TokenResponse {
    id_token: Option<String>,
    access_token: Option<String>,
    refresh_token: Option<String>,
}

#[derive(Deserialize)]
struct IdClaims {
    sub: String,
    email: Option<String>,
    #[serde(default, deserialize_with = "bool_or_string")]
    email_verified: Option<bool>,
    name: Option<String>,
    nonce: Option<String>,
    #[serde(default, deserialize_with = "bool_or_string")]
    is_private_email: Option<bool>,
}

fn bool_or_string<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<bool>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum B {
        B(bool),
        S(String),
    }
    Ok(match Option::<B>::deserialize(d)? {
        Some(B::B(b)) => Some(b),
        Some(B::S(s)) => Some(s == "true"),
        None => None,
    })
}

/// Défi PKCE S256.
pub fn pkce_challenge(verifier: &str) -> String {
    b64(&Sha256::digest(verifier.as_bytes()))
}

impl OidcProvider {
    /// Nouveau fournisseur.
    pub fn new(cfg: OidcProviderConfig, http: reqwest::Client) -> Self {
        OidcProvider { cfg, http, discovery: RwLock::new(None), jwks: RwLock::new(None) }
    }

    /// Découverte (mise en cache).
    pub async fn discovery(&self) -> anyhow::Result<Discovery> {
        if let Some(d) = self.discovery.read().clone() {
            return Ok(d);
        }
        let url = format!("{}/.well-known/openid-configuration", self.cfg.issuer.trim_end_matches('/'));
        let d: Discovery = self.http.get(url).send().await?.error_for_status()?.json().await?;
        *self.discovery.write() = Some(d.clone());
        Ok(d)
    }

    /// URL d'autorisation.
    pub async fn authorize_url(&self, redirect_uri: &str, state: &str, nonce: &str, verifier: &str, scopes: Option<&str>) -> anyhow::Result<String> {
        let d = self.discovery().await?;
        let mut u = url::Url::parse(&d.authorization_endpoint)?;
        {
            let mut q = u.query_pairs_mut();
            q.append_pair("response_type", "code")
                .append_pair("client_id", &self.cfg.client_id)
                .append_pair("redirect_uri", redirect_uri)
                .append_pair("scope", scopes.unwrap_or(&self.cfg.scopes))
                .append_pair("state", state)
                .append_pair("nonce", nonce)
                .append_pair("code_challenge", &pkce_challenge(verifier))
                .append_pair("code_challenge_method", "S256");
            if self.cfg.name == "apple" {
                q.append_pair("response_mode", "form_post");
            }
            if scopes.is_some() {
                // Calendrier : jeton de rafraîchissement demandé.
                q.append_pair("access_type", "offline").append_pair("prompt", "consent");
            }
        }
        Ok(u.to_string())
    }

    fn client_secret(&self, now_s: i64) -> anyhow::Result<Option<String>> {
        self.client_secret_for(&self.cfg.client_id, now_s)
    }

    /// Secret client ; pour Apple, JWT dont le `sub` est l'identifiant client utilisé
    /// (Services ID du Web, ou identifiant de l'app pour un code natif).
    fn client_secret_for(&self, client_id: &str, now_s: i64) -> anyhow::Result<Option<String>> {
        if let Some(s) = &self.cfg.client_secret {
            return Ok(Some(s.clone()));
        }
        if let (Some(team), Some(kid), Some(pem)) = (&self.cfg.apple_team_id, &self.cfg.apple_key_id, &self.cfg.apple_private_key) {
            let mut h = Header::new(Algorithm::ES256);
            h.kid = Some(kid.clone());
            let claims = serde_json::json!({
                "iss": team, "iat": now_s, "exp": now_s + 3600,
                "aud": "https://appleid.apple.com", "sub": client_id,
            });
            let key = EncodingKey::from_ec_pem(pem.as_bytes())?;
            return Ok(Some(jsonwebtoken::encode(&h, &claims, &key)?));
        }
        Ok(None)
    }

    async fn keys(&self, refresh: bool) -> anyhow::Result<JwkSet> {
        if !refresh {
            if let Some(k) = self.jwks.read().clone() {
                return Ok(k);
            }
        }
        let d = self.discovery().await?;
        let k: JwkSet = self.http.get(&d.jwks_uri).send().await?.error_for_status()?.json().await?;
        *self.jwks.write() = Some(k.clone());
        Ok(k)
    }

    /// Échange le code et valide l'`id_token`.
    pub async fn exchange(&self, code: &str, redirect_uri: &str, verifier: &str, nonce: &str, now_s: i64) -> anyhow::Result<VerifiedIdentity> {
        let d = self.discovery().await?;
        let mut form: HashMap<&str, String> = HashMap::new();
        form.insert("grant_type", "authorization_code".into());
        form.insert("code", code.into());
        form.insert("redirect_uri", redirect_uri.into());
        form.insert("client_id", self.cfg.client_id.clone());
        form.insert("code_verifier", verifier.into());
        if let Some(s) = self.client_secret(now_s)? {
            form.insert("client_secret", s);
        }
        let body = serde_urlencoded(&form);
        let resp = self
            .http
            .post(&d.token_endpoint)
            .header("content-type", "application/x-www-form-urlencoded")
            .header("accept", "application/json")
            .body(body)
            .send()
            .await?;
        if !resp.status().is_success() {
            anyhow::bail!("échange de code refusé : {}", resp.status());
        }
        let t: TokenResponse = resp.json().await?;
        let id_token = t.id_token.ok_or_else(|| anyhow::anyhow!("id_token absent"))?;
        let claims = self.verify_id_token(&id_token, &d.issuer).await?;
        if claims.nonce.as_deref() != Some(nonce) {
            anyhow::bail!("nonce invalide");
        }
        Ok(VerifiedIdentity {
            subject: claims.sub,
            email: claims.email.map(|e| e.to_lowercase()),
            email_verified: claims.email_verified.unwrap_or(false),
            name: claims.name,
            refresh_token: t.refresh_token,
            access_token: t.access_token,
            private_email: claims.is_private_email.unwrap_or(false),
        })
    }

    /// Jeton d'identité obtenu par l'app (Sign in with Apple natif) : signature, émetteur,
    /// audience `audience` (identifiant de l'app), et `nonce` égal au SHA-256 hexadécimal du
    /// nonce brut de l'app (ou au nonce brut). Renvoie l'identité, sans jetons.
    pub async fn verify_native_id_token(&self, token: &str, audience: &str, raw_nonce: &str) -> anyhow::Result<VerifiedIdentity> {
        let d = self.discovery().await?;
        let claims = self.verify_id_token_aud(token, &d.issuer, audience).await?;
        let hashed = hex::encode(Sha256::digest(raw_nonce.as_bytes()));
        match claims.nonce.as_deref() {
            Some(n) if !raw_nonce.is_empty() && (n == hashed || n == raw_nonce) => {}
            _ => anyhow::bail!("nonce invalide"),
        }
        Ok(VerifiedIdentity {
            subject: claims.sub,
            email: claims.email.map(|e| e.to_lowercase()),
            email_verified: claims.email_verified.unwrap_or(false),
            name: claims.name,
            refresh_token: None,
            access_token: None,
            private_email: claims.is_private_email.unwrap_or(false),
        })
    }

    /// Échange d'un code d'autorisation natif (sans `redirect_uri` ni PKCE) avec l'identifiant
    /// client `client_id` : `(sujet de l'id_token, jeton de rafraîchissement)`.
    pub async fn exchange_native_code(&self, code: &str, client_id: &str, now_s: i64) -> anyhow::Result<(String, Option<String>)> {
        let d = self.discovery().await?;
        let mut form: HashMap<&str, String> = HashMap::new();
        form.insert("grant_type", "authorization_code".into());
        form.insert("code", code.into());
        form.insert("client_id", client_id.into());
        if let Some(s) = self.client_secret_for(client_id, now_s)? {
            form.insert("client_secret", s);
        }
        let resp = self.http.post(&d.token_endpoint).header("content-type", "application/x-www-form-urlencoded").header("accept", "application/json").body(serde_urlencoded(&form)).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("échange de code refusé : {}", resp.status());
        }
        let t: TokenResponse = resp.json().await?;
        let id_token = t.id_token.ok_or_else(|| anyhow::anyhow!("id_token absent"))?;
        let claims = self.verify_id_token_aud(&id_token, &d.issuer, client_id).await?;
        Ok((claims.sub, t.refresh_token))
    }

    /// Révoque un jeton (Apple `/auth/revoke`, RFC 7009) obtenu avec `client_id`.
    pub async fn revoke(&self, token: &str, client_id: &str, now_s: i64) -> anyhow::Result<()> {
        let d = self.discovery().await?;
        let url = d.revocation_endpoint.clone().unwrap_or_else(|| format!("{}/auth/revoke", self.cfg.issuer.trim_end_matches('/')));
        let mut form: HashMap<&str, String> = HashMap::new();
        form.insert("client_id", client_id.into());
        form.insert("token", token.into());
        form.insert("token_type_hint", "refresh_token".into());
        if let Some(s) = self.client_secret_for(client_id, now_s)? {
            form.insert("client_secret", s);
        }
        let resp = self.http.post(url).header("content-type", "application/x-www-form-urlencoded").body(serde_urlencoded(&form)).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("révocation refusée : {}", resp.status());
        }
        Ok(())
    }

    /// Vérifie un JWT signé par le fournisseur (notifications serveur à serveur d'Apple) pour
    /// l'une des audiences données ; renvoie ses revendications.
    pub async fn verify_jwt(&self, token: &str, audiences: &[String]) -> anyhow::Result<serde_json::Value> {
        let d = self.discovery().await?;
        let mut last = None;
        for aud in audiences {
            match self.decode_with::<serde_json::Value>(token, &d.issuer, aud).await {
                Ok(v) => return Ok(v),
                Err(e) => last = Some(e),
            }
        }
        Err(last.unwrap_or_else(|| anyhow::anyhow!("aucune audience")))
    }

    async fn verify_id_token(&self, token: &str, issuer: &str) -> anyhow::Result<IdClaims> {
        self.verify_id_token_aud(token, issuer, &self.cfg.client_id).await
    }

    async fn verify_id_token_aud(&self, token: &str, issuer: &str, audience: &str) -> anyhow::Result<IdClaims> {
        self.decode_with::<IdClaims>(token, issuer, audience).await
    }

    async fn decode_with<T: serde::de::DeserializeOwned>(&self, token: &str, issuer: &str, audience: &str) -> anyhow::Result<T> {
        let header = decode_header(token)?;
        let kid = header.kid.clone();
        let mut keys = self.keys(false).await?;
        let find = |k: &JwkSet| kid.as_deref().and_then(|kid| k.find(kid).cloned()).or_else(|| k.keys.first().cloned());
        let jwk = match find(&keys) {
            Some(j) => j,
            None => {
                keys = self.keys(true).await?;
                find(&keys).ok_or_else(|| anyhow::anyhow!("clé {kid:?} inconnue"))?
            }
        };
        if !matches!(header.alg, Algorithm::RS256 | Algorithm::ES256 | Algorithm::RS384 | Algorithm::RS512 | Algorithm::ES384) {
            anyhow::bail!("algorithme {:?} refusé", header.alg);
        }
        let key = DecodingKey::from_jwk(&jwk)?;
        let mut v = Validation::new(header.alg);
        v.set_audience(&[audience]);
        if !self.cfg.multi_tenant {
            v.set_issuer(&[issuer]);
        }
        v.leeway = 60;
        Ok(decode::<T>(token, &key, &v)?.claims)
    }

    /// Rafraîchit un jeton d'accès (calendrier).
    pub async fn refresh_access(&self, refresh_token: &str, now_s: i64) -> anyhow::Result<String> {
        let d = self.discovery().await?;
        let mut form: HashMap<&str, String> = HashMap::new();
        form.insert("grant_type", "refresh_token".into());
        form.insert("refresh_token", refresh_token.into());
        form.insert("client_id", self.cfg.client_id.clone());
        if let Some(s) = self.client_secret(now_s)? {
            form.insert("client_secret", s);
        }
        let resp = self
            .http
            .post(&d.token_endpoint)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(serde_urlencoded(&form))
            .send()
            .await?
            .error_for_status()?;
        let t: TokenResponse = resp.json().await?;
        t.access_token.ok_or_else(|| anyhow::anyhow!("access_token absent"))
    }
}

fn serde_urlencoded(form: &HashMap<&str, String>) -> String {
    let mut s = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in form {
        s.append_pair(k, v);
    }
    s.finish()
}

/// Registre des fournisseurs configurés.
#[derive(Default, Clone)]
pub struct OidcRegistry {
    providers: HashMap<String, Arc<OidcProvider>>,
}

impl OidcRegistry {
    /// Construit depuis la configuration.
    pub fn new(cfgs: &[OidcProviderConfig], http: &reqwest::Client) -> Self {
        OidcRegistry {
            providers: cfgs.iter().map(|c| (c.name.clone(), Arc::new(OidcProvider::new(c.clone(), http.clone())))).collect(),
        }
    }
    /// Ajoute un fournisseur (tests).
    pub fn insert(&mut self, cfg: OidcProviderConfig, http: &reqwest::Client) {
        self.providers.insert(cfg.name.clone(), Arc::new(OidcProvider::new(cfg, http.clone())));
    }
    /// Fournisseur par nom.
    pub fn get(&self, name: &str) -> Option<Arc<OidcProvider>> {
        self.providers.get(name).cloned()
    }
    /// Noms configurés.
    pub fn names(&self) -> Vec<String> {
        let mut v: Vec<String> = self.providers.keys().cloned().collect();
        v.sort();
        v
    }
}
