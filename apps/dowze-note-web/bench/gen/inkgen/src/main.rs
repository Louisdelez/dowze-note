//! `inkgen "<ligne 1>" "<ligne 2>" …` → JSON `[[[x, y], …], …]` (traits, pt, origine 0,0).
//! `inkgen --print sortie.png "<ligne>" …` → page imprimée (sonde d'OCR).
use nb_recognize::synth::{print_image, system_fonts, SynthFont, Writer};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--print") {
        let out = args.remove(1);
        args.remove(0);
        let f = SynthFont::load("/System/Library/Fonts/Supplemental/Arial Unicode.ttf", 0).expect("police");
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        std::fs::write(&out, print_image(&f, &refs, 30.0, 1000).to_png()).unwrap();
        return;
    }
    let (path, idx) = system_fonts().into_iter().next().expect("aucune police manuscrite sur ce poste");
    let font = SynthFont::load(path, idx).expect("police illisible");
    let mut w = Writer::new(font, 7);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let (strokes, _) = w.write_page(&refs, (0.0, 30.0), 26.0, 44.0);
    let v: Vec<Vec<[f32; 2]>> = strokes.iter().map(|s| s.points.iter().map(|p| [p.x, p.y]).collect()).collect();
    println!("{}", serde_json::to_string(&v).unwrap());
}
