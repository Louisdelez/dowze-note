fn main() {
    // Même UI que l'ordinateur (apps/dowze-note-desktop/ui) dans une fenêtre mobile ; informations de
    // débogage du compilateur Slint exigées par le pont d'accessibilité (ElementHandle).
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".into()).with_debug_info(true);
    slint_build::compile_with_config("../../ui/mobile.slint", config).expect("compilation Slint");
    println!("cargo:rerun-if-changed=../../ui");
    println!("cargo:rerun-if-changed=../../../dowze-note-desktop/ui");
}
