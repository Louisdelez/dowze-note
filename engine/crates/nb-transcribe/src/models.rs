//! Catalogue des modèles whisper (format ggml de whisper.cpp) et emplacement dans le cache.
//!
//! Les modèles ne sont **jamais** dans le dépôt : ils sont téléchargés au premier usage dans le
//! dossier de cache de l'app ([`crate::download`]), puis vérifiés par SHA-256. Les adresses
//! visent une révision figée du dépôt `ggerganov/whisper.cpp` de Hugging Face ; les empreintes
//! et tailles sont celles des pointeurs Git LFS de cette révision.
//!
//! Licence des poids : MIT (OpenAI, modèles Whisper ; conversion ggml par le projet whisper.cpp,
//! MIT).

/// Révision figée du dépôt de modèles (29 octobre 2024).
pub const MODEL_REVISION: &str = "5359861c739e955e79d9a303bcbc70fb988958b1";
/// Dépôt.
pub const MODEL_REPO: &str = "https://huggingface.co/ggerganov/whisper.cpp";

/// Modèle téléchargeable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelInfo {
    /// Identifiant (réglage, nom affiché court) : `tiny`, `base`, `small-q5_1`…
    pub id: &'static str,
    /// Nom du fichier.
    pub file: &'static str,
    /// Taille exacte en octets.
    pub size: u64,
    /// SHA-256 (hexadécimal minuscule).
    pub sha256: &'static str,
    /// Multilingue (sinon : anglais seulement, `*.en`).
    pub multilingual: bool,
    /// Rang de qualité (1 = le plus rapide, 5 = le meilleur).
    pub tier: u8,
}

impl ModelInfo {
    /// Adresse de téléchargement (révision figée).
    pub fn url(&self) -> String {
        format!("{MODEL_REPO}/resolve/{MODEL_REVISION}/{}", self.file)
    }

    /// Taille en Mo (affichage).
    pub fn size_mb(&self) -> u32 {
        (self.size / 1_000_000) as u32
    }
}

macro_rules! models {
    ($($id:literal $size:literal $sha:literal $multi:literal $tier:literal),* $(,)?) => {
        /// Modèles connus, du plus léger au plus lourd.
        pub const MODELS: &[ModelInfo] = &[$(ModelInfo { id: $id, file: concat!("ggml-", $id, ".bin"), size: $size, sha256: $sha, multilingual: $multi, tier: $tier }),*];
    };
}

models! {
    "tiny-q5_1" 32_152_673 "818710568da3ca15689e31a743197b520007872ff9576237bda97bd1b469c3d7" true 1,
    "tiny" 77_691_713 "be07e048e1e599ad46341c8d2a135645097a538221678b7acdd1b1919c6e1b21" true 1,
    "tiny.en" 77_704_715 "921e4cf8686fdd993dcd081a5da5b6c365bfde1162e72b08d75ac75289920b1f" false 1,
    "base-q5_1" 59_707_625 "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898" true 2,
    "base-q8_0" 81_768_585 "c577b9a86e7e048a0b7eada054f4dd79a56bbfa911fbdacf900ac5b567cbb7d9" true 2,
    "base" 147_951_465 "60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe" true 2,
    "base.en" 147_964_211 "a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002" false 2,
    "small-q5_1" 190_085_487 "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb" true 3,
    "small-q8_0" 264_464_607 "49c8fb02b65e6049d5fa6c04f81f53b867b5ec9540406812c643f177317f779f" true 3,
    "small" 487_601_967 "1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b" true 3,
    "small.en" 487_614_201 "c6138d6d58ecc8322097e0f987c32f1be8bb0a18532a3f88f734d1bbf9c41e5d" false 3,
    "medium-q5_0" 539_212_467 "19fea4b380c3a618ec4723c3eef2eb785ffba0d0538cf43f8f235e7b3b34220f" true 4,
    "medium" 1_533_763_059 "6c14d5adee5f86394037b4e4e8b59f1673b6cee10e3cf0b11bbdbee79c156208" true 4,
    "large-v3-turbo-q5_0" 574_041_195 "394221709cd5ad1f40c46e6031ca61bce88931e6e088c188294c6d5a55ffa7e2" true 5,
    "large-v3-turbo-q8_0" 874_188_075 "317eb69c11673c9de1e1f0d459b253999804ec71ac4c23c17ecf5fbe24e259a1" true 5,
    "large-v3-turbo" 1_624_555_275 "1fc70f774d38eb169993ac391eea357ef47c88757ef72ee5943879b7e8e2bc69" true 5,
    "large-v3" 3_095_033_483 "64d182b440b98d5203c4f9bd541544d84c605196c4f7b845dfa11fb23594d1e2" true 5,
}

/// Modèle par défaut de la transcription après coup (bon compromis sur un portable).
pub const DEFAULT_BATCH_MODEL: &str = "base";
/// Modèle par défaut de la transcription en direct (doit tenir le temps réel).
pub const DEFAULT_LIVE_MODEL: &str = "base";

/// Modèle d'un identifiant.
pub fn find(id: &str) -> Option<&'static ModelInfo> {
    MODELS.iter().find(|m| m.id == id)
}

/// Modèles proposés dans les réglages (multilingues ; les `.en` restent accessibles par
/// identifiant).
pub fn selectable() -> impl Iterator<Item = &'static ModelInfo> {
    MODELS.iter().filter(|m| m.multilingual)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_consistent() {
        for m in MODELS {
            assert_eq!(m.sha256.len(), 64, "{}", m.id);
            assert!(m.sha256.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
            assert!(m.file.starts_with("ggml-") && m.file.ends_with(".bin"));
            assert_eq!(m.multilingual, !m.id.contains(".en"));
        }
        assert_eq!(find("base").unwrap().url(), format!("{MODEL_REPO}/resolve/{MODEL_REVISION}/ggml-base.bin"));
        assert!(find(DEFAULT_BATCH_MODEL).is_some() && find(DEFAULT_LIVE_MODEL).is_some());
    }
}
