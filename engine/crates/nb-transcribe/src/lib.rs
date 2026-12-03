//! # nb-transcribe — transcription des enregistrements de Dowze Note
//!
//! * [`transcript`] : transcription (segments, mots horodatés), JSON ;
//! * [`lang`] : les 100 langues de whisper, réglage `auto` ;
//! * [`models`] : catalogue des modèles ggml (taille, SHA-256, révision figée) ;
//! * [`download`] (natif) : cache des modèles, téléchargement avec reprise et vérification ;
//! * [`pcm`] : audio → PCM 16 kHz (fichiers, capture, Ogg en cours d'écriture) ;
//! * [`recognizer`] : interface d'un moteur ; [`whisper`] : whisper.cpp (natif) ;
//! * [`batch`] : après coup, par morceaux, avec points de reprise ; [`jobs`] : reprises sur disque ;
//! * [`live`] : direct, fenêtre glissante, préfixe stable + queue révisable ;
//! * [`service`] (natif) : file de tâches, téléchargements, annulation, reprise ;
//! * [`persist`] : `.ntb` (`transcripts/<sha512>.json`) et réglages `nb-store` ;
//! * [`search`] : indexation `nb-search` et position audio d'un résultat.

#![warn(missing_docs)]

pub mod batch;
#[cfg(not(target_arch = "wasm32"))]
pub mod download;
pub mod error;
#[cfg(not(target_arch = "wasm32"))]
pub mod jobs;
pub mod lang;
pub mod live;
pub mod metrics;
pub mod models;
pub mod pcm;
pub mod persist;
pub mod recognizer;
pub mod search;
pub mod tapfeed;
#[cfg(not(target_arch = "wasm32"))]
pub mod service;
pub mod transcript;
#[cfg(all(feature = "whisper", not(target_arch = "wasm32")))]
pub mod whisper;

pub use error::{Result, TranscribeError};
pub use transcript::{Segment, Transcript, Word};
