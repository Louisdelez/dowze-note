//! Point d'entrée de `DowzeNote.app`.
//!
//! Sur iOS / iPadOS : `UIApplicationMain` avec le délégué d'application défini en Rust
//! (`dowze_note_ios::app::delegate`). Les scènes (fenêtres, Stage Manager) sont décrites dans
//! `Info.plist` (`UIApplicationSceneManifest`) et créées par le délégué de scène Rust.

#[cfg(target_os = "ios")]
fn main() {
    dowze_note_ios::run()
}

#[cfg(not(target_os = "ios"))]
fn main() {
    eprintln!(
        "Dowze Note iOS : cet exécutable ne fonctionne que sur iPadOS / iOS.\n\
         Vérification sans Xcode : apps/dowze-note-ios/scripts/check-ios.sh\n\
         Construction et lancement (Xcode requis) : apps/dowze-note-ios/scripts/build-ios.sh sim"
    );
    std::process::exit(2);
}
