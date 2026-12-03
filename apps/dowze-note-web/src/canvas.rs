//! Canevas d'écriture : `<canvas id="ink">` piloté par nb-render (WebGPU, repli WebGL2) via
//! `nb_app::canvas::CanvasView`. Entrées `PointerEvent` lues directement (pression,
//! inclinaison, échantillons fusionnés `getCoalescedEvents()` et prédits
//! `getPredictedEvents()`), contexte WebGL2 `desynchronized` — code repris de
//! `spikes/s2-canvas/src/web_input.rs`. Instrumentation : latence entrée → présentation
//! (horodatage de l'événement → retour de `present()`), temps CPU par image.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use nb_app::canvas::{CanvasView, Readback, ThumbnailArea};
use nb_app::types::{PointerEvent as AppPointer, PointerKind, PointerPhase, PointerSample};
use nb_render::wgpu;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, PointerEvent};

use crate::core::{self, with};
use crate::stats::Histogram;
use crate::util::{perf_now, window};

struct Gpu {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    /// Canevas du panneau de gauche (ou unique).
    view: CanvasView,
    /// Vue partagée : canevas du panneau de droite, rendu hors écran puis recopié.
    view_b: Option<CanvasView>,
    off_b: Option<Offscreen>,
    blit: Option<Blit>,
    samples: u32,
    backend: String,
}

/// Cible hors écran du panneau de droite.
struct Offscreen {
    size: (u32, u32),
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

/// Recopie d'une texture dans un rectangle de la surface (vue partagée).
struct Blit {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

const BLIT_WGSL: &str = r#"
@group(0) @binding(0) var t: texture_2d<f32>;
@group(0) @binding(1) var s: sampler;
struct V { @builtin(position) p: vec4f, @location(0) uv: vec2f };
@vertex fn vs(@builtin(vertex_index) i: u32) -> V {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  var o: V;
  o.p = vec4f(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
  o.uv = vec2f(x, y);
  return o;
}
@fragment fn fs(v: V) -> @location(0) vec4f { return textureSample(t, s, v.uv); }
"#;

fn make_blit(device: &wgpu::Device, format: wgpu::TextureFormat) -> Blit {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("dowze-note recopie"), source: wgpu::ShaderSource::Wgsl(BLIT_WGSL.into()) });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("dowze-note recopie"),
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
    let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("dowze-note recopie"), bind_group_layouts: &[Some(&layout)], immediate_size: 0 });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("dowze-note recopie"),
        layout: Some(&pl),
        vertex: wgpu::VertexState { module: &shader, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState { module: &shader, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
        multiview_mask: None,
        cache: None,
    });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("dowze-note recopie"), mag_filter: wgpu::FilterMode::Nearest, min_filter: wgpu::FilterMode::Nearest, ..Default::default() });
    Blit { pipeline, layout, sampler }
}

/// Écart (px CSS) entre les deux panneaux de la vue partagée.
const SPLIT_GAP: f32 = 8.0;

/// Panneaux (x, largeur) en px CSS pour une largeur de canevas `w`.
fn panes(w: f32, split: bool) -> [(f32, f32); 2] {
    if !split {
        return [(0.0, w), (w, 0.0)];
    }
    let lw = ((w - SPLIT_GAP) * 0.5).floor().max(1.0);
    [(0.0, lw), (lw + SPLIT_GAP, (w - lw - SPLIT_GAP).max(1.0))]
}

/// Événement brut en file (pixels CSS relatifs au canevas).
#[derive(Clone, Debug)]
struct Raw {
    phase: PointerPhase,
    button: i16,
    samples: Vec<PointerSample>,
    predicted: Vec<PointerSample>,
    shift: bool,
    command: bool,
}

#[derive(Clone, Debug, PartialEq, Default)]
struct ChromeKey {
    undo: bool,
    redo: bool,
    page: usize,
    pages: usize,
    zoom: i32,
    sel: usize,
    banner: Option<String>,
    drawing: bool,
    text: Option<String>,
    crop: bool,
}

struct Engine {
    canvas: HtmlCanvasElement,
    gpu: Option<Gpu>,
    input: VecDeque<Raw>,
    scheduled: bool,
    css: (f32, f32),
    dpr: f32,
    resized: bool,
    pan: Option<(f32, f32)>,
    space: bool,
    pending_inputs: Vec<f64>,
    pub latency: Histogram,
    pub cpu: Histogram,
    pub frame_gap: Histogram,
    pub queue_wait: Histogram,
    long_gaps: u32,
    last_frame: f64,
    chrome: ChromeKey,
    /// Vue partagée au dernier tour (redimensionnement des panneaux).
    split: bool,
    /// Panneau (droite ?) du geste en cours.
    gesture_right: Option<bool>,
    /// Échange des canevas demandé (panneaux échangés).
    swap_views: bool,
    pdf_key_b: String,
    /// Pipette (repli sans EyeDropper) : point à relire dans la prochaine image (px CSS).
    pick: Option<(f32, f32)>,
    /// Vignettes en cours de relecture.
    thumbs: Vec<PendingThumb>,
    note: Option<nb_model::ids::Uuid>,
    pdf_key: String,
    /// Dernière entrée de pointeur (ms) : pas de rendu de tuiles PDF pendant l'écriture.
    last_input: f64,
    replay: Option<Replay>,
    first_frame_logged: bool,
}

thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
    /// Pipette armée : le prochain appui sur le canevas lit la couleur.
    static PICK_ARMED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Pipette sans l'API EyeDropper : le prochain appui sur le canevas lit le pixel de la surface.
pub fn arm_pick() {
    PICK_ARMED.with(|p| p.set(true));
}

fn with_engine<R>(f: impl FnOnce(&mut Engine) -> R) -> Option<R> {
    ENGINE.with(|e| e.try_borrow_mut().ok().and_then(|mut g| g.as_mut().map(f)))
}

/// Nom du moteur GPU (réglages › à propos).
pub fn backend_name() -> String {
    with_engine(|e| e.gpu.as_ref().map(|g| g.backend.clone())).flatten().unwrap_or_else(|| "initialisation…".into())
}

fn has_webgpu() -> bool {
    js_sys::Reflect::get(&window().navigator(), &JsValue::from_str("gpu")).map(|v| !v.is_undefined()).unwrap_or(false)
}

/// Contexte WebGL2 `desynchronized` créé avant wgpu (rendu à faible latence).
fn prepare_low_latency_webgl(canvas: &HtmlCanvasElement) {
    let opts = js_sys::Object::new();
    let set = |k: &str, v: JsValue| {
        let _ = js_sys::Reflect::set(&opts, &JsValue::from_str(k), &v);
    };
    set("desynchronized", JsValue::TRUE);
    set("antialias", JsValue::FALSE);
    set("alpha", JsValue::FALSE);
    set("depth", JsValue::FALSE);
    set("stencil", JsValue::FALSE);
    set("preserveDrawingBuffer", JsValue::FALSE);
    set("powerPreference", JsValue::from_str("high-performance"));
    match canvas.get_context_with_context_options("webgl2", &opts) {
        Ok(Some(_)) => log::info!("WebGL2 : contexte « desynchronized » créé"),
        _ => log::warn!("WebGL2 : contexte desynchronized indisponible"),
    }
}

/// Installe le canevas (une fois) : écouteurs, observation de taille, initialisation GPU.
pub fn mount() {
    if ENGINE.with(|e| e.borrow().is_some()) {
        request_redraw();
        return;
    }
    let Some(canvas) = crate::util::document().get_element_by_id("ink").and_then(|e| e.dyn_into::<HtmlCanvasElement>().ok()) else { return };
    let dpr = window().device_pixel_ratio() as f32;
    ENGINE.with(|e| {
        *e.borrow_mut() = Some(Engine {
            canvas: canvas.clone(),
            gpu: None,
            input: VecDeque::new(),
            scheduled: false,
            css: (1.0, 1.0),
            dpr,
            resized: true,
            pan: None,
            space: false,
            pending_inputs: Vec::new(),
            latency: Histogram::new(20_000),
            cpu: Histogram::new(20_000),
            frame_gap: Histogram::new(20_000),
            queue_wait: Histogram::new(20_000),
            long_gaps: 0,
            last_frame: 0.0,
            chrome: ChromeKey::default(),
            split: false,
            gesture_right: None,
            swap_views: false,
            pdf_key_b: String::new(),
            pick: None,
            thumbs: Vec::new(),
            note: None,
            pdf_key: String::new(),
            last_input: 0.0,
            replay: None,
            first_frame_logged: false,
        })
    });
    install_listeners(&canvas);
    install_resize(&canvas);
    expose_hooks();
    let c2 = canvas.clone();
    wasm_bindgen_futures::spawn_local(async move {
        match init_gpu(c2).await {
            Ok(g) => {
                log::info!("GPU : {}", g.backend);
                with_engine(|e| e.gpu = Some(g));
                core::with(|c| c.gpu_error = None);
                attach_note();
                core::refresh();
            }
            Err(err) => {
                log::error!("GPU indisponible : {err}");
                core::with(|c| c.gpu_error = Some(err));
                core::refresh();
            }
        }
    });
}

async fn init_gpu(canvas: HtmlCanvasElement) -> Result<Gpu, String> {
    let force_webgl = crate::util::query_has("webgl");
    let mut desc = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    desc.backends = if force_webgl { wgpu::Backends::GL } else { wgpu::Backends::BROWSER_WEBGPU | wgpu::Backends::GL };
    if force_webgl || !has_webgpu() {
        prepare_low_latency_webgl(&canvas);
    }
    let instance = wgpu::util::new_instance_with_webgpu_detection(desc).await;
    let w = canvas.width().max(1);
    let h = canvas.height().max(1);
    let surface = instance.create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone())).map_err(|e| e.to_string())?;
    let (adapter, device, queue) = nb_render::gpu::request_device(&instance, Some(&surface)).await?;
    let caps = surface.get_capabilities(&adapter);
    let format = caps.formats.iter().copied().find(|f| !f.is_srgb()).unwrap_or(caps.formats[0]);
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: w,
        height: h,
        present_mode: wgpu::PresentMode::AutoVsync,
        desired_maximum_frame_latency: 1,
        alpha_mode: caps.alpha_modes[0],
        view_formats: vec![],
        ..surface.get_default_config(&adapter, w, h).ok_or(crate::util::t("web-canvas-surface-non-configurable"))?
    };
    surface.configure(&device, &config);
    let samples = nb_render::pick_sample_count(&adapter, format);
    let info = adapter.get_info();
    let backend = format!("{:?} · {} · MSAA ×{samples}", info.backend, if info.name.is_empty() { "navigateur".into() } else { info.name.clone() });
    let mut view = CanvasView::new(&device, &queue, format, samples);
    view.text = Some(crate::text::service());
    // Fonds PDF : fournisseur `pdfworker::WorkerTiles` (tuiles rendues dans un Web Worker),
    // posé par `sync_pdf` ; `CanvasView.pdf` reste vide.
    // Blocs image : octets lus dans le stockage, décodés par nb-app.
    if let Some(p) = crate::persist::get() {
        let client = p.server.client();
        view.set_asset_source(Box::new(move |h| nb_app::store::LibraryStore::asset(&client, h).ok().flatten()));
    }
    let mut g = Gpu { surface, device, queue, config, view, view_b: None, off_b: None, blit: None, samples, backend };
    crate::text::install();
    apply_theme_to(&mut g);
    Ok(g)
}

fn apply_theme_to(g: &mut Gpu) {
    let dark = core::try_with(|c| c.dark()).unwrap_or(false);
    let desk = if dark { [0.078, 0.086, 0.098, 1.0] } else { [0.918, 0.910, 0.886, 1.0] };
    g.view.set_desk(desk);
    if let Some(v) = g.view_b.as_mut() {
        v.set_desk(desk);
    }
}

/// Thème changé : couleur du bureau.
pub fn apply_theme() {
    with_engine(|e| {
        if let Some(g) = e.gpu.as_mut() {
            apply_theme_to(g);
        }
    });
    request_redraw();
}

/// Nouvelle note : état par note remis à zéro.
pub fn attach_note() {
    let note = core::try_with(|c| c.session.as_ref().map(|s| s.ed.note_id)).flatten();
    with_engine(|e| {
        if e.note != note {
            e.note = note;
            e.resized = true;
        }
    });
    request_redraw();
}

/// Panneaux changés (vue partagée ouverte, fermée) : tailles à recalculer.
pub fn resized() {
    with_engine(|e| e.resized = true);
    request_redraw();
}

/// Panneaux échangés : les canevas suivent leur note.
pub fn swap_views() {
    with_engine(|e| {
        e.swap_views = true;
        e.resized = true;
    });
    request_redraw();
}

/// Géométrie du panneau (droite ?) en px CSS : (x, largeur, largeur du canevas, hauteur).
pub fn pane_geometry(right: bool) -> Option<(f32, f32, f32, f32)> {
    with_engine(|e| {
        let p = panes(e.css.0, e.split);
        let (x, w) = p[if right && e.split { 1 } else { 0 }];
        (x, w, e.css.0, e.css.1)
    })
}

pub fn detach_note() {
    with_engine(|e| {
        e.input.clear();
        e.pan = None;
    });
}

/// Demande une image.
pub fn request_redraw() {
    let go = with_engine(|e| {
        if e.scheduled {
            false
        } else {
            e.scheduled = true;
            true
        }
    })
    .unwrap_or(false);
    if go {
        crate::util::request_frame(|_| frame());
    }
}

fn kind_of(ev: &PointerEvent) -> PointerKind {
    match ev.pointer_type().as_str() {
        "pen" => PointerKind::Pen,
        "touch" => PointerKind::Touch,
        _ => PointerKind::Mouse,
    }
}

fn num(ev: &JsValue, key: &str) -> Option<f64> {
    js_sys::Reflect::get(ev, &JsValue::from_str(key)).ok().and_then(|v| v.as_f64())
}

fn sample(ev: &PointerEvent, rect: &web_sys::DomRect) -> PointerSample {
    let kind = kind_of(ev);
    let js: &JsValue = ev.as_ref();
    let (altitude, azimuth) = match (num(js, "altitudeAngle"), num(js, "azimuthAngle")) {
        (Some(alt), Some(az)) if kind == PointerKind::Pen => (Some(alt as f32), Some(az as f32)),
        _ if kind == PointerKind::Pen => {
            let (a, z) = nb_ink::sample::tilt_to_altitude_azimuth(ev.tilt_x() as f32, ev.tilt_y() as f32);
            (Some(a), Some(z))
        }
        _ => (None, None),
    };
    PointerSample {
        x: ev.client_x() as f32 - rect.left() as f32,
        y: ev.client_y() as f32 - rect.top() as f32,
        t: ev.time_stamp(),
        // La souris rapporte 0,5 bouton enfoncé : ignorée (modèle « vitesse »).
        pressure: if kind == PointerKind::Mouse { 1.0 } else { ev.pressure() },
        altitude,
        azimuth,
        kind,
        // Torsion du stylet (Pointer Events niveau 2) : roulis de la plume calligraphique.
        roll: (kind == PointerKind::Pen && ev.twist() != 0).then(|| (ev.twist() as f32).to_radians()),
        estimation: None,
    }
}

fn list(ev: &PointerEvent, method: &str, rect: &web_sys::DomRect) -> Vec<PointerSample> {
    let js: &JsValue = ev.as_ref();
    let Ok(f) = js_sys::Reflect::get(js, &JsValue::from_str(method)) else { return vec![] };
    let Some(f) = f.dyn_ref::<js_sys::Function>() else { return vec![] };
    let Ok(arr) = f.call0(js) else { return vec![] };
    js_sys::Array::from(&arr).iter().filter_map(|e| e.dyn_into::<PointerEvent>().ok()).map(|e| sample(&e, rect)).collect()
}

fn install_listeners(canvas: &HtmlCanvasElement) {
    let down = Rc::new(RefCell::new(false));
    for (name, phase) in [("pointerdown", PointerPhase::Down), ("pointermove", PointerPhase::Move), ("pointerup", PointerPhase::Up), ("pointercancel", PointerPhase::Cancel)] {
        let c = canvas.clone();
        let down = down.clone();
        let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |ev: PointerEvent| {
            let rect = c.get_bounding_client_rect();
            let is_down = *down.borrow();
            match phase {
                PointerPhase::Down => {
                    ev.prevent_default();
                    if PICK_ARMED.with(|p| p.replace(false)) {
                        let (x, y) = (ev.client_x() as f32 - rect.left() as f32, ev.client_y() as f32 - rect.top() as f32);
                        with_engine(|e| e.pick = Some((x, y)));
                        request_redraw();
                        return;
                    }
                    let _ = c.set_pointer_capture(ev.pointer_id());
                    // Outil Texte : le pont IME prend le focus tout de suite (dans le geste), pour
                    // que les premières touches tapées avant l'image suivante ne se perdent pas.
                    if !crate::text::arm_for_pointer() {
                        let _ = c.focus();
                    }
                    *down.borrow_mut() = true;
                }
                PointerPhase::Up | PointerPhase::Cancel => {
                    if !is_down {
                        return;
                    }
                    *down.borrow_mut() = false;
                }
                PointerPhase::Move => {
                    if !is_down {
                        // Survol : la gomme montre son anneau, rien d'autre.
                        return;
                    }
                }
            }
            let mut samples = if phase == PointerPhase::Move { list(&ev, "getCoalescedEvents", &rect) } else { vec![] };
            if samples.is_empty() {
                samples.push(sample(&ev, &rect));
            }
            let predicted = if phase == PointerPhase::Move { list(&ev, "getPredictedEvents", &rect) } else { vec![] };
            let raw = Raw { phase, button: ev.button(), samples, predicted, shift: ev.shift_key(), command: ev.meta_key() || ev.ctrl_key() };
            push_raw(raw);
        });
        let _ = canvas.add_event_listener_with_callback(name, cb.as_ref().unchecked_ref());
        cb.forget();
    }
    // Molette : défilement ; ⌘/Ctrl + molette ou pincement du pavé : zoom.
    let c = canvas.clone();
    let wheel = Closure::<dyn FnMut(web_sys::WheelEvent)>::new(move |ev: web_sys::WheelEvent| {
        ev.prevent_default();
        let rect = c.get_bounding_client_rect();
        let unit = match ev.delta_mode() {
            1 => 16.0,
            2 => 400.0,
            _ => 1.0,
        };
        let (dx, dy) = (ev.delta_x() as f32 * unit, ev.delta_y() as f32 * unit);
        let at = (ev.client_x() as f32 - rect.left() as f32, ev.client_y() as f32 - rect.top() as f32);
        let zoom = ev.ctrl_key() || ev.meta_key();
        // Vue partagée : le panneau sous le pointeur.
        let split = with_engine(|e| (e.split, panes(e.css.0, e.split)[1].0)).unwrap_or((false, 0.0));
        let right = split.0 && at.0 >= split.1;
        with(|c| {
            let s = if right == c.right_focused { c.session.as_mut() } else { c.other.as_mut() };
            if let Some(s) = s {
                let at = (at.0 - s.pane_x, at.1);
                if zoom {
                    s.ed.zoom_by((-dy * 0.01).exp(), at);
                } else {
                    s.ed.scroll_by(dx, dy, perf_now());
                }
            }
        });
        crate::text::view_changed();
        request_redraw();
    });
    let opts = web_sys::AddEventListenerOptions::new();
    opts.set_passive(false);
    let _ = canvas.add_event_listener_with_callback_and_add_event_listener_options("wheel", wheel.as_ref().unchecked_ref(), &opts);
    wheel.forget();
    // Clic droit sur la page : déverrouille ce qui y est verrouillé.
    let cm = Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| {
        e.prevent_default();
        crate::util::set_timeout(0, crate::ui::editor::unlock_page);
    });
    let _ = canvas.add_event_listener_with_callback("contextmenu", cm.as_ref().unchecked_ref());
    cm.forget();
}

fn push_raw(raw: Raw) {
    with_engine(|e| e.input.push_back(raw));
    request_redraw();
}

/// Espace maintenu : main temporaire.
pub fn set_space(down: bool) {
    with_engine(|e| e.space = down);
}

fn install_resize(canvas: &HtmlCanvasElement) {
    let cb = Closure::<dyn FnMut(js_sys::Array)>::new(move |entries: js_sys::Array| {
        for e in entries.iter() {
            let Ok(entry) = e.dyn_into::<web_sys::ResizeObserverEntry>() else { continue };
            let r = entry.content_rect();
            let (w, h) = (r.width() as f32, r.height() as f32);
            with_engine(|e| {
                e.css = (w.max(1.0), h.max(1.0));
                e.dpr = window().device_pixel_ratio() as f32;
                e.resized = true;
            });
        }
        request_redraw();
    });
    if let Ok(ro) = web_sys::ResizeObserver::new(cb.as_ref().unchecked_ref()) {
        ro.observe(canvas);
        std::mem::forget(ro);
    }
    cb.forget();
}

/// Une image : entrées, maintien, synchronisation, rendu, présentation, mesures.
fn frame() {
    let now = perf_now();
    let Some(mut eng) = ENGINE.with(|e| e.borrow_mut().take()) else { return };
    eng.scheduled = false;
    let again = frame_inner(&mut eng, now);
    ENGINE.with(|e| *e.borrow_mut() = Some(eng));
    if again {
        request_redraw();
    }
}

fn frame_inner(e: &mut Engine, now: f64) -> bool {
    let Some(core_rc) = (core::ready()).then(core::core) else { return false };
    let Ok(mut c) = core_rc.try_borrow_mut() else { return true };
    if c.screen != core::Screen::Editor {
        e.input.clear();
        return false;
    }
    let c = &mut *c;
    if c.session.is_none() {
        return false;
    }
    let split = c.other.is_some();
    if split != e.split {
        e.split = split;
        e.resized = true;
    }
    if e.swap_views {
        e.swap_views = false;
        if let Some(g) = e.gpu.as_mut() {
            if let Some(b) = g.view_b.as_mut() {
                std::mem::swap(&mut g.view, b);
                std::mem::swap(&mut e.pdf_key, &mut e.pdf_key_b);
            }
        }
    }
    let mut changed = false;
    let mut want_selection_bar = None;
    let mut text_focus = false;
    let mut open_link: Option<String> = None;
    // Taille.
    if e.resized {
        e.resized = false;
        let (pw, ph) = ((e.css.0 * e.dpr).round().max(1.0) as u32, (e.css.1 * e.dpr).round().max(1.0) as u32);
        if e.canvas.width() != pw || e.canvas.height() != ph {
            e.canvas.set_width(pw);
            e.canvas.set_height(ph);
        }
        if let Some(g) = e.gpu.as_mut() {
            if g.config.width != pw || g.config.height != ph {
                g.config.width = pw;
                g.config.height = ph;
                g.surface.configure(&g.device, &g.config);
            }
        }
        let p = panes(e.css.0, split);
        let rf = c.right_focused;
        for (s, right) in [(c.session.as_mut(), rf), (c.other.as_mut(), !rf)] {
            if let Some(s) = s {
                let (x, w) = p[if right && split { 1 } else { 0 }];
                s.pane_x = x;
                s.ed.resize(w, e.css.1);
            }
        }
        crate::text::view_changed();
    }
    // Entrées.
    let events: Vec<Raw> = e.input.drain(..).collect();
    if !events.is_empty() {
        e.last_input = now;
        crate::audio::stamp(&mut c.session.as_mut().unwrap().ed);
    }
    for mut raw in events {
        if let Some(last) = raw.samples.last() {
            e.pending_inputs.push(last.t);
            e.queue_wait.record((now - last.t).max(0.0) as f32);
        }
        // Vue partagée : le panneau touché devient actif.
        if split {
            if raw.phase == PointerPhase::Down {
                let x = raw.samples.first().map(|s| s.x).unwrap_or(0.0);
                let right = x >= panes(e.css.0, true)[1].0;
                e.gesture_right = Some(right);
                if right != c.right_focused {
                    if let Some(s) = c.session.as_mut() {
                        s.ed.text_end();
                        s.ed.flush(&c.lib.store);
                    }
                    std::mem::swap(&mut c.session, &mut c.other);
                    c.right_focused = right;
                    c.selection_bar = false;
                    c.find = None;
                    c.link_edit = None;
                    for (_, (_, u)) in c.page_thumbs.drain() {
                        let _ = web_sys::Url::revoke_object_url(&u);
                    }
                    core::refresh();
                }
            }
            let dx = c.session.as_ref().map(|s| s.pane_x).unwrap_or(0.0);
            for p in raw.samples.iter_mut().chain(raw.predicted.iter_mut()) {
                p.x -= dx;
            }
            if matches!(raw.phase, PointerPhase::Up | PointerPhase::Cancel) {
                e.gesture_right = None;
            }
        }
        let Some(s) = c.session.as_mut() else { break };
        let read_only = s.read_only;
        // Main : bouton du milieu, espace maintenu, ou onglet en lecture seule.
        let pan_start = raw.phase == PointerPhase::Down && (raw.button == 1 || e.space || read_only);
        if pan_start || e.pan.is_some() {
            let Some(last) = raw.samples.last().copied() else { continue };
            match raw.phase {
                PointerPhase::Down => e.pan = Some((last.x, last.y)),
                PointerPhase::Move => {
                    if let Some((x, y)) = e.pan {
                        s.ed.scroll_by(x - last.x, y - last.y, now);
                        e.pan = Some((last.x, last.y));
                        crate::text::view_changed();
                    }
                }
                _ => e.pan = None,
            }
            continue;
        }
        let ev = AppPointer { phase: raw.phase, samples: raw.samples.clone(), predicted: raw.predicted.clone(), shift: raw.shift, command: raw.command };
        if raw.phase == PointerPhase::Down {
            want_selection_bar = Some(false);
        }
        let had_text = s.ed.text_session.is_some();
        let fx = s.ed.pointer(&ev, now);
        if fx.content_changed {
            changed = true;
        }
        if fx.selection_menu {
            want_selection_bar = Some(true);
        }
        if fx.new_text_box.is_some() || fx.text_focus {
            text_focus = true;
        }
        if had_text != s.ed.text_session.is_some() {
            changed = true;
        }
        if fx.open_link.is_some() {
            open_link = fx.open_link;
        }
    }
    let Some(s) = c.session.as_mut() else { return false };
    if let Some(v) = want_selection_bar {
        c.selection_bar = v && !s.ed.selection.is_empty();
    }
    let t_in = perf_now();
    let mut animate = s.ed.tick(now);
    if changed {
        s.ed.flush(&c.lib.store);
    }
    if let Some(o) = c.other.as_mut() {
        animate |= o.ed.tick(now);
    }
    let t_tick = perf_now();
    if text_focus {
        crate::text::focus();
    } else if changed {
        crate::text::view_changed();
    }
    if let Some(u) = open_link {
        crate::text::open_link(&u);
    }
    let Some(g) = e.gpu.as_mut() else { return false };
    if let Some(r) = &e.replay {
        if r.done && e.input.is_empty() {
            log::info!("rejeu terminé — latence {}", e.latency.short());
        }
    }
    e.replay = e.replay.take().filter(|r| !r.done);
    // Panneaux : gauche (canevas principal), droite (hors écran, recopié).
    let rf = c.right_focused;
    let (left, right) = if rf { (c.other.as_mut(), c.session.as_mut()) } else { (c.session.as_mut(), c.other.as_mut()) };
    let Some(left) = left else { return false };
    sync_pdf(&mut e.pdf_key, &mut g.view, &left.ed);
    let mut playing = crate::audio::before_render(&mut left.ed, &mut g.view);
    if let Some(r) = right.as_ref() {
        if g.view_b.is_none() {
            let mut v = CanvasView::new(&g.device, &g.queue, g.config.format, g.samples);
            v.text = Some(crate::text::service());
            if let Some(p) = crate::persist::get() {
                let client = p.server.client();
                v.set_asset_source(Box::new(move |h| nb_app::store::LibraryStore::asset(&client, h).ok().flatten()));
            }
            g.view_b = Some(v);
            apply_theme_to(g);
        }
        if let Some(vb) = g.view_b.as_mut() {
            sync_pdf(&mut e.pdf_key_b, vb, &r.ed);
        }
    }
    let t_img = perf_now();
    // Rendu.
    let frame = match g.surface.get_current_texture() {
        wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
        wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
            g.surface.configure(&g.device, &g.config);
            return true;
        }
        _ => return true,
    };
    let target = frame.texture.create_view(&Default::default());
    let t0 = perf_now();
    let size_px = (g.config.width, g.config.height);
    let mut pending;
    match right {
        None => {
            g.view.render(&target, size_px, e.dpr, &left.ed, now);
            pending = g.view.pending(&left.ed, size_px, e.dpr);
        }
        Some(r) => {
            let p = panes(e.css.0, true);
            let px = |v: f32| (v * e.dpr).round().max(1.0);
            let (lw, rx, rw) = (px(p[0].1), px(p[1].0), px(p[1].1));
            let lsize = (lw as u32, size_px.1);
            g.view.sync(&left.ed);
            let cam = CanvasView::camera(&left.ed, lsize, e.dpr);
            let live = g.view.live_scene(&left.ed, e.dpr, now);
            g.view.renderer.render_view(&target, size_px, &cam, Some([0.0, 0.0, lw, size_px.1 as f32]), &live, now as f32, true);
            pending = g.view.pending(&left.ed, lsize, e.dpr);
            let rsize = ((rw as u32).min(size_px.0.saturating_sub(rx as u32)).max(1), size_px.1);
            if g.off_b.as_ref().map(|o| o.size) != Some(rsize) {
                let tex = g.device.create_texture(&wgpu::TextureDescriptor {
                    label: Some("dowze-note panneau droit"),
                    size: wgpu::Extent3d { width: rsize.0, height: rsize.1, depth_or_array_layers: 1 },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: g.config.format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                });
                let view = tex.create_view(&Default::default());
                let blit = g.blit.get_or_insert_with(|| make_blit(&g.device, g.config.format));
                let bind = g.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("dowze-note panneau droit"),
                    layout: &blit.layout,
                    entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) }, wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&blit.sampler) }],
                });
                g.off_b = Some(Offscreen { size: rsize, view, bind });
            }
            if let (Some(vb), Some(off), Some(blit)) = (g.view_b.as_mut(), g.off_b.as_ref(), g.blit.as_ref()) {
                playing |= crate::audio::before_render(&mut r.ed, vb);
                vb.render(&off.view, rsize, e.dpr, &r.ed, now);
                pending |= vb.pending(&r.ed, rsize, e.dpr);
                let mut enc = g.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("dowze-note recopie") });
                {
                    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("dowze-note recopie"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &target, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    pass.set_viewport(rx, 0.0, rsize.0 as f32, rsize.1 as f32, 0.0, 1.0);
                    pass.set_pipeline(&blit.pipeline);
                    pass.set_bind_group(0, &off.bind, &[]);
                    pass.draw(0..3, 0..1);
                }
                g.queue.submit([enc.finish()]);
            }
        }
    }
    // Pipette : la surface est configurée en COPY_SRC le temps d'une image, puis le pixel relu.
    if let Some((x, y)) = e.pick {
        if g.config.usage.contains(wgpu::TextureUsages::COPY_SRC) {
            e.pick = None;
            let (px, py) = ((x * e.dpr) as u32, (y * e.dpr) as u32);
            if let Some(rb) = g.view.begin_pixel_readback(&frame.texture, px, py) {
                e.thumbs.push(PendingThumb { target: ThumbTarget::Pick, rb });
                schedule_thumb_poll();
            }
            g.config.usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
            e.resized = true;
            g.config.width = 0;
        } else {
            g.config.usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC;
            g.surface.configure(&g.device, &g.config);
            crate::util::set_timeout(0, request_redraw);
        }
    }
    let t1 = perf_now();
    g.queue.present(frame);
    let t2 = perf_now();
    for t in e.pending_inputs.drain(..) {
        e.latency.record((t2 - t) as f32);
    }
    e.cpu.record((t1 - t0) as f32);
    if t2 - now > 50.0 {
        log::warn!("image lente : {:.0} ms (entrées {:.0}, maintien+journal {:.0}, fonds {:.0}, rendu {:.0}, présentation {:.0})", t2 - now, t_in - now, t_tick - t_in, t_img - t_tick, t1 - t0, t2 - t1);
    }
    if e.last_frame > 0.0 && now - e.last_frame < 100.0 {
        e.frame_gap.record((now - e.last_frame) as f32);
    } else if e.last_frame > 0.0 && !e.latency.is_empty() {
        e.long_gaps += 1;
    }
    e.last_frame = now;
    if !e.first_frame_logged {
        e.first_frame_logged = true;
        crate::util::mark("dowze-note-first-canvas-frame");
    }
    let Some(s) = c.session.as_mut() else { return false };
    // Chrome DOM : redessiné seulement si un état visible a changé.
    let key = ChromeKey {
        undo: s.ed.can_undo(),
        redo: s.ed.can_redo(),
        page: s.ed.current_page(),
        pages: s.ed.pages.len(),
        zoom: s.ed.zoom_percent().round() as i32,
        sel: s.ed.selection.len(),
        banner: s.ed.banner.as_ref().filter(|b| b.until_ms > now).map(|b| b.text.clone()),
        drawing: s.ed.is_drawing(),
        text: crate::text::ui_key(s),
        crop: s.ed.crop.is_some(),
    };
    if key != e.chrome || changed {
        e.chrome = key;
        core::refresh();
    }
    // Demandes de tuiles PDF devenues inutiles (défilement rapide) : annulées dans le worker.
    crate::pdfworker::end_frame();
    if s.ed.thumbnail_due() {
        if begin_note_thumbnail(e, s, rf, false) {
            s.ed.thumbnail_saved();
        } else {
            crate::util::set_timeout(250, request_redraw);
        }
    }
    page_thumbnails(e, c);
    let Some(s) = c.session.as_mut() else { return false };
    animate || pending || playing || !s.ed.laser.is_empty() || e.replay.is_some() || !e.input.is_empty()
}

/// Canevas du panneau actif (droite : celui de la vue partagée).
fn focused_view(g: &mut Gpu, right: bool) -> &mut CanvasView {
    if right {
        if let Some(v) = g.view_b.as_mut() {
            return v;
        }
    }
    &mut g.view
}

/// Vignette en cours de relecture GPU → mémoire (non bloquante).
struct PendingThumb {
    target: ThumbTarget,
    rb: Readback,
}

enum ThumbTarget {
    /// Vignette de la note (bibliothèque).
    Note { note: nb_model::ids::Uuid, id: nb_app::types::Id, site: nb_model::ids::SiteId },
    /// Vignette d'une page (gestionnaire de pages) à la révision donnée.
    Page { note: nb_model::ids::Uuid, index: usize, rev: u64 },
    /// Vignette d'un autocollant.
    Sticker { id: String },
    /// Pixel de la pipette.
    Pick,
}

/// Vignette d'un autocollant (zone de la sélection, rendue hors écran).
pub fn sticker_thumbnail(id: String, area: nb_ink::Rect) {
    let Some(core_rc) = core::ready().then(core::core) else { return };
    let Ok(c) = core_rc.try_borrow() else { return };
    let right = c.right_focused;
    let Some(s) = c.session.as_ref() else { return };
    with_engine(|e| {
        let split = e.split;
        let Some(g) = e.gpu.as_mut() else { return };
        if let Some(rb) = focused_view(g, right && split).begin_thumbnail(&s.ed, ThumbnailArea::Region(area), 160, true) {
            e.thumbs.push(PendingThumb { target: ThumbTarget::Sticker { id }, rb });
            schedule_thumb_poll();
        }
    });
}

fn begin_note_thumbnail(e: &mut Engine, s: &mut crate::core::Session, right: bool, force: bool) -> bool {
    let Some(g) = e.gpu.as_mut() else { return false };
    if e.thumbs.iter().any(|t| matches!(&t.target, ThumbTarget::Note { note, .. } if *note == s.ed.note_id)) {
        return false;
    }
    match focused_view(g, right && e.split).begin_thumbnail(&s.ed, ThumbnailArea::Note, 432, force) {
        Some(rb) => {
            e.thumbs.push(PendingThumb { target: ThumbTarget::Note { note: s.ed.note_id, id: s.id.clone(), site: s.ed.note.site() }, rb });
            schedule_thumb_poll();
            true
        }
        None => false,
    }
}

/// Vignette de la note à la fermeture (relue en arrière-plan, écrite ensuite dans le stockage).
pub fn begin_close_thumbnail() {
    let Some(core_rc) = core::ready().then(core::core) else { return };
    let Ok(mut c) = core_rc.try_borrow_mut() else { return };
    let right = c.right_focused;
    let Some(s) = c.session.as_mut() else { return };
    with_engine(|e| {
        begin_note_thumbnail(e, s, right, true);
    });
}

/// Vignettes des pages du gestionnaire : une à la fois, à la révision courante.
fn page_thumbnails(e: &mut Engine, c: &mut crate::core::Core) {
    if !c.ui.page_manager_open || e.thumbs.iter().any(|t| matches!(t.target, ThumbTarget::Page { .. })) {
        return;
    }
    let Some(s) = c.session.as_mut() else { return };
    let rev = s.ed.revision;
    let Some(index) = (0..s.ed.pages.len()).find(|i| c.page_thumbs.get(i).map(|(r, _)| *r != rev).unwrap_or(true)) else { return };
    let Some(g) = e.gpu.as_mut() else { return };
    match focused_view(g, c.right_focused && e.split).begin_thumbnail(&s.ed, ThumbnailArea::Page(index), 200, false) {
        Some(rb) => {
            e.thumbs.push(PendingThumb { target: ThumbTarget::Page { note: s.ed.note_id, index, rev }, rb });
            schedule_thumb_poll();
        }
        // Fonds PDF pas encore prêts : les tuiles sont demandées au worker, on réessaie.
        None => crate::util::set_timeout(120, request_redraw),
    }
}

thread_local! {
    static THUMB_POLL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn schedule_thumb_poll() {
    if THUMB_POLL.with(|p| p.replace(true)) {
        return;
    }
    crate::util::set_timeout(16, poll_thumbs);
}

/// Relève les copies terminées (`Readback::try_take`) et range les vignettes.
fn poll_thumbs() {
    THUMB_POLL.with(|p| p.set(false));
    let done: Vec<(ThumbTarget, Option<Vec<u8>>)> = with_engine(|e| {
        let Some(g) = e.gpu.as_ref() else { return Vec::new() };
        let mut out = Vec::new();
        let mut keep = Vec::new();
        for t in e.thumbs.drain(..) {
            match t.rb.try_take(&g.device) {
                None => keep.push(t),
                Some(rgba) => {
                    if matches!(t.target, ThumbTarget::Pick) {
                        if let Some(px) = rgba.filter(|p| p.len() >= 4) {
                            let c = nb_app::colors::picked_color([px[0], px[1], px[2], px[3]]);
                            crate::util::set_timeout(0, move || crate::ui::toolbox::picked(c));
                        }
                        continue;
                    }
                    let png = rgba.and_then(|px| t.rb.png(&px));
                    out.push((t.target, png));
                }
            }
        }
        e.thumbs = keep;
        out
    })
    .unwrap_or_default();
    let more = with_engine(|e| !e.thumbs.is_empty()).unwrap_or(false);
    for (target, png) in done {
        let Some(png) = png else {
            log::warn!("vignette : relecture GPU en échec");
            continue;
        };
        let _ = core::try_with(|c| match target {
            ThumbTarget::Note { note, id, site } => {
                let _ = nb_app::store::LibraryStore::put_thumbnail(&c.lib.store, note, png, site, 0);
                c.forget_thumb(&id);
            }
            ThumbTarget::Pick => {}
            ThumbTarget::Sticker { id } => {
                let mut book = nb_app::stickers::StickerBook::load(&c.lib.store);
                if book.set_thumbnail(&id, png) {
                    let _ = book.save(&c.lib.store);
                }
                c.stickers = book;
            }
            ThumbTarget::Page { note, index, rev } => {
                if c.session.as_ref().map(|s| s.ed.note_id) == Some(note) {
                    if let Some(url) = crate::util::object_url(&png, "image/png") {
                        if let Some((_, old)) = c.page_thumbs.insert(index, (rev, url)) {
                            let _ = web_sys::Url::revoke_object_url(&old);
                        }
                    }
                }
            }
        });
        core::refresh();
        request_redraw();
    }
    if more {
        schedule_thumb_poll();
    }
}

/// Repose le fournisseur de fonds PDF (worker) quand les pages changent.
fn sync_pdf(key: &mut String, view: &mut CanvasView, ed: &nb_app::EditorController) {
    let st = ed.note.state();
    let k = format!("{:?}{:?}", ed.note_id, ed.pages.iter().map(|p| (p.id, p.rect.min.x, p.rect.min.y, p.rect.max.x, st.pdf_page_index(p.id))).collect::<Vec<_>>());
    if *key == k {
        return;
    }
    *key = k;
    let client = crate::persist::get().map(|p| p.server.client());
    let prov = client.and_then(|c| crate::pdfworker::WorkerTiles::new(st, &ed.pages, c)).map(|p| Box::new(p) as Box<dyn nb_render::PageBackgroundProvider>);
    view.renderer.set_background_provider(prov);
}

// ---------------------------------------------------------------------- rejeu et mesures

/// Rejeu synthétique : stylet simulé (un événement toutes les ~4 ms, 2 échantillons prédits),
/// injecté dans la même file que les vrais `PointerEvent`.
struct Replay {
    strokes: Vec<Vec<(f32, f32)>>,
    stroke: usize,
    idx: usize,
    next_t: f64,
    done: bool,
    kind: PointerKind,
}

fn pump_replay(e: &mut Engine, now: f64) {
    let Some(r) = e.replay.as_mut() else { return };
    // Un événement par tic (~4 ms, cadence d'un stylet à 240 Hz), horodaté à l'injection
    // comme un vrai PointerEvent ; 2 échantillons prédits par déplacement.
    while r.next_t <= now && !r.done {
        let Some(st) = r.strokes.get(r.stroke) else {
            r.done = true;
            break;
        };
        let (x, y) = st[r.idx];
        let s = PointerSample { x, y, t: now, pressure: 0.6, kind: r.kind, ..Default::default() };
        let raw = if r.idx == 0 {
            Raw { phase: PointerPhase::Down, button: 0, samples: vec![s], predicted: vec![], shift: false, command: false }
        } else if r.idx + 1 >= st.len() {
            Raw { phase: PointerPhase::Up, button: 0, samples: vec![s], predicted: vec![], shift: false, command: false }
        } else {
            let (nx, ny) = st[(r.idx + 1).min(st.len() - 1)];
            let pred = vec![PointerSample { x: nx, y: ny, t: now + 4.2, ..s }];
            Raw { phase: PointerPhase::Move, button: 0, samples: vec![s], predicted: pred, shift: false, command: false }
        };
        e.input.push_back(raw);
        r.idx += 1;
        r.next_t += 1000.0 / 240.0;
        if r.idx >= st.len() {
            r.stroke += 1;
            r.idx = 0;
            r.next_t += 60.0;
        }
    }
}

fn replay_tick() {
    let now = perf_now();
    let more = with_engine(|e| {
        pump_replay(e, now);
        e.replay.as_ref().map(|r| !r.done).unwrap_or(false)
    })
    .unwrap_or(false);
    request_redraw();
    if more {
        crate::util::set_timeout(4, replay_tick);
    }
}

/// Lance un rejeu de `words` mots cursifs (repère écran, dans la page visible).
pub fn start_replay(words: usize, pen: bool) {
    let core_rc = core::core();
    let Ok(c) = core_rc.try_borrow() else { return };
    let Some(s) = c.session.as_ref() else { return };
    let vp = s.ed.viewport;
    let page = s.ed.pages.get(s.ed.current_page()).map(|p| p.rect).unwrap_or(nb_ink::Rect::new(0.0, 0.0, 612.0, 792.0));
    let mut rng = nb_ink::synth::Rng::new(7);
    let mut strokes = Vec::new();
    let vis = vp.visible();
    let left = page.min.x.max(vis.min.x) + 40.0;
    let top = page.min.y.max(vis.min.y) + 60.0;
    let right = page.max.x.min(vis.max.x) - 40.0;
    let mut x = left;
    let mut y = top;
    for _ in 0..words {
        let loops = 3 + (rng.next_u32() % 4) as usize;
        let pts = nb_ink::synth::cursive_word(nb_ink::vec2(x, y), 18.0, loops, &mut rng, 0.0);
        let w = pts.iter().map(|p| p.x).fold(f32::MIN, f32::max) - x;
        strokes.push(pts.iter().map(|p| vp.doc_to_screen(nb_ink::vec2(p.x, p.y))).map(|(x, y)| (x + s.pane_x, y)).collect::<Vec<_>>());
        x += w + 14.0;
        if x > right - 60.0 {
            x = left;
            y += 34.0;
            if y > page.max.y.min(vis.max.y) - 40.0 {
                y = top;
            }
        }
    }
    drop(c);
    with_engine(|e| e.replay = Some(Replay { strokes, stroke: 0, idx: 0, next_t: perf_now(), done: false, kind: if pen { PointerKind::Pen } else { PointerKind::Mouse } }));
    replay_tick();
}

/// Mesures (JSON) : latence entrée → présentation, CPU par image, écart entre images.
pub fn stats_json() -> String {
    with_engine(|e| {
        serde_json::json!({
            "backend": e.gpu.as_ref().map(|g| g.backend.clone()),
            "latency_ms": e.latency.json(),
            "cpu_ms": e.cpu.json(),
            "frame_gap_ms": e.frame_gap.json(),
            "queue_wait_ms": e.queue_wait.json(),
            "long_gaps": e.long_gaps,
            "visibility": crate::util::document().visibility_state() == web_sys::VisibilityState::Visible,
            "replaying": e.replay.is_some(),
            "canvas_px": [e.canvas.width(), e.canvas.height()],
            "dpr": e.dpr,
            "pdf_worker": crate::pdfworker::stats_json(),
        })
        .to_string()
    })
    .unwrap_or_else(|| "{}".into())
}

pub fn reset_stats() {
    with_engine(|e| {
        e.latency.clear();
        e.cpu.clear();
        e.frame_gap.clear();
        e.queue_wait.clear();
        e.long_gaps = 0;
    });
}

pub fn latency_line() -> String {
    with_engine(|e| format!("entrée → image {} · CPU {}", e.latency.short(), e.cpu.short())).unwrap_or_default()
}

fn expose_hooks() {
    let replay = Closure::<dyn Fn(JsValue, JsValue)>::new(|n: JsValue, pen: JsValue| {
        start_replay(n.as_f64().unwrap_or(40.0) as usize, pen.as_bool().unwrap_or(true));
    });
    crate::util::expose("replay", replay.as_ref());
    replay.forget();
    let stats = Closure::<dyn Fn() -> String>::new(stats_json);
    crate::util::expose("stats", stats.as_ref());
    stats.forget();
    let reset = Closure::<dyn Fn()>::new(reset_stats);
    crate::util::expose("resetStats", reset.as_ref());
    reset.forget();
}
