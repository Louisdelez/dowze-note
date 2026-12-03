//! Textes de l'interface iOS. Les clés de la coquille (`ios-<écran>-…`, `auth-*`, `account-*`,
//! `consent-*`, `report-*`…) vivent dans `nb-i18n` (`locales/shell/`, 23 langues), au même
//! faisceau que les textes du cœur.
//!
//! * [`preferred_locale`] choisit la langue d'après `NSLocale.preferredLanguages` ;
//!   [`set_locale`] règle `nb_app::i18n` (cœur et coquille).
//! * [`t`] / [`t_args`] / [`tk`] : catalogues propres éventuels ([`SOURCES`], vide aujourd'hui),
//!   puis `nb_app::i18n` ; la clé elle-même en dernier recours.

use std::sync::{Arc, RwLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use nb_app::i18n::Arg;

/// Catalogues propres à la coquille : vides, les textes de la coquille (676 clés) vivent dans
/// `nb-i18n` (`locales/shell/`, 23 langues) et passent par `nb_app::i18n::t`.
pub const SOURCES: &[(&str, &str)] = &[];

struct Shell {
    locale: &'static str,
    chain: Vec<FluentBundle<FluentResource>>,
}

static SHELL: RwLock<Option<Arc<Shell>>> = RwLock::new(None);

fn bundle(locale: &'static str) -> Option<FluentBundle<FluentResource>> {
    let src = SOURCES.iter().find(|(l, _)| *l == locale)?.1;
    let res = FluentResource::try_new(src.to_string()).ok()?;
    let mut b = FluentBundle::new_concurrent(vec![locale.parse().ok()?]);
    b.set_use_isolating(false);
    b.add_resource(res).ok()?;
    Some(b)
}

fn shell_for(locale: &'static str) -> Shell {
    let first = if locale == "fr" { "fr" } else { "en" };
    let order: &[&'static str] = if first == "fr" { &["fr", "en"] } else { &["en", "fr"] };
    Shell { locale, chain: order.iter().filter_map(|l| bundle(l)).collect() }
}

/// Langue de l'appareil à demander parmi ses langues préférées (`NSLocale.preferredLanguages`) :
/// la première prise en charge par `nb-i18n`, sinon l'anglais.
pub fn preferred_locale(preferred: &[String]) -> String {
    for tag in preferred {
        let t = tag.trim();
        if t.is_empty() {
            continue;
        }
        if nb_app::i18n::negotiate(t) != "en" || t.to_ascii_lowercase().starts_with("en") {
            return t.to_owned();
        }
    }
    "en".into()
}

/// Règle la langue de l'interface (cœur et coquille) ; renvoie la langue retenue.
pub fn set_locale(tag: &str) -> &'static str {
    let l = nb_app::i18n::set_locale(tag);
    if let Ok(mut g) = SHELL.write() {
        *g = Some(Arc::new(shell_for(l)));
    }
    l
}

/// Langue courante.
pub fn locale() -> &'static str {
    current().locale
}

fn current() -> Arc<Shell> {
    if let Some(s) = SHELL.read().ok().and_then(|g| g.clone()) {
        return s;
    }
    let s = Arc::new(shell_for(nb_app::i18n::locale()));
    if let Ok(mut g) = SHELL.write() {
        g.get_or_insert_with(|| s.clone());
    }
    s
}

/// Texte d'un message.
pub fn t(key: &str) -> String {
    t_args(key, &[])
}

/// Texte d'un message avec arguments (`{ $name }`, pluriels CLDR).
pub fn t_args(key: &str, args: &[(&str, Arg)]) -> String {
    format_in(&current(), key, args).unwrap_or_else(|| nb_app::i18n::t_args(key, args))
}

/// Texte dans une langue donnée, sans toucher à la langue globale (tests, aperçus).
pub fn translate(tag: &str, key: &str, args: &[(&str, Arg)]) -> String {
    let l = nb_app::i18n::negotiate(tag);
    format_in(&shell_for(l), key, args).unwrap_or_else(|| nb_app::i18n::I18n::new(l).t_args(key, args))
}

fn format_in(s: &Shell, key: &str, args: &[(&str, Arg)]) -> Option<String> {
    let mut fa = FluentArgs::new();
    for (k, v) in args {
        match v {
            Arg::Str(x) => fa.set(*k, FluentValue::from(x.clone())),
            Arg::Num(n) => fa.set(*k, FluentValue::from(*n)),
        }
    }
    for b in &s.chain {
        if let Some(p) = b.get_message(key).and_then(|m| m.value()) {
            let mut errs = Vec::new();
            return Some(b.format_pattern(p, if args.is_empty() { None } else { Some(&fa) }, &mut errs).into_owned());
        }
    }
    None
}

/// Texte d'un message sans arguments, comme `&'static str` (libellés passés là où UIKit ou les
/// tables de la coquille attendent une chaîne statique). Chaque texte n'est alloué qu'une fois
/// par langue (le nombre de clés est borné).
pub fn tk(key: &str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::Mutex;
    static CACHE: Mutex<Option<HashMap<(&'static str, String), &'static str>>> = Mutex::new(None);
    let loc = locale();
    let mut g = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let map = g.get_or_insert_with(HashMap::new);
    if let Some(v) = map.get(&(loc, key.to_owned())) {
        return v;
    }
    let v: &'static str = Box::leak(t(key).into_boxed_str());
    map.insert((loc, key.to_owned()), v);
    v
}

/// Identifiants des messages d'un catalogue de la coquille.
pub fn keys(locale: &str) -> Vec<String> {
    let Some(src) = SOURCES.iter().find(|(l, _)| *l == locale).map(|(_, s)| *s) else { return Vec::new() };
    src.lines()
        .filter(|l| !l.starts_with(['#', ' ', '\t', '.', '*', '[', '}']) && !l.is_empty())
        .filter_map(|l| l.split_once(" =").map(|(k, _)| k.trim().to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn local_catalogs_parse() {
        for (l, src) in SOURCES {
            let r = FluentResource::try_new(src.to_string());
            assert!(r.is_ok(), "{l} : erreurs de syntaxe {:?}", r.err().map(|e| e.1));
        }
    }

    /// Toute clé citée par la coquille (`t("…")`, `t_args("…"`, `tk("…")`) existe, dans les 23
    /// langues de `nb-i18n`.
    #[test]
    fn every_used_key_exists() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut missing = BTreeSet::new();
        let fr: BTreeSet<String> = keys("fr").into_iter().collect();
        let locales: std::collections::HashMap<&str, nb_app::i18n::I18n> = nb_app::i18n::LOCALES.iter().map(|l| (*l, nb_app::i18n::I18n::new(l))).collect();
        let mut stack = vec![root.join("dowze-note-ios/src"), root.join("dowze-note-ios-core/src")];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let src = std::fs::read_to_string(&p).unwrap_or_default();
                    for pat in ["t(\"", "t_args(\"", "tk(\""] {
                        for (i, _) in src.match_indices(pat) {
                            let prev = src[..i].chars().last().unwrap_or(' ');
                            if prev.is_alphanumeric() || prev == '_' {
                                continue;
                            }
                            let rest = &src[i + pat.len()..];
                            let key: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
                            let looks_like_key = key.contains('-') && rest[key.len()..].starts_with('"');
                            if !looks_like_key || fr.contains(&key) {
                                continue;
                            }
                            for l in nb_app::i18n::LOCALES {
                                if !locales[*l].has_own(&key) {
                                    missing.insert(format!("{key} [{l}] ({})", p.file_name().unwrap().to_string_lossy()));
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(missing.is_empty(), "clés absentes des catalogues : {missing:?}");
    }

    #[test]
    fn locales_and_lookup() {
        assert_eq!(preferred_locale(&["xx-YY".into(), "de-CH".into()]), "de-CH");
        assert_eq!(preferred_locale(&["xx".into()]), "en");
        assert_eq!(preferred_locale(&["en-GB".into(), "fr".into()]), "en-GB");
        assert_eq!(preferred_locale(&[]), "en");
        // La langue globale reste le français (les autres tests vérifient des textes français).
        assert_eq!(set_locale("fr-CH"), "fr");
        assert_eq!(t("settings-title"), "Réglages");
        assert_eq!(t_args("auth-link-sent", &[("email", "a@b.ch".into())]), "Lien envoyé à a@b.ch : ouvrez-le sur cet appareil.");
        assert_eq!(translate("en-US", "settings-title", &[]), "Settings");
        assert_eq!(translate("de", "settings-title", &[]), "Einstellungen");
        assert_eq!(translate("en", "ios-sync-pending", &[("count", 1.into())]), "1 pending change");
        assert_eq!(translate("fr", "ios-sync-pending", &[("count", 2.into())]), "2 modifications en attente");
        assert_eq!(translate("de", "library-trash", &[]), nb_app::i18n::I18n::new("de").t("library-trash"));
        let unknown = ["cle", "inconnue"].join("-");
        assert_eq!(t(&unknown), unknown);
        assert_eq!(tk("settings-title"), "Réglages");
        assert!(std::ptr::eq(tk("settings-title"), tk("settings-title")));
    }
}
