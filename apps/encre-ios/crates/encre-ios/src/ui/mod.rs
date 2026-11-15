//! Interface UIKit pilotée depuis Rust.

pub mod account_ui;
pub mod audio_ui;
pub mod billing_ui;
pub mod calendar_ui;
pub mod editor;
pub mod features;
pub mod keys;
pub mod learn_ui;
pub mod library;
pub mod list_panel;
pub mod page_sorter;
pub mod paper;
pub mod photos;
pub mod popovers;
pub mod presentation;
pub mod settings;
pub mod share;
pub mod study;
pub mod switcher;
#[cfg(feature = "transcribe")]
pub mod transcript_ui;
pub mod graph_ui;
pub mod theme;
pub mod toolbox;
pub mod util;
