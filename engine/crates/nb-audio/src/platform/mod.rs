//! Crochets de plateforme : rester éveillé pendant l'enregistrement, interruptions (appel
//! téléphonique, changement de route audio), session audio iOS.

#[cfg(target_os = "ios")]
pub mod ios;

/// Interruption signalée par la coquille (notifications système).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Interruption {
    /// Début d'interruption (appel entrant, Siri, alarme) : la capture est mise en pause.
    Began,
    /// Fin d'interruption ; `should_resume` = le système autorise la reprise.
    Ended {
        /// Reprise autorisée.
        should_resume: bool,
    },
    /// Route audio changée (casque branché/débranché, AirPods). `input` = nouveau micro.
    RouteChanged {
        /// Nom de l'entrée.
        input: Option<String>,
    },
    /// Le micro est coupé par une autre app ou par le matériel (`errorRecordingMicMuted`).
    MicMuted,
    /// L'app passe en arrière-plan (iOS : la capture continue avec le mode d'arrière-plan
    /// « audio » ; sinon la coquille doit arrêter et sauvegarder).
    Backgrounded,
}

/// Empêche la mise en veille tant que le jeton vit.
pub trait KeepAwake {
    /// Active ; renvoie un jeton qui relâche à la destruction.
    fn acquire(&self, reason: &str) -> Box<dyn KeepAwakeToken>;
}

/// Jeton de maintien éveillé.
pub trait KeepAwakeToken {}

struct NoToken;
impl KeepAwakeToken for NoToken {}

/// Maintien éveillé de la plateforme courante : macOS (IOKit, assertion
/// `PreventUserIdleSystemSleep`), Windows (`SetThreadExecutionState` sur un fil dédié),
/// Linux (`systemd-inhibit`). Ailleurs : sans effet (iOS garde l'app active par la session
/// audio ; le Web peut utiliser l'API Screen Wake Lock depuis la coquille).
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemKeepAwake;

impl KeepAwake for SystemKeepAwake {
    fn acquire(&self, reason: &str) -> Box<dyn KeepAwakeToken> {
        imp::acquire(reason)
    }
}

#[cfg(target_os = "macos")]
mod imp {
    use super::{KeepAwakeToken, NoToken};
    use std::ffi::{c_char, c_void, CString};

    type CFStringRef = *const c_void;
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithCString(alloc: *const c_void, s: *const c_char, encoding: u32) -> CFStringRef;
        fn CFRelease(cf: *const c_void);
    }
    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        fn IOPMAssertionCreateWithName(kind: CFStringRef, level: u32, name: CFStringRef, id: *mut u32) -> i32;
        fn IOPMAssertionRelease(id: u32) -> i32;
    }
    const UTF8: u32 = 0x0800_0100;
    const ON: u32 = 255;

    struct Token(u32);
    impl KeepAwakeToken for Token {}
    impl Drop for Token {
        fn drop(&mut self) {
            // SAFETY: identifiant rendu par IOPMAssertionCreateWithName, relâché une fois.
            unsafe {
                IOPMAssertionRelease(self.0);
            }
        }
    }

    pub fn acquire(reason: &str) -> Box<dyn KeepAwakeToken> {
        let (Ok(kind), Ok(name)) = (CString::new("PreventUserIdleSystemSleep"), CString::new(reason.replace('\0', " "))) else {
            return Box::new(NoToken);
        };
        // SAFETY: chaînes C valides ; les CFString créées sont relâchées ; `id` est un pointeur
        // vers une variable locale.
        unsafe {
            let k = CFStringCreateWithCString(std::ptr::null(), kind.as_ptr(), UTF8);
            let n = CFStringCreateWithCString(std::ptr::null(), name.as_ptr(), UTF8);
            if k.is_null() || n.is_null() {
                return Box::new(NoToken);
            }
            let mut id = 0u32;
            let rc = IOPMAssertionCreateWithName(k, ON, n, &mut id);
            CFRelease(k);
            CFRelease(n);
            if rc == 0 {
                Box::new(Token(id))
            } else {
                Box::new(NoToken)
            }
        }
    }
}

#[cfg(target_os = "windows")]
mod imp {
    use super::KeepAwakeToken;
    use std::sync::mpsc::{channel, Sender};

    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadExecutionState(flags: u32) -> u32;
    }
    const ES_CONTINUOUS: u32 = 0x8000_0000;
    const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;

    struct Token(Option<Sender<()>>);
    impl KeepAwakeToken for Token {}
    impl Drop for Token {
        fn drop(&mut self) {
            self.0.take();
        }
    }

    pub fn acquire(_reason: &str) -> Box<dyn KeepAwakeToken> {
        // L'état est par fil : un fil dédié le tient jusqu'à la fermeture du canal.
        let (tx, rx) = channel::<()>();
        let _ = std::thread::Builder::new().name("nb-audio-awake".into()).spawn(move || {
            // SAFETY: appel Win32 sans pointeur.
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
            }
            let _ = rx.recv();
            // SAFETY: idem.
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
        });
        Box::new(Token(Some(tx)))
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::{KeepAwakeToken, NoToken};
    use std::process::{Child, Command, Stdio};

    struct Token(Child);
    impl KeepAwakeToken for Token {}
    impl Drop for Token {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    pub fn acquire(reason: &str) -> Box<dyn KeepAwakeToken> {
        let child = Command::new("systemd-inhibit")
            .args(["--what=sleep:idle", "--who=Dowze Note", &format!("--why={reason}"), "--mode=block", "sleep", "infinity"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        match child {
            Ok(c) => Box::new(Token(c)),
            Err(_) => Box::new(NoToken),
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
mod imp {
    use super::{KeepAwakeToken, NoToken};

    pub fn acquire(_reason: &str) -> Box<dyn KeepAwakeToken> {
        Box::new(NoToken)
    }
}

/// Maintien éveillé sans effet (tests, préférence désactivée).
#[derive(Debug, Default, Clone, Copy)]
pub struct NoKeepAwake;

impl KeepAwake for NoKeepAwake {
    fn acquire(&self, _reason: &str) -> Box<dyn KeepAwakeToken> {
        Box::new(NoToken)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keep_awake_acquire_release() {
        // Ne doit ni paniquer ni bloquer, avec ou sans service système.
        let t = SystemKeepAwake.acquire("Test nb-audio");
        drop(t);
        let _ = NoKeepAwake.acquire("x");
    }
}
