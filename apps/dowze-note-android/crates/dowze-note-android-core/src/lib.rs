//! Dowze Note for Android — the JNI-free, Slint-free part of the shell, tested on the host.
//!
//! * [`jclasses`]: the Java classes of the APK as data (turned into DEX bytecode by `xtask`, their
//!   native methods registered by the app) — no Java source anywhere;
//! * [`manifest`]: `AndroidManifest.xml` generated from Rust;
//! * [`input`]: `MotionEvent` samples → `nb_ink::touch::RawTouch`, palm rejection, eraser;
//! * [`a11y`]: Slint elements → AccessKit tree for TalkBack;
//! * [`locale`], [`mime`]: Android locale tags, document types for the Storage Access Framework.

pub mod a11y;
pub mod input;
pub mod jclasses;
pub mod manifest;

/// Android locale → BCP 47 tag for `nb_app::i18n::set_locale`.
pub mod locale {
    /// Normalises a tag from `Locale.toLanguageTag()` or `AConfiguration` (`language`,
    /// `country`): `_` → `-`, legacy ISO 639 codes that Java still reports (`in`, `iw`, `ji`).
    pub fn normalize(tag: &str) -> String {
        let tag = tag.trim().replace('_', "-");
        let mut parts = tag.split('-').filter(|p| !p.is_empty());
        let Some(lang) = parts.next() else { return "en".into() };
        let lang = match lang.to_ascii_lowercase().as_str() {
            "in" => "id".to_string(),
            "iw" => "he".to_string(),
            "ji" => "yi".to_string(),
            "und" => "en".to_string(),
            l => l.to_string(),
        };
        let mut out = lang;
        for p in parts {
            out.push('-');
            out.push_str(p);
        }
        out
    }

    /// From `AConfiguration` language and country codes (2 letters each, may be empty).
    pub fn from_config(language: &str, country: &str) -> String {
        if country.is_empty() {
            normalize(language)
        } else {
            normalize(&format!("{language}-{country}"))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn tags() {
            assert_eq!(normalize("fr_FR"), "fr-FR");
            assert_eq!(normalize("in-ID"), "id-ID");
            assert_eq!(normalize("zh-Hans-CN"), "zh-Hans-CN");
            assert_eq!(normalize(""), "en");
            assert_eq!(from_config("iw", "IL"), "he-IL");
            assert_eq!(from_config("de", ""), "de");
        }
    }
}

/// Soft keyboard: the hidden field keeps its text; each change is turned into edits of the
/// canvas text (deletions before the change, then the inserted text).
pub mod ime {
    /// (number of characters deleted at the end of `old`, text inserted) turning `old` into
    /// `new`, assuming edits at the end (where the keyboard works) after the common prefix.
    pub fn diff(old: &str, new: &str) -> (usize, String) {
        let common = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).count();
        let deleted = old.chars().count() - common;
        (deleted, new.chars().skip(common).collect())
    }

    /// The field is emptied (and the keyboard restarted) past this length, at a word break.
    pub const MAX_FIELD: usize = 400;

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn diffs() {
            assert_eq!(diff("", "B"), (0, "B".into()));
            assert_eq!(diff("Bonjour", "Bonjour "), (0, " ".into()));
            assert_eq!(diff("Bonjour", "Bonjou"), (1, String::new()));
            assert_eq!(diff("cafe", "café"), (1, "é".into()));
            assert_eq!(diff("Bonjour Encre", "Bonjour Encré "), (1, "é ".into()));
        }
    }
}

/// Document types for the Storage Access Framework and the share sheet.
pub mod mime {
    /// MIME type of a file extension (lowercase, without the dot).
    pub fn of_extension(ext: &str) -> &'static str {
        match ext.to_ascii_lowercase().as_str() {
            "pdf" => "application/pdf",
            "png" => "image/png",
            "jpg" | "jpeg" => "image/jpeg",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "zip" => "application/zip",
            "md" => "text/markdown",
            "txt" => "text/plain",
            "csv" => "text/csv",
            "tsv" => "text/tab-separated-values",
            "rtf" => "application/rtf",
            "ogg" | "opus" => "audio/ogg",
            "m4a" => "audio/mp4",
            "wav" => "audio/wav",
            // .ntb, .note, .apkg and the rest: providers accept any extension under this type.
            _ => "application/octet-stream",
        }
    }

    /// Extension of a display name (`Cours.ntb` → `ntb`).
    pub fn extension(name: &str) -> Option<String> {
        let (_, ext) = name.rsplit_once('.')?;
        (!ext.is_empty() && ext.len() <= 8).then(|| ext.to_ascii_lowercase())
    }

    /// MIME types offered by the import picker (`ACTION_OPEN_DOCUMENT`, `EXTRA_MIME_TYPES`).
    pub const IMPORT_TYPES: &[&str] = &["application/pdf", "application/octet-stream", "image/*", "application/zip"];

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn types() {
            assert_eq!(of_extension("PDF"), "application/pdf");
            assert_eq!(of_extension("ntb"), "application/octet-stream");
            assert_eq!(extension("Cours de maths.ntb").as_deref(), Some("ntb"));
            assert_eq!(extension("sans"), None);
        }
    }
}
