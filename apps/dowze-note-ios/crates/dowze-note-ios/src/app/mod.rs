//! Cycle de vie de l'application : `UIApplicationMain`, délégués d'application et de scène.

pub mod defaults;
pub mod delegate;
pub mod scene;
pub mod state;

use objc2::MainThreadMarker;
use objc2::ClassType;
use objc2_foundation::NSString;
use objc2_ui_kit::UIApplication;

/// Type d'activité « ouvrir une note » (multi-fenêtre, Handoff, restauration). Déclaré dans
/// `NSUserActivityTypes` de l'Info.plist.
pub const ACTIVITY_OPEN_NOTE: &str = "ch.dowzenote.open-note";
/// Clé de l'identifiant de note dans `userInfo`.
pub const ACTIVITY_NOTE_KEY: &str = "note";

/// `UIApplicationMain` : ne revient jamais.
pub fn main() -> ! {
    let mtm = MainThreadMarker::new().expect("Dowze Note doit démarrer sur le thread principal");
    let delegate = NSString::from_class(delegate::AppDelegate::class());
    // Les classes Rust doivent être enregistrées avant que UIKit ne lise l'Info.plist.
    let _ = scene::SceneDelegate::class();
    UIApplication::main(None, Some(&delegate), mtm)
}
