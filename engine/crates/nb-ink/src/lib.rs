//! # nb-ink — moteur d'encre de Dowze Note
//!
//! Crate sans GPU, compilable en wasm. Elle transforme des échantillons de stylet en traits
//! vectoriels stockables et dessinables :
//!
//! ```text
//! InputSample ─▶ StrokeBuilder (One-Euro, prédiction, modèle de plume, maintien)
//!            ─▶ Stroke (ligne centrale attribuée)
//!            ─▶ outline::stroke_outline (polygones, règle non nulle) ─▶ nb-render
//!            ─▶ fit::EncodedStroke (cubiques f16, EncodedCenterPath) ─▶ stockage
//! eraser::{hit_test, split_stroke} : gomme de trait entier et gomme partielle vectorielle.
//! ```
//!
//! Toutes les constantes réglables sont dans [`constants::InkConstants`].

pub mod boolean;
pub mod color;
pub mod connector;
pub mod constants;
pub mod encoding;
pub mod eraser;
pub mod filter;
pub mod fit;
pub mod geom;
pub mod glyphs;
pub mod laser;
pub mod model;
pub mod noise;
pub mod outline;
pub mod sample;
pub mod select;
pub mod shapes;
pub mod simplify;
pub mod stroke;
pub mod synth;
pub mod tool;
pub mod tools;
pub mod touch;

pub use color::Rgba8;
pub use constants::{InkConstants, ERASER_SIZES, WIDTH_STEPS};
pub use encoding::{Attrs, ElementKind, PathElement, Precision};
pub use eraser::{EraserPath, SplitResult};
pub use fit::{EncodedStroke, FitMode};
pub use geom::{vec2, Affine, Rect, Vec2};
pub use outline::{stroke_outline, Outline, OutlineVertex};
pub use sample::{InputSample, PointerKind, SampleFlags};
pub use stroke::{build_stroke, Prediction, Stroke, StrokeBuilder, StrokePoint};
pub use tool::{Brush, Layer, Nib, PenKind, StrokeStyle, Tool};
