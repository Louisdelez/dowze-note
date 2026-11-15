//! Images de référence des fonctions de la phase 1 : gomme exacte, formes, connecteurs,
//! sélection, outils (règle, mesure, laser, ruban), dispositions, vue Zoom, médias (image, fond
//! PDF fourni, couche texte), niveau de détail, vignette.

use crate::doc::Doc;
use nb_ink::connector;
use nb_ink::eraser::EraserPath;
use nb_ink::shapes::{recognize, regular_polygon, star, RecognizeOptions};
use nb_ink::synth::{self, Rng};
use nb_ink::tools::{measure_polyline, format_measure, Ruler, RulerEdge, TapePattern};
use nb_ink::{build_stroke, vec2, Affine, Brush, InkConstants, InputSample, Rect, Rgba8, StrokePoint, Vec2};
use nb_model::ids::{EntityId, OpId, SiteId};
use nb_model::values::{Cap, ConnectorPath, Endpoint, MeasureUnit, MeasurementScale, ShapeGeometry, Side};
use nb_render::{
    connector_mesh, label_mesh, measure_label_mesh, polylines_mesh, ruler_mesh, selection_mesh, shape_mesh, Blend, Camera, Flair, GlyphRun, ImageBlock, LayoutKind, LiveScene, Mesh, Page,
    PageBackgroundProvider, Renderer, RgbaImage, ShapeStyle, Space, TextLayerProvider,
};

/// Contexte d'une scène.
pub struct Ctx<'a> {
    pub r: &'a mut Renderer,
    pub live: LiveScene,
    pub c: InkConstants,
    pub doc: Doc,
    pub next: u64,
    /// Seconde vue (vue Zoom) : caméra et rectangle de la fenêtre (px).
    pub inset: Option<(Camera, [f32; 4])>,
}

impl Ctx<'_> {
    fn add_mesh(&mut self, m: nb_render::StrokeMesh) {
        self.next += 1;
        let id = 1_000_000 + self.next;
        if let (Some(layer), Some(b)) = (m.layer, m.bounds) {
            self.r.add_stroke(id, layer, b, &m.mesh);
        }
    }
    fn stroke(&mut self, b: Brush, s: &[InputSample]) {
        if let Some(st) = build_stroke(b, &self.c, s) {
            let mut r = std::mem::replace(&mut self.doc, Doc::new(self.c));
            r.add(self.r, &st);
            self.doc = r;
        }
    }
}

pub struct Feature {
    pub name: &'static str,
    pub region: Rect,
    pub zoom: f32,
    pub flair: Flair,
    pub build: fn(&mut Ctx),
}

fn loop_samples(poly: &[Vec2], per_edge: usize, jitter: f32, t0: f64) -> Vec<InputSample> {
    let n = poly.len();
    let mut out = Vec::new();
    let mut t = t0;
    for i in 0..=n {
        for k in 0..per_edge {
            if i == n && k > 2 {
                break;
            }
            let p = poly[i % n].lerp(poly[(i + 1) % n], k as f32 / per_edge as f32);
            let j = ((i * per_edge + k) as f32 * 1.9).sin() * jitter;
            out.push(InputSample::pen(p.x + j, p.y - j, t, 0.5));
            t += 4.0;
        }
    }
    out
}

fn words(ctx: &mut Ctx, b: Brush, origin: Vec2, n: usize, seed: u32) {
    let mut rng = Rng::new(seed);
    let mut x = origin.x;
    for i in 0..n {
        let loops = 3 + (rng.next_u32() % 3) as usize;
        let s = synth::cursive_word(vec2(x, origin.y), 9.0, loops, &mut rng, i as f64 * 1500.0);
        let w = s.iter().map(|p| p.x).fold(f32::MIN, f32::max) - x;
        ctx.stroke(b, &s);
        x += w + 12.0;
    }
}

fn style(color: Rgba8, fill: Option<Rgba8>) -> ShapeStyle {
    ShapeStyle { color, fill, border: 4.0, style: nb_ink::StrokeStyle::FixedWidth, highlighter: false }
}

// ---------------------------------------------------------------------------------------------

fn eraser_exact(ctx: &mut Ctx) {
    let c = ctx.c;
    words(ctx, Brush::fountain(&c), vec2(50.0, 75.0), 4, 3);
    ctx.stroke(Brush::pencil(&c, 9), &synth::wave(vec2(52.0, 120.0), 220.0, 10.0, 0.0));
    let mut hl = Brush::highlighter(&c);
    hl.straighten_on_hold = false;
    ctx.stroke(hl, &synth::sample_curve(|u| vec2(50.0 + u * 230.0, 165.0), |_| 0.5, 300.0, 0.0, None));
    ctx.stroke(Brush::dashed(&c), &synth::spiral(vec2(300.0, 185.0), 34.0, 2.5, 0.0));
    let mut thick = Brush::ballpoint(&c);
    thick.width = 10.0;
    thick.color = Rgba8::rgb(0x09, 0x57, 0xB9);
    ctx.stroke(thick, &synth::sample_curve(|u| vec2(60.0 + u * 160.0, 205.0 + (u * 6.0).sin() * 4.0), |_| 0.5, 250.0, 0.0, None));
    let mut doc = std::mem::replace(&mut ctx.doc, Doc::new(c));
    for (path, r) in [
        (vec![vec2(105.0, 40.0), vec2(112.0, 230.0)], 6.0),
        (vec![vec2(270.0, 150.0), vec2(330.0, 215.0)], 4.0),
        (vec![vec2(40.0, 165.0), vec2(300.0, 165.0)], 1.5),
        (vec![vec2(170.0, 195.0), vec2(178.0, 199.0), vec2(186.0, 214.0)], 3.0),
    ] {
        doc.erase(ctx.r, &EraserPath::new(path, r), true);
        doc.end_erase();
    }
    ctx.doc = doc;
}

fn shapes(ctx: &mut Ctx) {
    let c = ctx.c;
    let cell = |i: usize| vec2(90.0 + (i % 4) as f32 * 140.0, 80.0 + (i / 4) as f32 * 120.0);
    let mut inputs: Vec<Vec<InputSample>> = Vec::new();
    let o = cell(0);
    inputs.push(loop_samples(&[o + vec2(-50.0, -30.0), o + vec2(50.0, -30.0), o + vec2(50.0, 30.0), o + vec2(-50.0, 30.0)], 18, 1.2, 0.0));
    let o = cell(1);
    inputs.push(loop_samples(&[o + vec2(-35.0, -35.0), o + vec2(36.0, -34.0), o + vec2(35.0, 36.0), o + vec2(-34.0, 35.0)], 18, 1.0, 0.0));
    inputs.push(loop_samples(&regular_polygon(cell(2), 42.0, 3, 0.04), 22, 1.0, 0.0));
    let o = cell(3);
    inputs.push(loop_samples(&[o + vec2(0.0, -42.0), o + vec2(30.0, 0.0), o + vec2(0.0, 42.0), o + vec2(-30.0, 0.0)], 18, 0.8, 0.0));
    for (k, n) in [(4usize, 5usize), (5, 6), (6, 8)] {
        inputs.push(loop_samples(&regular_polygon(cell(k), 42.0, n, 0.1), 16, 0.7, 0.0));
    }
    inputs.push(loop_samples(&star(cell(7), 46.0, 20.0, 5, 0.0), 9, 0.5, 0.0));
    let o = cell(8);
    inputs.push((0..=96).map(|i| { let a = i as f32 / 96.0 * core::f32::consts::TAU; InputSample::pen(o.x + a.cos() * 40.0 + (i as f32).sin() * 0.8, o.y + a.sin() * 40.0, i as f64 * 4.0, 0.5) }).collect());
    let o = cell(9);
    inputs.push((0..=96).map(|i| { let a = i as f32 / 96.0 * core::f32::consts::TAU; InputSample::pen(o.x + a.cos() * 55.0, o.y + a.sin() * 28.0 + (i as f32 * 0.7).sin(), i as f64 * 4.0, 0.5) }).collect());
    let o = cell(10);
    inputs.push((0..=40).map(|i| InputSample::pen(o.x - 50.0 + i as f32 * 2.5, o.y + 3.0 + (i as f32 * 0.5).sin() * 1.2 - i as f32 * 0.2, i as f64 * 6.0, 0.5)).collect());
    let o = cell(11);
    let tip = o + vec2(50.0, -22.0);
    let mut arrow: Vec<InputSample> = (0..=30).map(|i| { let p = (o + vec2(-50.0, 20.0)).lerp(tip, i as f32 / 30.0); InputSample::pen(p.x, p.y, i as f64 * 6.0, 0.5) }).collect();
    for (k, p) in [tip + vec2(-14.0, -2.0), tip, tip + vec2(-4.0, 14.0)].iter().enumerate() {
        arrow.push(InputSample::pen(p.x, p.y, 200.0 + k as f64 * 30.0, 0.5));
    }
    inputs.push(arrow);
    let fills = [None, Some(Rgba8::rgb(0xFF, 0xC6, 0x73)), None, Some(Rgba8::rgb(0x9B, 0xD1, 0x9D)), None, Some(Rgba8::rgb(0x56, 0xAD, 0xF5)), None, Some(Rgba8::rgb(0xFF, 0xF4, 0x93)), Some(Rgba8::rgb(0xF3, 0x83, 0xA8)), None, None, None];
    for (i, s) in inputs.iter().enumerate() {
        // Tracé d'origine, fin et bleu clair, sous la forme reconnue.
        let mut ghost = Brush::ballpoint(&c);
        ghost.width = 1.0;
        ghost.color = Rgba8::rgb(140, 180, 240);
        if let Some(st) = build_stroke(ghost, &c, s) {
            ctx.add_mesh(nb_render::stroke_mesh(&st, &c));
        }
        let pts: Vec<Vec2> = s.iter().map(|p| p.pos()).collect();
        let Some(rec) = recognize(&pts, &RecognizeOptions::default()) else { continue };
        let mut st = style(Rgba8::rgb(20, 20, 24), fills[i]);
        if i == 9 {
            st.style = nb_ink::StrokeStyle::Dash;
            st.border = 3.0;
        }
        let m = Affine::from_placement(rec.origin, rec.rotation, 1.0, 1.0);
        ctx.add_mesh(shape_mesh(&rec.geometry, &m, &st, &c));
        let label = format!("{:?}", rec.kind).chars().filter(|ch| ch.is_ascii_digit()).collect::<String>();
        if !label.is_empty() {
            let mut lm = Mesh::default();
            label_mesh(&label, cell(i) + vec2(-4.0, 48.0), 9.0, Rgba8::rgb(90, 90, 90), &c, &mut lm);
            ctx.add_mesh(nb_render::StrokeMesh { layer: Some(nb_ink::Layer::Ink), mesh: lm, bounds: Some(Rect::new(0.0, 0.0, 612.0, 792.0)) });
        }
    }
    // Surligneur en ligne droite (maintien) : une forme `Line` outil surligneur.
    let line = ShapeGeometry::Line { start: nb_model::values::Point::new(0.0, 0.0), control1: None, control2: None, end: nb_model::values::Point::new(500.0, 0.0), arrow_head: false };
    let hl = ShapeStyle { color: Rgba8::rgba(0xff, 0xf6, 0, 107), fill: None, border: 12.0, style: nb_ink::StrokeStyle::FixedWidth, highlighter: true };
    ctx.add_mesh(shape_mesh(&line, &Affine::translate(vec2(60.0, 395.0)), &hl, &c));
}

fn id(n: u32) -> EntityId {
    OpId { counter: n, site: SiteId(9) }
}

fn connectors(ctx: &mut Ctx) {
    let c = ctx.c;
    let boxes = [(1, Rect::new(60.0, 60.0, 180.0, 120.0)), (2, Rect::new(360.0, 70.0, 500.0, 130.0)), (3, Rect::new(80.0, 250.0, 200.0, 320.0)), (4, Rect::new(380.0, 260.0, 520.0, 340.0))];
    let fills = [Rgba8::rgb(0xFF, 0xF4, 0x93), Rgba8::rgb(0x9B, 0xD1, 0x9D), Rgba8::rgb(0x95, 0x9E, 0xD6), Rgba8::rgb(0xF3, 0x83, 0xA8)];
    for ((_, r), f) in boxes.iter().zip(fills) {
        let g = ShapeGeometry::Polygon { points: vec![nb_model::values::Point::new(0.0, 0.0), nb_model::values::Point::new(r.width(), 0.0), nb_model::values::Point::new(r.width(), r.height()), nb_model::values::Point::new(0.0, r.height())] };
        ctx.add_mesh(shape_mesh(&g, &Affine::translate(r.min), &ShapeStyle { border: 2.0, ..style(Rgba8::rgb(40, 40, 40), Some(f)) }, &c));
    }
    let bounds = |e: EntityId| boxes.iter().find(|(n, _)| id(*n) == e).map(|(_, r)| *r);
    let att = |n: u32| Endpoint::Attached { entity: id(n), side: Side::Auto };
    let cases = [
        (att(1), att(2), ConnectorPath::Orthogonal, Cap::None, Cap::FilledTriangle, Rgba8::rgb(20, 20, 20)),
        (att(1), att(3), ConnectorPath::Curved, Cap::Oval, Cap::Arrow, Rgba8::rgb(0xBF, 0x18, 0x18)),
        (att(2), att(4), ConnectorPath::Straight, Cap::FilledDiamond, Cap::Triangle, Rgba8::rgb(0x09, 0x57, 0xB9)),
        (Endpoint::Fractional { entity: id(3), at: nb_model::values::Point::new(1.0, 0.25) }, att(4), ConnectorPath::Orthogonal, Cap::Diamond, Cap::FilledOval, Rgba8::rgb(0x1E, 0x70, 0x22)),
        (att(3), Endpoint::Free { page: Default::default(), at: nb_model::values::Point::new(300.0, 390.0) }, ConnectorPath::Orthogonal, Cap::None, Cap::FilledTriangle, Rgba8::rgb(120, 60, 160)),
    ];
    for (s, e, path, sc, ec, col) in cases {
        let Some(route) = connector::route(path, &s, &e, &[], &bounds) else { continue };
        ctx.add_mesh(connector_mesh(&route, sc, ec, &ShapeStyle { border: 2.5, ..style(col, None) }, &c));
        // Point du libellé (le texte viendra de nb-text).
        let lp = connector::label_point(&route, None);
        let mut m = Mesh::default();
        nb_render::ring_mesh(lp, 3.0, 1.2, col, &mut m);
        ctx.add_mesh(nb_render::StrokeMesh { layer: Some(nb_ink::Layer::Ink), mesh: m, bounds: Some(Rect::new(lp.x - 5.0, lp.y - 5.0, lp.x + 5.0, lp.y + 5.0)) });
    }
}

fn selection(ctx: &mut Ctx) {
    let c = ctx.c;
    words(ctx, Brush::fountain(&c), vec2(60.0, 90.0), 3, 21);
    let tri = ShapeGeometry::Polygon { points: regular_polygon(vec2(40.0, 40.0), 38.0, 3, 0.0).iter().map(|p| nb_model::values::Point::new(p.x, p.y)).collect() };
    let base = Affine::translate(vec2(330.0, 50.0));
    ctx.add_mesh(shape_mesh(&tri, &base, &style(Rgba8::rgb(20, 20, 24), Some(Rgba8::rgb(0x9B, 0xD1, 0x9D))), &c));
    // Copie dupliquée puis tournée de 30° et agrandie ×1,3 par les poignées.
    let b = Rect::new(330.0, 50.0, 410.0, 120.0);
    let center = vec2(370.0, 85.0);
    let grab = vec2(370.0, 20.0);
    let rot = nb_ink::select::drag_transform(nb_ink::select::TransformHandle::Rotate, &b, grab, center + (grab - center).rotate(31f32.to_radians()), false, true);
    let sc = nb_ink::select::drag_transform(nb_ink::select::TransformHandle::Corner(2), &b, b.max, b.min + (b.max - b.min) * 1.3, true, false);
    let m = base.then(&sc).then(&rot).then(&Affine::translate(vec2(110.0, 120.0)));
    ctx.add_mesh(shape_mesh(&tri, &m, &style(Rgba8::rgb(20, 20, 24), Some(Rgba8::rgb(0xF3, 0x83, 0xA8))), &c));
    // Lasso en cours (tirets) autour des deux premiers mots + boîte de sélection et poignées.
    let lasso: Vec<Vec2> = (0..=60).map(|i| { let a = i as f32 / 60.0 * core::f32::consts::TAU; vec2(140.0 + a.cos() * 95.0, 82.0 + a.sin() * 30.0 + (a * 3.0).sin() * 4.0) }).collect();
    let mut m = Mesh::default();
    polylines_mesh(&[lasso], 1.2, Rgba8::rgb(0x2f, 0x7c, 0xf6), true, &c, &mut m);
    ctx.live.push(m, Blend::Over, Space::Page);
    ctx.live.push(selection_mesh(&Rect::new(56.0, 66.0, 226.0, 98.0), 1.75, &c), Blend::Over, Space::Page);
    // Guides d'alignement (rouges) pendant un déplacement.
    let (_off, guides) = nb_ink::shapes::snap_to_guides(&Rect::new(332.0, 150.0, 400.0, 200.0), &[b], nb_ink::shapes::guide_tolerance(3.0));
    let lines: Vec<Vec<Vec2>> = guides
        .iter()
        .map(|g| match g.axis {
            nb_ink::shapes::GuideAxis::X => vec![vec2(g.at, g.from), vec2(g.at, g.to)],
            nb_ink::shapes::GuideAxis::Y => vec![vec2(g.from, g.at), vec2(g.to, g.at)],
        })
        .collect();
    let mut gm = Mesh::default();
    polylines_mesh(&lines, 1.2, Rgba8::rgb(235, 30, 30), false, &c, &mut gm);
    ctx.live.push(gm, Blend::Over, Space::Page);
}

fn tools(ctx: &mut Ctx) {
    let c = ctx.c;
    let ruler = Ruler { center: vec2(250.0, 110.0), angle: -20f32.to_radians(), length: 380.0, ..Default::default() };
    ctx.live.push(ruler_mesh(&ruler, &c), Blend::Over, Space::Page);
    // Trait accroché au bord inférieur de la règle.
    let raw: Vec<InputSample> = (0..80).map(|i| {
        let (a, b) = ruler.edge(RulerEdge::Bottom);
        let p = a.lerp(b, 0.1 + i as f32 * 0.008) + vec2(0.0, 6.0 + (i as f32 * 0.7).sin() * 3.0);
        InputSample::pen(p.x, p.y, i as f64 * 6.0, 0.5)
    }).collect();
    let edge = ruler.capture_edge(raw[0].pos(), c.pen_width).unwrap_or(RulerEdge::Bottom);
    let snapped: Vec<InputSample> = raw.iter().map(|s| { let p = ruler.snap_to_edge(s.pos(), edge, c.pen_width * 1.29); InputSample { x: p.x, y: p.y, ..*s } }).collect();
    let mut red = Brush::ballpoint(&c);
    red.color = Rgba8::rgb(0xBF, 0x18, 0x18);
    ctx.stroke(red, &snapped);
    // Mesure : ligne cotée et surface.
    let scale = MeasurementScale::default();
    let (a, b) = (vec2(60.0, 230.0), vec2(290.0, 230.0));
    let line = ShapeGeometry::Line { start: nb_model::values::Point::new(0.0, 0.0), control1: None, control2: None, end: nb_model::values::Point::new(b.x - a.x, 0.0), arrow_head: true };
    ctx.add_mesh(shape_mesh(&line, &Affine::translate(a), &ShapeStyle { border: 2.0, ..style(Rgba8::rgb(0x09, 0x57, 0xB9), None) }, &c));
    let (len, _) = measure_polyline(&[a, b], false, &scale).unwrap();
    ctx.live.push(measure_label_mesh(&format_measure(len, MeasureUnit::Centimeters, false), vec2(175.0, 230.0), Rgba8::rgb(0x09, 0x57, 0xB9), &c), Blend::Over, Space::Page);
    let poly = vec![vec2(330.0, 200.0), vec2(450.0, 200.0), vec2(450.0, 260.0), vec2(330.0, 260.0)];
    ctx.add_mesh(shape_mesh(&ShapeGeometry::Polygon { points: poly.iter().map(|p| nb_model::values::Point::new(p.x, p.y)).collect() }, &Affine::IDENTITY, &ShapeStyle { border: 2.0, ..style(Rgba8::rgb(0x1E, 0x70, 0x22), Some(Rgba8::rgba(0x9B, 0xD1, 0x9D, 120))) }, &c));
    let (_, area) = measure_polyline(&poly, true, &scale).unwrap();
    ctx.live.push(measure_label_mesh(&format_measure(area.unwrap(), MeasureUnit::Centimeters, true), vec2(390.0, 230.0), Rgba8::rgb(0xFF, 0xF4, 0x93), &c), Blend::Over, Space::Page);
    // Rubans d'étude : 9 motifs, le dernier révélé, sur du texte.
    words(ctx, Brush::fountain(&c), vec2(60.0, 300.0), 4, 7);
    for (k, p) in TapePattern::ALL.iter().enumerate() {
        let mut t = Brush::tape(&c);
        t.tape_pattern = *p as u8;
        t.color = Rgba8::from_u24(nb_ink::tools::TAPE_COLORS[k % 4]);
        let y = 290.0 + (k / 3) as f32 * 26.0 + if k >= 3 { 12.0 } else { 0.0 };
        let x = 60.0 + (k % 3) as f32 * 150.0;
        let s = synth::sample_curve(move |u| vec2(x + u * 130.0, y), |_| 0.5, 300.0, 0.0, None);
        if let Some(st) = build_stroke(t, &c, &s) {
            let mut st2 = st.clone();
            st2.brush.tape_revealed = k == 8;
            ctx.add_mesh(nb_render::stroke_mesh(&st2, &c));
        }
    }
    // Laser sans traînée : seul le point suit le doigt.
    let mut m = Mesh::default();
    let lb = Brush::laser(&c);
    let mut trail = nb_ink::laser::LaserTrail::new(c.laser_fade_ms);
    trail.push(vec2(520.0, 120.0), 1000.0);
    trail.push(vec2(520.5, 120.2), 1001.0);
    nb_render::laser_mesh(&trail, 1001.0, &lb, &c, &mut m);
    ctx.live.push(m, Blend::Over, Space::Page);
}

fn layout_paged(ctx: &mut Ctx) {
    let c = ctx.c;
    let rects = nb_render::stack_pages(&[(612.0, 792.0), (612.0, 792.0), (792.0, 612.0)], 16.0);
    let flairs = [Flair::Lines, Flair::Grid, Flair::Dots];
    let pages: Vec<Page> = rects.iter().zip(flairs).map(|(r, f)| Page { rect: *r, ..Page::letter(&c, f) }).collect();
    ctx.r.set_pages(pages, LayoutKind::Paged);
    for (i, r) in rects.iter().enumerate() {
        words(ctx, Brush::fountain(&c), r.min + vec2(60.0, 80.0), 5, 30 + i as u32);
        ctx.stroke(Brush::calligraphy(&c), &synth::figure_eight(r.min + vec2(300.0, 300.0), 120.0, 0.0));
    }
}

fn whiteboard(ctx: &mut Ctx) {
    let c = ctx.c;
    let mut p = Page::letter(&c, Flair::Dots);
    p.rect = Rect::new(-1.0e6, -1.0e6, 1.0e6, 1.0e6);
    p.paper.background = Rgba8::rgb(250, 250, 248);
    ctx.r.set_pages(vec![p], LayoutKind::Whiteboard);
    ctx.stroke(Brush::fountain(&c), &synth::spiral(vec2(-200.0, 100.0), 150.0, 4.0, 0.0));
    words(ctx, Brush::ballpoint(&c), vec2(-500.0, -150.0), 6, 4);
    ctx.stroke(Brush::calligraphy(&c), &synth::figure_eight(vec2(300.0, 150.0), 180.0, 0.0));
}

fn zoom_view(ctx: &mut Ctx) {
    let c = ctx.c;
    words(ctx, Brush::fountain(&c), vec2(60.0, 120.0), 5, 2);
    words(ctx, Brush::fountain(&c), vec2(60.0, 168.0), 2, 8);
    let zv = nb_ink::tools::ZoomView::new(Rect::new(70.0, 146.0, 220.0, 182.0), (900.0, 216.0), 36.0, 576.0);
    // Cadre cible sur la page.
    let f = zv.frame;
    let mut m = Mesh::default();
    polylines_mesh(&[vec![f.min, vec2(f.max.x, f.min.y), f.max, vec2(f.min.x, f.max.y), f.min]], 1.2, Rgba8::rgb(0x2f, 0x7c, 0xf6), false, &c, &mut m);
    ctx.live.push(m, Blend::Over, Space::Page);
    // Panneau (fond) dessiné dans la vue principale, contenu agrandi dans la vue secondaire.
    let mut panel = Mesh::default();
    panel.push_rect(Rect::new(0.0, 384.0, 918.0, 630.0), Rgba8::rgb(235, 236, 240));
    ctx.live.push(panel, Blend::Over, Space::Screen);
    let cam = Camera { origin: f.min, zoom: zv.magnification(), size_px: (900, 216) };
    ctx.inset = Some((cam, [9.0, 399.0, 900.0, 216.0]));
}

struct ProcPdf;
impl PageBackgroundProvider for ProcPdf {
    fn page_image(&self, _page: usize, px_per_pt: f32) -> Option<RgbaImage> {
        let (w, h) = ((612.0 * px_per_pt) as u32, (792.0 * px_per_pt) as u32);
        let mut px = vec![255u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let (fx, fy) = (x as f32 / px_per_pt, y as f32 / px_per_pt);
                let i = ((y * w + x) * 4) as usize;
                // En-tête bleu, filets gris, cadre : une « page PDF » procédurale.
                let header = fy < 70.0 && fy > 30.0 && fx > 36.0 && fx < 576.0;
                let rule = (fy - 100.0) % 18.0 < 0.8 && fy > 100.0 && fx > 36.0 && fx < 576.0 && fy < 760.0;
                let col = if header { [0x18, 0x25, 0x88] } else if rule { [200, 200, 205] } else { [252, 251, 247] };
                px[i..i + 3].copy_from_slice(&col);
            }
        }
        Some(RgbaImage { width: w, height: h, pixels: px })
    }
}

struct GlyphText(Vec<GlyphRun>);
impl TextLayerProvider for GlyphText {
    fn glyph_runs(&self, page: usize) -> Vec<GlyphRun> {
        if page == 0 {
            self.0.clone()
        } else {
            Vec::new()
        }
    }
}

fn glyph_run(text: &str, origin: Vec2, size: f32, color: Rgba8, c: &InkConstants) -> GlyphRun {
    // Contours des glyphes de la police au trait (en attendant les glyphes de nb-text).
    let mut b = Brush::ballpoint(c);
    b.width = size * 0.14;
    let mut contours = Vec::new();
    for l in nb_ink::glyphs::text_strokes(text, origin, size) {
        let pts: Vec<StrokePoint> = l.iter().map(|p| StrokePoint::new(*p, b.width)).collect();
        let o = nb_ink::stroke_outline(&pts, &b, c);
        for shape in nb_ink::boolean::union(&nb_ink::boolean::outline_contours(&o)) {
            contours.extend(shape);
        }
    }
    GlyphRun { color, contours }
}

fn media(ctx: &mut Ctx) {
    let c = ctx.c;
    ctx.r.set_background_provider(Some(Box::new(ProcPdf)));
    // Image procédurale : dégradé + damier.
    let (w, h) = (256u32, 192u32);
    let mut px = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let i = ((y * w + x) * 4) as usize;
            let check = ((x / 32) + (y / 32)) % 2 == 0;
            px[i] = (x * 255 / w) as u8;
            px[i + 1] = if check { 200 } else { 120 };
            px[i + 2] = (y * 255 / h) as u8;
            px[i + 3] = 255;
        }
    }
    // Repère « R » dans le coin haut-gauche pour voir miroirs et rotation.
    for y in 8..40u32 {
        for x in 8..14u32 {
            let i = ((y * w + x) * 4) as usize;
            px[i..i + 3].copy_from_slice(&[255, 255, 255]);
        }
    }
    let img = RgbaImage { width: w, height: h, pixels: px };
    ctx.r.set_image(1, &img);
    ctx.r.set_image_block(10, ImageBlock::new(1, Rect::new(60.0, 110.0, 220.0, 230.0), 12f32.to_radians(), None, false, false));
    ctx.r.set_image_block(11, ImageBlock::new(1, Rect::new(260.0, 110.0, 380.0, 200.0), 0.0, Some(Rect::new(0.0, 0.0, 0.5, 0.5)), true, false));
    ctx.r.set_image_block(12, ImageBlock::new(1, Rect::new(420.0, 110.0, 540.0, 200.0), 0.0, None, false, true));
    // Couche texte (glyphes) : surligneur dessous, encre dessus.
    let runs = vec![glyph_run("3.14 cm - 42.0 km", vec2(60.0, 260.0), 18.0, Rgba8::rgb(0x17, 0x1a, 0x20), &c), glyph_run("2026 - 13.11", vec2(60.0, 300.0), 18.0, Rgba8::rgb(0x42, 0x78, 0xff), &c)];
    ctx.r.set_text_provider(Some(Box::new(GlyphText(runs))));
    let mut hl = Brush::highlighter(&c);
    hl.straighten_on_hold = false;
    ctx.stroke(hl, &synth::sample_curve(|u| vec2(55.0 + u * 230.0, 268.0), |_| 0.5, 300.0, 0.0, None));
    let mut pen = Brush::fountain(&c);
    pen.color = Rgba8::rgb(0xBF, 0x18, 0x18);
    ctx.stroke(pen, &synth::sample_curve(|u| vec2(55.0 + u * 160.0, 312.0 + (u * 12.0).sin() * 2.0), |u| 0.4 + 0.3 * u, 200.0, 0.0, None));
}

fn lod(ctx: &mut Ctx) {
    let c = ctx.c;
    let mut doc = std::mem::replace(&mut ctx.doc, Doc::new(c));
    crate::canvas::load_stress(&mut doc, ctx.r, &c, 10_000);
    ctx.doc = doc;
}

fn lod_full(ctx: &mut Ctx) {
    ctx.r.opts.lod_scale = 0.0;
    lod(ctx);
}

/// Toutes les scènes de la phase 1.
pub fn features() -> Vec<Feature> {
    let page = Rect::new(40.0, 40.0, 350.0, 230.0);
    let half = Rect::new(0.0, 0.0, 612.0, 420.0);
    vec![
        Feature { name: "eraser_exact", region: page, zoom: 3.0, flair: Flair::None, build: eraser_exact },
        Feature { name: "shapes", region: Rect::new(0.0, 0.0, 612.0, 420.0), zoom: 1.5, flair: Flair::Grid, build: shapes },
        Feature { name: "connectors", region: half, zoom: 1.5, flair: Flair::Dots, build: connectors },
        Feature { name: "selection", region: Rect::new(40.0, 20.0, 560.0, 300.0), zoom: 1.75, flair: Flair::Lines, build: selection },
        Feature { name: "tools", region: Rect::new(0.0, 0.0, 612.0, 420.0), zoom: 1.5, flair: Flair::None, build: tools },
        Feature { name: "layout_paged", region: Rect::new(-40.0, -20.0, 852.0, 2240.0), zoom: 0.4, flair: Flair::Lines, build: layout_paged },
        Feature { name: "whiteboard", region: Rect::new(-800.0, -400.0, 700.0, 500.0), zoom: 0.6, flair: Flair::Dots, build: whiteboard },
        Feature { name: "zoom_view", region: half, zoom: 1.5, flair: Flair::Lines, build: zoom_view },
        Feature { name: "media", region: Rect::new(0.0, 0.0, 612.0, 360.0), zoom: 1.5, flair: Flair::None, build: media },
        Feature { name: "lod", region: Rect::new(0.0, 0.0, 612.0, 792.0), zoom: 0.5, flair: Flair::Lines, build: lod },
        Feature { name: "lod_full", region: Rect::new(0.0, 0.0, 612.0, 792.0), zoom: 0.5, flair: Flair::Lines, build: lod_full },
    ]
}

/// Rend une scène hors écran.
pub fn render(f: &Feature, device: &nb_render::wgpu::Device, queue: &nb_render::wgpu::Queue, format: nb_render::wgpu::TextureFormat, samples: u32) -> (u32, u32, Vec<u8>) {
    let c = InkConstants::default();
    let mut r = Renderer::new(device, queue, format, samples, Page::letter(&c, f.flair), &c);
    let size = ((f.region.width() * f.zoom).round() as u32, (f.region.height() * f.zoom).round() as u32);
    let camera = Camera { origin: f.region.min, zoom: f.zoom, size_px: size };
    let (live, inset) = {
        let mut ctx = Ctx { r: &mut r, live: LiveScene::default(), c, doc: Doc::new(c), next: 0, inset: None };
        (f.build)(&mut ctx);
        (std::mem::take(&mut ctx.live), ctx.inset)
    };
    let off = nb_render::offscreen::Offscreen::new(device, format, size);
    r.opts.tile_budget = usize::MAX;
    r.render(off.view(), &camera, &live, 0.0);
    if let Some((cam, vp)) = inset {
        r.render_view(off.view(), size, &cam, Some(vp), &LiveScene::default(), 0.0, false);
    }
    (size.0, size.1, off.read_rgba(device, queue))
}

/// Vignette (API `render_thumbnail`) d'une page avec du contenu.
pub fn thumbnail(device: &nb_render::wgpu::Device, queue: &nb_render::wgpu::Queue, format: nb_render::wgpu::TextureFormat, samples: u32) -> (u32, u32, Vec<u8>) {
    let c = InkConstants::default();
    let mut r = Renderer::new(device, queue, format, samples, Page::letter(&c, Flair::Lines), &c);
    {
        let mut ctx = Ctx { r: &mut r, live: LiveScene::default(), c, doc: Doc::new(c), next: 0, inset: None };
        words(&mut ctx, Brush::fountain(&c), vec2(60.0, 90.0), 6, 1);
        words(&mut ctx, Brush::ballpoint(&c), vec2(60.0, 138.0), 5, 2);
        let mut hl = Brush::highlighter(&c);
        hl.straighten_on_hold = false;
        ctx.stroke(hl, &synth::sample_curve(|u| vec2(55.0 + u * 300.0, 86.0), |_| 0.5, 300.0, 0.0, None));
        ctx.stroke(Brush::calligraphy(&c), &synth::figure_eight(vec2(306.0, 400.0), 150.0, 0.0));
    }
    let page = r.page().rect;
    nb_render::offscreen::render_thumbnail(&mut r, page, 864)
}

