//! Stockage objet derrière un trait : disque local (défaut) ou compatible S3 (AWS, MinIO).
//!
//! Les deux implémentations passent par `object_store`. Les URL présignées viennent du
//! signataire S3 quand il existe ; sinon le serveur émet ses propres URL signées (HMAC) servies
//! par `/v1/blobs/…` (jamais de jeton d'accès dans une URL, §1.2).

use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use bytes::Bytes;
use futures::stream::BoxStream;
use futures::StreamExt;
use object_store::path::Path;
use object_store::{ObjectStore, PutPayload};
use sha2::{Digest, Sha512};

use crate::config::StorageConfig;

/// Résultat d'assemblage : taille et SHA-512 hexadécimal du contenu.
pub struct Assembled {
    /// Taille.
    pub size: u64,
    /// SHA-512 hexadécimal.
    pub sha512: String,
}

/// Stockage objet.
#[async_trait]
pub trait BlobStore: Send + Sync + 'static {
    /// Écrit un objet.
    async fn put(&self, key: &str, data: Bytes) -> anyhow::Result<()>;
    /// Lit un objet entier.
    async fn get(&self, key: &str) -> anyhow::Result<Bytes>;
    /// Lit une plage.
    async fn get_range(&self, key: &str, range: Range<u64>) -> anyhow::Result<Bytes>;
    /// Flux d'un objet.
    async fn stream(&self, key: &str) -> anyhow::Result<BoxStream<'static, anyhow::Result<Bytes>>>;
    /// Taille d'un objet (`None` = absent).
    async fn size(&self, key: &str) -> anyhow::Result<Option<u64>>;
    /// Supprime un objet (absent = succès).
    async fn delete(&self, key: &str) -> anyhow::Result<()>;
    /// Concatène des objets dans `dest` en calculant le SHA-512 au passage.
    async fn assemble(&self, parts: &[String], dest: &str) -> anyhow::Result<Assembled>;
    /// URL présignée de lecture directe chez le stockage (S3), si disponible.
    async fn presign_get(&self, key: &str, ttl: Duration) -> Option<String>;
}

/// Implémentation `object_store`.
pub struct ObjectBlobStore {
    store: Arc<dyn ObjectStore>,
    #[cfg(feature = "s3")]
    signer: Option<Arc<object_store::aws::AmazonS3>>,
}

impl ObjectBlobStore {
    /// Construit depuis la configuration.
    pub fn from_config(cfg: &StorageConfig) -> anyhow::Result<Self> {
        match cfg {
            StorageConfig::Local { root } => {
                std::fs::create_dir_all(root)?;
                let fs = object_store::local::LocalFileSystem::new_with_prefix(root)?;
                Ok(ObjectBlobStore {
                    store: Arc::new(fs),
                    #[cfg(feature = "s3")]
                    signer: None,
                })
            }
            #[cfg(feature = "s3")]
            StorageConfig::S3 { bucket, region, endpoint, access_key, secret_key, allow_http } => {
                let mut b = object_store::aws::AmazonS3Builder::new().with_bucket_name(bucket).with_region(region);
                if let Some(e) = endpoint {
                    b = b.with_endpoint(e).with_virtual_hosted_style_request(false);
                }
                if let Some(k) = access_key {
                    b = b.with_access_key_id(k);
                }
                if let Some(s) = secret_key {
                    b = b.with_secret_access_key(s);
                }
                b = b.with_allow_http(*allow_http);
                let s3 = Arc::new(b.build()?);
                Ok(ObjectBlobStore { store: s3.clone(), signer: Some(s3) })
            }
            #[cfg(not(feature = "s3"))]
            StorageConfig::S3 { .. } => anyhow::bail!("stockage S3 non compilé (fonction `s3`)"),
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    hex::encode(bytes)
}

#[async_trait]
impl BlobStore for ObjectBlobStore {
    async fn put(&self, key: &str, data: Bytes) -> anyhow::Result<()> {
        self.store.put(&Path::from(key), PutPayload::from_bytes(data)).await?;
        Ok(())
    }

    async fn get(&self, key: &str) -> anyhow::Result<Bytes> {
        Ok(self.store.get(&Path::from(key)).await?.bytes().await?)
    }

    async fn get_range(&self, key: &str, range: Range<u64>) -> anyhow::Result<Bytes> {
        Ok(self.store.get_range(&Path::from(key), range.start as usize..range.end as usize).await?)
    }

    async fn stream(&self, key: &str) -> anyhow::Result<BoxStream<'static, anyhow::Result<Bytes>>> {
        let r = self.store.get(&Path::from(key)).await?;
        Ok(r.into_stream().map(|c| c.map_err(anyhow::Error::from)).boxed())
    }

    async fn size(&self, key: &str) -> anyhow::Result<Option<u64>> {
        match self.store.head(&Path::from(key)).await {
            Ok(m) => Ok(Some(m.size as u64)),
            Err(object_store::Error::NotFound { .. }) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    async fn delete(&self, key: &str) -> anyhow::Result<()> {
        match self.store.delete(&Path::from(key)).await {
            Ok(()) | Err(object_store::Error::NotFound { .. }) => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    async fn assemble(&self, parts: &[String], dest: &str) -> anyhow::Result<Assembled> {
        let mut upload = self.store.put_multipart(&Path::from(dest)).await?;
        let mut hasher = Sha512::new();
        let mut size = 0u64;
        // Les parties S3 doivent faire au moins 5 Mio (sauf la dernière) : on regroupe.
        const MIN_PART: usize = 5 << 20;
        let mut buf: Vec<u8> = Vec::with_capacity(MIN_PART);
        for p in parts {
            let mut s = self.stream(p).await?;
            while let Some(chunk) = s.next().await {
                let chunk = chunk?;
                hasher.update(&chunk);
                size += chunk.len() as u64;
                buf.extend_from_slice(&chunk);
                if buf.len() >= MIN_PART {
                    upload.put_part(PutPayload::from(std::mem::take(&mut buf))).await?;
                }
            }
        }
        if !buf.is_empty() || size == 0 {
            upload.put_part(PutPayload::from(buf)).await?;
        }
        upload.complete().await?;
        Ok(Assembled { size, sha512: hex(&hasher.finalize()) })
    }

    #[allow(unused_variables)]
    async fn presign_get(&self, key: &str, ttl: Duration) -> Option<String> {
        #[cfg(feature = "s3")]
        if let Some(s) = &self.signer {
            use object_store::signer::Signer;
            return s.signed_url(http::Method::GET, &Path::from(key), ttl).await.ok().map(|u| u.to_string());
        }
        None
    }
}

/// SHA-512 hexadécimal d'un contenu.
pub fn sha512_hex(data: &[u8]) -> String {
    hex(&Sha512::digest(data))
}

/// Clé d'objet d'un asset.
pub fn asset_key(sha: &str) -> String {
    format!("assets/{}/{}", &sha[..2], sha)
}
