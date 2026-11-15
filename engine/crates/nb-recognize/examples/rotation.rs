//! Pages imprimées tournées de 0°, 90°, 180°, 270° : redressement par classifieur PP-LCNet ou
//! par essais ; précision (CER) et coût. `cargo run --release -p nb-recognize --example rotation --features synth,onnx`
#![allow(dead_code, unused_imports, unused_variables)]

use std::time::Instant;

use nb_recognize::backends::onnx::paddle::rotate_rgb;
use nb_recognize::backends::onnx::{DirSource, PaddleOcr, PaddleOrientation, RotationMode};
use nb_recognize::lang::Language;
use nb_recognize::ocr::{plain_text, RgbImage};
use nb_recognize::synth::{print_image, SynthFont};

fn lev(a: &[char], b: &[char]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut cur = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + usize::from(a[i - 1] != b[j - 1]));
        }
        prev = cur;
    }
    prev[b.len()]
}

fn main() {
    let models = std::env::args().nth(1).unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../../models").into());
    let base = std::path::Path::new(&models).join("ppocrv5");
    let Some(font) = SynthFont::load("/System/Library/Fonts/Supplemental/Arial Unicode.ttf", 0) else { return };
    let pages: Vec<(&str, Vec<&str>)> = vec![
        ("fr", vec!["Les élèves révisent le cours de français.", "Où est passé le cahier de géométrie ?", "La réunion aura lieu jeudi à 18 h.", "Noël approche ; n'oubliez pas les crêpes."]),
        ("de", vec!["Die Schüler lernen für die Prüfung.", "Größere Änderungen müssen besprochen werden.", "Über die Brücke fährt ein Zug nach Köln.", "Wir treffen uns um drei Uhr im Büro."]),
        ("en", vec!["Meeting notes for Monday morning.", "Photosynthesis converts light into energy.", "Final exam on the twelfth of June.", "Review lecture slides and problems."]),
    ];
    let mut ocr = PaddleOcr::load(&DirSource(base.join("detection/v5-mobile")), &[("latin", &DirSource(base.join("languages/latin")))]).unwrap();
    let ori = PaddleOrientation::load(&DirSource(base.join("preprocessing/doc-orientation"))).ok();
    println!("classifieur : {}", ori.as_ref().map(|o| format!("{:.1} Mo", o.size_bytes as f64 / 1e6)).unwrap_or("absent".into()));
    let modes: Vec<(&str, RotationMode, bool)> = vec![("sans redressement", RotationMode::Off, false), ("essais", RotationMode::Trials, false), ("classifieur", RotationMode::Auto, true)];
    println!("| Mode | 0° | 90° | 180° | 270° | Bonne orientation | Temps moyen / page |");
    println!("|---|---|---|---|---|---|---|");
    for (name, mode, use_cls) in modes {
        ocr.rotation = mode;
        ocr.orientation = if use_cls { ori.as_ref().map(|_| PaddleOrientation::load(&DirSource(base.join("preprocessing/doc-orientation"))).unwrap()) } else { None };
        if use_cls && ocr.orientation.is_none() {
            continue;
        }
        let mut cer = [0f64; 4];
        let mut ok = 0;
        let mut n = 0;
        let mut ms = 0f64;
        for (tag, lines) in &pages {
            let img = print_image(&font, lines, 26.0, 900);
            let rgb = img.to_rgb();
            let src = RgbImage { width: img.width, height: img.height, data: &rgb };
            let truth: Vec<char> = lines.join(" ").chars().filter(|c| !c.is_whitespace()).collect();
            for k in 0..4u32 {
                // Page tournée de k quarts horaires ; la bonne correction est (4 − k) % 4.
                let (w, h, data) = rotate_rgb(&src, k);
                let t = Instant::now();
                let (out, applied) = ocr.read_page(&RgbImage { width: w, height: h, data: &data }, &[Language::from_tag(tag).unwrap()]).unwrap();
                ms += t.elapsed().as_secs_f64() * 1e3;
                let hyp: Vec<char> = plain_text(&out).chars().filter(|c| !c.is_whitespace()).collect();
                cer[k as usize] += lev(&truth, &hyp) as f64 / truth.len() as f64;
                ok += usize::from(applied == (4 - k) % 4);
                n += 1;
            }
        }
        let np = pages.len() as f64;
        println!("| {name} | {:.1} % | {:.1} % | {:.1} % | {:.1} % | {ok}/{n} | {:.0} ms |", 100.0 * cer[0] / np, 100.0 * cer[1] / np, 100.0 * cer[2] / np, 100.0 * cer[3] / np, ms / n as f64);
    }
}
