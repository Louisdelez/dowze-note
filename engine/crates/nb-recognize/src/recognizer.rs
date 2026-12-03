//! Interface commune des moteurs de reconnaissance d'écriture.
//!
//! Deux façons de reconnaître, selon ce que le moteur sait faire :
//!
//! * **par ligne** ([`HandwritingRecognizer::recognize_line`], obligatoire) : la segmentation
//!   de Dowze Note ([`crate::segment`]) fournit des lignes ; le moteur rend le texte (et, s'il le sait,
//!   la boîte de chaque mot). Vision, TrOCR.
//! * **par page** ([`HandwritingRecognizer::recognize_page`], facultatif) : le moteur segmente
//!   lui-même et rend les mots avec leurs traits. Windows Ink, MyScript iink.
//!
//! Dans les deux cas, [`crate::engine::Recognizer`] rend des mots **rattachés aux identifiants
//! de traits**, pour surligner l'encre trouvée par la recherche.

use crate::ink::{BBox, InkStroke, StrokeId};
use crate::lang::Language;
use crate::segment::WordGroup;
use serde::{Deserialize, Serialize};

/// Famille du moteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackendKind {
    /// API du système (Vision, Windows Ink).
    Native,
    /// Modèle ouvert exécuté par Dowze Note (rten).
    OpenModel,
    /// Moteur commercial sous licence (MyScript iink) — emplacement seulement.
    Commercial,
}

/// Description d'un moteur (réglages, diagnostics, rapport).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackendInfo {
    pub id: String,
    pub name: String,
    pub kind: BackendKind,
    /// Lit les trajectoires (reconnaissance « en ligne ») plutôt qu'une image.
    pub online: bool,
    /// Licence du moteur et des modèles.
    pub licence: String,
    /// Utilisable dans le navigateur (wasm).
    pub wasm: bool,
}

/// Erreur de reconnaissance.
#[derive(Clone, Debug, PartialEq)]
pub enum RecognizeError {
    /// Moteur absent sur cette plateforme ou non configuré (modèle, licence).
    Unavailable(String),
    /// Langue non prise en charge par ce moteur.
    UnsupportedLanguage(String),
    /// Échec du moteur.
    Engine(String),
}

impl std::fmt::Display for RecognizeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RecognizeError::Unavailable(s) => write!(f, "moteur indisponible : {s}"),
            RecognizeError::UnsupportedLanguage(s) => write!(f, "langue non prise en charge : {s}"),
            RecognizeError::Engine(s) => write!(f, "échec de la reconnaissance : {s}"),
        }
    }
}

impl std::error::Error for RecognizeError {}

/// Ligne à reconnaître.
pub struct LineInput<'a> {
    /// Tous les traits de la page (ou de la sélection).
    pub strokes: &'a [InkStroke],
    /// Rangs des traits de la ligne (gauche → droite).
    pub line: &'a [usize],
    /// Mots segmentés par Dowze Note (le moteur peut les ignorer).
    pub words: &'a [WordGroup],
    /// Hauteur de référence (pt).
    pub height: f32,
    pub bbox: BBox,
}

/// Hypothèse pour un mot.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WordHyp {
    pub text: String,
    /// Autres lectures, par confiance décroissante.
    pub alternatives: Vec<String>,
    /// 0..1 (`None` si le moteur ne la donne pas).
    pub confidence: Option<f32>,
    /// Boîte du mot dans la page, si le moteur la donne (Vision).
    pub bbox: Option<BBox>,
    /// Traits du mot, si le moteur les donne (reconnaissance par page).
    pub strokes: Vec<StrokeId>,
}

/// Hypothèse pour une ligne.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LineHyp {
    pub text: String,
    pub words: Vec<WordHyp>,
    pub confidence: Option<f32>,
}

impl LineHyp {
    /// Ligne découpée en mots aux espaces (moteurs qui ne rendent que du texte).
    pub fn from_text(text: &str, confidence: Option<f32>) -> LineHyp {
        let words = text
            .split_whitespace()
            .map(|w| WordHyp { text: w.to_owned(), alternatives: Vec::new(), confidence, bbox: None, strokes: Vec::new() })
            .collect();
        LineHyp { text: text.split_whitespace().collect::<Vec<_>>().join(" "), words, confidence }
    }
}

/// Moteur de reconnaissance d'écriture.
pub trait HandwritingRecognizer {
    /// Description.
    fn info(&self) -> BackendInfo;

    /// Langues prises en charge parmi les 23 (peut dépendre de l'OS, des packs installés,
    /// des modèles présents).
    fn languages(&self) -> Vec<Language>;

    /// Reconnaît une ligne.
    fn recognize_line(&mut self, line: &LineInput<'_>, lang: &Language) -> Result<LineHyp, RecognizeError>;

    /// Reconnaît une page entière en segmentant soi-même (mots avec traits). `None` : le
    /// moteur ne sait pas faire, la segmentation de Dowze Note est utilisée.
    fn recognize_page(&mut self, _strokes: &[InkStroke], _lang: &Language) -> Option<Result<Vec<LineHyp>, RecognizeError>> {
        None
    }

    /// Vrai si `lang` est prise en charge.
    fn supports(&self, lang: &Language) -> bool {
        self.languages().iter().any(|l| l.tag == lang.tag)
    }
}

/// Moteur de remplacement qui ne reconnaît rien (plateforme sans moteur, mode sécurisé).
#[derive(Clone, Copy, Debug, Default)]
pub struct NullRecognizer;

impl HandwritingRecognizer for NullRecognizer {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: "none".into(), name: "Aucun".into(), kind: BackendKind::Native, online: false, licence: "—".into(), wasm: true }
    }
    fn languages(&self) -> Vec<Language> {
        Vec::new()
    }
    fn recognize_line(&mut self, _line: &LineInput<'_>, _lang: &Language) -> Result<LineHyp, RecognizeError> {
        Err(RecognizeError::Unavailable("aucun moteur".into()))
    }
}
