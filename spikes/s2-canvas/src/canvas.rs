//! État interactif du canevas, indépendant de la plateforme (natif, web, rejeu sans fenêtre).

use crate::doc::Doc;
use crate::record::{Phase, RecEvent, Recording};
use crate::stats::Histogram;
use crate::tools::ToolSlot;
use nb_ink::eraser::EraserPath;
use nb_ink::laser::LaserTrail;
use nb_ink::{constants::nearest_width_step, Brush, InkConstants, InputSample, Prediction, Rgba8, StrokeBuilder, Vec2, WIDTH_STEPS};
use nb_render::{laser_mesh, points_mesh, ring_mesh, Blend, Camera, Flair, FrameStats, LiveScene, Mesh, Page, Renderer, Space};
use std::collections::HashMap;

/// Événement de pointeur en coordonnées de page.
#[derive(Clone, Debug)]
pub struct PagePointer {
    pub phase: Phase,
    pub samples: Vec<InputSample>,
    pub predicted: Vec<InputSample>,
}

pub const STABILIZATION_LEVELS: [f32; 4] = [0.0, 0.3, 0.6, 1.0];

/// Points figés par morceau dans le maillage en direct (tessellation incrémentale).
const LIVE_CHUNK: usize = 24;
/// Points de fin toujours re-tessellés (le lissage peut encore les déplacer visuellement).
const LIVE_TAIL: usize = 6;

/// Cache du trait en direct : les morceaux stables sont tessellés une fois, seule la queue
/// (et la prédiction) est refaite à chaque image. L'union des morceaux est faite au GPU.
#[derive(Default)]
struct LiveCache {
    frozen: Mesh,
    upto: usize,
    straightened: bool,
    /// Début de chaque morceau figé : (premier point, sommets, indices) avant son ajout.
    marks: Vec<(usize, usize, usize)>,
}

impl LiveCache {
    /// Un point corrigé à partir de `from` : on ne garde que les morceaux figés qui finissent
    /// avant (fenêtre minimale re-tessellée).
    fn invalidate_from(&mut self, from: usize) {
        if from > self.upto {
            return;
        }
        let keep = self.marks.iter().position(|(start, _, _)| from <= start + LIVE_CHUNK).unwrap_or(self.marks.len());
        if let Some(&(start, v, i)) = self.marks.get(keep) {
            self.frozen.vertices.truncate(v);
            self.frozen.indices.truncate(i);
            self.upto = start;
            self.marks.truncate(keep);
        }
    }
}

pub struct Canvas {
    pub c: InkConstants,
    pub renderer: Renderer,
    pub doc: Doc,
    pub camera: Camera,
    pub slot: ToolSlot,
    brushes: HashMap<ToolSlot, Brush>,
    builder: Option<StrokeBuilder>,
    live_cache: LiveCache,
    pub laser: LaserTrail,
    eraser_last: Option<Vec2>,
    pub hover: Option<Vec2>,
    pub prediction: bool,
    pub stabilization: usize,
    pub hud: bool,
    pub flair: Flair,
    seed: u32,
    color_index: usize,
    /// Horodatages des entrées pas encore présentées (ms).
    pending_inputs: Vec<f64>,
    pub latency: Histogram,
    pub frame_ms: Histogram,
    pub cpu_ms: Histogram,
    pub recording: Option<Recording>,
    pub last_recording: Option<Recording>,
    pub stress_loaded: bool,
    pub status: String,
    /// Règle posée (et bord accroché par le trait en cours).
    pub ruler: Option<nb_ink::tools::Ruler>,
    ruler_edge: Option<nb_ink::tools::RulerEdge>,
    /// Vue Zoom active.
    pub zoom_view: Option<nb_ink::tools::ZoomView>,
    /// Sélection : traits, boîte, lasso en cours, glisser en cours.
    pub selection: Vec<u64>,
    sel_bounds: Option<nb_ink::Rect>,
    lasso: Vec<Vec2>,
    drag: Option<(Vec2, Vec2)>,
    /// Reconnaissance des formes au maintien.
    pub shape_detection: bool,
    layout_index: usize,
}

impl Canvas {
    pub fn new(renderer: Renderer, c: InkConstants, size_px: (u32, u32)) -> Self {
        let camera = Camera::fit(renderer.page().rect, size_px, 24.0);
        Self {
            c,
            renderer,
            doc: Doc::new(c),
            camera,
            slot: ToolSlot::Fountain,
            brushes: HashMap::new(),
            builder: None,
            live_cache: LiveCache::default(),
            laser: LaserTrail::new(c.laser_fade_ms),
            eraser_last: None,
            hover: None,
            prediction: true,
            stabilization: 1,
            hud: true,
            flair: Flair::Lines,
            seed: 1,
            color_index: 12,
            pending_inputs: Vec::new(),
            latency: Histogram::new(20_000),
            frame_ms: Histogram::new(2_000),
            cpu_ms: Histogram::new(2_000),
            recording: None,
            last_recording: None,
            stress_loaded: false,
            status: String::new(),
            ruler: None,
            ruler_edge: None,
            zoom_view: None,
            selection: Vec::new(),
            sel_bounds: None,
            lasso: Vec::new(),
            drag: None,
            shape_detection: true,
            layout_index: 0,
        }
    }

    pub fn brush(&self) -> Brush {
        let mut b = self.brushes.get(&self.slot).copied().unwrap_or_else(|| self.slot.brush(&self.c, self.seed));
        b.stabilization = STABILIZATION_LEVELS[self.stabilization];
        b
    }

    fn brush_mut(&mut self) -> &mut Brush {
        let (slot, c, seed) = (self.slot, self.c, self.seed);
        self.brushes.entry(slot).or_insert_with(|| slot.brush(&c, seed))
    }

    pub fn set_tool(&mut self, slot: ToolSlot) {
        self.slot = slot;
        if let Some(r) = self.recording.as_mut() {
            r.events.push(RecEvent::Tool(slot));
        }
    }

    pub fn resize(&mut self, size_px: (u32, u32)) {
        // Taille initiale nulle ou minuscule (canevas web pas encore mis en page) : on recadre.
        if self.camera.size_px.0 < 64 || self.camera.size_px.1 < 64 {
            self.camera.size_px = size_px;
            self.fit_page();
            return;
        }
        let center = self.camera.screen_to_page(Vec2 { x: self.camera.size_px.0 as f32 * 0.5, y: self.camera.size_px.1 as f32 * 0.5 });
        self.camera.size_px = size_px;
        let new_center = self.camera.screen_to_page(Vec2 { x: size_px.0 as f32 * 0.5, y: size_px.1 as f32 * 0.5 });
        self.camera.origin = self.camera.origin + (center - new_center);
    }

    pub fn fit_page(&mut self) {
        self.camera = Camera::fit(self.renderer.page().rect, self.camera.size_px, 24.0);
    }

    /// Un pointeur (stylet / souris) en coordonnées de page.
    pub fn pointer(&mut self, mut ev: PagePointer) {
        // Règle : le trait qui commence près d'un bord le longe.
        if let (Some(r), false) = (self.ruler, self.slot.is_eraser() || self.slot == ToolSlot::Lasso) {
            if ev.phase == Phase::Down {
                self.ruler_edge = ev.samples.first().and_then(|s| r.capture_edge(s.pos(), self.brush().width));
            }
            if let Some(e) = self.ruler_edge {
                let w = self.brush().width * 1.29;
                for s in ev.samples.iter_mut().chain(ev.predicted.iter_mut()) {
                    let p = r.snap_to_edge(s.pos(), e, w);
                    s.x = p.x;
                    s.y = p.y;
                }
            }
            if ev.phase == Phase::Up {
                self.ruler_edge = None;
            }
        }
        if self.slot == ToolSlot::Lasso {
            self.lasso_pointer(&ev);
            return;
        }
        for s in &ev.samples {
            self.pending_inputs.push(s.t);
        }
        if let Some(r) = self.recording.as_mut() {
            r.events.push(RecEvent::Pointer { phase: ev.phase, samples: ev.samples.clone(), predicted: ev.predicted.clone() });
        }
        let Some(last) = ev.samples.last().copied() else { return };
        self.hover = Some(last.pos());
        if self.slot.is_eraser() {
            let partial = self.slot == ToolSlot::EraserPartial;
            let radius = self.brush().width * 0.5;
            match ev.phase {
                Phase::Down => {
                    self.eraser_last = Some(last.pos());
                    self.doc.erase(&mut self.renderer, &EraserPath::segment(last.pos(), last.pos(), radius), partial);
                }
                Phase::Move | Phase::Up => {
                    if let Some(prev) = self.eraser_last {
                        // Décimation de référence : points à ≥ max(taille/2, 1) du précédent gardé.
                        let step = (self.c.eraser_decimation_factor * radius * 2.0).max(1.0);
                        let mut pts = vec![prev];
                        for s in &ev.samples {
                            if s.pos().distance(*pts.last().unwrap()) >= step {
                                pts.push(s.pos());
                            }
                        }
                        if ev.phase == Phase::Up && *pts.last().unwrap() != last.pos() {
                            pts.push(last.pos());
                        }
                        if pts.len() > 1 {
                            self.doc.erase(&mut self.renderer, &EraserPath::new(pts.clone(), radius), partial);
                            self.eraser_last = pts.last().copied();
                        }
                    }
                    if ev.phase == Phase::Up {
                        self.eraser_last = None;
                        self.doc.end_erase();
                    }
                }
            }
            return;
        }
        if self.slot == ToolSlot::Laser {
            match ev.phase {
                Phase::Down | Phase::Move => {
                    for s in &ev.samples {
                        self.laser.push(s.pos(), s.t);
                    }
                }
                Phase::Up => self.laser.lift(last.t),
            }
            return;
        }
        match ev.phase {
            Phase::Down => {
                if self.slot == ToolSlot::Pencil {
                    self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    self.brush_mut().seed = self.seed;
                }
                let mut b = StrokeBuilder::begin(self.brush(), &self.c, &ev.samples[0]);
                b.set_prediction(if self.prediction { Prediction::Auto } else { Prediction::Off });
                b.add_event(&ev.samples[1..], &ev.predicted);
                self.builder = Some(b);
                self.live_cache = LiveCache::default();
            }
            Phase::Move => {
                if let Some(b) = self.builder.as_mut() {
                    b.add_event(&ev.samples, &ev.predicted);
                }
            }
            Phase::Up => {
                if let Some(mut b) = self.builder.take() {
                    for s in &ev.samples {
                        b.add(s);
                    }
                    let stroke = b.finish();
                    let last = stroke.points.last().map(|p| p.pos);
                    self.doc.add(&mut self.renderer, &stroke);
                    // Vue Zoom : avance automatique du cadre.
                    if let (Some(z), Some(l)) = (self.zoom_view.as_mut(), last) {
                        z.after_stroke(l);
                    }
                }
            }
        }
    }

    /// Tâches périodiques (maintien → ligne droite). Renvoie vrai s'il faut redessiner en continu.
    pub fn tick(&mut self, now_ms: f64) -> bool {
        if let Some(b) = self.builder.as_mut() {
            b.update_hold(now_ms);
        }
        // Tracer puis maintenir : forme parfaite (stylo-plume et bille).
        let pen_like = matches!(self.slot, ToolSlot::Fountain | ToolSlot::Ballpoint | ToolSlot::Dash | ToolSlot::Dots | ToolSlot::Pencil);
        if self.shape_detection && pen_like && self.builder.as_ref().is_some_and(|b| b.held(now_ms)) {
            let b = self.builder.take().unwrap();
            let pts: Vec<Vec2> = b.points().iter().map(|p| p.pos).collect();
            match nb_ink::shapes::recognize(&pts, &nb_ink::shapes::RecognizeOptions::default()) {
                Some(rec) => {
                    let m = nb_ink::Affine::from_placement(rec.origin, rec.rotation, 1.0, 1.0);
                    let (poly, closed) = nb_ink::shapes::shape_polyline(&rec.geometry, &m, 0.05);
                    let mut path = poly.clone();
                    if closed {
                        path.push(poly[0]);
                    }
                    let mut brush = *b.brush();
                    brush.style = if brush.style == nb_ink::StrokeStyle::VariableWidth { nb_ink::StrokeStyle::FixedWidth } else { brush.style };
                    // La forme est stockée comme un trait de largeur fixe qui suit son contour.
                    let mut pts = Vec::new();
                    for w in path.windows(2) {
                        let n = ((w[0].distance(w[1]) / 1.0).ceil() as usize).max(1);
                        for k in 0..n {
                            pts.push(nb_ink::StrokePoint::new(w[0].lerp(w[1], k as f32 / n as f32), brush.width));
                        }
                    }
                    pts.extend(path.last().map(|p| nb_ink::StrokePoint::new(*p, brush.width)));
                    let stroke = nb_ink::Stroke::new(brush, pts);
                    self.doc.add(&mut self.renderer, &stroke);
                    log::info!("forme reconnue : {:?}", rec.kind);
                }
                None => self.builder = Some(b),
            }
        }
        self.laser.prune(now_ms);
        self.builder.is_some() || !self.laser.is_empty() || self.renderer.pending_tiles(&self.camera) > 0
    }

    pub fn is_drawing(&self) -> bool {
        self.builder.is_some() || self.eraser_last.is_some()
    }

    fn lasso_pointer(&mut self, ev: &PagePointer) {
        let Some(last) = ev.samples.last().map(|s| s.pos()) else { return };
        match ev.phase {
            Phase::Down => {
                if self.sel_bounds.is_some_and(|b| b.contains(last)) {
                    self.drag = Some((last, last));
                } else {
                    self.selection.clear();
                    self.sel_bounds = None;
                    self.lasso = vec![last];
                }
            }
            Phase::Move => {
                if let Some((a, _)) = self.drag {
                    self.drag = Some((a, last));
                } else {
                    for s in &ev.samples {
                        nb_ink::select::lasso_push(&mut self.lasso, s.pos());
                    }
                }
            }
            Phase::Up => {
                if let Some((a, b)) = self.drag.take() {
                    let d = b - a;
                    self.selection = self.doc.translate(&mut self.renderer, &self.selection, d);
                    self.sel_bounds = self.sel_bounds.map(|r| nb_ink::Rect { min: r.min + d, max: r.max + d });
                } else {
                    let items: Vec<nb_ink::select::Selectable<u64>> = self
                        .doc
                        .strokes
                        .iter()
                        .map(|(id, s)| nb_ink::select::Selectable {
                            id: *id,
                            geometry: nb_ink::select::HitGeometry::Polyline { points: s.stroke.points.iter().map(|p| p.pos).collect(), radius: s.stroke.brush.width * 0.5, closed: false },
                            bounds: s.bounds,
                            locked: false,
                            z: *id as i64,
                        })
                        .collect();
                    self.selection = nb_ink::select::lasso_select(&items, &self.lasso);
                    self.sel_bounds = self.selection.iter().filter_map(|id| self.doc.strokes.get(id).map(|s| s.bounds)).reduce(|a, b| a.union(&b));
                    self.lasso.clear();
                }
            }
        }
    }

    /// Cycle des dispositions : une page → trois pages empilées → tableau blanc.
    pub fn cycle_layout(&mut self) {
        self.layout_index = (self.layout_index + 1) % 3;
        let c = self.c;
        match self.layout_index {
            1 => {
                let rects = nb_render::stack_pages(&[(612.0, 792.0); 3], 16.0);
                let pages = rects.iter().map(|r| Page { rect: *r, ..Page::letter(&c, self.flair) }).collect();
                self.renderer.set_pages(pages, nb_render::LayoutKind::Paged);
            }
            2 => {
                let mut p = Page::letter(&c, Flair::Dots);
                p.rect = nb_ink::Rect::new(-1.0e6, -1.0e6, 1.0e6, 1.0e6);
                self.renderer.set_pages(vec![p], nb_render::LayoutKind::Whiteboard);
            }
            _ => self.renderer.set_pages(vec![Page::letter(&c, self.flair)], nb_render::LayoutKind::Paged),
        }
    }

    /// Point écran → page, en passant par le panneau de la vue Zoom s'il est sous le pointeur.
    pub fn screen_to_page(&self, px: Vec2) -> Vec2 {
        if let (Some(z), Some(p)) = (self.zoom_view, self.zoom_panel()) {
            if px.x >= p[0] && px.x <= p[0] + p[2] && px.y >= p[1] && px.y <= p[1] + p[3] {
                return z.panel_to_page(px - nb_ink::vec2(p[0], p[1]));
            }
        }
        self.camera.screen_to_page(px)
    }

    /// Vue Zoom : rectangle du panneau (px) au bas de la fenêtre.
    pub fn zoom_panel(&self) -> Option<[f32; 4]> {
        self.zoom_view.map(|_| {
            let (w, h) = (self.camera.size_px.0 as f32, self.camera.size_px.1 as f32);
            let ph = (h * 0.3).min(320.0);
            [12.0, h - ph - 12.0, w - 24.0, ph]
        })
    }

    pub fn toggle_zoom_view(&mut self) {
        self.zoom_view = match self.zoom_view {
            Some(_) => None,
            None => {
                let p = self.zoom_panel_size();
                let w = 180.0;
                let h = w * p.1 / p.0;
                let m = self.c.page_margin;
                Some(nb_ink::tools::ZoomView::new(nb_ink::Rect::new(m, 120.0, m + w, 120.0 + h), p, m, self.c.page_width - m))
            }
        };
    }

    fn zoom_panel_size(&self) -> (f32, f32) {
        let (w, h) = (self.camera.size_px.0 as f32, self.camera.size_px.1 as f32);
        (w - 24.0, (h * 0.3).min(320.0))
    }

    /// Couche en direct de l'image.
    /// Corrige un point du trait en cours (propriétés estimées reçues plus tard, iPadOS).
    pub fn update_live_sample(&mut self, index: usize, force: Option<f32>, altitude: Option<f32>, azimuth: Option<f32>) -> bool {
        self.builder.as_mut().is_some_and(|b| b.update_sample(index, force, altitude, azimuth))
    }

    pub fn live_scene(&mut self, now_ms: f64) -> LiveScene {
        if let Some(from) = self.builder.as_mut().and_then(|b| b.take_dirty()) {
            self.live_cache.invalidate_from(from);
        }
        let mut live = LiveScene::default();
        if let Some(b) = &self.builder {
            let m = live_stroke_mesh(b, &mut self.live_cache, &self.c);
            let blend = if b.brush().layer() == nb_ink::Layer::Highlight { Blend::Multiply } else { Blend::Over };
            live.push(m, blend, Space::Page);
        }
        for (_, _, m) in &self.doc.pending_whole {
            live.push(m.clone(), Blend::Over, Space::Page);
        }
        if !self.laser.is_empty() {
            let mut m = Mesh::default();
            laser_mesh(&self.laser, now_ms, &self.brush_for(ToolSlot::Laser), &self.c, &mut m);
            live.push(m, Blend::Over, Space::Page);
        }
        if self.slot.is_eraser() {
            if let Some(h) = self.hover {
                let mut m = Mesh::default();
                let r = self.brush().width * 0.5;
                ring_mesh(h, r, 1.2 / self.camera.zoom, Rgba8::rgba(60, 60, 70, 200), &mut m);
                live.push(m, Blend::Over, Space::Page);
            }
        }
        if let Some(r) = &self.ruler {
            live.push(nb_render::ruler_mesh(r, &self.c), Blend::Over, Space::Page);
        }
        if self.lasso.len() > 1 {
            let mut m = Mesh::default();
            nb_render::polylines_mesh(std::slice::from_ref(&self.lasso), 1.5 / self.camera.zoom, Rgba8::rgb(0x2f, 0x7c, 0xf6), true, &self.c, &mut m);
            live.push(m, Blend::Over, Space::Page);
        }
        if let Some(b) = self.sel_bounds {
            let d = self.drag.map(|(a, b)| b - a).unwrap_or_default();
            live.push(nb_render::selection_mesh(&nb_ink::Rect { min: b.min + d, max: b.max + d }, self.camera.zoom, &self.c), Blend::Over, Space::Page);
        }
        if let (Some(z), Some(panel)) = (self.zoom_view, self.zoom_panel()) {
            let f = z.frame;
            let mut m = Mesh::default();
            nb_render::polylines_mesh(&[vec![f.min, nb_ink::vec2(f.max.x, f.min.y), f.max, nb_ink::vec2(f.min.x, f.max.y), f.min]], 1.5 / self.camera.zoom, Rgba8::rgb(0x2f, 0x7c, 0xf6), false, &self.c, &mut m);
            live.push(m, Blend::Over, Space::Page);
            let mut bg = Mesh::default();
            bg.push_rect(nb_ink::Rect::new(panel[0] - 6.0, panel[1] - 6.0, panel[0] + panel[2] + 6.0, panel[1] + panel[3] + 6.0), Rgba8::rgb(225, 227, 232));
            live.push(bg, Blend::Over, Space::Screen);
        }
        if self.hud {
            live.push(self.hud_mesh(), Blend::Over, Space::Screen);
        }
        live
    }

    fn brush_for(&self, slot: ToolSlot) -> Brush {
        self.brushes.get(&slot).copied().unwrap_or_else(|| slot.brush(&self.c, self.seed))
    }

    /// HUD : barres des 120 derniers temps d'image (vert < 8,3 ms, orange < 16,7 ms, rouge au-delà)
    /// et des 120 dernières latences entrée → présentation (bleu), ligne repère à 16,7 ms.
    fn hud_mesh(&self) -> Mesh {
        let mut m = Mesh::default();
        let scale = 3.0; // px par ms
        let (x0, y0) = (12.0f32, 12.0f32);
        let h = 16.7 * scale * 1.5;
        m.push_rect(nb_ink::Rect::new(x0 - 4.0, y0 - 4.0, x0 + 2.0 * 120.0 * 3.0 + 16.0, y0 + h + 4.0), Rgba8::rgba(255, 255, 255, 200));
        let bars = |m: &mut Mesh, vals: &[f32], xs: f32, col: fn(f32) -> Rgba8| {
            let n = vals.len().min(120);
            for (i, v) in vals[vals.len() - n..].iter().enumerate() {
                let bh = (v * scale).min(h);
                let x = xs + i as f32 * 3.0;
                m.push_rect(nb_ink::Rect::new(x, y0 + h - bh, x + 2.0, y0 + h), col(*v));
            }
        };
        bars(&mut m, self.frame_ms.values(), x0, |v| {
            if v < 8.4 {
                Rgba8::rgb(40, 170, 80)
            } else if v < 16.8 {
                Rgba8::rgb(240, 160, 30)
            } else {
                Rgba8::rgb(220, 50, 40)
            }
        });
        bars(&mut m, self.latency.values(), x0 + 120.0 * 3.0 + 12.0, |_| Rgba8::rgb(50, 110, 220));
        let line_y = y0 + h - 16.7 * scale;
        m.push_rect(nb_ink::Rect::new(x0, line_y, x0 + 2.0 * 120.0 * 3.0 + 12.0, line_y + 1.0), Rgba8::rgba(0, 0, 0, 120));
        m
    }

    /// Rend une image. `present_ms` est appelé par la coquille juste après `present()`.
    pub fn render(&mut self, target: &nb_render::wgpu::TextureView, now_ms: f64) -> FrameStats {
        let live = self.live_scene(now_ms);
        let st = self.renderer.render(target, &self.camera, &live, now_ms as f32);
        // Vue Zoom : contenu du cadre agrandi dans le panneau, avec le trait en cours.
        if let (Some(z), Some(panel)) = (self.zoom_view, self.zoom_panel()) {
            let cam = Camera { origin: z.frame.min, zoom: panel[2] / z.frame.width(), size_px: (panel[2] as u32, panel[3] as u32) };
            let mut inset = LiveScene::default();
            if let Some(b) = &self.builder {
                inset.push(live_stroke_mesh(b, &mut LiveCache::default(), &self.c), Blend::Over, Space::Page);
            }
            self.renderer.render_view(target, self.camera.size_px, &cam, Some(panel), &inset, now_ms as f32, false);
        }
        st
    }

    /// À appeler après la présentation : enregistre la latence entrée → présentation.
    pub fn presented(&mut self, now_ms: f64) {
        for t in self.pending_inputs.drain(..) {
            self.latency.record((now_ms - t) as f32);
        }
    }

    // ---- Clavier ----

    pub fn width_step(&mut self, delta: i32) {
        let b = self.brush_mut();
        let i = (nearest_width_step(b.width) as i32 + delta).clamp(0, WIDTH_STEPS.len() as i32 - 1) as usize;
        b.width = WIDTH_STEPS[i].1;
    }

    pub fn eraser_size_step(&mut self, delta: i32) {
        let sizes = nb_ink::constants::ERASER_SIZES;
        let b = self.brush_mut();
        let i = sizes.iter().position(|s| *s >= b.width).unwrap_or(sizes.len() - 1) as i32;
        b.width = sizes[(i + delta).clamp(0, sizes.len() as i32 - 1) as usize];
    }

    pub fn next_color(&mut self) {
        self.color_index = (self.color_index + 1) % nb_ink::constants::COMPACT_PALETTE.len();
        let col = Rgba8::from_u24(nb_ink::constants::COMPACT_PALETTE[self.color_index]);
        let b = self.brush_mut();
        let a = b.color.a;
        b.color = Rgba8 { a, ..col };
    }

    pub fn cycle_paper(&mut self) {
        self.flair = match self.flair {
            Flair::None => Flair::Lines,
            Flair::Lines => Flair::Grid,
            Flair::Grid => Flair::Dots,
            Flair::Dots => Flair::None,
        };
        let page = Page::letter(&self.c, self.flair);
        self.renderer.set_page(page);
    }

    /// Charge (ou retire) la page de stress de `n` traits. Renvoie la durée de chargement (ms).
    pub fn toggle_stress(&mut self, n: usize, now: impl Fn() -> f64) -> f64 {
        let t0 = now();
        self.doc.clear(&mut self.renderer);
        if self.stress_loaded {
            self.stress_loaded = false;
            return now() - t0;
        }
        load_stress(&mut self.doc, &mut self.renderer, &self.c, n);
        self.stress_loaded = true;
        now() - t0
    }

    pub fn status_line(&self) -> String {
        let b = self.brush();
        format!(
            "{} {:.2} pt · lissage {} · prédiction {} · {} traits · image {} · latence {}",
            self.slot.name(),
            b.width,
            STABILIZATION_LEVELS[self.stabilization],
            if self.prediction { "oui" } else { "non" },
            self.doc.len(),
            short(&self.frame_ms),
            short(&self.latency),
        )
    }
}

fn short(h: &Histogram) -> String {
    format!("p50 {:.1} / p95 {:.1} ms", h.percentile(50.0), h.percentile(95.0))
}

fn live_stroke_mesh(b: &StrokeBuilder, cache: &mut LiveCache, c: &InkConstants) -> Mesh {
    let brush = b.brush();
    let mut m = Mesh::default();
    let chunked = matches!(brush.style, nb_ink::StrokeStyle::VariableWidth | nb_ink::StrokeStyle::FixedWidth);
    if !chunked {
        points_mesh(&b.preview_points(), brush, c, &mut m);
        return m;
    }
    let pts = b.points();
    if b.is_straightened() != cache.straightened || cache.upto >= pts.len() && cache.upto > 0 {
        *cache = LiveCache { straightened: b.is_straightened(), ..Default::default() };
    }
    while pts.len() > cache.upto + LIVE_CHUNK + LIVE_TAIL {
        let end = cache.upto + LIVE_CHUNK;
        cache.marks.push((cache.upto, cache.frozen.vertices.len(), cache.frozen.indices.len()));
        points_mesh(&pts[cache.upto..=end], brush, c, &mut cache.frozen);
        cache.upto = end;
    }
    m.append(&cache.frozen);
    let mut tail: Vec<nb_ink::StrokePoint> = pts[cache.upto..].to_vec();
    tail.extend_from_slice(b.predicted());
    points_mesh(&tail, brush, c, &mut m);
    m
}

/// Page de stress : `n` traits synthétiques au stylo-plume.
pub fn load_stress(doc: &mut Doc, r: &mut Renderer, c: &InkConstants, n: usize) {
    let strokes = nb_ink::synth::stress_page(n, c.page_width, c.page_height, c.page_margin, 2026);
    let brushes = [Brush::fountain(c), Brush::ballpoint(c)];
    for (i, s) in strokes.iter().enumerate() {
        if let Some(st) = nb_ink::build_stroke(brushes[i % 2], c, s) {
            let stored = doc.store(&st);
            doc.add_raw(r, stored);
        }
    }
}
