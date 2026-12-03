//! two-face réduit (Dowze Note Web) : seule `syntax::extra_newlines` est fournie, à partir d'octets
//! donnés à l'exécution ([`syntax::provide`]) au lieu d'être inclus dans le binaire.

pub mod syntax {
    use std::sync::OnceLock;

    use syntect::dumps;
    use syntect::parsing::SyntaxSet;

    static DUMP: OnceLock<Vec<u8>> = OnceLock::new();

    /// Octets de `generated/syntaxes-fancy-newlines.bin` de two-face (chargés par la coquille).
    pub fn provide(bytes: Vec<u8>) {
        let _ = DUMP.set(bytes);
    }

    /// Grammaires disponibles ?
    pub fn provided() -> bool {
        DUMP.get().is_some()
    }

    /// Ensemble de grammaires de bat (`newlines`) ; vide tant que [`provide`] n'a pas été appelé
    /// (le texte s'affiche alors sans coloration).
    pub fn extra_newlines() -> SyntaxSet {
        match DUMP.get() {
            Some(b) => dumps::from_uncompressed_data(b).unwrap_or_else(|_| SyntaxSet::new()),
            None => SyntaxSet::new(),
        }
    }
}
