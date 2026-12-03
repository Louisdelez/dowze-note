//! Modèles ouverts exécutés par **rten** (Rust pur, compile pour wasm32) :
//!
//! * [`PaddleOcr`] : PaddleOCR PP-OCRv5 (Apache-2.0), OCR multilingue par défaut hors Apple ;
//!   [`PaddleHandwriting`] : son reconnaisseur seul, repli permissif pour l'écriture ;
//! * `TrocrRecognizer` (fonction **`trocr-research`**, hors défaut) : TrOCR sur l'image d'une
//!   ligne d'écriture — **recherche seulement** (poids affinés sur IAM, conditions non
//!   commerciales) ; une construction release exige `DOWZE_NOTE_ALLOW_RESEARCH_MODELS=1` ;
//! * [`MfrRecognizer`] : Pix2Text MFR (même architecture, entraîné sur des formules) → LaTeX ;
//! * [`OcrsEngine`] (fonction `ocrs`) : OCR des pages et images.
//!
//! Les modèles **ne sont pas embarqués** : ils sont lus par un [`ModelSource`] (dossier local
//! en natif ; octets fournis par la coquille sur le Web), après téléchargement au premier
//! usage (`fetch-models.sh`, ou le gestionnaire de téléchargement de l'application).

pub mod paddle;
pub mod tokenizer;

pub use paddle::{PaddleDet, PaddleHandwriting, PaddleOcr, PaddleOrientation, PaddleRec, RotationMode};

use std::path::PathBuf;

use rten::Model;
use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, Tensor};

#[cfg(feature = "trocr-research")]
use crate::lang::{Language, LANGUAGES};
use crate::math::{tidy_latex, MathRecognizer, MathResult};
use crate::raster::GrayImage;
#[cfg(feature = "trocr-research")]
use crate::raster::{render, RasterOptions};
use crate::recognizer::{BackendInfo, BackendKind, RecognizeError};
#[cfg(feature = "trocr-research")]
use crate::recognizer::{HandwritingRecognizer, LineHyp, LineInput};
use tokenizer::Detokenizer;

/// Accès aux fichiers d'un modèle.
pub trait ModelSource {
    fn read(&self, file: &str) -> Result<Vec<u8>, String>;
}

/// Dossier local (natif).
#[derive(Clone, Debug)]
pub struct DirSource(pub PathBuf);

impl ModelSource for DirSource {
    fn read(&self, file: &str) -> Result<Vec<u8>, String> {
        std::fs::read(self.0.join(file)).map_err(|e| format!("{} : {e}", self.0.join(file).display()))
    }
}

/// Octets déjà chargés (coquille Web : `fetch` puis cache du navigateur).
#[derive(Clone, Debug, Default)]
pub struct BytesSource(pub std::collections::HashMap<String, Vec<u8>>);

impl ModelSource for BytesSource {
    fn read(&self, file: &str) -> Result<Vec<u8>, String> {
        self.0.get(file).cloned().ok_or_else(|| format!("fichier {file} non fourni"))
    }
}

fn err(e: impl std::fmt::Display) -> RecognizeError {
    RecognizeError::Engine(e.to_string())
}

/// Réglages d'un modèle encodeur-décodeur d'images.
#[derive(Clone, Debug)]
pub struct VedConfig {
    pub image_size: u32,
    pub mean: f32,
    pub std: f32,
    pub decoder_start: u32,
    pub eos: u32,
    pub max_tokens: usize,
    /// Fichiers.
    pub encoder: String,
    pub decoder: String,
    pub tokenizer: String,
}

impl VedConfig {
    /// Lit `config.json` / `generation_config.json` / `preprocessor_config.json` si présents.
    pub fn from_source(src: &dyn ModelSource, encoder: &str, decoder: &str, max_tokens: usize) -> Self {
        let json = |f: &str| src.read(f).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()).unwrap_or(serde_json::Value::Null);
        let (gen, pre, cfg) = (json("generation_config.json"), json("preprocessor_config.json"), json("config.json"));
        let u = |v: &serde_json::Value| v.as_u64().map(|x| x as u32);
        VedConfig {
            image_size: u(&pre["size"]["height"]).or(u(&cfg["encoder"]["image_size"])).unwrap_or(384),
            mean: pre["image_mean"][0].as_f64().unwrap_or(0.5) as f32,
            std: pre["image_std"][0].as_f64().unwrap_or(0.5) as f32,
            decoder_start: u(&gen["decoder_start_token_id"]).or(u(&cfg["decoder_start_token_id"])).or(u(&cfg["decoder"]["decoder_start_token_id"])).unwrap_or(2),
            eos: u(&gen["eos_token_id"]).or(u(&cfg["eos_token_id"])).unwrap_or(2),
            max_tokens,
            encoder: encoder.into(),
            decoder: decoder.into(),
            tokenizer: "tokenizer.json".into(),
        }
    }
}

/// Encodeur d'image + décodeur de texte (TrOCR, Pix2Text MFR, TexTeller…), décodage glouton.
pub struct VisionEncoderDecoder {
    encoder: Model,
    decoder: Model,
    pub detok: Detokenizer,
    pub cfg: VedConfig,
    /// Taille des modèles chargés (octets).
    pub size_bytes: usize,
}

/// Sortie d'un décodage.
#[derive(Clone, Debug)]
pub struct Decoded {
    pub text: String,
    pub tokens: Vec<u32>,
    /// Moyenne des probabilités des jetons choisis.
    pub confidence: f32,
}

impl VisionEncoderDecoder {
    pub fn load(src: &dyn ModelSource, cfg: VedConfig) -> Result<Self, RecognizeError> {
        let unavailable = |e: String| RecognizeError::Unavailable(e);
        let enc = src.read(&cfg.encoder).map_err(unavailable)?;
        let dec = src.read(&cfg.decoder).map_err(unavailable)?;
        let tok = src.read(&cfg.tokenizer).map_err(unavailable)?;
        let size_bytes = enc.len() + dec.len();
        let encoder = Model::load(enc).map_err(err)?;
        let decoder = Model::load(dec).map_err(err)?;
        let detok = Detokenizer::from_json(&String::from_utf8_lossy(&tok)).map_err(err)?;
        Ok(VisionEncoderDecoder { encoder, decoder, detok, cfg, size_bytes })
    }

    /// Image (gris) → tenseur `[1, 3, S, S]` normalisé. `keep_aspect` : réduit sans déformer et
    /// centre sur fond blanc (formules) ; sinon étire (lignes, comme le préprocesseur HF).
    pub fn preprocess(&self, img: &GrayImage, keep_aspect: bool) -> NdTensor<f32, 4> {
        let s = self.cfg.image_size;
        let r = if keep_aspect { img.fit_into(s, s) } else { img.resize(s, s) };
        let n = (s * s) as usize;
        let mut data = vec![0f32; 3 * n];
        for (i, &v) in r.data.iter().enumerate() {
            let x = (v as f32 / 255.0 - self.cfg.mean) / self.cfg.std;
            data[i] = x;
            data[n + i] = x;
            data[2 * n + i] = x;
        }
        NdTensor::from_data([1, 3, s as usize, s as usize], data)
    }

    /// Décodage glouton (sans cache : le décodeur est relancé sur toute la séquence).
    pub fn run(&self, pixels: NdTensor<f32, 4>) -> Result<Decoded, RecognizeError> {
        let enc_out = self.encoder.run_one(pixels.into(), None).map_err(err)?;
        let hidden: Tensor<f32> = enc_out.try_into().map_err(|e| err(format!("{e:?}")))?;
        let ids_node = self.decoder.find_node("input_ids").unwrap_or(self.decoder.input_ids()[0]);
        let hs_node = self.decoder.find_node("encoder_hidden_states").ok_or_else(|| err("entrée encoder_hidden_states absente"))?;
        let logits_node = self.decoder.find_node("logits").unwrap_or(self.decoder.output_ids()[0]);
        let mut tokens: Vec<u32> = vec![self.cfg.decoder_start];
        let mut probs = Vec::new();
        for _ in 0..self.cfg.max_tokens {
            let ids: Vec<i32> = tokens.iter().map(|&t| t as i32).collect();
            let n = ids.len();
            let ids = NdTensor::from_data([1, n], ids);
            let out = self
                .decoder
                .run(vec![(ids_node, ids.into()), (hs_node, hidden.view().into())], &[logits_node], None)
                .map_err(err)?;
            let logits: NdTensor<f32, 3> = out.into_iter().next().ok_or_else(|| err("sortie absente"))?.try_into().map_err(|e| err(format!("{e:?}")))?;
            let vocab = logits.size(2);
            let last: Vec<f32> = (0..vocab).map(|k| logits[[0, n - 1, k]]).collect();
            let (best, &bv) = last.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).ok_or_else(|| err("logits vides"))?;
            let z: f32 = last.iter().map(|v| (v - bv).exp()).sum();
            probs.push(1.0 / z);
            if best as u32 == self.cfg.eos {
                break;
            }
            tokens.push(best as u32);
            // Garde contre les boucles (même jeton répété 8 fois).
            if tokens.len() > 8 && tokens[tokens.len() - 8..].iter().all(|&t| t == best as u32) {
                break;
            }
        }
        let confidence = if probs.is_empty() { 0.0 } else { probs.iter().sum::<f32>() / probs.len() as f32 };
        Ok(Decoded { text: self.detok.decode(&tokens[1..]), tokens, confidence })
    }
}

// Garde-fou : TrOCR (IAM, non commercial) ne doit pas partir dans une version par accident.
#[cfg(all(feature = "trocr-research", not(debug_assertions)))]
const _: () = assert!(
    option_env!("DOWZE_NOTE_ALLOW_RESEARCH_MODELS").is_some(),
    "nb-recognize : la fonction `trocr-research` (TrOCR, poids IAM non commerciaux) est réservée aux bancs ; définir DOWZE_NOTE_ALLOW_RESEARCH_MODELS=1 pour une construction release de banc"
);

/// Écriture manuscrite par **TrOCR** (image de la ligne rendue depuis les traits).
/// **Recherche seulement** (fonction `trocr-research`).
///
/// Modèles testés : `trocr-small-handwritten` (MIT, Xenova/ONNX ; 246 Mo f32, 63 Mo quantifié
/// int8) et `trocr-base-handwritten` (MIT ; 1,3 Go f32, 337 Mo int8). **Anglais seulement**
/// (affinés sur IAM) : voir le README pour les 22 autres langues.
#[cfg(feature = "trocr-research")]
pub struct TrocrRecognizer {
    model: VisionEncoderDecoder,
    name: String,
    raster: RasterOptions,
}

#[cfg(feature = "trocr-research")]
impl TrocrRecognizer {
    /// Charge un modèle TrOCR depuis `src` (`encoder_model[_quantized].onnx`,
    /// `decoder_model[_quantized].onnx`, `tokenizer.json`, configs).
    pub fn load(src: &dyn ModelSource, name: &str) -> Result<Self, RecognizeError> {
        let (enc, dec) = if src.read("encoder_model.onnx").is_ok() { ("encoder_model.onnx", "decoder_model.onnx") } else { ("encoder_model_quantized.onnx", "decoder_model_quantized.onnx") };
        let cfg = VedConfig::from_source(src, enc, dec, 64);
        Ok(TrocrRecognizer { model: VisionEncoderDecoder::load(src, cfg)?, name: name.into(), raster: RasterOptions { line_px: 56.0, stroke: 0.08, margin: 0.3, max_width: 2400 } })
    }

    pub fn size_bytes(&self) -> usize {
        self.model.size_bytes
    }

    /// Lit une image de ligne déjà rendue.
    pub fn recognize_image(&self, img: &GrayImage) -> Result<(String, f32), RecognizeError> {
        let d = self.model.run(self.model.preprocess(img, false))?;
        Ok((d.text, d.confidence))
    }
}

#[cfg(feature = "trocr-research")]
impl HandwritingRecognizer for TrocrRecognizer {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: format!("trocr:{}", self.name), name: format!("TrOCR ({})", self.name), kind: BackendKind::OpenModel, online: false, licence: "RECHERCHE SEULEMENT — MIT (code TrOCR), poids affinés sur IAM (non commercial)".into(), wasm: true }
    }

    fn languages(&self) -> Vec<Language> {
        LANGUAGES.iter().copied().filter(|l| l.tag == "en").collect()
    }

    fn recognize_line(&mut self, line: &LineInput<'_>, _lang: &Language) -> Result<LineHyp, RecognizeError> {
        let (img, _) = render(line.strokes, line.line, line.height, &self.raster);
        let (text, conf) = self.recognize_image(&img)?;
        Ok(LineHyp::from_text(&text, Some(conf)))
    }
}

/// Maths manuscrites → LaTeX par **Pix2Text MFR 1.5** (MIT).
pub struct MfrRecognizer {
    model: VisionEncoderDecoder,
}

impl MfrRecognizer {
    pub fn load(src: &dyn ModelSource) -> Result<Self, RecognizeError> {
        let cfg = VedConfig::from_source(src, "encoder_model.onnx", "decoder_model.onnx", 200);
        Ok(MfrRecognizer { model: VisionEncoderDecoder::load(src, cfg)? })
    }

    pub fn size_bytes(&self) -> usize {
        self.model.size_bytes
    }
}

impl MathRecognizer for MfrRecognizer {
    fn info(&self) -> BackendInfo {
        BackendInfo { id: "pix2text-mfr-1.5".into(), name: "Pix2Text MFR 1.5".into(), kind: BackendKind::OpenModel, online: false, licence: "MIT (breezedeus/pix2text-mfr-1.5)".into(), wasm: true }
    }

    fn recognize(&mut self, image: &GrayImage) -> Result<MathResult, RecognizeError> {
        let d = self.model.run(self.model.preprocess(image, true))?;
        Ok(MathResult { latex: tidy_latex(&d.text), confidence: Some(d.confidence) })
    }
}

#[cfg(feature = "ocrs")]
mod ocrs_engine;
#[cfg(feature = "ocrs")]
pub use ocrs_engine::OcrsEngine;
