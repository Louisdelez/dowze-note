#![cfg(feature = "learn")]
//! Changement de langue : les textes produits par le cœur (erreurs de Learn, messages de
//! l'éditeur) suivent la langue courante. Binaire de test à part : la langue est globale au
//! processus et les tests unitaires comparent des textes français.

use nb_app::commands::{EditCommand, EditReply};
use nb_app::learn::LearnError;
use nb_app::EditorController;

fn sample_error(ed: &mut EditorController) -> String {
    match ed.apply(EditCommand::UpdateEstimated { estimation: 7, pressure: Some(1.0), altitude: None, azimuth: None }, 0.0) {
        EditReply::Error { message } => message,
        other => panic!("{other:?}"),
    }
}

#[test]
fn switching_to_english_changes_core_texts() {
    let mut ed = EditorController::blank(nb_model::ids::SiteId(3));
    assert_eq!(nb_app::i18n::locale(), "fr");
    assert_eq!(LearnError::from_code("transcript_missing", &serde_json::Value::Null).title, "Aucune transcription");
    assert_eq!(sample_error(&mut ed), "Cet échantillon n'appartient pas au trait en cours.");
    assert_eq!(nb_app::learn::report_reason_label("privacy"), "Atteinte à la vie privée");

    assert_eq!(nb_app::i18n::set_locale("en-GB"), "en");
    assert_eq!(LearnError::from_code("transcript_missing", &serde_json::Value::Null).title, "No transcript");
    assert!(LearnError::from_code("input_too_short", &serde_json::Value::Null).detail.contains("250"));
    assert_eq!(sample_error(&mut ed), "This sample isn't part of the current stroke.");
    assert_eq!(nb_app::learn::report_reason_label("privacy"), "Privacy violation");

    nb_app::i18n::set_locale("fr");
    assert_eq!(LearnError::from_code("transcript_missing", &serde_json::Value::Null).title, "Aucune transcription");
}
