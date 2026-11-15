//! Mesures de qualité : taux d'erreur de mots (WER) après normalisation.

use crate::recognizer::norm_word;

/// Mots normalisés (minuscules, sans ponctuation ; nombres et apostrophes découpés).
pub fn words(text: &str) -> Vec<String> {
    text.split(|c: char| c.is_whitespace() || c == '\'' || c == '’' || c == '-')
        .map(norm_word)
        .filter(|w| !w.is_empty())
        .collect()
}

/// Taux d'erreur de mots : (substitutions + suppressions + insertions) / mots de référence.
pub fn wer(reference: &str, hypothesis: &str) -> f64 {
    let r = words(reference);
    let h = words(hypothesis);
    if r.is_empty() {
        return if h.is_empty() { 0.0 } else { 1.0 };
    }
    let mut prev: Vec<usize> = (0..=h.len()).collect();
    let mut cur = vec![0; h.len() + 1];
    for i in 1..=r.len() {
        cur[0] = i;
        for j in 1..=h.len() {
            let sub = prev[j - 1] + usize::from(r[i - 1] != h[j - 1]);
            cur[j] = sub.min(prev[j] + 1).min(cur[j - 1] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[h.len()] as f64 / r.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wer_counts_edits() {
        assert_eq!(wer("Bonjour à tous.", "bonjour a tous"), 1.0 / 3.0);
        assert_eq!(wer("l'examen aura lieu", "L'examen aura lieu."), 0.0);
        assert_eq!(wer("a b c d", "a c d e"), 0.5);
    }
}
