//! Formulaire du graphe (feuille « Graphique ») : saisie des bornes et des fonctions.

/// Bornes « min, max » (ou « min ; max », « min..max ») ; vide = automatique.
pub fn parse_range(s: &str) -> Result<Option<(f64, f64)>, String> {
    let t = s.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("auto") {
        return Ok(None);
    }
    let parts: Vec<&str> = if t.contains("..") { t.splitn(2, "..").collect() } else { t.split([';', ',']).collect() };
    let nums: Vec<f64> = parts.iter().map(|p| number(p)).collect::<Option<Vec<_>>>().ok_or_else(|| crate::l10n::t_args("ios-graph-two-numbers", &[("input", t.into())]))?;
    match nums.as_slice() {
        [a, b] if a < b => Ok(Some((*a, *b))),
        [_, _] => Err(crate::l10n::tk("ios-graph-minimum-doit-etre-inferieur-maximum").into()),
        _ => Err(crate::l10n::t_args("ios-graph-two-numbers", &[("input", t.into())])),
    }
}

fn number(p: &str) -> Option<f64> {
    let p = p.trim().replace('−', "-").replace(' ', "");
    let (sign, body) = p.strip_prefix('-').map_or((1.0, p.as_str()), |r| (-1.0, r));
    let v = match body {
        "π" | "pi" => std::f64::consts::PI,
        b if b.ends_with('π') || b.ends_with("pi") => {
            let k = b.trim_end_matches('π').trim_end_matches("pi");
            k.parse::<f64>().ok()? * std::f64::consts::PI
        }
        b => b.parse::<f64>().ok()?,
    };
    v.is_finite().then_some(sign * v)
}

/// Libellé des bornes (« Automatique » ou « −10 … 10 »).
pub fn format_range(r: Option<(f64, f64)>) -> String {
    match r {
        None => crate::l10n::tk("ios-graph-automatique").into(),
        Some((a, b)) => format!("{} … {}", short(a), short(b)),
    }
}

fn short(v: f64) -> String {
    let s = if v.fract() == 0.0 && v.abs() < 1e9 { format!("{}", v as i64) } else { format!("{v:.3}").trim_end_matches('0').trim_end_matches('.').to_owned() };
    s.replace('-', "−")
}

/// Fonction saisie : vide refusé, au plus 2 fonctions.
pub fn accept_function(existing: usize, src: &str) -> Result<String, String> {
    let s = src.trim();
    if s.is_empty() {
        return Err(crate::l10n::tk("ios-graph-saisissez-expression-par-exemple-x").into());
    }
    if existing >= 2 {
        return Err(crate::l10n::tk("ios-graph-deux-fonctions-plus-par-graphique").into());
    }
    Ok(s.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        assert_eq!(parse_range(""), Ok(None));
        assert_eq!(parse_range("auto"), Ok(None));
        assert_eq!(parse_range("-10, 10"), Ok(Some((-10.0, 10.0))));
        assert_eq!(parse_range("−2 ; 3.5"), Ok(Some((-2.0, 3.5))));
        assert_eq!(parse_range("0..2π").map(|r| r.map(|(a, b)| (a, (b * 1000.0).round()))), Ok(Some((0.0, 6283.0))));
        assert!(parse_range("5, 1").is_err());
        assert!(parse_range("a, b").is_err());
        assert_eq!(format_range(Some((-10.0, 2.5))), "−10 … 2.5");
        assert_eq!(format_range(None), "Automatique");
    }

    #[test]
    fn functions() {
        assert_eq!(accept_function(0, " x^2 "), Ok("x^2".into()));
        assert!(accept_function(0, "  ").is_err());
        assert!(accept_function(2, "x").is_err());
    }
}
