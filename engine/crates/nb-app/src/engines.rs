//! Moteurs branchés par des traits étroits : texte (`nb-text`) et PDF (`nb-pdf`) sont en cours
//! d'écriture par d'autres équipes ; `nb-app` n'en dépend pas directement. Des implémentations
//! simples permettent aux coquilles de fonctionner dès maintenant.

/// Ligne mise en page.
#[derive(Clone, Debug, PartialEq)]
pub struct TextLine {
    pub text: String,
    pub width: f32,
}

/// Mise en page d'un bloc de texte.
#[derive(Clone, Debug, PartialEq)]
pub struct TextLayout {
    pub lines: Vec<TextLine>,
    pub height: f32,
}

/// Mise en page du texte (remplacée par `nb-text`).
pub trait TextEngine {
    fn layout(&self, text: &str, width: f32, font_size: f32) -> TextLayout;
}

/// Approximation à chasse moyenne (0,55 em), coupure aux espaces.
#[derive(Clone, Copy, Debug, Default)]
pub struct SimpleTextEngine;

impl TextEngine for SimpleTextEngine {
    fn layout(&self, text: &str, width: f32, font_size: f32) -> TextLayout {
        let adv = font_size * 0.55;
        let per_line = ((width / adv).floor() as usize).max(1);
        let mut lines = Vec::new();
        for para in text.split('\n') {
            let mut cur = String::new();
            for word in para.split(' ') {
                let candidate = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
                if candidate.chars().count() > per_line && !cur.is_empty() {
                    lines.push(std::mem::take(&mut cur));
                    cur = word.to_string();
                } else {
                    cur = candidate;
                }
            }
            lines.push(cur);
        }
        let lines: Vec<TextLine> = lines.into_iter().map(|t| TextLine { width: t.chars().count() as f32 * adv, text: t }).collect();
        TextLayout { height: lines.len() as f32 * font_size * 1.3, lines }
    }
}

/// Page PDF rendue (RGBA 8 bits).
#[derive(Clone, Debug, PartialEq)]
pub struct PdfPageImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Rendu et import PDF (remplacé par `nb-pdf`).
pub trait PdfEngine {
    /// Nombre de pages et tailles (pt) d'un document.
    fn open(&self, bytes: &[u8]) -> Result<Vec<(f32, f32)>, String>;
    fn render_page(&self, bytes: &[u8], index: usize, scale: f32) -> Result<PdfPageImage, String>;
}

/// Pas de moteur PDF : l'import refuse proprement.
#[derive(Clone, Copy, Debug, Default)]
pub struct NoPdfEngine;

impl PdfEngine for NoPdfEngine {
    fn open(&self, _bytes: &[u8]) -> Result<Vec<(f32, f32)>, String> {
        Err(crate::i18n::t("import-pdf-pending"))
    }
    fn render_page(&self, _bytes: &[u8], _index: usize, _scale: f32) -> Result<PdfPageImage, String> {
        Err(crate::i18n::t("import-pdf-pending"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simple_layout_wraps() {
        let l = SimpleTextEngine.layout("un deux trois quatre cinq", 40.0, 10.0);
        assert!(l.lines.len() > 1);
        assert!(l.height > 10.0);
        assert!(NoPdfEngine.open(b"%PDF").is_err());
    }
}
