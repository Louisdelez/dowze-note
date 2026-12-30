fn main() {
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    // Les tests de la barre latérale repèrent les éléments par leurs libellés accessibles.
    #[cfg(debug_assertions)]
    let config = config.with_debug_info(true);
    slint_build::compile_with_config("ui/app.slint", config).expect("compilation Slint");
}
