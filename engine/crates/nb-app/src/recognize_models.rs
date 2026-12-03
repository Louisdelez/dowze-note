//! Modèles de reconnaissance téléchargés à l'exécution (fonction `recognize`) : jamais
//! embarqués dans l'application ni commités. Catalogue (paquets, fichiers, tailles, empreintes
//! SHA-256 de `nb-recognize/models.sha256`), état d'un dossier de modèles, téléchargement avec
//! progression et annulation (fonction `recognize-download`, natif), et branchement des moteurs
//! sur le [`crate::recognize::RecognitionService`].
//!
//! | Paquet | Usage | Taille | Licence | Origine |
//! |---|---|---|---|---|
//! | `ppocr` | OCR par défaut hors Apple, repli d'écriture (PP-OCRv5 mobile, latin + cyrillique, orientation) | 30 Mo | Apache-2.0 | artefacts Dowze Note (`DOWZE_NOTE_MODELS_BASE`) |
//! | `mfr` | Convertir → LaTeX (Pix2Text MFR 1.5) — **sur demande** | 120 Mo | MIT | Hugging Face, révision figée |
//! | `ocrs` | OCR de repli léger (ASCII) | 12 Mo | MIT / Apache-2.0 | auteur d'ocrs |
//!
//! TrOCR (recherche seulement, poids IAM) n'est **jamais** proposé ici.
//!
//! Sources : `DOWZE_NOTE_MODELS_SRC=<dossier>` copie depuis un dossier local (le `engine/models` de
//! `fetch-models.sh`) ; sinon téléchargement HTTPS (`DOWZE_NOTE_MODELS_BASE` pour les artefacts
//! Dowze Note, dont l'hébergement est à fournir par le propriétaire).

/// Paquet de modèles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelPack {
    /// `ppocr`, `mfr`, `ocrs`.
    pub id: &'static str,
    /// Fichiers : chemin relatif au dossier des modèles, taille exacte (octets).
    pub files: &'static [(&'static str, u64)],
    origin: Origin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Origin {
    DowzeNote,
    Mfr,
    Ocrs,
}

/// Révision figée de `breezedeus/pix2text-mfr-1.5`.
pub const MFR_REVISION: &str = "1cef9f0bdcd6a4c63df7de1311fb0894593340cc";
/// Hébergement provisoire des artefacts Dowze Note (non résolu tant que le propriétaire n'en fournit
/// pas un : `DOWZE_NOTE_MODELS_BASE`, ou `DOWZE_NOTE_MODELS_SRC` pour une copie locale).
pub const DEFAULT_MODELS_BASE: &str = "https://models.dowze-note.invalid/v1";

/// Dossier du paquet MFR (relatif au dossier des modèles).
pub const MFR_DIR: &str = "pix2text-mfr-1.5";

/// Paquets connus.
pub const PACKS: [ModelPack; 3] = [
    ModelPack {
        id: "ppocr",
        files: &[
            ("ppocrv5/detection/v5-mobile/det.onnx", 4_767_934),
            ("ppocrv5/languages/latin/rec.onnx", 8_044_961),
            ("ppocrv5/languages/latin/dict.txt", 2_616),
            ("ppocrv5/languages/eslav/rec.onnx", 7_890_565),
            ("ppocrv5/languages/eslav/dict.txt", 1_663),
            ("ppocrv5/preprocessing/doc-orientation/doc_ori.onnx", 6_787_887),
        ],
        origin: Origin::DowzeNote,
    },
    ModelPack {
        id: "mfr",
        files: &[
            ("pix2text-mfr-1.5/config.json", 1_573),
            ("pix2text-mfr-1.5/generation_config.json", 211),
            ("pix2text-mfr-1.5/preprocessor_config.json", 450),
            ("pix2text-mfr-1.5/tokenizer.json", 113_168),
            ("pix2text-mfr-1.5/encoder_model.onnx", 87_510_770),
            ("pix2text-mfr-1.5/decoder_model.onnx", 32_026_253),
        ],
        origin: Origin::Mfr,
    },
    ModelPack {
        id: "ocrs",
        files: &[("ocrs/text-detection.onnx", 2_499_479), ("ocrs/text-recognition.onnx", 9_713_177)],
        origin: Origin::Ocrs,
    },
];

const MANIFEST: &str = include_str!("../../nb-recognize/models.sha256");

/// Paquet par identifiant.
pub fn pack(id: &str) -> Option<&'static ModelPack> {
    PACKS.iter().find(|p| p.id == id)
}

impl ModelPack {
    /// Taille totale (octets).
    pub fn total(&self) -> u64 {
        self.files.iter().map(|f| f.1).sum()
    }

    /// Taille affichée (Mo, arrondie).
    pub fn size_mb(&self) -> u32 {
        ((self.total() + 500_000) / 1_000_000) as u32
    }

    /// Adresse d'un fichier (`base` : hébergement des artefacts Dowze Note).
    pub fn url(&self, rel: &str, base: &str) -> String {
        match self.origin {
            Origin::DowzeNote => format!("{}/{rel}", base.trim_end_matches('/')),
            Origin::Mfr => format!("https://huggingface.co/breezedeus/pix2text-mfr-1.5/resolve/{MFR_REVISION}/{}", rel.trim_start_matches("pix2text-mfr-1.5/")),
            Origin::Ocrs => format!("https://ocrs-models.s3-accelerate.amazonaws.com/{}", rel.trim_start_matches("ocrs/")),
        }
    }
}

/// Empreinte SHA-256 attendue d'un fichier (hexadécimal minuscule).
pub fn sha256_of(rel: &str) -> Option<&'static str> {
    MANIFEST.lines().find_map(|l| {
        let (h, p) = l.split_once("  ")?;
        (p.trim() == rel).then_some(h.trim())
    })
}

/// État d'un paquet dans le dossier des modèles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PackStatus {
    /// Tous les fichiers présents et vérifiés.
    pub ready: bool,
    /// Octets déjà présents (fichiers complets ou partiels).
    pub have: u64,
    pub total: u64,
}

/// Vue d'un paquet (réglages, dialogue de téléchargement).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ModelPackView {
    pub id: String,
    pub size_mb: u32,
    /// 0 absent, 1 téléchargement, 2 prêt, 3 échec.
    pub state: u8,
    /// Progression 0..1.
    pub fraction: f32,
    pub error: String,
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use std::path::{Path, PathBuf};

    /// Dossier des modèles de l'application (cache).
    #[derive(Clone, Debug)]
    pub struct ModelStore {
        pub dir: PathBuf,
    }

    impl ModelStore {
        pub fn new(dir: impl Into<PathBuf>) -> Self {
            ModelStore { dir: dir.into() }
        }

        pub fn path(&self, rel: &str) -> PathBuf {
            self.dir.join(rel)
        }

        /// Marqueur « empreinte vérifiée » d'un fichier.
        fn marker(&self, rel: &str) -> PathBuf {
            self.dir.join(format!("{rel}.ok"))
        }

        /// Fichier présent, de la bonne taille et vérifié.
        pub fn file_ready(&self, rel: &str, size: u64) -> bool {
            std::fs::metadata(self.path(rel)).is_ok_and(|m| m.len() == size) && self.marker(rel).exists()
        }

        pub fn status(&self, p: &ModelPack) -> PackStatus {
            let mut s = PackStatus { ready: true, have: 0, total: p.total() };
            for (rel, size) in p.files {
                if self.file_ready(rel, *size) {
                    s.have += size;
                } else {
                    s.ready = false;
                    s.have += std::fs::metadata(self.dir.join(format!("{rel}.part"))).map(|m| m.len().min(*size)).unwrap_or(0);
                }
            }
            s
        }

        pub fn ready(&self, id: &str) -> bool {
            pack(id).is_some_and(|p| self.status(p).ready)
        }

        /// Supprime un paquet.
        pub fn remove(&self, p: &ModelPack) {
            for (rel, _) in p.files {
                for f in [self.path(rel), self.marker(rel), self.dir.join(format!("{rel}.part"))] {
                    let _ = std::fs::remove_file(f);
                }
            }
        }

        /// Copie un fichier depuis un dossier local (`DOWZE_NOTE_MODELS_SRC`) et le vérifie.
        pub fn adopt(&self, rel: &str, src: &Path) -> Result<(), String> {
            let bytes = std::fs::read(src.join(rel)).map_err(|e| format!("{rel} : {e}"))?;
            self.store_verified(rel, &bytes)
        }

        /// Écrit un fichier complet après vérification de l'empreinte.
        pub fn store_verified(&self, rel: &str, bytes: &[u8]) -> Result<(), String> {
            #[cfg(feature = "recognize-download")]
            {
                use sha2::Digest;
                let got = hex(&sha2::Sha256::digest(bytes));
                if sha256_of(rel).is_some_and(|w| w != got) {
                    return Err(crate::i18n::t_args("recognize-model-checksum", &[("file", rel.into())]));
                }
            }
            let p = self.path(rel);
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            std::fs::write(&p, bytes).map_err(|e| e.to_string())?;
            std::fs::write(self.marker(rel), sha256_of(rel).unwrap_or("")).map_err(|e| e.to_string())
        }
    }

    #[cfg(feature = "recognize-download")]
    pub(super) fn hex(b: &[u8]) -> String {
        b.iter().map(|x| format!("{x:02x}")).collect()
    }

    // ------------------------------------------------------------ téléchargement

    #[cfg(feature = "recognize-download")]
    pub use dl::*;

    #[cfg(feature = "recognize-download")]
    mod dl {
        use super::*;
        use std::collections::BTreeMap;
        use std::io::{Read, Write};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{Arc, Mutex};

        #[derive(Default)]
        struct Shared {
            received: u64,
            total: u64,
            done: Option<Result<(), String>>,
        }

        struct Job {
            shared: Arc<Mutex<Shared>>,
            cancel: Arc<AtomicBool>,
        }

        /// Téléchargements en cours (un fil par paquet).
        #[derive(Default)]
        pub struct ModelDownloads {
            jobs: BTreeMap<String, Job>,
            failed: BTreeMap<String, String>,
        }

        /// Fin d'un téléchargement.
        #[derive(Clone, Debug, PartialEq)]
        pub struct DownloadDone {
            pub pack: String,
            pub result: Result<(), String>,
        }

        impl ModelDownloads {
            /// Lance le téléchargement d'un paquet (sans effet s'il est déjà en cours). `src` :
            /// dossier local à copier (`DOWZE_NOTE_MODELS_SRC`), `base` : hébergement des artefacts Dowze Note.
            pub fn start(&mut self, store: &ModelStore, id: &str, src: Option<PathBuf>, base: String) -> bool {
                let Some(p) = pack(id) else { return false };
                if self.jobs.contains_key(id) {
                    return true;
                }
                self.failed.remove(id);
                let shared = Arc::new(Mutex::new(Shared { total: p.total(), ..Default::default() }));
                let cancel = Arc::new(AtomicBool::new(false));
                let (sh, ca, st) = (shared.clone(), cancel.clone(), store.clone());
                std::thread::Builder::new()
                    .name(format!("dowze-note-modele-{id}"))
                    .spawn(move || {
                        let r = fetch_pack(&st, p, src.as_deref(), &base, &sh, &ca);
                        lock(&sh).done = Some(r);
                    })
                    .map(|_| ())
                    .ok();
                self.jobs.insert(id.into(), Job { shared, cancel });
                true
            }

            pub fn cancel(&mut self, id: &str) {
                if let Some(j) = self.jobs.get(id) {
                    j.cancel.store(true, Ordering::Relaxed);
                }
            }

            pub fn busy(&self, id: &str) -> bool {
                self.jobs.contains_key(id)
            }

            /// Progression (octets reçus, total) d'un paquet en cours.
            pub fn progress(&self, id: &str) -> Option<(u64, u64)> {
                self.jobs.get(id).map(|j| {
                    let s = lock(&j.shared);
                    (s.received, s.total)
                })
            }

            /// Dernière erreur d'un paquet.
            pub fn error(&self, id: &str) -> Option<&str> {
                self.failed.get(id).map(String::as_str)
            }

            /// Téléchargements terminés depuis le dernier appel.
            pub fn poll(&mut self) -> Vec<DownloadDone> {
                let finished: Vec<String> = self.jobs.iter().filter(|(_, j)| lock(&j.shared).done.is_some()).map(|(k, _)| k.clone()).collect();
                let mut out = Vec::new();
                for id in finished {
                    if let Some(j) = self.jobs.remove(&id) {
                        let r = lock(&j.shared).done.take().unwrap_or(Ok(()));
                        if let Err(e) = &r {
                            self.failed.insert(id.clone(), e.clone());
                        }
                        out.push(DownloadDone { pack: id, result: r });
                    }
                }
                out
            }

            /// Vue d'un paquet.
            pub fn view(&self, store: &ModelStore, p: &ModelPack) -> ModelPackView {
                let st = store.status(p);
                let mut v = ModelPackView { id: p.id.into(), size_mb: p.size_mb(), ..Default::default() };
                if let Some((r, t)) = self.progress(p.id) {
                    v.state = 1;
                    v.fraction = if t == 0 { 0.0 } else { r as f32 / t as f32 };
                } else if st.ready {
                    v.state = 2;
                    v.fraction = 1.0;
                } else if let Some(e) = self.error(p.id) {
                    v.state = 3;
                    v.error = e.into();
                    v.fraction = if st.total == 0 { 0.0 } else { st.have as f32 / st.total as f32 };
                }
                v
            }
        }

        fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
            m.lock().unwrap_or_else(|e| e.into_inner())
        }

        fn fetch_pack(store: &ModelStore, p: &ModelPack, src: Option<&Path>, base: &str, sh: &Mutex<Shared>, cancel: &AtomicBool) -> Result<(), String> {
            let mut done = 0u64;
            for (rel, size) in p.files {
                if cancel.load(Ordering::Relaxed) {
                    return Err("annulé".into());
                }
                if !store.file_ready(rel, *size) {
                    match src {
                        Some(dir) => store.adopt(rel, dir)?,
                        None => fetch_file(store, rel, *size, &p.url(rel, base), done, sh, cancel)?,
                    }
                }
                done += size;
                lock(sh).received = done;
            }
            Ok(())
        }

        /// Télécharge un fichier avec reprise (`.part`) et vérification SHA-256.
        fn fetch_file(store: &ModelStore, rel: &str, size: u64, url: &str, before: u64, sh: &Mutex<Shared>, cancel: &AtomicBool) -> Result<(), String> {
            use sha2::Digest;
            let part = store.dir.join(format!("{rel}.part"));
            if let Some(d) = part.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            let mut have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
            if have > size {
                let _ = std::fs::remove_file(&part);
                have = 0;
            }
            if have < size {
                let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
                let mut req = agent.get(url).header("User-Agent", "dowze-note");
                if have > 0 {
                    req = req.header("Range", format!("bytes={have}-"));
                }
                let resp = req.call().map_err(|e| format!("{url} : {e}"))?;
                let append = match resp.status().as_u16() {
                    206 => true,
                    200 => false,
                    s => return Err(format!("{url} : HTTP {s}")),
                };
                if !append {
                    have = 0;
                }
                let mut out = if append { std::fs::OpenOptions::new().append(true).create(true).open(&part) } else { std::fs::File::create(&part) }.map_err(|e| e.to_string())?;
                let mut body = resp.into_body().into_reader();
                let mut buf = vec![0u8; 256 * 1024];
                loop {
                    if cancel.load(Ordering::Relaxed) {
                        return Err("annulé".into());
                    }
                    let n = body.read(&mut buf).map_err(|e| e.to_string())?;
                    if n == 0 {
                        break;
                    }
                    if have + n as u64 > size {
                        drop(out);
                        let _ = std::fs::remove_file(&part);
                        return Err(crate::i18n::t_args("recognize-model-too-long", &[("file", rel.into())]));
                    }
                    out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
                    have += n as u64;
                    lock(sh).received = before + have;
                }
            }
            if have != size {
                return Err(crate::i18n::t_args("recognize-model-incomplete", &[("file", rel.into()), ("have", crate::i18n::Arg::Num(have as f64)), ("size", crate::i18n::Arg::Num(size as f64))]));
            }
            let bytes = std::fs::read(&part).map_err(|e| e.to_string())?;
            let got = hex(&sha2::Sha256::digest(&bytes));
            if sha256_of(rel).is_some_and(|w| w != got) {
                let _ = std::fs::remove_file(&part);
                return Err(crate::i18n::t_args("recognize-model-checksum", &[("file", rel.into())]));
            }
            std::fs::rename(&part, store.path(rel)).map_err(|e| e.to_string())?;
            std::fs::write(store.dir.join(format!("{rel}.ok")), got).map_err(|e| e.to_string())
        }
    }

    // ------------------------------------------------------------- moteurs

    /// Moteurs à brancher (construits dans le fil qui les utilise : ils ne sont pas `Send`).
    #[derive(Default)]
    pub struct Backends {
        pub handwriting: Option<Box<dyn nb_recognize::recognizer::HandwritingRecognizer>>,
        pub ocr: Option<Box<dyn nb_recognize::ocr::OcrEngine>>,
        pub math: Option<Box<dyn nb_recognize::math::MathRecognizer>>,
    }

    /// Moteurs de la plateforme : **Vision** sur Apple (écriture et OCR, fonction
    /// `recognize-vision`) ; ailleurs **PP-OCRv5** si son paquet est prêt (OCR et repli
    /// d'écriture, fonction `recognize-onnx`). Maths : **Pix2Text MFR** si son paquet est prêt.
    /// TrOCR n'est jamais branché.
    pub fn platform_backends(#[allow(unused_variables)] store: &ModelStore) -> Backends {
        #[allow(unused_mut)]
        let mut b = Backends::default();
        #[cfg(all(feature = "recognize-vision", any(target_os = "macos", target_os = "ios")))]
        {
            b.handwriting = Some(Box::new(nb_recognize::backends::vision::VisionRecognizer::default()));
            b.ocr = nb_recognize::backends::default_ocr(None);
        }
        #[cfg(feature = "recognize-onnx")]
        {
            use nb_recognize::backends::onnx::{DirSource, MfrRecognizer, PaddleHandwriting, PaddleRec};
            if b.ocr.is_none() && store.ready("ppocr") {
                let dir = store.dir.clone();
                let open = move |rel: &str| -> Box<dyn nb_recognize::backends::DynSource> { Box::new(DirSource(dir.join(rel))) };
                b.ocr = nb_recognize::backends::default_ocr(Some(&open));
            }
            if b.handwriting.is_none() && store.ready("ppocr") {
                if let Ok(rec) = PaddleRec::load(&DirSource(store.path(nb_recognize::backends::PPOCR_LATIN)), "latin") {
                    b.handwriting = Some(Box::new(PaddleHandwriting::new(rec)));
                }
            }
            if store.ready("mfr") {
                if let Ok(m) = MfrRecognizer::load(&DirSource(store.path(MFR_DIR))) {
                    b.math = Some(Box::new(m));
                }
            }
        }
        b
    }

    /// Branche des moteurs sur le service.
    pub fn install_backends(svc: &mut crate::recognize::RecognitionService, b: Backends) {
        if let Some(h) = b.handwriting {
            svc.set_backend(h);
        }
        if let Some(o) = b.ocr {
            svc.set_ocr_backend(o);
        }
        if let Some(m) = b.math {
            svc.set_math_backend(m);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_sizes_hashes_and_urls() {
        let mfr = pack("mfr").unwrap();
        assert_eq!(mfr.size_mb(), 120);
        assert!(pack("ppocr").unwrap().size_mb() < 40);
        assert!(pack("trocr-small").is_none(), "TrOCR n'est jamais proposé");
        for p in PACKS {
            for (rel, _) in p.files {
                assert!(sha256_of(rel).is_some_and(|h| h.len() == 64), "empreinte de {rel}");
            }
        }
        assert_eq!(mfr.url("pix2text-mfr-1.5/encoder_model.onnx", DEFAULT_MODELS_BASE), format!("https://huggingface.co/breezedeus/pix2text-mfr-1.5/resolve/{MFR_REVISION}/encoder_model.onnx"));
        assert_eq!(pack("ppocr").unwrap().url("ppocrv5/languages/latin/rec.onnx", "https://h.test/m/"), "https://h.test/m/ppocrv5/languages/latin/rec.onnx");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn store_status_adopt_and_remove() {
        let tmp = std::env::temp_dir().join(format!("dowze-note-models-{}-{}", std::process::id(), crate::now_ms()));
        let src = tmp.join("src");
        let store = ModelStore::new(tmp.join("cache"));
        let p = pack("ocrs").unwrap();
        assert!(!store.status(p).ready);
        // Copie locale d'un faux fichier de la bonne taille : refusée si l'empreinte ne correspond
        // pas (avec la vérification), acceptée sinon.
        std::fs::create_dir_all(src.join("ocrs")).unwrap();
        std::fs::write(src.join("ocrs/text-detection.onnx"), vec![0u8; 2_499_479]).unwrap();
        let r = store.adopt("ocrs/text-detection.onnx", &src);
        if cfg!(feature = "recognize-download") {
            assert!(r.is_err(), "empreinte vérifiée");
        } else {
            assert!(r.is_ok());
            assert_eq!(store.status(p).have, 2_499_479);
        }
        store.remove(p);
        assert_eq!(store.status(p).have, 0);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
