//! Mises à jour automatiques avec Velopack (`velopack` 1.2, MIT).
//!
//! Cycle (spec 46 §4.5) : `Idle → Checking → Downloading → Ready ─Redémarrer→ (sortie,
//! application, relance)` ou `Checking → UpToDate`. Une mise à jour téléchargée et non
//! appliquée l'est **au lancement suivant** (`VelopackApp` l'applique avant que l'app
//! démarre), ou à la fermeture avec [`Updater::apply_on_exit`].
//!
//! Canaux : `stable` = canal par défaut de Velopack pour l'OS (`osx`, `win`, `linux`) ;
//! `beta` = `osx-beta`, `win-beta`, `linux-beta`. Les scripts de `packaging/` passent ces noms
//! à `vpk pack --channel`. Le flux contient `releases.<canal>.json` ; il peut être une URL
//! (`https://…`) ou un dossier local (tests, partage réseau).
//!
//! Configuration (aucun serveur en dur) : [`UpdateConfig::from_env`] lit
//! `DOWZE_NOTE_UPDATE_FEED` et `DOWZE_NOTE_UPDATE_CHANNEL`, sinon les valeurs par défaut que l'app tire
//! de ses réglages.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use velopack::{sources::AutoSource, UpdateCheck, UpdateInfo, UpdateManager, UpdateOptions, VelopackApp};

use crate::{Error, EventSink, Result, SysEvent};

/// Canal de mise à jour choisi par l'utilisateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Channel {
    /// Versions publiques.
    #[default]
    Stable,
    /// Versions bêta.
    Beta,
}

impl Channel {
    /// `"stable"` / `"beta"` (insensible à la casse).
    pub fn parse(s: &str) -> Option<Channel> {
        match s.trim().to_ascii_lowercase().as_str() {
            "stable" | "" => Some(Channel::Stable),
            "beta" | "bêta" => Some(Channel::Beta),
            _ => None,
        }
    }

    /// Nom du canal Velopack pour cet OS.
    pub fn velopack_name(self) -> String {
        velopack_channel_for(self, current_os_tag())
    }
}

/// Étiquette d'OS de Velopack (`osx`, `win`, `linux`).
pub fn current_os_tag() -> &'static str {
    if cfg!(target_os = "macos") {
        "osx"
    } else if cfg!(windows) {
        "win"
    } else {
        "linux"
    }
}

/// `stable` → `os` ; `beta` → `os-beta`.
pub fn velopack_channel_for(channel: Channel, os_tag: &str) -> String {
    match channel {
        Channel::Stable => os_tag.to_string(),
        Channel::Beta => format!("{os_tag}-beta"),
    }
}

/// Réglages du service de mise à jour.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpdateConfig {
    /// URL `https://…` du dossier qui contient `releases.<canal>.json`, ou dossier local.
    pub feed: String,
    /// Canal.
    pub channel: Channel,
    /// Accepter une version plus ancienne (retour de bêta vers stable).
    pub allow_downgrade: bool,
}

impl UpdateConfig {
    /// Variable d'environnement du flux.
    pub const FEED_ENV: &'static str = "DOWZE_NOTE_UPDATE_FEED";
    /// Variable d'environnement du canal.
    pub const CHANNEL_ENV: &'static str = "DOWZE_NOTE_UPDATE_CHANNEL";

    /// Flux et canal : variables d'environnement, sinon les valeurs données (réglages de
    /// l'app). `None` si aucun flux n'est connu → mises à jour désactivées.
    pub fn from_env(default_feed: Option<&str>, default_channel: Channel) -> Option<UpdateConfig> {
        let feed = std::env::var(Self::FEED_ENV).ok().filter(|s| !s.trim().is_empty());
        let feed = feed.or_else(|| default_feed.map(str::to_string))?;
        let channel = std::env::var(Self::CHANNEL_ENV)
            .ok()
            .and_then(|s| Channel::parse(&s))
            .unwrap_or(default_channel);
        Some(UpdateConfig { feed, channel, allow_downgrade: channel == Channel::Stable })
    }
}

/// État des mises à jour (affiché par le menu de l'icône et la bannière).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    /// Pas une installation Velopack (développement, paquet .deb / Flatpak / Store dont les
    /// mises à jour passent par le gestionnaire du système). Raison.
    NotInstalled(String),
    /// Aucun flux configuré.
    Disabled,
    /// Rien en cours.
    #[default]
    Idle,
    /// Lecture du flux.
    Checking,
    /// Aucune version plus récente.
    UpToDate,
    /// Téléchargement (pourcentage).
    Downloading {
        /// 0 à 100.
        percent: u8,
    },
    /// Téléchargée : « Redémarrer pour mettre à jour ».
    Ready {
        /// Version prête.
        version: String,
    },
    /// Échec de la dernière vérification ou du téléchargement (message).
    Failed(String),
}

/// Ce que `VelopackApp` a constaté au démarrage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartupInfo {
    /// Premier lancement après installation (version).
    pub first_run: Option<String>,
    /// Relancé après application d'une mise à jour (nouvelle version).
    pub restarted_after_update: Option<String>,
}

/// **À appeler en tout premier dans `main`**, avant l'instance unique et Slint :
/// traite les crochets d'installation / mise à jour / désinstallation de Velopack (le
/// processus peut alors se terminer) et applique une mise à jour téléchargée lors d'une
/// session précédente (le processus est alors relancé). Sans effet hors installation
/// Velopack.
pub fn run_startup_hooks() -> StartupInfo {
    run_startup_hooks_with(|_| {}, |_| {})
}

/// [`run_startup_hooks`] avec les crochets rapides de Velopack (**Windows seulement** ;
/// processus lancé par l'installeur, **terminé juste après**, 15 à 30 s au plus) : `on_installed_or_updated(version)`
/// après installation ou mise à jour (Windows : [`crate::windows::register_url_scheme`],
/// [`crate::windows::register_file_types`]) ; `on_uninstall(version)` avant désinstallation
/// ([`crate::windows::unregister`], retrait de l'ouverture de session).
pub fn run_startup_hooks_with(
    on_installed_or_updated: impl Fn(&str),
    on_uninstall: impl FnOnce(&str),
) -> StartupInfo {
    let mut info = StartupInfo::default();
    let (first, restarted) = (std::cell::RefCell::new(None), std::cell::RefCell::new(None));
    let app = VelopackApp::build();
    #[cfg(windows)]
    let installed = &on_installed_or_updated;
    #[cfg(windows)]
    let app = app
        .on_after_install_fast_callback(|v| installed(&v.to_string()))
        .on_after_update_fast_callback(|v| installed(&v.to_string()))
        .on_before_uninstall_fast_callback(|v| on_uninstall(&v.to_string()));
    #[cfg(not(windows))]
    let _ = (on_installed_or_updated, on_uninstall);
    app.on_first_run(|v| *first.borrow_mut() = Some(v.to_string()))
        .on_restarted(|v| *restarted.borrow_mut() = Some(v.to_string()))
        .run();
    info.first_run = first.into_inner();
    info.restarted_after_update = restarted.into_inner();
    info
}

struct Shared {
    status: Mutex<UpdateStatus>,
    pending: Mutex<Option<UpdateInfo>>,
    busy: AtomicBool,
    sink: EventSink,
}

/// Service de mise à jour. `Clone` + `Send` : les vérifications tournent sur un fil à part et
/// publient [`SysEvent::Update`].
#[derive(Clone)]
pub struct Updater {
    mgr: UpdateManager,
    shared: Arc<Shared>,
}

impl std::fmt::Debug for Updater {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Updater").field("version", &self.current_version()).field("status", &self.status()).finish()
    }
}

impl Updater {
    /// Ouvre le service. `Err(UpdateStatus::NotInstalled(_))` hors installation Velopack : à
    /// afficher tel quel (l'élément de menu disparaît).
    pub fn new(config: &UpdateConfig, sink: EventSink) -> std::result::Result<Updater, UpdateStatus> {
        let options = UpdateOptions {
            AllowVersionDowngrade: config.allow_downgrade,
            ExplicitChannel: Some(config.channel.velopack_name()),
            MaximumDeltasBeforeFallback: 10,
        };
        let mgr = UpdateManager::new(AutoSource::new(&config.feed), Some(options), None)
            .map_err(|e| UpdateStatus::NotInstalled(e.to_string()))?;
        let pending = mgr.get_update_pending_restart().map(|a| a.Version);
        let status = match pending {
            Some(version) => UpdateStatus::Ready { version },
            None => UpdateStatus::Idle,
        };
        Ok(Updater {
            mgr,
            shared: Arc::new(Shared {
                status: Mutex::new(status),
                pending: Mutex::new(None),
                busy: AtomicBool::new(false),
                sink,
            }),
        })
    }

    /// Version installée.
    pub fn current_version(&self) -> String {
        self.mgr.get_current_version_as_string()
    }

    /// Identifiant du paquet Velopack (`--packId`).
    pub fn app_id(&self) -> String {
        self.mgr.get_app_id()
    }

    /// État courant.
    pub fn status(&self) -> UpdateStatus {
        self.shared.status.lock().map(|s| s.clone()).unwrap_or(UpdateStatus::Idle)
    }

    fn set(&self, status: UpdateStatus) {
        if let Ok(mut s) = self.shared.status.lock() {
            if *s == status {
                return;
            }
            *s = status.clone();
        }
        self.shared.sink.emit(SysEvent::Update(status));
    }

    /// Vérifie puis télécharge en arrière-plan (un seul cycle à la fois ; sans effet si une
    /// mise à jour est déjà prête).
    pub fn check_and_download(&self) {
        if matches!(self.status(), UpdateStatus::Ready { .. }) || self.shared.busy.swap(true, Ordering::AcqRel) {
            return;
        }
        let this = self.clone();
        std::thread::Builder::new()
            .name("dowze-note-update".into())
            .spawn(move || {
                let _ = this.run_cycle();
                this.shared.busy.store(false, Ordering::Release);
            })
            .map(drop)
            .unwrap_or_else(|e| log::warn!("dowze-note-sys: fil de mise à jour : {e}"));
    }

    /// [`Updater::check_and_download`] maintenant puis toutes les `every`.
    pub fn start_periodic(&self, every: Duration) {
        let this = self.clone();
        let _ = std::thread::Builder::new().name("dowze-note-update-timer".into()).spawn(move || loop {
            this.check_and_download();
            std::thread::sleep(every);
        });
    }

    /// Un cycle complet sur le fil appelant. Renvoie la version prête, s'il y en a une.
    pub fn run_cycle(&self) -> Result<Option<String>> {
        match self.check_blocking() {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(None),
            Err(e) => {
                self.set(UpdateStatus::Failed(e.to_string()));
                return Err(e);
            }
        }
        match self.download_blocking() {
            Ok(v) => Ok(Some(v)),
            Err(e) => {
                self.set(UpdateStatus::Failed(e.to_string()));
                Err(e)
            }
        }
    }

    /// Lit le flux. `Some(version)` si une version plus récente existe.
    pub fn check_blocking(&self) -> Result<Option<String>> {
        self.set(UpdateStatus::Checking);
        let check = self.mgr.check_for_updates().map_err(|e| Error::Platform(format!("mise à jour : {e}")))?;
        match check {
            UpdateCheck::UpdateAvailable(info) => {
                let version = info.TargetFullRelease.Version.clone();
                *self.shared.pending.lock().map_err(Error::platform)? = Some(*info);
                Ok(Some(version))
            }
            UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty => {
                self.set(UpdateStatus::UpToDate);
                Ok(None)
            }
        }
    }

    /// Télécharge la version trouvée par [`Updater::check_blocking`] (progression publiée).
    pub fn download_blocking(&self) -> Result<String> {
        let info = self.shared.pending.lock().map_err(Error::platform)?.clone();
        let info = info.ok_or_else(|| Error::platform("aucune mise à jour à télécharger"))?;
        self.set(UpdateStatus::Downloading { percent: 0 });
        let (tx, rx) = std::sync::mpsc::channel::<i16>();
        let this = self.clone();
        let progress = std::thread::spawn(move || {
            for p in rx {
                this.set(UpdateStatus::Downloading { percent: p.clamp(0, 100) as u8 });
            }
        });
        let result = self.mgr.download_updates(&info, Some(tx));
        let _ = progress.join();
        result.map_err(|e| Error::Platform(format!("téléchargement : {e}")))?;
        let version = info.TargetFullRelease.Version.clone();
        self.set(UpdateStatus::Ready { version: version.clone() });
        Ok(version)
    }

    fn ready_asset(&self) -> Result<velopack::VelopackAsset> {
        if let Some(info) = self.shared.pending.lock().map_err(Error::platform)?.as_ref() {
            return Ok(info.TargetFullRelease.clone());
        }
        self.mgr.get_update_pending_restart().ok_or_else(|| Error::platform("aucune mise à jour prête"))
    }

    /// « Redémarrer pour mettre à jour » : **quitte le processus**, applique, relance avec
    /// `restart_args`. L'app doit avoir tout enregistré (et arrêté l'enregistrement audio).
    pub fn restart_to_update(&self, restart_args: &[String]) -> Result<()> {
        let asset = self.ready_asset()?;
        self.mgr
            .apply_updates_and_restart_with_args(&asset, restart_args)
            .map_err(|e| Error::Platform(format!("application : {e}")))
    }

    /// À appeler juste avant de quitter normalement : un programme d'aide attend la fin du
    /// processus puis applique la mise à jour prête, sans relancer.
    pub fn apply_on_exit(&self) -> Result<()> {
        let asset = self.ready_asset()?;
        self.mgr
            .wait_exit_then_apply_updates(&asset, true, false, Vec::<String>::new())
            .map_err(|e| Error::Platform(format!("application : {e}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels() {
        assert_eq!(velopack_channel_for(Channel::Stable, "osx"), "osx");
        assert_eq!(velopack_channel_for(Channel::Beta, "win"), "win-beta");
        assert_eq!(Channel::parse("BETA"), Some(Channel::Beta));
        assert_eq!(Channel::parse(""), Some(Channel::Stable));
        assert_eq!(Channel::parse("nightly"), None);
        assert!(Channel::Beta.velopack_name().ends_with("-beta"));
    }

    #[test]
    fn not_installed_outside_velopack() {
        let cfg = UpdateConfig { feed: "/nonexistent".into(), channel: Channel::Stable, allow_downgrade: false };
        assert!(matches!(Updater::new(&cfg, EventSink::noop()), Err(UpdateStatus::NotInstalled(_))));
    }
}
