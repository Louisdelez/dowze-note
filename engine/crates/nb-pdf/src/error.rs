//! Erreurs du crate.

use core::fmt;

/// Erreur PDF.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PdfError {
    /// Le document est protégé : un mot de passe est requis (ou celui donné est faux).
    PasswordRequired,
    /// L'utilisateur a renoncé à saisir le mot de passe.
    Cancelled,
    /// Fichier illisible (`errorLoadingPDF`).
    Invalid(String),
    /// Page hors limites.
    PageOutOfRange(usize),
    /// Moteur indisponible (bibliothèque pdfium absente, fonction non compilée…).
    BackendUnavailable(String),
    /// Erreur pendant le rendu.
    Render(String),
    /// Erreur pendant l'export.
    Export(String),
    /// Asset introuvable.
    MissingAsset(String),
    /// Conversion Office impossible.
    Conversion(String),
}

impl fmt::Display for PdfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PdfError::PasswordRequired => write!(f, "mot de passe requis"),
            PdfError::Cancelled => write!(f, "opération annulée"),
            PdfError::Invalid(m) => write!(f, "PDF illisible : {m}"),
            PdfError::PageOutOfRange(i) => write!(f, "page {i} hors limites"),
            PdfError::BackendUnavailable(m) => write!(f, "moteur PDF indisponible : {m}"),
            PdfError::Render(m) => write!(f, "erreur de rendu : {m}"),
            PdfError::Export(m) => write!(f, "erreur d'export : {m}"),
            PdfError::MissingAsset(m) => write!(f, "asset manquant : {m}"),
            PdfError::Conversion(m) => write!(f, "conversion impossible : {m}"),
        }
    }
}

impl std::error::Error for PdfError {}
