use std::collections::{BTreeMap, BTreeSet};

use fluent_syntax::ast;

use super::*;

/// Sans catalogues intégrés (`--features runtime-only`), les tests chargent les fichiers
/// eux-mêmes par `add_catalog` : couverture et variables portent toujours sur `locales/`.
fn ensure_loaded() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if EMBEDDED {
            return;
        }
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("locales");
        for l in LOCALES {
            add_catalog(l, "core", &std::fs::read_to_string(dir.join(format!("{l}.ftl"))).unwrap()).unwrap();
            if NAMESPACES.contains(&"shell") {
                add_catalog(l, "shell", &std::fs::read_to_string(dir.join("shell").join(format!("{l}.ftl"))).unwrap()).unwrap();
            }
        }
    });
}

/// Variables (`$x`) utilisées par chaque message d'un catalogue.
fn variables(locale: &str) -> BTreeMap<String, BTreeSet<String>> {
    variables_of(locale, source(locale).unwrap())
}

fn variables_of(locale: &str, src: &str) -> BTreeMap<String, BTreeSet<String>> {
    fn walk_expr(e: &ast::Expression<&str>, out: &mut BTreeSet<String>) {
        match e {
            ast::Expression::Select { selector, variants } => {
                walk_inline(selector, out);
                for v in variants {
                    walk_pattern(&v.value, out);
                }
            }
            ast::Expression::Inline(i) => walk_inline(i, out),
        }
    }
    fn walk_inline(i: &ast::InlineExpression<&str>, out: &mut BTreeSet<String>) {
        match i {
            ast::InlineExpression::VariableReference { id } => {
                out.insert(id.name.to_string());
            }
            ast::InlineExpression::Placeable { expression } => walk_expr(expression, out),
            ast::InlineExpression::FunctionReference { arguments, .. } => {
                for a in &arguments.positional {
                    walk_inline(a, out);
                }
            }
            _ => {}
        }
    }
    fn walk_pattern(p: &ast::Pattern<&str>, out: &mut BTreeSet<String>) {
        for el in &p.elements {
            if let ast::PatternElement::Placeable { expression } = el {
                walk_expr(expression, out);
            }
        }
    }
    let res = fluent_syntax::parser::parse(src).unwrap_or_else(|(r, e)| panic!("{locale} : {e:?} ({} entrées)", r.body.len()));
    let mut out = BTreeMap::new();
    for e in &res.body {
        if let ast::Entry::Message(m) = e {
            let mut vars = BTreeSet::new();
            if let Some(v) = &m.value {
                walk_pattern(v, &mut vars);
            }
            out.insert(m.id.name.to_string(), vars);
        }
    }
    out
}

#[test]
fn every_catalog_parses_without_error() {
    ensure_loaded();
    for l in LOCALES {
        bundle(l).unwrap_or_else(|e| panic!("catalogue {l} invalide : {e:?}"));
        assert!(source(l).unwrap().lines().next().unwrap().starts_with('#'), "{l} : en-tête manquant");
    }
}

#[test]
fn every_key_exists_in_every_locale() {
    ensure_loaded();
    let reference = keys(PRIMARY);
    assert_eq!(keys(FALLBACK).len(), reference.len());
    let mut report = Vec::new();
    for l in LOCALES {
        let missing = missing_keys(l);
        let extra: Vec<String> = keys(l).into_iter().filter(|k| !reference.contains(k)).collect();
        if !missing.is_empty() || !extra.is_empty() {
            report.push(format!("{l} : {} manquantes {:?}, {} inconnues {:?}", missing.len(), missing, extra.len(), extra));
        }
    }
    assert!(report.is_empty(), "catalogues incomplets :\n{}", report.join("\n"));
    for (l, have, total) in coverage() {
        assert_eq!(have, total, "{l}");
    }
}

#[test]
fn placeholders_match_reference_and_format_cleanly() {
    ensure_loaded();
    let fr = variables(PRIMARY);
    let en = variables(FALLBACK);
    let sample = |name: &str| -> Arg {
        match name {
            "count" | "allowed" | "remaining" | "days" | "percent" | "used" | "limit" => Arg::Num(3.0),
            _ => Arg::Str(format!("<{name}>")),
        }
    };
    let mut problems = Vec::new();
    for l in LOCALES {
        let vars = variables(l);
        let b = bundle(l).unwrap();
        for (k, v) in &vars {
            let allowed: BTreeSet<String> = fr.get(k).into_iter().chain(en.get(k)).flatten().cloned().collect();
            let unknown: Vec<&String> = v.difference(&allowed).collect();
            if !unknown.is_empty() {
                problems.push(format!("{l}/{k} : variables inconnues {unknown:?}"));
            }
            // Formatage avec toutes les variables de la référence : aucune erreur de résolution.
            let mut args = FluentArgs::new();
            for name in &allowed {
                match sample(name) {
                    Arg::Num(n) => args.set(name.as_str(), FluentValue::from(n)),
                    Arg::Str(s) => args.set(name.as_str(), FluentValue::from(s)),
                }
            }
            let msg = b.get_message(k).unwrap();
            let mut errs = Vec::new();
            let out = b.format_pattern(msg.value().unwrap(), Some(&args), &mut errs);
            if !errs.is_empty() {
                problems.push(format!("{l}/{k} : {errs:?}"));
            }
            if out.trim().is_empty() {
                problems.push(format!("{l}/{k} : texte vide"));
            }
            if out.contains("{$") || out.contains("{ $") {
                problems.push(format!("{l}/{k} : variable non résolue dans « {out} »"));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn fallback_chain_and_unknown_keys() {
    ensure_loaded();
    let ja = I18n::new("ja-JP");
    assert_eq!(ja.locale(), "ja");
    assert!(ja.has_own("library-untitled-note"));
    assert_eq!(ja.t("clé-inexistante"), "clé-inexistante");
    // Une clé absente de la langue retombe sur l'anglais.
    let en_only = I18n::new("en");
    assert_eq!(en_only.t("library-untitled-note"), "Untitled note");
    assert_eq!(I18n::new("fr").t("library-untitled-note"), "Note sans titre");
}

#[test]
fn negotiation() {
    ensure_loaded();
    assert_eq!(negotiate("fr-CH"), "fr");
    assert_eq!(negotiate("pt_BR"), "pt");
    assert_eq!(negotiate("zh-TW"), "zh-Hant");
    assert_eq!(negotiate("zh-Hant-HK"), "zh-Hant");
    assert_eq!(negotiate("zh-CN"), "zh-Hans");
    assert_eq!(negotiate("zh"), "zh-Hans");
    assert_eq!(negotiate("no"), "nb");
    assert_eq!(negotiate("iw-IL"), "he");
    assert_eq!(negotiate("xx"), "en");
    assert_eq!(negotiate("ZH-hans"), "zh-Hans");
}

#[test]
fn plurals_dates_numbers_relative() {
    ensure_loaded();
    let fr = I18n::new("fr");
    let en = I18n::new("en");
    let ru = I18n::new("ru");
    assert_eq!(fr.t_args("relative-minutes-ago", &[("count", 1.into())]), "il y a 1 minute");
    assert_eq!(fr.t_args("relative-minutes-ago", &[("count", 5.into())]), "il y a 5 minutes");
    assert_eq!(en.format_relative(-2 * 3_600_000), "2 hours ago");
    assert_eq!(en.format_relative(30_000), "just now");
    assert_eq!(fr.format_relative(3 * 86_400_000), "dans 3 jours");
    // Russe : one / few / many.
    let r = |n: i64| ru.t_args("relative-minutes-ago", &[("count", n.into())]);
    assert_ne!(r(1), r(2));
    assert_ne!(r(2), r(5));
    assert_eq!(r(21).split(' ').nth(1), r(1).split(' ').nth(1));
    assert_eq!(fr.format_date(2026, 11, 13, 5, DateStyle::Long), "13 nov. 2026");
    assert_eq!(fr.format_date(2026, 11, 13, 5, DateStyle::Full), "13 novembre 2026");
    assert_eq!(en.format_date(2026, 11, 13, 5, DateStyle::Long), "Nov 13, 2026");
    assert!(I18n::new("ja").format_date(2026, 11, 13, 5, DateStyle::Long).contains("2026"));
    assert_eq!(fr.format_time(14, 5), "14:05");
    assert_eq!(en.format_time(14, 5), "2:05 PM");
    assert_eq!(en.format_time(0, 30), "12:30 AM");
    assert_eq!(fr.format_number(1234567.5, 2), "1\u{202f}234\u{202f}567,5");
    assert_eq!(en.format_number(1234567.25, 2), "1,234,567.25");
    assert_eq!(I18n::new("de").format_number(1234.0, 0), "1.234");
    assert_eq!(I18n::new("es").format_number(1234.0, 0), "1234");
    assert_eq!(fr.format_due(30_000), "< 1 min");
    assert_eq!(fr.format_due(4 * 86_400_000), "4 j");
    assert_eq!(fr.format_due(10 * 60_000), "10 min");
    assert_eq!(fr.format_due(5 * 3_600_000), "5 h");
    assert_eq!(fr.format_due(45 * 86_400_000), "1,5 mois");
    assert_eq!(en.format_due(400 * 86_400_000), "1.1 years");
    assert!(I18n::new("ar").is_rtl());
}

#[test]
fn audio_notice_aliases_resolve() {
    ensure_loaded();
    for k in [
        "recordingInProgressInAnotherNote", "recordingAlreadyActiveInAnotherTab", "errorRecordingNoPermissionsTitle", "errorRecordingNoMicrophoneTitle", "errorRecordingMicInUse",
        "errorRecordingFormatNotSupported", "errorRecordingCouldNotStart", "errorRecordingMicMuted", "errorRecordingMicUnavailable", "errorRecording", "errorPlayingRecording",
        "recordingStopped", "recordingInputSwitched", "recordingLowVolumeWarningTitle", "recordingNoAudioTitle", "recordingInactiveStopped", "recordingMeetingEnded",
        "recordingStoppedNoteDeleted", "recordingHasBeenDeleted", "recordingRecovered", "cannotDeleteNoteWhileRecording", "errorNoteChangeWhileRecording",
        "desktopRecordingDiscardTitle", "desktopUpdateRecordingInProgressBody", "versionHistoryRecordingInProgress", "errorRecordingNoSystemAudioTitle",
    ] {
        let target = audio_notice_key(k).unwrap_or_else(|| panic!("{k} sans correspondance"));
        assert!(keys(PRIMARY).contains(&target.to_string()), "{target}");
    }
    let i = I18n::new("en");
    assert_eq!(i.t_args("audio-input-from", &[("device", "USB".into())]), "Recording from USB");
}

#[test]
fn shell_catalogs_cover_every_locale_without_overlap() {
    ensure_loaded();
    let reference: BTreeSet<String> = shell_keys(PRIMARY).into_iter().collect();
    assert!(reference.len() > 600, "catalogue des coquilles chargé");
    let core: BTreeSet<String> = keys(PRIMARY).into_iter().collect();
    let overlap: Vec<&String> = reference.intersection(&core).collect();
    assert!(overlap.is_empty(), "clés communes cœur / coquilles : {overlap:?}");
    let mut report = Vec::new();
    for l in LOCALES {
        let src = shell_source(l).unwrap();
        let first = src.lines().next().unwrap();
        assert!(first.starts_with('#'), "{l} : en-tête");
        if !["fr", "en"].contains(l) {
            assert!(first.contains("MACHINE-TRANSLATED"), "{l} : brouillon non signalé");
        }
        let have: BTreeSet<String> = shell_keys(l).into_iter().collect();
        if have != reference {
            report.push(format!("{l} : manquantes {:?}, inconnues {:?}", reference.difference(&have).collect::<Vec<_>>(), have.difference(&reference).collect::<Vec<_>>()));
        }
    }
    assert!(report.is_empty(), "{}", report.join("\n"));
    for (l, have, total) in shell_coverage() {
        assert_eq!(have, total, "{l}");
    }
}

#[test]
fn shell_placeholders_match_and_format_cleanly() {
    ensure_loaded();
    let fr = variables_of("fr", shell_source(PRIMARY).unwrap());
    let en = variables_of("en", shell_source(FALLBACK).unwrap());
    let mut problems = Vec::new();
    for l in LOCALES {
        let vars = variables_of(l, shell_source(l).unwrap());
        let b = bundle(l).unwrap();
        for (k, v) in &vars {
            let allowed: BTreeSet<String> = fr.get(k).into_iter().chain(en.get(k)).flatten().cloned().collect();
            let unknown: Vec<&String> = v.difference(&allowed).collect();
            if !unknown.is_empty() {
                problems.push(format!("{l}/{k} : variables inconnues {unknown:?}"));
            }
            let mut args = FluentArgs::new();
            for name in &allowed {
                args.set(name.as_str(), FluentValue::from(if name == "count" || name.ends_with("count") || name == "n" { "3" } else { "x" }));
            }
            // Nombres : `count` et apparentés en nombre, pour exercer les pluriels.
            for name in allowed.iter().filter(|n| n.as_str() == "count" || n.ends_with("count") || n.as_str() == "n") {
                args.set(name.as_str(), FluentValue::from(3));
            }
            let msg = b.get_message(k).unwrap();
            let mut errs = Vec::new();
            let out = b.format_pattern(msg.value().unwrap(), Some(&args), &mut errs);
            if !errs.is_empty() {
                problems.push(format!("{l}/{k} : {errs:?}"));
            }
            if out.trim().is_empty() {
                problems.push(format!("{l}/{k} : texte vide"));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    // Même chaîne de repli que le cœur.
    assert_eq!(I18n::new("fr").t("settings-title"), "Réglages");
    assert_eq!(I18n::new("en-GB").t("settings-title"), "Settings");
    assert_ne!(I18n::new("de").t("settings-title"), "Settings", "traduit en allemand");
}

#[test]
fn runtime_catalogs_api() {
    ensure_loaded();
    // Les fichiers servis au Web sont ceux du dépôt : tout est chargé, rien ne manque.
    assert_eq!(loaded_catalogs().len(), LOCALES.len() * NAMESPACES.len());
    assert!(needed_catalogs("pt-BR").is_empty());
    assert_eq!(I18n::new("pt-BR").catalog_state(), CatalogState::Ready);
    assert_eq!(I18n::loaded_locales().len(), LOCALES.len());
    assert!(catalog_text("de", "core").is_some_and(|t| t.contains("library-untitled-note")));
    assert_eq!(catalog_text("de", "autre"), None);
    // Refus : langue ou espace inconnus, texte Fluent invalide.
    assert!(add_catalog("xx", "core", "a = b").is_err());
    assert!(add_catalog("fr", "autre", "a = b").is_err());
    assert!(I18n::add_catalog("fr", "core", "a = {").is_err());
    assert_eq!(I18n::new("fr").t("library-untitled-note"), "Note sans titre", "catalogue inchangé après un refus");
}
