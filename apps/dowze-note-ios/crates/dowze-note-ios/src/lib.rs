//! # dowze-note-ios — Dowze Note pour iPad et iPhone, UIKit piloté depuis Rust
//!
//! Décision du propriétaire (ADR-001, 13 novembre 2026) : **100 % Rust**. Toute l'interface est
//! faite de vrais contrôles UIKit créés et pilotés depuis Rust avec `objc2` / `objc2-ui-kit`
//! (VoiceOver, Dynamic Type, mode sombre, Stage Manager, menus et popovers système), et le
//! canevas est une `UIView` Rust adossée à une `CAMetalLayer` où `nb-render` (wgpu/Metal)
//! dessine.
//!
//! Organisation :
//!
//! * [`app`] : `UIApplicationMain`, délégué d'application, délégué de scène, état partagé ;
//! * [`ui`] : bibliothèque (`UISplitViewController`), éditeur, boîte à outils, popovers,
//!   trieur de pages, papier, partage, sélecteur de documents, réglages, raccourcis clavier ;
//! * [`canvas`] : vue Metal, touchers (fusionnés, prédits, estimés), survol, Pencil,
//!   `CADisplayLink`, `UITextInput`, Scribble ;
//! * [`audio`] : `AVAudioSession` / `AVAudioRecorder` par segments ;
//! * [`files`] : dossiers de l'application, import/export, URL à portée de sécurité.
//!
//! La logique sans UIKit (et ses tests) est dans `dowze-note-ios-core`.
//!
//! Hors iOS, ce crate est vide : `cargo check --target aarch64-apple-ios` vérifie le code.

#![cfg_attr(not(target_os = "ios"), allow(unused))]

#[cfg(target_os = "ios")]
pub mod account;
#[cfg(target_os = "ios")]
pub mod app;
#[cfg(target_os = "ios")]
pub mod audio;
#[cfg(target_os = "ios")]
pub mod canvas;
#[cfg(target_os = "ios")]
pub mod files;
#[cfg(target_os = "ios")]
pub mod net;
#[cfg(target_os = "ios")]
pub mod services;
#[cfg(target_os = "ios")]
pub mod ui;

/// Lance l'application (ne revient pas).
#[cfg(target_os = "ios")]
pub fn run() -> ! {
    app::main()
}
