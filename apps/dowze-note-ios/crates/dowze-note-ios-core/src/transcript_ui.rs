//! Libellés du panneau Transcriptions (états de section, modèles, sous-titres en direct) à
//! partir des valeurs simples de `nb_app::transcribe` (états `section_state`, avancement).

/// État d'une section (`section_state`) en français, avec l'avancement.
pub fn section_status(state: u8, progress: f32, error: &str) -> String {
    let pct = (progress.clamp(0.0, 1.0) * 100.0).round() as u32;
    match state {
        1 => crate::l10n::tk("ios-transcript-file-attente").into(),
        2 => crate::l10n::t_args("ios-transcript-downloading-model", &[("pct", pct.into())]),
        3 => crate::l10n::tk("ios-transcript-chargement-modele").into(),
        4 => crate::l10n::t_args("ios-transcript-transcribing", &[("pct", pct.into())]),
        5 => crate::l10n::tk("ios-transcript-prete").into(),
        6 => crate::l10n::tk("ios-transcript-aucune-parole-detectee").into(),
        7 if !error.is_empty() => crate::l10n::t_args("ios-transcript-failed-reason", &[("error", error.into())]),
        7 => crate::l10n::tk("ios-transcript-echec").into(),
        8 => crate::l10n::tk("ios-transcript-annulee").into(),
        _ => crate::l10n::tk("ios-transcript-pas-encore-transcrit").into(),
    }
}

/// La section peut être lancée (rien, échec, annulée) ou annulée (en cours).
pub fn can_start(state: u8) -> bool {
    matches!(state, 0 | 7 | 8)
}
pub fn can_cancel(state: u8) -> bool {
    (1..=4).contains(&state)
}

/// Modèle (`ModelRecord` : 0 absent, 1 partiel, 2 téléchargement, 3 prêt, 4 échec).
pub fn model_status(id: &str, size_mb: u32, state: u8, progress: f32, selected: bool) -> String {
    let pct = (progress.clamp(0.0, 1.0) * 100.0).round() as u32;
    let s = match state {
        1 => crate::l10n::t_args("ios-transcript-model-paused", &[("pct", pct.into())]),
        2 => crate::l10n::t_args("ios-transcript-model-downloading", &[("pct", pct.into())]),
        3 => crate::l10n::tk("ios-transcript-model-ready").into(),
        4 => crate::l10n::tk("ios-transcript-model-failed").into(),
        _ => crate::l10n::tk("ios-transcript-model-to-download").into(),
    };
    format!("{}{}", if selected { "✓ " } else { "" }, crate::l10n::t_args("ios-transcript-model-line", &[("id", id.into()), ("size", size_mb.into()), ("state", s.into())]))
}

/// Sous-titres en direct : dernières lignes (stable + provisoire), au plus `max_chars`.
pub fn caption(stable: &str, tail: &str, max_chars: usize) -> String {
    let joined = format!("{} {}", stable.split("\n\n").last().unwrap_or("").trim(), tail.trim()).trim().to_owned();
    let n = joined.chars().count();
    if n <= max_chars {
        return joined;
    }
    let cut: String = joined.chars().skip(n - max_chars).collect();
    format!("…{}", cut.trim_start())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(section_status(4, 0.426, ""), "Transcription… 43 %");
        assert_eq!(section_status(7, 0.0, "modèle absent"), "Échec : modèle absent");
        assert!(can_start(0) && can_start(8) && !can_start(5));
        assert!(can_cancel(2) && !can_cancel(5));
        assert_eq!(model_status("base", 142, 2, 0.5, true), "✓ base — 142 Mo, téléchargement… 50 %");
        assert_eq!(caption("Premier paragraphe.\n\nDeuxième", "en cours", 100), "Deuxième en cours");
        assert_eq!(caption("", "abcdef", 3), "…def");
    }
}
