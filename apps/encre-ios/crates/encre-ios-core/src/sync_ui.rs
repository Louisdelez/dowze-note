//! Réglages de la synchronisation (désactivée par défaut : adresse vide).

use nb_app::sync::{SyncRecord, SyncStatus};

/// Adresse saisie : `Ok(None)` = désactiver, `Ok(Some(url))` = serveur, `Err` = message.
pub fn validate_url(input: &str) -> Result<Option<String>, &'static str> {
    let s = input.trim();
    if s.is_empty() {
        return Ok(None);
    }
    if !(s.starts_with("ws://") || s.starts_with("wss://")) {
        return Err(crate::l10n::tk("ios-sync-adresse-doit-commencer-par-ws"));
    }
    if s.len() <= "wss://".len() || s.contains(char::is_whitespace) {
        return Err(crate::l10n::tk("ios-sync-adresse-incomplete"));
    }
    Ok(Some(s.to_owned()))
}

/// Ligne d'état affichée dans les réglages.
pub fn status_line(r: &SyncRecord) -> String {
    if !r.enabled || r.status == SyncStatus::Off {
        return crate::l10n::tk("ios-sync-desactivee-vos-notes-restent-cet").into();
    }
    let mut s = r.label.clone();
    if r.pending_ops > 0 {
        s.push_str(&format!(" · {}", crate::l10n::t_args("ios-sync-pending", &[("count", r.pending_ops.into())])));
    }
    if !r.peers.is_empty() {
        s.push_str(&format!(" · {}", crate::l10n::t_args("ios-sync-peers", &[("count", r.peers.len().into())])));
    }
    if let Some(e) = &r.last_error {
        s.push_str(&format!(" · {e}"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_and_status() {
        assert_eq!(validate_url("  "), Ok(None));
        assert_eq!(validate_url("ws://serveur.local:8080/sync"), Ok(Some("ws://serveur.local:8080/sync".into())));
        assert!(validate_url("http://x").is_err());
        assert!(validate_url("wss://").is_err());
        let off = SyncRecord { enabled: false, status: SyncStatus::Off, label: String::new(), url: String::new(), pending_ops: 0, peers: vec![], read_only: vec![], last_error: None };
        assert!(status_line(&off).starts_with("Désactivée"));
        let on = SyncRecord { enabled: true, status: SyncStatus::Offline, label: "Hors ligne".into(), pending_ops: 3, last_error: Some("connexion".into()), ..off };
        assert_eq!(status_line(&on), "Hors ligne · 3 modifications en attente · connexion");
    }
}
