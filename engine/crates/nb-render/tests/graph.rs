//! Image de référence d'un graphe de fonctions (fonction `graph`) : deux fonctions,
//! intersections, quadrillage, étiquettes en lettres et π. Ignoré sans GPU.
//! `DOWZE_NOTE_UPDATE_GOLDEN=1` réécrit l'image de référence.
#![cfg(feature = "graph")]

use nb_ink::{vec2, InkConstants};
use nb_render::offscreen::{decode_png, encode_png, image_diff, Offscreen};
use nb_render::{wgpu, Camera, Flair, LiveScene, Page, Renderer};

#[test]
fn graph_golden() {
    let Ok((_i, adapter, device, queue)) = nb_render::gpu::headless() else {
        eprintln!("pas de GPU : test sauté");
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let samples = nb_render::pick_sample_count(&adapter, format);
    let c = InkConstants::default();
    let mut r = Renderer::new(&device, &queue, format, samples, Page::letter(&c, Flair::None), &c);
    let mut spec = nb_plot::GraphSpec::of(&["f(x) = x^2 - 2", "g(x) = sin x"]);
    spec.pi_units = true;
    spec.x_label = "x".into();
    spec.y_label = "y".into();
    spec.width = 420.0;
    spec.height = 300.0;
    let g = nb_plot::plot(&spec).unwrap();
    let mut labels = nb_text::label::LabelShaper::new();
    let m = nb_render::graph::graph_mesh(&g, vec2(40.0, 40.0), &mut labels, &c);
    let b = m.bounds.unwrap();
    assert!(b.max.x <= 40.0 + 420.0 + 2.0 && b.max.y <= 40.0 + 300.0 + 2.0);
    r.add_stroke(1, nb_ink::Layer::Ink, b, &m.mesh);
    let cam = Camera { origin: vec2(0.0, 0.0), zoom: 1.0, size_px: (500, 380) };
    let off = Offscreen::new(&device, format, cam.size_px);
    off.render(&mut r, &cam, &LiveScene::default(), 0.0);
    let rgba = off.read_rgba(&device, &queue);
    // Encre présente : courbes colorées (bleu et rouge) et texte gris foncé.
    let count = |f: &dyn Fn(&[u8]) -> bool| rgba.chunks(4).filter(|p| f(p)).count();
    assert!(count(&|p| p[2] > 180 && p[0] < 90) > 300, "courbe bleue");
    assert!(count(&|p| p[0] > 180 && p[1] < 120 && p[2] < 90) > 300, "courbe rouge");
    if let Ok(d) = std::env::var("DOWZE_NOTE_GRAPH_DUMP") {
        std::fs::write(d, encode_png(cam.size_px.0, cam.size_px.1, &rgba).unwrap()).unwrap();
    }
    let dark = count(&|p| p[0] < 120 && p[1] < 120 && p[2] < 120);
    assert!(dark > 300, "axes et étiquettes : {dark} px");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/golden/graph.png");
    let png = encode_png(cam.size_px.0, cam.size_px.1, &rgba).unwrap();
    if std::env::var("DOWZE_NOTE_UPDATE_GOLDEN").is_ok() || !std::path::Path::new(path).exists() {
        std::fs::write(path, &png).unwrap();
        eprintln!("image de référence écrite : {path}");
        return;
    }
    let (w, h, want) = decode_png(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!((w, h), cam.size_px);
    let (bad, max) = image_diff(&rgba, &want, 24);
    assert!(bad < 0.002, "{:.3} % de pixels différents (écart max {max})", bad * 100.0);
}
