//! Formats d'export (feuille de partage) et d'import (sélecteur de documents, glisser-déposer,
//! « Ouvrir dans ») de la coquille iOS.

/// Export d'une note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Pdf,
    Ntb,
    Markdown,
    Rtf,
    Text,
    PngPages,
    JpegPages,
}

impl ExportKind {
    pub const ALL: [ExportKind; 7] = [ExportKind::Pdf, ExportKind::Ntb, ExportKind::Markdown, ExportKind::Rtf, ExportKind::Text, ExportKind::PngPages, ExportKind::JpegPages];

    pub fn label(self) -> &'static str {
        match self {
            ExportKind::Pdf => "PDF",
            ExportKind::Ntb => crate::l10n::tk("ios-export-note-encre-ntb"),
            ExportKind::Markdown => "Markdown",
            ExportKind::Rtf => crate::l10n::tk("ios-export-texte-enrichi-rtf"),
            ExportKind::Text => crate::l10n::tk("ios-export-texte-brut"),
            ExportKind::PngPages => crate::l10n::tk("ios-export-images-png-pages"),
            ExportKind::JpegPages => crate::l10n::tk("ios-export-images-jpeg-pages"),
        }
    }
    pub fn symbol(self) -> &'static str {
        match self {
            ExportKind::Pdf => "doc.richtext",
            ExportKind::Ntb => "doc.zipper",
            ExportKind::Markdown | ExportKind::Rtf | ExportKind::Text => "doc.plaintext",
            ExportKind::PngPages | ExportKind::JpegPages => "photo.on.rectangle",
        }
    }
    /// Format texte de `EditCommand::ExportText` (0 Markdown, 1 RTF, 2 texte brut).
    pub fn text_format(self) -> Option<u8> {
        match self {
            ExportKind::Markdown => Some(0),
            ExportKind::Rtf => Some(1),
            ExportKind::Text => Some(2),
            _ => None,
        }
    }
}

/// Import d'un fichier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportKind {
    /// Nouvelle note `.ntb`.
    Ntb,
    /// Nouvelle note depuis un PDF.
    Pdf,
    /// Image : nouvelle note (une page par image) ou insertion dans la note ouverte.
    Image,
    /// Cartes d'étude (TXT, CSV, `.apkg`) : paquet de la note ouverte.
    StudyDeck,
    /// Archive de bibliothèque (`.zip` produit par « Exporter la bibliothèque »).
    LibraryArchive,
    /// Ancienne note iOS `.note`.
    LegacyNote,
}

/// Type d'un fichier d'après son extension.
pub fn import_kind(name: &str) -> Option<ImportKind> {
    let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
    Some(match ext.as_str() {
        "ntb" => ImportKind::Ntb,
        "pdf" => ImportKind::Pdf,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "heic" | "heif" => ImportKind::Image,
        "apkg" | "csv" | "tsv" | "txt" => ImportKind::StudyDeck,
        "zip" => ImportKind::LibraryArchive,
        "note" => ImportKind::LegacyNote,
        _ => return None,
    })
}

/// UTI proposés par « Importer… » (les UTI `ch.dowzenote.*` sont déclarés dans l'Info.plist).
pub const IMPORT_UTIS: [&str; 9] = ["ch.dowzenote.ntb", "com.adobe.pdf", "public.image", "public.plain-text", "public.comma-separated-values-text", "ch.dowzenote.apkg", "public.zip-archive", "ch.dowzenote.legacy-note", "public.tab-separated-values-text"];

/// Nom de fichier sans caractères refusés par Fichiers.
pub fn safe_file_name(name: &str) -> String {
    let t: String = name.chars().map(|c| if matches!(c, '/' | ':' | '\\' | '\0') { '-' } else { c }).collect();
    let t = t.trim();
    if t.is_empty() {
        "Note".to_owned()
    } else {
        t.chars().take(120).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        assert_eq!(import_kind("Cours.NTB"), Some(ImportKind::Ntb));
        assert_eq!(import_kind("photo.HEIC"), Some(ImportKind::Image));
        assert_eq!(import_kind("deck.apkg"), Some(ImportKind::StudyDeck));
        assert_eq!(import_kind("Bibliothèque DowzeNote.zip"), Some(ImportKind::LibraryArchive));
        assert_eq!(import_kind("sans-extension"), None);
        assert_eq!(ExportKind::Rtf.text_format(), Some(1));
        assert_eq!(ExportKind::Pdf.text_format(), None);
        assert_eq!(safe_file_name(" a/b:c "), "a-b-c");
        assert_eq!(safe_file_name("  "), "Note");
    }
}
