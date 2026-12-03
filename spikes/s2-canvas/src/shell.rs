//! Coquille winit (macOS et web) : fenêtre, surface wgpu, clavier, défilement, zoom.
//!
//! Sur le web, le stylet est lu directement en `PointerEvent` (voir `web_input.rs`) pour avoir
//! la pression, l'inclinaison et `getCoalescedEvents()` / `getPredictedEvents()`.

use crate::canvas::{Canvas, PagePointer, STABILIZATION_LEVELS};
use crate::record::{Phase, RecEvent, Recording};
use crate::tools::ToolSlot;
use nb_ink::{vec2, InkConstants, InputSample, Vec2};
use nb_render::wgpu;
use nb_render::{pick_sample_count, Flair, Page, Renderer};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{Window, WindowId};

/// Options de lancement.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    pub vsync: bool,
    pub direct: bool,
    pub stress: bool,
    /// Web : forcer WebGL2 (sinon WebGPU s'il existe).
    pub force_webgl: bool,
    /// Lancer le rejeu synthétique dès le démarrage.
    pub auto_replay: bool,
    /// Quitter après ce nombre de secondes (0 = jamais) en imprimant les statistiques.
    pub quit_after_s: f32,
}

struct Gpu {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    config: wgpu::SurfaceConfiguration,
}

/// Horloge en ms : `performance.now()` sur le web (même base que `PointerEvent.timeStamp`),
/// `Instant` monotone en natif.
pub fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.performance()).map(|p| p.now()).unwrap_or(0.0)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::sync::OnceLock;
        static START: OnceLock<std::time::Instant> = OnceLock::new();
        START.get_or_init(std::time::Instant::now).elapsed().as_secs_f64() * 1000.0
    }
}

struct Replay {
    rec: Recording,
    idx: usize,
    offset: f64,
}

type Ready = Rc<RefCell<Option<(Gpu, Canvas)>>>;

pub struct Shell {
    opts: Options,
    window: Option<Arc<Window>>,
    gpu: Option<Gpu>,
    canvas: Option<Canvas>,
    ready: Ready,
    mods: ModifiersState,
    cursor_px: Vec2,
    #[cfg(not(target_arch = "wasm32"))]
    mouse_down: bool,
    space: bool,
    panning: Option<Vec2>,
    last_title: f64,
    last_report: f64,
    replay: Option<Replay>,
    skipped: u64,
    occluded: bool,
    #[cfg(target_arch = "wasm32")]
    web_queue: crate::web_input::Queue,
}

impl Shell {
    pub fn new(opts: Options) -> Self {
        Self {
            opts,
            window: None,
            gpu: None,
            canvas: None,
            ready: Rc::new(RefCell::new(None)),
            mods: ModifiersState::empty(),
            cursor_px: Vec2::ZERO,
            #[cfg(not(target_arch = "wasm32"))]
            mouse_down: false,
            space: false,
            panning: None,
            last_title: 0.0,
            last_report: 0.0,
            replay: None,
            skipped: 0,
            occluded: false,
            #[cfg(target_arch = "wasm32")]
            web_queue: Default::default(),
        }
    }

    fn redraw(&self) {
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn sample_at(&self, px: Vec2, t: f64) -> InputSample {
        let c = self.canvas.as_ref().unwrap();
        let p = c.screen_to_page(px);
        InputSample::new(p.x, p.y, t)
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn mouse_pointer(&mut self, phase: Phase) {
        let t = now_ms();
        let s = self.sample_at(self.cursor_px, t);
        if let Some(c) = self.canvas.as_mut() {
            c.pointer(PagePointer { phase, samples: vec![s], predicted: vec![] });
        }
    }

    fn frame(&mut self) {
        let fresh = self.ready.borrow_mut().take();
        if let Some((g, c)) = fresh {
            self.gpu = Some(g);
            self.canvas = Some(c);
            if self.opts.auto_replay {
                self.start_replay();
            }
        }
        #[cfg(target_arch = "wasm32")]
        self.drain_web_input();
        self.pump_replay();
        let (Some(g), Some(c)) = (self.gpu.as_mut(), self.canvas.as_mut()) else { return };
        // La taille a pu changer pendant l'initialisation asynchrone (web) : on resynchronise.
        if let Some(w) = &self.window {
            let s = w.inner_size();
            let s = (s.width.max(1), s.height.max(1));
            if s != (g.config.width, g.config.height) {
                g.config.width = s.0;
                g.config.height = s.1;
                g.surface.configure(&g.device, &g.config);
                c.resize(s);
            }
        }
        let now = now_ms();
        let continuous = c.tick(now);
        let frame = match g.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                g.surface.configure(&g.device, &g.config);
                self.redraw();
                return;
            }
            wgpu::CurrentSurfaceTexture::Occluded => {
                // Fenêtre masquée : on attend `WindowEvent::Occluded(false)` au lieu de boucler.
                self.skipped += 1;
                if self.skipped == 1 {
                    log::warn!("fenêtre masquée : rendu suspendu jusqu'à ce qu'elle soit visible");
                }
                self.occluded = true;
                return;
            }
            _ => {
                self.redraw();
                return;
            }
        };
        let view = frame.texture.create_view(&Default::default());
        let t0 = now_ms();
        let stats = c.render(&view, now);
        let t1 = now_ms();
        c.renderer.queue().present(frame);
        let t2 = now_ms();
        c.presented(t2);
        c.cpu_ms.record((t1 - t0) as f32);
        c.frame_ms.record((t2 - t0) as f32);
        if t2 - self.last_title > 500.0 {
            self.last_title = t2;
            let line = format!("{} · tuiles {}/{} (niv. {})", c.status_line(), stats.tiles_cached, stats.tiles_visible, stats.level);
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(w) = &self.window {
                w.set_title(&format!("Dowze Note S2 — {line}"));
            }
            #[cfg(target_arch = "wasm32")]
            crate::web_input::set_status(&line);
        }
        if t2 - self.last_report > 10_000.0 && !c.latency.is_empty() {
            self.last_report = t2;
            log::info!("latence entrée→présentation : {}", c.latency.summary());
            log::info!("temps d'image (rendu+présentation) : {}", c.frame_ms.summary());
        }
        if continuous || self.replay.is_some() {
            self.redraw();
        }
    }

    fn pump_replay(&mut self) {
        let Some(rp) = self.replay.as_mut() else { return };
        let Some(c) = self.canvas.as_mut() else { return };
        let now = now_ms();
        while rp.idx < rp.rec.events.len() {
            match &rp.rec.events[rp.idx] {
                RecEvent::Tool(t) => c.set_tool(*t),
                RecEvent::Pointer { phase, samples, predicted } => {
                    let t = samples.first().map(|s| s.t).unwrap_or(0.0) + rp.offset;
                    if t > now {
                        break;
                    }
                    let shift = |v: &Vec<InputSample>| v.iter().map(|s| InputSample { t: s.t + rp.offset, ..*s }).collect::<Vec<_>>();
                    c.pointer(PagePointer { phase: *phase, samples: shift(samples), predicted: shift(predicted) });
                }
            }
            rp.idx += 1;
        }
        if rp.idx >= rp.rec.events.len() {
            log::info!("rejeu terminé — latence : {}", c.latency.summary());
            self.replay = None;
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn drain_web_input(&mut self) {
        let events: Vec<_> = self.web_queue.borrow_mut().drain(..).collect();
        for ev in events {
            let dpr = web_sys::window().map(|w| w.device_pixel_ratio()).unwrap_or(1.0) as f32;
            let to_px = |s: &crate::web_input::RawSample| vec2(s.x * dpr, s.y * dpr);
            if ev.button == 1 || self.space || self.panning.is_some() {
                // Panoramique (bouton du milieu ou espace).
                let Some(last) = ev.samples.last() else { continue };
                let p = to_px(last);
                match ev.phase {
                    Phase::Down => self.panning = Some(p),
                    Phase::Move => {
                        if let (Some(prev), Some(c)) = (self.panning, self.canvas.as_mut()) {
                            c.camera.pan_px(p - prev);
                            self.panning = Some(p);
                        }
                    }
                    Phase::Up => self.panning = None,
                }
                continue;
            }
            let Some(c) = self.canvas.as_mut() else { continue };
            let conv = |v: &[crate::web_input::RawSample], predicted: bool| -> Vec<InputSample> {
                v.iter()
                    .map(|s| {
                        let p = c.screen_to_page(to_px(s));
                        let mut x = s.to_sample(p);
                        if predicted {
                            x = x.predicted();
                        }
                        x
                    })
                    .collect()
            };
            let samples = conv(&ev.samples, false);
            let predicted = conv(&ev.predicted, true);
            if ev.phase == Phase::Move && !ev.down {
                if let Some(s) = samples.last() {
                    c.hover = Some(s.pos());
                }
                continue;
            }
            if !samples.is_empty() {
                c.pointer(PagePointer { phase: ev.phase, samples, predicted });
            }
        }
    }

    fn start_replay(&mut self) {
        let Some(c) = self.canvas.as_mut() else { return };
        let rec = c.last_recording.clone().unwrap_or_else(|| Recording::synthetic(6, 80.0));
        let first = rec.events.iter().find_map(|e| match e {
            RecEvent::Pointer { samples, .. } => samples.first().map(|s| s.t),
            _ => None,
        });
        let offset = now_ms() + 100.0 - first.unwrap_or(0.0);
        c.latency.clear();
        c.frame_ms.clear();
        log::info!("rejeu de {} événements ({:.1} s)", rec.events.len(), rec.duration_ms() / 1000.0);
        self.replay = Some(Replay { rec, idx: 0, offset });
        self.redraw();
    }

    fn key(&mut self, key: &Key, event_loop: &ActiveEventLoop) {
        let cmd = self.mods.super_key() || self.mods.control_key();
        let shift = self.mods.shift_key();
        let Some(c) = self.canvas.as_mut() else { return };
        match key {
            Key::Character(s) => match s.as_str() {
                d @ ("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9") => {
                    let i: usize = d.parse::<usize>().unwrap() - 1;
                    c.set_tool(ToolSlot::DIGITS[i]);
                }
                "z" | "Z" if cmd && shift => {
                    c.doc.redo(&mut c.renderer);
                }
                "z" | "Z" if cmd => {
                    c.doc.undo(&mut c.renderer);
                }
                "y" | "Y" if cmd => {
                    c.doc.redo(&mut c.renderer);
                }
                "e" | "E" => c.set_tool(if shift { ToolSlot::EraserWhole } else { ToolSlot::EraserPartial }),
                "l" | "L" => c.set_tool(ToolSlot::Lasso),
                "u" | "U" => c.ruler = if c.ruler.is_some() { None } else { Some(nb_ink::tools::Ruler { center: c.camera.screen_to_page(vec2(c.camera.size_px.0 as f32 * 0.5, c.camera.size_px.1 as f32 * 0.4)), ..Default::default() }) },
                "a" | "A" => {
                    if let Some(r) = c.ruler.as_mut() {
                        r.snap_next_45();
                    }
                }
                "z" => c.toggle_zoom_view(),
                "w" | "W" => c.cycle_layout(),
                "k" | "K" => c.shape_detection = !c.shape_detection,
                "0" => c.set_tool(ToolSlot::EraserPartial),
                "]" | "+" | "=" => {
                    if c.slot.is_eraser() {
                        c.eraser_size_step(1)
                    } else {
                        c.width_step(1)
                    }
                }
                "[" | "-" => {
                    if c.slot.is_eraser() {
                        c.eraser_size_step(-1)
                    } else {
                        c.width_step(-1)
                    }
                }
                "c" | "C" => c.next_color(),
                "s" | "S" => c.stabilization = (c.stabilization + 1) % STABILIZATION_LEVELS.len(),
                "p" | "P" => c.prediction = !c.prediction,
                "g" | "G" => c.cycle_paper(),
                "h" | "H" => c.hud = !c.hud,
                "f" | "F" => c.fit_page(),
                "d" | "D" => {
                    c.renderer.opts.use_tiles = !c.renderer.opts.use_tiles;
                    log::info!("tuiles : {}", c.renderer.opts.use_tiles);
                }
                "t" | "T" => {
                    let ms = c.toggle_stress(10_000, now_ms);
                    let st = c.renderer.store_stats();
                    log::info!(
                        "page de stress : {} traits en {:.0} ms ({} sommets, {:.1} Mo GPU, {:.1} Ko encodés)",
                        c.doc.len(),
                        ms,
                        st.vertices,
                        st.gpu_bytes as f64 / 1e6,
                        c.doc.encoded_bytes as f64 / 1024.0
                    );
                }
                "r" | "R" => {
                    if let Some(rec) = c.recording.take() {
                        log::info!("enregistrement arrêté : {} événements", rec.events.len());
                        #[cfg(not(target_arch = "wasm32"))]
                        {
                            let _ = std::fs::write("s2-recording.txt", rec.to_text());
                            log::info!("écrit s2-recording.txt");
                        }
                        c.last_recording = Some(rec);
                    } else {
                        let mut rec = Recording::default();
                        rec.events.push(RecEvent::Tool(c.slot));
                        c.recording = Some(rec);
                        log::info!("enregistrement…");
                    }
                }
                "y" | "Y" => {
                    self.start_replay();
                    return;
                }
                "i" | "I" => {
                    println!("\n{}", c.status_line());
                    println!("latence entrée→présentation : {}\n{}", c.latency.summary(), c.latency.ascii(2.0, 15));
                    println!("rendu+présentation : {}\n{}", c.frame_ms.summary(), c.frame_ms.ascii(1.0, 17));
                }
                "q" | "Q" if cmd => event_loop.exit(),
                _ => {}
            },
            Key::Named(NamedKey::Space) => self.space = true,
            Key::Named(NamedKey::Escape) => {
                c.doc.clear(&mut c.renderer);
                c.stress_loaded = false;
            }
            _ => {}
        }
        self.redraw();
    }

    fn print_final_stats(&self) {
        if let Some(c) = &self.canvas {
            println!("\n=== Dowze Note S2 — statistiques de session ===");
            println!("latence entrée→présentation : {}", c.latency.summary());
            println!("{}", c.latency.ascii(2.0, 15));
            println!("rendu+présentation : {}", c.frame_ms.summary());
            println!("CPU rendu : {}", c.cpu_ms.summary());
        }
    }
}

async fn init_gpu(window: Arc<Window>, opts: Options) -> Result<(Gpu, Canvas), String> {
    let size = window.inner_size();
    let size = (size.width.max(1), size.height.max(1));
    let desc = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    #[cfg(target_arch = "wasm32")]
    let instance = {
        let mut desc = desc;
        desc.backends = if opts.force_webgl { wgpu::Backends::GL } else { wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL };
        let has_webgpu = crate::web_input::has_webgpu() && !opts.force_webgl;
        if !has_webgpu {
            // WebGL2 : on crée nous-mêmes le contexte avec l'indice « desynchronized »
            // (rendu à faible latence) ; wgpu réutilise ce contexte.
            crate::web_input::prepare_low_latency_webgl(&window);
        }
        wgpu::util::new_instance_with_webgpu_detection(desc).await
    };
    #[cfg(not(target_arch = "wasm32"))]
    let instance = wgpu::Instance::new(desc);
    let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
    let (adapter, device, queue) = nb_render::gpu::request_device(&instance, Some(&surface)).await?;
    let caps = surface.get_capabilities(&adapter);
    let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
    let present_mode = if opts.vsync {
        wgpu::PresentMode::AutoVsync
    } else if caps.present_modes.contains(&wgpu::PresentMode::Mailbox) {
        wgpu::PresentMode::Mailbox
    } else {
        wgpu::PresentMode::AutoNoVsync
    };
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: size.0,
        height: size.1,
        present_mode,
        desired_maximum_frame_latency: 1,
        alpha_mode: caps.alpha_modes[0],
        view_formats: vec![],
        ..surface.get_default_config(&adapter, size.0, size.1).ok_or("surface non configurable")?
    };
    surface.configure(&device, &config);
    let info = adapter.get_info();
    let samples = pick_sample_count(&adapter, format);
    log::info!("GPU {} ({:?}), format {:?}, présentation {:?}, MSAA ×{samples}", info.name, info.backend, format, present_mode);
    #[cfg(target_arch = "wasm32")]
    crate::web_input::set_backend(&format!("{:?} · {} · MSAA ×{samples}", info.backend, info.name));
    let c = InkConstants::default();
    let mut renderer = Renderer::new(&device, &queue, format, samples, Page::letter(&c, Flair::Lines), &c);
    renderer.opts.use_tiles = !opts.direct;
    let mut canvas = Canvas::new(renderer, c, size);
    if opts.stress {
        canvas.toggle_stress(10_000, now_ms);
    }
    Ok((Gpu { surface, device, config }, canvas))
}

impl ApplicationHandler for Shell {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes().with_title("Dowze Note S2").with_inner_size(winit::dpi::LogicalSize::new(1100.0, 900.0));
        #[cfg(target_arch = "wasm32")]
        let attrs = {
            use winit::platform::web::WindowAttributesExtWebSys;
            attrs.with_append(true)
        };
        let window = Arc::new(event_loop.create_window(attrs).expect("fenêtre"));
        window.focus_window();
        self.window = Some(window.clone());
        #[cfg(target_arch = "wasm32")]
        {
            self.web_queue = crate::web_input::install(&window);
            let ready = self.ready.clone();
            let opts = self.opts;
            let w = window.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match init_gpu(w.clone(), opts).await {
                    Ok(v) => {
                        *ready.borrow_mut() = Some(v);
                        w.request_redraw();
                    }
                    Err(e) => log::error!("init GPU : {e}"),
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            match pollster::block_on(init_gpu(window.clone(), self.opts)) {
                Ok(v) => *self.ready.borrow_mut() = Some(v),
                Err(e) => {
                    log::error!("init GPU : {e}");
                    event_loop.exit();
                }
            }
            window.request_redraw();
        }
        event_loop.set_control_flow(ControlFlow::Wait);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.print_final_stats();
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(g) = self.gpu.as_mut() {
                    g.config.width = size.width.max(1);
                    g.config.height = size.height.max(1);
                    g.surface.configure(&g.device, &g.config);
                }
                if let Some(c) = self.canvas.as_mut() {
                    c.resize((size.width.max(1), size.height.max(1)));
                }
                self.redraw();
            }
            WindowEvent::RedrawRequested => self.frame(),
            WindowEvent::Occluded(o) => {
                self.occluded = o;
                if !o {
                    self.redraw();
                }
            }
            WindowEvent::ModifiersChanged(m) => self.mods = m.state(),
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed {
                    self.key(&event.logical_key, event_loop);
                } else if event.logical_key == Key::Named(NamedKey::Space) {
                    self.space = false;
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let p = vec2(position.x as f32, position.y as f32);
                if let Some(prev) = self.panning {
                    if let Some(c) = self.canvas.as_mut() {
                        c.camera.pan_px(p - prev);
                    }
                    self.panning = Some(p);
                }
                self.cursor_px = p;
                #[cfg(not(target_arch = "wasm32"))]
                if self.panning.is_none() {
                    if self.mouse_down {
                        self.mouse_pointer(Phase::Move);
                    } else if let Some(c) = self.canvas.as_mut() {
                        c.hover = Some(c.camera.screen_to_page(p));
                    }
                }
                self.redraw();
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let pressed = state == ElementState::Pressed;
                if button == MouseButton::Middle || (button == MouseButton::Left && self.space) || (!pressed && self.panning.is_some()) {
                    self.panning = pressed.then_some(self.cursor_px);
                } else if button == MouseButton::Left {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        if pressed && !self.mouse_down {
                            self.mouse_down = true;
                            self.mouse_pointer(Phase::Down);
                        } else if !pressed && self.mouse_down {
                            self.mouse_down = false;
                            self.mouse_pointer(Phase::Up);
                        }
                    }
                }
                self.redraw();
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let zoom_mod = self.mods.control_key() || self.mods.super_key();
                if let Some(c) = self.canvas.as_mut() {
                    match delta {
                        MouseScrollDelta::LineDelta(x, y) => {
                            if zoom_mod {
                                c.camera.zoom_at(self.cursor_px, 1.1f32.powf(y));
                            } else {
                                c.camera.pan_px(vec2(x, y) * 40.0);
                            }
                        }
                        MouseScrollDelta::PixelDelta(d) => {
                            let d = vec2(d.x as f32, d.y as f32);
                            if zoom_mod {
                                c.camera.zoom_at(self.cursor_px, (1.0 + d.y * 0.01).clamp(0.5, 2.0));
                            } else {
                                c.camera.pan_px(d);
                            }
                        }
                    }
                }
                self.redraw();
            }
            WindowEvent::PinchGesture { delta, .. } => {
                if let Some(c) = self.canvas.as_mut() {
                    c.camera.zoom_at(self.cursor_px, (1.0 + delta as f32).clamp(0.5, 2.0));
                }
                self.redraw();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.opts.quit_after_s > 0.0 && now_ms() > self.opts.quit_after_s as f64 * 1000.0 && !event_loop.exiting() {
            self.print_final_stats();
            event_loop.exit();
            return;
        }
        if !self.occluded && (self.replay.is_some() || self.canvas.as_ref().is_some_and(|c| c.is_drawing())) {
            self.redraw();
        }
        #[cfg(target_arch = "wasm32")]
        if !self.web_queue.borrow().is_empty() {
            self.redraw();
        }
    }
}

/// Lance l'application (bloquant en natif ; rend la main au navigateur sur le web).
pub fn run(opts: Options) {
    let event_loop = winit::event_loop::EventLoop::new().expect("boucle d'événements");
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut shell = Shell::new(opts);
        event_loop.run_app(&mut shell).expect("exécution");
    }
    #[cfg(target_arch = "wasm32")]
    {
        use winit::platform::web::EventLoopExtWebSys;
        event_loop.spawn_app(Shell::new(opts));
    }
}
