//! wgpu sur la `CAMetalLayer` de la vue du canevas, et `nb_app::canvas::CanvasView`.

use dowze_note_ios_core::l10n::tk;
use std::rc::Rc;

use nb_app::canvas::CanvasView;
use nb_app::EditorController;
use objc2_quartz_core::CAMetalLayer;

/// Format de la surface : `Bgra8Unorm` (non sRVB), comme la texture `Rgba8Unorm` du bureau —
/// `nb-render` écrit des valeurs déjà encodées.
const PREFERRED: [wgpu::TextureFormat; 2] = [wgpu::TextureFormat::Bgra8Unorm, wgpu::TextureFormat::Rgba8Unorm];
/// Multiéchantillonnage du rendu des traits.
const MSAA: u32 = 4;

/// Contexte GPU d'un canevas.
pub struct Gpu {
    _instance: wgpu::Instance,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    pub canvas: CanvasView,
}

/// Résultat d'une image.
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    /// Tuiles encore à rendre : redemander une image.
    pub pending: bool,
    pub rendered: bool,
}

impl Gpu {
    /// Surface sur `layer` (taille en pixels physiques).
    pub fn new(layer: &CAMetalLayer, size_px: (u32, u32), pdf: nb_app::pdf::PdfService, text: Rc<nb_app::text::TextService>) -> Result<Self, String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::METAL, ..wgpu::InstanceDescriptor::new_without_display_handle_from_env() });
        let ptr = layer as *const CAMetalLayer as *mut core::ffi::c_void;
        // SAFETY : la couche appartient à la vue, qui possède ce `Gpu` et vit plus longtemps.
        let surface = unsafe { instance.create_surface_unsafe(wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(ptr)) }.map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, compatible_surface: Some(&surface), ..Default::default() }))
            .map_err(|e| e.to_string())?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { label: Some("dowze-note-ios"), ..Default::default() })).map_err(|e| e.to_string())?;
        let caps = surface.get_capabilities(&adapter);
        let format = PREFERRED.iter().copied().find(|f| caps.formats.contains(f)).or_else(|| caps.formats.first().copied()).ok_or(tk("ios-canvas-aucun-format-surface"))?;
        let mut config = surface.get_default_config(&adapter, size_px.0.max(1), size_px.1.max(1)).ok_or(tk("ios-canvas-surface-non-prise-charge"))?;
        config.format = format;
        // Fifo : synchronisé sur le `CADisplayLink` ; la latence est tenue par la prédiction.
        config.present_mode = wgpu::PresentMode::Fifo;
        config.desired_maximum_frame_latency = 1;
        config.alpha_mode = wgpu::CompositeAlphaMode::Opaque;
        surface.configure(&device, &config);
        let mut canvas = CanvasView::new(&device, &queue, format, MSAA);
        canvas.pdf = Some(pdf);
        canvas.text = Some(text);
        Ok(Gpu { _instance: instance, surface, device, queue, config, canvas })
    }

    /// Nouvelle taille (pixels physiques).
    pub fn resize(&mut self, size_px: (u32, u32)) {
        let (w, h) = (size_px.0.max(1), size_px.1.max(1));
        if (w, h) != (self.config.width, self.config.height) {
            self.config.width = w;
            self.config.height = h;
            self.surface.configure(&self.device, &self.config);
        }
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn size_px(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    /// Dessine une image de l'éditeur.
    pub fn render(&mut self, ed: &EditorController, scale: f32, now_ms: f64, desk: [f64; 4]) -> Frame {
        self.canvas.set_desk(desk);
        let tex = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.device, &self.config);
                return Frame { pending: true, rendered: false };
            }
            _ => return Frame { pending: true, rendered: false },
        };
        let view = tex.texture.create_view(&wgpu::TextureViewDescriptor::default());
        let px = self.size_px();
        let st = self.canvas.render(&view, px, scale, ed, now_ms);
        self.queue.present(tex);
        Frame { pending: st.tiles_pending > 0 || self.canvas.pending(ed, px, scale), rendered: true }
    }

    /// Mémoire : tuiles en cache libérées (avertissement mémoire, arrière-plan).
    pub fn trim(&mut self) {
        self.canvas.renderer.invalidate_all();
    }
}
