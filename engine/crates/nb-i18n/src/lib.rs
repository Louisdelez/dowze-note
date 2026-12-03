//! # nb-i18n — localisation de Dowze Note
//!
//! * Catalogues [Fluent](https://projectfluent.org) intégrés au binaire (`locales/*.ftl`) : le
//!   français est la langue de référence, l'anglais la langue de repli ; 21 autres langues sont
//!   des **brouillons traduits automatiquement** (en-tête de chaque fichier) à faire relire.
//! * Identifiants propres à Dowze Note (`library-untitled-note`, `audio-mic-in-use`…), textes écrits
//!   pour Dowze Note : les sens viennent de `docs/specs/chaines-par-ecran.md`, pas la formulation.
//! * Pluriels CLDR (via `intl_pluralrules`, intégré à `fluent-bundle`), dates, heures, temps
//!   relatif et durées par messages de catalogue, nombres par table de séparateurs. Pas d'ICU4X :
//!   ses données de dates et de nombres pèsent plusieurs centaines de kilo-octets compressés par
//!   composant en wasm, pour un besoin couvert ici par une quarantaine de messages par langue.
//! * Chaîne de repli : langue demandée → anglais → français ; une clé absente partout renvoie la
//!   clé elle-même (et apparaît dans [`missing_keys`]).
//! * Espace « shell » (`locales/shell/*.ftl`, fonction `shell` par défaut) : textes propres aux
//!   coquilles (iOS, bureau, Web), chargés dans le même faisceau que le cœur ; mêmes fonctions
//!   ([`tr`], [`I18n::t`]), clés distinctes (préfixe `ios-`, `auth-`, `account-`…).
//! * Langue globale ([`set_locale`], [`tr`], [`tr_args`]) partagée par `nb-app` et `nb-calendar` ;
//!   [`I18n`] pour une langue explicite (serveur, tests).

use std::borrow::Cow;
use std::sync::{Arc, RwLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

/// Langues livrées (étiquettes BCP 47 des fichiers `locales/<étiquette>.ftl`).
pub const LOCALES: &[&str] = &[
    "fr", "en", "ar", "da", "de", "es", "he", "id", "it", "ja", "ko", "ms", "nb", "nl", "pt", "ru", "sv", "th", "tr", "uk", "vi", "zh-Hans", "zh-Hant",
];

/// Langue de référence.
pub const PRIMARY: &str = "fr";
/// Langue de repli.
pub const FALLBACK: &str = "en";

/// Langues écrites de droite à gauche.
pub const RTL: &[&str] = &["ar", "he"];

/// Catalogues intégrés au binaire : fonction `embedded` (par défaut), sauf si `runtime-only` est
/// activée (coquille Web : catalogues fournis à l'exécution par [`add_catalog`]).
pub const EMBEDDED: bool = cfg!(all(feature = "embedded", not(feature = "runtime-only")));

/// Espaces de catalogues : `core` (`locales/<langue>.ftl`) et, avec la fonction `shell`,
/// `shell` (`locales/shell/<langue>.ftl`).
pub const NAMESPACES: &[&str] = if cfg!(feature = "shell") { &["core", "shell"] } else { &["core"] };

/// Texte du catalogue du cœur d'une langue : fourni à l'exécution ([`add_catalog`], prioritaire)
/// ou intégré.
pub fn source(locale: &str) -> Option<&'static str> {
    runtime_catalog(locale, "core").or_else(|| embedded_core(locale))
}

#[cfg(not(all(feature = "embedded", not(feature = "runtime-only"))))]
fn embedded_core(_locale: &str) -> Option<&'static str> {
    None
}

#[cfg(all(feature = "embedded", not(feature = "runtime-only")))]
fn embedded_core(locale: &str) -> Option<&'static str> {
    Some(match locale {
        "fr" => include_str!("../locales/fr.ftl"),
        "en" => include_str!("../locales/en.ftl"),
        "ar" => include_str!("../locales/ar.ftl"),
        "da" => include_str!("../locales/da.ftl"),
        "de" => include_str!("../locales/de.ftl"),
        "es" => include_str!("../locales/es.ftl"),
        "he" => include_str!("../locales/he.ftl"),
        "id" => include_str!("../locales/id.ftl"),
        "it" => include_str!("../locales/it.ftl"),
        "ja" => include_str!("../locales/ja.ftl"),
        "ko" => include_str!("../locales/ko.ftl"),
        "ms" => include_str!("../locales/ms.ftl"),
        "nb" => include_str!("../locales/nb.ftl"),
        "nl" => include_str!("../locales/nl.ftl"),
        "pt" => include_str!("../locales/pt.ftl"),
        "ru" => include_str!("../locales/ru.ftl"),
        "sv" => include_str!("../locales/sv.ftl"),
        "th" => include_str!("../locales/th.ftl"),
        "tr" => include_str!("../locales/tr.ftl"),
        "uk" => include_str!("../locales/uk.ftl"),
        "vi" => include_str!("../locales/vi.ftl"),
        "zh-Hans" => include_str!("../locales/zh-Hans.ftl"),
        "zh-Hant" => include_str!("../locales/zh-Hant.ftl"),
        _ => return None,
    })
}

/// Choisit la langue livrée la plus proche d'une étiquette de l'appareil (`fr-CH`, `pt_BR`,
/// `zh-TW`, `zh-Hant-HK`, `no`, `iw`…) ; anglais à défaut.
pub fn negotiate(requested: &str) -> &'static str {
    let tag = requested.trim().replace('_', "-");
    let lower = tag.to_ascii_lowercase();
    if let Some(l) = LOCALES.iter().find(|l| l.to_ascii_lowercase() == lower) {
        return l;
    }
    let mut parts = lower.split('-');
    let lang = parts.next().unwrap_or("");
    let rest: Vec<&str> = parts.collect();
    match lang {
        "zh" => {
            let traditional = rest.iter().any(|p| matches!(*p, "hant" | "tw" | "hk" | "mo"));
            if traditional {
                "zh-Hant"
            } else {
                "zh-Hans"
            }
        }
        "no" | "nn" | "nb" => "nb",
        "iw" => "he",
        "in" => "id",
        l => LOCALES.iter().find(|x| **x == l).copied().unwrap_or(FALLBACK),
    }
}

/// Argument d'un message.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    Str(String),
    Num(f64),
}

impl From<&str> for Arg {
    fn from(s: &str) -> Self {
        Arg::Str(s.to_string())
    }
}
impl From<String> for Arg {
    fn from(s: String) -> Self {
        Arg::Str(s)
    }
}
impl From<&String> for Arg {
    fn from(s: &String) -> Self {
        Arg::Str(s.clone())
    }
}
macro_rules! num_arg {
    ($($t:ty),*) => {$(impl From<$t> for Arg { fn from(n: $t) -> Self { Arg::Num(n as f64) } })*};
}
num_arg!(i32, i64, u32, u64, usize, f32, f64);

/// Texte du catalogue des coquilles (espace « shell » : `locales/shell/<langue>.ftl`, clés
/// préfixées par coquille ou par écran, sans clé commune avec le cœur). Fonction `shell`,
/// activée par défaut ; fourni à l'exécution ou intégré comme le cœur.
pub fn shell_source(locale: &str) -> Option<&'static str> {
    if !cfg!(feature = "shell") {
        return None;
    }
    runtime_catalog(locale, "shell").or_else(|| embedded_shell(locale))
}

#[cfg(all(feature = "shell", feature = "embedded", not(feature = "runtime-only")))]
fn embedded_shell(locale: &str) -> Option<&'static str> {
    Some(match locale {
        "fr" => include_str!("../locales/shell/fr.ftl"),
        "en" => include_str!("../locales/shell/en.ftl"),
        "ar" => include_str!("../locales/shell/ar.ftl"),
        "da" => include_str!("../locales/shell/da.ftl"),
        "de" => include_str!("../locales/shell/de.ftl"),
        "es" => include_str!("../locales/shell/es.ftl"),
        "he" => include_str!("../locales/shell/he.ftl"),
        "id" => include_str!("../locales/shell/id.ftl"),
        "it" => include_str!("../locales/shell/it.ftl"),
        "ja" => include_str!("../locales/shell/ja.ftl"),
        "ko" => include_str!("../locales/shell/ko.ftl"),
        "ms" => include_str!("../locales/shell/ms.ftl"),
        "nb" => include_str!("../locales/shell/nb.ftl"),
        "nl" => include_str!("../locales/shell/nl.ftl"),
        "pt" => include_str!("../locales/shell/pt.ftl"),
        "ru" => include_str!("../locales/shell/ru.ftl"),
        "sv" => include_str!("../locales/shell/sv.ftl"),
        "th" => include_str!("../locales/shell/th.ftl"),
        "tr" => include_str!("../locales/shell/tr.ftl"),
        "uk" => include_str!("../locales/shell/uk.ftl"),
        "vi" => include_str!("../locales/shell/vi.ftl"),
        "zh-Hans" => include_str!("../locales/shell/zh-Hans.ftl"),
        "zh-Hant" => include_str!("../locales/shell/zh-Hant.ftl"),
        _ => return None,
    })
}

#[cfg(not(all(feature = "shell", feature = "embedded", not(feature = "runtime-only"))))]
fn embedded_shell(_locale: &str) -> Option<&'static str> {
    None
}

// ------------------------------------------------------------------------------- catalogues à l'exécution

type Registry = std::collections::BTreeMap<(&'static str, &'static str), &'static str>;
static RUNTIME: RwLock<Registry> = RwLock::new(std::collections::BTreeMap::new());

fn runtime_catalog(locale: &str, namespace: &str) -> Option<&'static str> {
    let found = RUNTIME.read().ok()?.iter().find(|((l, n), _)| *l == locale && *n == namespace).map(|(_, v)| *v);
    found.or_else(|| dev_catalog(locale, namespace))
}

/// Builds natives de développement sans catalogues intégrés (`--all-features`, tests) : lecture
/// des fichiers du dépôt, pour que les tests de texte restent valables. Jamais en wasm ni en
/// version optimisée.
#[cfg(all(not(target_arch = "wasm32"), debug_assertions, not(all(feature = "embedded", not(feature = "runtime-only")))))]
fn dev_catalog(locale: &str, namespace: &str) -> Option<&'static str> {
    let l = *LOCALES.iter().find(|x| **x == locale)?;
    let n = *NAMESPACES.iter().find(|x| **x == namespace)?;
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
    let path = if n == "core" { dir.join(format!("{l}.ftl")) } else { dir.join("shell").join(format!("{l}.ftl")) };
    let text: &'static str = Box::leak(std::fs::read_to_string(path).ok()?.into_boxed_str());
    if let Ok(mut g) = RUNTIME.write() {
        return Some(*g.entry((l, n)).or_insert(text));
    }
    Some(text)
}

#[cfg(not(all(not(target_arch = "wasm32"), debug_assertions, not(all(feature = "embedded", not(feature = "runtime-only"))))))]
fn dev_catalog(_locale: &str, _namespace: &str) -> Option<&'static str> {
    None
}

/// Ajoute (ou remplace) le catalogue `namespace` (`core` ou `shell`) de la langue `locale`
/// (étiquette de [`LOCALES`]), texte Fluent lu par la coquille (fichier `.ftl` servi par le Web).
/// Le texte est vérifié avant d'être retenu ; la langue globale est rechargée aussitôt.
pub fn add_catalog(locale: &str, namespace: &str, ftl: &str) -> Result<(), CatalogError> {
    let err = |m: String| CatalogError { locale: format!("{namespace}/{locale}"), messages: vec![m] };
    let l = *LOCALES.iter().find(|x| x.eq_ignore_ascii_case(locale)).ok_or_else(|| err("langue inconnue".into()))?;
    let n = *NAMESPACES.iter().find(|x| **x == namespace).ok_or_else(|| err("espace inconnu (core ou shell)".into()))?;
    if let Err((_, errs)) = FluentResource::try_new(ftl.to_string()) {
        return Err(CatalogError { locale: format!("{n}/{l}"), messages: errs.iter().map(|e| format!("{e:?}")).collect() });
    }
    // Texte conservé pour la durée du programme (quelques catalogues, chargés une fois).
    let text: &'static str = Box::leak(ftl.to_string().into_boxed_str());
    if let Ok(mut g) = RUNTIME.write() {
        g.insert((l, n), text);
    }
    if let Some(cur) = GLOBAL.read().ok().and_then(|g| g.clone()) {
        let fresh = Arc::new(I18n::new(cur.locale()));
        if let Ok(mut g) = GLOBAL.write() {
            *g = Some(fresh);
        }
    }
    Ok(())
}

/// Texte d'un catalogue disponible (`namespace` : `core` ou `shell`), pour le transmettre à un
/// autre module wasm de la même page (chaque module a ses propres catalogues).
pub fn catalog_text(locale: &str, namespace: &str) -> Option<&'static str> {
    match namespace {
        "core" => source(locale),
        "shell" => shell_source(locale),
        _ => None,
    }
}

/// Catalogues disponibles `(langue, espace)` : intégrés et fournis à l'exécution.
pub fn loaded_catalogs() -> Vec<(&'static str, &'static str)> {
    let mut v = Vec::new();
    for l in LOCALES {
        for n in NAMESPACES {
            let has = if *n == "core" { source(l).is_some() } else { shell_source(l).is_some() };
            if has {
                v.push((*l, *n));
            }
        }
    }
    v
}

/// Catalogues à récupérer pour afficher `requested` : sa langue, l'anglais et le français
/// (chaîne de repli), pour chaque espace, moins ceux déjà disponibles. Vide avec les catalogues
/// intégrés.
pub fn needed_catalogs(requested: &str) -> Vec<(&'static str, &'static str)> {
    let have = loaded_catalogs();
    let mut v = Vec::new();
    for l in [negotiate(requested), FALLBACK, PRIMARY] {
        for n in NAMESPACES {
            if !have.contains(&(l, n)) && !v.contains(&(l, *n)) {
                v.push((l, *n));
            }
        }
    }
    v
}

/// État des catalogues d'un traducteur.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CatalogState {
    /// Langue demandée chargée pour tous les espaces.
    Ready,
    /// Repli en cours : ces catalogues `(langue, espace)` de la chaîne manquent encore.
    Partial { missing: Vec<(&'static str, &'static str)> },
    /// Aucun catalogue : `t` rend les clés elles-mêmes (afficher un état de chargement).
    Missing,
}

/// Erreur de chargement d'un catalogue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogError {
    pub locale: String,
    pub messages: Vec<String>,
}

fn bundle(locale: &str) -> Result<FluentBundle<FluentResource>, CatalogError> {
    let (core, shell) = (source(locale), shell_source(locale));
    if core.is_none() && shell.is_none() {
        return Err(CatalogError { locale: locale.into(), messages: vec!["catalogue absent".into()] });
    }
    let id: LanguageIdentifier = locale.parse().map_err(|_| CatalogError { locale: locale.into(), messages: vec!["étiquette invalide".into()] })?;
    let mut b = FluentBundle::new_concurrent(vec![id]);
    // Isolation bidirectionnelle des valeurs insérées seulement pour les langues RTL.
    b.set_use_isolating(RTL.contains(&locale));
    // Textes des coquilles dans le même faisceau : `t("ios-…")` passe par la même chaîne de repli.
    for (ns, src) in [("core", core), ("shell", shell)] {
        let Some(src) = src else { continue };
        let name = || format!("{ns}/{locale}");
        let res = FluentResource::try_new(src.to_string()).map_err(|(_, errs)| CatalogError { locale: name(), messages: errs.iter().map(|e| format!("{e:?}")).collect() })?;
        b.add_resource(res).map_err(|errs| CatalogError { locale: name(), messages: errs.iter().map(|e| format!("{e:?}")).collect() })?;
    }
    Ok(b)
}

/// Traducteur pour une langue, avec sa chaîne de repli.
pub struct I18n {
    locale: &'static str,
    chain: Vec<FluentBundle<FluentResource>>,
}

impl std::fmt::Debug for I18n {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "I18n({})", self.locale)
    }
}

/// Style de date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateStyle {
    /// « 13 nov. »
    Short,
    /// « 13 nov. 2026 »
    Long,
    /// « ven. 13 nov. »
    Weekday,
    /// « 13 novembre 2026 »
    Full,
}

impl I18n {
    /// Traducteur pour une étiquette quelconque (négociée).
    pub fn new(requested: &str) -> I18n {
        let locale = negotiate(requested);
        let mut chain = Vec::new();
        for l in [locale, FALLBACK, PRIMARY] {
            if chain.iter().any(|b: &FluentBundle<FluentResource>| b.locales.first().map(|x| x.to_string()) == Some(l.to_string())) {
                continue;
            }
            if let Ok(b) = bundle(l) {
                chain.push(b);
            }
        }
        I18n { locale, chain }
    }

    /// Ajoute un catalogue à l'exécution (voir [`add_catalog`]) ; les traducteurs déjà créés
    /// gardent leurs faisceaux, la langue globale est rechargée.
    pub fn add_catalog(locale: &str, namespace: &str, ftl: &str) -> Result<(), CatalogError> {
        add_catalog(locale, namespace, ftl)
    }

    /// Langues chargées (au moins un espace).
    pub fn loaded_locales() -> Vec<&'static str> {
        let mut v: Vec<&'static str> = loaded_catalogs().into_iter().map(|(l, _)| l).collect();
        v.dedup();
        v
    }

    /// État des catalogues de ce traducteur.
    pub fn catalog_state(&self) -> CatalogState {
        if self.chain.is_empty() {
            return CatalogState::Missing;
        }
        let missing = needed_catalogs(self.locale);
        if missing.is_empty() {
            CatalogState::Ready
        } else {
            CatalogState::Partial { missing }
        }
    }

    /// Langue effective.
    pub fn locale(&self) -> &'static str {
        self.locale
    }

    /// Écriture de droite à gauche.
    pub fn is_rtl(&self) -> bool {
        RTL.contains(&self.locale)
    }

    /// Le message existe dans la langue effective (sans repli).
    pub fn has_own(&self, key: &str) -> bool {
        self.chain.first().is_some_and(|b| b.has_message(key))
    }

    /// Message traduit (repli sur l'anglais puis le français ; la clé si introuvable).
    pub fn t(&self, key: &str) -> String {
        self.t_args(key, &[])
    }

    /// Message avec arguments.
    pub fn t_args(&self, key: &str, args: &[(&str, Arg)]) -> String {
        let mut fa = FluentArgs::new();
        for (k, v) in args {
            match v {
                Arg::Str(s) => fa.set(*k, FluentValue::from(s.clone())),
                Arg::Num(n) => fa.set(*k, FluentValue::from(*n)),
            }
        }
        for b in &self.chain {
            if let Some(p) = b.get_message(key).and_then(|m| m.value()) {
                let mut errs = Vec::new();
                let s: Cow<str> = b.format_pattern(p, if args.is_empty() { None } else { Some(&fa) }, &mut errs);
                return s.into_owned();
            }
        }
        key.to_string()
    }

    fn num(&self, n: i64) -> String {
        format_integer(self.locale, n)
    }

    /// Nom de mois (1–12).
    pub fn month(&self, m: u32, long: bool) -> String {
        self.t(&format!("month-{}-{}", if long { "long" } else { "short" }, m.clamp(1, 12)))
    }

    /// Nom de jour (1 = lundi … 7 = dimanche).
    pub fn weekday(&self, d: u32, long: bool) -> String {
        self.t(&format!("weekday-{}-{}", if long { "long" } else { "short" }, d.clamp(1, 7)))
    }

    /// Date (champs civils déjà calculés dans le fuseau voulu ; `weekday` 1 = lundi).
    pub fn format_date(&self, year: i32, month: u32, day: u32, weekday: u32, style: DateStyle) -> String {
        let (key, long_month) = match style {
            DateStyle::Short => ("date-short", false),
            DateStyle::Long => ("date-long", false),
            DateStyle::Weekday => ("date-weekday", false),
            DateStyle::Full => ("date-long", true),
        };
        self.t_args(
            key,
            &[
                ("day", Arg::Str(self.num(i64::from(day)))),
                ("month", Arg::Str(self.month(month, long_month))),
                ("year", Arg::Str(year.to_string())),
                ("weekday", Arg::Str(self.weekday(weekday, false))),
            ],
        )
    }

    /// Heure « 09:30 » ou « 9:30 AM » selon la langue.
    pub fn format_time(&self, hour: u32, minute: u32) -> String {
        if self.t("clock-style") == "h12" {
            let h = match hour % 12 {
                0 => 12,
                h => h,
            };
            let marker = self.t(if hour < 12 { "time-am" } else { "time-pm" });
            format!("{h}:{minute:02} {marker}")
        } else {
            format!("{hour:02}:{minute:02}")
        }
    }

    /// Temps relatif (`delta_ms` = cible − maintenant ; négatif : passé).
    pub fn format_relative(&self, delta_ms: i64) -> String {
        let abs = delta_ms.unsigned_abs() as i64;
        let past = delta_ms < 0;
        let (unit, n) = if abs < 60_000 {
            return self.t("relative-now");
        } else if abs < 3_600_000 {
            ("minutes", abs / 60_000)
        } else if abs < 86_400_000 {
            ("hours", abs / 3_600_000)
        } else {
            ("days", abs / 86_400_000)
        };
        let key = if past { format!("relative-{unit}-ago") } else { format!("relative-in-{unit}") };
        self.t_args(&key, &[("count", Arg::Num(n as f64))])
    }

    /// Durée courte d'une échéance de révision (« < 1 min », « 10 min », « 4 j », « 1,5 mois »).
    pub fn format_due(&self, ms: i64) -> String {
        let min = ms / 60_000;
        if min < 1 {
            self.t("study-due-under-minute")
        } else if min < 60 {
            self.t_args("duration-minutes-short", &[("count", Arg::Num(min as f64))])
        } else if min < 60 * 24 {
            self.t_args("duration-hours-short", &[("count", Arg::Num(((min + 30) / 60) as f64))])
        } else if (min as f64 / 1440.0).round() < 30.0 {
            self.t_args("duration-days-short", &[("count", Arg::Num((min as f64 / 1440.0).round()))])
        } else if (min as f64 / 1440.0).round() < 365.0 {
            let m = ((min as f64 / 1440.0).round() / 30.0 * 10.0).round() / 10.0;
            self.t_args("duration-months", &[("count", Arg::Str(format_decimal(self.locale, m, 1)))])
        } else {
            let y = ((min as f64 / 1440.0).round() / 365.0 * 10.0).round() / 10.0;
            self.t_args("duration-years", &[("count", Arg::Str(format_decimal(self.locale, y, 1)))])
        }
    }

    /// Nombre avec séparateurs de la langue.
    pub fn format_number(&self, value: f64, decimals: usize) -> String {
        format_decimal(self.locale, value, decimals)
    }
}

/// Séparateurs `(décimal, milliers)` d'une langue.
pub fn separators(locale: &str) -> (char, char) {
    match locale {
        "fr" | "nb" | "sv" | "uk" | "ru" => (',', '\u{202f}'),
        "de" | "da" | "nl" | "id" | "it" | "es" | "pt" | "tr" | "vi" => (',', '.'),
        "ar" => ('٫', '٬'),
        _ => ('.', ','),
    }
}

/// Entier avec séparateur de milliers (l'espagnol et le portugais ne groupent qu'à partir de
/// 10 000).
pub fn format_integer(locale: &str, n: i64) -> String {
    let (_, g) = separators(locale);
    let digits = n.unsigned_abs().to_string();
    let min_group = if matches!(locale, "es" | "pt") { 5 } else { 4 };
    let grouped = if digits.len() < min_group {
        digits
    } else {
        let mut out = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i) % 3 == 0 {
                out.push(g);
            }
            out.push(c);
        }
        out
    };
    if n < 0 {
        format!("-{grouped}")
    } else {
        grouped
    }
}

/// Nombre décimal avec les séparateurs d'une langue.
pub fn format_decimal(locale: &str, value: f64, decimals: usize) -> String {
    let (d, _) = separators(locale);
    let s = format!("{value:.decimals$}");
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let int: i64 = int.parse().unwrap_or(0);
    let mut out = format_integer(locale, int);
    if value < 0.0 && int == 0 {
        out = format!("-{out}");
    }
    let frac = frac.trim_end_matches('0');
    if !frac.is_empty() {
        out.push(d);
        out.push_str(frac);
    }
    out
}

/// Clés des avis de `nb-audio` (identifiants hérités) → clés du catalogue.
pub fn audio_notice_key(key: &str) -> Option<&'static str> {
    Some(match key {
        "recordingInProgressInAnotherNote" => "audio-recording-elsewhere",
        "recordingAlreadyActiveInAnotherTab" => "audio-recording-other-tab",
        "errorRecordingNoPermissionsTitle" => "audio-mic-permission-denied",
        "errorRecordingNoMicrophoneTitle" => "audio-no-microphone",
        "errorRecordingMicInUse" => "audio-mic-in-use",
        "errorRecordingFormatNotSupported" => "audio-format-unsupported",
        "errorRecordingCouldNotStart" => "audio-could-not-start",
        "errorRecordingMicMuted" => "audio-mic-muted",
        "errorRecordingMicUnavailable" => "audio-mic-unplugged",
        "errorRecording" => "audio-error",
        "errorPlayingRecording" => "audio-playback-failed",
        "recordingStopped" => "audio-stopped",
        "recordingInputSwitched" => "audio-input-from",
        "recordingLowVolumeWarningTitle" => "audio-poor-input",
        "recordingNoAudioTitle" => "audio-no-sound",
        "recordingInactiveStopped" => "audio-stopped-silence",
        "recordingMeetingEnded" => "audio-stopped-meeting-ended",
        "recordingStoppedNoteDeleted" => "audio-stopped-note-deleted",
        "recordingHasBeenDeleted" => "audio-recording-deleted",
        "recordingRecovered" => "audio-recovered",
        "cannotDeleteNoteWhileRecording" => "audio-cannot-delete-recording-note",
        "errorNoteChangeWhileRecording" => "audio-still-saving",
        "desktopRecordingDiscardTitle" | "versionHistoryRecordingInProgress" => "audio-recording-in-progress",
        "desktopUpdateRecordingInProgressBody" => "audio-stop-before-update",
        "errorRecordingNoSystemAudioTitle" => "audio-system-audio-unavailable",
        _ => return None,
    })
}

/// Texte d'un avis de `nb-audio` dans la langue globale (`args[0]` : détail ou nom d'appareil).
pub fn audio_notice_text(key: &str, args: &[String]) -> String {
    let a0 = args.first().cloned().unwrap_or_default();
    match audio_notice_key(key) {
        Some("audio-error") if !a0.is_empty() => tr_args("audio-error-detail", &[("detail", Arg::Str(a0))]),
        Some("audio-input-from") => tr_args("audio-input-from", &[("device", Arg::Str(a0))]),
        Some(k) => tr(k),
        None => key.to_string(),
    }
}

// ------------------------------------------------------------------------------- langue globale

static GLOBAL: RwLock<Option<Arc<I18n>>> = RwLock::new(None);

/// Change la langue globale (étiquette de l'appareil) ; renvoie la langue retenue.
pub fn set_locale(requested: &str) -> &'static str {
    let i = Arc::new(I18n::new(requested));
    let l = i.locale();
    if let Ok(mut g) = GLOBAL.write() {
        *g = Some(i);
    }
    l
}

/// Traducteur global (français tant que [`set_locale`] n'a pas été appelé).
pub fn current() -> Arc<I18n> {
    if let Some(i) = GLOBAL.read().ok().and_then(|g| g.clone()) {
        return i;
    }
    let i = Arc::new(I18n::new(PRIMARY));
    if let Ok(mut g) = GLOBAL.write() {
        g.get_or_insert_with(|| i.clone());
    }
    i
}

/// Langue globale.
pub fn locale() -> &'static str {
    current().locale()
}

/// Message dans la langue globale.
pub fn tr(key: &str) -> String {
    current().t(key)
}

/// Message avec arguments dans la langue globale.
pub fn tr_args(key: &str, args: &[(&str, Arg)]) -> String {
    current().t_args(key, args)
}

// ------------------------------------------------------------------------------- couverture

/// Identifiants des messages d'un catalogue du cœur.
pub fn keys(locale: &str) -> Vec<String> {
    ids(source(locale))
}

/// Identifiants des messages du catalogue des coquilles d'une langue.
pub fn shell_keys(locale: &str) -> Vec<String> {
    ids(shell_source(locale))
}

/// Clés de coquille de la référence française absentes d'une langue.
pub fn missing_shell_keys(locale: &str) -> Vec<String> {
    let have = shell_keys(locale);
    shell_keys(PRIMARY).into_iter().filter(|k| !have.contains(k)).collect()
}

/// Couverture des catalogues de coquille : `(langue, présents, référence)`.
pub fn shell_coverage() -> Vec<(&'static str, usize, usize)> {
    let total = shell_keys(PRIMARY).len();
    LOCALES.iter().map(|l| (*l, total - missing_shell_keys(l).len(), total)).collect()
}

fn ids(src: Option<&'static str>) -> Vec<String> {
    let Some(src) = src else { return Vec::new() };
    let res = match FluentResource::try_new(src.to_string()) {
        Ok(r) => r,
        Err((r, _)) => r,
    };
    res.entries()
        .filter_map(|e| match e {
            fluent_syntax::ast::Entry::Message(m) => Some(m.id.name.to_string()),
            _ => None,
        })
        .collect()
}

/// Clés de la référence française absentes d'une langue (repli utilisé).
pub fn missing_keys(locale: &str) -> Vec<String> {
    let have = keys(locale);
    keys(PRIMARY).into_iter().filter(|k| !have.contains(k)).collect()
}

/// Couverture par langue : `(langue, messages présents, messages de la référence)`.
pub fn coverage() -> Vec<(&'static str, usize, usize)> {
    let total = keys(PRIMARY).len();
    LOCALES.iter().map(|l| (*l, total - missing_keys(l).len(), total)).collect()
}

#[cfg(test)]
mod tests;
