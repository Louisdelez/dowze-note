//! Petits utilitaires : horloge, identifiants, jetons, hachage, signature, chiffrement.

use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use axum::extract::{FromRequest, Request};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

use crate::error::ApiError;

/// Horloge du serveur (remplaçable dans les tests pour l'historique de versions).
pub trait Clock: Send + Sync + 'static {
    /// Millisecondes epoch.
    fn now_ms(&self) -> i64;
}

/// Horloge système.
pub struct SystemClock;

impl Clock for SystemClock {
    fn now_ms(&self) -> i64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
    }
}

/// Horloge pilotée : temps système + décalage réglable.
#[derive(Default)]
pub struct ManualClock {
    offset_ms: AtomicI64,
}

impl ManualClock {
    /// Nouvelle horloge sans décalage.
    pub fn new() -> Arc<Self> {
        Arc::new(ManualClock::default())
    }
    /// Avance l'horloge.
    pub fn advance(&self, ms: i64) {
        self.offset_ms.fetch_add(ms, Ordering::SeqCst);
    }
}

impl Clock for ManualClock {
    fn now_ms(&self) -> i64 {
        SystemClock.now_ms() + self.offset_ms.load(Ordering::SeqCst)
    }
}

/// Nouvel identifiant UUID v7.
pub fn new_id() -> uuid::Uuid {
    uuid::Uuid::now_v7()
}

/// Conversion vers l'UUID du modèle.
pub fn to_nb(u: uuid::Uuid) -> nb_model::ids::Uuid {
    nb_model::ids::Uuid(u.as_u128())
}

/// Conversion depuis l'UUID du modèle.
pub fn from_nb(u: nb_model::ids::Uuid) -> uuid::Uuid {
    uuid::Uuid::from_u128(u.0)
}

/// Jeton aléatoire (32 octets, base64url).
pub fn random_token() -> String {
    let mut b = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut b);
    URL_SAFE_NO_PAD.encode(b)
}

/// Code court lisible (codes de parrainage, licences).
pub fn random_code(len: usize) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::thread_rng();
    (0..len).map(|_| ALPHABET[(rng.next_u32() as usize) % ALPHABET.len()] as char).collect()
}

/// SHA-256 d'un jeton (stockage des secrets).
pub fn hash_token(t: &str) -> Vec<u8> {
    Sha256::digest(t.as_bytes()).to_vec()
}

/// Base64url sans bourrage.
pub fn b64(b: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(b)
}

/// Décode du base64url sans bourrage.
pub fn unb64(s: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(s).ok()
}

/// HMAC-SHA256 en base64url.
pub fn sign(secret: &[u8], msg: &str) -> String {
    let mut m = <Hmac<Sha256> as Mac>::new_from_slice(secret).expect("clé HMAC");
    m.update(msg.as_bytes());
    b64(&m.finalize().into_bytes())
}

/// Vérifie une signature HMAC en temps constant.
pub fn verify_sig(secret: &[u8], msg: &str, sig: &str) -> bool {
    let Some(raw) = unb64(sig) else { return false };
    let mut m = <Hmac<Sha256> as Mac>::new_from_slice(secret).expect("clé HMAC");
    m.update(msg.as_bytes());
    m.verify_slice(&raw).is_ok()
}

/// Chiffre (AES-256-GCM, nonce aléatoire préfixé).
pub fn encrypt(key: &[u8; 32], plain: &[u8]) -> Vec<u8> {
    let cipher = Aes256Gcm::new_from_slice(key).expect("clé AES");
    let mut nonce = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce);
    let mut out = nonce.to_vec();
    out.extend(cipher.encrypt(Nonce::from_slice(&nonce), plain).expect("chiffrement"));
    out
}

/// Déchiffre.
pub fn decrypt(key: &[u8; 32], data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 12 {
        return None;
    }
    let cipher = Aes256Gcm::new_from_slice(key).ok()?;
    cipher.decrypt(Nonce::from_slice(&data[..12]), &data[12..]).ok()
}

/// Normalise une adresse e-mail.
pub fn normalize_email(e: &str) -> Option<String> {
    let e = e.trim().to_lowercase();
    let (local, domain) = e.split_once('@')?;
    if local.is_empty() || !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') || e.contains(' ') {
        return None;
    }
    Some(e)
}

/// Corps JSON dont les erreurs de décodage suivent le format §1.4.
pub struct JsonBody<T>(pub T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for JsonBody<T> {
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        match axum::Json::<T>::from_request(req, state).await {
            Ok(axum::Json(v)) => Ok(JsonBody(v)),
            Err(e) => Err(ApiError::invalid(e.body_text())),
        }
    }
}

/// Rôle sur une note ou un espace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// Lecture.
    Viewer = 1,
    /// Édition.
    Editor = 2,
    /// Propriétaire.
    Owner = 3,
}

impl Role {
    /// Depuis le texte stocké.
    pub fn parse(s: &str) -> Option<Role> {
        match s {
            "viewer" => Some(Role::Viewer),
            "editor" => Some(Role::Editor),
            "owner" => Some(Role::Owner),
            _ => None,
        }
    }
    /// Texte stocké.
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Viewer => "viewer",
            Role::Editor => "editor",
            Role::Owner => "owner",
        }
    }
    /// Rôle du protocole.
    pub fn to_proto(self) -> nb_proto::Role {
        match self {
            Role::Viewer => nb_proto::Role::Viewer,
            Role::Editor => nb_proto::Role::Editor,
            Role::Owner => nb_proto::Role::Owner,
        }
    }
    /// Peut écrire.
    pub fn can_write(self) -> bool {
        self >= Role::Editor
    }
}

/// Valide un SHA-512 hexadécimal minuscule.
pub fn valid_sha512(s: &str) -> bool {
    s.len() == 128 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
