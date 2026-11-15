//! Documents ouverts par asset, en nombre borné (LRU), et variantes remplies (formulaires).

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use nb_model::ids::AssetHash;
use nb_model::values::PdfFieldValue;

use super::{PdfBackend, PdfDocument};
use crate::assets::AssetSource;
use crate::PdfError;

type Key = (AssetHash, u64);
/// Horloge LRU + documents ouverts (document, dernier accès).
type Slots = (u64, HashMap<Key, (Arc<dyn PdfDocument>, u64)>);

/// Cache de documents : un PDF n'est ouvert qu'une fois, et au plus `capacity` documents restent
/// ouverts (le moins récemment utilisé est fermé). Les documents sont eux-mêmes paresseux : un
/// PDF de 1 000 pages ouvert ne charge que ses tables de références et l'arbre des pages.
pub struct DocumentCache {
    backend: Arc<dyn PdfBackend>,
    assets: Arc<dyn AssetSource>,
    capacity: usize,
    inner: Mutex<Slots>,
}

fn values_key(values: &BTreeMap<String, PdfFieldValue>) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for (k, v) in values {
        k.hash(&mut h);
        match v {
            PdfFieldValue::Text(t) => (0u8, t).hash(&mut h),
            PdfFieldValue::Bool(b) => (1u8, b).hash(&mut h),
        }
    }
    h.finish()
}

impl DocumentCache {
    /// Cache de `capacity` documents.
    pub fn new(backend: Arc<dyn PdfBackend>, assets: Arc<dyn AssetSource>, capacity: usize) -> Self {
        DocumentCache { backend, assets, capacity: capacity.max(1), inner: Mutex::new((0, HashMap::new())) }
    }

    /// Document d'un asset PDF.
    pub fn get(&self, asset: &AssetHash) -> Result<Arc<dyn PdfDocument>, PdfError> {
        self.get_filled(asset, &BTreeMap::new())
    }

    /// Document d'un asset avec des valeurs de formulaire écrites (PDF rempli dérivé, voir
    /// [`crate::forms::fill`]) : c'est ce qu'affichent les tuiles quand la note remplit le
    /// formulaire. Sans valeur, c'est le document d'origine.
    pub fn get_filled(&self, asset: &AssetHash, values: &BTreeMap<String, PdfFieldValue>) -> Result<Arc<dyn PdfDocument>, PdfError> {
        let key = (*asset, if values.is_empty() { 0 } else { values_key(values) });
        {
            let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
            g.0 += 1;
            let tick = g.0;
            if let Some(e) = g.1.get_mut(&key) {
                e.1 = tick;
                return Ok(e.0.clone());
            }
        }
        let bytes = self.assets.asset(asset).ok_or_else(|| PdfError::MissingAsset(crate::assets::hash_hex(asset)))?;
        let bytes: Arc<[u8]> = if values.is_empty() { bytes } else { crate::forms::fill(&bytes, values)?.into() };
        let doc = self.backend.open(bytes, None)?;
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        g.0 += 1;
        let tick = g.0;
        g.1.insert(key, (doc.clone(), tick));
        while g.1.len() > self.capacity {
            let Some(old) = g.1.iter().min_by_key(|(_, (_, t))| *t).map(|(k, _)| *k) else { break };
            g.1.remove(&old);
        }
        Ok(doc)
    }

    /// Documents ouverts.
    pub fn len(&self) -> usize {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).1.len()
    }

    /// Aucun document ouvert ?
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Ferme les documents d'un asset (asset supprimé).
    pub fn evict(&self, asset: &AssetHash) {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).1.retain(|k, _| k.0 != *asset);
    }
}
