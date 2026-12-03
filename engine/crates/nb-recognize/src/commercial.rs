//! **Emplacement** pour un moteur commercial (MyScript iink SDK, cité par le plan §3.6).
//!
//! Interface seulement : aucune intégration, aucun binaire, aucune clé. La décision de licence
//! revient au propriétaire (README, « Recommandation »). Si elle est prise, l'intégration
//! consiste à implémenter [`CommercialInkEngine`] par FFI vers le SDK (bibliothèques natives
//! iOS, Android, Windows, macOS ; iink n'a pas de cible Linux de bureau publique ni wasm —
//! le Web passerait par le service cloud de MyScript ou par le serveur de Dowze Note) et à
//! l'envelopper dans [`CommercialRecognizer`], qui est déjà un [`HandwritingRecognizer`]
//! **par page** : le moteur segmente lui-même et rend les traits de chaque mot.
//!
//! Le certificat de licence (`MyCertificate`) doit être fourni à l'exécution par la coquille
//! (fichier ou trousseau), jamais écrit dans le code ni dans le dépôt.

use crate::ink::{InkStroke, StrokeId};
use crate::lang::{Language, LANGUAGES};
use crate::recognizer::{BackendInfo, BackendKind, HandwritingRecognizer, LineHyp, LineInput, RecognizeError, WordHyp};

/// Mot rendu par le moteur (équivalent d'un mot JIIX : libellé, candidats, traits).
#[derive(Clone, Debug, PartialEq)]
pub struct EngineWord {
    pub label: String,
    pub candidates: Vec<String>,
    pub strokes: Vec<StrokeId>,
}

/// Ligne rendue par le moteur.
#[derive(Clone, Debug, PartialEq)]
pub struct EngineLine {
    pub words: Vec<EngineWord>,
}

/// Ce qu'un moteur commercial doit fournir (calqué sur les capacités d'iink : texte par page
/// avec rattachement aux traits, maths → LaTeX).
pub trait CommercialInkEngine {
    /// Nom et version du SDK.
    fn name(&self) -> String;
    /// Configuré (certificat chargé, ressources de langue présentes) ?
    fn is_configured(&self) -> bool;
    /// Langues dont les ressources sont installées (étiquettes BCP 47).
    fn installed_languages(&self) -> Vec<String>;
    /// Reconnaissance de texte d'un ensemble de traits (page ou sélection).
    fn recognize_text(&mut self, strokes: &[InkStroke], lang: &str) -> Result<Vec<EngineLine>, String>;
    /// Reconnaissance de formule → LaTeX.
    fn recognize_math(&mut self, strokes: &[InkStroke]) -> Result<String, String>;
}

/// Adaptateur : un moteur commercial vu comme un [`HandwritingRecognizer`] par page.
pub struct CommercialRecognizer<E: CommercialInkEngine> {
    pub engine: E,
}

impl<E: CommercialInkEngine> HandwritingRecognizer for CommercialRecognizer<E> {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: "commercial".into(), name: self.engine.name(), kind: BackendKind::Commercial, online: true, licence: "commerciale (à négocier)".into(), wasm: false }
    }

    fn languages(&self) -> Vec<Language> {
        let installed = self.engine.installed_languages();
        LANGUAGES.iter().copied().filter(|l| installed.iter().any(|t| Language::from_tag(t).is_some_and(|x| x.tag == l.tag))).collect()
    }

    fn recognize_line(&mut self, line: &LineInput<'_>, lang: &Language) -> Result<LineHyp, RecognizeError> {
        let strokes: Vec<InkStroke> = line.line.iter().map(|&i| line.strokes[i].clone()).collect();
        let lines = self.recognize_page(&strokes, lang).unwrap_or_else(|| Err(RecognizeError::Unavailable("moteur commercial".into())))?;
        let words: Vec<WordHyp> = lines.into_iter().flat_map(|l| l.words).collect();
        let text = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
        Ok(LineHyp { text, words, confidence: None })
    }

    fn recognize_page(&mut self, strokes: &[InkStroke], lang: &Language) -> Option<Result<Vec<LineHyp>, RecognizeError>> {
        if !self.engine.is_configured() {
            return Some(Err(RecognizeError::Unavailable("moteur commercial non configuré (licence)".into())));
        }
        Some(self.engine.recognize_text(strokes, lang.tag).map_err(RecognizeError::Engine).map(|lines| {
            lines
                .into_iter()
                .map(|l| {
                    let words: Vec<WordHyp> = l
                        .words
                        .into_iter()
                        .map(|w| WordHyp { text: w.label, alternatives: w.candidates, confidence: None, bbox: None, strokes: w.strokes })
                        .collect();
                    let text = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
                    LineHyp { text, words, confidence: None }
                })
                .collect()
        }))
    }
}

/// Emplacement vide : toujours « non configuré ». Sert de type par défaut tant que le
/// propriétaire n'a pas tranché.
#[derive(Clone, Copy, Debug, Default)]
pub struct MyScriptSlot;

impl CommercialInkEngine for MyScriptSlot {
    fn name(&self) -> String {
        "MyScript iink (non intégré)".into()
    }
    fn is_configured(&self) -> bool {
        false
    }
    fn installed_languages(&self) -> Vec<String> {
        Vec::new()
    }
    fn recognize_text(&mut self, _strokes: &[InkStroke], _lang: &str) -> Result<Vec<EngineLine>, String> {
        Err("non intégré : décision de licence en attente".into())
    }
    fn recognize_math(&mut self, _strokes: &[InkStroke]) -> Result<String, String> {
        Err("non intégré : décision de licence en attente".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::Recognizer;
    use crate::test_util::sid;

    /// Faux moteur « par page » : vérifie que le rattachement des traits passe tel quel.
    struct Fake;
    impl CommercialInkEngine for Fake {
        fn name(&self) -> String {
            "fake".into()
        }
        fn is_configured(&self) -> bool {
            true
        }
        fn installed_languages(&self) -> Vec<String> {
            vec!["fr_FR".into()]
        }
        fn recognize_text(&mut self, strokes: &[InkStroke], _lang: &str) -> Result<Vec<EngineLine>, String> {
            Ok(vec![EngineLine { words: strokes.iter().map(|s| EngineWord { label: format!("w{}", s.id.counter), candidates: vec![], strokes: vec![s.id] }).collect() }])
        }
        fn recognize_math(&mut self, _strokes: &[InkStroke]) -> Result<String, String> {
            Ok("x".into())
        }
    }

    #[test]
    fn slot_and_adapter() {
        let mut r = Recognizer::new(Box::new(CommercialRecognizer { engine: MyScriptSlot }));
        let s = vec![InkStroke::from_xy(sid(1), &[(0.0, 0.0), (5.0, 10.0)])];
        let fr = Language::from_tag("fr").unwrap();
        assert!(r.recognize(&s, &fr).is_err());
        let mut r = Recognizer::new(Box::new(CommercialRecognizer { engine: Fake }));
        let s = vec![InkStroke::from_xy(sid(1), &[(0.0, 0.0), (5.0, 10.0)]), InkStroke::from_xy(sid(2), &[(20.0, 0.0), (25.0, 10.0)])];
        let p = r.recognize(&s, &fr).unwrap();
        assert_eq!(p.text(), "w1 w2");
        assert_eq!(p.lines[0].words[1].strokes, vec![sid(2)]);
    }
}
