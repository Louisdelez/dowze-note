//! Services du système : impression, ouverture dans la visionneuse, affichage dans le
//! gestionnaire de fichiers, fuseau horaire local.
//!
//! * Impression : macOS — panneau d'impression natif sur un `PDFDocument` (PDFKit) ; Windows —
//!   verbe « print » du shell sur un PDF temporaire (repli : « open ») ; Linux — le PDF est ouvert
//!   dans la visionneuse par défaut (`xdg-open`), d'où l'on imprime.

use std::path::{Path, PathBuf};

use crate::window::{tr, tr1, tr2};

/// Autorisation du micro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicPermission {
    Granted,
    Denied,
    /// Pas encore demandée (macOS : le système posera la question).
    Undetermined,
}

/// État de l'autorisation du micro.
#[cfg(target_os = "macos")]
pub fn mic_permission() -> MicPermission {
    use objc2_av_foundation::{AVAuthorizationStatus, AVCaptureDevice, AVMediaTypeAudio};
    // SAFETY : constante d'AVFoundation lue une fois ; appel de classe sans effet de bord.
    let Some(media) = (unsafe { AVMediaTypeAudio }) else { return MicPermission::Granted };
    match unsafe { AVCaptureDevice::authorizationStatusForMediaType(media) } {
        AVAuthorizationStatus::Authorized => MicPermission::Granted,
        AVAuthorizationStatus::NotDetermined => MicPermission::Undetermined,
        _ => MicPermission::Denied,
    }
}

/// État de l'autorisation du micro (le système la gère à l'ouverture du flux).
#[cfg(not(target_os = "macos"))]
pub fn mic_permission() -> MicPermission {
    MicPermission::Granted
}

/// Demande l'accès au micro **sans bloquer** : `done(accordé)` est appelé plus tard sur un fil
/// quelconque (macOS : file de répartition d'AVFoundation). Ouvrir un flux cpal avant la réponse
/// bloquerait le fil principal sur la question du système.
#[cfg(target_os = "macos")]
pub fn request_mic_permission(done: impl Fn(bool) + Send + Sync + 'static) {
    use objc2::runtime::Bool;
    use objc2_av_foundation::{AVCaptureDevice, AVMediaTypeAudio};
    let Some(media) = (unsafe { AVMediaTypeAudio }) else {
        done(true);
        return;
    };
    let block = block2::RcBlock::new(move |granted: Bool| done(granted.as_bool()));
    // SAFETY : le bloc est copié par AVFoundation ; il ne capture que des valeurs `Send`.
    unsafe { AVCaptureDevice::requestAccessForMediaType_completionHandler(media, &block) };
}

/// Demande l'accès au micro (accordé d'office hors macOS).
#[cfg(not(target_os = "macos"))]
pub fn request_mic_permission(done: impl Fn(bool) + Send + Sync + 'static) {
    done(true);
}

/// Écrit `bytes` dans un fichier temporaire `<titre>.pdf` (dossier temporaire de Dowze Note).
pub fn temp_pdf(bytes: &[u8], title: &str) -> Result<PathBuf, String> {
    let dir = std::env::temp_dir().join("Dowze Note");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let safe: String = title.chars().map(|c| if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.') { c } else { '-' }).collect();
    let safe = safe.trim();
    let path = dir.join(format!("{}.pdf", if safe.is_empty() { "Dowze Note" } else { safe }));
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Imprime un PDF avec le dialogue du système (voir l'en-tête du module).
#[cfg(target_os = "macos")]
pub fn print_pdf(bytes: &[u8], title: &str) -> Result<(), String> {
    use objc2::AnyThread;
    use objc2_app_kit::NSPrintInfo;
    use objc2_foundation::{NSData, NSString};
    use objc2_pdf_kit::{PDFDocument, PDFPrintScalingMode};

    let Some(mtm) = objc2::MainThreadMarker::new() else {
        return open_for_printing(bytes, title);
    };
    let data = NSData::with_bytes(bytes);
    // SAFETY : `data` est un PDF en mémoire ; PDFKit le copie. Appels sur le fil principal.
    let doc = unsafe { PDFDocument::initWithData(PDFDocument::alloc(), &data) }.ok_or_else(|| tr("desktop-platform-pdf-illisible-impression"))?;
    let info = NSPrintInfo::sharedPrintInfo();
    let op = unsafe { doc.printOperationForPrintInfo_scalingMode_autoRotate(Some(&info), PDFPrintScalingMode::PageScaleDownToFit, true, mtm) };
    let Some(op) = op else {
        return open_for_printing(bytes, title);
    };
    op.setJobTitle(Some(&NSString::from_str(title)));
    op.setShowsPrintPanel(true);
    op.setShowsProgressPanel(true);
    // Panneau modal (boucle d'événements imbriquée) ; `false` = annulé ou échec, sans erreur à
    // afficher.
    let _ = op.runOperation();
    Ok(())
}

/// Imprime un PDF avec le dialogue du système (voir l'en-tête du module).
#[cfg(windows)]
pub fn print_pdf(bytes: &[u8], title: &str) -> Result<(), String> {
    let path = temp_pdf(bytes, title)?;
    if shell_execute(&path, "print") || shell_execute(&path, "open") {
        Ok(())
    } else {
        Err(tr("desktop-platform-aucune-application-ne-sait-imprimer"))
    }
}

/// Imprime un PDF avec le dialogue du système (voir l'en-tête du module).
#[cfg(not(any(target_os = "macos", windows)))]
pub fn print_pdf(bytes: &[u8], title: &str) -> Result<(), String> {
    open_for_printing(bytes, title)
}

/// Repli : PDF temporaire ouvert dans la visionneuse du système (on imprime depuis celle-ci).
#[cfg_attr(windows, allow(dead_code))]
fn open_for_printing(bytes: &[u8], title: &str) -> Result<(), String> {
    let path = temp_pdf(bytes, title)?;
    open_in_viewer(&path)
}

/// Ouvre un fichier dans l'application par défaut du système.
pub fn open_in_viewer(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(path).status();
    #[cfg(windows)]
    let r: std::io::Result<std::process::ExitStatus> = if shell_execute(path, "open") { return Ok(()) } else { Err(std::io::Error::other("ShellExecuteW")) };
    #[cfg(not(any(target_os = "macos", windows)))]
    let r = std::process::Command::new("xdg-open").arg(path).status();
    match r {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(tr2("desktop-platform-ouverture-code", path.display(), s)),
        Err(e) => Err(tr2("desktop-platform-ouverture", path.display(), e)),
    }
}

/// Ouvre un lien (http, https, mailto) dans l'application par défaut ; les autres schémas sont
/// refusés (un lien de note ne doit pas lancer de programme).
pub fn open_url(url: &str) -> Result<(), String> {
    let lower = url.trim().to_ascii_lowercase();
    if !(lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")) {
        return Err(tr1("desktop-platform-lien-non-ouvert-schema-non", url));
    }
    open_in_viewer(Path::new(url.trim()))
}

/// Montre un fichier dans le gestionnaire de fichiers (Finder, Explorateur ; dossier parent
/// ailleurs).
pub fn reveal(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg("-R").arg(path).status();
    #[cfg(windows)]
    let r = std::process::Command::new("explorer").arg(format!("/select,{}", path.display())).status();
    #[cfg(not(any(target_os = "macos", windows)))]
    let r = std::process::Command::new("xdg-open").arg(path.parent().unwrap_or(path)).status();
    // L'Explorateur renvoie un code non nul même en cas de succès : seule l'erreur de lancement compte.
    r.map(|_| ()).map_err(|e| tr2("desktop-platform-affichage", path.display(), e))
}

#[cfg(windows)]
fn shell_execute(path: &Path, verb: &str) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (file, op) = (wide(path.as_os_str()), wide(std::ffi::OsStr::new(verb)));
    // SAFETY : chaînes UTF-16 terminées par zéro, vivantes pendant l'appel.
    let h = unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), file.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
    // Succès si la valeur renvoyée est > 32 (convention de ShellExecute).
    h as isize > 32
}

/// Nom IANA du fuseau de l'appareil (« Europe/Paris ») : `TZ`, sinon le lien `/etc/localtime`
/// (macOS, Linux), sinon le nom Windows converti ; `UTC` à défaut.
pub fn local_tz_name() -> String {
    if let Ok(tz) = std::env::var("TZ") {
        let tz = tz.trim_start_matches(':').trim();
        if tz.contains('/') {
            return tz.to_string();
        }
    }
    #[cfg(unix)]
    if let Ok(p) = std::fs::read_link("/etc/localtime") {
        let s = p.to_string_lossy();
        if let Some(i) = s.find("zoneinfo/") {
            return s[i + "zoneinfo/".len()..].to_string();
        }
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Time::{GetDynamicTimeZoneInformation, DYNAMIC_TIME_ZONE_INFORMATION};
        // SAFETY : tampon local valide.
        let mut tz: DYNAMIC_TIME_ZONE_INFORMATION = unsafe { std::mem::zeroed() };
        unsafe { GetDynamicTimeZoneInformation(&mut tz) };
        let key: Vec<u16> = tz.TimeZoneKeyName.iter().copied().take_while(|c| *c != 0).collect();
        if let Some(iana) = nb_app::calendar::nb_calendar::time::windows_zone(&String::from_utf16_lossy(&key)) {
            return iana.to_string();
        }
    }
    "UTC".to_string()
}

/// Décalage du fuseau horaire local par rapport à UTC, en minutes (heure d'été comprise).
#[cfg(unix)]
pub fn local_utc_offset_minutes() -> i32 {
    // SAFETY : `localtime_r` remplit `tm` (réentrant) à partir d'un `time_t` valide.
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return 0;
        }
        (tm.tm_gmtoff / 60) as i32
    }
}

/// Décalage du fuseau horaire local par rapport à UTC, en minutes (heure d'été comprise).
#[cfg(windows)]
pub fn local_utc_offset_minutes() -> i32 {
    use windows_sys::Win32::System::Time::{GetTimeZoneInformation, TIME_ZONE_INFORMATION};
    // SAFETY : tampon local valide.
    let mut tz: TIME_ZONE_INFORMATION = unsafe { std::mem::zeroed() };
    let id = unsafe { GetTimeZoneInformation(&mut tz) };
    // UTC = local + biais ; TIME_ZONE_ID_DAYLIGHT = 2 (heure d'été en cours).
    let bias = match id {
        2 => tz.Bias + tz.DaylightBias,
        u32::MAX => return 0,
        _ => tz.Bias + tz.StandardBias,
    };
    -bias
}

/// Décalage du fuseau horaire local par rapport à UTC, en minutes (heure d'été comprise).
#[cfg(not(any(unix, windows)))]
pub fn local_utc_offset_minutes() -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offset_is_plausible() {
        let m = local_utc_offset_minutes();
        assert!((-14 * 60..=14 * 60).contains(&m), "{m}");
    }

    #[test]
    fn temp_pdf_sanitises_title() {
        let p = temp_pdf(b"%PDF-1.4\n", "Cours / chimie : test").unwrap();
        assert_eq!(p.file_name().unwrap().to_str().unwrap(), "Cours - chimie - test.pdf");
        assert_eq!(std::fs::read(&p).unwrap(), b"%PDF-1.4\n");
        let _ = std::fs::remove_file(p);
    }
}
