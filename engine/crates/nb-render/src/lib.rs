//! # nb-render — rendu GPU de Dowze Note (wgpu)
//!
//! * [`mesh`] : tessellation lyon des contours de `nb-ink` (règle non nulle) ;
//! * [`renderer::Renderer`] : papier analytique, tuiles 512 px par niveau de zoom (cache +
//!   invalidation), couche en direct, MSAA ×4 ;
//! * [`offscreen`] : rendu hors écran → PNG (images de référence et parité) ;
//! * `graph` (fonction `graph`) : graphes de fonctions (`nb-plot`, étiquettes `nb-text`).
//!
//! Cibles : Metal / Vulkan / D3D12 en natif, WebGPU et WebGL2 sur le web.

pub mod camera;
pub mod gpu;
#[cfg(feature = "graph")]
pub mod graph;
pub mod mesh;
pub mod offscreen;
pub mod paper;
pub mod renderer;
pub mod store;

pub use camera::Camera;
pub use mesh::{connector_mesh, decoded_ink_mesh, label_mesh, laser_mesh, measure_label_mesh, points_mesh, polylines_mesh, ring_mesh, ruler_mesh, selection_mesh, shape_mesh, shapes_mesh, stroke_mesh, stroke_mesh_lod, Mesh, ShapeStyle, StrokeMesh, Vertex};
pub use paper::{Flair, Page, Paper};
pub use renderer::{level_for_zoom, BackgroundTile, pick_sample_count, stack_pages, Blend, FrameStats, GlyphRun, ImageBlock, LayoutKind, LiveScene, PageBackgroundProvider, RenderOptions, Renderer, RgbaImage, Space, TextLayerProvider, TILE_PX};
pub use wgpu;
