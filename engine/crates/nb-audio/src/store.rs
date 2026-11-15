//! Flux d'enregistrement sur disque (natif) : `<dossier>/<id>.ogg` (audio ajouté page par page)
//! et `<dossier>/<id>.meta` (fiche, remplacée atomiquement). Après validation (asset + op),
//! l'hôte appelle [`FileStreamStore::remove`].

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::session::{recover_stream, FinishedRecording, StreamMeta, StreamStorage, STALE_STREAM_MS};

/// Dossier des flux.
#[derive(Clone, Debug)]
pub struct FileStreamStore {
    dir: PathBuf,
}

/// Flux ouvert en écriture.
#[derive(Debug)]
pub struct FileStream {
    audio: File,
    meta_path: PathBuf,
}

impl FileStreamStore {
    /// Ouvre (et crée) le dossier.
    pub fn new(dir: impl Into<PathBuf>) -> Result<Self> {
        let dir = dir.into();
        fs::create_dir_all(&dir)?;
        Ok(FileStreamStore { dir })
    }

    /// Dossier.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Chemin de l'audio d'un flux.
    pub fn audio_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.ogg"))
    }

    fn meta_path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.meta"))
    }

    /// Crée un flux vide.
    pub fn create(&self, id: &str) -> Result<FileStream> {
        let audio = OpenOptions::new().create(true).write(true).truncate(true).open(self.audio_path(id))?;
        Ok(FileStream { audio, meta_path: self.meta_path(id) })
    }

    /// Fiches présentes.
    pub fn list(&self) -> Result<Vec<StreamMeta>> {
        let mut out = Vec::new();
        for e in fs::read_dir(&self.dir)? {
            let p = e?.path();
            if p.extension().and_then(|x| x.to_str()) == Some("meta") {
                if let Some(m) = fs::read_to_string(&p).ok().and_then(|t| StreamMeta::from_text(&t)) {
                    out.push(m);
                }
            }
        }
        out.sort_by_key(|m| m.start_time);
        Ok(out)
    }

    /// Octets audio d'un flux.
    pub fn read_audio(&self, id: &str) -> Result<Vec<u8>> {
        Ok(fs::read(self.audio_path(id))?)
    }

    /// Supprime un flux validé ou jeté.
    pub fn remove(&self, id: &str) -> Result<()> {
        for p in [self.audio_path(id), self.meta_path(id)] {
            match fs::remove_file(&p) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }

    /// Flux « prêts » à valider (`persistance.md` §8.2) : fermés proprement, cités dans
    /// `explicit`, ou abandonnés depuis plus de 30 s (plantage). Les fichiers interrompus sont
    /// réparés sur place. Les flux en cours d'écriture récents sont laissés.
    pub fn ready_streams(&self, now_ms: i64, explicit: &[&str]) -> Result<Vec<FinishedRecording>> {
        let mut out = Vec::new();
        for m in self.list()? {
            let stale = now_ms - m.last_update > STALE_STREAM_MS;
            if !(m.closed || stale || explicit.contains(&m.id.as_str())) {
                continue;
            }
            let mut bytes = self.read_audio(&m.id)?;
            let fin = if m.closed {
                FinishedRecording { duration_ms: m.total_ms, meta: m.clone(), recovered: false }
            } else {
                let before = bytes.len();
                match recover_stream(&m, &mut bytes) {
                    Ok(f) => {
                        if bytes.len() != before || !m.closed {
                            let mut file = OpenOptions::new().write(true).truncate(true).open(self.audio_path(&m.id))?;
                            file.write_all(&bytes)?;
                            file.sync_all()?;
                        }
                        fs::write(self.meta_path(&m.id), f.meta.to_text())?;
                        f
                    }
                    // En-têtes illisibles : rien à sauver.
                    Err(_) => {
                        self.remove(&m.id)?;
                        continue;
                    }
                }
            };
            out.push(fin);
        }
        Ok(out)
    }
}

impl StreamStorage for FileStream {
    fn append_audio(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.audio.write_all(bytes)?;
        self.audio.flush()
    }

    fn sync(&mut self) -> io::Result<()> {
        self.audio.sync_data()
    }

    fn write_meta(&mut self, meta: &StreamMeta) -> io::Result<()> {
        let tmp = self.meta_path.with_extension("meta.tmp");
        fs::write(&tmp, meta.to_text())?;
        fs::rename(&tmp, &self.meta_path)
    }
}
