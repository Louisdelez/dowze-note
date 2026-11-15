//! Localisation de `nb-app` (catalogues Fluent de `nb-i18n`).
//!
//! API des coquilles :
//! * [`set_locale`] au lancement et quand la langue du système change (étiquette BCP 47 de
//!   l'appareil : `fr-CH`, `pt_BR`, `zh-Hant-TW`…) ; renvoie la langue retenue parmi
//!   [`LOCALES`] (repli : anglais, puis français).
//! * [`t`] / [`t_args`] pour les textes de l'interface propre à chaque coquille ; les vues de
//!   `nb-app` (bibliothèque, calendrier, abonnements…) sont déjà traduites.
//! * [`is_rtl`] pour l'arabe et l'hébreu (mise en page miroir).
//! * Formats : [`format_date`], [`format_time`], [`format_relative`], [`format_number`].
//!
//! La langue est globale au processus (une seule interface). Par défaut : français.

pub use nb_i18n::{audio_notice_key, audio_notice_text, coverage, negotiate, shell_coverage, shell_keys, Arg, DateStyle, I18n, LOCALES};
// Catalogues à l'exécution (fonction `i18n-runtime` de nb-app : coquille Web).
pub use nb_i18n::{add_catalog, catalog_text, loaded_catalogs, needed_catalogs, CatalogError, CatalogState, EMBEDDED, NAMESPACES};

/// État des catalogues de la langue globale (`Missing` : afficher un état de chargement ;
/// `Partial` : récupérer `missing` puis `add_catalog`).
pub fn catalog_state() -> CatalogState {
    nb_i18n::current().catalog_state()
}

/// Change la langue de l'interface ; renvoie la langue retenue.
pub fn set_locale(tag: &str) -> &'static str {
    nb_i18n::set_locale(tag)
}

/// Langue courante.
pub fn locale() -> &'static str {
    nb_i18n::locale()
}

/// Écriture de droite à gauche.
pub fn is_rtl() -> bool {
    nb_i18n::current().is_rtl()
}

/// Texte d'un message.
pub fn t(key: &str) -> String {
    nb_i18n::tr(key)
}

/// Texte d'un message avec arguments : `t_args("library-empty-folder", &[("name", "Cours".into())])`.
pub fn t_args(key: &str, args: &[(&str, Arg)]) -> String {
    nb_i18n::tr_args(key, args)
}

/// Date (champs civils locaux ; `weekday` 1 = lundi).
pub fn format_date(year: i32, month: u32, day: u32, weekday: u32, style: DateStyle) -> String {
    nb_i18n::current().format_date(year, month, day, weekday, style)
}

/// Heure selon l'horloge de la langue (24 h ou 12 h).
pub fn format_time(hour: u32, minute: u32) -> String {
    nb_i18n::current().format_time(hour, minute)
}

/// Temps relatif (« il y a 5 minutes », « dans 2 jours »).
pub fn format_relative(delta_ms: i64) -> String {
    nb_i18n::current().format_relative(delta_ms)
}

/// Nombre avec les séparateurs de la langue.
pub fn format_number(value: f64, decimals: usize) -> String {
    nb_i18n::current().format_number(value, decimals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_defaults_to_french_and_negotiates() {
        // La langue globale n'est pas changée ici (tests parallèles) : négociation et
        // traducteur explicite.
        assert_eq!(negotiate("en-GB"), "en");
        assert_eq!(I18n::new("de").t("library-untitled-note"), "Unbenannte Notiz");
        assert_eq!(t("library-untitled-note"), "Note sans titre");
        assert_eq!(t_args("library-empty-folder", &[("name", "Cours".into())]), "Le dossier « Cours » est vide.");
        assert_eq!(audio_notice_text("errorRecordingMicInUse", &[]), "Une autre application utilise le micro.");
        assert_eq!(LOCALES.len(), 23);
        assert!(coverage().iter().all(|(_, have, total)| have == total));
    }
}
