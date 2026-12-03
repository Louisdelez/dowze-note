//! Moteurs réels sur de l'encre synthétique. Sautés (avec un message) si les modèles ou les
//! polices manquent : `sh crates/nb-recognize/fetch-models.sh all`.
#![cfg(feature = "synth")]
#![allow(unused_imports, dead_code)]

use nb_recognize::engine::Recognizer;
use nb_recognize::lang::Language;
use nb_recognize::synth::{system_fonts, SynthFont, Writer};

fn models() -> std::path::PathBuf {
    std::env::var("DOWZE_NOTE_MODELS_DIR").map(Into::into).unwrap_or_else(|_| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../models"))
}

fn writer() -> Option<Writer> {
    let (p, i) = *system_fonts().first()?;
    Some(Writer::new(SynthFont::load(p, i)?, 7))
}

#[cfg(feature = "trocr-research")]
#[test]
fn trocr_reads_synthetic_line_and_maps_strokes() {
    use nb_recognize::backends::onnx::{DirSource, TrocrRecognizer};
    let (Some(mut w), Ok(m)) = (writer(), TrocrRecognizer::load(&DirSource(models().join("trocr-small-handwritten")), "small")) else {
        eprintln!("TrOCR ou police absents : test sauté");
        return;
    };
    let (strokes, truth) = w.write_line("remember to buy fresh bread", (30.0, 50.0), 22.0);
    let mut r = Recognizer::new(Box::new(m));
    let res = r.recognize(&strokes, &Language::english()).unwrap();
    assert_eq!(res.text().to_lowercase(), "remember to buy fresh bread");
    // Le mot « bread » porte exactement ses traits.
    let word = res.lines[0].words.iter().find(|w| w.text.eq_ignore_ascii_case("bread")).unwrap();
    let mut want = truth.iter().find(|t| t.0 == "bread").unwrap().1.clone();
    want.sort();
    assert_eq!(word.strokes, want);
    let h = res.to_search(nb_model::ids::PageId::default());
    assert_eq!(h.words.len(), 5);
}

#[cfg(feature = "onnx")]
#[test]
fn mfr_reads_handwritten_formula() {
    use nb_recognize::backends::onnx::{DirSource, MfrRecognizer};
    use nb_recognize::math::{render_formula, MathRecognizer};
    let (Some(mut w), Ok(mut m)) = (writer(), MfrRecognizer::load(&DirSource(models().join("pix2text-mfr-1.5")))) else {
        eprintln!("Pix2Text MFR ou police absents : test sauté");
        return;
    };
    let (strokes, _) = w.write_line("y=3x-5", (0.0, 60.0), 30.0);
    let r = m.recognize(&render_formula(&strokes)).unwrap();
    assert_eq!(r.latex.replace(' ', ""), "y=3x-5");
}

#[cfg(all(feature = "vision", target_os = "macos"))]
#[test]
fn vision_reads_french_page_with_word_boxes() {
    use nb_recognize::backends::vision::{VisionMode, VisionRecognizer};
    let Some(mut w) = writer() else { return };
    let (strokes, truth) = w.write_page(&["la cellule végétale", "possède une paroi"], (30.0, 50.0), 22.0, 2.2);
    let fr = Language::from_tag("fr").unwrap();
    for mode in [VisionMode::Page, VisionMode::Line] {
        let mut r = Recognizer::new(Box::new(VisionRecognizer::new(mode)));
        let res = r.recognize(&strokes, &fr).unwrap();
        assert_eq!(res.lines.len(), 2, "{mode:?} {res:?}");
        let text = res.text().to_lowercase();
        assert!(text.contains("cellule") && text.contains("possède"), "{mode:?} : {text}");
        let w2 = res.lines[1].words.iter().find(|w| w.text.to_lowercase() == "possède").unwrap();
        let mut want = truth[1].iter().find(|t| t.0 == "possède").unwrap().1.clone();
        want.sort();
        assert_eq!(w2.strokes, want, "{mode:?}");
    }
}

#[cfg(all(feature = "vision", target_os = "macos"))]
#[test]
fn vision_ocr_printed_page() {
    use nb_recognize::backends::vision::VisionOcr;
    use nb_recognize::ocr::{to_page_text, OcrEngine, RgbImage};
    let Some(font) = SynthFont::load("/System/Library/Fonts/Supplemental/Arial Unicode.ttf", 0) else { return };
    let img = nb_recognize::synth::print_image(&font, &["Rendez-vous à la bibliothèque", "Prüfung am Freitag"], 28.0, 900);
    let rgb = img.to_rgb();
    let lines = VisionOcr.recognize(&RgbImage { width: img.width, height: img.height, data: &rgb }, &[Language::from_tag("fr").unwrap(), Language::from_tag("de").unwrap()]).unwrap();
    let t = to_page_text(&lines, nb_model::ids::AssetHash([0; 8]), 0, |x, y| (x * 0.5, y * 0.5));
    let s: String = t.chars.iter().map(|c| c.0).collect();
    assert!(s.contains("bibliothèque") && s.contains("Prüfung"), "{s}");
}

#[cfg(feature = "ocrs")]
#[test]
fn ocrs_reads_printed_english() {
    use nb_recognize::backends::onnx::{DirSource, OcrsEngine};
    use nb_recognize::ocr::{plain_text, OcrEngine, RgbImage};
    let (Some(font), Ok(mut e)) = (SynthFont::load("/System/Library/Fonts/Supplemental/Arial Unicode.ttf", 0), OcrsEngine::load(&DirSource(models().join("ocrs")))) else {
        eprintln!("ocrs ou police absents : test sauté");
        return;
    };
    let img = nb_recognize::synth::print_image(&font, &["final exam on the twelfth of june"], 28.0, 900);
    let rgb = img.to_rgb();
    let lines = e.recognize(&RgbImage { width: img.width, height: img.height, data: &rgb }, &[]).unwrap();
    assert_eq!(plain_text(&lines), "final exam on the twelfth of june");
}

#[cfg(feature = "onnx")]
fn paddle() -> Option<nb_recognize::backends::onnx::PaddleOcr> {
    use nb_recognize::backends::onnx::{DirSource, PaddleOcr};
    let base = models().join("ppocrv5");
    PaddleOcr::load(&DirSource(base.join("detection/v5")), &[("latin", &DirSource(base.join("languages/latin")))]).ok()
}

#[cfg(feature = "onnx")]
#[test]
fn ppocr_reads_accented_french_and_polish() {
    use nb_recognize::ocr::{plain_text, OcrEngine, RgbImage};
    let (Some(font), Some(mut e)) = (SynthFont::load("/System/Library/Fonts/Supplemental/Arial Unicode.ttf", 0), paddle()) else {
        eprintln!("PP-OCRv5 ou police absents : test sauté");
        return;
    };
    let img = nb_recognize::synth::print_image(&font, &["Les élèves révisent à la bibliothèque", "Zażółć gęślą jaźń"], 28.0, 900);
    let rgb = img.to_rgb();
    let lines = e.recognize(&RgbImage { width: img.width, height: img.height, data: &rgb }, &[Language::from_tag("fr").unwrap()]).unwrap();
    let t = plain_text(&lines);
    assert!(t.contains("élèves") && t.contains("bibliothèque"), "{t}");
    assert!(t.contains("gęśl"), "{t:?}");
    // Boîtes des mots : dans l'image, de gauche à droite.
    let w = &lines[0].words;
    assert!(w.len() >= 4 && w.windows(2).all(|p| p[0].bbox.x0 < p[1].bbox.x0), "{w:?}");
}

#[cfg(all(feature = "onnx", not(feature = "vision")))]
#[test]
fn default_ocr_prefers_ppocr() {
    use nb_recognize::backends::{default_ocr, DynSource};
    use nb_recognize::backends::onnx::DirSource;
    let base = models();
    if !base.join(nb_recognize::backends::PPOCR_DET).exists() {
        return;
    }
    let open = |p: &str| -> Box<dyn DynSource> { Box::new(DirSource(base.join(p))) };
    let e = default_ocr(Some(&open)).unwrap();
    assert!(e.info().id.starts_with("pp-ocrv5"), "{}", e.info().id);
}
