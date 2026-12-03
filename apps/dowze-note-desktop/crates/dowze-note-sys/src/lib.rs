//! # dowze-note-sys — services système du bureau Dowze Note (phase 5)
//!
//! Couche « système » de l'application de bureau, indépendante de Slint : la coquille
//! (`apps/dowze-note-desktop`) la branche sur sa boucle d'événements. Tout ce qui remonte de l'OS
//! (menu de l'icône, boutons d'une notification, second lancement, fichier ouvert depuis le
//! Finder, état des mises à jour) arrive par un seul canal : [`EventSink`] → [`SysEvent`].
//!
//! | Module | Rôle | macOS | Windows | Linux |
//! |---|---|---|---|---|
//! | [`tray`] | icône de barre des menus / zone de notification | `tray-icon` (NSStatusItem) | `tray-icon` (Shell_NotifyIcon) | `ksni` (StatusNotifierItem, D-Bus) |
//! | [`autostart`] | lancement à l'ouverture de session | SMAppService, repli LaunchAgent | clé `Run` de HKCU + `StartupApproved` | `~/.config/autostart`, portail Background sous Flatpak |
//! | [`keep_awake`] | empêcher la veille pendant l'enregistrement | IOPMAssertion | SetThreadExecutionState (fil dédié) | logind `Inhibit` + `org.freedesktop.ScreenSaver` |
//! | [`notify`] | notifications système avec boutons | UNUserNotificationCenter (app empaquetée), sinon `osascript` | toasts WinRT | `notify-rust` (D-Bus) |
//! | [`update`] | mises à jour automatiques | Velopack | Velopack | Velopack |
//! | [`instance`] | instance unique, transmission des arguments | socket Unix | tube nommé | socket Unix |
//! | [`launch`] | analyse des arguments, liens `dowze-note://`, fichiers `.ntb` / `.pdf` | — | — | — |
//! | [`macos`] | ouverture de fichiers / URL par Apple Events | `application:openURLs:` | — | — |
//!
//! Voir `README.md` (intégration avec Slint/winit, ordre d'initialisation, enregistrement des
//! schémas d'URL) et `apps/dowze-note-desktop/packaging/` (paquets).

#![warn(missing_docs)]

pub mod autostart;
mod error;
mod event;
mod identity;
pub mod instance;
pub mod keep_awake;
pub mod launch;
pub mod notify;
pub mod tray;
pub mod update;

#[cfg(target_os = "macos")]
pub mod macos;
#[cfg(windows)]
pub mod windows;

pub use error::{Error, Result};
pub use event::{EventSink, SysEvent};
pub use identity::{stable_exe_path, AppIdentity, OPENED_AT_LOGIN_ARG};
