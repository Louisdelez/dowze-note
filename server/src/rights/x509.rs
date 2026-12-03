//! Vérification des JWS signés par Apple (App Store Server API, StoreKit 2, notifications v2).
//!
//! L'en-tête porte `alg: ES256` et la chaîne `x5c` (feuille, intermédiaire, racine, en base64
//! standard). On vérifie :
//! 1. chaque certificat signé par le suivant (ECDSA P-256 / P-384, SHA-256 / SHA-384) ;
//! 2. le dernier certificat **égal** (ou signé par) une racine de confiance fournie par la
//!    configuration (`DOWZE_NOTE_APPLE_ROOT_CERTS`) — aucune racine n'est intégrée au code ;
//! 3. la validité de chaque certificat à la date de signature (`signedDate`) ;
//! 4. les marqueurs Apple : extension `1.2.840.113635.100.6.11.1` sur la feuille et
//!    `1.2.840.113635.100.6.2.1` sur l'intermédiaire, et `CA:TRUE` sur l'intermédiaire ;
//! 5. la signature ES256 (`r‖s`, 64 octets) du JWS avec la clé de la feuille.

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use serde_json::Value;
use x509_parser::prelude::*;

/// Marqueur Apple de la feuille (signature des reçus).
pub const APPLE_LEAF_OID: &str = "1.2.840.113635.100.6.11.1";
/// Marqueur Apple de l'intermédiaire (WWDR).
pub const APPLE_INTERMEDIATE_OID: &str = "1.2.840.113635.100.6.2.1";

/// Certificats d'un texte PEM (un ou plusieurs blocs).
pub fn pem_to_der(pem: &str) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut inside = false;
    for line in pem.lines() {
        let l = line.trim();
        if l.starts_with("-----BEGIN CERTIFICATE") {
            inside = true;
            cur.clear();
        } else if l.starts_with("-----END CERTIFICATE") {
            inside = false;
            if let Ok(d) = STANDARD.decode(cur.as_bytes()) {
                out.push(d);
            }
        } else if inside {
            cur.push_str(l);
        }
    }
    out
}

/// Racines de confiance et exigences.
#[derive(Clone, Debug, Default)]
pub struct Trust {
    /// Racines (DER).
    pub roots: Vec<Vec<u8>>,
    /// Exiger les marqueurs Apple.
    pub require_apple_oids: bool,
}

fn has_ext(c: &X509Certificate<'_>, oid: &str) -> bool {
    c.extensions().iter().any(|e| e.oid.to_id_string() == oid)
}

fn is_ca(c: &X509Certificate<'_>) -> bool {
    c.basic_constraints().ok().flatten().is_some_and(|b| b.value.ca)
}

/// Vérifie une chaîne `x5c` (DER, feuille d'abord) à l'instant `at_s` ; renvoie la clé publique
/// de la feuille (point non compressé).
pub fn verify_chain(chain: &[Vec<u8>], trust: &Trust, at_s: i64) -> Result<Vec<u8>, String> {
    if chain.len() < 2 {
        return Err("chaîne x5c trop courte".into());
    }
    if trust.roots.is_empty() {
        return Err("aucune racine de confiance configurée".into());
    }
    let certs: Vec<X509Certificate<'_>> = chain.iter().map(|d| X509Certificate::from_der(d).map(|(_, c)| c).map_err(|e| format!("certificat illisible : {e}"))).collect::<Result<_, _>>()?;
    let at = ASN1Time::from_timestamp(at_s).map_err(|e| e.to_string())?;
    for (i, c) in certs.iter().enumerate() {
        if !c.validity().is_valid_at(at) {
            return Err(format!("certificat {i} hors de sa période de validité"));
        }
    }
    for i in 0..certs.len() - 1 {
        if !is_ca(&certs[i + 1]) {
            return Err(format!("certificat {} n'est pas une autorité", i + 1));
        }
        certs[i].verify_signature(Some(certs[i + 1].public_key())).map_err(|e| format!("signature du certificat {i} invalide : {e:?}"))?;
    }
    // Ancrage : le dernier certificat est une racine de confiance, ou il est signé par l'une d'elles.
    let last = chain.last().expect("chaîne non vide");
    let anchored = trust.roots.iter().any(|r| r == last)
        || trust.roots.iter().any(|r| {
            X509Certificate::from_der(r).ok().is_some_and(|(_, root)| certs.last().expect("non vide").verify_signature(Some(root.public_key())).is_ok() && root.validity().is_valid_at(at))
        });
    if !anchored {
        return Err("chaîne non rattachée à une racine de confiance".into());
    }
    if trust.require_apple_oids {
        if !has_ext(&certs[0], APPLE_LEAF_OID) {
            return Err("marqueur Apple absent de la feuille".into());
        }
        if !has_ext(&certs[1], APPLE_INTERMEDIATE_OID) {
            return Err("marqueur Apple absent de l'intermédiaire".into());
        }
    }
    Ok(certs[0].public_key().subject_public_key.data.to_vec())
}

fn b64url(s: &str) -> Result<Vec<u8>, String> {
    URL_SAFE_NO_PAD.decode(s.trim_end_matches('=')).map_err(|_| "base64url invalide".to_string())
}

/// Vérifie un JWS ES256 à chaîne `x5c` ; renvoie la charge utile. La date de vérification des
/// certificats est `signedDate` (ms) de la charge utile si présente, sinon `now_ms`.
pub fn verify_jws(jws: &str, trust: &Trust, now_ms: i64) -> Result<Value, String> {
    let mut parts = jws.trim().split('.');
    let (Some(h), Some(p), Some(s), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else { return Err("JWS mal formé".into()) };
    let header: Value = serde_json::from_slice(&b64url(h)?).map_err(|_| "en-tête JWS illisible".to_string())?;
    if header["alg"] != "ES256" {
        return Err("algorithme JWS refusé (ES256 attendu)".into());
    }
    let chain: Vec<Vec<u8>> = header["x5c"]
        .as_array()
        .ok_or("x5c absent")?
        .iter()
        .map(|c| c.as_str().and_then(|c| STANDARD.decode(c).ok()).ok_or_else(|| "x5c illisible".to_string()))
        .collect::<Result<_, _>>()?;
    let payload: Value = serde_json::from_slice(&b64url(p)?).map_err(|_| "charge utile illisible".to_string())?;
    let signed_ms = payload["signedDate"].as_i64().unwrap_or(now_ms);
    let key = verify_chain(&chain, trust, signed_ms.div_euclid(1000))?;
    let sig = b64url(s)?;
    let input = format!("{h}.{p}");
    ring::signature::UnparsedPublicKey::new(&ring::signature::ECDSA_P256_SHA256_FIXED, key).verify(input.as_bytes(), &sig).map_err(|_| "signature JWS invalide".to_string())?;
    Ok(payload)
}

/// Charge utile d'un JWS **sans** vérification (journaux uniquement).
pub fn peek(jws: &str) -> Option<Value> {
    let p = jws.split('.').nth(1)?;
    serde_json::from_slice(&b64url(p).ok()?).ok()
}
