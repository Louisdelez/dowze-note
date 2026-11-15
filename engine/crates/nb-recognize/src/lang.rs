//! Les 23 langues de reconnaissance (inventaire §11) et leurs codes par moteur.

use serde::{Deserialize, Serialize};

/// Écriture d'une langue (choix du modèle, découpage en mots).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Script {
    Latin,
    Cyrillic,
    Han,
    Japanese,
    Hangul,
    Thai,
}

impl Script {
    /// Les mots sont-ils séparés par des espaces ? (chinois, japonais, thaï : non).
    pub fn spaces_between_words(self) -> bool {
        !matches!(self, Script::Han | Script::Japanese | Script::Thai)
    }
}

/// Langue de reconnaissance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Language {
    /// Étiquette BCP 47 (`fr`, `zh-Hans`…).
    pub tag: &'static str,
    /// Nom en français.
    pub name: &'static str,
    pub script: Script,
    /// Code Apple Vision (`VNRecognizeTextRequest.recognitionLanguages`).
    pub apple: &'static str,
    /// Nom de culture Windows (recognizer `InkRecognizer.Name` contient la langue).
    pub windows: &'static str,
}

macro_rules! langs {
    ($($tag:literal, $name:literal, $script:ident, $apple:literal, $win:literal;)*) => {
        /// Les 23 langues, dans l'ordre de l'inventaire.
        pub const LANGUAGES: &[Language] = &[$(Language { tag: $tag, name: $name, script: Script::$script, apple: $apple, windows: $win }),*];
    };
}

langs! {
    "en", "anglais", Latin, "en-US", "en-US";
    "da", "danois", Latin, "da-DK", "da-DK";
    "nl", "néerlandais", Latin, "nl-NL", "nl-NL";
    "fil", "filipino", Latin, "fil-PH", "fil-PH";
    "fr", "français", Latin, "fr-FR", "fr-FR";
    "de", "allemand", Latin, "de-DE", "de-DE";
    "id", "indonésien", Latin, "id-ID", "id-ID";
    "it", "italien", Latin, "it-IT", "it-IT";
    "ja", "japonais", Japanese, "ja-JP", "ja-JP";
    "ko", "coréen", Hangul, "ko-KR", "ko-KR";
    "ms", "malais", Latin, "ms-MY", "ms-MY";
    "nb", "norvégien bokmål", Latin, "no-NO", "nb-NO";
    "pl", "polonais", Latin, "pl-PL", "pl-PL";
    "pt", "portugais", Latin, "pt-BR", "pt-BR";
    "ru", "russe", Cyrillic, "ru-RU", "ru-RU";
    "zh-Hans", "chinois simplifié", Han, "zh-Hans", "zh-CN";
    "es", "espagnol", Latin, "es-ES", "es-ES";
    "sv", "suédois", Latin, "sv-SE", "sv-SE";
    "th", "thaï", Thai, "th-TH", "th-TH";
    "zh-Hant", "chinois traditionnel", Han, "zh-Hant", "zh-TW";
    "tr", "turc", Latin, "tr-TR", "tr-TR";
    "uk", "ukrainien", Cyrillic, "uk-UA", "uk-UA";
    "vi", "vietnamien", Latin, "vi-VT", "vi-VN";
}

impl Language {
    /// Langue par étiquette BCP 47 (insensible à la casse, sous-étiquette de région ignorée :
    /// `fr-CA` → français, `zh-CN` → chinois simplifié, `zh-TW` → traditionnel, `no` → bokmål).
    pub fn from_tag(tag: &str) -> Option<Language> {
        let t = tag.trim().replace('_', "-").to_ascii_lowercase();
        let alias = match t.as_str() {
            "zh" | "zh-cn" | "zh-sg" | "zh-hans-cn" => "zh-hans",
            "zh-tw" | "zh-hk" | "zh-mo" | "zh-hant-tw" => "zh-hant",
            "no" | "nn" | "nb-no" | "no-no" => "nb",
            "tl" | "fil-ph" => "fil",
            "in" => "id",
            _ => t.as_str(),
        };
        if let Some(l) = LANGUAGES.iter().find(|l| l.tag.eq_ignore_ascii_case(alias)) {
            return Some(*l);
        }
        let primary = alias.split('-').next().unwrap_or("");
        if primary == "zh" {
            return None;
        }
        LANGUAGES.iter().find(|l| l.tag.eq_ignore_ascii_case(primary)).copied()
    }

    /// Anglais (défaut quand la langue de l'appareil n'est pas prise en charge).
    pub fn english() -> Language {
        LANGUAGES[0]
    }
}

/// Langue par défaut à partir des langues préférées de l'appareil (« langue de l'appareil par
/// défaut », inventaire §11) ; anglais sinon.
pub fn default_language(preferred: &[&str]) -> Language {
    preferred.iter().find_map(|t| Language::from_tag(t)).unwrap_or_else(Language::english)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twenty_three() {
        assert_eq!(LANGUAGES.len(), 23);
        assert_eq!(Language::from_tag("fr-CA").map(|l| l.tag), Some("fr"));
        assert_eq!(Language::from_tag("zh-TW").map(|l| l.tag), Some("zh-Hant"));
        assert_eq!(Language::from_tag("zh_CN").map(|l| l.tag), Some("zh-Hans"));
        assert_eq!(Language::from_tag("no").map(|l| l.tag), Some("nb"));
        assert_eq!(Language::from_tag("ar"), None);
        assert_eq!(default_language(&["ar-SA", "de-AT"]).tag, "de");
        assert_eq!(default_language(&[]).tag, "en");
    }
}
