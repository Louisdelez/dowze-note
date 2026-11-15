//! Point d'entrée de `Encre.app`.
//!
//! Sur iOS / iPadOS : `UIApplicationMain` avec le délégué d'application défini en Rust
//! (`encre_ios::app::delegate`). Les scènes (fenêtres, Stage Manager) sont décrites dans
//! `Info.plist` (`UIApplicationSceneManifest`) et créées par le délégué de scène Rust.

#[cfg(target_os = "ios")]
fn main() {
    encre_ios::run()
}

#[cfg(not(target_os = "ios"))]
fn main() {
    eprintln!(
        "Encre iOS : cet exécutable ne fonctionne que sur iPadOS / iOS.\n\
         Vérification sans Xcode : apps/encre-ios/scripts/check-ios.sh\n\
         Construction et lancement (Xcode requis) : apps/encre-ios/scripts/build-ios.sh sim"
    );
    std::process::exit(2);
}
