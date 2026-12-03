//! `NSUserDefaults` (préférences iOS en JSON).

use dowze_note_ios_core::settings::{IosPrefs, DEFAULTS_KEY};
use objc2_foundation::{NSString, NSUserDefaults};

pub fn load_prefs() -> IosPrefs {
    let d = NSUserDefaults::standardUserDefaults();
    d.stringForKey(&NSString::from_str(DEFAULTS_KEY)).map(|s| IosPrefs::from_json(&s.to_string())).unwrap_or_default()
}

pub fn save_prefs(json: &str) {
    let d = NSUserDefaults::standardUserDefaults();
    let v = NSString::from_str(json);
    // SAFETY : une NSString est une valeur de liste de propriétés valide.
    unsafe { d.setObject_forKey(Some(&v), &NSString::from_str(DEFAULTS_KEY)) };
}

/// Chaîne d'une clé (`None` si absente).
pub fn get(key: &str) -> Option<String> {
    NSUserDefaults::standardUserDefaults().stringForKey(&NSString::from_str(key)).map(|s| s.to_string())
}

/// Écrit (ou retire avec `None`) une chaîne.
pub fn set(key: &str, value: Option<&str>) {
    let d = NSUserDefaults::standardUserDefaults();
    let k = NSString::from_str(key);
    match value {
        // SAFETY : une NSString est une valeur de liste de propriétés valide.
        Some(v) => unsafe { d.setObject_forKey(Some(&NSString::from_str(v)), &k) },
        None => d.removeObjectForKey(&k),
    }
}
