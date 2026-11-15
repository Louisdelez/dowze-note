//! Minimal wgpu canvas used by spike S1.
//!
//! This is deliberately *not* the production ink engine (that lives in
//! `engine/crates/nb-render`, developed in parallel). It only needs to be
//! realistic enough to measure what the UI toolkit costs around a GPU canvas:
//! a full-screen "paper" pass with a continuous animation, plus anti-aliased
//! capsule segments for the strokes that follow the pointer (one instanced
//! draw call, WebGL2-compatible).

use slint::wgpu_30::wgpu;

const SHADER: &str = r#"
struct Globals {
    size_px: vec2<f32>,
    time: f32,
    scale: f32,
    pointer: vec2<f32>,
    dark: f32,
    variant: f32,
};
@group(0) @binding(0) var<uniform> g: Globals;

struct BgOut { @builtin(position) pos: vec4<f32> };

@vertex
fn bg_vs(@builtin(vertex_index) vi: u32) -> BgOut {
    var p = array<vec2<f32>, 3>(vec2(-1.0, -3.0), vec2(-1.0, 1.0), vec2(3.0, 1.0));
    var o: BgOut;
    o.pos = vec4(p[vi], 0.0, 1.0);
    return o;
}

fn line_mask(coord: f32, period: f32, width: f32) -> f32 {
    let d = abs(fract(coord / period + 0.5) - 0.5) * period;
    return 1.0 - smoothstep(width * 0.5, width * 0.5 + 1.0, d);
}

@fragment
fn bg_fs(in: BgOut) -> @location(0) vec4<f32> {
    let px = in.pos.xy;
    let s = g.scale;
    let light_paper = select(vec3(0.992, 0.988, 0.972), vec3(0.972, 0.984, 0.992), g.variant > 0.5);
    let dark_paper = vec3(0.118, 0.125, 0.141);
    var c = mix(light_paper, dark_paper, g.dark);
    let rule = mix(vec3(0.62, 0.74, 0.86), vec3(0.28, 0.33, 0.40), g.dark);
    // Ruled lines every 30 logical px below a 90 px header, red-ish margin.
    if (px.y > 90.0 * s) {
        c = mix(c, rule, 0.55 * line_mask(px.y - 90.0 * s, 30.0 * s, 1.0 * s));
    }
    let margin = mix(vec3(0.93, 0.55, 0.52), vec3(0.55, 0.30, 0.30), g.dark);
    c = mix(c, margin, 0.6 * (1.0 - smoothstep(0.5 * s, 0.5 * s + 1.0, abs(px.x - 64.0 * s))));

    // Continuous animation (proves per-frame rendering): 12 orbiting dots, top-right.
    let centre = vec2(g.size_px.x - 56.0 * s, 46.0 * s);
    for (var i = 0; i < 12; i = i + 1) {
        let a = g.time * 2.0 + f32(i) * 0.5235988;
        let dp = centre + vec2(cos(a), sin(a)) * 24.0 * s;
        let r = (2.0 + 2.5 * f32(i) / 11.0) * s;
        let k = 1.0 - smoothstep(r - 0.5, r + 0.5, distance(px, dp));
        c = mix(c, vec3(0.13, 0.55, 0.53), k * (0.25 + 0.75 * f32(i) / 11.0));
    }
    // Moving sine wave in the header band.
    let wy = 46.0 * s + sin(px.x / (40.0 * s) - g.time * 3.0) * 12.0 * s;
    if (px.x < g.size_px.x - 100.0 * s) {
        c = mix(c, vec3(0.85, 0.48, 0.20), 0.8 * (1.0 - smoothstep(1.0 * s, 1.0 * s + 1.0, abs(px.y - wy))));
    }
    // Pointer halo (shows where the last pointer event landed).
    let hd = distance(px, g.pointer * s);
    c = mix(c, vec3(0.13, 0.55, 0.53), 0.18 * (1.0 - smoothstep(10.0 * s, 11.0 * s, hd)));
    return vec4(c, 1.0);
}

struct SegIn {
    @location(0) ends: vec4<f32>,
    @location(1) radius: f32,
    @location(2) color: vec4<f32>,
};
struct SegOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) px: vec2<f32>,
    @location(1) ends: vec4<f32>,
    @location(2) radius: f32,
    @location(3) color: vec4<f32>,
};

@vertex
fn seg_vs(@builtin(vertex_index) vi: u32, seg: SegIn) -> SegOut {
    let s = g.scale;
    let p0 = seg.ends.xy * s;
    let p1 = seg.ends.zw * s;
    let r = seg.radius * s + 1.0;
    var d = p1 - p0;
    let len = length(d);
    if (len < 0.0001) { d = vec2(1.0, 0.0); } else { d = d / len; }
    let n = vec2(-d.y, d.x);
    var corner = array<vec2<f32>, 6>(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
                                     vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0));
    let c = corner[vi];
    var base = p0 - d * r;
    if (c.x > 0.0) { base = p1 + d * r; }
    let p = base + n * r * c.y;
    var o: SegOut;
    o.pos = vec4(p.x / g.size_px.x * 2.0 - 1.0, 1.0 - p.y / g.size_px.y * 2.0, 0.0, 1.0);
    o.px = p;
    o.ends = vec4(p0, p1);
    o.radius = seg.radius * s;
    o.color = seg.color;
    return o;
}

@fragment
fn seg_fs(in: SegOut) -> @location(0) vec4<f32> {
    let a = in.ends.xy;
    let b = in.ends.zw;
    let ab = b - a;
    let h = clamp(dot(in.px - a, ab) / max(dot(ab, ab), 0.0001), 0.0, 1.0);
    let dist = length(in.px - a - ab * h);
    let cov = clamp(in.radius - dist + 0.5, 0.0, 1.0);
    // Ink colours are given in sRGB for a light page; invert luminance a bit on dark pages.
    return vec4(in.color.rgb, in.color.a * cov);
}
"#;

#[repr(C)]
#[derive(Clone, Copy)]
struct Globals {
    size_px: [f32; 2],
    time: f32,
    scale: f32,
    pointer: [f32; 2],
    dark: f32,
    variant: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Segment {
    ends: [f32; 4],
    radius: f32,
    color: [f32; 4],
}

fn as_bytes<T: Copy>(v: &[T]) -> &[u8] {
    // SAFETY: T is a plain `#[repr(C)]` struct made only of f32 fields (no padding,
    // no pointers); reinterpreting it as bytes for a GPU upload is sound.
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast::<u8>(), std::mem::size_of_val(v)) }
}

/// One stroke in page (logical pixel) coordinates.
#[derive(Clone, Debug)]
pub struct Stroke {
    pub points: Vec<[f32; 2]>,
    pub width: f32,
    pub color: [f32; 4],
}

/// Content of one page view (one per note shown, two in split view).
#[derive(Default, Clone, Debug)]
pub struct Scene {
    pub strokes: Vec<Stroke>,
    pub current: Option<Stroke>,
    pub pointer: [f32; 2],
    pub variant: u32,
}

impl Scene {
    pub fn segment_count(&self) -> usize {
        self.strokes
            .iter()
            .chain(self.current.iter())
            .map(|s| s.points.len().max(1))
            .sum()
    }

    /// Adds `n` synthetic strokes (for the stress measurements).
    pub fn add_synthetic(&mut self, n: usize, width: f32, height: f32) {
        let mut seed = 0x2545_f491_u32;
        let mut rnd = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed as f32) / (u32::MAX as f32)
        };
        for _ in 0..n {
            let (x0, y0) = (80.0 + rnd() * (width - 160.0), 100.0 + rnd() * (height - 140.0));
            let pts = (0..48)
                .map(|i| {
                    let t = i as f32 / 47.0;
                    [x0 + t * 60.0, y0 + (t * 12.0 + rnd()).sin() * 6.0]
                })
                .collect();
            self.strokes.push(Stroke { points: pts, width: 1.5, color: [0.1, 0.1, 0.12, 1.0] });
        }
    }
}

pub struct CanvasRenderer {
    bg: wgpu::RenderPipeline,
    seg: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    ibuf: wgpu::Buffer,
    icap: usize,
    scratch: Vec<Segment>,
    pub format: wgpu::TextureFormat,
}

impl CanvasRenderer {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("s1-canvas"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let ubuf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("s1-globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: ubuf.as_entire_binding() }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let target = |blend| {
            [Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })]
        };
        let bg_targets = target(None);
        let bg = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("s1-bg"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("bg_vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("bg_fs"),
                compilation_options: Default::default(),
                targets: &bg_targets,
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let seg_targets = target(Some(wgpu::BlendState::ALPHA_BLENDING));
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32, 2 => Float32x4];
        let seg = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("s1-seg"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("seg_vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Segment>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("seg_fs"),
                compilation_options: Default::default(),
                targets: &seg_targets,
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        let icap = 4096;
        let ibuf = Self::make_ibuf(device, icap);
        Self { bg, seg, ubuf, bind, ibuf, icap, scratch: Vec::new(), format }
    }

    fn make_ibuf(device: &wgpu::Device, cap: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("s1-segments"),
            size: (cap * std::mem::size_of::<Segment>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Allocates a texture that Slint can import with `slint::Image::try_from`.
    pub fn create_target(device: &wgpu::Device, w: u32, h: u32) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("s1-page"),
            size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    }

    /// Records and submits the page rendering into `view` (size in physical pixels).
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &wgpu::TextureView,
        size_px: (u32, u32),
        scale: f32,
        time: f32,
        dark: bool,
        scene: &Scene,
    ) {
        let globals = Globals {
            size_px: [size_px.0 as f32, size_px.1 as f32],
            time,
            scale,
            pointer: scene.pointer,
            dark: if dark { 1.0 } else { 0.0 },
            variant: scene.variant as f32,
        };
        queue.write_buffer(&self.ubuf, 0, as_bytes(std::slice::from_ref(&globals)));

        self.scratch.clear();
        for s in scene.strokes.iter().chain(scene.current.iter()) {
            let mut color = s.color;
            if dark && color[0] + color[1] + color[2] < 0.6 {
                color = [0.92, 0.92, 0.94, color[3]];
            }
            let r = s.width * 0.5;
            if s.points.len() == 1 {
                let p = s.points[0];
                self.scratch.push(Segment { ends: [p[0], p[1], p[0], p[1]], radius: r, color });
            }
            for w in s.points.windows(2) {
                self.scratch.push(Segment {
                    ends: [w[0][0], w[0][1], w[1][0], w[1][1]],
                    radius: r,
                    color,
                });
            }
        }
        if self.scratch.len() > self.icap {
            self.icap = self.scratch.len().next_power_of_two();
            self.ibuf = Self::make_ibuf(device, self.icap);
        }
        if !self.scratch.is_empty() {
            queue.write_buffer(&self.ibuf, 0, as_bytes(&self.scratch));
        }

        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("s1-page"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_pipeline(&self.bg);
            pass.draw(0..3, 0..1);
            if !self.scratch.is_empty() {
                pass.set_pipeline(&self.seg);
                pass.set_vertex_buffer(0, self.ibuf.slice(..));
                pass.draw(0..6, 0..self.scratch.len() as u32);
            }
        }
        queue.submit(Some(enc.finish()));
    }
}
