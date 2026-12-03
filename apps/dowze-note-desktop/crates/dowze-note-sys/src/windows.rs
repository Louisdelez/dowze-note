//! Windows : inscription du schéma `dowze-note://` et de l'extension `.ntb` pour l'utilisateur
//! courant (HKCU, sans droits administrateur), et petites fonctions de registre.
//!
//! Velopack n'inscrit ni protocole ni association de fichiers : l'app appelle
//! [`register_url_scheme`] au démarrage (comme l'original, qui le fait à chaque lancement
//! d'une build installée) et [`unregister`] depuis le crochet de désinstallation.
//! Les paquets MSIX (Microsoft Store) déclarent protocole et type de fichier dans
//! `AppxManifest.xml` (`packaging/windows/AppxManifest.xml`) : ne pas appeler ces fonctions
//! dans ce cas.

use crate::{AppIdentity, Result};

/// Inscrit `<scheme>://` → `"exe" "%1"` dans `HKCU\Software\Classes`.
pub fn register_url_scheme(identity: &AppIdentity) -> Result<()> {
    let exe = identity.exe.to_string_lossy();
    let base = format!(r"Software\Classes\{}", identity.url_scheme);
    reg::set_string(&base, "", &format!("URL:{}", identity.name))?;
    reg::set_string(&base, "URL Protocol", "")?;
    reg::set_string(&format!(r"{base}\DefaultIcon"), "", &format!("\"{exe}\",0"))?;
    reg::set_string(&format!(r"{base}\shell\open\command"), "", &format!("\"{exe}\" \"%1\""))?;
    Ok(())
}

/// Associe `.ntb` à Dowze Note (ProgID `<Nom>.ntb`) et ajoute Dowze Note à « Ouvrir avec » des PDF.
pub fn register_file_types(identity: &AppIdentity) -> Result<()> {
    let exe = identity.exe.to_string_lossy();
    let progid = format!("{}.ntb", prog_prefix(identity));
    let open = format!("\"{exe}\" \"%1\"");
    reg::set_string(r"Software\Classes\.ntb", "", &progid)?;
    reg::set_string(&format!(r"Software\Classes\{progid}"), "", &format!("Note {}", identity.name))?;
    reg::set_string(&format!(r"Software\Classes\{progid}\DefaultIcon"), "", &format!("\"{exe}\",0"))?;
    reg::set_string(&format!(r"Software\Classes\{progid}\shell\open\command"), "", &open)?;
    reg::set_string(r"Software\Classes\.pdf\OpenWithProgids", &format!("{}.pdf", prog_prefix(identity)), "")?;
    reg::set_string(&format!(r"Software\Classes\{}.pdf\shell\open\command", prog_prefix(identity)), "", &open)?;
    notify_assoc_changed();
    Ok(())
}

/// Retire schéma et associations (désinstallation).
pub fn unregister(identity: &AppIdentity) -> Result<()> {
    reg::delete_tree(&format!(r"Software\Classes\{}", identity.url_scheme))?;
    reg::delete_tree(&format!(r"Software\Classes\{}.ntb", prog_prefix(identity)))?;
    reg::delete_tree(&format!(r"Software\Classes\{}.pdf", prog_prefix(identity)))?;
    reg::delete_value(r"Software\Classes\.pdf\OpenWithProgids", &format!("{}.pdf", prog_prefix(identity)))?;
    if reg::get_string(r"Software\Classes\.ntb", "")?.as_deref() == Some(&format!("{}.ntb", prog_prefix(identity))) {
        reg::delete_tree(r"Software\Classes\.ntb")?;
    }
    notify_assoc_changed();
    Ok(())
}

fn notify_assoc_changed() {
    use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
    // SAFETY: notification sans pointeurs.
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };
}

/// Accès minimal à `HKEY_CURRENT_USER`.
pub(crate) mod reg {
    use std::ffi::c_void;

    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW, RegSetValueExW, HKEY,
        HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ,
    };

    use crate::{Error, Result};

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn check(rc: u32, what: &str) -> Result<()> {
        if rc == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(Error::Platform(format!("{what} : erreur Win32 {rc}")))
        }
    }

    fn get_raw(subkey: &str, name: &str, flags: u32) -> Result<Option<Vec<u8>>> {
        let (k, n) = (wide(subkey), wide(name));
        let mut size: u32 = 0;
        // SAFETY: chaînes terminées par 0 ; premier appel pour la taille.
        let rc = unsafe {
            RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), flags, std::ptr::null_mut(), std::ptr::null_mut(), &mut size)
        };
        if rc == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        check(rc, "RegGetValueW")?;
        let mut buf = vec![0u8; size as usize];
        // SAFETY: tampon de `size` octets.
        let rc = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                k.as_ptr(),
                n.as_ptr(),
                flags,
                std::ptr::null_mut(),
                buf.as_mut_ptr() as *mut c_void,
                &mut size,
            )
        };
        if rc == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        check(rc, "RegGetValueW")?;
        buf.truncate(size as usize);
        Ok(Some(buf))
    }

    /// Valeur REG_SZ (`name` vide = valeur par défaut).
    pub fn get_string(subkey: &str, name: &str) -> Result<Option<String>> {
        Ok(get_raw(subkey, name, RRF_RT_REG_SZ)?.map(|b| {
            let units: Vec<u16> = b.as_chunks::<2>().0.iter().map(|&c| u16::from_le_bytes(c)).collect();
            String::from_utf16_lossy(&units).trim_end_matches('\0').to_string()
        }))
    }

    /// Valeur REG_BINARY.
    pub fn get_binary(subkey: &str, name: &str) -> Result<Option<Vec<u8>>> {
        get_raw(subkey, name, RRF_RT_REG_BINARY)
    }

    /// Écrit une valeur REG_SZ (clé créée au besoin).
    pub fn set_string(subkey: &str, name: &str, value: &str) -> Result<()> {
        let (k, n, v) = (wide(subkey), wide(name), wide(value));
        let mut key: HKEY = std::ptr::null_mut();
        // SAFETY: chaînes terminées par 0, pointeur de sortie valide.
        let rc = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                k.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                std::ptr::null(),
                &mut key,
                std::ptr::null_mut(),
            )
        };
        check(rc, "RegCreateKeyExW")?;
        // SAFETY: clé ouverte ci-dessus ; données UTF-16 terminées par 0.
        let rc = unsafe {
            RegSetValueExW(key, n.as_ptr(), 0, REG_SZ, v.as_ptr() as *const u8, (v.len() * 2) as u32)
        };
        // SAFETY: clé ouverte ci-dessus.
        unsafe { RegCloseKey(key) };
        check(rc, "RegSetValueExW")
    }

    /// Supprime une valeur (absente : succès).
    pub fn delete_value(subkey: &str, name: &str) -> Result<()> {
        let (k, n) = (wide(subkey), wide(name));
        // SAFETY: chaînes terminées par 0.
        let rc = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr()) };
        if rc == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        check(rc, "RegDeleteKeyValueW")
    }

    /// Supprime une clé et ses sous-clés (absente : succès).
    pub fn delete_tree(subkey: &str) -> Result<()> {
        let k = wide(subkey);
        // SAFETY: chaîne terminée par 0.
        let rc = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, k.as_ptr()) };
        if rc == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        check(rc, "RegDeleteTreeW")
    }
}

/// Préfixe des ProgID (`<Préfixe>.ntb`) : le nom de l'application sans espace, un ProgID
/// n'en acceptant pas.
fn prog_prefix(identity: &AppIdentity) -> String {
    identity.name.replace(' ', "")
}
