//! Persistance des transcriptions.
//!
//! Le format `.ntb` n'a **pas** d'op pour les transcriptions (36 ops, `format-ntb.md` §6.2) :
//! l'app de référence les garde hors du journal, dans ses tâches `asr` indexées par l'empreinte
//! de l'enregistrement (`etats-ui.md` §4.4) et sur le serveur (`api-serveur.md` §14). Dowze Note fait
//! de même, sans toucher au modèle de note :
//!
//! * **`.ntb`** : une entrée ZIP par audio, `transcripts/<sha512>.json`, rangée dans
//!   `NtbFile::extra` (le lecteur de `nb-ntb` conserve déjà les entrées inconnues ; l'app de
//!   référence les ignore, `format-ntb.md` §1.1 « autres ») ;
//! * **bibliothèque locale** : réglage `transcript/<sha512>` de `nb-store` (même mécanisme que
//!   les documents de recherche `search/doc/<uuid>`).
//!
//! La clé est l'asset audio, pas l'entité enregistrement : une scission (deux enregistrements,
//! un asset) partage la transcription ; la vue la filtre par `Segmentation`.

use std::collections::BTreeMap;

use nb_model::ids::AssetHash;

use crate::transcript::Transcript;

/// Préfixe des entrées `.ntb`.
pub const NTB_PREFIX: &str = "transcripts/";
/// Préfixe des réglages `nb-store`.
pub const SETTING_PREFIX: &str = "transcript/";

/// Empreinte d'asset en hexadécimal minuscule (128 caractères), comme les noms d'assets du
/// `.ntb`.
pub fn hash_key(h: &AssetHash) -> String {
    h.to_string().to_ascii_lowercase()
}

/// Nom de l'entrée `.ntb`.
pub fn ntb_entry(key: &str) -> String {
    format!("{NTB_PREFIX}{}.json", key.to_ascii_lowercase())
}

/// Clé du réglage `nb-store`.
pub fn setting_key(key: &str) -> String {
    format!("{SETTING_PREFIX}{}", key.to_ascii_lowercase())
}

/// Ajoute (ou remplace) les transcriptions dans un `.ntb` en préparation. Seules celles dont
/// l'audio est un asset du fichier sont écrites.
pub fn attach_to_ntb<'a>(file: &mut nb_ntb::NtbFile, transcripts: impl IntoIterator<Item = &'a Transcript>) -> usize {
    let assets: Vec<String> = file.assets.keys().map(hash_key).collect();
    let mut n = 0;
    for t in transcripts {
        let key = t.audio_sha512.to_ascii_lowercase();
        if assets.contains(&key) {
            file.extra.insert(ntb_entry(&key), t.to_json());
            n += 1;
        }
    }
    n
}

/// Transcriptions d'un `.ntb` lu (entrées illisibles ignorées), par empreinte d'audio.
pub fn from_ntb(file: &nb_ntb::NtbFile) -> BTreeMap<String, Transcript> {
    let mut out = BTreeMap::new();
    for (name, bytes) in &file.extra {
        let Some(stem) = name.strip_prefix(NTB_PREFIX).and_then(|s| s.strip_suffix(".json")) else { continue };
        if let Ok(t) = Transcript::from_json(bytes) {
            if t.audio_sha512.eq_ignore_ascii_case(stem) {
                out.insert(stem.to_ascii_lowercase(), t);
            }
        }
    }
    out
}

/// Retire les transcriptions des entrées supplémentaires (pour une réécriture sans elles).
pub fn strip_from_ntb(file: &mut nb_ntb::NtbFile) {
    file.extra.retain(|k, _| !k.starts_with(NTB_PREFIX));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcript::{Producer, Segment, Word};

    #[test]
    fn ntb_roundtrip_keeps_transcripts() {
        let header = nb_ntb::codec::BundleHeader::default();
        let mut f = nb_ntb::NtbFile::new(header, Vec::new());
        let audio = b"OggS fake audio".to_vec();
        let h = f.add_asset(audio);
        let key = hash_key(&h);
        let mut t = Transcript::new(&key, Producer { engine: "whisper.cpp".into(), model: "base".into() }, 1);
        t.language = "fr".into();
        t.segments.push(Segment::from_words(vec![Word { text: "Bonjour".into(), start_ms: 10, end_ms: 400, p: 0.9 }], true).unwrap());
        let orphan = Transcript::new(&"0".repeat(128), t.producer.clone(), 1);
        assert_eq!(attach_to_ntb(&mut f, [&t, &orphan]), 1);
        let bytes = nb_ntb::write(&f).unwrap();
        let back = nb_ntb::read(&bytes).unwrap();
        let got = from_ntb(&back);
        assert_eq!(got.len(), 1);
        assert_eq!(got[&key], t);
        // Réécriture d'un fichier relu : l'entrée survit.
        let again = nb_ntb::read(&nb_ntb::write(&back).unwrap()).unwrap();
        assert_eq!(from_ntb(&again)[&key], t);
        assert_eq!(ntb_entry(&key).len(), "transcripts/".len() + 128 + 5);
    }
}
