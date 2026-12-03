//! Conteneur ZIP `.ntb` (`docs/specs/format-ntb.md` §1).

use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

use nb_model::ids::AssetHash;
use nb_model::op::Op;
use sha2::{Digest, Sha512};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter};

use crate::codec::{decode_bundle, encode_bundle, BundleHeader, SCHEMA_VERSION};
use crate::convert::{from_ntb_ops, to_ntb_ops};
use crate::fb::FbError;

/// Version de conteneur écrite et acceptée (`version`).
pub const NTB_VERSION: &str = "1";
/// Identifiant de build écrit dans `manifest.json` par défaut.
pub const DEFAULT_APP_VERSION: &str = "dowze-note-nb-ntb-0.1.0";

/// Erreur de lecture ou d'écriture `.ntb`.
#[derive(Debug)]
pub enum NtbError {
    /// Archive ZIP illisible.
    Zip(zip::result::ZipError),
    /// E/S.
    Io(std::io::Error),
    /// Entrée obligatoire absente.
    MissingEntry(&'static str),
    /// `version` différente de `1`.
    UnsupportedVersion(String),
    /// `manifest.json` invalide.
    Manifest(serde_json::Error),
    /// `noteBundle` illisible.
    Bundle(FbError),
    /// `SchemaVersion` plus récente que celle connue.
    SchemaTooNew(u16),
    /// Nom d'asset différent de l'empreinte de son contenu.
    AssetHashMismatch(String),
}

impl core::fmt::Display for NtbError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            NtbError::Zip(e) => write!(f, "archive illisible : {e}"),
            NtbError::Io(e) => write!(f, "E/S : {e}"),
            NtbError::MissingEntry(n) => write!(f, "entrée « {n} » absente"),
            NtbError::UnsupportedVersion(v) => write!(f, "version de conteneur « {v} » non prise en charge"),
            NtbError::Manifest(e) => write!(f, "manifest.json invalide : {e}"),
            NtbError::Bundle(e) => write!(f, "noteBundle illisible : {e}"),
            NtbError::SchemaTooNew(v) => write!(f, "schéma {v} plus récent que {SCHEMA_VERSION}"),
            NtbError::AssetHashMismatch(n) => write!(f, "empreinte de l'asset « {n} » incorrecte"),
        }
    }
}

impl std::error::Error for NtbError {}

impl From<zip::result::ZipError> for NtbError {
    fn from(e: zip::result::ZipError) -> Self {
        NtbError::Zip(e)
    }
}
impl From<std::io::Error> for NtbError {
    fn from(e: std::io::Error) -> Self {
        NtbError::Io(e)
    }
}
impl From<FbError> for NtbError {
    fn from(e: FbError) -> Self {
        NtbError::Bundle(e)
    }
}

/// Empreinte SHA-512 d'un contenu.
pub fn sha512(bytes: &[u8]) -> AssetHash {
    let d = Sha512::digest(bytes);
    let mut a = [0u8; 64];
    a.copy_from_slice(&d);
    AssetHash::from_bytes(&a)
}

/// Contenu d'un fichier `.ntb`.
#[derive(Clone, Debug, PartialEq)]
pub struct NtbFile {
    /// En-tête du `NoteBundle`.
    pub header: BundleHeader,
    /// Journal au format Dowze Note (trié, rangs attribués, valeurs implicites résolues).
    pub ops: Vec<Op>,
    /// Assets par empreinte.
    pub assets: BTreeMap<AssetHash, Vec<u8>>,
    /// Vignette PNG.
    pub thumbnail: Option<Vec<u8>>,
    /// `manifest.json`.
    pub manifest: serde_json::Value,
    /// Autres entrées (index iPad…), conservées telles quelles.
    pub extra: BTreeMap<String, Vec<u8>>,
}

impl NtbFile {
    /// Nouveau fichier pour un journal Dowze Note.
    pub fn new(header: BundleHeader, ops: Vec<Op>) -> Self {
        NtbFile {
            header,
            ops,
            assets: BTreeMap::new(),
            thumbnail: None,
            manifest: serde_json::json!({ "appVersion": DEFAULT_APP_VERSION }),
            extra: BTreeMap::new(),
        }
    }

    /// Ajoute un asset (indexé par son SHA-512) et renvoie son empreinte.
    pub fn add_asset(&mut self, bytes: Vec<u8>) -> AssetHash {
        let h = sha512(&bytes);
        self.assets.insert(h, bytes);
        h
    }
}

fn read_entry(z: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<Option<Vec<u8>>, NtbError> {
    let mut f = match z.by_name(name) {
        Ok(f) => f,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let mut v = Vec::with_capacity(f.size() as usize);
    f.read_to_end(&mut v)?;
    Ok(Some(v))
}

/// Lit un `.ntb` (entrées deflate ou stockées).
pub fn read(bytes: &[u8]) -> Result<NtbFile, NtbError> {
    let mut z = ZipArchive::new(Cursor::new(bytes))?;
    let version = read_entry(&mut z, "version")?.ok_or(NtbError::MissingEntry("version"))?;
    let version = String::from_utf8_lossy(&version).into_owned();
    if version != NTB_VERSION {
        return Err(NtbError::UnsupportedVersion(version));
    }
    let manifest = read_entry(&mut z, "manifest.json")?.ok_or(NtbError::MissingEntry("manifest.json"))?;
    let manifest: serde_json::Value = serde_json::from_slice(&manifest).map_err(NtbError::Manifest)?;
    let bundle = read_entry(&mut z, "noteBundle")?.ok_or(NtbError::MissingEntry("noteBundle"))?;
    let (header, ops) = decode_bundle(&bundle)?;
    if header.schema_version > SCHEMA_VERSION {
        return Err(NtbError::SchemaTooNew(header.schema_version));
    }
    let mut assets = BTreeMap::new();
    let mut thumbnail = None;
    let mut extra = BTreeMap::new();
    let names: Vec<String> = z.file_names().map(str::to_owned).collect();
    for name in names {
        match name.as_str() {
            "version" | "manifest.json" | "noteBundle" | "assets/" => {}
            "thumbnail.png" => thumbnail = read_entry(&mut z, &name)?,
            n if n.starts_with("assets/") => {
                let data = read_entry(&mut z, n)?.unwrap_or_default();
                // Le nom est l'empreinte hexadécimale ; une extension éventuelle est ignorée.
                let stem: String = n["assets/".len()..].chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
                let h = sha512(&data);
                if !stem.eq_ignore_ascii_case(&h.to_string()) {
                    return Err(NtbError::AssetHashMismatch(n.to_owned()));
                }
                assets.insert(h, data);
            }
            n => {
                if let Some(d) = read_entry(&mut z, n)? {
                    extra.insert(n.to_owned(), d);
                }
            }
        }
    }
    let mut ops = from_ntb_ops(ops);
    // Extension illisible (version future) : gardée telle quelle dans `extra`.
    if let Some(ext) = extra.get(crate::ext::ENTRY).and_then(|b| crate::ext::decode(b)) {
        extra.remove(crate::ext::ENTRY);
        ops = crate::ext::merge(ops, ext);
    }
    Ok(NtbFile { header, ops, assets, thumbnail, manifest, extra })
}

/// Écrit un `.ntb` déterministe : `version`, `noteBundle`, `manifest.json`, assets (sans
/// extension), `thumbnail.png`, puis les entrées supplémentaires ; deflate, dates fixes.
pub fn write(file: &NtbFile) -> Result<Vec<u8>, NtbError> {
    let mut header = file.header.clone();
    if header.schema_version == 0 {
        header.schema_version = SCHEMA_VERSION;
    }
    let bundle = encode_bundle(&header, &to_ntb_ops(&file.ops));
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .last_modified_time(DateTime::default());
    z.start_file("version", opts)?;
    z.write_all(NTB_VERSION.as_bytes())?;
    z.start_file("noteBundle", opts)?;
    z.write_all(&bundle)?;
    z.start_file("manifest.json", opts)?;
    z.write_all(serde_json::to_string(&file.manifest).map_err(NtbError::Manifest)?.as_bytes())?;
    if !file.assets.is_empty() {
        z.add_directory("assets/", opts)?;
    }
    for (h, data) in &file.assets {
        z.start_file(format!("assets/{h}"), opts)?;
        z.write_all(data)?;
    }
    if let Some(t) = &file.thumbnail {
        z.start_file("thumbnail.png", opts)?;
        z.write_all(t)?;
    }
    let ext = crate::ext::extension_ops(&file.ops);
    if !ext.is_empty() {
        z.start_file(crate::ext::ENTRY, opts)?;
        z.write_all(&crate::ext::encode(&ext))?;
    }
    for (n, d) in &file.extra {
        if n == crate::ext::ENTRY && !ext.is_empty() {
            continue;
        }
        z.start_file(n.as_str(), opts)?;
        z.write_all(d)?;
    }
    Ok(z.finish()?.into_inner())
}
