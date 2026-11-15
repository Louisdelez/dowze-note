//! Révision des cartes d'étude : boutons de notation et progression.

use nb_app::study::ReviewRecord;

/// Libellés des quatre notes (0 Again … 3 Easy) dans l'ordre des boutons.
/// Clés des quatre notes de révision.
pub const RATINGS: [&str; 4] = ["ios-study-revoir", "ios-study-difficile", "ios-study-bien", "ios-study-facile"];

/// Boutons : (note, libellé, prochaine échéance).
pub fn rating_buttons(r: &ReviewRecord) -> Vec<(u8, String, String)> {
    if !r.revealed || r.card.is_none() {
        return Vec::new();
    }
    (0..4u8).map(|i| (i, crate::l10n::tk(RATINGS[i as usize]).to_owned(), r.previews[i as usize].clone())).collect()
}

/// « 3 / 12 » (cartes vues / total de la séance).
pub fn progress(r: &ReviewRecord) -> String {
    format!("{} / {}", r.done, r.done + r.remaining)
}

/// Séance terminée.
pub fn finished(r: &ReviewRecord) -> bool {
    r.card.is_none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_app::study::CardRecord;

    #[test]
    fn buttons_after_reveal() {
        let card = CardRecord { id: "1:2".into(), front: "Q".into(), back: "R".into(), suspended: false };
        let mut r = ReviewRecord { deck: "1:1".into(), deck_name: "Bio".into(), card: Some(card), revealed: false, remaining: 9, done: 3, previews: ["1 min".into(), "6 min".into(), "10 min".into(), "4 j".into()] };
        assert!(rating_buttons(&r).is_empty());
        r.revealed = true;
        let b = rating_buttons(&r);
        assert_eq!((b.len(), b[3].1.as_str(), b[3].2.as_str()), (4, "Facile", "4 j"));
        assert_eq!(progress(&r), "3 / 12");
        r.card = None;
        assert!(finished(&r));
    }
}
