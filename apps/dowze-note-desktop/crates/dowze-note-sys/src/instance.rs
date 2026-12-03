//! Instance unique : un second lancement transmet ses arguments (fichiers, `dowze-note://…`) à
//! l'instance active puis se termine.
//!
//! * Verrou : fichier `<dossier>/<app_id>.lock` verrouillé (`File::try_lock`) par l'instance
//!   principale tant qu'elle vit ; libéré par l'OS si elle plante.
//! * Canal : socket locale `interprocess` — socket Unix `<dossier>/<app_id>.sock` (macOS,
//!   Linux), tube nommé `\\.\pipe\<app_id>-<utilisateur>` (Windows).
//! * Dossier : `$XDG_RUNTIME_DIR` (Linux, 0700), sinon le dossier temporaire de
//!   l'utilisateur (`$TMPDIR` sous macOS, `%TEMP%` sous Windows).
//! * Message : une ligne JSON `{"v":1,"args":[…],"cwd":"…"}` ; réponse `ok`. L'instance
//!   principale résout les chemins relatifs avec le `cwd` de l'émetteur et publie
//!   [`SysEvent::Launch`] (source [`LaunchSource::SecondInstance`]).

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use interprocess::local_socket::{prelude::*, Listener, ListenerOptions, Name, Stream};
use serde::{Deserialize, Serialize};

use crate::launch::{parse_args, LaunchSource};
use crate::{AppIdentity, EventSink, SysEvent};

const MAX_MESSAGE: u64 = 64 * 1024;

/// Où et sous quel nom se retrouvent les instances.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstanceConfig {
    /// Nom de base (identifiant de l'app).
    pub name: String,
    /// Dossier du verrou et de la socket Unix.
    pub dir: PathBuf,
    /// Schéma d'URL (analyse des arguments reçus).
    pub url_scheme: String,
}

impl InstanceConfig {
    /// Configuration par défaut pour une app.
    pub fn for_app(identity: &AppIdentity) -> Self {
        let dir = std::env::var_os("XDG_RUNTIME_DIR")
            .filter(|_| cfg!(all(unix, not(target_os = "macos"))))
            .map(PathBuf::from)
            .filter(|d| d.is_dir())
            .unwrap_or_else(std::env::temp_dir);
        InstanceConfig { name: identity.app_id.clone(), dir, url_scheme: identity.url_scheme.clone() }
    }

    fn lock_path(&self) -> PathBuf {
        self.dir.join(format!("{}.lock", self.name))
    }

    #[cfg(unix)]
    fn socket_path(&self) -> PathBuf {
        self.dir.join(format!("{}.sock", self.name))
    }

    fn socket_name(&self) -> io::Result<Name<'static>> {
        #[cfg(unix)]
        {
            use interprocess::local_socket::GenericFilePath;
            self.socket_path().to_fs_name::<GenericFilePath>().map(|n| n.into_owned())
        }
        #[cfg(windows)]
        {
            use interprocess::local_socket::GenericNamespaced;
            let user = std::env::var("USERNAME").unwrap_or_default();
            let safe: String =
                format!("{}-{user}", self.name).chars().map(|c| if c.is_alphanumeric() || ".-_".contains(c) { c } else { '_' }).collect();
            safe.to_ns_name::<GenericNamespaced>().map(|n| n.into_owned())
        }
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
struct Message {
    v: u32,
    args: Vec<String>,
    cwd: Option<PathBuf>,
}

/// Rôle de ce processus.
pub enum Instance {
    /// Première instance : appeler [`PrimaryInstance::listen`] puis démarrer l'app.
    Primary(Box<PrimaryInstance>),
    /// Une instance tourne déjà et a reçu les arguments : **quitter** (code 0).
    Secondary,
}

impl std::fmt::Debug for Instance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Instance::Primary(_) => "Primary",
            Instance::Secondary => "Secondary",
        })
    }
}

/// Instance principale : verrou tenu, socket ouverte.
pub struct PrimaryInstance {
    config: InstanceConfig,
    lock: File,
    listener: Listener,
}

/// Garde de l'instance principale : tant qu'elle vit, les seconds lancements sont transmis.
pub struct InstanceGuard {
    _lock: File,
    #[cfg(unix)]
    socket: PathBuf,
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        #[cfg(unix)]
        let _ = std::fs::remove_file(&self.socket);
    }
}

/// [`acquire_with`] avec [`InstanceConfig::for_app`]. `args` : arguments **sans** `argv[0]`.
pub fn acquire(identity: &AppIdentity, args: &[String]) -> io::Result<Instance> {
    acquire_with(&InstanceConfig::for_app(identity), args)
}

/// Devient l'instance principale, ou transmet `args` à celle qui tourne. Erreur si une
/// instance tient le verrou mais ne répond pas (l'app peut alors démarrer quand même, sans
/// instance unique, ou quitter).
pub fn acquire_with(config: &InstanceConfig, args: &[String]) -> io::Result<Instance> {
    std::fs::create_dir_all(&config.dir)?;
    let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(config.lock_path())?;
    match lock.try_lock() {
        Ok(()) => {
            let listener = ListenerOptions::new()
                .name(config.socket_name()?)
                .try_overwrite(true) // socket orpheline d'une instance tuée : nous tenons le verrou
                .max_spin_time(Duration::from_secs(1))
                .create_sync()?;
            Ok(Instance::Primary(Box::new(PrimaryInstance { config: config.clone(), lock, listener })))
        }
        Err(TryLockError::WouldBlock) => {
            forward(config, args)?;
            Ok(Instance::Secondary)
        }
        Err(TryLockError::Error(e)) => Err(e),
    }
}

fn forward(config: &InstanceConfig, args: &[String]) -> io::Result<()> {
    let msg = Message { v: 1, args: args.to_vec(), cwd: std::env::current_dir().ok() };
    let mut line = serde_json::to_string(&msg).map_err(io::Error::other)?;
    line.push('\n');
    let deadline = Instant::now() + Duration::from_secs(3);
    let stream = loop {
        match Stream::connect(config.socket_name()?) {
            Ok(s) => break s,
            // L'instance principale démarre peut-être encore.
            Err(e) if Instant::now() < deadline => {
                log::debug!("dowze-note-sys: instance principale pas prête ({e}), nouvel essai");
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(e),
        }
    };
    (&stream).write_all(line.as_bytes())?;
    (&stream).flush()?;
    let mut ack = String::new();
    BufReader::new(&stream).take(16).read_line(&mut ack)?;
    if ack.trim() == "ok" {
        Ok(())
    } else {
        Err(io::Error::other(format!("réponse inattendue de l'instance principale : {ack:?}")))
    }
}

impl PrimaryInstance {
    /// Fil d'écoute : chaque second lancement devient un [`SysEvent::Launch`].
    pub fn listen(self, sink: EventSink) -> InstanceGuard {
        let PrimaryInstance { config, lock, listener } = self;
        #[cfg(unix)]
        let socket = config.socket_path();
        let scheme = config.url_scheme.clone();
        let spawned = std::thread::Builder::new().name("dowze-note-instance".into()).spawn(move || {
            for conn in listener.incoming() {
                match conn {
                    Ok(stream) => {
                        let (sink, scheme) = (sink.clone(), scheme.clone());
                        let _ = std::thread::Builder::new()
                            .name("dowze-note-instance-conn".into())
                            .spawn(move || handle(stream, &scheme, &sink));
                    }
                    Err(e) => {
                        log::warn!("dowze-note-sys: instance unique : {e}");
                        std::thread::sleep(Duration::from_millis(200));
                    }
                }
            }
        });
        if let Err(e) = spawned {
            log::warn!("dowze-note-sys: fil d'instance unique : {e}");
        }
        InstanceGuard {
            _lock: lock,
            #[cfg(unix)]
            socket,
        }
    }

    /// Configuration utilisée.
    pub fn config(&self) -> &InstanceConfig {
        &self.config
    }
}

fn handle(stream: Stream, scheme: &str, sink: &EventSink) {
    let mut line = String::new();
    if let Err(e) = BufReader::new(&stream).take(MAX_MESSAGE).read_line(&mut line) {
        log::warn!("dowze-note-sys: lecture du second lancement : {e}");
        return;
    }
    match decode(&line, scheme) {
        Some(event) => {
            let _ = (&stream).write_all(b"ok\n");
            sink.emit(event);
        }
        None => {
            log::warn!("dowze-note-sys: message d'instance invalide");
            let _ = (&stream).write_all(b"err\n");
        }
    }
}

fn decode(line: &str, scheme: &str) -> Option<SysEvent> {
    let msg: Message = serde_json::from_str(line.trim()).ok()?;
    if msg.v != 1 {
        return None;
    }
    Some(SysEvent::Launch(parse_args(&msg.args, msg.cwd.as_deref().map(Path::new), scheme, LaunchSource::SecondInstance)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launch::{FileKind, LaunchItem, OpenFile};

    #[test]
    fn decode_message() {
        let line = r#"{"v":1,"args":["a.ntb","--opened-at-login"],"cwd":"/tmp/x"}"#;
        let SysEvent::Launch(req) = decode(line, "dowze-note").unwrap() else { panic!() };
        assert!(req.opened_at_login);
        assert_eq!(req.source, LaunchSource::SecondInstance);
        assert_eq!(req.items, vec![LaunchItem::File(OpenFile { path: "/tmp/x/a.ntb".into(), kind: FileKind::Ntb })]);
        assert!(decode(r#"{"v":2,"args":[],"cwd":null}"#, "dowze-note").is_none());
        assert!(decode("pas du json", "dowze-note").is_none());
    }
}
