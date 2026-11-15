//! OCR des PDF importés et des images, pour la recherche.
//!
//! * Les pages PDF qui ont **déjà une couche texte** sont sautées ([`needs_ocr`]) : leur texte
//!   vient de `nb-pdf`.
//! * Le résultat est rendu sous la forme de `nb_search::PdfPageText` (un caractère, une
//!   boîte) : la recherche surligne les mots trouvés sur la page. Pour une image, `page = 0`
//!   et `asset` = condensat de l'image.
//! * Moteurs : `ocrs` (Rust pur, wasm, fonction `ocrs`) et Apple Vision (fonction `vision`).

use crate::ink::BBox;
use crate::lang::Language;
use crate::raster::GrayImage;
use crate::recognizer::{BackendInfo, RecognizeError};
use serde::{Deserialize, Serialize};

/// Mot lu (boîte en px de l'image).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrWord {
    pub text: String,
    pub bbox: BBox,
    pub confidence: Option<f32>,
}

/// Ligne lue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OcrLine {
    pub text: String,
    pub words: Vec<OcrWord>,
    pub bbox: BBox,
}

/// Image d'entrée (RVB 8 bits, par lignes).
pub struct RgbImage<'a> {
    pub width: u32,
    pub height: u32,
    pub data: &'a [u8],
}

/// Moteur d'OCR.
pub trait OcrEngine {
    fn info(&self) -> BackendInfo;
    /// Langues lisibles parmi les 23.
    fn languages(&self) -> Vec<Language>;
    /// Lit une image ; `langs` : langues à privilégier (vide = automatique).
    fn recognize(&mut self, image: &RgbImage<'_>, langs: &[Language]) -> Result<Vec<OcrLine>, RecognizeError>;
}

/// Décision de passer une page à l'OCR : seulement si elle n'a pas (ou presque pas) de texte
/// extractible. `text_chars` : caractères non blancs extraits par `nb-pdf`.
pub fn needs_ocr(text_chars: usize) -> bool {
    text_chars < 16
}

/// Lignes lues → texte de page pour `nb-search`. `to_page` convertit les px de l'image en
/// coordonnées de la page (pt) ; les boîtes des caractères sont réparties dans celle du mot,
/// un espace entre les mots et un saut de ligne entre les lignes.
pub fn to_page_text(lines: &[OcrLine], asset: nb_model::ids::AssetHash, page: u32, to_page: impl Fn(f32, f32) -> (f32, f32)) -> nb_search::PdfPageText {
    let mut chars = Vec::new();
    let rect = |b: &BBox| {
        let (x0, y0) = to_page(b.x0, b.y0);
        let (x1, y1) = to_page(b.x1, b.y1);
        BBox::new(x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1))
    };
    for (li, l) in lines.iter().enumerate() {
        if li > 0 {
            let r = rect(&l.bbox);
            chars.push(('\n', BBox::new(r.x0, r.y0, r.x0, r.y1).to_rect()));
        }
        for (wi, w) in l.words.iter().enumerate() {
            let r = rect(&w.bbox);
            if wi > 0 {
                chars.push((' ', BBox::new(r.x0, r.y0, r.x0, r.y1).to_rect()));
            }
            let n = w.text.chars().count().max(1) as f32;
            for (k, c) in w.text.chars().enumerate() {
                let x0 = r.x0 + r.width() * k as f32 / n;
                let x1 = r.x0 + r.width() * (k + 1) as f32 / n;
                chars.push((c, BBox::new(x0, r.y0, x1, r.y1).to_rect()));
            }
        }
    }
    nb_search::PdfPageText { asset, page, chars }
}

/// Texte brut des lignes.
pub fn plain_text(lines: &[OcrLine]) -> String {
    lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join("\n")
}

/// Image en niveaux de gris → RVB (pour les moteurs d'OCR).
pub fn gray_to_rgb(img: &GrayImage) -> Vec<u8> {
    img.to_rgb()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_text_boxes() {
        let w = |t: &str, x0: f32| OcrWord { text: t.into(), bbox: BBox::new(x0, 0.0, x0 + 40.0, 10.0), confidence: None };
        let lines = vec![OcrLine { text: "ab cd".into(), words: vec![w("ab", 0.0), w("cd", 50.0)], bbox: BBox::new(0.0, 0.0, 90.0, 10.0) }];
        let t = to_page_text(&lines, nb_model::ids::AssetHash([0; 8]), 0, |x, y| (x * 0.5, y * 0.5));
        let s: String = t.chars.iter().map(|c| c.0).collect();
        assert_eq!(s, "ab cd");
        assert!((t.chars[1].1.origin.x - 10.0).abs() < 1e-4);
        assert!(needs_ocr(0) && !needs_ocr(500));
    }
}
