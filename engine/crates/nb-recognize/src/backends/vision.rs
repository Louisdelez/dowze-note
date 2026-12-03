//! **Apple Vision** (`VNRecognizeTextRequest`, niveau « précis », correction linguistique)
//! sur macOS 13+ et iOS/iPadOS 16+, appelé par objc2.
//!
//! Vision lit des **images** : l'encre est rendue (ligne par ligne, ou page entière) puis lue ;
//! la boîte de chaque mot (`boundingBoxForRange:`) sert à rattacher les traits aux mots.
//! Le même moteur lit les pages PDF scannées et les images ([`OcrEngine`]).
//!
//! Licence : API du système, sans frais ; disponible seulement sur les appareils Apple.

use objc2::rc::{autoreleasepool, Retained};
use objc2::{msg_send, AnyThread};
use objc2_core_foundation::CGRect;
use objc2_foundation::{NSArray, NSData, NSDictionary, NSError, NSRange, NSString};
use objc2_vision::{VNImageRequestHandler, VNRecognizeTextRequest, VNRecognizedText, VNRectangleObservation, VNRequest, VNRequestTextRecognitionLevel};

use crate::ink::{BBox, InkStroke};
use crate::lang::{Language, LANGUAGES};
use crate::ocr::{OcrEngine, OcrLine, OcrWord, RgbImage};
use crate::raster::{render, GrayImage, RasterOptions};
use crate::recognizer::{BackendInfo, BackendKind, HandwritingRecognizer, LineHyp, LineInput, RecognizeError, WordHyp};

/// Ligne lue par Vision (boîtes normalisées 0..1, origine en **haut** à gauche).
#[derive(Clone, Debug)]
pub struct VisionLine {
    pub text: String,
    pub confidence: f32,
    pub bbox: BBox,
    /// Mots (texte, boîte normalisée).
    pub words: Vec<(String, BBox)>,
    /// Autres lectures de la ligne entière.
    pub alternatives: Vec<String>,
}

fn flip(r: CGRect) -> BBox {
    // Vision : origine en bas à gauche.
    let (x, y, w, h) = (r.origin.x as f32, r.origin.y as f32, r.size.width as f32, r.size.height as f32);
    BBox::new(x, 1.0 - (y + h), x + w, 1.0 - y)
}

/// Mots d'une chaîne avec leur plage UTF-16.
fn word_ranges(s: &str) -> Vec<(String, usize, usize)> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut start = 0;
    let mut pos = 0;
    for c in s.chars() {
        let n = c.len_utf16();
        if c.is_whitespace() {
            if !cur.is_empty() {
                out.push((std::mem::take(&mut cur), start, pos - start));
            }
        } else {
            if cur.is_empty() {
                start = pos;
            }
            cur.push(c);
        }
        pos += n;
    }
    if !cur.is_empty() {
        out.push((cur, start, pos - start));
    }
    out
}

fn word_box(text: &VNRecognizedText, loc: usize, len: usize) -> Option<BBox> {
    let range = NSRange::new(loc, len);
    // `boundingBoxForRange:error:` n'est pas généré par objc2-vision 0.3 : appel direct.
    let r: Result<Retained<VNRectangleObservation>, Retained<NSError>> = unsafe { msg_send![text, boundingBoxForRange: range, error: _] };
    r.ok().map(|o| flip(unsafe { o.boundingBox() }))
}

/// Lit une image PNG avec Vision. `languages` : codes Apple (`fr-FR`…), par priorité.
pub fn recognize_png(png: &[u8], languages: &[&str], word_boxes: bool) -> Result<Vec<VisionLine>, RecognizeError> {
    autoreleasepool(|_| {
        let data = NSData::with_bytes(png);
        let options = NSDictionary::new();
        let handler = VNImageRequestHandler::initWithData_options(VNImageRequestHandler::alloc(), &data, &options);
        let request = VNRecognizeTextRequest::new();
        request.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
        request.setUsesLanguageCorrection(true);
        if !languages.is_empty() {
            let langs: Vec<Retained<NSString>> = languages.iter().map(|l| NSString::from_str(l)).collect();
            request.setRecognitionLanguages(&NSArray::from_retained_slice(&langs));
        }
        let req: &VNRequest = &request;
        handler.performRequests_error(&NSArray::from_slice(&[req])).map_err(|e| RecognizeError::Engine(e.localizedDescription().to_string()))?;
        let mut out = Vec::new();
        let Some(results) = request.results() else { return Ok(out) };
        for obs in results.iter() {
            let cands = obs.topCandidates(5);
            let Some(top) = cands.firstObject() else { continue };
            let text = top.string().to_string();
            let words = if word_boxes {
                word_ranges(&text).into_iter().map(|(w, loc, len)| {
                    let b = word_box(&top, loc, len).unwrap_or_else(|| flip(unsafe { obs.boundingBox() }));
                    (w, b)
                }).collect()
            } else {
                Vec::new()
            };
            let alternatives = cands.iter().skip(1).map(|c| c.string().to_string()).filter(|s| *s != text).collect();
            out.push(VisionLine { text, confidence: top.confidence(), bbox: flip(unsafe { obs.boundingBox() }), words, alternatives });
        }
        Ok(out)
    })
}

/// Codes de langue acceptés par `VNRecognizeTextRequest` (niveau précis) sur cet appareil.
pub fn supported_language_codes() -> Vec<String> {
    autoreleasepool(|_| {
        let r = VNRecognizeTextRequest::new();
        r.setRecognitionLevel(VNRequestTextRecognitionLevel::Accurate);
        match unsafe { r.supportedRecognitionLanguagesAndReturnError() } {
            Ok(a) => a.iter().map(|s| s.to_string()).collect(),
            Err(_) => Vec::new(),
        }
    })
}

/// Langues des 23 prises en charge par Vision ici.
pub fn supported_languages() -> Vec<Language> {
    let codes = supported_language_codes();
    LANGUAGES
        .iter()
        .copied()
        .filter(|l| {
            let primary = l.apple.split('-').next().unwrap_or("");
            codes.iter().any(|c| c.eq_ignore_ascii_case(l.apple) || c.split('-').next() == Some(primary) && !matches!(primary, "zh"))
        })
        .collect()
}

/// Mode d'appel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisionMode {
    /// Une image par ligne segmentée par Dowze Note.
    Line,
    /// Une image par page : Vision segmente, les traits sont rattachés aux boîtes des mots.
    Page,
}

/// Reconnaissance d'écriture par Vision.
pub struct VisionRecognizer {
    pub mode: VisionMode,
    pub raster: RasterOptions,
    langs: Vec<Language>,
}

impl Default for VisionRecognizer {
    /// Mode page : 3 fois plus rapide sur une page de 10 lignes (≈ 100 ms par ligne contre
    /// ≈ 300 ms, coût fixe de Vision par appel), précision égale ou meilleure (README).
    fn default() -> Self {
        Self::new(VisionMode::Page)
    }
}

impl VisionRecognizer {
    pub fn new(mode: VisionMode) -> Self {
        VisionRecognizer { mode, raster: RasterOptions { line_px: 48.0, stroke: 0.08, margin: 0.5, max_width: 4096 }, langs: supported_languages() }
    }

    fn apple_codes(lang: &Language) -> Vec<&'static str> {
        // L'anglais en second recours aide les notes mélangées (termes techniques).
        if lang.tag == "en" { vec![lang.apple] } else { vec![lang.apple, "en-US"] }
    }
}

impl HandwritingRecognizer for VisionRecognizer {
    fn info(&self) -> BackendInfo {
        BackendInfo {
            id: format!("vision:{}", if self.mode == VisionMode::Line { "line" } else { "page" }),
            name: "Apple Vision".into(),
            kind: BackendKind::Native,
            online: false,
            licence: "API du système Apple (sans frais)".into(),
            wasm: false,
        }
    }

    fn languages(&self) -> Vec<Language> {
        self.langs.clone()
    }

    fn recognize_line(&mut self, line: &LineInput<'_>, lang: &Language) -> Result<LineHyp, RecognizeError> {
        let (img, (scale, ox, oy)) = render(line.strokes, line.line, line.height, &self.raster);
        let lines = recognize_png(&img.to_png(), &Self::apple_codes(lang), true)?;
        let (w, h) = (img.width as f32, img.height as f32);
        let to_page = |b: &BBox| BBox::new(b.x0 * w / scale + ox, b.y0 * h / scale + oy, b.x1 * w / scale + ox, b.y1 * h / scale + oy);
        // Vision peut couper une ligne d'écriture en plusieurs observations : ordre gauche → droite.
        let mut lines = lines;
        lines.sort_by(|a, b| a.bbox.x0.total_cmp(&b.bbox.x0));
        let mut words = Vec::new();
        let mut conf = Vec::new();
        for l in &lines {
            conf.push(l.confidence);
            let alts: Vec<Vec<&str>> = l.alternatives.iter().map(|a| a.split_whitespace().collect()).collect();
            for (k, (t, b)) in l.words.iter().enumerate() {
                let alternatives = alts.iter().filter(|a| a.len() == l.words.len()).map(|a| a[k].to_owned()).filter(|a| a != t).collect::<Vec<_>>();
                words.push(WordHyp { text: t.clone(), alternatives, confidence: Some(l.confidence), bbox: Some(to_page(b)), strokes: Vec::new() });
            }
        }
        let text = lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
        let confidence = (!conf.is_empty()).then(|| conf.iter().sum::<f32>() / conf.len() as f32);
        Ok(LineHyp { text, words, confidence })
    }

    fn recognize_page(&mut self, strokes: &[InkStroke], lang: &Language) -> Option<Result<Vec<LineHyp>, RecognizeError>> {
        if self.mode != VisionMode::Page {
            return None;
        }
        let seg = crate::segment::segment(strokes, &Default::default());
        let (img, (scale, ox, oy)) = render(strokes, &[], seg.height.max(1.0), &self.raster);
        let lines = match recognize_png(&img.to_png(), &Self::apple_codes(lang), true) {
            Ok(l) => l,
            Err(e) => return Some(Err(e)),
        };
        let (w, h) = (img.width as f32, img.height as f32);
        let to_page = |b: &BBox| BBox::new(b.x0 * w / scale + ox, b.y0 * h / scale + oy, b.x1 * w / scale + ox, b.y1 * h / scale + oy);
        // Chaque trait va au mot dont la boîte recouvre le plus la sienne.
        let boxes: Vec<(usize, usize, BBox)> = lines.iter().enumerate().flat_map(|(li, l)| l.words.iter().enumerate().map(move |(wi, (_, b))| (li, wi, *b))).map(|(li, wi, b)| (li, wi, to_page(&b))).collect();
        let mut owners: Vec<Vec<Vec<crate::ink::StrokeId>>> = lines.iter().map(|l| vec![Vec::new(); l.words.len()]).collect();
        for s in strokes {
            let sb = s.bbox().inflate(0.5);
            let best = boxes.iter().map(|(li, wi, b)| (li, wi, sb.h_overlap(b) * sb.v_overlap(b))).filter(|x| x.2 > 0.0).max_by(|a, b| a.2.total_cmp(&b.2));
            if let Some((li, wi, _)) = best {
                owners[*li][*wi].push(s.id);
            }
        }
        Some(Ok(lines
            .iter()
            .zip(owners)
            .map(|(l, own)| {
                let words = l
                    .words
                    .iter()
                    .zip(own)
                    .filter(|(_, o)| !o.is_empty())
                    .map(|((t, b), mut o)| {
                        o.sort();
                        o.dedup();
                        WordHyp { text: t.clone(), alternatives: Vec::new(), confidence: Some(l.confidence), bbox: Some(to_page(b)), strokes: o }
                    })
                    .collect();
                LineHyp { text: l.text.clone(), words, confidence: Some(l.confidence) }
            })
            .filter(|l| !l.words.is_empty())
            .collect()))
    }
}

/// OCR des pages et images par Vision.
#[derive(Default)]
pub struct VisionOcr;

impl OcrEngine for VisionOcr {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: "vision-ocr".into(), name: "Apple Vision".into(), kind: BackendKind::Native, online: false, licence: "API du système Apple (sans frais)".into(), wasm: false }
    }

    fn languages(&self) -> Vec<Language> {
        supported_languages()
    }

    fn recognize(&mut self, image: &RgbImage<'_>, langs: &[Language]) -> Result<Vec<OcrLine>, RecognizeError> {
        let gray = GrayImage {
            width: image.width,
            height: image.height,
            data: image.data.chunks(3).map(|p| (0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32).round() as u8).collect(),
        };
        let codes: Vec<&str> = langs.iter().map(|l| l.apple).collect();
        let lines = recognize_png(&gray.to_png(), &codes, true)?;
        let (w, h) = (image.width as f32, image.height as f32);
        let px = |b: &BBox| BBox::new(b.x0 * w, b.y0 * h, b.x1 * w, b.y1 * h);
        Ok(lines
            .into_iter()
            .map(|l| OcrLine { text: l.text.clone(), words: l.words.iter().map(|(t, b)| OcrWord { text: t.clone(), bbox: px(b), confidence: Some(l.confidence) }).collect(), bbox: px(&l.bbox) })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        assert_eq!(word_ranges("été  ok"), vec![("été".into(), 0, 3), ("ok".into(), 5, 2)]);
        assert_eq!(word_ranges("😀 a"), vec![("😀".into(), 0, 2), ("a".into(), 3, 1)]);
    }
}
