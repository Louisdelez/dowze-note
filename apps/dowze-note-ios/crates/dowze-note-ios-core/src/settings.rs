//! Préférences propres à la coquille iOS, rangées dans `NSUserDefaults` (clé
//! [`DEFAULTS_KEY`], JSON). Les préférences communes (thème, vue, tri, boîte à outils…)
//! restent celles de `nb_app::prefs::Prefs`, stockées avec la bibliothèque.

use serde::{Deserialize, Serialize};

use crate::gestures::ArbiterConfig;
use crate::pencil::{HoldPref, PencilInteractions, SqueezePref, TapPref};

pub const DEFAULTS_KEY: &str = "ch.dowzenote.ios.prefs";

/// Apparence (`overrideUserInterfaceStyle`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

/// Préférences iOS.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct IosPrefs {
    /// Dessiner au doigt (sinon seul le Pencil trace ; un doigt fait défiler).
    pub draw_with_finger: bool,
    pub pencil_tap: TapPref,
    pub pencil_squeeze: SqueezePref,
    pub pencil_hold: HoldPref,
    /// Aperçu de la pointe en survol.
    pub hover_preview: bool,
    /// Scribble dans les zones de texte.
    pub scribble: bool,
    pub tap_undo: bool,
    pub tap_redo: bool,
    /// Retour haptique (Pencil Pro, changements d'outil).
    pub haptics: bool,
    pub appearance: Appearance,
    /// Afficher la fréquence d'images (débogage).
    pub show_frame_stats: bool,
}

impl Default for IosPrefs {
    fn default() -> Self {
        IosPrefs {
            draw_with_finger: false,
            pencil_tap: TapPref::FollowSystem,
            pencil_squeeze: SqueezePref::FollowSystem,
            pencil_hold: HoldPref::Eraser,
            hover_preview: true,
            scribble: true,
            tap_undo: true,
            tap_redo: true,
            haptics: true,
            appearance: Appearance::System,
            show_frame_stats: false,
        }
    }
}

impl IosPrefs {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    /// Valeurs par défaut pour toute clé absente ou illisible.
    pub fn from_json(s: &str) -> Self {
        serde_json::from_str(s).unwrap_or_default()
    }
    pub fn arbiter(&self) -> ArbiterConfig {
        ArbiterConfig { draw_with_finger: self.draw_with_finger, tap_undo: self.tap_undo, tap_redo: self.tap_redo, ..Default::default() }
    }
    pub fn pencil(&self) -> PencilInteractions {
        PencilInteractions::new(self.pencil_tap, self.pencil_squeeze, self.pencil_hold)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_defaults() {
        let p = IosPrefs { draw_with_finger: true, pencil_tap: TapPref::ShowPalette, ..Default::default() };
        assert_eq!(IosPrefs::from_json(&p.to_json()), p);
        let partial = IosPrefs::from_json(r#"{"draw_with_finger":true}"#);
        assert!(partial.draw_with_finger && partial.hover_preview);
        assert_eq!(IosPrefs::from_json("n'importe quoi"), IosPrefs::default());
        assert!(p.arbiter().draw_with_finger);
    }
}
