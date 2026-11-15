//! Moteurs de reconnaissance.
//!
//! | Moteur | Module | Plateformes | Écriture | OCR | Maths |
//! |---|---|---|---|---|---|
//! | Apple Vision | `vision` (fonction `vision`) | macOS, iOS, iPadOS | oui (image de ligne) | oui | non |
//! | Windows Ink | `windows_ink` (fonction `windows-ink`) | Windows 10+ | oui (en ligne, traits) | non | non |
//! | PaddleOCR PP-OCRv5 (rten) | `onnx::PaddleOcr` (fonction `onnx`) | toutes, wasm compris | repli (reconnaisseur seul) | **oui, par défaut hors Apple** | — |
//! | TrOCR (rten) | `onnx` (fonction `trocr-research`, recherche seulement) | toutes, wasm compris | oui (image de ligne, anglais) | — | — |
//! | Pix2Text MFR (rten) | `onnx` | toutes, wasm compris | — | — | oui |
//! | ocrs | `onnx::ocrs_engine` (fonction `ocrs`) | toutes, wasm compris | — | repli léger (ASCII) | — |
//! | MyScript iink | `crate::commercial` | emplacement seulement | — | — | — |
//!
//! Linux n'a pas d'API système de reconnaissance d'écriture : modèle ouvert. Android : ML Kit
//! Digital Ink Recognition (Google, en ligne, gratuit mais **propriétaire**, par JNI) ou le
//! modèle ouvert ; voir le README.

#[cfg(feature = "onnx")]
pub mod onnx;

#[cfg(all(feature = "vision", any(target_os = "macos", target_os = "ios")))]
pub mod vision;

#[cfg(all(feature = "windows-ink", windows))]
pub mod windows_ink;

/// Moteur d'OCR par défaut : **Vision** sur Apple (fonction `vision`) ; sinon **PP-OCRv5**
/// (détection mobile + reconnaissance latine et cyrillique, 18 Mo) ; à défaut de ses modèles,
/// **ocrs** (fonction `ocrs`, ASCII seulement). `None` si rien n'est disponible.
pub fn default_ocr(#[allow(unused_variables)] open: Option<ModelOpener<'_>>) -> Option<Box<dyn crate::ocr::OcrEngine>> {
    #[cfg(all(feature = "vision", any(target_os = "macos", target_os = "ios")))]
    {
        return Some(Box::new(vision::VisionOcr));
    }
    #[allow(unreachable_code)]
    {
        #[cfg(feature = "onnx")]
        if let Some(open) = open {
            let (det, lat, sl) = (open(PPOCR_DET), open(PPOCR_LATIN), open(PPOCR_ESLAV));
            let mut recs: Vec<(&str, &dyn onnx::ModelSource)> = vec![("latin", lat.as_source())];
            if sl.as_source().read("rec.onnx").is_ok() {
                recs.push(("eslav", sl.as_source()));
            }
            if let Ok(mut e) = onnx::PaddleOcr::load(det.as_source(), &recs) {
                // Pages tournées : classifieur s'il est installé, sinon essais.
                e.orientation = onnx::PaddleOrientation::load(open(PPOCR_ORI).as_source()).ok();
                return Some(Box::new(e));
            }
            #[cfg(feature = "ocrs")]
            if let Ok(e) = onnx::OcrsEngine::load(open("ocrs").as_source()) {
                return Some(Box::new(e));
            }
        }
        None
    }
}

/// Ouvre la source d'un modèle d'après son chemin relatif dans le dossier des modèles
/// (`ppocrv5/detection/v3`, `ocrs`…) : dossier local en natif, octets fournis par la coquille
/// sur le Web.
pub type ModelOpener<'a> = &'a dyn Fn(&str) -> Box<dyn DynSource>;

/// Chemins relatifs des modèles PP-OCRv5 dans le dossier des modèles (`fetch-models.sh`).
pub const PPOCR_DET: &str = "ppocrv5/detection/v5-mobile";
/// Reconnaissance latine (32 langues dont fr, de, pl, tr).
pub const PPOCR_LATIN: &str = "ppocrv5/languages/latin";
/// Classifieur d'orientation de page (0°, 90°, 180°, 270°), facultatif.
pub const PPOCR_ORI: &str = "ppocrv5/preprocessing/doc-orientation";
/// Reconnaissance cyrillique (ru, uk…).
pub const PPOCR_ESLAV: &str = "ppocrv5/languages/eslav";

/// Source de modèle sans dépendre de la fonction `onnx` dans la signature.
pub trait DynSource {
    #[cfg(feature = "onnx")]
    fn as_source(&self) -> &dyn onnx::ModelSource;
}

#[cfg(feature = "onnx")]
impl<T: onnx::ModelSource> DynSource for T {
    fn as_source(&self) -> &dyn onnx::ModelSource {
        self
    }
}
