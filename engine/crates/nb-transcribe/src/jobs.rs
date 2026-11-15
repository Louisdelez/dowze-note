//! Points de reprise des tâches sur disque (`<cache>/transcribe-jobs/<sha512>.json`).
//!
//! Écrits atomiquement (fichier temporaire + `rename`) après chaque morceau : un plantage ou
//! une coupure en pleine transcription perd au plus un morceau (2 min d'audio). Au démarrage,
//! [`JobStore::pending`] liste les tâches à reprendre.

use std::fs;
use std::path::{Path, PathBuf};

use crate::batch::Checkpoint;
use crate::error::Result;

/// Dossier des points de reprise.
#[derive(Clone, Debug)]
pub struct JobStore {
    dir: PathBuf,
}

impl JobStore {
    /// Ouvre (et crée) le dossier.
    pub fn new(dir: impl Into<PathBuf>) -> Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(JobStore { dir })
    }

    /// Dossier.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    fn path(&self, key: &str) -> PathBuf {
        let safe: String = key.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        self.dir.join(format!("{safe}.json"))
    }

    /// Enregistre un point de reprise.
    pub fn save(&self, c: &Checkpoint) -> Result<()> {
        let path = self.path(&c.transcript.audio_sha512);
        let tmp = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec(c).map_err(|e| crate::error::TranscribeError::Io(e.to_string()))?;
        {
            use std::io::Write;
            let mut f = fs::File::create(&tmp)?;
            f.write_all(&bytes)?;
            f.sync_data()?;
        }
        fs::rename(&tmp, &path)?;
        Ok(())
    }

    /// Point de reprise d'un audio.
    pub fn load(&self, key: &str) -> Option<Checkpoint> {
        let bytes = fs::read(self.path(key)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    /// Supprime (tâche finie ou abandonnée).
    pub fn remove(&self, key: &str) -> Result<()> {
        match fs::remove_file(self.path(key)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }

    /// Tâches interrompues.
    pub fn pending(&self) -> Vec<Checkpoint> {
        let mut out = Vec::new();
        if let Ok(rd) = fs::read_dir(&self.dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().and_then(|x| x.to_str()) == Some("json") {
                    if let Some(c) = fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Checkpoint>(&b).ok()) {
                        out.push(c);
                    }
                }
            }
        }
        out.sort_by(|a, b| a.transcript.audio_sha512.cmp(&b.transcript.audio_sha512));
        out
    }
}
