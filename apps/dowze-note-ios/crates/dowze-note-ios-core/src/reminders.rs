//! Carte de rappel du calendrier en notification locale (`UNUserNotificationCenter`) : délai
//! avant le prochain réveil, contenu, action « Enregistrer ».

/// Catégorie et actions de la notification.
pub const CATEGORY: &str = "ch.dowzenote.reminder";
pub const ACTION_RECORD: &str = "ch.dowzenote.reminder.record";
pub const ACTION_JOIN: &str = "ch.dowzenote.reminder.join";
/// Identifiant unique : une seule notification de rappel programmée à la fois.
pub const REQUEST_ID: &str = "ch.dowzenote.reminder.next";

/// Délai (s) avant `next_wake_ms` ; `None` si absent ou passé de plus d'une minute (le rappel
/// passé est servi tout de suite par `ReminderTick`).
pub fn delay_seconds(next_wake_ms: Option<i64>, now_ms: i64) -> Option<f64> {
    let w = next_wake_ms?;
    if w + 60_000 < now_ms {
        return None;
    }
    Some(((w - now_ms) as f64 / 1000.0).max(1.0))
}

/// Contenu : (titre, corps) en français.
pub fn content(event_title: &str, minutes_until_start: i64) -> (String, String) {
    let title = if event_title.trim().is_empty() { crate::l10n::tk("ios-reminder-evenement").to_owned() } else { event_title.trim().to_owned() };
    let body = match minutes_until_start {
        m if m <= 0 => crate::l10n::tk("ios-reminder-commence-maintenant-touchez-enregistrer-prendre").to_owned(),
        1 => crate::l10n::tk("ios-reminder-commence-1-minute").to_owned(),
        m => crate::l10n::t_args("ios-reminder-starts-in", &[("minutes", m.into())]),
    };
    (title, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheduling() {
        assert_eq!(delay_seconds(None, 0), None);
        assert_eq!(delay_seconds(Some(10_000), 0), Some(10.0));
        assert_eq!(delay_seconds(Some(0), 30_000), Some(1.0));
        assert_eq!(delay_seconds(Some(0), 120_000), None);
        assert_eq!(content("  ", 5), ("Événement".to_string(), "Commence dans 5 minutes.".to_string()));
        assert!(content("Chimie", 0).1.starts_with("Commence maintenant"));
    }
}
