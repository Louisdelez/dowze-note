//! Maths manuscrites → LaTeX modifiable (« Convertir → Maths »), rendu ensuite par le moteur de
//! formules de `nb-text` (Typst ; `nb_text::math::latex_to_typst` fait déjà la conversion
//! LaTeX → Typst, elle n'est pas dupliquée ici).
//!
//! La formule est rendue en image (mise en page 2D conservée : fractions, exposants, racines)
//! puis lue par un modèle image → LaTeX ([`MathRecognizer`]). Modèle retenu : **Pix2Text MFR
//! 1.5** (MIT, TrOCR adapté aux formules imprimées et manuscrites, 120 Mo en f32), exécuté par
//! rten (fonction `onnx`). Voir le README pour la comparaison avec TexTeller et UniMERNet.

use crate::ink::InkStroke;
use crate::raster::{render, GrayImage, RasterOptions};
use crate::recognizer::{BackendInfo, RecognizeError};
use serde::{Deserialize, Serialize};

/// Formule reconnue.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MathResult {
    pub latex: String,
    /// Probabilité moyenne des jetons (0..1), si le moteur la donne.
    pub confidence: Option<f32>,
}

/// Moteur image → LaTeX.
pub trait MathRecognizer {
    fn info(&self) -> BackendInfo;
    fn recognize(&mut self, image: &GrayImage) -> Result<MathResult, RecognizeError>;
}

/// Rend une formule manuscrite en image : hauteur des symboles ≈ 40 px (proche des données
/// d'entraînement des modèles de formules), trait de 3 px, marge.
pub fn render_formula(strokes: &[InkStroke]) -> GrayImage {
    // Hauteur de référence : médiane des hauteurs de traits (un symbole).
    let mut hs: Vec<f32> = strokes.iter().map(|s| s.bbox().height().max(s.bbox().width() * 0.5)).filter(|h| *h > 0.0).collect();
    hs.sort_by(|a, b| a.total_cmp(b));
    let h = hs.get(hs.len() / 2).copied().unwrap_or(10.0).max(1.0);
    let opt = RasterOptions { line_px: 40.0, stroke: 0.075, margin: 0.4, max_width: 1600 };
    render(strokes, &[], h, &opt).0
}

/// Nettoie le LaTeX produit par un modèle : espaces entre jetons (`x ^ { 2 }` → `x^{2}`),
/// accolades vides, `\displaystyle` en tête ; garde une forme lisible et modifiable.
pub fn tidy_latex(src: &str) -> String {
    let toks: Vec<&str> = src.split_whitespace().collect();
    let mut out = String::new();
    for (i, t) in toks.iter().enumerate() {
        if i > 0 {
            let prev = toks[i - 1];
            // Espace nécessaire seulement entre une commande et une lettre (`\alpha x`).
            let prev_cmd = prev.starts_with('\\') && prev.chars().skip(1).all(|c| c.is_alphabetic()) && prev.len() > 1;
            let starts_alpha = t.chars().next().is_some_and(|c| c.is_alphabetic());
            if prev_cmd && starts_alpha {
                out.push(' ');
            }
        }
        out.push_str(t);
    }
    let mut s = out.replace("{}", "");
    for p in ["\\displaystyle", "\\textstyle"] {
        if let Some(r) = s.strip_prefix(p) {
            s = r.trim_start().to_owned();
        }
    }
    s.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidy() {
        assert_eq!(tidy_latex("x ^ { 2 } + 2 x + 1"), "x^{2}+2x+1");
        assert_eq!(tidy_latex("\\frac { 1 } { 2 } \\alpha x"), "\\frac{1}{2}\\alpha x");
        assert_eq!(tidy_latex("\\displaystyle \\sqrt { x }"), "\\sqrt{x}");
        assert_eq!(tidy_latex("\\sin x"), "\\sin x");
    }
}
