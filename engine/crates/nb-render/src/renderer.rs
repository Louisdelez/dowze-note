//! Rendu d'un document : pages (paginé, sans pages, tableau blanc infini), papier analytique,
//! contenu validé mis en cache dans des tuiles de 512 px par niveau de zoom, couche « en direct »
//! redessinée à chaque image.
//!
//! Ordre dans une tuile (et en mode direct) : papier → fond de page fourni (PDF) → blocs image →
//! surligneurs → texte (`TextLayerProvider`) → encre → rubans. Le surligneur validé reste donc
//! **sous** le texte et l'encre ; en direct il est dessiné en mode « multiplier ».
//!
//! Composition d'une image : fond (bureau), papier direct (filet de sécurité), tuiles d'autres
//! niveaux sous les trous, tuiles du niveau courant, couche en direct. `render_view` permet un
//! second rendu dans un sous-rectangle (vue Zoom).
//!
//! Aux zooms faibles (échelle de tuile ≤ `lod_scale`), les tuiles utilisent les maillages
//! simplifiés du magasin LOD.

use crate::camera::Camera;
use crate::mesh::{Mesh, Vertex};
use crate::paper::Page;
use crate::store::{CommittedStore, StoreStats};
use bytemuck::{Pod, Zeroable};
use nb_ink::{InkConstants, Layer, Rect, Rgba8, Vec2};
use std::collections::{HashMap, HashSet};
use std::ops::Range;

/// Taille d'une tuile (pixels).
pub const TILE_PX: u32 = 512;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, Default)]
struct Globals {
    xform: [f32; 4],
    misc: [f32; 4],
    page: [f32; 4],
    paper_bg: [f32; 4],
    paper_line: [f32; 4],
    paper: [f32; 4],
    margins: [f32; 4],
    flags: [f32; 4],
    extra: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
struct TileVertex {
    pos: [f32; 2],
    uv: [f32; 2],
}

/// Mode de mélange d'un élément en direct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Over,
    Multiply,
}

/// Repère d'un élément en direct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    Page,
    Screen,
}

#[derive(Clone, Debug)]
pub struct LiveItem {
    pub mesh: Mesh,
    pub blend: Blend,
    pub space: Space,
}

/// Couche en direct, reconstruite à chaque image.
#[derive(Clone, Debug, Default)]
pub struct LiveScene {
    pub items: Vec<LiveItem>,
}

impl LiveScene {
    pub fn clear(&mut self) {
        self.items.clear();
    }
    pub fn push(&mut self, mesh: Mesh, blend: Blend, space: Space) {
        if !mesh.is_empty() {
            self.items.push(LiveItem { mesh, blend, space });
        }
    }
    pub fn vertex_count(&self) -> usize {
        self.items.iter().map(|i| i.mesh.vertices.len()).sum()
    }
}

/// Disposition des pages (`LayoutMode` du modèle).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LayoutKind {
    #[default]
    Paged,
    Pageless,
    Whiteboard,
}

/// Image RGBA 8 bits (alpha non prémultiplié).
#[derive(Clone, Debug)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Réponse d'un fournisseur de fond de page à une demande de tuile.
#[derive(Clone, Debug)]
pub enum BackgroundTile {
    /// Pas de fond pour cette page (papier seul).
    None,
    /// En cours de production : le moteur redemandera aux images suivantes (sans bloquer) et
    /// compte la tuile comme « en attente » dans [`Renderer::pending_tiles`].
    Pending,
    /// Pixels de la zone demandée, à l'échelle demandée.
    Ready(RgbaImage),
    /// Le fournisseur ne sait pas rendre par tuiles : page entière via `page_image`.
    Unsupported,
}

/// Fournisseur de fonds de page rendus (pages PDF) : implémenté par `nb-pdf`.
///
/// Deux modes : **par tuiles, progressif** (`request_tile`, recommandé : le rendu se fait hors de
/// l'image, p. ex. dans un worker web, et la tuile arrive aux images suivantes) ou **page entière,
/// synchrone** (`page_image`, ancien mode, bloque l'image qui le demande).
pub trait PageBackgroundProvider {
    /// Image de toute la page `page` à `px_per_pt` pixels par point (`None` : papier seul).
    fn page_image(&self, _page: usize, _px_per_pt: f32) -> Option<RgbaImage> {
        None
    }
    /// Demande (non bloquante) la zone `rect` de la page `page` (pt, origine = coin haut-gauche
    /// de la page) à `px_per_pt` ; image attendue de `ceil(largeur × px_per_pt)` ×
    /// `ceil(hauteur × px_per_pt)` pixels. Appelée à nouveau à chaque image tant que la réponse
    /// est `Pending`.
    fn request_tile(&self, _page: usize, _rect: Rect, _px_per_pt: f32) -> BackgroundTile {
        BackgroundTile::Unsupported
    }
}

/// Suite de glyphes à dessiner (contours, règle non nulle), en pt de document.
#[derive(Clone, Debug)]
pub struct GlyphRun {
    pub color: Rgba8,
    pub contours: Vec<Vec<Vec2>>,
}

/// Fournisseur de la couche texte (blocs de texte, légendes) : implémenté par `nb-text`.
pub trait TextLayerProvider {
    fn glyph_runs(&self, page: usize) -> Vec<GlyphRun>;
}

/// Bloc image : quatre coins (pt, haut-gauche, haut-droit, bas-droit, bas-gauche) et UV
/// (recadrage, miroirs).
#[derive(Clone, Copy, Debug)]
pub struct ImageBlock {
    pub image: u64,
    pub corners: [Vec2; 4],
    pub uv: [Vec2; 4],
}

impl ImageBlock {
    /// Bloc à partir d'un rectangle, d'une rotation (autour du centre), d'un recadrage en
    /// fractions de l'image et de miroirs.
    pub fn new(image: u64, rect: Rect, rotation: f32, crop: Option<Rect>, flip_h: bool, flip_v: bool) -> Self {
        let c = Vec2 { x: (rect.min.x + rect.max.x) * 0.5, y: (rect.min.y + rect.max.y) * 0.5 };
        let m = nb_ink::Affine::around(c, &nb_ink::Affine::rotate(rotation));
        let corners = [rect.min, Vec2 { x: rect.max.x, y: rect.min.y }, rect.max, Vec2 { x: rect.min.x, y: rect.max.y }].map(|p| m.apply(p));
        let cr = crop.unwrap_or(Rect::new(0.0, 0.0, 1.0, 1.0));
        let (u0, u1) = if flip_h { (cr.max.x, cr.min.x) } else { (cr.min.x, cr.max.x) };
        let (v0, v1) = if flip_v { (cr.max.y, cr.min.y) } else { (cr.min.y, cr.max.y) };
        let uv = [Vec2 { x: u0, y: v0 }, Vec2 { x: u1, y: v0 }, Vec2 { x: u1, y: v1 }, Vec2 { x: u0, y: v1 }];
        Self { image, corners, uv }
    }
    pub fn bounds(&self) -> Rect {
        let mut r = Rect::EMPTY;
        for p in self.corners {
            r.include(p);
        }
        r
    }
}

/// Options du moteur de rendu.
#[derive(Clone, Copy, Debug)]
pub struct RenderOptions {
    pub use_tiles: bool,
    pub tile_budget: usize,
    pub max_tiles: usize,
    /// Plafond d'échelle (px/pt) du repli « page entière » (`page_image`) ; la plus grande
    /// dimension est en outre limitée à 4096 px.
    pub bg_whole_max_scale: f32,
    pub desk: [f64; 4],
    /// Échelle de tuile (px/pt) en dessous de laquelle on dessine les maillages LOD.
    pub lod_scale: f32,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self { use_tiles: true, tile_budget: 6, max_tiles: 160, bg_whole_max_scale: 2.0, desk: [0.86, 0.87, 0.89, 1.0], lod_scale: 0.75 }
    }
}

/// Statistiques d'une image.
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameStats {
    pub level: i32,
    pub tiles_visible: usize,
    pub tiles_rendered: usize,
    pub tiles_appended: usize,
    pub tiles_pending: usize,
    pub tiles_cached: usize,
    pub draw_calls: u32,
    pub live_vertices: usize,
    pub lod: bool,
}

type TileKey = (i32, i32, i32);

struct Tile {
    _texture: wgpu::Texture,
    view: wgpu::TextureView,
    bind_group: wgpu::BindGroup,
    last_used: u64,
    dirty: bool,
    appends: Vec<u64>,
}

struct Texture {
    _texture: wgpu::Texture,
    bind_group: wgpu::BindGroup,
}

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

pub fn level_scale(level: i32) -> f32 {
    2f32.powf(level as f32 * 0.5)
}

pub fn level_for_zoom(zoom: f32) -> i32 {
    (2.0 * zoom.max(1e-3).log2() - 1e-3).ceil() as i32
}

fn tile_rect(key: TileKey) -> Rect {
    let s = level_scale(key.0);
    let t = TILE_PX as f32 / s;
    Rect::new(key.1 as f32 * t, key.2 as f32 * t, (key.1 + 1) as f32 * t, (key.2 + 1) as f32 * t)
}

fn grow_buffer(device: &wgpu::Device, buf: &mut wgpu::Buffer, needed: u64, usage: wgpu::BufferUsages, label: &str) {
    if buf.size() < needed {
        let size = needed.next_power_of_two().max(4096);
        *buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
    }
}

pub fn pick_sample_count(adapter: &wgpu::Adapter, format: wgpu::TextureFormat) -> u32 {
    let f = adapter.get_texture_format_features(format).flags;
    if f.sample_count_supported(4) && f.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE) {
        4
    } else {
        1
    }
}

/// Rectangles de pages empilées verticalement (disposition paginée), avec un écart d'affichage.
pub fn stack_pages(sizes: &[(f32, f32)], gap: f32) -> Vec<Rect> {
    let width = sizes.iter().map(|s| s.0).fold(0.0, f32::max);
    let mut y = 0.0;
    sizes
        .iter()
        .map(|(w, h)| {
            let x = (width - w) * 0.5;
            let r = Rect::new(x, y, x + w, y + h);
            y += h + gap;
            r
        })
        .collect()
}

/// Ce qu'il faut dessiner dans une cible (tuile ou écran en mode direct).
struct ContentPlan {
    /// Emplacement d'uniformes pour l'encre (et la couche texte).
    ink_slot: u32,
    /// Papier : un emplacement par page coupée.
    paper_slots: Vec<u32>,
    /// Quads texturés (fonds de page puis blocs image) : plage de sommets et texture.
    quads: Vec<(Range<u32>, TexKey)>,
    area: Rect,
    lod: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum TexKey {
    Image(u64),
    Background(usize, i32),
    /// Fond fourni par tuiles : (page, tuile).
    BgTile(usize, TileKey),
    /// Aperçu basse résolution de la page.
    BgPreview(usize),
}

/// Capacité du fournisseur de fond pour une page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BgMode {
    /// `request_tile` répond (prêt ou en cours) : `page_image` n'est **jamais** appelée.
    Tiles,
    /// `request_tile` non pris en charge : page entière synchrone, résolution plafonnée.
    Whole,
    /// Pas de fond.
    None,
}

/// Clé réservée : aperçu basse résolution de la page entière.
const PREVIEW_KEY: TileKey = (i32::MIN, i32::MIN, i32::MIN);
/// Échelle de l'aperçu (px/pt) : Letter → 153 × 198 px.
const PREVIEW_SCALE: f32 = 0.25;
/// Clé « page entière » d'un niveau (mode direct, sans tuiles).
fn whole_key(level: i32) -> TileKey {
    (level, i32::MIN, i32::MAX)
}
fn is_tile_key(k: TileKey) -> bool {
    k.1 != i32::MIN
}

/// Le moteur de rendu (un par surface / format).
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pub format: wgpu::TextureFormat,
    pub samples: u32,
    pub opts: RenderOptions,
    pub store: CommittedStore,
    pub store_lod: CommittedStore,
    text_store: CommittedStore,
    pages: Vec<Page>,
    layout: LayoutKind,
    grain_cell: f32,
    grain_alpha: (f32, f32),
    globals_buf: wgpu::Buffer,
    globals_bg: wgpu::BindGroup,
    globals_layout: wgpu::BindGroupLayout,
    slot_stride: u64,
    slot_capacity: u64,
    tile_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    ink_pipeline: wgpu::RenderPipeline,
    multiply_pipeline: wgpu::RenderPipeline,
    paper_pipeline: wgpu::RenderPipeline,
    tile_pipeline: wgpu::RenderPipeline,
    blit_pipeline: wgpu::RenderPipeline,
    tiles: HashMap<TileKey, Tile>,
    tile_msaa: Option<wgpu::TextureView>,
    tile_depth: Option<wgpu::TextureView>,
    frame_msaa: Option<(wgpu::TextureView, (u32, u32))>,
    frame_depth: Option<(wgpu::TextureView, (u32, u32))>,
    scratch: Option<(wgpu::TextureView, wgpu::BindGroup)>,
    live_vbuf: wgpu::Buffer,
    live_ibuf: wgpu::Buffer,
    quad_buf: wgpu::Buffer,
    content_buf: wgpu::Buffer,
    images: HashMap<u64, Texture>,
    blocks: HashMap<u64, ImageBlock>,
    backgrounds: HashMap<(usize, i32), Texture>,
    /// Fonds par tuile reçus, et tuiles dont le fond est attendu.
    bg_tiles: HashMap<(usize, TileKey), Texture>,
    bg_waiting: HashSet<(usize, TileKey)>,
    /// Ce que le fournisseur sait faire pour chaque page (appris à la première réponse).
    bg_mode: HashMap<usize, BgMode>,
    /// Aperçu basse résolution de chaque page (repère tant que ses tuiles n'arrivent pas).
    bg_preview: HashMap<usize, Texture>,
    /// Seuil LOD des tuiles en cache (un changement de seuil les invalide).
    applied_lod_scale: f32,
    bg_provider: Option<Box<dyn PageBackgroundProvider>>,
    text_provider: Option<Box<dyn TextLayerProvider>>,
    text_dirty: HashSet<usize>,
    text_tolerance: f32,
    frame: u64,
    last_level: i32,
}

impl Renderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, samples: u32, page: Page, c: &InkConstants) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("nb-render ink.wgsl"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/ink.wgsl").into()),
        });
        let globals_size = core::mem::size_of::<Globals>() as u64;
        let align = device.limits().min_uniform_buffer_offset_alignment as u64;
        let slot_stride = globals_size.div_ceil(align) * align;
        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("nb-render globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: wgpu::BufferSize::new(globals_size) },
                count: None,
            }],
        });
        let tile_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("nb-render texture"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 1, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let slot_capacity = 64;
        let globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("nb-render globals"),
            size: slot_stride * slot_capacity,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bg = Self::make_globals_bg(device, &globals_layout, &globals_buf, globals_size);
        let layout_ink = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("nb-render ink layout"), bind_group_layouts: &[Some(&globals_layout)], immediate_size: 0 });
        let layout_tile = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("nb-render tile layout"),
            bind_group_layouts: &[Some(&globals_layout), Some(&tile_layout)],
            immediate_size: 0,
        });
        let multiply = wgpu::BlendState {
            color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Dst, dst_factor: wgpu::BlendFactor::Zero, operation: wgpu::BlendOperation::Add },
            alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
        };
        let make = |label: &str, layout: &wgpu::PipelineLayout, vs: &str, fs: &str, buffers: &[Option<wgpu::VertexBufferLayout>], blend: wgpu::BlendState, depth: Option<bool>, samples: u32| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState { module: &shader, entry_point: Some(vs), compilation_options: Default::default(), buffers },
                primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
                depth_stencil: depth.map(|write| wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(write),
                    depth_compare: Some(if write { wgpu::CompareFunction::Less } else { wgpu::CompareFunction::Always }),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState { count: samples, mask: !0, alpha_to_coverage_enabled: false },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend: Some(blend), write_mask: wgpu::ColorWrites::ALL })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let ink_layout = Vertex::layout();
        let tile_vlayout = wgpu::VertexBufferLayout {
            array_stride: core::mem::size_of::<TileVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2],
        };
        let premul = wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING;
        let ink_pipeline = make("nb-render dowze-note", &layout_ink, "vs_ink", "fs_ink", &[Some(ink_layout.clone())], premul, Some(true), samples);
        let multiply_pipeline = make("nb-render multiplier", &layout_ink, "vs_ink", "fs_ink_multiply", &[Some(ink_layout)], multiply, Some(true), samples);
        let paper_pipeline = make("nb-render papier", &layout_ink, "vs_paper", "fs_paper", &[], premul, Some(false), samples);
        let tile_pipeline = make("nb-render tuiles", &layout_tile, "vs_tile", "fs_tile", &[Some(tile_vlayout.clone())], premul, Some(false), samples);
        let blit_pipeline = make("nb-render ajout tuile", &layout_tile, "vs_tile", "fs_tile", &[Some(tile_vlayout)], premul, None, 1);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("nb-render échantillonneur"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let mk = |label: &str, usage: wgpu::BufferUsages| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: 1 << 16, usage, mapped_at_creation: false });
        let vb = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST;
        Self {
            device: device.clone(),
            queue: queue.clone(),
            format,
            samples,
            opts: RenderOptions::default(),
            store: CommittedStore::new(),
            store_lod: CommittedStore::new(),
            text_store: CommittedStore::new(),
            pages: vec![page],
            layout: LayoutKind::Paged,
            grain_cell: c.pencil_grain_size,
            grain_alpha: (c.pencil_grain_alpha_min, c.pencil_grain_alpha_max),
            globals_buf,
            globals_bg,
            globals_layout,
            slot_stride,
            slot_capacity,
            tile_layout,
            sampler,
            ink_pipeline,
            multiply_pipeline,
            paper_pipeline,
            tile_pipeline,
            blit_pipeline,
            tiles: HashMap::new(),
            tile_msaa: None,
            tile_depth: None,
            frame_msaa: None,
            frame_depth: None,
            scratch: None,
            live_vbuf: mk("nb-render direct sommets", vb),
            live_ibuf: mk("nb-render direct indices", wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST),
            quad_buf: mk("nb-render quads tuiles", vb),
            content_buf: mk("nb-render quads contenu", vb),
            images: HashMap::new(),
            blocks: HashMap::new(),
            backgrounds: HashMap::new(),
            bg_tiles: HashMap::new(),
            bg_waiting: HashSet::new(),
            bg_mode: HashMap::new(),
            bg_preview: HashMap::new(),
            applied_lod_scale: RenderOptions::default().lod_scale,
            bg_provider: None,
            text_provider: None,
            text_dirty: HashSet::new(),
            text_tolerance: 0.02,
            frame: 0,
            last_level: 0,
        }
    }

    fn make_globals_bg(device: &wgpu::Device, layout: &wgpu::BindGroupLayout, buf: &wgpu::Buffer, size: u64) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("nb-render globals"),
            layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer: buf, offset: 0, size: wgpu::BufferSize::new(size) }) }],
        })
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }
    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }
    /// Première page (compatibilité).
    pub fn page(&self) -> &Page {
        &self.pages[0]
    }
    pub fn pages(&self) -> &[Page] {
        &self.pages
    }
    pub fn layout(&self) -> LayoutKind {
        self.layout
    }

    /// Une seule page.
    pub fn set_page(&mut self, page: Page) {
        self.set_pages(vec![page], LayoutKind::Paged);
    }

    /// Pages du document (rectangles en coordonnées de document) et disposition.
    pub fn set_pages(&mut self, pages: Vec<Page>, layout: LayoutKind) {
        self.pages = pages;
        self.layout = layout;
        self.tiles.clear();
        self.backgrounds.clear();
        self.bg_tiles.clear();
        self.bg_waiting.clear();
        self.bg_mode.clear();
        self.bg_preview.clear();
        self.text_dirty.extend(0..self.pages.len());
    }

    /// Rectangle couvert par le document (infini en tableau blanc).
    pub fn document_rect(&self) -> Rect {
        if self.layout == LayoutKind::Whiteboard {
            return Rect::new(-1.0e6, -1.0e6, 1.0e6, 1.0e6);
        }
        self.pages.iter().fold(Rect::EMPTY, |a, p| a.union(&p.rect))
    }

    // ---- Contenu ----

    /// Ajoute un trait validé, avec un maillage simplifié facultatif pour les zooms faibles.
    pub fn add_stroke(&mut self, id: u64, layer: Layer, bounds: Rect, mesh: &Mesh) {
        self.add_stroke_lod(id, layer, bounds, mesh, None);
    }

    pub fn add_stroke_lod(&mut self, id: u64, layer: Layer, bounds: Rect, mesh: &Mesh, lod: Option<&Mesh>) {
        self.store.insert(&self.device, &self.queue, id, layer, bounds, mesh);
        self.store_lod.insert(&self.device, &self.queue, id, layer, bounds, lod.unwrap_or(mesh));
        if layer == Layer::Ink && !self.store.any_in(Layer::Tape, &bounds) {
            let r = bounds.inflate(1.0);
            let cur = self.last_level;
            self.tiles.retain(|k, t| {
                if !tile_rect(*k).intersects(&r) {
                    return true;
                }
                if k.0 == cur {
                    if !t.dirty {
                        t.appends.push(id);
                    }
                    true
                } else {
                    false
                }
            });
        } else {
            self.invalidate(bounds);
        }
    }

    pub fn remove_stroke(&mut self, id: u64) {
        let b = self.store.remove(&self.device, &self.queue, id);
        self.store_lod.remove(&self.device, &self.queue, id);
        if let Some(b) = b {
            self.invalidate(b);
        }
    }

    pub fn clear_strokes(&mut self) {
        self.store.clear();
        self.store_lod.clear();
        self.tiles.clear();
    }

    pub fn store_stats(&self) -> StoreStats {
        self.store.stats()
    }

    fn upload_texture(&self, img: &RgbaImage) -> Texture {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("nb-render image"),
            size: wgpu::Extent3d { width: img.width.max(1), height: img.height.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        // Alpha prémultiplié (mélange des tuiles).
        let mut px = img.pixels.clone();
        for p in px.chunks_exact_mut(4) {
            let a = p[3] as u32;
            for ch in &mut p[..3] {
                *ch = ((*ch as u32 * a + 127) / 255) as u8;
            }
        }
        self.queue.write_texture(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &px,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(img.width * 4), rows_per_image: Some(img.height) },
            wgpu::Extent3d { width: img.width, height: img.height, depth_or_array_layers: 1 },
        );
        let view = texture.create_view(&Default::default());
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("nb-render image"),
            layout: &self.tile_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) }],
        });
        Texture { _texture: texture, bind_group }
    }

    /// Enregistre (ou remplace) les pixels d'une image.
    pub fn set_image(&mut self, image: u64, img: &RgbaImage) {
        let t = self.upload_texture(img);
        self.images.insert(image, t);
        let affected: Vec<Rect> = self.blocks.values().filter(|b| b.image == image).map(|b| b.bounds()).collect();
        for r in affected {
            self.invalidate(r);
        }
    }

    /// Place (ou déplace) un bloc image.
    pub fn set_image_block(&mut self, block: u64, b: ImageBlock) {
        if let Some(old) = self.blocks.insert(block, b) {
            self.invalidate(old.bounds());
        }
        self.invalidate(b.bounds());
    }

    pub fn remove_image_block(&mut self, block: u64) {
        if let Some(old) = self.blocks.remove(&block) {
            self.invalidate(old.bounds());
        }
    }

    /// Fournisseur des fonds de page (PDF).
    pub fn set_background_provider(&mut self, p: Option<Box<dyn PageBackgroundProvider>>) {
        self.bg_provider = p;
        self.backgrounds.clear();
        self.bg_tiles.clear();
        self.bg_waiting.clear();
        self.bg_mode.clear();
        self.bg_preview.clear();
        self.tiles.clear();
    }

    /// Fournisseur de la couche texte.
    pub fn set_text_provider(&mut self, p: Option<Box<dyn TextLayerProvider>>) {
        self.text_provider = p;
        self.text_store.clear();
        self.text_dirty.extend(0..self.pages.len());
        self.tiles.clear();
    }

    /// Le texte de la page a changé.
    pub fn invalidate_text(&mut self, page: usize) {
        self.text_dirty.insert(page);
        if let Some(p) = self.pages.get(page) {
            let r = p.rect;
            self.invalidate(r);
        }
    }

    fn refresh_text(&mut self) {
        if self.text_dirty.is_empty() {
            return;
        }
        let dirty: Vec<usize> = self.text_dirty.drain().collect();
        for page in dirty {
            self.text_store.remove(&self.device, &self.queue, page as u64);
            let Some(p) = &self.text_provider else { continue };
            let mut mesh = Mesh::default();
            let mut bounds = Rect::EMPTY;
            for run in p.glyph_runs(page) {
                for q in run.contours.iter().flatten() {
                    bounds.include(*q);
                }
                // Un glyphe = un contour non nul : tessellation commune de la suite.
                let mut b = lyon_tessellation::path::Path::builder();
                for c in &run.contours {
                    if c.len() < 3 {
                        continue;
                    }
                    b.begin(lyon_tessellation::math::point(c[0].x, c[0].y));
                    for q in &c[1..] {
                        b.line_to(lyon_tessellation::math::point(q.x, q.y));
                    }
                    b.end(true);
                }
                let path = b.build();
                let mut buffers: lyon_tessellation::VertexBuffers<Vertex, u32> = lyon_tessellation::VertexBuffers::new();
                let col = [run.color.r, run.color.g, run.color.b, run.color.a];
                let base = mesh.vertices.len() as u32;
                let ok = lyon_tessellation::FillTessellator::new().tessellate_path(
                    &path,
                    &lyon_tessellation::FillOptions::non_zero().with_tolerance(self.text_tolerance),
                    &mut lyon_tessellation::BuffersBuilder::new(&mut buffers, |v: lyon_tessellation::FillVertex| {
                        let q = v.position();
                        Vertex { pos: [q.x, q.y], z: 0.0, color: col, opacity: 1.0, kind: crate::mesh::kind::SOLID }
                    }),
                );
                if ok.is_ok() {
                    mesh.vertices.extend_from_slice(&buffers.vertices);
                    mesh.indices.extend(buffers.indices.iter().map(|i| i + base));
                }
            }
            if !mesh.is_empty() {
                self.text_store.insert(&self.device, &self.queue, page as u64, Layer::Ink, bounds, &mesh);
            }
        }
    }

    /// Invalide les tuiles qui coupent `r` (niveau courant : « sales », les autres : jetées).
    pub fn invalidate(&mut self, r: Rect) {
        let r = r.inflate(1.0);
        let cur = self.last_level;
        self.tiles.retain(|k, t| {
            if !tile_rect(*k).intersects(&r) {
                return true;
            }
            if k.0 == cur {
                t.dirty = true;
                t.appends.clear();
                true
            } else {
                false
            }
        });
    }

    pub fn invalidate_all(&mut self) {
        self.tiles.clear();
    }

    fn globals_for(&self, xform: [f32; 4], px_per_pt: f32, time_ms: f32, page: Option<&Page>) -> Globals {
        let p = page.unwrap_or(&self.pages[0]);
        let paper = &p.paper;
        let wb = self.layout == LayoutKind::Whiteboard;
        Globals {
            xform,
            misc: [px_per_pt, time_ms, self.grain_cell, 0.0],
            page: [p.rect.min.x, p.rect.min.y, p.rect.max.x, p.rect.max.y],
            paper_bg: paper.background.to_f32(),
            paper_line: paper.line_color.to_f32(),
            paper: [paper.flair.shader_code(), paper.spacing, paper.line_width, paper.dot_radius],
            margins: p.margins,
            flags: [paper.bleeds as u32 as f32, paper.centered as u32 as f32, self.grain_alpha.0, self.grain_alpha.1],
            extra: [wb as u32 as f32, 0.0, 0.0, 0.0],
        }
    }

    fn ensure_targets(&mut self, size: (u32, u32), for_tile: bool) {
        let samples = self.samples;
        let make = |device: &wgpu::Device, size: (u32, u32), format, samples| {
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("nb-render cible"),
                    size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        if for_tile {
            if self.tile_depth.is_none() {
                self.tile_depth = Some(make(&self.device, (TILE_PX, TILE_PX), DEPTH_FORMAT, samples));
                if samples > 1 {
                    self.tile_msaa = Some(make(&self.device, (TILE_PX, TILE_PX), self.format, samples));
                }
            }
        } else if self.frame_depth.as_ref().is_none_or(|(_, s)| *s != size) {
            self.frame_depth = Some((make(&self.device, size, DEPTH_FORMAT, samples), size));
            if samples > 1 {
                self.frame_msaa = Some((make(&self.device, size, self.format, samples), size));
            }
        }
    }

    fn ensure_scratch(&mut self) {
        if self.scratch.is_some() {
            return;
        }
        let t = self.create_tile();
        self.scratch = Some((t.view, t.bind_group));
    }

    fn create_tile(&self) -> Tile {
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("nb-render tuile"),
            size: wgpu::Extent3d { width: TILE_PX, height: TILE_PX, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let bind_group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("nb-render tuile"),
            layout: &self.tile_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) }],
        });
        Tile { _texture: texture, view, bind_group, last_used: 0, dirty: true, appends: Vec::new() }
    }

    fn visible_tiles(&self, cam: &Camera, level: i32) -> Vec<TileKey> {
        let vis = cam.visible_rect();
        let doc = self.document_rect();
        let Some(area) = intersect(&vis, &doc) else { return Vec::new() };
        let t = TILE_PX as f32 / level_scale(level);
        let fx = |v: f32| (v / t).floor() as i32;
        let (x0, x1) = (fx(area.min.x), ((area.max.x / t).ceil() as i32 - 1).max(fx(area.min.x)));
        let (y0, y1) = (fx(area.min.y), ((area.max.y / t).ceil() as i32 - 1).max(fx(area.min.y)));
        let (cx, cy) = ((x0 + x1) as f32 * 0.5, (y0 + y1) as f32 * 0.5);
        let mut keys = Vec::new();
        for ty in y0..=y1 {
            for tx in x0..=x1 {
                let k = (level, tx, ty);
                let r = tile_rect(k);
                // Paginé : on ne rend que les tuiles qui touchent une page.
                if self.layout == LayoutKind::Whiteboard || self.pages.iter().any(|p| p.rect.intersects(&r)) {
                    keys.push(k);
                }
            }
        }
        keys.sort_by(|a, b| {
            let da = (a.1 as f32 - cx).abs() + (a.2 as f32 - cy).abs();
            let db = (b.1 as f32 - cx).abs() + (b.2 as f32 - cy).abs();
            da.total_cmp(&db)
        });
        keys
    }

    /// Prépare le contenu d'une cible : emplacements d'uniformes (papier par page, encre) et quads
    /// texturés (fonds de page, blocs image).
    #[allow(clippy::too_many_arguments)]
    fn plan_content(&mut self, area: Rect, xform: [f32; 4], scale: f32, time_ms: f32, slots: &mut Vec<Globals>, quads: &mut Vec<TileVertex>, tile: Option<TileKey>, want_bg: bool) -> ContentPlan {
        let ink_slot = slots.len() as u32;
        slots.push(self.globals_for(xform, scale, time_ms, None));
        let mut paper_slots = Vec::new();
        let mut plan_quads = Vec::new();
        let page_ids: Vec<usize> = (0..self.pages.len()).filter(|i| self.layout == LayoutKind::Whiteboard || self.pages[*i].rect.intersects(&area)).collect();
        for i in &page_ids {
            paper_slots.push(slots.len() as u32);
            let g = self.globals_for(xform, scale, time_ms, Some(&self.pages[*i]));
            slots.push(g);
        }
        // Fonds de page fournis (PDF). Par tuiles si le fournisseur sait le faire (jamais de
        // `page_image` ensuite pour cette page ; aperçu basse résolution en attendant) ; sinon
        // page entière synchrone, plafonnée. `want_bg = false` : papier seul (filet de sécurité
        // de la caméra sous les tuiles).
        if want_bg && self.bg_provider.is_some() && self.layout != LayoutKind::Whiteboard {
            for i in page_ids.clone() {
                let page = self.pages[i].rect;
                let Some(part) = intersect(&area, &page) else { continue };
                // Mode direct : une demande « page entière » par niveau (non bloquante).
                let (key, req_rect, req_px) = match tile {
                    Some(tk) => ((i, tk), part, scale.min(4.0)),
                    None => {
                        let lvl = level_for_zoom(scale.min(4.0));
                        ((i, whole_key(lvl)), page, level_scale(lvl))
                    }
                };
                let mode = match self.bg_mode.get(&i).copied() {
                    Some(m) => m,
                    None => {
                        let local = Rect { min: req_rect.min - page.min, max: req_rect.max - page.min };
                        let answer = self.bg_provider.as_ref().map(|p| p.request_tile(i, local, req_px)).unwrap_or(BackgroundTile::None);
                        let m = match answer {
                            BackgroundTile::Ready(img) => {
                                let t = self.upload_texture(&img);
                                self.bg_tiles.insert(key, t);
                                BgMode::Tiles
                            }
                            BackgroundTile::Pending => {
                                self.bg_waiting.insert(key);
                                BgMode::Tiles
                            }
                            BackgroundTile::Unsupported => BgMode::Whole,
                            BackgroundTile::None => BgMode::None,
                        };
                        self.bg_mode.insert(i, m);
                        m
                    }
                };
                match mode {
                    BgMode::None => {}
                    BgMode::Tiles => {
                        if !self.bg_tiles.contains_key(&key) && !self.bg_waiting.contains(&key) {
                            let local = Rect { min: req_rect.min - page.min, max: req_rect.max - page.min };
                            let answer = self.bg_provider.as_ref().map(|p| p.request_tile(i, local, req_px)).unwrap_or(BackgroundTile::None);
                            match answer {
                                BackgroundTile::Ready(img) => {
                                    let t = self.upload_texture(&img);
                                    self.bg_tiles.insert(key, t);
                                }
                                BackgroundTile::Pending => {
                                    self.bg_waiting.insert(key);
                                }
                                _ => {}
                            }
                        }
                        let (quad_rect, uv0, uv1, tex) = if self.bg_tiles.contains_key(&key) {
                            let r = if tile.is_some() { part } else { page };
                            (r, Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 1.0, y: 1.0 }, TexKey::BgTile(key.0, key.1))
                        } else {
                            // Repère : aperçu basse résolution de la page (demandé une fois).
                            if !self.bg_preview.contains_key(&i) && !self.bg_waiting.contains(&(i, PREVIEW_KEY)) {
                                let full = Rect { min: Vec2 { x: 0.0, y: 0.0 }, max: page.max - page.min };
                                match self.bg_provider.as_ref().map(|p| p.request_tile(i, full, PREVIEW_SCALE)).unwrap_or(BackgroundTile::None) {
                                    BackgroundTile::Ready(img) => {
                                        let t = self.upload_texture(&img);
                                        self.bg_preview.insert(i, t);
                                    }
                                    BackgroundTile::Pending => {
                                        self.bg_waiting.insert((i, PREVIEW_KEY));
                                    }
                                    _ => {}
                                }
                            }
                            if !self.bg_preview.contains_key(&i) {
                                continue;
                            }
                            let size = page.max - page.min;
                            let uv = |p: Vec2| Vec2 { x: (p.x - page.min.x) / size.x, y: (p.y - page.min.y) / size.y };
                            (part, uv(part.min), uv(part.max), TexKey::BgPreview(i))
                        };
                        let r = quad_rect;
                        let start = quads.len() as u32;
                        push_quad(
                            quads,
                            [r.min, Vec2 { x: r.max.x, y: r.min.y }, r.max, Vec2 { x: r.min.x, y: r.max.y }],
                            [uv0, Vec2 { x: uv1.x, y: uv0.y }, uv1, Vec2 { x: uv0.x, y: uv1.y }],
                        );
                        plan_quads.push((start..start + 6, tex));
                    }
                    BgMode::Whole => {
                        // Repli synchrone : échelle plafonnée (et ≤ 4096 px de côté).
                        let mut bucket = (scale.max(0.5).log2().ceil() as i32).clamp(-1, 2);
                        let cap = self.opts.bg_whole_max_scale.max(0.25);
                        while 2f32.powi(bucket) > cap || page.width().max(page.height()) * 2f32.powi(bucket) > 4096.0 {
                            bucket -= 1;
                            if bucket <= -3 {
                                break;
                            }
                        }
                        let bkey = (i, bucket);
                        if !self.backgrounds.contains_key(&bkey) {
                            let img = self.bg_provider.as_ref().and_then(|p| p.page_image(i, 2f32.powi(bucket)));
                            match img {
                                Some(img) => {
                                    let t = self.upload_texture(&img);
                                    self.backgrounds.insert(bkey, t);
                                }
                                None => {
                                    self.bg_mode.insert(i, BgMode::None);
                                    continue;
                                }
                            }
                        }
                        let r = page;
                        let start = quads.len() as u32;
                        push_quad(quads, [r.min, Vec2 { x: r.max.x, y: r.min.y }, r.max, Vec2 { x: r.min.x, y: r.max.y }], [Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 1.0, y: 0.0 }, Vec2 { x: 1.0, y: 1.0 }, Vec2 { x: 0.0, y: 1.0 }]);
                        plan_quads.push((start..start + 6, TexKey::Background(bkey.0, bkey.1)));
                    }
                }
            }
        }
        let mut blocks: Vec<(&u64, &ImageBlock)> = self.blocks.iter().filter(|(_, b)| b.bounds().intersects(&area) && self.images.contains_key(&b.image)).collect();
        blocks.sort_by_key(|(id, _)| **id);
        for (_, b) in blocks {
            let start = quads.len() as u32;
            push_quad(quads, b.corners, b.uv);
            plan_quads.push((start..start + 6, TexKey::Image(b.image)));
        }
        ContentPlan { ink_slot, paper_slots, quads: plan_quads, area, lod: scale <= self.opts.lod_scale }
    }

    fn texture(&self, k: TexKey) -> Option<&wgpu::BindGroup> {
        match k {
            TexKey::Image(id) => self.images.get(&id).map(|t| &t.bind_group),
            TexKey::Background(p, b) => self.backgrounds.get(&(p, b)).map(|t| &t.bind_group),
            TexKey::BgTile(p, k) => self.bg_tiles.get(&(p, k)).map(|t| &t.bind_group),
            TexKey::BgPreview(p) => self.bg_preview.get(&p).map(|t| &t.bind_group),
        }
    }

    /// Dessine le contenu planifié dans une passe (papier → fonds → images → couches).
    fn draw_content<'a>(&'a self, pass: &mut wgpu::RenderPass<'a>, plan: &ContentPlan, stride: u32) -> u32 {
        let mut draws = 0;
        pass.set_pipeline(&self.paper_pipeline);
        for s in &plan.paper_slots {
            pass.set_bind_group(0, &self.globals_bg, &[s * stride]);
            pass.draw(0..6, 0..1);
            draws += 1;
        }
        if !plan.quads.is_empty() {
            pass.set_pipeline(&self.tile_pipeline);
            pass.set_bind_group(0, &self.globals_bg, &[plan.ink_slot * stride]);
            pass.set_vertex_buffer(0, self.content_buf.slice(..));
            for (range, key) in &plan.quads {
                if let Some(bg) = self.texture(*key) {
                    pass.set_bind_group(1, bg, &[]);
                    pass.draw(range.clone(), 0..1);
                    draws += 1;
                }
            }
        }
        pass.set_pipeline(&self.ink_pipeline);
        pass.set_bind_group(0, &self.globals_bg, &[plan.ink_slot * stride]);
        let store = if plan.lod { &self.store_lod } else { &self.store };
        draws += store.draw(pass, Layer::Highlight, &plan.area);
        draws += self.text_store.draw(pass, Layer::Ink, &plan.area);
        draws += store.draw(pass, Layer::Ink, &plan.area);
        draws += store.draw(pass, Layer::Tape, &plan.area);
        draws
    }

    /// Rend une image complète dans `target` (taille `camera.size_px`) et soumet le travail.
    pub fn render(&mut self, target: &wgpu::TextureView, camera: &Camera, live: &LiveScene, time_ms: f32) -> FrameStats {
        self.render_view(target, camera.size_px, camera, None, live, time_ms, true)
    }

    /// Rend `camera` dans `target` (taille `target_size`), éventuellement dans un sous-rectangle
    /// `viewport` (x, y, l, h en px) par-dessus l'image existante (`clear = false`) : vue Zoom.
    #[allow(clippy::too_many_arguments)]
    pub fn render_view(&mut self, target: &wgpu::TextureView, target_size: (u32, u32), camera: &Camera, viewport: Option<[f32; 4]>, live: &LiveScene, time_ms: f32, clear: bool) -> FrameStats {
        self.frame += 1;
        self.refresh_text();
        // Changement du seuil LOD : les tuiles en cache ne correspondent plus.
        if self.opts.lod_scale != self.applied_lod_scale {
            self.applied_lod_scale = self.opts.lod_scale;
            self.tiles.clear();
        }
        self.poll_backgrounds();
        let mut stats = FrameStats::default();
        let level = level_for_zoom(camera.zoom);
        if viewport.is_none() {
            self.last_level = level;
        }
        stats.level = level;
        stats.lod = level_scale(level) <= self.opts.lod_scale;

        // 1. Tuiles à rendre.
        let mut to_render: Vec<TileKey> = Vec::new();
        let mut visible: Vec<TileKey> = Vec::new();
        if self.opts.use_tiles {
            visible = self.visible_tiles(camera, level);
            stats.tiles_visible = visible.len();
            let (dirty, missing): (Vec<TileKey>, Vec<TileKey>) = visible.iter().filter(|k| self.tiles.get(k).is_none_or(|t| t.dirty)).partition(|k| self.tiles.contains_key(k));
            for k in dirty.into_iter().chain(missing) {
                if to_render.len() < self.opts.tile_budget {
                    to_render.push(k);
                } else {
                    stats.tiles_pending += 1;
                }
            }
            for k in &to_render {
                if !self.tiles.contains_key(k) {
                    let t = self.create_tile();
                    self.tiles.insert(*k, t);
                }
            }
            for k in &visible {
                if let Some(t) = self.tiles.get_mut(k) {
                    t.last_used = self.frame;
                }
            }
            self.evict();
        }
        let appends: Vec<(TileKey, Vec<u64>)> = self
            .tiles
            .iter_mut()
            .filter(|(k, t)| !t.dirty && !t.appends.is_empty() && !to_render.contains(k))
            .map(|(k, t)| (*k, std::mem::take(&mut t.appends)))
            .collect();
        if !to_render.is_empty() || !appends.is_empty() {
            self.ensure_targets((TILE_PX, TILE_PX), true);
        }
        if !appends.is_empty() {
            self.ensure_scratch();
        }
        self.ensure_targets(target_size, false);

        // 2. Uniformes et quads de contenu.
        let mut slots: Vec<Globals> = Vec::new();
        let mut content_quads: Vec<TileVertex> = Vec::new();
        slots.push(self.globals_for(camera.page_xform(), camera.zoom, time_ms, None)); // 0 : caméra
        slots.push(self.globals_for(camera.screen_xform(), camera.zoom, time_ms, None)); // 1 : écran
        let tp = TILE_PX as f32;
        slots.push(self.globals_for([2.0 / tp, -2.0 / tp, -1.0, 1.0], 1.0, time_ms, None)); // 2 : px de tuile
        let mut tile_plans = Vec::with_capacity(to_render.len());
        for k in &to_render {
            let r = tile_rect(*k);
            let t = r.width();
            let xform = [2.0 / t, -2.0 / t, -r.min.x * 2.0 / t - 1.0, r.min.y * 2.0 / t + 1.0];
            tile_plans.push(self.plan_content(r, xform, level_scale(k.0), time_ms, &mut slots, &mut content_quads, Some(*k), true));
        }
        let mut append_slots = Vec::with_capacity(appends.len());
        for (k, _) in &appends {
            let r = tile_rect(*k);
            let t = r.width();
            append_slots.push(slots.len() as u32);
            slots.push(self.globals_for([2.0 / t, -2.0 / t, -r.min.x * 2.0 / t - 1.0, r.min.y * 2.0 / t + 1.0], level_scale(k.0), time_ms, None));
        }
        // Papier direct (filet de sécurité / mode direct) pour la caméra.
        let vis = camera.visible_rect();
        // Mode tuiles : ce plan ne sert qu'au papier sous les tuiles (aucun fond demandé).
        let use_tiles = self.opts.use_tiles;
        let direct_plan = self.plan_content(vis, camera.page_xform(), camera.zoom, time_ms, &mut slots, &mut content_quads, None, !use_tiles);
        let n_slots = slots.len() as u64;
        if n_slots > self.slot_capacity {
            self.slot_capacity = n_slots.next_power_of_two();
            self.globals_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("nb-render globals"),
                size: self.slot_stride * self.slot_capacity,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.globals_bg = Self::make_globals_bg(&self.device, &self.globals_layout, &self.globals_buf, core::mem::size_of::<Globals>() as u64);
        }
        let mut ubytes = vec![0u8; (self.slot_stride * n_slots) as usize];
        for (i, g) in slots.iter().enumerate() {
            let o = i * self.slot_stride as usize;
            ubytes[o..o + core::mem::size_of::<Globals>()].copy_from_slice(bytemuck::bytes_of(g));
        }
        self.queue.write_buffer(&self.globals_buf, 0, &ubytes);
        if !content_quads.is_empty() {
            let qb: &[u8] = bytemuck::cast_slice(&content_quads);
            grow_buffer(&self.device, &mut self.content_buf, qb.len() as u64, wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, "nb-render quads contenu");
            self.queue.write_buffer(&self.content_buf, 0, qb);
        }

        // 3. Couche en direct.
        let mut live_v: Vec<Vertex> = Vec::with_capacity(live.vertex_count());
        let mut live_i: Vec<u32> = Vec::new();
        let mut live_ranges = Vec::with_capacity(live.items.len());
        for (n, item) in live.items.iter().enumerate() {
            let base = live_v.len() as u32;
            let start = live_i.len() as u32;
            let z0 = 0.25 - n as f32 / 4096.0;
            live_v.extend(item.mesh.vertices.iter().map(|v| Vertex { z: z0 - v.z / 65536.0, ..*v }));
            live_i.extend(item.mesh.indices.iter().map(|i| i + base));
            live_ranges.push((start..live_i.len() as u32, item.blend, item.space));
        }
        stats.live_vertices = live_v.len();
        if !live_v.is_empty() {
            let vbytes: &[u8] = bytemuck::cast_slice(&live_v);
            let ibytes: &[u8] = bytemuck::cast_slice(&live_i);
            grow_buffer(&self.device, &mut self.live_vbuf, vbytes.len() as u64, wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, "nb-render direct sommets");
            grow_buffer(&self.device, &mut self.live_ibuf, ibytes.len() as u64, wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST, "nb-render direct indices");
            self.queue.write_buffer(&self.live_vbuf, 0, vbytes);
            self.queue.write_buffer(&self.live_ibuf, 0, ibytes);
        }

        // 4. Quads des tuiles à composer.
        let mut composite: Vec<TileKey> = Vec::new();
        if self.opts.use_tiles {
            let holes: Vec<Rect> = visible.iter().filter(|k| self.tiles.get(k).is_none_or(|t| t.dirty) && !to_render.contains(k)).map(|k| tile_rect(*k)).collect();
            let mut others: Vec<TileKey> = if holes.is_empty() {
                Vec::new()
            } else {
                self.tiles.keys().copied().filter(|k| k.0 != level && !self.tiles[k].dirty && holes.iter().any(|h| tile_rect(*k).intersects(h))).collect()
            };
            others.sort_by_key(|k| std::cmp::Reverse((k.0 - level).abs()));
            composite.extend(others);
            composite.extend(visible.iter().copied().filter(|k| self.tiles.contains_key(k) && (to_render.contains(k) || !self.tiles[k].dirty)));
            composite.extend(visible.iter().copied().filter(|k| self.tiles.get(k).is_some_and(|t| t.dirty) && !to_render.contains(k)));
        }
        let mut quads: Vec<TileVertex> = Vec::with_capacity(composite.len() * 6 + 6);
        for k in &composite {
            let r = tile_rect(*k);
            let a = camera.page_to_screen(r.min);
            let b = camera.page_to_screen(r.max);
            let (x0, y0, x1, y1) = (a.x.round(), a.y.round(), b.x.round(), b.y.round());
            for (x, y, u, v) in [(x0, y0, 0.0, 0.0), (x1, y0, 1.0, 0.0), (x1, y1, 1.0, 1.0), (x0, y0, 0.0, 0.0), (x1, y1, 1.0, 1.0), (x0, y1, 0.0, 1.0)] {
                quads.push(TileVertex { pos: [x, y], uv: [u, v] });
            }
        }
        let blit_v0 = quads.len() as u32;
        if !appends.is_empty() {
            for (x, y, u, v) in [(0.0, 0.0, 0.0, 0.0), (tp, 0.0, 1.0, 0.0), (tp, tp, 1.0, 1.0), (0.0, 0.0, 0.0, 0.0), (tp, tp, 1.0, 1.0), (0.0, tp, 0.0, 1.0)] {
                quads.push(TileVertex { pos: [x, y], uv: [u, v] });
            }
        }
        if !quads.is_empty() {
            let qb: &[u8] = bytemuck::cast_slice(&quads);
            grow_buffer(&self.device, &mut self.quad_buf, qb.len() as u64, wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, "nb-render quads tuiles");
            self.queue.write_buffer(&self.quad_buf, 0, qb);
        }

        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("nb-render image") });
        let stride = self.slot_stride as u32;
        let depth_att = |view, clear: bool| {
            Some(wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations { load: if clear { wgpu::LoadOp::Clear(1.0) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            })
        };
        let tile_depth = self.tile_depth.as_ref();

        // 5. Rendu des tuiles.
        for (k, plan) in to_render.iter().zip(&tile_plans) {
            let tile = &self.tiles[k];
            let (view, resolve) = match &self.tile_msaa {
                Some(m) => (m, Some(&tile.view)),
                None => (&tile.view, None),
            };
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("nb-render tuile"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: resolve, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: depth_att(tile_depth.unwrap(), true),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            stats.draw_calls += self.draw_content(&mut pass, plan, stride);
        }
        // 5 bis. Ajouts incrémentaux.
        for ((k, ids), slot) in appends.iter().zip(&append_slots) {
            let (scratch_view, scratch_bg) = self.scratch.as_ref().unwrap();
            let (view, resolve) = match &self.tile_msaa {
                Some(m) => (m, Some(scratch_view)),
                None => (scratch_view, None),
            };
            {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("nb-render ajout (traits)"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: resolve, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store } })],
                    depth_stencil_attachment: depth_att(tile_depth.unwrap(), true),
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                pass.set_bind_group(0, &self.globals_bg, &[slot * stride]);
                pass.set_pipeline(&self.ink_pipeline);
                let store = if level_scale(k.0) <= self.opts.lod_scale { &self.store_lod } else { &self.store };
                stats.draw_calls += store.draw_ids(&mut pass, ids);
            }
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("nb-render ajout (composition)"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &self.tiles[k].view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.blit_pipeline);
            pass.set_bind_group(0, &self.globals_bg, &[2 * stride]);
            pass.set_bind_group(1, scratch_bg, &[]);
            pass.set_vertex_buffer(0, self.quad_buf.slice(..));
            pass.draw(blit_v0..blit_v0 + 6, 0..1);
            stats.draw_calls += 1;
        }
        stats.tiles_appended = appends.len();
        stats.tiles_rendered = to_render.len();
        for k in &to_render {
            if let Some(t) = self.tiles.get_mut(k) {
                t.dirty = false;
            }
        }

        // 6. Passe principale.
        {
            let (view, resolve) = match &self.frame_msaa {
                Some((m, _)) => (m, Some(target)),
                None => (target, None),
            };
            let d = self.opts.desk;
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("nb-render écran"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: resolve,
                    ops: wgpu::Operations { load: if clear { wgpu::LoadOp::Clear(wgpu::Color { r: d[0], g: d[1], b: d[2], a: d[3] }) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: depth_att(&self.frame_depth.as_ref().unwrap().0, true),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some([x, y, w, h]) = viewport {
                pass.set_viewport(x, y, w, h, 0.0, 1.0);
                pass.set_scissor_rect(x.max(0.0) as u32, y.max(0.0) as u32, w.max(1.0) as u32, h.max(1.0) as u32);
            }
            if self.opts.use_tiles {
                // Papier direct (filet de sécurité) puis tuiles.
                let paper_only = ContentPlan { ink_slot: direct_plan.ink_slot, paper_slots: direct_plan.paper_slots.clone(), quads: Vec::new(), area: Rect::EMPTY, lod: false };
                stats.draw_calls += self.draw_content(&mut pass, &paper_only, stride);
                if !composite.is_empty() {
                    pass.set_pipeline(&self.tile_pipeline);
                    pass.set_bind_group(0, &self.globals_bg, &[stride]);
                    pass.set_vertex_buffer(0, self.quad_buf.slice(..));
                    for (i, k) in composite.iter().enumerate() {
                        pass.set_bind_group(1, &self.tiles[k].bind_group, &[]);
                        let v0 = i as u32 * 6;
                        pass.draw(v0..v0 + 6, 0..1);
                        stats.draw_calls += 1;
                    }
                }
            } else {
                stats.draw_calls += self.draw_content(&mut pass, &direct_plan, stride);
            }
            if !live_ranges.is_empty() {
                pass.set_vertex_buffer(0, self.live_vbuf.slice(..));
                pass.set_index_buffer(self.live_ibuf.slice(..), wgpu::IndexFormat::Uint32);
                for (range, blend, space) in live_ranges {
                    pass.set_pipeline(match blend {
                        Blend::Over => &self.ink_pipeline,
                        Blend::Multiply => &self.multiply_pipeline,
                    });
                    let off = match space {
                        Space::Page => 0,
                        Space::Screen => stride,
                    };
                    pass.set_bind_group(0, &self.globals_bg, &[off]);
                    pass.draw_indexed(range, 0, 0..1);
                    stats.draw_calls += 1;
                }
            }
        }
        self.queue.submit(Some(enc.finish()));
        // Fonds attendus ou reçus pour des tuiles qui n'existent plus (évincées, autre niveau).
        let tiles = &self.tiles;
        self.bg_tiles.retain(|(_, k), _| !is_tile_key(*k) || tiles.contains_key(k));
        self.bg_waiting.retain(|(_, k)| !is_tile_key(*k) || tiles.contains_key(k));
        stats.tiles_cached = self.tiles.len();
        stats
    }

    fn evict(&mut self) {
        if self.tiles.len() <= self.opts.max_tiles {
            return;
        }
        let mut keys: Vec<(u64, TileKey)> = self.tiles.iter().filter(|(_, t)| t.last_used != self.frame).map(|(k, t)| (t.last_used, *k)).collect();
        keys.sort();
        let excess = self.tiles.len() - self.opts.max_tiles;
        for (_, k) in keys.into_iter().take(excess) {
            self.tiles.remove(&k);
        }
        let tiles = &self.tiles;
        self.bg_tiles.retain(|(_, k), _| !is_tile_key(*k) || tiles.contains_key(k));
    }

    /// Nombre de tuiles du niveau courant encore à rendre (0 = image complète).
    ///
    /// Compte toute tuile visible encore à (re)dessiner : absente (jamais rendue, évincée, autre
    /// niveau de zoom ou seuil LOD changé), « sale » (invalidée par une suppression, une
    /// annulation, un rétablissement, une gomme), avec des traits ajoutés pas encore composés, ou
    /// dont le fond de page fourni est encore attendu ; plus une unité si la couche texte doit
    /// être refaite. Tant que la valeur est non nulle, la coquille doit redemander une image.
    pub fn pending_tiles(&self, camera: &Camera) -> usize {
        let text = usize::from(!self.text_dirty.is_empty());
        if !self.opts.use_tiles {
            return text + usize::from(!self.bg_waiting.is_empty());
        }
        if self.opts.lod_scale != self.applied_lod_scale {
            return text + self.visible_tiles(camera, level_for_zoom(camera.zoom)).len().max(1);
        }
        let level = level_for_zoom(camera.zoom);
        text + self
            .visible_tiles(camera, level)
            .iter()
            .filter(|k| match self.tiles.get(k) {
                None => true,
                Some(t) => t.dirty || !t.appends.is_empty() || self.bg_waiting.iter().any(|(_, w)| w == *k),
            })
            .count()
    }

    /// Redemande les fonds de page attendus (tuiles, aperçus, pages entières du mode direct) ;
    /// une tuile dont le fond ou l'aperçu arrive est re-rendue. N'appelle jamais `page_image`.
    fn poll_backgrounds(&mut self) {
        if self.bg_waiting.is_empty() {
            return;
        }
        let Some(p) = self.bg_provider.as_ref() else {
            self.bg_waiting.clear();
            return;
        };
        let mut arrived: Vec<((usize, TileKey), Option<RgbaImage>)> = Vec::new();
        for key in self.bg_waiting.iter().copied() {
            let (i, tk) = key;
            let Some(page) = self.pages.get(i).map(|pg| pg.rect) else {
                arrived.push((key, None));
                continue;
            };
            let full = Rect { min: Vec2 { x: 0.0, y: 0.0 }, max: page.max - page.min };
            let (local, px) = if tk == PREVIEW_KEY {
                (full, PREVIEW_SCALE)
            } else if !is_tile_key(tk) {
                (full, level_scale(tk.0))
            } else {
                let Some(part) = intersect(&tile_rect(tk), &page) else {
                    arrived.push((key, None));
                    continue;
                };
                (Rect { min: part.min - page.min, max: part.max - page.min }, level_scale(tk.0).min(4.0))
            };
            match p.request_tile(i, local, px) {
                BackgroundTile::Pending => {}
                BackgroundTile::Ready(img) => arrived.push((key, Some(img))),
                _ => arrived.push((key, None)),
            }
        }
        for (key, img) in arrived {
            self.bg_waiting.remove(&key);
            let (i, tk) = key;
            if let Some(img) = img {
                let t = self.upload_texture(&img);
                if tk == PREVIEW_KEY {
                    self.bg_preview.insert(i, t);
                } else {
                    self.bg_tiles.insert(key, t);
                }
            }
            // Re-rendu : la tuile elle-même, ou toutes celles de la page pour un aperçu.
            let page = self.pages.get(i).map(|pg| pg.rect);
            for (k, t) in self.tiles.iter_mut() {
                let hit = if is_tile_key(tk) { *k == tk } else { page.is_some_and(|r| tile_rect(*k).intersects(&r)) };
                if hit {
                    t.dirty = true;
                    t.appends.clear();
                }
            }
        }
    }
}

fn push_quad(out: &mut Vec<TileVertex>, c: [Vec2; 4], uv: [Vec2; 4]) {
    for i in [0usize, 1, 2, 0, 2, 3] {
        out.push(TileVertex { pos: [c[i].x, c[i].y], uv: [uv[i].x, uv[i].y] });
    }
}

fn intersect(a: &Rect, b: &Rect) -> Option<Rect> {
    let r = Rect::new(a.min.x.max(b.min.x), a.min.y.max(b.min.y), a.max.x.min(b.max.x), a.max.y.min(b.max.y));
    (a.intersects(b) && r.width() > 0.0 && r.height() > 0.0).then_some(r)
}

