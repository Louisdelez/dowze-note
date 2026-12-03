//! # dowze-note-import
//!
//! Import de contenus dans Dowze Note :
//! - PDF → pages annotables (rastérisation 100 % Rust via `hayro`) ;
//! - images (PNG, JPEG, GIF, WebP) → éléments image ;
//! - archives `.note` / `.nbn` de Notability (voir `notability`) et format
//!   récent `.ntb` (voir `ntb`).

pub mod image;
pub mod notability;
pub mod ntb;
pub mod pdf;

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("PDF illisible : {0}")]
    Pdf(String),
    #[error("archive illisible : {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("plist illisible : {0}")]
    Plist(#[from] plist::Error),
    #[error("E/S : {0}")]
    Io(#[from] std::io::Error),
    #[error("format non pris en charge : {0}")]
    Unsupported(String),
}

pub type Result<T> = std::result::Result<T, ImportError>;

/// Détecte le type d'un fichier d'après ses premiers octets et son nom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Pdf,
    Image,
    DowzeNoteArchive,
    /// `.note` ou `.nbn` zippé (paquet contenant `Session.plist`).
    NotabilityNote,
    /// `.ntb` (ZIP plat contenant `noteBundle`).
    NotabilityNtb,
    Unknown,
}

pub fn detect(name: &str, bytes: &[u8]) -> FileKind {
    let lower = name.to_lowercase();
    if bytes.starts_with(b"%PDF") || lower.ends_with(".pdf") {
        FileKind::Pdf
    } else if image::mime_of(bytes).is_some() {
        FileKind::Image
    } else if lower.ends_with(".dowzenote") || lower.ends_with(".dowzenotelib") {
        FileKind::DowzeNoteArchive
    } else if lower.ends_with(".ntb") {
        FileKind::NotabilityNtb
    } else if lower.ends_with(".note") || lower.ends_with(".nbn") {
        FileKind::NotabilityNote
    } else if bytes.starts_with(b"PK") {
        // Zip sans extension connue : Dowze Note, puis .ntb, puis .note.
        let names: Vec<String> = zip::ZipArchive::new(std::io::Cursor::new(bytes))
            .map(|z| z.file_names().map(|s| s.to_string()).collect())
            .unwrap_or_default();
        if names.iter().any(|n| n == "note.json" || n == "library.json") {
            FileKind::DowzeNoteArchive
        } else if names.iter().any(|n| n == "noteBundle") {
            FileKind::NotabilityNtb
        } else {
            FileKind::NotabilityNote
        }
    } else {
        FileKind::Unknown
    }
}

/// Importe un fichier Notability quel que soit son format : le contenu du ZIP
/// prime sur l'extension (`noteBundle` → `.ntb`, sinon `.note` / `.nbn`).
/// `name` sert de titre de repli.
pub fn import_any_notability(name: &str, bytes: &[u8], now: i64) -> Result<dowze_note_core::Note> {
    let is_ntb = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map(|z| z.file_names().any(|n| n == "noteBundle"))
        .unwrap_or(false);
    if is_ntb {
        ntb::import_ntb_named(Some(name), bytes, now)
    } else {
        notability::import_note_named(Some(name), bytes, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detect_notability_kinds() {
        assert_eq!(detect("a.ntb", b"PK"), FileKind::NotabilityNtb);
        assert_eq!(detect("a.note", b"PK"), FileKind::NotabilityNote);
        assert_eq!(detect("a.nbn", b"PK"), FileKind::NotabilityNote);
    }

    /// Contrôle visuel manuel : importe les exemples de
    /// `DOWZE_NOTE_NOTABILITY_SAMPLES`, exporte en PDF puis rastérise chaque page
    /// en PNG dans `DOWZE_NOTE_CHECK_OUT`.
    /// `cargo test -p dowze-note-import render_samples -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn render_samples_for_review() {
        let (Ok(dir), Ok(out)) = (std::env::var("DOWZE_NOTE_NOTABILITY_SAMPLES"), std::env::var("DOWZE_NOTE_CHECK_OUT")) else { return };
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let path = e.path();
            let ext = path.extension().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
            if ext != "note" && ext != "ntb" {
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            let note = import_any_notability(&name, &std::fs::read(&path).unwrap(), 0).unwrap();
            let pdf = dowze_note_core::export::note_to_pdf(&note);
            let stem = format!("{out}/{ext}");
            std::fs::write(format!("{stem}.pdf"), &pdf).unwrap();
            for (i, r) in pdf::render_pages(&pdf, 1.0, |_, _| {}).unwrap().iter().enumerate() {
                std::fs::write(format!("{stem}-p{}.png", i + 1), &r.png).unwrap();
            }
            println!("{name} : « {} », {} assets", note.title, note.assets.len());
            for (i, p) in note.pages.iter().enumerate() {
                let count = |f: fn(&dowze_note_core::Element) -> bool| p.elements.iter().filter(|e| f(e)).count();
                println!(
                    "  p{} {:?} {}x{} : {} traits, {} images, {} textes",
                    i + 1,
                    p.paper.size,
                    p.width(),
                    p.height(),
                    count(|e| matches!(e, dowze_note_core::Element::Stroke(_))),
                    count(|e| matches!(e, dowze_note_core::Element::Image(_))),
                    count(|e| matches!(e, dowze_note_core::Element::Text(_))),
                );
                for e in &p.elements {
                    if let dowze_note_core::Element::Image(im) = e {
                        let r = im.rect;
                        println!("    image ({:.1}, {:.1}) {:.1}x{:.1} rot {:.1}°", r.x, r.y, r.w, r.h, im.rotation);
                    }
                }
            }
        }
    }
}
