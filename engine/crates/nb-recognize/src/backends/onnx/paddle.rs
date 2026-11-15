//! **PaddleOCR PP-OCRv5** (Apache-2.0) exécuté par rten : détection DB + reconnaissance CTC.
//!
//! * Détection : carte de probabilité de texte (entrée `[1, 3, H, W]`, côtés multiples de 32,
//!   normalisation ImageNet) → seuil 0,3 → composantes connexes → boîtes alignées (dilatées
//!   comme le « unclip » de PaddleOCR) ; score moyen ≥ 0,5. Texte horizontal seulement (pas de
//!   boîtes tournées : documents et notes).
//! * Reconnaissance : chaque ligne est ramenée à la hauteur du modèle (48 px pour v5), largeur
//!   proportionnelle, normalisation `(x/255 − 0,5)/0,5` ; sortie `[1, T, C]`, décodage CTC
//!   glouton (0 = blanc, 1..n = dictionnaire, dernier = espace). La position temporelle de chaque
//!   caractère donne sa boîte (surlignage de la recherche).
//!
//! Modèles (ONNX convertis depuis les poids officiels `PaddlePaddle/*_PP-OCRv5_*` ; conversion
//! tierce `monkt/paddleocr-onnx`, Apache-2.0) : détection v5 serveur 88 Mo ou v3 mobile 2,4 Mo ;
//! reconnaissance « latin » 7,9 Mo (32 langues latines dont fr, de, pl, tr, avec diacritiques),
//! « eslav » 7,9 Mo (russe, ukrainien…), « english » 7,8 Mo.

use rten::{Dimension, Model};
use rten_tensor::prelude::*;
use rten_tensor::NdTensor;

use super::{err, ModelSource};
use crate::ink::BBox;
use crate::lang::{Language, Script, LANGUAGES};
use crate::ocr::{OcrEngine, OcrLine, OcrWord, RgbImage};
use crate::raster::{render, GrayImage, RasterOptions};
use crate::recognizer::{BackendInfo, BackendKind, HandwritingRecognizer, LineHyp, LineInput, RecognizeError};

/// Reconnaissance d'une ligne (CTC).
pub struct PaddleRec {
    model: Model,
    dict: Vec<String>,
    height: usize,
    /// Groupe de langues (`latin`, `eslav`, `english`…).
    pub group: String,
    pub size_bytes: usize,
}

/// Ligne lue : texte, confiance moyenne, position (0..1 de la largeur) de chaque caractère.
#[derive(Clone, Debug, PartialEq)]
pub struct RecLine {
    pub text: String,
    pub confidence: f32,
    pub spans: Vec<(char, f32, f32)>,
}

impl PaddleRec {
    /// `rec.onnx` + `dict.txt` (un caractère par ligne) dans `src`.
    pub fn load(src: &dyn ModelSource, group: &str) -> Result<Self, RecognizeError> {
        let bytes = src.read("rec.onnx").map_err(RecognizeError::Unavailable)?;
        let dict_txt = src.read("dict.txt").map_err(RecognizeError::Unavailable)?;
        let size_bytes = bytes.len();
        let model = Model::load(bytes).map_err(err)?;
        let mut dict: Vec<String> = String::from_utf8_lossy(&dict_txt).lines().map(|l| l.trim_end_matches('\r').to_owned()).collect();
        dict.push(" ".into());
        let height = model
            .input_ids()
            .first()
            .and_then(|&id| model.node_info(id))
            .and_then(|n| n.shape())
            .and_then(|s| match s.get(2) {
                Some(Dimension::Fixed(h)) => Some(*h),
                _ => None,
            })
            .unwrap_or(48);
        Ok(PaddleRec { model, dict, height, group: group.into(), size_bytes })
    }

    /// Lit une image de **ligne** (gris).
    pub fn read_line(&self, img: &GrayImage) -> Result<RecLine, RecognizeError> {
        let h = self.height;
        let w = ((img.width as f32 * h as f32 / img.height.max(1) as f32).round() as usize).clamp(16, 3200);
        let r = img.resize(w as u32, h as u32);
        let n = w * h;
        let mut data = vec![0f32; 3 * n];
        for (i, &v) in r.data.iter().enumerate() {
            let x = v as f32 / 127.5 - 1.0;
            data[i] = x;
            data[n + i] = x;
            data[2 * n + i] = x;
        }
        let input = NdTensor::from_data([1, 3, h, w], data);
        let out: NdTensor<f32, 3> = self.model.run_one(input.into(), None).map_err(err)?.try_into().map_err(|e| err(format!("{e:?}")))?;
        let (t_len, classes) = (out.size(1), out.size(2));
        let mut text = String::new();
        let mut spans = Vec::new();
        let mut probs = Vec::new();
        let mut prev = 0usize;
        for t in 0..t_len {
            let (mut best, mut bv) = (0usize, f32::MIN);
            for c in 0..classes {
                let v = out[[0, t, c]];
                if v > bv {
                    bv = v;
                    best = c;
                }
            }
            if best != 0 && best != prev {
                if let Some(s) = self.dict.get(best - 1) {
                    for ch in s.chars() {
                        text.push(ch);
                        spans.push((ch, t as f32 / t_len as f32, (t + 1) as f32 / t_len as f32));
                    }
                    probs.push(bv);
                }
            }
            prev = best;
        }
        let confidence = if probs.is_empty() { 0.0 } else { probs.iter().sum::<f32>() / probs.len() as f32 };
        Ok(RecLine { text: text.trim().to_owned(), confidence, spans })
    }
}

/// Détection DB.
pub struct PaddleDet {
    model: Model,
    /// Plus grand côté de l'image envoyée au détecteur (px).
    pub max_side: u32,
    pub size_bytes: usize,
}

impl PaddleDet {
    pub fn load(src: &dyn ModelSource) -> Result<Self, RecognizeError> {
        let bytes = src.read("det.onnx").map_err(RecognizeError::Unavailable)?;
        let size_bytes = bytes.len();
        Ok(PaddleDet { model: Model::load(bytes).map_err(err)?, max_side: 1280, size_bytes })
    }

    /// Boîtes des lignes de texte (px de l'image d'entrée), ordre de lecture.
    pub fn detect(&self, img: &RgbImage<'_>) -> Result<Vec<BBox>, RecognizeError> {
        let k = (self.max_side as f32 / img.width.max(img.height) as f32).min(1.0);
        let w = (((img.width as f32 * k) / 32.0).round().max(1.0) * 32.0) as usize;
        let h = (((img.height as f32 * k) / 32.0).round().max(1.0) * 32.0) as usize;
        let (sx, sy) = (img.width as f32 / w as f32, img.height as f32 / h as f32);
        let mean = [0.485f32, 0.456, 0.406];
        let std = [0.229f32, 0.224, 0.225];
        let n = w * h;
        let mut data = vec![0f32; 3 * n];
        for y in 0..h {
            let iy = ((y as f32 + 0.5) * sy) as usize;
            for x in 0..w {
                let ix = ((x as f32 + 0.5) * sx) as usize;
                let p = (iy.min(img.height as usize - 1) * img.width as usize + ix.min(img.width as usize - 1)) * 3;
                for c in 0..3 {
                    // Paddle lit en BGR : canal 0 = bleu.
                    let v = img.data[p + 2 - c] as f32 / 255.0;
                    data[c * n + y * w + x] = (v - mean[c]) / std[c];
                }
            }
        }
        let out = self.model.run_one(NdTensor::from_data([1, 3, h, w], data).into(), None).map_err(err)?;
        let map: NdTensor<f32, 4> = out.try_into().map_err(|e| err(format!("{e:?}")))?;
        let (mh, mw) = (map.size(2), map.size(3));
        let prob: Vec<f32> = (0..mh * mw).map(|i| map[[0, 0, i / mw, i % mw]]).collect();
        let mut boxes = components(&prob, mw, mh, 0.3, 0.5);
        // Dilatation (« unclip », ratio 1,5) puis retour aux px de l'image.
        for b in &mut boxes {
            let (bw, bh) = (b.width(), b.height());
            let d = (bw * bh * 1.5 / (2.0 * (bw + bh)).max(1.0)).max(1.0);
            *b = BBox::new(((b.x0 - d) * sx).max(0.0), ((b.y0 - d) * sy).max(0.0), ((b.x1 + 1.0 + d) * sx).min(img.width as f32), ((b.y1 + 1.0 + d) * sy).min(img.height as f32));
        }
        // Ordre de lecture : bandes horizontales puis gauche → droite.
        boxes.sort_by(|a, b| a.cy().total_cmp(&b.cy()));
        let mut rows: Vec<Vec<BBox>> = Vec::new();
        for b in boxes {
            match rows.last_mut() {
                Some(r) if (b.cy() - r[0].cy()).abs() < 0.5 * r[0].height().min(b.height()) => r.push(b),
                _ => rows.push(vec![b]),
            }
        }
        Ok(rows
            .into_iter()
            .flat_map(|mut r| {
                r.sort_by(|a, b| a.x0.total_cmp(&b.x0));
                r
            })
            .collect())
    }
}

/// Composantes 4-connexes au-dessus de `thresh`, gardées si leur probabilité moyenne ≥ `score`.
fn components(prob: &[f32], w: usize, h: usize, thresh: f32, score: f32) -> Vec<BBox> {
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    let mut stack = Vec::new();
    for start in 0..w * h {
        if seen[start] || prob[start] <= thresh {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let mut b = BBox::EMPTY;
        let (mut sum, mut count) = (0f32, 0usize);
        while let Some(i) = stack.pop() {
            let (x, y) = (i % w, i / w);
            b.include(x as f32, y as f32);
            sum += prob[i];
            count += 1;
            let mut push = |j: usize| {
                if !seen[j] && prob[j] > thresh {
                    seen[j] = true;
                    stack.push(j);
                }
            };
            if x > 0 {
                push(i - 1);
            }
            if x + 1 < w {
                push(i + 1);
            }
            if y > 0 {
                push(i - w);
            }
            if y + 1 < h {
                push(i + w);
            }
        }
        if count >= 6 && sum / count as f32 >= score && b.height() >= 2.0 {
            out.push(b);
        }
    }
    out
}

/// Découpe une zone d'une image RVB en gris.
fn crop_gray(img: &RgbImage<'_>, b: &BBox) -> GrayImage {
    let (x0, y0) = (b.x0.floor().max(0.0) as u32, b.y0.floor().max(0.0) as u32);
    let (x1, y1) = ((b.x1.ceil() as u32).min(img.width), (b.y1.ceil() as u32).min(img.height));
    let (w, h) = (x1.saturating_sub(x0).max(1), y1.saturating_sub(y0).max(1));
    let mut data = Vec::with_capacity((w * h) as usize);
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            let p = ((y.min(img.height - 1) * img.width + x.min(img.width - 1)) * 3) as usize;
            data.push((0.299 * img.data[p] as f32 + 0.587 * img.data[p + 1] as f32 + 0.114 * img.data[p + 2] as f32).round() as u8);
        }
    }
    GrayImage { width: w, height: h, data }
}

/// Mots d'une ligne lue, avec leurs boîtes (px) d'après les positions CTC.
fn words_of(rec: &RecLine, b: &BBox) -> Vec<OcrWord> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let (mut s0, mut s1) = (0f32, 0f32);
    let flush = |cur: &mut String, s0: f32, s1: f32, out: &mut Vec<OcrWord>| {
        if !cur.is_empty() {
            out.push(OcrWord { text: std::mem::take(cur), bbox: BBox::new(b.x0 + s0 * b.width(), b.y0, b.x0 + s1 * b.width(), b.y1), confidence: Some(rec.confidence) });
        }
    };
    for &(c, a, z) in &rec.spans {
        if c.is_whitespace() {
            flush(&mut cur, s0, s1, &mut out);
            continue;
        }
        if cur.is_empty() {
            s0 = a;
        }
        cur.push(c);
        s1 = z;
    }
    flush(&mut cur, s0, s1, &mut out);
    out
}

/// OCR complet PP-OCRv5 (détection + un modèle de reconnaissance par groupe de langues).
pub struct PaddleOcr {
    pub det: PaddleDet,
    /// Reconnaisseurs disponibles ; le premier sert par défaut.
    pub recs: Vec<PaddleRec>,
    /// Classifieur d'orientation de page (PP-LCNet_x1_0_doc_ori), facultatif.
    pub orientation: Option<PaddleOrientation>,
    /// Redressement des pages tournées de 90°, 180° ou 270°.
    pub rotation: RotationMode,
    /// Quarts de tour appliqués à la dernière page lue (diagnostic, mesures).
    pub last_rotation: u32,
}

/// Stratégie de redressement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RotationMode {
    /// Aucune : la page est supposée droite.
    Off,
    /// Classifieur PP-LCNet (s'il est chargé), sinon essais.
    Auto,
    /// Essais seulement : boîtes de détection hautes → 90°/270° essayés ; confiance de lecture
    /// basse → 180° essayé ; la lecture la plus confiante l'emporte.
    Trials,
}

/// Classifieur d'orientation de document (4 classes : 0°, 90°, 180°, 270°).
pub struct PaddleOrientation {
    model: Model,
    pub size_bytes: usize,
}

impl PaddleOrientation {
    /// `doc_ori.onnx` dans `src`.
    pub fn load(src: &dyn ModelSource) -> Result<Self, RecognizeError> {
        let bytes = src.read("doc_ori.onnx").map_err(RecognizeError::Unavailable)?;
        let size_bytes = bytes.len();
        Ok(PaddleOrientation { model: Model::load(bytes).map_err(err)?, size_bytes })
    }

    /// Classe (0..4 = 0°, 90°, 180°, 270°) et sa probabilité. Prétraitement de PaddleX :
    /// petit côté à 256, recadrage central 224, normalisation ImageNet (ordre BGR).
    pub fn classify(&self, img: &RgbImage<'_>) -> Result<(u32, f32), RecognizeError> {
        let k = 256.0 / img.width.min(img.height).max(1) as f32;
        let (rw, rh) = ((img.width as f32 * k).round() as usize, (img.height as f32 * k).round() as usize);
        let (ox, oy) = ((rw.saturating_sub(224)) / 2, (rh.saturating_sub(224)) / 2);
        let mean = [0.485f32, 0.456, 0.406];
        let std = [0.229f32, 0.224, 0.225];
        let n = 224 * 224;
        let mut data = vec![0f32; 3 * n];
        for y in 0..224 {
            let sy = (((y + oy) as f32 + 0.5) / k) as usize;
            for x in 0..224 {
                let sx = (((x + ox) as f32 + 0.5) / k) as usize;
                let p = (sy.min(img.height as usize - 1) * img.width as usize + sx.min(img.width as usize - 1)) * 3;
                for c in 0..3 {
                    let v = img.data[p + 2 - c] as f32 / 255.0;
                    data[c * n + y * 224 + x] = (v - mean[c]) / std[c];
                }
            }
        }
        let out: NdTensor<f32, 2> = self.model.run_one(NdTensor::from_data([1, 3, 224, 224], data).into(), None).map_err(err)?.try_into().map_err(|e| err(format!("{e:?}")))?;
        let probs: Vec<f32> = (0..out.size(1)).map(|i| out[[0, i]]).collect();
        let (best, p) = probs.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, p)| (i as u32, *p)).unwrap_or((0, 0.0));
        Ok((best, p))
    }
}

/// Image RVB tournée de `k` quarts de tour dans le sens horaire.
pub fn rotate_rgb(img: &RgbImage<'_>, k: u32) -> (u32, u32, Vec<u8>) {
    let (w, h) = (img.width as usize, img.height as usize);
    let k = k % 4;
    let (nw, nh) = if k % 2 == 1 { (h, w) } else { (w, h) };
    let mut out = vec![0u8; nw * nh * 3];
    for y in 0..h {
        for x in 0..w {
            let (nx, ny) = match k {
                0 => (x, y),
                1 => (h - 1 - y, x),
                2 => (w - 1 - x, h - 1 - y),
                _ => (y, w - 1 - x),
            };
            let (s, d) = ((y * w + x) * 3, (ny * nw + nx) * 3);
            out[d..d + 3].copy_from_slice(&img.data[s..s + 3]);
        }
    }
    (nw as u32, nh as u32, out)
}

/// Point de l'image tournée de `k` quarts (horaire), de taille `w × h`, → image d'origine.
fn unrotate(x: f32, y: f32, k: u32, w: f32, h: f32) -> (f32, f32) {
    match k % 4 {
        0 => (x, y),
        1 => (y, w - x),
        2 => (w - x, h - y),
        _ => (h - y, x),
    }
}

fn unrotate_box(b: &BBox, k: u32, w: f32, h: f32) -> BBox {
    let (a, c) = (unrotate(b.x0, b.y0, k, w, h), unrotate(b.x1, b.y1, k, w, h));
    BBox::new(a.0.min(c.0), a.1.min(c.1), a.0.max(c.0), a.1.max(c.1))
}

/// Groupe de modèle de reconnaissance d'une langue.
pub fn rec_group(lang: &Language) -> &'static str {
    match lang.script {
        Script::Latin => "latin",
        Script::Cyrillic => "eslav",
        Script::Han | Script::Japanese => "chinese",
        Script::Hangul => "korean",
        Script::Thai => "thai",
    }
}

impl PaddleOcr {
    /// `det` : dossier du détecteur ; `recs` : (groupe, dossier) des reconnaisseurs.
    pub fn load(det: &dyn ModelSource, recs: &[(&str, &dyn ModelSource)]) -> Result<Self, RecognizeError> {
        let det = PaddleDet::load(det)?;
        let recs = recs.iter().map(|(g, s)| PaddleRec::load(*s, g)).collect::<Result<Vec<_>, _>>()?;
        if recs.is_empty() {
            return Err(RecognizeError::Unavailable("aucun modèle de reconnaissance PP-OCR".into()));
        }
        Ok(PaddleOcr { det, recs, orientation: None, rotation: RotationMode::Auto, last_rotation: 0 })
    }

    pub fn size_bytes(&self) -> usize {
        self.det.size_bytes + self.recs.iter().map(|r| r.size_bytes).sum::<usize>() + self.orientation.as_ref().map_or(0, |o| o.size_bytes)
    }

    /// Lecture d'une page supposée droite : lignes et confiance moyenne.
    fn read_upright(&self, rec: &PaddleRec, image: &RgbImage<'_>, boxes: Option<Vec<BBox>>) -> Result<(Vec<OcrLine>, f32), RecognizeError> {
        let boxes = match boxes {
            Some(b) => b,
            None => self.det.detect(image)?,
        };
        let mut out = Vec::new();
        let (mut conf, mut chars) = (0f32, 0usize);
        for b in boxes {
            // Marge horizontale : les derniers caractères ne doivent pas toucher le bord.
            let pad = 0.3 * b.height();
            let vpad = 0.1 * b.height();
            let padded = BBox::new((b.x0 - pad).max(0.0), (b.y0 - vpad).max(0.0), (b.x1 + pad).min(image.width as f32), (b.y1 + vpad).min(image.height as f32));
            let line = rec.read_line(&crop_gray(image, &padded))?;
            if line.text.is_empty() {
                continue;
            }
            let n = line.text.chars().count();
            conf += line.confidence * n as f32;
            chars += n;
            out.push(OcrLine { words: words_of(&line, &padded), text: line.text, bbox: padded });
        }
        Ok((out, if chars == 0 { 0.0 } else { conf / chars as f32 }))
    }

    /// Lecture après `k` quarts de tour horaires ; boîtes ramenées dans l'image d'origine.
    fn read_rotated(&self, rec: &PaddleRec, image: &RgbImage<'_>, k: u32) -> Result<(Vec<OcrLine>, f32), RecognizeError> {
        if k % 4 == 0 {
            return self.read_upright(rec, image, None);
        }
        let (w, h, data) = rotate_rgb(image, k);
        let (mut lines, conf) = self.read_upright(rec, &RgbImage { width: w, height: h, data: &data }, None)?;
        for l in &mut lines {
            l.bbox = unrotate_box(&l.bbox, k, w as f32, h as f32);
            for wd in &mut l.words {
                wd.bbox = unrotate_box(&wd.bbox, k, w as f32, h as f32);
            }
        }
        Ok((lines, conf))
    }

    fn rec_for(&self, langs: &[Language]) -> &PaddleRec {
        langs.iter().find_map(|l| self.recs.iter().find(|r| r.group == rec_group(l))).unwrap_or(&self.recs[0])
    }
}

impl OcrEngine for PaddleOcr {
    fn info(&self) -> BackendInfo {
        BackendInfo {
            id: format!("pp-ocrv5:{}", self.recs.iter().map(|r| r.group.as_str()).collect::<Vec<_>>().join("+")),
            name: "PaddleOCR PP-OCRv5".into(),
            kind: BackendKind::OpenModel,
            online: false,
            licence: "Apache-2.0 (PaddleOCR, poids PP-OCRv5)".into(),
            wasm: true,
        }
    }

    fn languages(&self) -> Vec<Language> {
        LANGUAGES.iter().copied().filter(|l| self.recs.iter().any(|r| r.group == rec_group(l))).collect()
    }

    fn recognize(&mut self, image: &RgbImage<'_>, langs: &[Language]) -> Result<Vec<OcrLine>, RecognizeError> {
        let (lines, k) = self.read_page(image, langs)?;
        self.last_rotation = k;
        Ok(lines)
    }
}

impl PaddleOcr {
    /// Lit une page en la redressant si besoin ; renvoie aussi les quarts de tour appliqués.
    pub fn read_page(&self, image: &RgbImage<'_>, langs: &[Language]) -> Result<(Vec<OcrLine>, u32), RecognizeError> {
        let rec = self.rec_for(langs);
        // Classifieur : quarts de tour horaires qui redressent la page (classe = angle de la page).
        if self.rotation == RotationMode::Auto {
            if let Some(o) = &self.orientation {
                let (class, p) = o.classify(image)?;
                let k = (4 - class) % 4;
                if k != 0 && p >= 0.5 {
                    return Ok((self.read_rotated(rec, image, k)?.0, k));
                }
                return Ok((self.read_upright(rec, image, None)?.0, 0));
            }
        }
        if self.rotation == RotationMode::Off {
            return Ok((self.read_upright(rec, image, None)?.0, 0));
        }
        // Essais : la forme des boîtes dit « couché » ou « debout » ; la confiance tranche entre
        // une orientation et son opposée.
        let boxes = self.det.detect(image)?;
        let tall = boxes.iter().filter(|b| b.height() > 1.3 * b.width()).count();
        let wide = boxes.iter().filter(|b| b.width() > 1.3 * b.height()).count();
        let (first, second) = if tall > wide { (1, 3) } else { (0, 2) };
        let a = if first == 0 { self.read_upright(rec, image, Some(boxes))? } else { self.read_rotated(rec, image, first)? };
        if a.1 >= 0.9 {
            return Ok((a.0, first));
        }
        let b = self.read_rotated(rec, image, second)?;
        let score = |r: &(Vec<OcrLine>, f32)| r.1 * r.0.iter().map(|l| l.text.chars().count()).sum::<usize>() as f32;
        if score(&b) > score(&a) {
            Ok((b.0, second))
        } else {
            Ok((a.0, first))
        }
    }
}

/// Écriture manuscrite par le **reconnaisseur PP-OCRv5** seul (lignes rendues depuis les
/// traits) : repli permissif (Apache-2.0) multilingue, sans la contrainte IAM de TrOCR.
pub struct PaddleHandwriting {
    pub rec: PaddleRec,
    pub raster: RasterOptions,
}

impl PaddleHandwriting {
    pub fn new(rec: PaddleRec) -> Self {
        PaddleHandwriting { rec, raster: RasterOptions { line_px: 40.0, stroke: 0.08, margin: 0.25, max_width: 3200 } }
    }
}

impl HandwritingRecognizer for PaddleHandwriting {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: format!("pp-ocrv5-rec:{}", self.rec.group), name: format!("PP-OCRv5 ({})", self.rec.group), kind: BackendKind::OpenModel, online: false, licence: "Apache-2.0".into(), wasm: true }
    }

    fn languages(&self) -> Vec<Language> {
        LANGUAGES.iter().copied().filter(|l| rec_group(l) == self.rec.group || (self.rec.group == "english" && l.tag == "en")).collect()
    }

    fn recognize_line(&mut self, line: &LineInput<'_>, _lang: &Language) -> Result<LineHyp, RecognizeError> {
        let (img, _) = render(line.strokes, line.line, line.height, &self.raster);
        let r = self.rec.read_line(&img)?;
        Ok(LineHyp::from_text(&r.text, Some(r.confidence)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connected_components() {
        let (w, h) = (10, 6);
        let mut p = vec![0f32; w * h];
        for y in 1..4 {
            for x in 1..6 {
                p[y * w + x] = 0.9;
            }
        }
        p[5 * w + 9] = 0.9; // bruit isolé (trop petit)
        let b = components(&p, w, h, 0.3, 0.5);
        assert_eq!(b, vec![BBox::new(1.0, 1.0, 5.0, 3.0)]);
    }

    #[test]
    fn rotation_roundtrip() {
        // 3 × 2 : chaque pixel garde sa couleur, et `unrotate` ramène ses coordonnées.
        let data: Vec<u8> = (0..6u8).flat_map(|i| [i, i, i]).collect();
        let img = RgbImage { width: 3, height: 2, data: &data };
        for k in 0..4 {
            let (w, h, out) = rotate_rgb(&img, k);
            for y in 0..h {
                for x in 0..w {
                    let v = out[((y * w + x) * 3) as usize];
                    let (ox, oy) = unrotate(x as f32 + 0.5, y as f32 + 0.5, k, w as f32, h as f32);
                    assert_eq!(v as u32, (oy as u32) * 3 + ox as u32, "k={k} ({x},{y})");
                }
            }
        }
    }

    #[test]
    fn words_from_spans() {
        let rec = RecLine { text: "ab c".into(), confidence: 0.9, spans: vec![('a', 0.0, 0.1), ('b', 0.1, 0.2), (' ', 0.3, 0.4), ('c', 0.5, 0.6)] };
        let w = words_of(&rec, &BBox::new(0.0, 0.0, 100.0, 10.0));
        assert_eq!(w.len(), 2);
        assert_eq!(w[1].text, "c");
        assert!((w[1].bbox.x0 - 50.0).abs() < 1e-3);
    }
}
