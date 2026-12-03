use std::path::{Path, PathBuf};

/// Argument ajouté à la ligne de commande quand l'OS lance Dowze Note à l'ouverture de session
/// (clé `Run`, fichier `.desktop`, LaunchAgent). L'app démarre alors sans fenêtre, icône
/// seule, et n'affiche pas de boîte d'erreur.
///
/// macOS avec SMAppService ne transmet pas d'argument : voir
/// [`crate::autostart`] pour la détection.
pub const OPENED_AT_LOGIN_ARG: &str = "--opened-at-login";

/// Identité de l'application, partagée par tous les services.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppIdentity {
    /// Identifiant inverse DNS : identifiant de paquet macOS (`CFBundleIdentifier`), AUMID
    /// Windows, nom du fichier `.desktop` Linux, nom de la socket d'instance unique.
    pub app_id: String,
    /// Nom affiché (« Dowze Note »).
    pub name: String,
    /// Schéma d'URL (`dowze-note` → `dowze-note://note/<id>`).
    pub url_scheme: String,
    /// Exécutable stable à relancer (ouverture de session, protocole) : voir
    /// [`stable_exe_path`].
    pub exe: PathBuf,
    /// GUID stable de l'icône Windows (la zone de notification mémorise la position choisie
    /// par l'utilisateur sous ce GUID).
    pub tray_guid: u128,
}

impl AppIdentity {
    /// Identité de production de Dowze Note (`ch.dowzenote.desktop`, comme
    /// `scripts/bundle-macos.sh`).
    pub fn dowze_note() -> Self {
        let exe = std::env::current_exe().map(|p| stable_exe_path(&p)).unwrap_or_default();
        AppIdentity {
            app_id: "ch.dowzenote.desktop".into(),
            name: "Dowze Note".into(),
            url_scheme: "dowze-note".into(),
            exe,
            // GUID propre à Dowze Note (généré pour ce projet).
            tray_guid: 0x6c1e_29a4_8f3b_4d0e_9b57_e2c4_a1d8_3f60,
        }
    }

    /// Copie avec un autre identifiant (tests, exemples, canal bêta installé à côté).
    pub fn with_app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = app_id.into();
        self
    }
}

/// Chemin stable de l'exécutable à inscrire dans l'OS (ouverture de session, protocole) :
///
/// * **AppImage** : `$APPIMAGE` (l'exécutable courant vit dans un montage temporaire
///   `/tmp/.mount_*` qui change à chaque lancement) ;
/// * **Velopack Windows** : `…\Dowze Note\current\dowze-note.exe` → lanceur `…\Dowze Note\dowze-note.exe` s'il
///   existe (il survit aux mises à jour) ;
/// * sinon le chemin donné.
pub fn stable_exe_path(current: &Path) -> PathBuf {
    if let Some(appimage) = std::env::var_os("APPIMAGE") {
        let p = PathBuf::from(appimage);
        if p.is_file() {
            return p;
        }
    }
    velopack_stub_path(current).unwrap_or_else(|| current.to_path_buf())
}

/// `root/current/<exe>` → `root/<exe>` si ce lanceur existe.
pub(crate) fn velopack_stub_path(current: &Path) -> Option<PathBuf> {
    let dir = current.parent()?;
    if dir.file_name()? != "current" {
        return None;
    }
    let stub = dir.parent()?.join(current.file_name()?);
    stub.is_file().then_some(stub)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn velopack_stub_found_only_when_present() {
        let root = std::env::temp_dir().join(format!("dowze-note-sys-stub-{}", std::process::id()));
        let current = root.join("current");
        std::fs::create_dir_all(&current).unwrap();
        let exe = current.join("dowze-note.exe");
        std::fs::write(&exe, b"").unwrap();
        assert_eq!(velopack_stub_path(&exe), None);
        std::fs::write(root.join("dowze-note.exe"), b"").unwrap();
        assert_eq!(velopack_stub_path(&exe), Some(root.join("dowze-note.exe")));
        assert_eq!(velopack_stub_path(&root.join("dowze-note.exe")), None);
        std::fs::remove_dir_all(&root).unwrap();
    }
}
