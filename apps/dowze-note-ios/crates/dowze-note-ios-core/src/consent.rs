//! Accord pour l'IA (règle 5.1.2(i) de l'App Store) : avant le premier envoi de contenu à
//! Learn, au chat ou à l'analyse d'un syllabus, un écran explique que le contenu est transmis à
//! Anthropic pour traitement ; l'accord est enregistré (version du texte, date) et peut être
//! retiré dans les réglages. Les mineurs ont l'IA désactivée par défaut (politique du serveur).

use serde::{Deserialize, Serialize};

use crate::auth::Privacy;

/// Version du texte d'accord : la changer redemande l'accord.
pub const CONSENT_VERSION: u32 = 1;

/// Fonction qui envoie du contenu à l'IA.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiFeature {
    Learn,
    Chat,
    Syllabus,
}

/// Accord enregistré sur l'appareil.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Consent {
    pub version: u32,
    pub granted: bool,
    pub at_ms: i64,
}

impl Consent {
    pub fn grant(now_ms: i64) -> Consent {
        Consent { version: CONSENT_VERSION, granted: true, at_ms: now_ms }
    }
    pub fn withdraw(now_ms: i64) -> Consent {
        Consent { version: CONSENT_VERSION, granted: false, at_ms: now_ms }
    }
    /// Accord valable pour le texte actuel.
    pub fn valid(&self) -> bool {
        self.granted && self.version == CONSENT_VERSION
    }
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
    pub fn from_json(s: &str) -> Consent {
        serde_json::from_str(s).unwrap_or_default()
    }
}

/// Décision avant d'utiliser l'IA.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AiGate {
    /// Envoi permis.
    Allowed,
    /// Montrer l'écran d'accord.
    Ask,
    /// Mineur (13–15 ans) : IA désactivée par défaut ; l'écran d'accord propose de l'activer
    /// (`PATCH /v1/me {ai_enabled: true}`).
    OffByDefault,
    /// Interdit (moins de 13 ans, établissement) : clé du message.
    Blocked(&'static str),
}

/// Décision d'après l'accord local et le profil du serveur (`None` : profil pas encore lu).
pub fn gate(consent: &Consent, privacy: Option<&Privacy>) -> AiGate {
    if let Some(p) = privacy {
        match p.ai_restriction.as_deref() {
            Some("ai_disabled_minor_org") => return AiGate::Blocked("consent-blocked-org"),
            Some(r) if r.starts_with("ai_disabled") => return AiGate::Blocked("consent-blocked-minor"),
            _ => {}
        }
        if !p.ai_enabled {
            return if p.minor() { AiGate::OffByDefault } else if consent.valid() { AiGate::Allowed } else { AiGate::Ask };
        }
    }
    if consent.valid() {
        AiGate::Allowed
    } else {
        AiGate::Ask
    }
}

/// Clé du titre de l'écran d'accord selon la fonction.
pub fn title_key(f: AiFeature) -> &'static str {
    match f {
        AiFeature::Learn => "consent-title-learn",
        AiFeature::Chat => "consent-title-chat",
        AiFeature::Syllabus => "consent-title-syllabus",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn privacy(band: Option<&str>, ai: bool, restriction: Option<&str>) -> Privacy {
        Privacy { age_band: band.map(Into::into), ai_enabled: ai, ai_restriction: restriction.map(Into::into), ..Default::default() }
    }

    #[test]
    fn gates() {
        let none = Consent::default();
        let ok = Consent::grant(5);
        assert_eq!(gate(&none, None), AiGate::Ask);
        assert_eq!(gate(&ok, None), AiGate::Allowed);
        assert_eq!(gate(&ok, Some(&privacy(Some("adult"), true, None))), AiGate::Allowed);
        assert_eq!(gate(&none, Some(&privacy(Some("adult"), true, None))), AiGate::Ask);
        assert_eq!(gate(&ok, Some(&privacy(Some("minor"), false, None))), AiGate::OffByDefault);
        assert_eq!(gate(&ok, Some(&privacy(Some("child"), false, Some("ai_disabled_minor")))), AiGate::Blocked("consent-blocked-minor"));
        assert_eq!(gate(&ok, Some(&privacy(Some("minor"), false, Some("ai_disabled_minor_org")))), AiGate::Blocked("consent-blocked-org"));
        assert_eq!(gate(&Consent::withdraw(9), None), AiGate::Ask);
        let old = Consent { version: 0, granted: true, at_ms: 1 };
        assert!(!old.valid());
        assert_eq!(Consent::from_json(&ok.to_json()), ok);
        assert_eq!(Consent::from_json("n'importe quoi"), Consent::default());
    }
}
