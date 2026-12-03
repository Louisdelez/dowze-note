//! Configuration gérée (MDM) sur iOS : dictionnaire `com.apple.configuration.managed` de
//! `NSUserDefaults`, poussé par le MDM avec l'app (`docs/mdm/README.md` §2), converti en
//! `ManagedConfigSource` de `nb-app`.

use std::collections::HashMap;

use nb_app::billing::{ManagedConfigSource, ManagedValue};

/// Clé de `NSUserDefaults`.
pub const MANAGED_KEY: &str = "com.apple.configuration.managed";

/// Valeur de liste de propriétés (lue par la coquille dans le dictionnaire).
#[derive(Clone, Debug, PartialEq)]
pub enum PlistValue {
    Bool(bool),
    Int(i64),
    Real(f64),
    Str(String),
    Array(Vec<PlistValue>),
    /// Dictionnaires et données : non pris en charge par le schéma.
    Other,
}

/// Valeur du schéma (`ManagedValue`) ; `None` si le type ne convient pas.
pub fn to_managed(v: &PlistValue) -> Option<ManagedValue> {
    Some(match v {
        PlistValue::Bool(b) => ManagedValue::Bool(*b),
        PlistValue::Int(i) => ManagedValue::Int(*i),
        PlistValue::Real(r) if r.fract() == 0.0 => ManagedValue::Int(*r as i64),
        PlistValue::Str(s) => ManagedValue::Str(s.clone()),
        PlistValue::Array(a) => ManagedValue::List(a.iter().filter_map(|x| if let PlistValue::Str(s) = x { Some(s.clone()) } else { None }).collect()),
        _ => return None,
    })
}

/// Source construite depuis le dictionnaire géré.
#[derive(Clone, Debug, Default)]
pub struct MapSource(pub HashMap<String, ManagedValue>);

impl MapSource {
    pub fn from_plist(entries: impl IntoIterator<Item = (String, PlistValue)>) -> Self {
        MapSource(entries.into_iter().filter_map(|(k, v)| to_managed(&v).map(|m| (k, m))).collect())
    }
}

impl ManagedConfigSource for MapSource {
    fn get(&self, key: &str) -> Option<ManagedValue> {
        self.0.get(key).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_app::billing::ManagedConfig;

    #[test]
    fn managed_dictionary() {
        let src = MapSource::from_plist([
            ("LicenseKey".to_string(), PlistValue::Str(" ABC-123 ".into())),
            ("ServerUrl".to_string(), PlistValue::Str("https://dowze-note.ecole.ch".into())),
            ("AllowedExportDestinations".to_string(), PlistValue::Array(vec![PlistValue::Str("Files".into()), PlistValue::Int(3)])),
            ("Bad".to_string(), PlistValue::Other),
        ]);
        assert!(src.get("Bad").is_none());
        let c = ManagedConfig::read(&src);
        assert_eq!(c.license_key.as_deref(), Some("ABC-123"));
        assert_eq!(c.server_url.as_deref(), Some("https://dowze-note.ecole.ch"));
        assert!(c.is_managed());
        assert_eq!(to_managed(&PlistValue::Real(2.0)), Some(ManagedValue::Int(2)));
        assert_eq!(to_managed(&PlistValue::Real(2.5)), None);
    }
}
