//! Canevas : `UIView` Rust adossée à une `CAMetalLayer`, rendu `nb-render` (wgpu / Metal),
//! entrées du Pencil et des doigts, `CADisplayLink`, saisie de texte et Scribble.

pub mod display_link;
pub mod gpu;
pub mod text_input;
pub mod view;
