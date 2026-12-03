//! Liens supplémentaires pour iOS : `PhotosUI` (`PHPickerViewController`, obtenu par le runtime
//! Objective-C — aucun symbole Rust ne force le lien du cadre).
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("ios") {
        println!("cargo:rustc-link-lib=framework=PhotosUI");
    }
}
