//! **Windows Ink** : reconnaissance **en ligne** (trajectoires) par les moteurs d'écriture
//! installés avec les packs de langue de Windows 10/11.
//!
//! * [`WindowsInkMode::Analyzer`] : `Windows.UI.Input.Inking.Analysis.InkAnalyzer` — le système
//!   segmente (lignes, mots, dessins) et reconnaît avec le moteur de la langue d'entrée de
//!   l'utilisateur ; chaque mot donne ses identifiants de traits (`GetStrokeIds`).
//! * [`WindowsInkMode::Recognizer`] : `InkRecognizerContainer` — moteur **choisi par langue**
//!   (nom du moteur installé), résultats par mot avec candidats et traits.
//!
//! Les deux sont des moteurs « par page » ([`HandwritingRecognizer::recognize_page`]).
//! Compilé et vérifié (`cargo check --target x86_64-pc-windows-msvc`) mais **non exécuté** :
//! pas de machine Windows dans ce banc.

use std::collections::HashMap;

use windows::core::Interface;
use windows_numerics::Matrix3x2;
use windows::Foundation::Point;
use windows::UI::Input::Inking::Analysis::{InkAnalysisInkWord, InkAnalysisLine, InkAnalysisNodeKind, InkAnalyzer};
use windows::UI::Input::Inking::{InkPoint, InkRecognitionTarget, InkRecognizerContainer, InkStroke as WinStroke, InkStrokeBuilder, InkStrokeContainer};
use windows_collections::IIterable;

use crate::ink::{InkStroke, StrokeId};
use crate::lang::{Language, LANGUAGES};
use crate::recognizer::{BackendInfo, BackendKind, HandwritingRecognizer, LineHyp, LineInput, RecognizeError, WordHyp};

fn werr(e: windows::core::Error) -> RecognizeError {
    RecognizeError::Engine(format!("Windows Ink : {e}"))
}

/// Mode d'appel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowsInkMode {
    Analyzer,
    Recognizer,
}

/// Mots-clés des noms de moteurs installés (« Microsoft English (US) Handwriting Recognizer »,
/// « Reconnaissance d'écriture manuscrite Microsoft - Français »…).
fn name_keys(lang: &Language) -> &'static [&'static str] {
    match lang.tag {
        "en" => &["English", "Anglais"],
        "fr" => &["Fran", "French"],
        "de" => &["Deutsch", "German"],
        "es" => &["Espa", "Spanish"],
        "it" => &["Italiano", "Italian"],
        "pt" => &["Portugu"],
        "nl" => &["Nederlands", "Dutch"],
        "da" => &["Dansk", "Danish"],
        "sv" => &["Svenska", "Swedish"],
        "nb" => &["Norsk", "Norwegian"],
        "pl" => &["Polski", "Polish"],
        "ru" => &["Русск", "Russian"],
        "uk" => &["Україн", "Ukrainian"],
        "tr" => &["Türk", "Turkish"],
        "ja" => &["日本語", "Japanese"],
        "ko" => &["한국어", "Korean"],
        "zh-Hans" => &["简体", "Simplified"],
        "zh-Hant" => &["繁體", "Traditional"],
        "th" => &["ไทย", "Thai"],
        "vi" => &["Tiếng Việt", "Vietnamese"],
        "id" => &["Indonesia"],
        "ms" => &["Melayu", "Malay"],
        "fil" => &["Filipino"],
        _ => &[],
    }
}

/// Reconnaissance par Windows Ink.
pub struct WindowsInkRecognizer {
    pub mode: WindowsInkMode,
}

impl Default for WindowsInkRecognizer {
    fn default() -> Self {
        WindowsInkRecognizer { mode: WindowsInkMode::Analyzer }
    }
}

/// Noms des moteurs d'écriture installés.
pub fn installed_recognizers() -> Vec<String> {
    let Ok(c) = InkRecognizerContainer::new() else { return Vec::new() };
    let Ok(list) = c.GetRecognizers() else { return Vec::new() };
    list.into_iter().filter_map(|r| r.Name().ok().map(|n| n.to_string())).collect()
}

fn to_windows(strokes: &[InkStroke]) -> Result<(Vec<WinStroke>, HashMap<u32, StrokeId>), RecognizeError> {
    let builder = InkStrokeBuilder::new().map_err(werr)?;
    let mut out = Vec::with_capacity(strokes.len());
    let mut ids = HashMap::new();
    for s in strokes {
        // Points en DIP (1/96 po) : 1 pt = 4/3 DIP.
        let pts: Vec<InkPoint> = s
            .points
            .iter()
            .map(|p| InkPoint::CreateInkPoint(Point { X: p.x * 4.0 / 3.0, Y: p.y * 4.0 / 3.0 }, 0.5))
            .collect::<Result<_, _>>()
            .map_err(werr)?;
        if pts.is_empty() {
            continue;
        }
        let ws = builder.CreateStrokeFromInkPoints(&IIterable::from(pts.into_iter().map(Some).collect::<Vec<_>>()), Matrix3x2::identity()).map_err(werr)?;
        ids.insert(ws.Id().map_err(werr)?, s.id);
        out.push(ws);
    }
    Ok((out, ids))
}

impl WindowsInkRecognizer {
    fn analyze(&self, strokes: &[InkStroke]) -> Result<Vec<LineHyp>, RecognizeError> {
        let (ws, ids) = to_windows(strokes)?;
        let analyzer = InkAnalyzer::new().map_err(werr)?;
        analyzer.AddDataForStrokes(&IIterable::from(ws.into_iter().map(Some).collect::<Vec<_>>())).map_err(werr)?;
        analyzer.AnalyzeAsync().map_err(werr)?.join().map_err(werr)?;
        let root = analyzer.AnalysisRoot().map_err(werr)?;
        let mut lines = Vec::new();
        for node in root.FindNodes(InkAnalysisNodeKind::Line).map_err(werr)? {
            let line: InkAnalysisLine = node.cast().map_err(werr)?;
            let mut words = Vec::new();
            for child in line.Children().map_err(werr)? {
                let Ok(w) = child.cast::<InkAnalysisInkWord>() else { continue };
                let text = w.RecognizedText().map_err(werr)?.to_string();
                let alternatives = w.TextAlternates().map(|a| a.into_iter().map(|s| s.to_string()).filter(|s| *s != text).collect()).unwrap_or_default();
                let strokes = w.GetStrokeIds().map(|v| v.into_iter().filter_map(|i| ids.get(&i).copied()).collect()).unwrap_or_default();
                words.push(WordHyp { text, alternatives, confidence: None, bbox: None, strokes });
            }
            let text = line.RecognizedText().map(|t| t.to_string()).unwrap_or_else(|_| words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" "));
            if !words.is_empty() {
                lines.push(LineHyp { text, words, confidence: None });
            }
        }
        Ok(lines)
    }

    fn recognize_with(&self, strokes: &[InkStroke], lang: &Language) -> Result<Vec<LineHyp>, RecognizeError> {
        let (ws, ids) = to_windows(strokes)?;
        let container = InkStrokeContainer::new().map_err(werr)?;
        for s in &ws {
            container.AddStroke(s).map_err(werr)?;
        }
        let rc = InkRecognizerContainer::new().map_err(werr)?;
        let keys = name_keys(lang);
        let found = rc.GetRecognizers().map_err(werr)?.into_iter().find(|r| r.Name().map(|n| keys.iter().any(|k| n.to_string().contains(k))).unwrap_or(false));
        match found {
            Some(r) => rc.SetDefaultRecognizer(&r).map_err(werr)?,
            None => return Err(RecognizeError::UnsupportedLanguage(format!("{} (pack d'écriture Windows absent)", lang.tag))),
        }
        let results = rc.RecognizeAsync(&container, InkRecognitionTarget::All).map_err(werr)?.join().map_err(werr)?;
        let mut words = Vec::new();
        for r in results {
            let cands: Vec<String> = r.GetTextCandidates().map(|v| v.into_iter().map(|s| s.to_string()).collect()).unwrap_or_default();
            let Some(text) = cands.first().cloned() else { continue };
            let strokes = r.GetStrokes().map(|v| v.into_iter().filter_map(|s| s.Id().ok()).filter_map(|i| ids.get(&i).copied()).collect()).unwrap_or_default();
            words.push(WordHyp { text, alternatives: cands.into_iter().skip(1).collect(), confidence: None, bbox: None, strokes });
        }
        // Les mots sont rendus dans l'ordre de lecture ; regroupés par ligne de Dowze Note.
        let seg = crate::segment::segment(strokes, &Default::default());
        let mut lines: Vec<LineHyp> = seg.lines.iter().map(|_| LineHyp::default()).collect();
        for w in words {
            let li = seg.lines.iter().position(|l| l.strokes.iter().any(|&i| w.strokes.contains(&strokes[i].id))).unwrap_or(0);
            if let Some(l) = lines.get_mut(li) {
                if !l.text.is_empty() {
                    l.text.push(' ');
                }
                l.text.push_str(&w.text);
                l.words.push(w);
            }
        }
        Ok(lines.into_iter().filter(|l| !l.words.is_empty()).collect())
    }
}

impl HandwritingRecognizer for WindowsInkRecognizer {
    fn info(&self) -> BackendInfo {
        BackendInfo {
            id: format!("windows-ink:{}", if self.mode == WindowsInkMode::Analyzer { "analyzer" } else { "recognizer" }),
            name: "Windows Ink".into(),
            kind: BackendKind::Native,
            online: true,
            licence: "API du système Windows (sans frais)".into(),
            wasm: false,
        }
    }

    fn languages(&self) -> Vec<Language> {
        let names = installed_recognizers();
        LANGUAGES.iter().copied().filter(|l| names.iter().any(|n| name_keys(l).iter().any(|k| n.contains(k)))).collect()
    }

    fn recognize_line(&mut self, line: &LineInput<'_>, lang: &Language) -> Result<LineHyp, RecognizeError> {
        let strokes: Vec<InkStroke> = line.line.iter().map(|&i| line.strokes[i].clone()).collect();
        let lines = self.recognize_page(&strokes, lang).unwrap_or_else(|| Ok(Vec::new()))?;
        let words: Vec<WordHyp> = lines.into_iter().flat_map(|l| l.words).collect();
        Ok(LineHyp { text: words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" "), words, confidence: None })
    }

    fn recognize_page(&mut self, strokes: &[InkStroke], lang: &Language) -> Option<Result<Vec<LineHyp>, RecognizeError>> {
        Some(match self.mode {
            WindowsInkMode::Analyzer => self.analyze(strokes),
            WindowsInkMode::Recognizer => self.recognize_with(strokes, lang),
        })
    }
}
