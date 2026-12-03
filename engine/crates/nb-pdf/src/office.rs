//! Office → PDF par LibreOffice sans interface (`soffice --headless --convert-to pdf`).
//!
//! Fonction `office`, **postes de travail seulement** (macOS, Windows, Linux) : sur iPad, Android
//! et le Web, la conversion est faite par le serveur (`docs/specs/api-serveur.md`, conversions
//! Office → PDF), avec le même LibreOffice. Le PDF obtenu s'importe ensuite comme n'importe quel
//! PDF ([`crate::import::prepare`]).
//!
//! Recherche de `soffice` : variable `DOWZE_NOTE_SOFFICE`, puis le `PATH` (`soffice`, `libreoffice`),
//! puis les emplacements d'installation habituels. Chaque conversion utilise un **profil
//! LibreOffice jetable** (`-env:UserInstallation`) : pas de conflit avec une instance ouverte par
//! l'utilisateur, pas d'état partagé entre conversions.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::PdfError;

/// Extensions converties.
pub const OFFICE_EXTENSIONS: &[&str] = &["doc", "docx", "odt", "rtf", "ppt", "pptx", "odp", "key", "xls", "xlsx", "ods", "csv", "pages", "txt"];

/// Vrai si le nom de fichier désigne un document Office convertible.
pub fn is_office_file(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| OFFICE_EXTENSIONS.iter().any(|x| x.eq_ignore_ascii_case(e)))
}

fn candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(p) = std::env::var_os("DOWZE_NOTE_SOFFICE") {
        out.push(PathBuf::from(p));
    }
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            for exe in ["soffice", "libreoffice", "soffice.exe"] {
                out.push(dir.join(exe));
            }
        }
    }
    out.push(PathBuf::from("/Applications/LibreOffice.app/Contents/MacOS/soffice"));
    out.push(PathBuf::from("/usr/bin/soffice"));
    out.push(PathBuf::from("/usr/lib/libreoffice/program/soffice"));
    out.push(PathBuf::from("/opt/libreoffice/program/soffice"));
    out.push(PathBuf::from("/snap/bin/libreoffice"));
    for pf in ["ProgramFiles", "ProgramFiles(x86)"] {
        if let Some(d) = std::env::var_os(pf) {
            out.push(PathBuf::from(d).join("LibreOffice/program/soffice.exe"));
        }
    }
    out
}

/// Chemin de `soffice`, s'il est installé.
pub fn soffice_path() -> Option<PathBuf> {
    candidates().into_iter().find(|p| p.is_file())
}

/// LibreOffice est-il disponible ?
pub fn is_available() -> bool {
    soffice_path().is_some()
}

fn unique_dir(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    std::env::temp_dir().join(format!("dowze-note-{tag}-{}-{nanos}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)))
}

/// URL `file://` d'un dossier (profil LibreOffice).
fn file_url(p: &Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/");
    if s.starts_with('/') {
        format!("file://{s}")
    } else {
        format!("file:///{s}")
    }
}

/// Convertit un fichier en PDF. `timeout` borne la durée (le processus est tué au-delà).
pub fn convert_file(input: &Path, timeout: Duration) -> Result<Vec<u8>, PdfError> {
    let soffice = soffice_path().ok_or_else(|| PdfError::Conversion("LibreOffice introuvable (soffice)".into()))?;
    let out_dir = unique_dir("pdf");
    let profile = unique_dir("lo-profile");
    std::fs::create_dir_all(&out_dir).map_err(|e| PdfError::Conversion(e.to_string()))?;
    let result = (|| {
        let mut child = Command::new(&soffice)
            .arg(format!("-env:UserInstallation={}", file_url(&profile)))
            .args(["--headless", "--norestore", "--nolockcheck", "--convert-to", "pdf", "--outdir"])
            .arg(&out_dir)
            .arg(input)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| PdfError::Conversion(format!("lancement de soffice : {e}")))?;
        let start = Instant::now();
        let status = loop {
            if let Some(s) = child.try_wait().map_err(|e| PdfError::Conversion(e.to_string()))? {
                break s;
            }
            if start.elapsed() > timeout {
                let _ = child.kill();
                let _ = child.wait();
                return Err(PdfError::Conversion(format!("délai dépassé ({timeout:?})")));
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        if !status.success() {
            let mut err = String::new();
            if let Some(mut e) = child.stderr.take() {
                use std::io::Read;
                let _ = e.read_to_string(&mut err);
            }
            return Err(PdfError::Conversion(format!("soffice a échoué ({status}) : {}", err.trim())));
        }
        let stem = input.file_stem().ok_or_else(|| PdfError::Conversion("nom de fichier".into()))?;
        let pdf = out_dir.join(Path::new(stem).with_extension("pdf"));
        std::fs::read(&pdf).map_err(|e| PdfError::Conversion(format!("PDF non produit : {e}")))
    })();
    let _ = std::fs::remove_dir_all(&out_dir);
    let _ = std::fs::remove_dir_all(&profile);
    result
}

/// Convertit des octets (nom de fichier pour l'extension) en PDF.
pub fn convert_bytes(bytes: &[u8], file_name: &str, timeout: Duration) -> Result<Vec<u8>, PdfError> {
    let dir = unique_dir("in");
    std::fs::create_dir_all(&dir).map_err(|e| PdfError::Conversion(e.to_string()))?;
    let name = Path::new(file_name).file_name().map(|n| n.to_owned()).unwrap_or_else(|| "document".into());
    let path = dir.join(name);
    let r = std::fs::write(&path, bytes).map_err(|e| PdfError::Conversion(e.to_string())).and_then(|_| convert_file(&path, timeout));
    let _ = std::fs::remove_dir_all(&dir);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions() {
        assert!(is_office_file("Cours.DOCX"));
        assert!(is_office_file("budget.xlsx"));
        assert!(!is_office_file("photo.png"));
        assert!(!is_office_file("sans_extension"));
    }

    #[test]
    fn convert_text_if_available() {
        match convert_bytes(b"Bonjour depuis LibreOffice\n", "essai.txt", Duration::from_secs(120)) {
            Ok(pdf) => assert!(pdf.starts_with(b"%PDF")),
            Err(PdfError::Conversion(m)) if !is_available() => assert!(m.contains("introuvable")),
            Err(e) => panic!("{e}"),
        }
    }
}
