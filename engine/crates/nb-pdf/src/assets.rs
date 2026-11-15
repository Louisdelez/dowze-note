//! Assets adressés par contenu (SHA-512, `format-ntb.md` §1.2) et source d'octets.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use nb_model::ids::AssetHash;
use nb_model::values::AssetMeta;
use sha2::{Digest, Sha512};

/// SHA-512 du contenu, au format du modèle.
pub fn hash_bytes(bytes: &[u8]) -> AssetHash {
    let digest = Sha512::digest(bytes);
    let mut out = [0u8; 64];
    out.copy_from_slice(&digest);
    AssetHash::from_bytes(&out)
}

/// Empreinte hexadécimale minuscule (nom de fichier dans `assets/`).
pub fn hash_hex(h: &AssetHash) -> String {
    h.to_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

/// Métadonnées d'un asset.
pub fn asset_meta(bytes: &[u8], file_name: &str, mime_type: &str) -> AssetMeta {
    AssetMeta {
        hash: hash_bytes(bytes),
        file_name: file_name.to_owned(),
        mime_type: mime_type.to_owned(),
        file_size: bytes.len() as u64,
    }
}

/// Fournit les octets d'un asset (branché sur `nb-store` dans l'application).
pub trait AssetSource: Send + Sync {
    /// Octets de l'asset, s'il est disponible localement.
    fn asset(&self, hash: &AssetHash) -> Option<Arc<[u8]>>;
}

/// Magasin d'assets en mémoire (tests, outils).
#[derive(Default)]
pub struct MemoryAssets {
    map: RwLock<HashMap<AssetHash, Arc<[u8]>>>,
}

impl MemoryAssets {
    /// Magasin vide.
    pub fn new() -> Self {
        Self::default()
    }
    /// Ajoute des octets et renvoie leur empreinte.
    pub fn insert(&self, bytes: impl Into<Arc<[u8]>>) -> AssetHash {
        let bytes: Arc<[u8]> = bytes.into();
        let h = hash_bytes(&bytes);
        self.map.write().unwrap_or_else(|e| e.into_inner()).insert(h, bytes);
        h
    }
}

impl AssetSource for MemoryAssets {
    fn asset(&self, hash: &AssetHash) -> Option<Arc<[u8]>> {
        self.map.read().unwrap_or_else(|e| e.into_inner()).get(hash).cloned()
    }
}

impl<T: AssetSource + ?Sized> AssetSource for Arc<T> {
    fn asset(&self, hash: &AssetHash) -> Option<Arc<[u8]>> {
        (**self).asset(hash)
    }
}
