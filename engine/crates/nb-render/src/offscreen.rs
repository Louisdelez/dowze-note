//! Rendu hors écran vers un tampon RGBA et écriture PNG (images de référence, parité).

use crate::camera::Camera;
use crate::renderer::{LiveScene, Renderer};

/// Cible hors écran réutilisable (la relecture n'existe qu'en natif).
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub struct Offscreen {
    pub size: (u32, u32),
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    readback: wgpu::Buffer,
    padded_row: u32,
}

impl Offscreen {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, size: (u32, u32)) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("nb-render hors écran"),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let padded_row = (size.0 * 4).div_ceil(256) * 256;
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("nb-render relecture"),
            size: padded_row as u64 * size.1 as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { size, texture, view, readback, padded_row }
    }

    pub fn view(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Rend une image complète (toutes les tuiles, sans budget).
    pub fn render(&self, r: &mut Renderer, camera: &Camera, live: &LiveScene, time_ms: f32) {
        let budget = r.opts.tile_budget;
        r.opts.tile_budget = usize::MAX;
        r.render(&self.view, camera, live, time_ms);
        r.opts.tile_budget = budget;
    }

    /// Relit l'image en RGBA 8 bits (bloquant).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read_rgba(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> Vec<u8> {
        let mut enc = device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &self.texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo {
                buffer: &self.readback,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.padded_row), rows_per_image: Some(self.size.1) },
            },
            wgpu::Extent3d { width: self.size.0, height: self.size.1, depth_or_array_layers: 1 },
        );
        queue.submit(Some(enc.finish()));
        let slice = self.readback.slice(..);
        slice.map_async(wgpu::MapMode::Read, |_| {});
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        let data = slice.get_mapped_range().expect("tampon de relecture non mappé");
        let mut out = Vec::with_capacity((self.size.0 * self.size.1 * 4) as usize);
        for row in 0..self.size.1 {
            let o = (row * self.padded_row) as usize;
            out.extend_from_slice(&data[o..o + (self.size.0 * 4) as usize]);
        }
        drop(data);
        self.readback.unmap();
        let bgra = matches!(self.texture.format(), wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        if bgra {
            for px in out.chunks_exact_mut(4) {
                px.swap(0, 2);
            }
        }
        out
    }
}

/// Encode un tampon RGBA en PNG.
pub fn encode_png(w: u32, h: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut wr = enc.write_header().map_err(|e| e.to_string())?;
        wr.write_image_data(rgba).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

/// Décode un PNG RGBA 8 bits (comparaison aux images de référence).
pub fn decode_png(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let dec = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = dec.read_info().map_err(|e| e.to_string())?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("taille inconnue")?];
    let info = reader.next_frame(&mut buf).map_err(|e| e.to_string())?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return Err("PNG non RGBA8".into());
    }
    buf.truncate(info.buffer_size());
    Ok((info.width, info.height, buf))
}

/// Écart entre deux images : (proportion de pixels différents de plus de `tol`, écart max).
pub fn image_diff(a: &[u8], b: &[u8], tol: u8) -> (f32, u8) {
    let mut bad = 0usize;
    let mut max = 0u8;
    for (pa, pb) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let d = pa.iter().zip(pb).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
        max = max.max(d);
        if d > tol {
            bad += 1;
        }
    }
    (bad as f32 / (a.len() / 4).max(1) as f32, max)
}

/// Caméra de vignette : la page entière, plus petit côté ≥ `min_side` px (référence : 864,
/// Letter → 864 × 1118).
pub fn thumbnail_camera(page: nb_ink::Rect, min_side: u32) -> crate::camera::Camera {
    let scale = min_side as f32 / page.width().min(page.height()).max(1.0);
    let size = ((page.width() * scale).round() as u32, (page.height() * scale).round() as u32);
    crate::camera::Camera { origin: page.min, zoom: scale, size_px: size }
}

/// Vignette RGBA d'une page (rendu complet, sans couche en direct).
#[cfg(not(target_arch = "wasm32"))]
pub fn render_thumbnail(r: &mut Renderer, page: nb_ink::Rect, min_side: u32) -> (u32, u32, Vec<u8>) {
    let cam = thumbnail_camera(page, min_side);
    let off = Offscreen::new(r.device(), r.format, cam.size_px);
    off.render(r, &cam, &LiveScene::default(), 0.0);
    let (d, q) = (r.device().clone(), r.queue().clone());
    (cam.size_px.0, cam.size_px.1, off.read_rgba(&d, &q))
}
