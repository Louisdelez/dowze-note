//! # nb-sync — client de synchronisation de Dowze Note
//!
//! Côté client de `docs/specs/api-serveur.md` §4.3, §5 et §11, sur les types de fil de
//! `nb-proto` :
//!
//! * [`client`] : automate **sans E/S** (testable, identique sur toutes les cibles) — file
//!   d'envoi tirée de `nb-store`, `ops.push` / `ops.result` (accepté, doublon, refus définitif →
//!   op neutralisée, refus réessayable avec délai, `out_of_order` → renvoi depuis
//!   `expected_seq`), livraisons écrites durablement avant `ops.received`, réouverture avec
//!   `known_seq`, battements, reconnexion avec gigue, présence regroupée, ops transitoires,
//!   mutations de bibliothèque idempotentes ;
//! * [`library`] : bibliothèque du serveur appliquée à `nb-store` (deltas, état complet, espace
//!   privé, dossiers, notes, corbeille) et mutations locales calculées par différence ;
//! * `native` (fonction `native-ws`) : boucle tokio-tungstenite ;
//! * `web` (`wasm32`) : `WebSocket` du navigateur.

#![warn(missing_docs)]

pub mod client;
pub mod library;
#[cfg(all(feature = "native-ws", not(target_arch = "wasm32")))]
pub mod native;
#[cfg(target_arch = "wasm32")]
pub mod web;

pub use client::{Output, SyncClient, SyncConfig, SyncEvent};
