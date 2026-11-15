//! Langues reconnues (les 100 langues de whisper, `large-v3` compris) et détection.
//!
//! Le code est celui de whisper (ISO 639-1 sauf `haw`, `yue`, et `jw` pour le javanais). Le
//! réglage « Langue par défaut » vaut `auto` (détection) ou un de ces codes (écran 41,
//! « AI Customization »).

/// Valeur du réglage pour la détection automatique.
pub const AUTO: &str = "auto";

/// Langue : code whisper, nom anglais (celui de whisper), nom français.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Language {
    /// Code whisper.
    pub code: &'static str,
    /// Nom anglais.
    pub english: &'static str,
    /// Nom affiché (français).
    pub name: &'static str,
}

macro_rules! langs {
    ($($c:literal $e:literal $f:literal),* $(,)?) => {
        /// Les 100 langues, dans l'ordre des identifiants de whisper.
        pub const LANGUAGES: &[Language] = &[$(Language { code: $c, english: $e, name: $f }),*];
    };
}

langs! {
    "en" "english" "anglais", "zh" "chinese" "chinois", "de" "german" "allemand", "es" "spanish" "espagnol",
    "ru" "russian" "russe", "ko" "korean" "coréen", "fr" "french" "français", "ja" "japanese" "japonais",
    "pt" "portuguese" "portugais", "tr" "turkish" "turc", "pl" "polish" "polonais", "ca" "catalan" "catalan",
    "nl" "dutch" "néerlandais", "ar" "arabic" "arabe", "sv" "swedish" "suédois", "it" "italian" "italien",
    "id" "indonesian" "indonésien", "hi" "hindi" "hindi", "fi" "finnish" "finnois", "vi" "vietnamese" "vietnamien",
    "he" "hebrew" "hébreu", "uk" "ukrainian" "ukrainien", "el" "greek" "grec", "ms" "malay" "malais",
    "cs" "czech" "tchèque", "ro" "romanian" "roumain", "da" "danish" "danois", "hu" "hungarian" "hongrois",
    "ta" "tamil" "tamoul", "no" "norwegian" "norvégien", "th" "thai" "thaï", "ur" "urdu" "ourdou",
    "hr" "croatian" "croate", "bg" "bulgarian" "bulgare", "lt" "lithuanian" "lituanien", "la" "latin" "latin",
    "mi" "maori" "maori", "ml" "malayalam" "malayalam", "cy" "welsh" "gallois", "sk" "slovak" "slovaque",
    "te" "telugu" "télougou", "fa" "persian" "persan", "lv" "latvian" "letton", "bn" "bengali" "bengali",
    "sr" "serbian" "serbe", "az" "azerbaijani" "azerbaïdjanais", "sl" "slovenian" "slovène", "kn" "kannada" "kannada",
    "et" "estonian" "estonien", "mk" "macedonian" "macédonien", "br" "breton" "breton", "eu" "basque" "basque",
    "is" "icelandic" "islandais", "hy" "armenian" "arménien", "ne" "nepali" "népalais", "mn" "mongolian" "mongol",
    "bs" "bosnian" "bosnien", "kk" "kazakh" "kazakh", "sq" "albanian" "albanais", "sw" "swahili" "swahili",
    "gl" "galician" "galicien", "mr" "marathi" "marathi", "pa" "punjabi" "pendjabi", "si" "sinhala" "cingalais",
    "km" "khmer" "khmer", "sn" "shona" "shona", "yo" "yoruba" "yoruba", "so" "somali" "somali",
    "af" "afrikaans" "afrikaans", "oc" "occitan" "occitan", "ka" "georgian" "géorgien", "be" "belarusian" "biélorusse",
    "tg" "tajik" "tadjik", "sd" "sindhi" "sindhi", "gu" "gujarati" "gujarati", "am" "amharic" "amharique",
    "yi" "yiddish" "yiddish", "lo" "lao" "lao", "uz" "uzbek" "ouzbek", "fo" "faroese" "féroïen",
    "ht" "haitian creole" "créole haïtien", "ps" "pashto" "pachto", "tk" "turkmen" "turkmène", "nn" "nynorsk" "nynorsk",
    "mt" "maltese" "maltais", "sa" "sanskrit" "sanskrit", "lb" "luxembourgish" "luxembourgeois", "my" "myanmar" "birman",
    "bo" "tibetan" "tibétain", "tl" "tagalog" "tagalog", "mg" "malagasy" "malgache", "as" "assamese" "assamais",
    "tt" "tatar" "tatar", "haw" "hawaiian" "hawaïen", "ln" "lingala" "lingala", "ha" "hausa" "haoussa",
    "ba" "bashkir" "bachkir", "jw" "javanese" "javanais", "su" "sundanese" "soundanais", "yue" "cantonese" "cantonais",
}

/// Langue d'un code (accepte aussi `jv` pour le javanais et une région : `fr-CA` → `fr`).
pub fn find(code: &str) -> Option<&'static Language> {
    let base = code.split(['-', '_']).next().unwrap_or(code).to_ascii_lowercase();
    let base = if base == "jv" { "jw".to_string() } else { base };
    LANGUAGES.iter().find(|l| l.code == base)
}

/// Normalise le réglage : `None` = détection automatique.
pub fn parse_setting(value: &str) -> Option<&'static str> {
    if value.is_empty() || value.eq_ignore_ascii_case(AUTO) {
        None
    } else {
        find(value).map(|l| l.code)
    }
}

/// Langue écrite sans espaces entre les mots : un jeton = un mot pour l'horodatage.
pub fn is_unspaced(code: &str) -> bool {
    matches!(code, "zh" | "ja" | "th" | "lo" | "km" | "my" | "bo" | "yue")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hundred_languages() {
        assert_eq!(LANGUAGES.len(), 100);
        let mut codes: Vec<_> = LANGUAGES.iter().map(|l| l.code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 100);
        assert_eq!(find("fr-CA").unwrap().name, "français");
        assert_eq!(parse_setting("auto"), None);
        assert_eq!(parse_setting("EN"), Some("en"));
        assert_eq!(parse_setting("jv"), Some("jw"));
    }
}
