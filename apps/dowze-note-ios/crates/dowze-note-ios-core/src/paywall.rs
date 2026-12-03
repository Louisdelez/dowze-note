//! Feuille d'incitation (spec 43) à partir d'une décision de porte `nb_app::billing::Decision`.

use nb_app::billing::{Decision, Paywall};

/// Bouton de la feuille.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaywallButton {
    /// « Voir les offres » (achat dans l'app).
    Upgrade,
    /// « Restaurer les achats ».
    Restore,
    /// Organisation : pas d'achat, simple fermeture.
    Ok,
}

/// Feuille : titre, message, boutons.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub title: String,
    pub message: String,
    pub buttons: Vec<PaywallButton>,
    /// Offre suggérée (nom localisé, `AppCore::billing_upgrade_for`) : titre du bouton d'achat.
    pub upgrade_to: Option<String>,
}

impl Sheet {
    /// Libellé du bouton d'achat : « Passer à l'offre supérieure · Offre Étude » si une offre est
    /// suggérée, sinon « Voir les offres ».
    pub fn upgrade_label(&self) -> String {
        match &self.upgrade_to {
            Some(name) => format!("{} · {}", nb_app::i18n::t("billing-upgrade"), crate::l10n::t_args("ios-billing-plan", &[("plan", name.as_str().into())])),
            None => crate::l10n::t("ios-billing-voir-offres"),
        }
    }
}

/// `None` si l'action est permise (ou masquée : l'entrée n'est pas montrée).
pub fn sheet(d: &Decision) -> Option<Sheet> {
    let Decision::Paywall { paywall, contact_admin, upgrade } = d else { return None };
    let (title, mut message) = match paywall {
        Paywall::NoteLimit { limit, .. } => (crate::l10n::tk("ios-paywall-note-limit-title").to_owned(), crate::l10n::t_args("ios-paywall-note-limit", &[("limit", (*limit).into())])),
        Paywall::RecoverBlocked { limit } => (crate::l10n::tk("ios-paywall-recover-title").to_owned(), crate::l10n::t_args("ios-paywall-recover", &[("limit", (*limit).into())])),
        Paywall::Capability { .. } => (crate::l10n::tk("ios-paywall-fonction-offre-superieure").to_owned(), crate::l10n::tk("ios-paywall-cette-fonction-n-est-pas").to_owned()),
        Paywall::Quota { .. } => (crate::l10n::tk("ios-paywall-quota-atteint").to_owned(), crate::l10n::tk("ios-paywall-vous-avez-utilise-tout-quota").to_owned()),
        Paywall::HistoryLocked { unlocked_days } => (crate::l10n::tk("ios-paywall-history-title").to_owned(), crate::l10n::t_args("ios-paywall-history", &[("days", (*unlocked_days).into())])),
        Paywall::FlashcardLimit { remaining } => (crate::l10n::tk("ios-paywall-cards-title").to_owned(), crate::l10n::t_args("ios-paywall-cards", &[("remaining", (*remaining).into())])),
    };
    let buttons = if *contact_admin {
        message.push(' ');
        message.push_str(crate::l10n::tk("ios-paywall-contactez-administrateur-votre-organisation"));
        vec![PaywallButton::Ok]
    } else if *upgrade {
        vec![PaywallButton::Upgrade, PaywallButton::Restore]
    } else {
        vec![PaywallButton::Ok]
    };
    Some(Sheet { title, message, buttons, upgrade_to: None })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheets() {
        assert_eq!(sheet(&Decision::Allowed), None);
        assert_eq!(sheet(&Decision::Hidden), None);
        let s = sheet(&Decision::Paywall { paywall: Paywall::NoteLimit { limit: 5, allowed: 0 }, contact_admin: false, upgrade: true }).unwrap();
        assert_eq!(s.buttons, vec![PaywallButton::Upgrade, PaywallButton::Restore]);
        assert_eq!(s.upgrade_label(), crate::l10n::t("ios-billing-voir-offres"));
        let named = Sheet { upgrade_to: Some("Étude".into()), ..s.clone() };
        assert!(named.upgrade_label().contains("Étude"));
        assert!(s.message.contains('5'));
        let org = sheet(&Decision::Paywall { paywall: Paywall::Capability { capability: "ai_chat".into() }, contact_admin: true, upgrade: false }).unwrap();
        assert_eq!(org.buttons, vec![PaywallButton::Ok]);
        assert!(org.message.contains("administrateur"));
    }
}
