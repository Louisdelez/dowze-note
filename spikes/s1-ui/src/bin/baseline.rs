//! Baseline for spike S1: the same canvas renderer, drawn directly into a raw
//! winit + wgpu surface with no UI toolkit. Comparing its numbers with
//! `dowze-note-s1-ui --bench` gives the overhead Slint adds around the canvas.
//!
//! Synthetic input: a helper thread wakes the event loop at 250 Hz (like a
//! pointer event would), each wake appends a point to the current stroke and
//! requests a redraw. Usage: `baseline [secs] [stress-strokes]`.

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod imp {
    use dowze_note_s1_ui::canvas::{CanvasRenderer, Scene, Stroke};
    use slint::wgpu_30::wgpu;
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    use winit::application::ApplicationHandler;
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
    use winit::window::{Window, WindowId};

    #[derive(Default)]
    struct Stats(Vec<f32>);
    impl Stats {
        fn pct(&self, p: f32) -> f32 {
            let mut v = self.0.clone();
            if v.is_empty() {
                return 0.0;
            }
            v.sort_by(|a, b| a.total_cmp(b));
            v[((v.len() - 1) as f32 * p).round() as usize]
        }
        fn json(&self) -> String {
            format!(
                "{{\"n\": {}, \"p50\": {:.2}, \"p95\": {:.2}, \"p99\": {:.2}, \"max\": {:.2}}}",
                self.0.len(),
                self.pct(0.5),
                self.pct(0.95),
                self.pct(0.99),
                self.pct(1.0)
            )
        }
    }

    struct Gpu {
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        device: wgpu::Device,
        queue: wgpu::Queue,
        config: wgpu::SurfaceConfiguration,
        renderer: CanvasRenderer,
    }

    struct App {
        gpu: Option<Gpu>,
        scene: Scene,
        start: Instant,
        secs: f32,
        stress: usize,
        step: u32,
        pending: Option<Instant>,
        last_frame: Option<Instant>,
        interval: Stats,
        cpu: Stats,
        latency: Stats,
        t_main: Instant,
        first_frame_reported: bool,
    }

    impl ApplicationHandler<()> for App {
        fn resumed(&mut self, el: &ActiveEventLoop) {
            if self.gpu.is_some() {
                return;
            }
            let window = Arc::new(
                el.create_window(Window::default_attributes().with_title("Dowze Note S1 — baseline winit+wgpu").with_inner_size(winit::dpi::LogicalSize::new(1280.0, 820.0)))
                    .expect("window"),
            );
            let instance = wgpu::Instance::default();
            let surface = instance.create_surface(window.clone()).expect("surface");
            let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            }))
            .expect("adapter");
            let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("device");
            let size = window.inner_size();
            let caps = surface.get_capabilities(&adapter);
            let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
            let config = wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format,
                width: size.width.max(1),
                height: size.height.max(1),
                present_mode: wgpu::PresentMode::AutoVsync,
                desired_maximum_frame_latency: 2,
                alpha_mode: caps.alpha_modes[0],
                view_formats: vec![],
                color_space: Default::default(),
            };
            surface.configure(&device, &config);
            let renderer = CanvasRenderer::new(&device, format);
            if self.stress > 0 {
                let s = window.scale_factor() as f32;
                self.scene.add_synthetic(self.stress, size.width as f32 / s, size.height as f32 / s);
            }
            self.gpu = Some(Gpu { window, surface, device, queue, config, renderer });
            self.start = Instant::now();
        }

        fn user_event(&mut self, el: &ActiveEventLoop, _: ()) {
            // Synthetic pointer sample.
            let Some(g) = self.gpu.as_ref() else { return };
            let el_s = self.start.elapsed().as_secs_f32();
            if el_s < 0.5 {
                return;
            }
            if el_s > self.secs + 0.5 {
                if self.step == u32::MAX {
                    return;
                }
                self.step = u32::MAX;
                println!(
                    "{{\"baseline\": true, \"segments\": {}, \"scale_factor\": {}, \"fps_median\": {:.1}, \"frame_interval_ms\": {}, \"frame_cpu_ms\": {}, \"input_to_frame_ms\": {}}}",
                    self.scene.segment_count(),
                    g.window.scale_factor(),
                    1000.0 / self.interval.pct(0.5).max(0.001),
                    self.interval.json(),
                    self.cpu.json(),
                    self.latency.json()
                );
                el.exit();
                return;
            }
            let s = g.window.scale_factor() as f32;
            let (w, h) = (g.config.width as f32 / s, g.config.height as f32 / s);
            let n = self.step;
            self.step += 1;
            let a = n as f32 * 0.05;
            let r = 40.0 + (n % 400) as f32 * 0.6;
            let p = [w * 0.5 + a.cos() * r.min(w * 0.4), h * 0.55 + a.sin() * r.min(h * 0.4)];
            if n.is_multiple_of(400) {
                if let Some(c) = self.scene.current.take() {
                    self.scene.strokes.push(c);
                }
                self.scene.current = Some(Stroke { points: vec![p], width: 2.8, color: [0.1, 0.1, 0.12, 1.0] });
            } else if let Some(c) = self.scene.current.as_mut() {
                c.points.push(p);
            }
            self.scene.pointer = p;
            if self.pending.is_none() {
                self.pending = Some(Instant::now());
            }
            g.window.request_redraw();
        }

        fn window_event(&mut self, el: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
            let Some(g) = self.gpu.as_mut() else { return };
            match event {
                WindowEvent::CloseRequested => el.exit(),
                WindowEvent::Resized(sz) => {
                    g.config.width = sz.width.max(1);
                    g.config.height = sz.height.max(1);
                    g.surface.configure(&g.device, &g.config);
                }
                WindowEvent::RedrawRequested => {
                    let frame = match g.surface.get_current_texture() {
                        wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
                        _ => {
                            g.window.request_redraw();
                            return;
                        }
                    };
                    let t0 = Instant::now();
                    let view = frame.texture.create_view(&Default::default());
                    let s = g.window.scale_factor() as f32;
                    let time = self.start.elapsed().as_secs_f32();
                    g.renderer.render(&g.device, &g.queue, &view, (g.config.width, g.config.height), s, time, false, &self.scene);
                    let now = Instant::now();
                    self.cpu.0.push(now.duration_since(t0).as_secs_f32() * 1000.0);
                    if let Some(l) = self.last_frame {
                        self.interval.0.push(now.duration_since(l).as_secs_f32() * 1000.0);
                    }
                    self.last_frame = Some(now);
                    if let Some(t) = self.pending.take() {
                        self.latency.0.push(now.duration_since(t).as_secs_f32() * 1000.0);
                    }
                    g.queue.present(frame);
                    if !self.first_frame_reported {
                        self.first_frame_reported = true;
                        println!("{{\"baseline_startup_first_frame_ms\": {:.1}}}", self.t_main.elapsed().as_secs_f32() * 1000.0);
                    }
                    g.window.request_redraw();
                }
                _ => {}
            }
        }
    }

    pub fn main() {
        let t_main = Instant::now();
        let mut args = std::env::args().skip(1);
        let secs = args.next().and_then(|v| v.parse().ok()).unwrap_or(5.0);
        let stress = args.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let el = EventLoop::<()>::with_user_event().build().expect("event loop");
        let proxy: EventLoopProxy<()> = el.create_proxy();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_millis(4));
                if proxy.send_event(()).is_err() {
                    break;
                }
            }
        });
        let mut app = App {
            gpu: None,
            scene: Scene::default(),
            start: Instant::now(),
            secs,
            stress,
            step: 0,
            pending: None,
            last_frame: None,
            interval: Stats::default(),
            cpu: Stats::default(),
            latency: Stats::default(),
            t_main,
            first_frame_reported: false,
        };
        el.run_app(&mut app).expect("run");
    }
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn main() {
    imp::main();
}

#[cfg(any(target_arch = "wasm32", target_os = "android"))]
fn main() {}
