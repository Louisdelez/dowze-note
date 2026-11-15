//! Écrit quelques lignes d'encre synthétique en PNG (inspection visuelle du générateur).
//! `cargo run -p nb-recognize --example dump --features synth -- <dossier>`
use nb_recognize::raster::{render, RasterOptions};
use nb_recognize::synth::{system_fonts, SynthFont, Writer};

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    for (i, (path, idx)) in system_fonts().into_iter().enumerate() {
        let Some(f) = SynthFont::load(path, idx) else { continue };
        let name = f.name.clone();
        let mut w = Writer::new(f, 3 + i as u32);
        let (strokes, truth) = w.write_line("the quick brown fox jumps", (20.0, 40.0), 22.0);
        let seg = nb_recognize::segment::segment(&strokes, &Default::default());
        let (img, _) = render(&strokes, &[], seg.height, &RasterOptions::default());
        let p = format!("{out}/synth-{i}.png");
        std::fs::write(&p, img.to_png()).unwrap();
        println!("{p} {name} : {} traits, {} mots écrits, {} lignes / {} mots segmentés", strokes.len(), truth.len(), seg.lines.len(), seg.lines.iter().map(|l| l.words.len()).sum::<usize>());
    }
    // Pages imprimées (sondes OCR).
    if let Some(f) = SynthFont::load("/System/Library/Fonts/Supplemental/Arial Unicode.ttf", 0) {
        for (tag, lines) in [
            ("fr", &["Les élèves révisent le cours de français à la bibliothèque.", "Où est passé le cahier de géométrie ? Il était là hier.", "Ça m'a coûté très cher : 42,50 € pour deux billets."][..]),
            ("pl", &["Spotkanie zaczyna się o dziewiątej w środę.", "Zażółć gęślą jaźń to znane polskie zdanie.", "Łódź leży w centralnej części kraju."][..]),
        ] {
            let img = nb_recognize::synth::print_image(&f, lines, 28.0, 1100);
            let p = format!("{out}/print-{tag}.png");
            std::fs::write(&p, img.to_png()).unwrap();
            println!("{p}");
        }
    }
}
