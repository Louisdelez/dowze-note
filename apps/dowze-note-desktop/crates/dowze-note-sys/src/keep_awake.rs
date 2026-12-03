//! Empêcher la mise en veille pendant un enregistrement (préférence
//! `keepAwakeWhileRecording`, vraie par défaut). Garde RAII : la veille redevient possible
//! quand [`KeepAwake`] est détruit.
//!
//! * macOS : `IOPMAssertionCreateWithName` (`PreventUserIdleSystemSleep`, et
//!   `PreventUserIdleDisplaySleep` si l'écran doit rester allumé). Visible dans
//!   `pmset -g assertions`.
//! * Windows : `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED [|
//!   ES_DISPLAY_REQUIRED])`. L'état est attaché **au fil** qui l'a posé : la garde le tient sur
//!   un fil dédié, ce qui la rend `Send` et indépendante du fil appelant.
//! * Linux : `org.freedesktop.login1.Manager.Inhibit("sleep:idle", …, "block")` sur le bus
//!   système (descripteur gardé ouvert), plus `org.freedesktop.ScreenSaver.Inhibit` sur le bus
//!   de session si l'écran doit rester allumé ou si logind est absent. Chaque moyen est tenté
//!   séparément ; la garde échoue seulement si aucun ne marche.

use crate::Result;

/// Options de la garde.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeepAwakeOptions {
    /// Garder aussi l'écran allumé (sinon seul le système reste éveillé).
    pub display: bool,
}

/// Garde : tant qu'elle vit, l'ordinateur ne se met pas en veille pour inactivité.
#[must_use = "la veille redevient possible dès que la garde est détruite"]
pub struct KeepAwake {
    _imp: imp::Guard,
}

impl KeepAwake {
    /// Pose la garde. `reason` est affichée par l'OS (`pmset`, `systemd-inhibit --list`).
    pub fn acquire(app_name: &str, reason: &str, options: KeepAwakeOptions) -> Result<KeepAwake> {
        Ok(KeepAwake { _imp: imp::Guard::new(app_name, reason, options)? })
    }
}

impl std::fmt::Debug for KeepAwake {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("KeepAwake")
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::c_void;

    use super::KeepAwakeOptions;
    use crate::{Error, Result};

    type CFStringRef = *const c_void;
    type IOPMAssertionID = u32;
    const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
    const K_IOPM_ASSERTION_LEVEL_ON: u32 = 255;

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithBytes(
            alloc: *const c_void,
            bytes: *const u8,
            len: isize,
            encoding: u32,
            external: u8,
        ) -> CFStringRef;
        fn CFRelease(cf: *const c_void);
    }

    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        fn IOPMAssertionCreateWithName(
            assertion_type: CFStringRef,
            level: u32,
            name: CFStringRef,
            id: *mut IOPMAssertionID,
        ) -> i32;
        fn IOPMAssertionRelease(id: IOPMAssertionID) -> i32;
    }

    struct CfString(CFStringRef);
    impl CfString {
        fn new(s: &str) -> Result<CfString> {
            // SAFETY: octets UTF-8 valides et longueur exacte ; le résultat est libéré par Drop.
            let r = unsafe {
                CFStringCreateWithBytes(std::ptr::null(), s.as_ptr(), s.len() as isize, K_CF_STRING_ENCODING_UTF8, 0)
            };
            if r.is_null() {
                Err(Error::platform("CFStringCreateWithBytes"))
            } else {
                Ok(CfString(r))
            }
        }
    }
    impl Drop for CfString {
        fn drop(&mut self) {
            // SAFETY: objet créé par CFStringCreateWithBytes, possédé.
            unsafe { CFRelease(self.0) }
        }
    }

    fn assert(kind: &str, name: &str) -> Result<IOPMAssertionID> {
        let kind = CfString::new(kind)?;
        let name = CfString::new(name)?;
        let mut id: IOPMAssertionID = 0;
        // SAFETY: chaînes CF valides, pointeur de sortie valide.
        let rc = unsafe { IOPMAssertionCreateWithName(kind.0, K_IOPM_ASSERTION_LEVEL_ON, name.0, &mut id) };
        if rc == 0 {
            Ok(id)
        } else {
            Err(Error::Platform(format!("IOPMAssertionCreateWithName : {rc:#x}")))
        }
    }

    pub(super) struct Guard {
        ids: Vec<IOPMAssertionID>,
    }

    impl Guard {
        pub(super) fn new(app_name: &str, reason: &str, options: KeepAwakeOptions) -> Result<Guard> {
            let name = format!("{app_name} : {reason}");
            let mut guard = Guard { ids: vec![assert("PreventUserIdleSystemSleep", &name)?] };
            if options.display {
                guard.ids.push(assert("PreventUserIdleDisplaySleep", &name)?);
            }
            Ok(guard)
        }
    }

    impl Drop for Guard {
        fn drop(&mut self) {
            for id in self.ids.drain(..) {
                // SAFETY: identifiant renvoyé par IOPMAssertionCreateWithName.
                unsafe { IOPMAssertionRelease(id) };
            }
        }
    }
}

#[cfg(windows)]
mod imp {
    use std::sync::mpsc;
    use std::thread::JoinHandle;

    use windows_sys::Win32::System::Power::{
        SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED,
    };

    use super::KeepAwakeOptions;
    use crate::{Error, Result};

    pub(super) struct Guard {
        stop: Option<mpsc::Sender<()>>,
        thread: Option<JoinHandle<()>>,
    }

    impl Guard {
        pub(super) fn new(_app_name: &str, _reason: &str, options: KeepAwakeOptions) -> Result<Guard> {
            let mut flags = ES_CONTINUOUS | ES_SYSTEM_REQUIRED;
            if options.display {
                flags |= ES_DISPLAY_REQUIRED;
            }
            let (stop_tx, stop_rx) = mpsc::channel::<()>();
            let (ok_tx, ok_rx) = mpsc::channel::<bool>();
            let thread = std::thread::Builder::new()
                .name("dowze-note-keep-awake".into())
                .spawn(move || {
                    // SAFETY: appel Win32 sans pointeur.
                    let ok = unsafe { SetThreadExecutionState(flags) } != 0;
                    let _ = ok_tx.send(ok);
                    if ok {
                        let _ = stop_rx.recv();
                        // SAFETY: idem ; rend la main au système.
                        unsafe { SetThreadExecutionState(ES_CONTINUOUS) };
                    }
                })?;
            if ok_rx.recv().unwrap_or(false) {
                Ok(Guard { stop: Some(stop_tx), thread: Some(thread) })
            } else {
                let _ = thread.join();
                Err(Error::platform("SetThreadExecutionState a échoué"))
            }
        }
    }

    impl Drop for Guard {
        fn drop(&mut self) {
            drop(self.stop.take());
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use zbus::blocking::Connection;
    use zbus::zvariant::OwnedFd;

    use super::KeepAwakeOptions;
    use crate::{Error, Result};

    pub(super) struct Guard {
        /// Inhibiteur logind : relâché quand le descripteur est fermé.
        _logind: Option<OwnedFd>,
        /// Inhibiteur de l'économiseur : relâché par `UnInhibit` (ou à la fermeture de la
        /// connexion, selon l'implémentation).
        screensaver: Option<(Connection, u32)>,
    }

    fn logind(who: &str, why: &str) -> zbus::Result<OwnedFd> {
        let conn = Connection::system()?;
        let reply = conn.call_method(
            Some("org.freedesktop.login1"),
            "/org/freedesktop/login1",
            Some("org.freedesktop.login1.Manager"),
            "Inhibit",
            &("sleep:idle", who, why, "block"),
        )?;
        reply.body().deserialize::<OwnedFd>()
    }

    fn screensaver(who: &str, why: &str) -> zbus::Result<(Connection, u32)> {
        let conn = Connection::session()?;
        let reply = conn.call_method(
            Some("org.freedesktop.ScreenSaver"),
            "/org/freedesktop/ScreenSaver",
            Some("org.freedesktop.ScreenSaver"),
            "Inhibit",
            &(who, why),
        )?;
        let cookie: u32 = reply.body().deserialize()?;
        Ok((conn, cookie))
    }

    impl Guard {
        pub(super) fn new(app_name: &str, reason: &str, options: KeepAwakeOptions) -> Result<Guard> {
            let logind = logind(app_name, reason)
                .map_err(|e| log::info!("dowze-note-sys: logind Inhibit indisponible : {e}"))
                .ok();
            let screensaver = if options.display || logind.is_none() {
                screensaver(app_name, reason)
                    .map_err(|e| log::info!("dowze-note-sys: ScreenSaver.Inhibit indisponible : {e}"))
                    .ok()
            } else {
                None
            };
            if logind.is_none() && screensaver.is_none() {
                return Err(Error::Unsupported("ni logind ni org.freedesktop.ScreenSaver".into()));
            }
            Ok(Guard { _logind: logind, screensaver })
        }
    }

    impl Drop for Guard {
        fn drop(&mut self) {
            if let Some((conn, cookie)) = self.screensaver.take() {
                let _ = conn.call_method(
                    Some("org.freedesktop.ScreenSaver"),
                    "/org/freedesktop/ScreenSaver",
                    Some("org.freedesktop.ScreenSaver"),
                    "UnInhibit",
                    &(cookie,),
                );
            }
        }
    }
}
