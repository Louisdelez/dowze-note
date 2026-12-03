//! Lancement à l'ouverture de session (préférence `openAtLogin`, vraie par défaut, forcée à
//! faux si l'icône est désactivée — spec 41).
//!
//! | OS | Moyen | Argument marqueur |
//! |---|---|---|
//! | macOS 13+, app empaquetée | `SMAppService.mainAppService` (Réglages ▸ Général ▸ Ouverture) | aucun (voir plus bas) |
//! | macOS sinon, ou si SMAppService échoue | `~/Library/LaunchAgents/<app_id>.login.plist` (`RunAtLoad`) | [`OPENED_AT_LOGIN_ARG`] |
//! | Windows | `HKCU\…\CurrentVersion\Run`, valeur « Dowze Note » | [`OPENED_AT_LOGIN_ARG`] |
//! | Linux | `$XDG_CONFIG_HOME/autostart/<app_id>.desktop` | [`OPENED_AT_LOGIN_ARG`] |
//! | Linux, Flatpak | portail `org.freedesktop.portal.Background.RequestBackground` | [`OPENED_AT_LOGIN_ARG`] |
//!
//! L'état reflète ce que l'OS fera vraiment : une entrée désactivée par l'utilisateur dans le
//! Gestionnaire des tâches (`StartupApproved\Run`) ou par GNOME Tweaks
//! (`X-GNOME-Autostart-enabled=false`) donne [`AutostartStatus::DisabledBySystem`] au lieu de
//! mentir ; `set(true)` ne contourne pas le choix fait dans le Gestionnaire des tâches.
//!
//! macOS / SMAppService ne passe pas d'argument : un lancement à l'ouverture de session se
//! reconnaît dans `applicationDidFinishLaunching` par la propriété `keyAELaunchedAsLogInItem`
//! de l'Apple Event courant ; non fourni ici (la coquille ne voit pas cet instant sous
//! winit) — l'app ouvre alors sa fenêtre normalement.

use std::path::{Path, PathBuf};

use crate::{AppIdentity, Error, Result, OPENED_AT_LOGIN_ARG};

/// État du lancement à l'ouverture de session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutostartStatus {
    /// Dowze Note sera lancée à la prochaine ouverture de session.
    Enabled,
    /// Non inscrite.
    Disabled,
    /// Inscrite mais désactivée par l'utilisateur hors de Dowze Note (Gestionnaire des tâches,
    /// GNOME Tweaks) : afficher l'interrupteur éteint.
    DisabledBySystem,
    /// macOS : inscrite, en attente d'accord dans Réglages ▸ Ouverture
    /// ([`open_system_settings`]).
    RequiresApproval,
}

/// Moyen utilisé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutostartBackend {
    /// macOS 13+, app empaquetée.
    SmAppService,
    /// macOS, LaunchAgent utilisateur.
    LaunchAgent,
    /// Windows, clé `Run`.
    RunKey,
    /// Linux, fichier `.desktop` d'autostart XDG.
    XdgAutostart,
    /// Linux sous Flatpak, portail Background.
    FlatpakPortal,
}

/// Lancement à l'ouverture de session.
#[derive(Clone, Debug)]
pub struct Autostart {
    identity: AppIdentity,
    args: Vec<String>,
    home: Option<PathBuf>,
}

impl Autostart {
    /// Pour l'exécutable `identity.exe`, avec l'argument [`OPENED_AT_LOGIN_ARG`].
    pub fn new(identity: &AppIdentity) -> Self {
        Autostart { identity: identity.clone(), args: vec![OPENED_AT_LOGIN_ARG.to_string()], home: None }
    }

    /// Remplace les arguments ajoutés à la commande.
    pub fn with_args(mut self, args: Vec<String>) -> Self {
        self.args = args;
        self
    }

    /// Dossier personnel à utiliser à la place de `$HOME` (tests ; LaunchAgent et XDG).
    #[doc(hidden)]
    pub fn with_home(mut self, home: PathBuf) -> Self {
        self.home = Some(home);
        self
    }

    #[cfg_attr(windows, allow(dead_code))]
    fn home(&self) -> Result<PathBuf> {
        self.home
            .clone()
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .ok_or_else(|| Error::platform("HOME inconnu"))
    }

    fn command(&self) -> Vec<String> {
        let mut v = vec![self.identity.exe.to_string_lossy().into_owned()];
        v.extend(self.args.iter().cloned());
        v
    }

    /// `true` si [`AutostartStatus::Enabled`].
    pub fn is_enabled(&self) -> Result<bool> {
        Ok(self.status()? == AutostartStatus::Enabled)
    }

    /// Moyen qui sera utilisé par [`Autostart::set`].
    pub fn backend(&self) -> AutostartBackend {
        imp::backend(self)
    }

    /// État actuel, relu dans l'OS.
    pub fn status(&self) -> Result<AutostartStatus> {
        imp::status(self)
    }

    /// Active ou désactive ; renvoie l'état relu.
    pub fn set(&self, enabled: bool) -> Result<AutostartStatus> {
        imp::set(self, enabled)?;
        self.status()
    }
}

/// macOS : ouvre Réglages ▸ Général ▸ Ouverture (état `RequiresApproval`). Sans effet
/// ailleurs.
pub fn open_system_settings() {
    #[cfg(target_os = "macos")]
    imp::open_login_items();
}

// ---------------------------------------------------------------------------------------
// Contenus générés (purs, testés sur toutes les plateformes)
// ---------------------------------------------------------------------------------------

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Plist d'un LaunchAgent utilisateur lancé à l'ouverture de session.
pub fn launch_agent_plist(label: &str, program_args: &[String], bundle_id: Option<&str>) -> String {
    let mut s = String::from(concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        "<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n",
        "<plist version=\"1.0\">\n<dict>\n"
    ));
    s += &format!("  <key>Label</key><string>{}</string>\n", xml_escape(label));
    s += "  <key>ProgramArguments</key>\n  <array>\n";
    for a in program_args {
        s += &format!("    <string>{}</string>\n", xml_escape(a));
    }
    s += "  </array>\n";
    s += "  <key>RunAtLoad</key><true/>\n";
    s += "  <key>ProcessType</key><string>Interactive</string>\n";
    s += "  <key>LimitLoadToSessionType</key><string>Aqua</string>\n";
    if let Some(id) = bundle_id {
        // Réglages ▸ Ouverture attribue l'élément à l'app (macOS 13+).
        s += &format!("  <key>AssociatedBundleIdentifiers</key><array><string>{}</string></array>\n", xml_escape(id));
    }
    s += "</dict>\n</plist>\n";
    s
}

/// Un argument de la clé `Exec` d'un fichier `.desktop` (spécification Desktop Entry,
/// « The Exec key ») : guillemets si nécessaire, `"` `` ` `` `$` `\` échappés, `%` doublé,
/// puis échappement des chaînes du fichier (`\` → `\\`).
pub fn desktop_exec_arg(arg: &str) -> String {
    const RESERVED: &[char] =
        &[' ', '\t', '\n', '"', '\'', '\\', '>', '<', '~', '|', '&', ';', '$', '*', '?', '#', '(', ')', '`', '='];
    let quoted = if arg.is_empty() || arg.contains(RESERVED) {
        let mut q = String::from("\"");
        for c in arg.chars() {
            if matches!(c, '"' | '`' | '$' | '\\') {
                q.push('\\');
            }
            q.push(c);
        }
        q.push('"');
        q
    } else {
        arg.to_string()
    };
    quoted.replace('%', "%%").replace('\\', "\\\\")
}

/// Fichier `.desktop` d'autostart XDG.
pub fn autostart_desktop_entry(name: &str, command: &[String], icon: &str) -> String {
    let exec: Vec<String> = command.iter().map(|a| desktop_exec_arg(a)).collect();
    format!(
        "[Desktop Entry]\nType=Application\nName={name}\nExec={}\nIcon={icon}\nTerminal=false\nNoDisplay=false\nX-GNOME-Autostart-enabled=true\nX-GNOME-Autostart-Delay=2\n",
        exec.join(" ")
    )
}

/// Lecture d'un fichier d'autostart : `Some(true)` actif, `Some(false)` désactivé
/// (`Hidden=true` ou `X-GNOME-Autostart-enabled=false`).
pub fn parse_autostart_entry(content: &str) -> Option<bool> {
    if !content.lines().any(|l| l.trim() == "[Desktop Entry]") {
        return None;
    }
    let mut enabled = true;
    for line in content.lines() {
        let Some((k, v)) = line.split_once('=') else { continue };
        match (k.trim(), v.trim()) {
            ("Hidden", "true") | ("X-GNOME-Autostart-enabled", "false") => enabled = false,
            _ => {}
        }
    }
    Some(enabled)
}

/// Un argument de ligne de commande Windows (règles de `CommandLineToArgvW`).
pub fn windows_quote_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.contains([' ', '\t', '\n', '\u{b}', '"']) {
        return arg.to_string();
    }
    let mut out = String::from("\"");
    let mut backslashes = 0;
    for c in arg.chars() {
        match c {
            '\\' => backslashes += 1,
            '"' => {
                out.extend(std::iter::repeat_n('\\', backslashes * 2 + 1));
                out.push('"');
                backslashes = 0;
            }
            _ => {
                out.extend(std::iter::repeat_n('\\', backslashes));
                out.push(c);
                backslashes = 0;
            }
        }
    }
    out.extend(std::iter::repeat_n('\\', backslashes * 2));
    out.push('"');
    out
}

/// Commande de la clé `Run` : exécutable toujours entre guillemets.
pub fn windows_command_line(command: &[String]) -> String {
    let mut parts = Vec::with_capacity(command.len());
    if let Some((exe, args)) = command.split_first() {
        parts.push(format!("\"{exe}\""));
        parts.extend(args.iter().map(|a| windows_quote_arg(a)));
    }
    parts.join(" ")
}

/// Valeur binaire de `StartupApproved\Run` : premier octet pair = autorisé (02, 06), impair =
/// désactivé dans le Gestionnaire des tâches (03, 07).
pub fn startup_approved_enabled(value: &[u8]) -> bool {
    value.first().is_none_or(|b| b & 1 == 0)
}

#[cfg_attr(windows, allow(dead_code))]
fn write_file_atomic(path: &Path, content: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, content)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

#[cfg_attr(windows, allow(dead_code))]
fn remove_if_exists(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
        _ => Ok(()),
    }
}

// ---------------------------------------------------------------------------------------
// macOS
// ---------------------------------------------------------------------------------------

#[cfg(target_os = "macos")]
mod imp {
    use std::path::PathBuf;

    use objc2::runtime::AnyClass;
    use objc2_service_management::{SMAppService, SMAppServiceStatus};

    use super::*;

    fn sm_available() -> bool {
        crate::macos::is_bundled() && AnyClass::get(c"SMAppService").is_some()
    }

    fn agent_path(a: &Autostart) -> Result<PathBuf> {
        Ok(a.home()?.join("Library/LaunchAgents").join(format!("{}.login.plist", a.identity.app_id)))
    }

    fn agent_enabled(a: &Autostart) -> Result<bool> {
        Ok(agent_path(a)?.is_file())
    }

    pub(super) fn backend(a: &Autostart) -> AutostartBackend {
        if a.home.is_none() && sm_available() {
            AutostartBackend::SmAppService
        } else {
            AutostartBackend::LaunchAgent
        }
    }

    pub(super) fn status(a: &Autostart) -> Result<AutostartStatus> {
        if backend(a) == AutostartBackend::SmAppService {
            // SAFETY: méthodes de classe / d'instance sans précondition (macOS 13+, vérifié).
            let st = unsafe { SMAppService::mainAppService().status() };
            match st {
                SMAppServiceStatus::Enabled => return Ok(AutostartStatus::Enabled),
                SMAppServiceStatus::RequiresApproval => return Ok(AutostartStatus::RequiresApproval),
                _ => {}
            }
        }
        Ok(if agent_enabled(a)? { AutostartStatus::Enabled } else { AutostartStatus::Disabled })
    }

    pub(super) fn set(a: &Autostart, enabled: bool) -> Result<()> {
        let path = agent_path(a)?;
        if backend(a) == AutostartBackend::SmAppService {
            // SAFETY: voir `status`.
            let svc = unsafe { SMAppService::mainAppService() };
            let r = unsafe {
                if enabled {
                    svc.registerAndReturnError()
                } else {
                    svc.unregisterAndReturnError()
                }
            };
            match r {
                Ok(()) => {
                    // Une seule inscription : retirer l'ancien LaunchAgent éventuel.
                    return remove_if_exists(&path);
                }
                Err(e) if enabled => log::warn!("dowze-note-sys: SMAppService.register : {e:?} → LaunchAgent"),
                Err(_) => {} // désinscription d'un service non inscrit : rien à faire
            }
        }
        if enabled {
            let plist = launch_agent_plist(
                &format!("{}.login", a.identity.app_id),
                &a.command(),
                Some(&a.identity.app_id),
            );
            write_file_atomic(&path, &plist)
        } else {
            remove_if_exists(&path)
        }
    }

    pub(super) fn open_login_items() {
        if AnyClass::get(c"SMAppService").is_some() {
            // SAFETY: méthode de classe sans argument (macOS 13+).
            unsafe { SMAppService::openSystemSettingsLoginItems() };
        }
    }
}

// ---------------------------------------------------------------------------------------
// Windows
// ---------------------------------------------------------------------------------------

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::windows::reg;

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

    pub(super) fn backend(_a: &Autostart) -> AutostartBackend {
        AutostartBackend::RunKey
    }

    pub(super) fn status(a: &Autostart) -> Result<AutostartStatus> {
        if reg::get_string(RUN, &a.identity.name)?.is_none() {
            return Ok(AutostartStatus::Disabled);
        }
        Ok(match reg::get_binary(APPROVED, &a.identity.name)? {
            Some(v) if !startup_approved_enabled(&v) => AutostartStatus::DisabledBySystem,
            _ => AutostartStatus::Enabled,
        })
    }

    pub(super) fn set(a: &Autostart, enabled: bool) -> Result<()> {
        if enabled {
            reg::set_string(RUN, &a.identity.name, &windows_command_line(&a.command()))
        } else {
            reg::delete_value(RUN, &a.identity.name)
        }
    }
}

// ---------------------------------------------------------------------------------------
// Linux
// ---------------------------------------------------------------------------------------

#[cfg(all(unix, not(target_os = "macos")))]
mod imp {
    use std::collections::HashMap;
    use std::path::PathBuf;

    use zbus::zvariant::Value;

    use super::*;

    fn flatpak(a: &Autostart) -> bool {
        a.home.is_none() && std::env::var_os("FLATPAK_ID").is_some()
    }

    fn config_dir(a: &Autostart) -> Result<PathBuf> {
        if a.home.is_none() {
            if let Some(x) = std::env::var_os("XDG_CONFIG_HOME").filter(|x| !x.is_empty()) {
                return Ok(PathBuf::from(x));
            }
        }
        Ok(a.home()?.join(".config"))
    }

    fn entry_path(a: &Autostart) -> Result<PathBuf> {
        Ok(config_dir(a)?.join("autostart").join(format!("{}.desktop", a.identity.app_id)))
    }

    /// Sous Flatpak, l'hôte écrit le fichier hors du bac à sable : on mémorise le dernier
    /// choix accepté par le portail.
    fn portal_marker(a: &Autostart) -> Result<PathBuf> {
        Ok(config_dir(a)?.join("dowze-note").join("autostart-portal"))
    }

    pub(super) fn backend(a: &Autostart) -> AutostartBackend {
        if flatpak(a) {
            AutostartBackend::FlatpakPortal
        } else {
            AutostartBackend::XdgAutostart
        }
    }

    pub(super) fn status(a: &Autostart) -> Result<AutostartStatus> {
        if flatpak(a) {
            let on = std::fs::read_to_string(portal_marker(a)?).map(|s| s.trim() == "1").unwrap_or(false);
            return Ok(if on { AutostartStatus::Enabled } else { AutostartStatus::Disabled });
        }
        Ok(match std::fs::read_to_string(entry_path(a)?) {
            Ok(content) => match parse_autostart_entry(&content) {
                Some(true) => AutostartStatus::Enabled,
                Some(false) => AutostartStatus::DisabledBySystem,
                None => AutostartStatus::Disabled,
            },
            Err(_) => AutostartStatus::Disabled,
        })
    }

    pub(super) fn set(a: &Autostart, enabled: bool) -> Result<()> {
        if flatpak(a) {
            request_background(a, enabled)?;
            return write_file_atomic(&portal_marker(a)?, if enabled { "1\n" } else { "0\n" });
        }
        let path = entry_path(a)?;
        if enabled {
            write_file_atomic(&path, &autostart_desktop_entry(&a.identity.name, &a.command(), &a.identity.app_id))
        } else {
            remove_if_exists(&path)
        }
    }

    /// `org.freedesktop.portal.Background.RequestBackground` (réponse asynchrone non
    /// attendue : le portail peut demander l'accord de l'utilisateur).
    fn request_background(a: &Autostart, enabled: bool) -> Result<()> {
        let conn = zbus::blocking::Connection::session().map_err(Error::platform)?;
        // Dans le bac à sable, la commande est celle du manifeste (nom de l'exécutable).
        let exe = a.identity.exe.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_else(|| "dowze-note".into());
        let mut commandline = vec![exe];
        commandline.extend(a.args.iter().cloned());
        let mut opts: HashMap<&str, Value> = HashMap::new();
        opts.insert("reason", Value::from(format!("{} : ouverture à la connexion", a.identity.name)));
        opts.insert("autostart", Value::from(enabled));
        opts.insert("commandline", Value::from(commandline));
        opts.insert("dbus-activatable", Value::from(false));
        conn.call_method(
            Some("org.freedesktop.portal.Desktop"),
            "/org/freedesktop/portal/desktop",
            Some("org.freedesktop.portal.Background"),
            "RequestBackground",
            &("", opts),
        )
        .map_err(Error::platform)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plist_content() {
        let p = launch_agent_plist("ch.dowzenote.desktop.login", &["/A & B/dowze-note".into(), "--opened-at-login".into()], Some("ch.dowzenote.desktop"));
        assert!(p.contains("<string>/A &amp; B/dowze-note</string>"));
        assert!(p.contains("<key>RunAtLoad</key><true/>"));
        assert!(p.contains("<key>AssociatedBundleIdentifiers</key><array><string>ch.dowzenote.desktop</string></array>"));
        assert!(p.starts_with("<?xml") && p.ends_with("</plist>\n"));
    }

    #[test]
    fn desktop_exec_quoting() {
        assert_eq!(desktop_exec_arg("/usr/bin/dowze-note"), "/usr/bin/dowze-note");
        assert_eq!(desktop_exec_arg("/opt/Mon App/dowze-note"), "\"/opt/Mon App/dowze-note\"");
        assert_eq!(desktop_exec_arg("50%"), "50%%");
        // `$` et `\` : échappés dans les guillemets, puis `\` doublé par le format du fichier.
        assert_eq!(desktop_exec_arg("a$b"), "\"a\\\\$b\"");
        assert_eq!(desktop_exec_arg(""), "\"\"");
        let e = autostart_desktop_entry("Dowze Note", &["/x/DowzeNote.AppImage".into(), "--opened-at-login".into()], "ch.dowzenote.desktop");
        assert!(e.contains("Exec=/x/DowzeNote.AppImage --opened-at-login\n"));
        assert_eq!(parse_autostart_entry(&e), Some(true));
        assert_eq!(parse_autostart_entry(&(e.clone() + "Hidden=true\n")), Some(false));
        assert_eq!(parse_autostart_entry(&e.replace("enabled=true", "enabled=false")), Some(false));
        assert_eq!(parse_autostart_entry("garbage"), None);
    }

    #[test]
    fn windows_quoting() {
        assert_eq!(windows_quote_arg("--opened-at-login"), "--opened-at-login");
        assert_eq!(windows_quote_arg("a b"), "\"a b\"");
        assert_eq!(windows_quote_arg(r#"say "hi""#), r#""say \"hi\"""#);
        assert_eq!(windows_quote_arg(r"C:\dir with space\"), r#""C:\dir with space\\""#);
        assert_eq!(windows_quote_arg(""), "\"\"");
        assert_eq!(
            windows_command_line(&[r"C:\Users\moi\AppData\Local\Dowze Note\dowze-note.exe".into(), "--opened-at-login".into()]),
            r#""C:\Users\moi\AppData\Local\Dowze Note\dowze-note.exe" --opened-at-login"#
        );
        assert!(startup_approved_enabled(&[2, 0, 0, 0]));
        assert!(startup_approved_enabled(&[6]));
        assert!(!startup_approved_enabled(&[3, 0]));
        assert!(!startup_approved_enabled(&[7]));
        assert!(startup_approved_enabled(&[]));
    }

    /// Moyen fichier (LaunchAgent sous macOS, XDG sous Linux) dans un dossier temporaire.
    #[cfg(unix)]
    #[test]
    fn file_backend_roundtrip() {
        let home = std::env::temp_dir().join(format!("dowze-note-sys-autostart-{}", std::process::id()));
        let mut id = AppIdentity::dowze_note().with_app_id("ch.dowzenote.test-autostart");
        id.exe = "/Applications/DowzeNote.app/Contents/MacOS/dowze-note".into();
        let a = Autostart::new(&id).with_home(home.clone());
        assert!(matches!(a.backend(), AutostartBackend::LaunchAgent | AutostartBackend::XdgAutostart));
        assert_eq!(a.status().unwrap(), AutostartStatus::Disabled);
        assert_eq!(a.set(true).unwrap(), AutostartStatus::Enabled);
        assert!(a.is_enabled().unwrap());
        assert_eq!(a.set(false).unwrap(), AutostartStatus::Disabled);
        assert_eq!(a.set(false).unwrap(), AutostartStatus::Disabled);
        std::fs::remove_dir_all(&home).unwrap();
    }
}
