//! Images de référence (golden) : chaque plume rendue hors écran en PNG.
//!
//! `s2-canvas golden` (ré)écrit `golden/*.png` ; `s2-canvas golden --check` compare au disque.

use crate::doc::Doc;
use nb_ink::eraser::EraserPath;
use nb_ink::laser::LaserTrail;
use nb_ink::synth::{self, Rng};
use nb_ink::{build_stroke, vec2, Brush, InkConstants, InputSample, Rect, Stroke, Vec2};
use nb_render::offscreen::{decode_png, encode_png, image_diff, Offscreen};
use nb_render::{laser_mesh, Blend, Camera, Flair, LiveScene, Page, Renderer, Space};
use std::path::{Path, PathBuf};

struct Scene {
    name: &'static str,
    flair: Flair,
    region: Rect,
    zoom: f32,
    strokes: Vec<Stroke>,
    erase: Vec<(EraserPath, bool)>,
    laser: Option<LaserTrail>,
}

fn words(brush: Brush, c: &InkConstants, origin: Vec2, n: usize, seed: u32) -> Vec<Stroke> {
    let mut rng = Rng::new(seed);
    let mut out = Vec::new();
    let mut x = origin.x;
    for i in 0..n {
        let loops = 3 + (rng.next_u32() % 4) as usize;
        let s = synth::cursive_word(vec2(x, origin.y), 9.0, loops, &mut rng, i as f64 * 1000.0);
        let w = s.iter().map(|p| p.x).fold(f32::MIN, f32::max) - x;
        out.extend(build_stroke(brush, c, &s));
        x += w + 12.0;
    }
    out
}

fn check_mark(origin: Vec2, t0: f64) -> Vec<InputSample> {
    let pts = [origin, origin + vec2(8.0, 10.0), origin + vec2(26.0, -16.0)];
    synth::sample_curve(
        move |u| {
            if u < 0.35 {
                pts[0].lerp(pts[1], u / 0.35)
            } else {
                pts[1].lerp(pts[2], (u - 0.35) / 0.65)
            }
        },
        |u| 0.4 + 0.4 * u,
        200.0,
        t0,
        None,
    )
}

fn pen_scene(name: &'static str, brush: Brush, c: &InkConstants) -> Scene {
    let mut strokes = words(brush, c, vec2(50.0, 70.0), 4, 7);
    strokes.extend(build_stroke(brush, c, &synth::wave(vec2(52.0, 110.0), 200.0, 12.0, 0.0)));
    strokes.extend(build_stroke(brush, c, &synth::spiral(vec2(300.0, 175.0), 34.0, 3.0, 0.0)));
    strokes.extend(build_stroke(brush, c, &synth::figure_eight(vec2(110.0, 180.0), 40.0, 0.0)));
    strokes.extend(build_stroke(brush, c, &check_mark(vec2(190.0, 185.0), 0.0)));
    // Tapotement (point).
    strokes.extend(build_stroke(brush, c, &[InputSample::pen(232.0, 190.0, 0.0, 0.5)]));
    Scene { name, flair: Flair::None, region: Rect::new(40.0, 40.0, 350.0, 230.0), zoom: 3.0, strokes, erase: vec![], laser: None }
}

fn scenes(c: &InkConstants) -> Vec<Scene> {
    let mut v = vec![
        pen_scene("fountain", Brush::fountain(c), c),
        pen_scene("ballpoint", Brush::ballpoint(c), c),
        pen_scene("calligraphy", Brush::calligraphy(c), c),
        pen_scene("dash", Brush::dashed(c), c),
        pen_scene("dots", Brush::dotted(c), c),
    ];
    // Crayon : écriture + hachures inclinées.
    let mut pencil = pen_scene("pencil", Brush::pencil(c, 1234), c);
    pencil.strokes.retain(|s| s.points.len() > 1);
    for (i, s) in synth::shading(vec2(240.0, 60.0), 90.0, 50.0, 14, 0.0).into_iter().enumerate() {
        pencil.strokes.extend(build_stroke(Brush::pencil(c, 99 + i as u32), c, &s));
    }
    v.push(pencil);
    // Surligneur par-dessus de l'encre : doit rester dessous.
    let mut hl = Scene {
        name: "highlighter",
        flair: Flair::Lines,
        region: Rect::new(40.0, 40.0, 350.0, 230.0),
        zoom: 3.0,
        strokes: words(Brush::fountain(c), c, vec2(50.0, 68.0), 4, 3),
        erase: vec![],
        laser: None,
    };
    hl.strokes.extend(words(Brush::ballpoint(c), c, vec2(50.0, 140.0), 4, 5));
    let hb = Brush::highlighter(c);
    hl.strokes.extend(build_stroke(hb, c, &synth::sample_curve(|u| vec2(46.0 + u * 250.0, 64.0 + u * 1.5), |_| 0.5, 300.0, 0.0, None)));
    hl.strokes.extend(build_stroke(hb, c, &synth::sample_curve(|u| vec2(46.0 + u * 200.0, 136.0 + (u * 6.0).sin()), |_| 0.5, 300.0, 0.0, None)));
    // Chevauchement de deux surlignages.
    hl.strokes.extend(build_stroke(hb, c, &synth::sample_curve(|u| vec2(120.0 + u * 30.0, 50.0 + u * 150.0), |_| 0.5, 300.0, 0.0, None)));
    v.push(hl);
    // Gomme partielle et gomme de trait entier.
    let mut er = pen_scene("eraser", Brush::fountain(c), c);
    er.erase.push((EraserPath::new(vec![vec2(100.0, 40.0), vec2(110.0, 230.0)], 6.0), true));
    er.erase.push((EraserPath::new(vec![vec2(280.0, 150.0), vec2(330.0, 200.0)], 4.0), true));
    er.erase.push((EraserPath::new(vec![vec2(150.0, 105.0), vec2(152.0, 115.0)], 3.0), false));
    v.push(er);
    // Ruban d'étude + laser.
    let mut tl = Scene {
        name: "tape_laser",
        flair: Flair::Grid,
        region: Rect::new(40.0, 40.0, 350.0, 230.0),
        zoom: 3.0,
        strokes: words(Brush::fountain(c), c, vec2(50.0, 80.0), 4, 11),
        erase: vec![],
        laser: None,
    };
    tl.strokes.extend(build_stroke(Brush::tape(c), c, &synth::sample_curve(|u| vec2(48.0 + u * 160.0, 76.0), |_| 0.5, 300.0, 0.0, None)));
    let mut laser = LaserTrail::new(c.laser_fade_ms);
    for s in synth::spiral(vec2(250.0, 170.0), 40.0, 1.6, 0.0) {
        laser.push(s.pos(), s.t);
    }
    tl.laser = Some(laser);
    v.push(tl);
    // Gros plans (coins, centre de spirale, effilements).
    for (name, brush, region) in [
        ("detail_fountain", Brush::fountain(c), Rect::new(40.0, 50.0, 140.0, 125.0)),
        ("detail_calligraphy", Brush::calligraphy(c), Rect::new(255.0, 135.0, 345.0, 215.0)),
        ("detail_check_ballpoint", Brush::ballpoint(c), Rect::new(180.0, 160.0, 240.0, 205.0)),
    ] {
        let mut sc = pen_scene("detail", brush, c);
        sc.name = name;
        sc.region = region;
        sc.zoom = 8.0;
        v.push(sc);
    }
    // Papiers, page entière.
    for (name, flair) in [("paper_lines", Flair::Lines), ("paper_grid", Flair::Grid), ("paper_dots", Flair::Dots)] {
        v.push(Scene { name, flair, region: Rect::new(0.0, 0.0, 612.0, 792.0), zoom: 1.0, strokes: vec![], erase: vec![], laser: None });
    }
    // Vue d'ensemble : chaque plume sur une ligne.
    let mut all = Vec::new();
    let slots = [
        Brush::fountain(c),
        Brush::ballpoint(c),
        Brush::pencil(c, 5),
        Brush::calligraphy(c),
        Brush::dashed(c),
        Brush::dotted(c),
    ];
    for (i, b) in slots.iter().enumerate() {
        all.extend(words(*b, c, vec2(50.0, 90.0 + i as f32 * 48.0), 5, 20 + i as u32));
    }
    all.extend(build_stroke(Brush::highlighter(c), c, &synth::sample_curve(|u| vec2(46.0 + u * 300.0, 86.0), |_| 0.5, 300.0, 0.0, None)));
    v.push(Scene { name: "overview", flair: Flair::Lines, region: Rect::new(0.0, 0.0, 612.0, 420.0), zoom: 1.5, strokes: all, erase: vec![], laser: None });
    v
}

fn render_scene(device: &nb_render::wgpu::Device, queue: &nb_render::wgpu::Queue, format: nb_render::wgpu::TextureFormat, samples: u32, sc: &Scene, c: &InkConstants) -> (u32, u32, Vec<u8>) {
    let page = Page::letter(c, sc.flair);
    let mut r = Renderer::new(device, queue, format, samples, page, c);
    let mut doc = Doc::new(*c);
    for s in &sc.strokes {
        doc.add(&mut r, s);
    }
    for (e, partial) in &sc.erase {
        doc.erase(&mut r, e, *partial);
        doc.end_erase();
    }
    let size = ((sc.region.width() * sc.zoom).round() as u32, (sc.region.height() * sc.zoom).round() as u32);
    let camera = Camera { origin: sc.region.min, zoom: sc.zoom, size_px: size };
    let mut live = LiveScene::default();
    if let Some(l) = &sc.laser {
        let mut m = nb_render::Mesh::default();
        let last_t = 1100.0;
        laser_mesh(l, last_t, &Brush::laser(c), c, &mut m);
        live.push(m, Blend::Over, Space::Page);
    }
    let off = Offscreen::new(device, format, size);
    off.render(&mut r, &camera, &live, 0.0);
    (size.0, size.1, off.read_rgba(device, queue))
}

struct Named<'a> {
    name: &'a str,
    strokes: usize,
}

/// Écrit (ou vérifie) les images de référence. Renvoie le nombre d'écarts.
pub fn run(dir: &Path, check: bool) -> Result<usize, String> {
    let c = InkConstants::default();
    let (_instance, adapter, device, queue) = nb_render::gpu::headless()?;
    let format = nb_render::wgpu::TextureFormat::Rgba8Unorm;
    let samples = nb_render::pick_sample_count(&adapter, format);
    println!("GPU : {} ({:?}), MSAA ×{samples}", adapter.get_info().name, adapter.get_info().backend);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut failures = 0;
    let mut images: Vec<(String, u32, u32, Vec<u8>, usize)> = Vec::new();
    for sc in scenes(&c) {
        let (w, h, rgba) = render_scene(&device, &queue, format, samples, &sc, &c);
        images.push((sc.name.to_string(), w, h, rgba, sc.strokes.len()));
    }
    for f in crate::golden_features::features() {
        let (w, h, rgba) = crate::golden_features::render(&f, &device, &queue, format, samples);
        images.push((f.name.to_string(), w, h, rgba, 0));
    }
    let (w, h, rgba) = crate::golden_features::thumbnail(&device, &queue, format, samples);
    images.push(("thumbnail".into(), w, h, rgba, 0));
    for (name, w, h, rgba, n) in images {
        let sc = Named { name: &name, strokes: n };
        let path: PathBuf = dir.join(format!("{}.png", sc.name));
        if check {
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            let (gw, gh, g) = decode_png(&bytes)?;
            if (gw, gh) != (w, h) {
                println!("✗ {} : taille {gw}×{gh} ≠ {w}×{h}", sc.name);
                failures += 1;
                continue;
            }
            let (bad, max) = image_diff(&g, &rgba, 24);
            let ok = bad < 0.005;
            println!("{} {} : {:.3} % de pixels différents (écart max {max})", if ok { "✓" } else { "✗" }, sc.name, bad * 100.0);
            if !ok {
                failures += 1;
                let _ = std::fs::write(dir.join(format!("{}.actual.png", sc.name)), encode_png(w, h, &rgba)?);
            }
        } else {
            std::fs::write(&path, encode_png(w, h, &rgba)?).map_err(|e| e.to_string())?;
            println!("écrit {} ({w}×{h}, {} traits)", path.display(), sc.strokes);
        }
    }
    Ok(failures)
}
