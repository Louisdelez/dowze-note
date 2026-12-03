/// Erreur des services système.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Erreur d'entrée-sortie (fichiers, sockets).
    #[error("entrée-sortie : {0}")]
    Io(#[from] std::io::Error),
    /// Erreur renvoyée par une API de la plateforme.
    #[error("{0}")]
    Platform(String),
    /// Fonction absente sur cette plateforme ou dans ce contexte (app non empaquetée, etc.).
    #[error("non pris en charge : {0}")]
    Unsupported(String),
    /// Appel hors du fil principal alors que l'API l'exige (AppKit).
    #[error("doit être appelé sur le fil principal")]
    NotMainThread,
}

impl Error {
    pub(crate) fn platform(msg: impl std::fmt::Display) -> Self {
        Error::Platform(msg.to_string())
    }
}

/// Résultat des services système.
pub type Result<T> = std::result::Result<T, Error>;
