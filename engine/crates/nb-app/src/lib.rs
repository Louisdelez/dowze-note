//! # nb-app — cœur applicatif de Dowze Note
//!
//! Partie de l'application **indépendante de la plateforme**, utilisée par toutes les coquilles
//! (Slint sur ordinateur, DOM sur le Web ; UIKit piloté depuis Rust plus tard) :
//!
//! * [`ui_state`] : exclusivités (une modale, un popover + un enfant, un panneau latéral) ;
//! * [`toolbox`] : boîte à outils personnalisable et persistée, règles de style, plateau ;
//! * [`zoom`] : règles du zoom (10–500 % relatifs à la largeur ajustée) ;
//! * [`prefs`] : préférences persistées (récents bornés, vue, tri, réglages de l'éditeur) ;
//! * [`library`] : contrôleur de la bibliothèque sur [`store::LibraryStore`] ;
//! * [`editor`] : contrôleur de l'éditeur (entrées → `nb-ink` → ops `nb-model`) ;
//! * [`canvas`] (fonction `canvas`) : synchronise `nb-render` avec la note ;
//! * [`engines`] : traits étroits `TextEngine` et `PdfEngine` (implémentations simples en
//!   attendant `nb-text` et `nb-pdf`) ;
//! * [`images`] : blocs image (décodage, insertion) ;
//! * [`ntb`] : import / export `.ntb` (et `.note` avec la fonction `legacy-note`) ;
//! * [`search`] : recherche de la bibliothèque (extraits) et dans la note (`nb-search`) ;
//! * [`sync`] : synchronisation (`nb-sync`), désactivée tant qu'aucun serveur n'est réglé ;
//! * [`study`] : cartes d'étude (paquets, révision espacée, import / export) ;
//! * [`formats`] : Markdown / RTF / texte, images de pages, images en pages, archive ;
//! * `recognize` (fonction `recognize`) : Convertir → Texte / Maths, langue, indexation de
//!   l'écriture (`nb-recognize`) ; `graph` (fonction `plot`) : graphes de fonctions (`nb-plot`) ;
//! * [`audio`] : enregistrement, lecture, relecture synchronisée, montage (`nb-audio`) ;
//! * `learn` (fonction `learn`) : synthèse, quiz, fiches, « Compléter mes notes », chat, quotas,
//!   consentement MCP, import YouTube, conversion Office par le serveur ;
//! * [`api`] : surface « données simples + commandes + rappels » des coquilles.
//!
//! Compile pour `wasm32-unknown-unknown` (stockage mono-fil [`store::local`], vignettes par
//! relecture asynchrone, fonds PDF par tuiles pompées par la coquille).

pub mod api;
pub mod audio;
#[cfg(feature = "billing")]
pub mod billing;
#[cfg(feature = "calendar")]
pub mod calendar;
#[cfg(feature = "canvas")]
pub mod canvas;
pub mod colors;
pub mod commands;
pub mod crop;
pub mod editor;
pub mod engines;
pub mod formats;
#[cfg(feature = "plot")]
pub mod graph;
pub mod i18n;
pub mod ime;
pub mod net;
#[cfg(feature = "pdf")]
pub mod image_export;
pub mod images;
#[cfg(feature = "learn")]
pub mod learn;
pub mod library;
pub mod ntb;
#[cfg(feature = "pdf")]
pub mod pdf;
pub mod prefs;
#[cfg(feature = "recognize")]
pub mod recognize;
#[cfg(feature = "recognize")]
pub mod recognize_models;
#[cfg(all(feature = "recognize", not(target_arch = "wasm32")))]
pub mod recognize_worker;
pub mod search;
pub mod stickers;
pub mod store;
pub mod study;
pub mod sync;
pub mod tabs;
pub mod templates;
#[cfg(feature = "text")]
pub mod fonts;
#[cfg(feature = "text")]
pub mod text;
#[cfg(feature = "text")]
pub mod text_edit;
pub mod toolbox;
#[cfg(feature = "transcribe")]
pub mod transcribe;
pub mod types;
pub mod ui_state;
pub mod vectorize;
pub mod zoom;

/// Fonctions disponibles dans cette construction (les coquilles grisent ce qui manque).
pub mod features {
    /// Transcription de l'audio (fonction `transcribe`).
    pub const TRANSCRIBE: bool = cfg!(feature = "transcribe");
    /// Reconnaissance de l'écriture, OCR, maths, graphes (fonction `recognize`).
    pub const RECOGNIZE: bool = cfg!(feature = "recognize");
    /// Graphes de fonctions (fonction `plot`).
    pub const PLOT: bool = cfg!(feature = "plot");
    /// Formules LaTeX rendues (fonction `math`).
    pub const MATH: bool = cfg!(feature = "math");
    /// Audio (fonction `audio`).
    pub const AUDIO: bool = cfg!(feature = "audio");
    /// Calendrier et réunions (fonction `calendar`).
    pub const CALENDAR: bool = cfg!(feature = "calendar");
    /// Abonnements, droits et configuration gérée (fonction `billing`).
    pub const BILLING: bool = cfg!(feature = "billing");
    /// Learn et IA par le serveur (fonction `learn`).
    pub const LEARN: bool = cfg!(feature = "learn");
    /// Polices incluses dans le binaire (fonction `embedded-fonts`) ; sinon la coquille les
    /// charge (voir [`crate::fonts`]).
    pub const EMBEDDED_FONTS: bool = cfg!(feature = "embedded-fonts");

    /// Noms des fonctions actives parmi celles que les coquilles interrogent.
    pub fn list() -> Vec<&'static str> {
        [("transcribe", TRANSCRIBE), ("recognize", RECOGNIZE), ("math", MATH), ("audio", AUDIO), ("learn", LEARN)].into_iter().filter(|(_, on)| *on).map(|(n, _)| n).collect()
    }
}

pub use editor::EditorController;
pub use library::LibraryController;

/// Horloge murale (ms depuis l'époque Unix), utilisable aussi en wasm.
pub fn now_ms() -> i64 {
    web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}
