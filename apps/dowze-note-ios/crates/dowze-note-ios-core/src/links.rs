//! Liens `dowze-note://` (retours d'OAuth du calendrier, de Stripe, notes) et adresses du serveur
//! pour les requêtes du calendrier et de l'abonnement.

/// Schéma déclaré dans l'Info.plist (`CFBundleURLTypes`).
pub const SCHEME: &str = "dowze-note";

/// Lien reçu par la scène (`scene:openURLContexts:`) ou par la session web.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Link {
    /// `dowze-note://calendar-connected[?error=…]` → `CalendarCommand::OAuthReturned { url }`.
    CalendarConnected(String),
    /// `dowze-note://billing/success|cancel` → `BillingCommand::StripeReturned { url }`.
    Billing(String),
    /// `dowze-note://note/<id>` : ouvrir une note.
    Note(String),
    /// `dowze-note://auth/magic?token=…` (lien de connexion reçu par e-mail) → `POST
    /// /v1/auth/magic-link/verify`.
    MagicLink(String),
    Unknown,
}

/// Analyse d'une URL `dowze-note://…`.
pub fn parse(url: &str) -> Link {
    let Some(rest) = url.strip_prefix("dowze-note://") else { return Link::Unknown };
    let path = rest.split(['?', '#']).next().unwrap_or("");
    if path == "calendar-connected" || path.starts_with("calendar-connected/") {
        Link::CalendarConnected(url.into())
    } else if path.starts_with("billing/") {
        Link::Billing(url.into())
    } else if path == "auth/magic" {
        match query_param(url, "token") {
            Some(t) if !t.is_empty() => Link::MagicLink(t),
            _ => Link::Unknown,
        }
    } else if let Some(id) = path.strip_prefix("note/").filter(|i| !i.is_empty()) {
        Link::Note(id.into())
    } else {
        Link::Unknown
    }
}

/// Valeur d'un paramètre de requête (décodage `%XX` et `+`).
pub fn query_param(url: &str, name: &str) -> Option<String> {
    let q = url.split_once('?')?.1.split('#').next()?;
    q.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        (k == name).then(|| percent_decode(v))
    })
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| b.get(i + 1..i + 3)).flatten().and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match (b[i], hex) {
            (b'+', _) => out.push(b' '),
            (b'%', Some(v)) => {
                out.push(v);
                i += 2;
            }
            (c, _) => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// URL complète d'une requête : `path` relatif au serveur (adresse HTTP déduite de celle de la
/// synchronisation), sauf `external` (URL absolue, p. ex. flux ICS). `None` sans serveur.
pub fn request_url(sync_url: &str, path: &str, external: bool) -> Option<String> {
    if external {
        return (path.starts_with("https://") || path.starts_with("http://")).then(|| path.to_string());
    }
    let base = nb_app::learn::http_base(sync_url);
    if base.is_empty() {
        return None;
    }
    Some(format!("{}/{}", base.trim_end_matches('/'), path.trim_start_matches('/')))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_and_urls() {
        assert_eq!(parse("dowze-note://calendar-connected?error=denied"), Link::CalendarConnected("dowze-note://calendar-connected?error=denied".into()));
        assert_eq!(parse("dowze-note://billing/success?session=1"), Link::Billing("dowze-note://billing/success?session=1".into()));
        assert_eq!(parse("dowze-note://note/abc"), Link::Note("abc".into()));
        assert_eq!(parse("dowze-note://auth/magic?token=a%2Bb_c"), Link::MagicLink("a+b_c".into()));
        assert_eq!(parse("dowze-note://auth/magic"), Link::Unknown);
        assert_eq!(query_param("x://y?a=1&b=deux+mots", "b").as_deref(), Some("deux mots"));
        assert_eq!(query_param("x://y?a=%", "a").as_deref(), Some("%"));
        assert_eq!(parse("https://dowze-note.ch"), Link::Unknown);
        assert_eq!(request_url("ws://serveur:8080/v1/sync", "/v1/calendar/events", false).as_deref(), Some("http://serveur:8080/v1/calendar/events"));
        assert_eq!(request_url("wss://dowze-note.ch/v1/sync", "v1/me", false).as_deref(), Some("https://dowze-note.ch/v1/me"));
        assert_eq!(request_url("", "/v1/me", false), None);
        assert_eq!(request_url("", "https://cal.example/x.ics", true).as_deref(), Some("https://cal.example/x.ics"));
        assert_eq!(request_url("", "file:///etc", true), None);
    }
}
