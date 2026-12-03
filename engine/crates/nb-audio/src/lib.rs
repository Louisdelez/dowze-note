//! # nb-audio — audio de Dowze Note
//!
//! Enregistrement, lecture, relecture synchronisée et montage des enregistrements d'une note
//! (écran 26, inventaire §9, `persistance.md` §8, `format-ntb.md` §6.12). 100 % Rust, y compris
//! les codecs : Opus par `ropus` (portage bit à bit de la référence xiph), décodage par
//! `symphonia` + `symphonia-opus`. Décisions : `docs/adr/ADR-007-audio.md`.
//!
//! ```text
//! micro (cpal | WebAudio)            capture/          ActiveRecorder, RecorderFactory
//!   └─ session.rs  PCM → vumètre/avertissements (meter.rs) → 48 kHz (resample.rs)
//!                  → Opus 20 ms (opus.rs) → Ogg page/s (ogg.rs) → StreamStorage (store.rs)
//!                  pauses = prises = RecordingSegment ; horloge audio → Op::audio_time
//! fichier → decode.rs (symphonia) → player.rs : frise (timeline.rs) → WSOLA (stretch.rs)
//!                  → égaliseur / voix (dsp.rs) → sortie (output.rs | WebAudio)
//! replay.rs   position de lecture → horloge audio → état visible, tracé progressif, toucher→saut
//! tap.rs      prise PCM en direct (transcription), sans allocation, blocs horodatés
//! edit.rs     renommer, rogner, scinder, fusionner, supprimer, réordonner, exporter → Payload
//! service.rs  AudioService : façade pour nb-app (machine d'états, réservations, modèle de vue)
//! ```
//!
//! Le crate se compile pour `wasm32-unknown-unknown` (sans cpal ni fichiers ; capture Web dans
//! [`capture::web`]).

#![warn(missing_docs)]

pub mod capture;
pub mod container;
pub mod decode;
pub mod dsp;
pub mod edit;
pub mod error;
pub mod meter;
pub mod ogg;
pub mod opus;
#[cfg(all(feature = "native-io", not(target_arch = "wasm32")))]
pub mod output;
pub mod pcm;
pub mod platform;
pub mod player;
pub mod replay;
pub mod resample;
pub mod service;
pub mod session;
#[cfg(not(target_arch = "wasm32"))]
pub mod store;
pub mod stretch;
pub mod tap;
pub mod timeline;

pub use error::{AudioError, Result};
pub use service::{AudioEvent, AudioPrefs, AudioService, AudioViewModel, Guard, GuardedAction, Notice, PlaybackPhase, RecordingPhase};
