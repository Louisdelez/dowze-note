//! Mesure de taille wasm : `cargo build -p nb-i18n --example wasm_size --release --target wasm32-unknown-unknown`.
#[no_mangle]
pub extern "C" fn dowze_note_i18n_probe(n: u32) -> usize {
    let l = nb_i18n::set_locale(nb_i18n::LOCALES[(n as usize) % nb_i18n::LOCALES.len()]);
    nb_i18n::tr_args("relative-minutes-ago", &[("count", n.into())]).len() + l.len() + nb_i18n::current().format_date(2026, 11, 13, 5, nb_i18n::DateStyle::Long).len()
}
#[allow(dead_code)]
fn main() {}
