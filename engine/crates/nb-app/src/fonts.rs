//! Polices chargées à l'exécution (Web, construction sans `embedded-fonts`).
//!
//! Déroulé côté coquille :
//!
//! 1. au démarrage, télécharger le paquet `latin` (2 fichiers, ≈ 245 Ko gzip) et appeler
//!    [`register_pack`] pour chaque fichier ; en attendant, le texte s'affiche avec le repli
//!    minimal inclus (Inter instancié, ASCII + Latin-1) ;
//! 2. à l'ouverture d'une note, [`missing_packs_for_note`] dit quels paquets charger
//!    (`mono`, `extended`, `arabic`, `hebrew`, `math`) et [`external_scripts_for_note`] quelles
//!    écritures demandent une police externe (CJK, émojis… → [`register_fallback`]) ;
//! 3. après chaque enregistrement, demander une image : `CanvasView::sync` voit la nouvelle
//!    [`generation`], refait la couche texte et les étiquettes de graphes et invalide toutes les
//!    tuiles de nb-render ;
//! 4. avant un export PDF, vérifier [`fonts_ready`] (sinon `PdfService::export` refuse).
//!
//! Avec `embedded-fonts`, tout est déjà prêt : [`fonts_ready`] vaut vrai et
//! [`missing_packs_for_note`] renvoie une liste vide.

use nb_model::entities::EntityBody;
use nb_model::state::NoteState;
use nb_model::text::ListKind;
use nb_model::values::BlockKind;

pub use nb_text::fonts::{FontPack, FontRegistration};

/// Enregistre un fichier d'un paquet (`id` : `"latin"`, `"extended"`, `"mono"`, `"arabic"`,
/// `"hebrew"`, `"math"`) ; renvoie la nouvelle génération.
pub fn register_pack(id: &str, bytes: Vec<u8>) -> Result<u64, String> {
    let pack = FontPack::from_id(id).ok_or_else(|| format!("paquet de polices inconnu : {id}"))?;
    let r = nb_text::fonts::register_pack_font(pack, bytes);
    if r.ok() {
        Ok(r.generation)
    } else {
        Err(format!("police illisible (paquet {id})"))
    }
}

/// Enregistre une police de repli pour des écritures ISO 15924 (ex. `["Hani", "Hira", "Kana"]`,
/// `["Hang"]`, `["Zsye"]` pour les émojis) ; renvoie la nouvelle génération.
pub fn register_fallback(bytes: Vec<u8>, scripts: &[&str]) -> Result<u64, String> {
    let r = nb_text::fonts::register_fallback_font(bytes, scripts);
    if r.ok() {
        Ok(r.generation)
    } else {
        Err("police illisible".into())
    }
}

/// Génération des polices (change à chaque enregistrement).
pub fn generation() -> u64 {
    nb_text::fonts::fonts_generation()
}

/// Vrai quand le paquet `latin` est disponible (toujours avec `embedded-fonts`).
pub fn fonts_ready() -> bool {
    nb_text::fonts::fonts_ready()
}

/// Vrai si le paquet est disponible.
pub fn pack_ready(id: &str) -> bool {
    FontPack::from_id(id).is_some_and(nb_text::fonts::pack_ready)
}

/// Manifeste JSON des paquets (fichiers relatifs à `engine/crates/nb-text/fonts/`).
pub fn manifest() -> String {
    nb_text::fonts::web_pack_manifest()
}

fn note_text(state: &NoteState) -> (String, bool, bool) {
    let mut text = String::new();
    let mut code = false;
    for t in state.texts.values() {
        if t.is_empty() {
            continue;
        }
        text.push_str(&t.plain_text());
        text.push('\n');
        if !code {
            code = t.paragraphs().iter().any(|p| p.style.list == ListKind::CodeBlock || p.runs.iter().any(|r| r.style.code));
        }
    }
    let mut math = false;
    for e in state.live_entities() {
        if let EntityBody::Block(b) = &e.body {
            if b.state.kind.value == BlockKind::Math {
                math = true;
                if let Some(l) = &b.state.math_latex.value {
                    text.push_str(l);
                }
            }
        }
    }
    text.push_str(&state.metadata.title.value);
    (text, code, math)
}

/// Paquets à charger pour afficher une note (identifiants, dans l'ordre conseillé).
pub fn missing_packs_for_note(state: &NoteState) -> Vec<&'static str> {
    let (text, code, math) = note_text(state);
    let mut packs = nb_text::fonts::missing_packs(&text, code);
    if math && cfg!(feature = "math") && !nb_text::fonts::pack_ready(FontPack::Math) && !packs.contains(&FontPack::Math) {
        packs.push(FontPack::Math);
    }
    if !nb_text::fonts::pack_ready(FontPack::Latin) && !packs.contains(&FontPack::Latin) {
        packs.insert(0, FontPack::Latin);
    }
    packs.into_iter().map(FontPack::id).collect()
}

/// Écritures d'une note qu'aucun paquet ne couvre (ISO 15924 : `Hani`, `Hira`, `Kana`, `Hang`,
/// `Thai`, `Zsye`…) : polices externes à enregistrer avec [`register_fallback`].
pub fn external_scripts_for_note(state: &NoteState) -> Vec<&'static str> {
    nb_text::fonts::external_scripts(&note_text(state).0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_in_both_modes() {
        let mut note = nb_model::note::Note::new(Default::default(), nb_model::ids::SiteId(1));
        note.append_page();
        note.insert_text(nb_model::op::BODY_TEXT, 0, "Привет 中文");
        let missing = missing_packs_for_note(note.state());
        assert_eq!(external_scripts_for_note(note.state()), vec!["Hani"]);
        if crate::features::EMBEDDED_FONTS {
            assert!(fonts_ready() && missing.is_empty());
        } else {
            assert!(missing.contains(&"latin") && missing.contains(&"extended"));
        }
        assert!(register_pack("inconnu", vec![]).is_err());
        assert!(register_fallback(vec![0; 8], &["Hani"]).is_err());
        assert!(manifest().contains("extended"));
    }
}
