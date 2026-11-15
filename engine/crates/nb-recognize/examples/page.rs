//! Latence d'une page de 10 lignes manuscrites (synthétiques) par moteur.
//! `cargo run --release -p nb-recognize --example page --features synth,onnx,vision -- [models]`

// Sans les fonctions des moteurs, une partie du banc est inutilisée.
#![allow(dead_code, unused_variables, unused_imports)]
use std::time::Instant;

use nb_recognize::engine::Recognizer;
use nb_recognize::lang::Language;
use nb_recognize::synth::{system_fonts, SynthFont, Writer};
use nb_recognize::HandwritingRecognizer;

const LINES: &[&str] = &[
    "lecture notes on cell biology",
    "the nucleus contains genetic material",
    "ribosomes build proteins from amino acids",
    "the membrane controls what enters the cell",
    "energy comes from the mitochondria",
    "plants also have chloroplasts",
    "remember the quiz on thursday",
    "read chapter four before class",
    "ask about the lab report format",
    "review diagrams of mitosis",
];

fn main() {
    let models = std::env::args().nth(1).unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../../models").into());
    let (path, idx) = system_fonts()[0];
    let mut w = Writer::new(SynthFont::load(path, idx).unwrap(), 42);
    let (strokes, _) = w.write_page(LINES, (40.0, 60.0), 20.0, 2.0);
    let truth = LINES.join(" ");
    let en = Language::english();
    let seg = nb_recognize::segment::segment(&strokes, &Default::default());
    println!("page : {} traits, {} lignes segmentées (10 écrites)", strokes.len(), seg.lines.len());
    #[allow(unused_mut)]
    let mut engines: Vec<(&str, Box<dyn HandwritingRecognizer>)> = Vec::new();
    #[cfg(all(feature = "vision", target_os = "macos"))]
    {
        use nb_recognize::backends::vision::{VisionMode, VisionRecognizer};
        engines.push(("Vision (ligne)", Box::new(VisionRecognizer::new(VisionMode::Line))));
        engines.push(("Vision (page)", Box::new(VisionRecognizer::new(VisionMode::Page))));
    }
    #[cfg(feature = "trocr-research")]
    if let Ok(m) = nb_recognize::backends::onnx::TrocrRecognizer::load(&nb_recognize::backends::onnx::DirSource(std::path::Path::new(&models).join("trocr-small-handwritten")), "small") {
        engines.push(("TrOCR small f32", Box::new(m)));
    }
    #[cfg(feature = "onnx")]
    if let Ok(r) = nb_recognize::backends::onnx::PaddleRec::load(&nb_recognize::backends::onnx::DirSource(std::path::Path::new(&models).join("ppocrv5/languages/latin")), "latin") {
        engines.push(("PP-OCRv5 rec latin", Box::new(nb_recognize::backends::onnx::PaddleHandwriting::new(r))));
    }
    for (name, b) in engines {
        let mut r = Recognizer::new(b);
        let _ = r.recognize(&strokes[..5.min(strokes.len())], &en); // chauffe
        let t = Instant::now();
        let res = r.recognize(&strokes, &en).unwrap();
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let hyp = res.text().replace('\n', " ").to_lowercase();
        let ok = hyp.split_whitespace().zip(truth.split_whitespace()).filter(|(a, b)| a == b).count();
        println!("{name} : {ms:.0} ms / page ({:.0} ms / ligne), {} lignes, {ok}/{} mots à la bonne place", ms / 10.0, res.lines.len(), truth.split_whitespace().count());
    }
}
