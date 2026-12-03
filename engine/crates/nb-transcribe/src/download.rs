//! Cache des modèles et téléchargement vérifié (natif).
//!
//! Disposition du cache (`<cache de l'app>/whisper/`) :
//!
//! ```text
//! ggml-base.bin          modèle complet et vérifié
//! ggml-base.bin.sha256   témoin de vérification (évite de rehacher 1,5 Go à chaque lancement)
//! ggml-base.bin.part     téléchargement en cours (repris par une requête Range)
//! ```
//!
//! Un modèle n'est utilisable que si le témoin existe et que la taille est exacte. Le
//! téléchargement écrit dans `.part`, hache au fil de l'eau, vérifie taille et SHA-256 puis
//! renomme atomiquement. Annuler garde le `.part` (reprise au prochain essai) ; une empreinte
//! fausse le supprime.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};

use crate::error::{Result, TranscribeError};
use crate::models::ModelInfo;

/// État d'un modèle dans le cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelStatus {
    /// Rien.
    Absent,
    /// Téléchargement interrompu (octets déjà reçus).
    Partial(u64),
    /// Prêt.
    Ready,
}

/// Progression d'un téléchargement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadProgress {
    /// Octets reçus (reprise comprise).
    pub received: u64,
    /// Taille attendue.
    pub total: u64,
    /// Phase : `false` réception, `true` vérification finie.
    pub verified: bool,
}

impl DownloadProgress {
    /// Fraction 0..1.
    pub fn fraction(&self) -> f32 {
        if self.total == 0 {
            0.0
        } else {
            (self.received as f64 / self.total as f64) as f32
        }
    }
}

/// Dossier des modèles.
#[derive(Clone, Debug)]
pub struct ModelCache {
    dir: PathBuf,
}

impl ModelCache {
    /// Ouvre (et crée) le dossier.
    pub fn new(dir: impl Into<PathBuf>) -> Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(ModelCache { dir })
    }

    /// Dossier.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Chemin du modèle complet.
    pub fn path(&self, m: &ModelInfo) -> PathBuf {
        self.dir.join(m.file)
    }

    fn part_path(&self, m: &ModelInfo) -> PathBuf {
        self.dir.join(format!("{}.part", m.file))
    }

    fn marker_path(&self, m: &ModelInfo) -> PathBuf {
        self.dir.join(format!("{}.sha256", m.file))
    }

    /// État.
    pub fn status(&self, m: &ModelInfo) -> ModelStatus {
        let ok = fs::metadata(self.path(m)).map(|md| md.len() == m.size).unwrap_or(false)
            && fs::read_to_string(self.marker_path(m)).map(|s| s.trim() == m.sha256).unwrap_or(false);
        if ok {
            return ModelStatus::Ready;
        }
        match fs::metadata(self.part_path(m)) {
            Ok(md) => ModelStatus::Partial(md.len()),
            Err(_) => ModelStatus::Absent,
        }
    }

    /// Chemin du modèle s'il est prêt.
    pub fn ready_path(&self, m: &ModelInfo) -> Option<PathBuf> {
        (self.status(m) == ModelStatus::Ready).then(|| self.path(m))
    }

    /// Rehache le fichier complet (contrôle d'intégrité approfondi, p. ex. après une erreur de
    /// chargement). Un fichier faux est supprimé.
    pub fn verify(&self, m: &ModelInfo) -> Result<bool> {
        let path = self.path(m);
        let Ok(f) = File::open(&path) else { return Ok(false) };
        let got = hash_reader(f)?;
        if got == m.sha256 {
            fs::write(self.marker_path(m), m.sha256)?;
            Ok(true)
        } else {
            self.remove(m)?;
            Ok(false)
        }
    }

    /// Adopte un fichier déjà présent (copié à la main, ou téléchargé par une autre voie) s'il
    /// a la bonne empreinte.
    pub fn adopt(&self, m: &ModelInfo, file: &Path) -> Result<()> {
        let got = hash_reader(File::open(file)?)?;
        if got != m.sha256 {
            return Err(TranscribeError::HashMismatch { expected: m.sha256.into(), got });
        }
        if file != self.path(m) {
            fs::copy(file, self.path(m))?;
        }
        fs::write(self.marker_path(m), m.sha256)?;
        Ok(())
    }

    /// Supprime le modèle (et son téléchargement partiel).
    pub fn remove(&self, m: &ModelInfo) -> Result<()> {
        for p in [self.path(m), self.part_path(m), self.marker_path(m)] {
            match fs::remove_file(&p) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }

    /// Télécharge le modèle s'il n'est pas prêt et renvoie son chemin.
    #[cfg(feature = "download")]
    pub fn ensure(&self, m: &ModelInfo, progress: &mut dyn FnMut(DownloadProgress), cancel: &AtomicBool) -> Result<PathBuf> {
        if let Some(p) = self.ready_path(m) {
            progress(DownloadProgress { received: m.size, total: m.size, verified: true });
            return Ok(p);
        }
        self.fetch(&m.url(), m, progress, cancel)
    }

    /// Télécharge depuis `url` (tests : serveur local) avec reprise et vérification.
    #[cfg(feature = "download")]
    pub fn fetch(&self, url: &str, m: &ModelInfo, progress: &mut dyn FnMut(DownloadProgress), cancel: &AtomicBool) -> Result<PathBuf> {
        let part = self.part_path(m);
        let mut hasher = Sha256::new();
        // Reprise : hacher ce qui est déjà reçu.
        let mut have = match File::open(&part) {
            Ok(mut f) => {
                let n = copy_hash(&mut f, &mut hasher, None, cancel)?;
                if n > m.size {
                    fs::remove_file(&part)?;
                    hasher = Sha256::new();
                    0
                } else {
                    n
                }
            }
            Err(_) => 0,
        };
        if have < m.size {
            let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
            let mut req = agent.get(url).header("User-Agent", "dowze-note-nb-transcribe");
            if have > 0 {
                req = req.header("Range", format!("bytes={have}-"));
            }
            let resp = req.call().map_err(|e| TranscribeError::Network(e.to_string()))?;
            let status = resp.status().as_u16();
            let append = match status {
                206 => true,
                200 => false,
                416 if have == m.size => true,
                s => return Err(TranscribeError::Network(format!("HTTP {s}"))),
            };
            if !append && have > 0 {
                // Le serveur ignore Range : on repart de zéro.
                have = 0;
                hasher = Sha256::new();
            }
            let mut out = if append { OpenOptions::new().append(true).create(true).open(&part)? } else { File::create(&part)? };
            let mut body = resp.into_body().into_reader();
            let mut buf = vec![0u8; 256 * 1024];
            let mut last_report = 0u64;
            progress(DownloadProgress { received: have, total: m.size, verified: false });
            loop {
                if cancel.load(Ordering::Relaxed) {
                    out.flush()?;
                    return Err(TranscribeError::Cancelled);
                }
                let n = body.read(&mut buf).map_err(|e| TranscribeError::Network(e.to_string()))?;
                if n == 0 {
                    break;
                }
                if have + n as u64 > m.size {
                    drop(out);
                    fs::remove_file(&part)?;
                    return Err(TranscribeError::Network("réponse plus longue que le modèle attendu".into()));
                }
                out.write_all(&buf[..n])?;
                hasher.update(&buf[..n]);
                have += n as u64;
                if have - last_report >= 1 << 20 || have == m.size {
                    last_report = have;
                    progress(DownloadProgress { received: have, total: m.size, verified: false });
                }
            }
            out.sync_all()?;
        }
        if have != m.size {
            return Err(TranscribeError::Network(format!("téléchargement incomplet ({have} / {} octets)", m.size)));
        }
        let got = hex(&hasher.finalize());
        if got != m.sha256 {
            fs::remove_file(&part)?;
            return Err(TranscribeError::HashMismatch { expected: m.sha256.into(), got });
        }
        fs::rename(&part, self.path(m))?;
        fs::write(self.marker_path(m), m.sha256)?;
        progress(DownloadProgress { received: m.size, total: m.size, verified: true });
        Ok(self.path(m))
    }
}

fn copy_hash(r: &mut impl Read, h: &mut Sha256, mut out: Option<&mut dyn Write>, cancel: &AtomicBool) -> Result<u64> {
    let mut buf = vec![0u8; 1 << 20];
    let mut n = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(TranscribeError::Cancelled);
        }
        let k = r.read(&mut buf)?;
        if k == 0 {
            return Ok(n);
        }
        h.update(&buf[..k]);
        if let Some(o) = out.as_mut() {
            o.write_all(&buf[..k])?;
        }
        n += k as u64;
    }
}

/// SHA-256 d'un flux (hexadécimal minuscule).
pub fn hash_reader(mut r: impl Read) -> Result<String> {
    let mut h = Sha256::new();
    copy_hash(&mut r, &mut h, None, &AtomicBool::new(false))?;
    Ok(hex(&h.finalize()))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}
