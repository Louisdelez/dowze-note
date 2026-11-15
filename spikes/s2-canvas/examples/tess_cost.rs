use nb_ink::{build_stroke, synth, vec2, Brush, InkConstants};
use std::time::Instant;
fn main() {
    let c = InkConstants::default();
    let samples = synth::cursive_word(vec2(50.0, 50.0), 9.0, 6, &mut synth::Rng::new(3), 0.0);
    for (name, b) in [("fountain", Brush::fountain(&c)), ("ballpoint", Brush::ballpoint(&c)), ("pencil", Brush::pencil(&c, 1)), ("calligraphy", Brush::calligraphy(&c)), ("highlighter", Brush::highlighter(&c)), ("dash", Brush::dashed(&c))] {
        let s = build_stroke(b, &c, &samples).unwrap();
        let t = Instant::now();
        let mut o = None;
        for _ in 0..50 { o = Some(nb_ink::stroke_outline(&s.points, &b, &c)); }
        let to = t.elapsed().as_secs_f64() * 1000.0 / 50.0;
        let o = o.unwrap();
        let t = Instant::now();
        let mut n = 0;
        for _ in 0..50 { let mut m = nb_render::Mesh::default(); nb_render::mesh::tessellate_outline(&o, b.color, 0, c.arc_tolerance * 2.0, &mut m); n = m.indices.len() / 3; }
        let tt = t.elapsed().as_secs_f64() * 1000.0 / 50.0;
        println!("{name:<12} pts {:>4} contours {:>4} verts {:>6} → outline {to:.3} ms, tess {tt:.3} ms, {n} tris", s.points.len(), o.contours.len(), o.vertex_count());
    }
}
