//! Compare le rendu hors écran aux images de référence `golden/*.png` (tolérance : 0,5 % de
//! pixels à plus de 24 niveaux d'écart). Ignoré s'il n'y a pas de GPU.

#[test]
fn golden_images_match() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("golden");
    if nb_render::gpu::headless().is_err() {
        eprintln!("pas de GPU : test ignoré");
        return;
    }
    let failures = s2_canvas::golden::run(&dir, true).expect("rendu des images de référence");
    assert_eq!(failures, 0, "{failures} image(s) différente(s) — voir golden/*.actual.png");
}

#[test]
fn recording_roundtrip() {
    let rec = s2_canvas::record::Recording::synthetic(2, 80.0);
    let back = s2_canvas::record::Recording::from_text(&rec.to_text());
    assert_eq!(rec.events.len(), back.events.len());
    assert!((rec.duration_ms() - back.duration_ms()).abs() < 0.01);
}

/// Le compactage des blocs GPU après suppressions ne change pas l'image.
#[test]
fn compaction_preserves_rendering() {
    use nb_ink::{build_stroke, Brush, InkConstants};
    use nb_render::offscreen::{image_diff, Offscreen};
    use nb_render::{stroke_mesh, Camera, Flair, LiveScene, Page, Renderer};
    let Ok((_i, adapter, device, queue)) = nb_render::gpu::headless() else { return };
    let c = InkConstants::default();
    let format = nb_render::wgpu::TextureFormat::Rgba8Unorm;
    let samples = nb_render::pick_sample_count(&adapter, format);
    let strokes: Vec<_> = nb_ink::synth::stress_page(3000, 612.0, 792.0, 36.0, 5).iter().filter_map(|s| build_stroke(Brush::fountain(&c), &c, s)).collect();
    let mut a = Renderer::new(&device, &queue, format, samples, Page::letter(&c, Flair::Lines), &c);
    let mut b = Renderer::new(&device, &queue, format, samples, Page::letter(&c, Flair::Lines), &c);
    for (i, s) in strokes.iter().enumerate() {
        let m = stroke_mesh(s, &c);
        a.add_stroke(i as u64 + 1, s.brush.layer(), m.bounds.unwrap(), &m.mesh);
        if i % 3 == 0 {
            b.add_stroke(i as u64 + 1, s.brush.layer(), m.bounds.unwrap(), &m.mesh);
        }
    }
    for i in 0..strokes.len() {
        if i % 3 != 0 {
            a.remove_stroke(i as u64 + 1);
        }
    }
    let st = a.store_stats();
    assert!(st.compactions > 0, "{st:?}");
    // Sans compactage, 2/3 des sommets resteraient morts ; ici plus de la moitié sont vivants.
    assert!(st.alive_vertices * 2 > st.vertices, "{st:?}");
    let cam = Camera { origin: nb_ink::vec2(0.0, 0.0), zoom: 1.0, size_px: (612, 792) };
    let off = Offscreen::new(&device, format, cam.size_px);
    off.render(&mut a, &cam, &LiveScene::default(), 0.0);
    let ia = off.read_rgba(&device, &queue);
    off.render(&mut b, &cam, &LiveScene::default(), 0.0);
    let ib = off.read_rgba(&device, &queue);
    let (bad, _) = image_diff(&ia, &ib, 8);
    assert!(bad < 0.001, "{bad}");
}
