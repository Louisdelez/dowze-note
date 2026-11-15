//! Banc d'essai sans fenêtre, déterministe : page de 10 000 traits, scénarios de défilement,
//! de zoom et d'écriture rejouée, temps d'image CPU + GPU (attente de fin du GPU incluse).

use crate::canvas::{load_stress, Canvas, PagePointer};
use crate::doc::Doc;
use crate::record::{RecEvent, Recording};
use crate::stats::Histogram;
use nb_ink::{vec2, InkConstants, InputSample};
use nb_render::offscreen::Offscreen;
use nb_render::wgpu;
use nb_render::{Camera, Flair, LiveScene, Page, Renderer};
use std::time::Instant;

/// Écran simulé : iPad Pro 11" (2388 × 1668 px).
const SIZE: (u32, u32) = (2388, 1668);

fn wait(device: &wgpu::Device) {
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
}

fn timed_frames(r: &mut Renderer, device: &wgpu::Device, off: &Offscreen, cams: &[Camera]) -> (Histogram, usize) {
    let mut h = Histogram::new(100_000);
    let live = LiveScene::default();
    let mut tiles = 0;
    for cam in cams {
        let t = Instant::now();
        let st = r.render(off.view(), cam, &live, 0.0);
        wait(device);
        h.record(t.elapsed().as_secs_f32() * 1000.0);
        tiles += st.tiles_rendered;
    }
    (h, tiles)
}

pub struct BenchArgs {
    pub strokes: usize,
    pub frames: usize,
    pub recording: Option<String>,
}

pub fn run(args: BenchArgs) -> Result<(), String> {
    let c = InkConstants::default();
    let (_instance, adapter, device, queue) = nb_render::gpu::headless()?;
    let format = wgpu::TextureFormat::Bgra8Unorm;
    let samples = nb_render::pick_sample_count(&adapter, format);
    let info = adapter.get_info();
    println!("# Banc S2 — {} ({:?}), MSAA ×{samples}, cible {}×{} px", info.name, info.backend, SIZE.0, SIZE.1);
    let off = Offscreen::new(&device, format, SIZE);
    let page = Page::letter(&c, Flair::Lines);
    let mut r = Renderer::new(&device, &queue, format, samples, page, &c);
    let mut doc = Doc::new(c);

    let t = Instant::now();
    load_stress(&mut doc, &mut r, &c, args.strokes);
    wait(&device);
    let load_ms = t.elapsed().as_secs_f64() * 1000.0;
    let st = r.store_stats();
    let pts: usize = doc.strokes.values().map(|s| s.stroke.points.len()).sum();
    println!(
        "chargement : {} traits en {:.0} ms ({:.1} µs/trait : ajustement + encodage f16 + décodage + contour + tessellation + envoi GPU)",
        doc.len(),
        load_ms,
        load_ms * 1000.0 / doc.len().max(1) as f64
    );
    println!(
        "mémoire : {} sommets, {} indices, {:.1} Mo GPU en {} blocs ; EncodedCenterPath {:.1} Ko ({:.1} o/trait, {} points décodés)",
        st.vertices,
        st.indices,
        st.gpu_bytes as f64 / 1e6,
        st.chunks,
        doc.encoded_bytes as f64 / 1024.0,
        doc.encoded_bytes as f64 / doc.len().max(1) as f64,
        pts
    );

    let n = args.frames;
    let fit = Camera::fit(r.page().rect, SIZE, 24.0);
    let report = |name: &str, h: &Histogram, tiles: usize| {
        println!("{name:<44} {} · tuiles rendues {tiles}", h.summary());
    };

    // 1. Page entière, statique (tuiles en cache après la 1re image).
    let (h, tiles) = timed_frames(&mut r, &device, &off, &vec![fit; n]);
    report("page entière, statique (tuiles)", &h, tiles);
    let first = h.values().first().copied().unwrap_or(0.0);
    println!("  1re image (rendu de toutes les tuiles visibles) : {first:.1} ms");

    // 1 bis. Re-rendu à chaud de toutes les tuiles visibles (changement de papier, gros effacement).
    let mut warm = Histogram::new(100);
    for _ in 0..5 {
        r.invalidate_all();
        let t = Instant::now();
        off.render(&mut r, &fit, &LiveScene::default(), 0.0);
        wait(&device);
        warm.record(t.elapsed().as_secs_f32() * 1000.0);
    }
    report("re-rendu à chaud des 20 tuiles visibles", &warm, 0);

    // 2. Même chose sans tuiles : tout est redessiné à chaque image.
    r.opts.use_tiles = false;
    let (h, _) = timed_frames(&mut r, &device, &off, &vec![fit; n]);
    report("page entière, statique (direct, sans tuiles)", &h, 0);
    r.opts.use_tiles = true;

    // 3. Défilement à 200 % : 8 px par image.
    let mut cam = Camera { zoom: 2.0 * fit.zoom, ..fit };
    cam.origin = vec2(0.0, 0.0);
    let cams: Vec<Camera> = (0..n).map(|i| Camera { origin: vec2(0.0, i as f32 * 8.0 / cam.zoom), ..cam }).collect();
    let (h, tiles) = timed_frames(&mut r, &device, &off, &cams);
    report("défilement 200 % (8 px/image)", &h, tiles);

    // 4. Zoom continu ×1 → ×3 → ×1 (pincement), budget 6 tuiles/image.
    let cams: Vec<Camera> = (0..n)
        .map(|i| {
            let u = i as f32 / n as f32;
            let z = fit.zoom * (1.0 + 2.0 * (u * std::f32::consts::PI).sin());
            let mut c2 = fit;
            c2.zoom_at(vec2(SIZE.0 as f32 * 0.5, SIZE.1 as f32 * 0.5), z / fit.zoom);
            c2
        })
        .collect();
    let (h, tiles) = timed_frames(&mut r, &device, &off, &cams);
    report("zoom continu ×1→×3→×1", &h, tiles);

    // 5. Écriture rejouée par-dessus les 10 000 traits : entrée 240 Hz, images 120 Hz.
    let rec = match &args.recording {
        Some(p) => Recording::from_text(&std::fs::read_to_string(p).map_err(|e| e.to_string())?),
        None => Recording::synthetic(8, 60.0),
    };
    let mut canvas = Canvas::new(r, c, SIZE);
    canvas.doc = doc;
    canvas.hud = false;
    canvas.camera = Camera { zoom: fit.zoom * 1.5, origin: vec2(20.0, 20.0), ..fit };
    let mut frame_h = Histogram::new(100_000);
    let mut live_h = Histogram::new(100_000);
    let mut cpu_h = Histogram::new(100_000);
    let (mut appended, mut rerendered) = (0, 0);
    let mut lat_h = Histogram::new(1_000_000);
    let start_t = rec.events.iter().find_map(|e| match e {
        RecEvent::Pointer { samples, .. } => samples.first().map(|s| s.t),
        _ => None,
    });
    let mut sim = start_t.unwrap_or(0.0);
    let dt = 1000.0 / 120.0;
    let mut idx = 0;
    let mut commits = 0;
    while idx < rec.events.len() {
        sim += dt;
        let mut pending: Vec<f64> = Vec::new();
        while idx < rec.events.len() {
            match &rec.events[idx] {
                RecEvent::Tool(t) => canvas.set_tool(*t),
                RecEvent::Pointer { phase, samples, predicted } => {
                    if samples.first().is_some_and(|s| s.t > sim) {
                        break;
                    }
                    pending.extend(samples.iter().map(|s| s.t));
                    if *phase == crate::record::Phase::Up {
                        commits += 1;
                    }
                    canvas.pointer(PagePointer { phase: *phase, samples: samples.clone(), predicted: predicted.clone() });
                }
            }
            idx += 1;
        }
        canvas.tick(sim);
        let t = Instant::now();
        let live = canvas.live_scene(sim);
        let t_live = t.elapsed().as_secs_f64() * 1000.0;
        let st = canvas.renderer.render(off.view(), &canvas.camera, &live, sim as f32);
        let t_cpu = t.elapsed().as_secs_f64() * 1000.0;
        wait(&device);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        frame_h.record(ms as f32);
        live_h.record(t_live as f32);
        cpu_h.record(t_cpu as f32);
        appended += st.tiles_appended;
        rerendered += st.tiles_rendered;
        // Latence de traitement : attente de l'image suivante (simulée) + coût réel de l'image.
        for ts in pending {
            lat_h.record((sim - ts + ms) as f32);
        }
    }
    println!("{:<44} {}", "écriture rejouée (120 Hz) : image", frame_h.summary());
    println!("{:<44} {}", "  entrée → image prête (hors affichage)", lat_h.summary());
    println!("{:<44} {}", "  dont maillage en direct (CPU)", live_h.summary());
    println!("{:<44} {}", "  dont CPU total (maillage + encodage)", cpu_h.summary());
    println!("  {} traits validés pendant le rejeu, {} traits au total ; tuiles complétées {appended}, re-rendues {rerendered}", commits, canvas.doc.len());
    println!("\nRépartition des temps d'image pendant l'écriture :\n{}", frame_h.ascii(1.0, 14));

    // 6 bis. Gomme partielle exacte (soustraction booléenne) sur la page dense : 20 passages.
    let mut eh = Histogram::new(100);
    let mut touched = 0;
    for k in 0..20 {
        let x = 60.0 + k as f32 * 25.0;
        let t = Instant::now();
        touched += canvas.doc.erase(&mut canvas.renderer, &nb_ink::eraser::EraserPath::new(vec![vec2(x, 40.0), vec2(x + 10.0, 300.0)], 6.0), true);
        canvas.doc.end_erase();
        eh.record(t.elapsed().as_secs_f32() * 1000.0);
    }
    println!("{:<44} {} · {} traits découpés", "gomme exacte (passage de 260 pt, r = 6)", eh.summary(), touched);

    // 6 ter. Niveau de détail : page entière à 25 % (tuiles à chaud), LOD puis maillages complets.
    // 0,35 px/pt : la page Letter occupe ~214 × 277 px (vue d'ensemble, vignettes).
    let far = Camera { zoom: 0.35, origin: vec2(306.0 - SIZE.0 as f32 / 0.7, 396.0 - SIZE.1 as f32 / 0.7), size_px: SIZE };
    for (name, lod) in [("LOD", 0.75f32), ("complet", 0.0)] {
        canvas.renderer.opts.lod_scale = lod;
        let mut h = Histogram::new(100);
        for _ in 0..5 {
            canvas.renderer.invalidate_all();
            let t = Instant::now();
            off.render(&mut canvas.renderer, &far, &LiveScene::default(), 0.0);
            wait(&device);
            h.record(t.elapsed().as_secs_f32() * 1000.0);
        }
        println!("{:<44} {}", format!("re-rendu des tuiles à {:.0} % ({name})", far.zoom * 100.0), h.summary());
    }
    canvas.renderer.opts.lod_scale = 0.75;
    let lod_stats = canvas.renderer.store_lod.stats();
    println!("  maillages LOD : {} sommets ({:.1} Mo) contre {} complets", lod_stats.vertices, lod_stats.gpu_bytes as f64 / 1e6, canvas.renderer.store_stats().vertices);

    // 6 quater. Compactage : suppression d'un trait sur deux.
    let ids: Vec<u64> = canvas.doc.strokes.keys().copied().step_by(2).collect();
    let before = canvas.renderer.store_stats();
    let t = Instant::now();
    for id in &ids {
        canvas.renderer.remove_stroke(*id);
    }
    wait(&device);
    let after = canvas.renderer.store_stats();
    println!(
        "compactage : {} suppressions en {:.0} ms, {} compactages, GPU {:.1} → {:.1} Mo, sommets vivants {:.0} %",
        ids.len(),
        t.elapsed().as_secs_f64() * 1000.0,
        after.compactions - before.compactions,
        before.gpu_bytes as f64 / 1e6,
        after.gpu_bytes as f64 / 1e6,
        after.alive_vertices as f64 * 100.0 / after.vertices.max(1) as f64
    );

    // 6. Coût CPU pur du pipeline d'encre (sans GPU) : un trait de 240 échantillons.
    let samples: Vec<InputSample> = nb_ink::synth::cursive_word(vec2(50.0, 50.0), 9.0, 6, &mut nb_ink::synth::Rng::new(3), 0.0);
    let t = Instant::now();
    let iters = 200;
    for _ in 0..iters {
        let s = nb_ink::build_stroke(nb_ink::Brush::fountain(&c), &c, &samples).unwrap();
        let m = nb_render::stroke_mesh(&s, &c);
        std::hint::black_box(m);
    }
    let per = t.elapsed().as_secs_f64() * 1000.0 / iters as f64;
    println!("CPU : trait de {} échantillons → contour + tessellation : {:.3} ms (re-tessellé à chaque image en direct)", samples.len(), per);
    Ok(())
}
