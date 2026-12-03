//! E-mails : modèles FR / EN (Fluent, `locales/mail/*.ftl`, rédaction propre à Dowze Note) et
//! transports derrière le trait [`Mailer`].
//!
//! | Transport | Activation (environnement uniquement) |
//! |---|---|
//! | journal (développement, défaut) | `DOWZE_NOTE_MAIL_TRANSPORT=log` ou rien de configuré |
//! | SMTP (`lettre`, TLS rustls) | `DOWZE_NOTE_SMTP_URL` (`smtps://user:pass@hôte:465`, `smtp://hôte:587?tls=required`), `DOWZE_NOTE_MAIL_FROM` |
//! | API HTTP | `DOWZE_NOTE_MAIL_HTTP_URL`, `DOWZE_NOTE_MAIL_HTTP_TOKEN`, `DOWZE_NOTE_MAIL_HTTP_FORMAT` (`resend` par défaut : `{from,to,subject,text,html}` + `Authorization: Bearer` ; `postmark` : `{From,To,Subject,TextBody,HtmlBody}` + `X-Postmark-Server-Token`), `DOWZE_NOTE_MAIL_FROM` |
//!
//! `DOWZE_NOTE_MAIL_TRANSPORT` (`log`, `smtp`, `http`) force le choix ; sinon SMTP si `DOWZE_NOTE_SMTP_URL`
//! est défini, puis HTTP si `DOWZE_NOTE_MAIL_HTTP_URL` l'est.

use std::sync::Arc;

use async_trait::async_trait;
use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use parking_lot::Mutex;
use uuid::Uuid;

use crate::AppState;

/// E-mail.
#[derive(Clone, Debug, Default)]
pub struct Mail {
    /// Destinataire.
    pub to: String,
    /// Sujet.
    pub subject: String,
    /// Texte.
    pub body: String,
    /// Lien d'action éventuel (lien magique, vérification…).
    pub link: Option<String>,
    /// Version HTML (texte échappé, bouton d'action).
    pub html: Option<String>,
    /// Langue du message.
    pub locale: String,
}

/// Transport d'e-mails.
#[async_trait]
pub trait Mailer: Send + Sync + 'static {
    /// Envoie un message.
    async fn send(&self, mail: Mail) -> anyhow::Result<()>;
}

/// Écrit les messages dans le journal (développement).
pub struct LogMailer;

#[async_trait]
impl Mailer for LogMailer {
    async fn send(&self, mail: Mail) -> anyhow::Result<()> {
        tracing::info!(to = %mail.to, subject = %mail.subject, link = ?mail.link, "e-mail (journal de développement)\n{}", mail.body);
        Ok(())
    }
}

/// Garde les messages en mémoire (tests).
#[derive(Default)]
pub struct CaptureMailer {
    /// Messages envoyés.
    pub sent: Mutex<Vec<Mail>>,
}

impl CaptureMailer {
    /// Dernier message pour une adresse.
    pub fn last_for(&self, to: &str) -> Option<Mail> {
        self.sent.lock().iter().rev().find(|m| m.to == to).cloned()
    }
}

#[async_trait]
impl Mailer for CaptureMailer {
    async fn send(&self, mail: Mail) -> anyhow::Result<()> {
        self.sent.lock().push(mail);
        Ok(())
    }
}

// ------------------------------------------------------------------------------- transports

/// SMTP (`lettre`, TLS rustls, connexions réutilisées).
pub struct SmtpMailer {
    transport: lettre::AsyncSmtpTransport<lettre::Tokio1Executor>,
    from: lettre::message::Mailbox,
}

impl SmtpMailer {
    /// `url` : `smtps://user:pass@hôte:465`, `smtp://hôte:587?tls=required`, ou `smtp://hôte:port`
    /// sans TLS (puits local de test).
    pub fn new(url: &str, from: &str) -> anyhow::Result<Self> {
        let transport = lettre::AsyncSmtpTransport::<lettre::Tokio1Executor>::from_url(url)?.build();
        Ok(SmtpMailer { transport, from: from.parse()? })
    }
}

#[async_trait]
impl Mailer for SmtpMailer {
    async fn send(&self, mail: Mail) -> anyhow::Result<()> {
        use lettre::message::{header::ContentType, MultiPart, SinglePart};
        use lettre::AsyncTransport;
        let builder = lettre::Message::builder().from(self.from.clone()).to(mail.to.parse()?).subject(mail.subject.clone());
        let msg = match &mail.html {
            Some(h) => builder.multipart(
                MultiPart::alternative()
                    .singlepart(SinglePart::builder().header(ContentType::TEXT_PLAIN).body(mail.body.clone()))
                    .singlepart(SinglePart::builder().header(ContentType::TEXT_HTML).body(h.clone())),
            )?,
            None => builder.header(ContentType::TEXT_PLAIN).body(mail.body.clone())?,
        };
        self.transport.send(msg).await?;
        Ok(())
    }
}

/// Format de l'API HTTP.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpFormat {
    /// `{from, to: [..], subject, text, html}` et `Authorization: Bearer` (Resend et compatibles).
    Resend,
    /// `{From, To, Subject, TextBody, HtmlBody, MessageStream}` et `X-Postmark-Server-Token`.
    Postmark,
}

/// Prestataire par API HTTP.
pub struct HttpMailer {
    http: reqwest::Client,
    url: String,
    token: String,
    from: String,
    format: HttpFormat,
}

impl HttpMailer {
    /// Nouveau transport.
    pub fn new(http: reqwest::Client, url: String, token: String, from: String, format: HttpFormat) -> Self {
        HttpMailer { http, url, token, from, format }
    }
}

#[async_trait]
impl Mailer for HttpMailer {
    async fn send(&self, mail: Mail) -> anyhow::Result<()> {
        let req = match self.format {
            HttpFormat::Resend => self
                .http
                .post(&self.url)
                .bearer_auth(&self.token)
                .json(&serde_json::json!({ "from": self.from, "to": [mail.to], "subject": mail.subject, "text": mail.body, "html": mail.html })),
            HttpFormat::Postmark => self.http.post(&self.url).header("X-Postmark-Server-Token", &self.token).header("Accept", "application/json").json(&serde_json::json!({
                "From": self.from, "To": mail.to, "Subject": mail.subject, "TextBody": mail.body, "HtmlBody": mail.html, "MessageStream": "outbound",
            })),
        };
        let r = req.send().await?;
        if !r.status().is_success() {
            anyhow::bail!("envoi refusé par l'API : {}", r.status());
        }
        Ok(())
    }
}

/// Transport choisi par l'environnement (voir l'en-tête du module).
pub fn from_env(http: &reqwest::Client) -> Arc<dyn Mailer> {
    let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
    let from = var("DOWZE_NOTE_MAIL_FROM").unwrap_or_else(|| "Dowze Note <no-reply@localhost>".into());
    let choice = var("DOWZE_NOTE_MAIL_TRANSPORT").unwrap_or_else(|| {
        if var("DOWZE_NOTE_SMTP_URL").is_some() {
            "smtp".into()
        } else if var("DOWZE_NOTE_MAIL_HTTP_URL").is_some() {
            "http".into()
        } else {
            "log".into()
        }
    });
    let built: anyhow::Result<Arc<dyn Mailer>> = match choice.as_str() {
        "smtp" => var("DOWZE_NOTE_SMTP_URL").ok_or_else(|| anyhow::anyhow!("DOWZE_NOTE_SMTP_URL absent")).and_then(|u| Ok(Arc::new(SmtpMailer::new(&u, &from)?) as Arc<dyn Mailer>)),
        "http" => match (var("DOWZE_NOTE_MAIL_HTTP_URL"), var("DOWZE_NOTE_MAIL_HTTP_TOKEN")) {
            (Some(url), Some(token)) => {
                let format = if var("DOWZE_NOTE_MAIL_HTTP_FORMAT").as_deref() == Some("postmark") { HttpFormat::Postmark } else { HttpFormat::Resend };
                Ok(Arc::new(HttpMailer::new(http.clone(), url, token, from, format)))
            }
            _ => Err(anyhow::anyhow!("DOWZE_NOTE_MAIL_HTTP_URL et DOWZE_NOTE_MAIL_HTTP_TOKEN requis")),
        },
        _ => Ok(Arc::new(LogMailer)),
    };
    built.unwrap_or_else(|e| {
        tracing::warn!(error = %e, "transport d'e-mails mal configuré : repli sur le journal");
        Arc::new(LogMailer)
    })
}

// ------------------------------------------------------------------------------- modèles

/// Modèle d'e-mail (champs : valeurs insérées dans le texte).
#[derive(Clone, Debug)]
#[allow(missing_docs)]
pub enum Template {
    /// Lien magique de connexion.
    SignIn { link: String },
    /// Vérification de l'adresse.
    VerifyEmail { link: String },
    /// Nouveau mot de passe.
    PasswordReset { link: String },
    /// Adresse de secours.
    RecoveryEmail { link: String },
    /// Suppression du compte programmée (`at_ms` : effacement).
    DeletionScheduled { at_ms: i64 },
    /// Suppression annulée par une reconnexion.
    DeletionCancelled,
    /// Export prêt.
    ExportReady { link: String, days: i64 },
    /// Invitation dans une organisation.
    OrgInvite { org: String, link: String },
    /// Rappel d'invitation.
    OrgInviteReminder { org: String, link: String },
    /// Note partagée avec un compte existant.
    NoteShared { title: String, sender: String, message: Option<String>, link: String },
    /// Invitation à une note (sans compte).
    NoteInvite { title: String, sender: String, message: Option<String>, link: String },
    /// Consentement MCP.
    McpConsent { link: String },
    /// Établissement : export d'un élève prêt (à l'administrateur).
    SchoolExportReady { student: String, link: String, days: i64 },
    /// Établissement : l'élève est prévenu d'un export.
    SchoolExportNotice { org: String },
    /// Établissement : l'élève est prévenu d'un effacement.
    SchoolErasure { org: String, at_ms: i64 },
}

impl Template {
    fn key(&self) -> &'static str {
        match self {
            Template::SignIn { .. } => "sign-in",
            Template::VerifyEmail { .. } => "verify-email",
            Template::PasswordReset { .. } => "password-reset",
            Template::RecoveryEmail { .. } => "recovery-email",
            Template::DeletionScheduled { .. } => "deletion-scheduled",
            Template::DeletionCancelled => "deletion-cancelled",
            Template::ExportReady { .. } => "export-ready",
            Template::OrgInvite { .. } => "org-invite",
            Template::OrgInviteReminder { .. } => "org-invite-reminder",
            Template::NoteShared { .. } => "note-shared",
            Template::NoteInvite { .. } => "note-invite",
            Template::McpConsent { .. } => "mcp-consent",
            Template::SchoolExportReady { .. } => "school-export-ready",
            Template::SchoolExportNotice { .. } => "school-export-notice",
            Template::SchoolErasure { .. } => "school-erasure",
        }
    }

    /// Clés de tous les modèles (tests de complétude).
    pub const KEYS: [&'static str; 15] = [
        "sign-in", "verify-email", "password-reset", "recovery-email", "deletion-scheduled", "deletion-cancelled", "export-ready", "org-invite", "org-invite-reminder",
        "note-shared", "note-invite", "mcp-consent", "school-export-ready", "school-export-notice", "school-erasure",
    ];
}

/// Langues des e-mails ; toute autre langue reçoit l'anglais.
pub const MAIL_LOCALES: [&str; 2] = ["fr", "en"];

fn bundle(locale: &str) -> &'static FluentBundle<FluentResource> {
    use std::sync::OnceLock;
    static FR: OnceLock<FluentBundle<FluentResource>> = OnceLock::new();
    static EN: OnceLock<FluentBundle<FluentResource>> = OnceLock::new();
    let make = |tag: &str, src: &'static str| {
        let lang: unic_langid::LanguageIdentifier = tag.parse().expect("langue");
        let mut b = FluentBundle::new_concurrent(vec![lang]);
        b.set_use_isolating(false);
        b.add_resource(FluentResource::try_new(src.to_string()).expect("catalogue d'e-mails")).expect("catalogue d'e-mails");
        b
    };
    if locale == "fr" {
        FR.get_or_init(|| make("fr", include_str!("../locales/mail/fr.ftl")))
    } else {
        EN.get_or_init(|| make("en", include_str!("../locales/mail/en.ftl")))
    }
}

/// Langue d'e-mail d'un code de langue (`fr-CA` → `fr`, autre → `en`).
pub fn mail_locale(tag: &str) -> &'static str {
    if tag.to_ascii_lowercase().starts_with("fr") {
        "fr"
    } else {
        "en"
    }
}

fn msg(locale: &str, id: &str, args: &FluentArgs) -> Option<String> {
    let b = bundle(locale);
    let m = b.get_message(id)?;
    let mut errs = Vec::new();
    let s = b.format_pattern(m.value()?, Some(args), &mut errs);
    errs.is_empty().then(|| s.into_owned())
}

/// Date lisible d'un instant (UTC) dans la langue de l'e-mail.
pub fn format_date(locale: &str, at_ms: i64) -> String {
    use chrono::Datelike;
    let d = chrono::DateTime::from_timestamp_millis(at_ms).unwrap_or_default().date_naive();
    const FR: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
    const EN: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let m = d.month0() as usize;
    if locale == "fr" {
        format!("{} {} {}", d.day(), FR[m], d.year())
    } else {
        format!("{} {}, {}", EN[m], d.day(), d.year())
    }
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Compose un e-mail (texte et HTML) dans la langue `locale` (`fr`, sinon anglais).
pub fn render(to: &str, locale: &str, name: Option<&str>, t: &Template) -> Mail {
    let locale = mail_locale(locale);
    let mut a = FluentArgs::new();
    let (link, message, sender) = match t {
        Template::SignIn { link } | Template::VerifyEmail { link } | Template::PasswordReset { link } | Template::RecoveryEmail { link } | Template::McpConsent { link } => (Some(link.clone()), None, None),
        Template::DeletionScheduled { at_ms } => {
            a.set("date", format_date(locale, *at_ms));
            (None, None, None)
        }
        Template::DeletionCancelled => (None, None, None),
        Template::ExportReady { link, days } => {
            a.set("days", FluentValue::from(*days));
            (Some(link.clone()), None, None)
        }
        Template::OrgInvite { org, link } | Template::OrgInviteReminder { org, link } => {
            a.set("org", org.clone());
            (Some(link.clone()), None, None)
        }
        Template::NoteShared { title, sender, message, link } | Template::NoteInvite { title, sender, message, link } => {
            a.set("title", title.clone());
            a.set("sender", sender.clone());
            (Some(link.clone()), message.clone().filter(|m| !m.trim().is_empty()), Some(sender.clone()))
        }
        Template::SchoolExportReady { student, link, days } => {
            a.set("student", student.clone());
            a.set("days", FluentValue::from(*days));
            (Some(link.clone()), None, None)
        }
        Template::SchoolExportNotice { org } => {
            a.set("org", org.clone());
            (None, None, None)
        }
        Template::SchoolErasure { org, at_ms } => {
            a.set("org", org.clone());
            a.set("date", format_date(locale, *at_ms));
            (None, None, None)
        }
    };
    let k = t.key();
    let subject = msg(locale, &format!("{k}-subject"), &a).unwrap_or_else(|| "Dowze Note".into());
    let body = msg(locale, &format!("{k}-body"), &a).unwrap_or_default();
    let action = msg(locale, &format!("{k}-action"), &a);
    let mut na = FluentArgs::new();
    let greeting = match name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) => {
            na.set("name", n.to_string());
            msg(locale, "mail-greeting-named", &na)
        }
        None => msg(locale, "mail-greeting", &na),
    }
    .unwrap_or_default();
    let footer = msg(locale, "mail-footer", &na).unwrap_or_default();
    let fallback = msg(locale, "mail-link-fallback", &na).unwrap_or_default();
    let quoted = match (&message, &sender) {
        (Some(m), Some(s)) => {
            let mut sa = FluentArgs::new();
            sa.set("sender", s.clone());
            Some((msg(locale, "mail-personal-message", &sa).unwrap_or_default(), m.clone()))
        }
        _ => None,
    };
    // Texte.
    let mut text = format!("{greeting}\n\n{body}\n");
    if let Some((label, m)) = &quoted {
        text.push_str(&format!("\n{label}\n> {}\n", m.replace('\n', "\n> ")));
    }
    if let Some(l) = &link {
        let sep = if locale == "fr" { " : " } else { ": " };
        text.push_str(&format!("\n{}{sep}{l}\n", action.clone().unwrap_or_default()));
    }
    text.push_str(&format!("\n—\n{footer}\n"));
    // HTML.
    let paras: String = body.split("\n\n").map(|p| format!("<p>{}</p>", esc(p.trim()))).collect();
    let mut html = format!(
        "<!doctype html><html lang=\"{locale}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>{}</title></head>\
<body style=\"font-family:-apple-system,system-ui,sans-serif;max-width:560px;margin:0 auto;padding:24px;color:#1d1d1f\"><p>{}</p>{paras}",
        esc(&subject),
        esc(&greeting)
    );
    if let Some((label, m)) = &quoted {
        html.push_str(&format!("<p>{}</p><blockquote style=\"border-left:3px solid #ccc;margin:0;padding-left:12px\">{}</blockquote>", esc(label), esc(m).replace('\n', "<br>")));
    }
    if let Some(l) = &link {
        html.push_str(&format!(
            "<p><a href=\"{0}\" style=\"display:inline-block;padding:12px 20px;border-radius:8px;background:#1d1d1f;color:#fff;text-decoration:none\">{1}</a></p><p style=\"font-size:13px;color:#666\">{2}<br><a href=\"{0}\">{0}</a></p>",
            esc(l),
            esc(&action.clone().unwrap_or_else(|| l.clone())),
            esc(&fallback)
        ));
    }
    html.push_str(&format!("<hr style=\"border:none;border-top:1px solid #ddd\"><p style=\"font-size:12px;color:#666\">{}</p></body></html>", esc(&footer)));
    Mail { to: to.to_string(), subject, body: text, link, html: Some(html), locale: locale.to_string() }
}

/// Langue et nom d'un destinataire connu (sinon `fallback_locale`, puis `fr`).
async fn recipient(st: &AppState, to: &str, fallback_locale: Option<&str>) -> (String, Option<String>) {
    let row: Option<(String, String)> = sqlx::query_as("select locale, display_name from users where email = $1 and deleted_at_ms is null").bind(to).fetch_optional(&st.db).await.ok().flatten();
    match row {
        Some((l, n)) => (l, Some(n)),
        None => (fallback_locale.unwrap_or("fr").to_string(), None),
    }
}

/// Compose dans la langue du destinataire et envoie. Les erreurs de transport sont journalisées
/// (l'action de l'utilisateur ne doit pas échouer pour un e-mail) et renvoyées.
pub async fn send(st: &AppState, to: &str, t: Template, fallback_locale: Option<&str>) -> anyhow::Result<()> {
    let (locale, name) = recipient(st, to, fallback_locale).await;
    let m = render(to, &locale, name.as_deref(), &t);
    let r = st.mailer.send(m).await;
    if let Err(e) = &r {
        tracing::warn!(error = %e, template = t.key(), "envoi d'e-mail en échec");
    }
    r
}

/// Langue d'un utilisateur (pour les e-mails envoyés en son nom : invitations, partages).
pub async fn user_locale(st: &AppState, user: Uuid) -> Option<String> {
    sqlx::query_scalar("select locale from users where user_id = $1").bind(user).fetch_optional(&st.db).await.ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_renders_in_both_languages() {
        let samples = [
            Template::SignIn { link: "https://x/l".into() },
            Template::VerifyEmail { link: "https://x/l".into() },
            Template::PasswordReset { link: "https://x/l".into() },
            Template::RecoveryEmail { link: "https://x/l".into() },
            Template::DeletionScheduled { at_ms: 1_797_000_000_000 },
            Template::DeletionCancelled,
            Template::ExportReady { link: "https://x/e".into(), days: 7 },
            Template::OrgInvite { org: "Collège".into(), link: "dowze-note://o".into() },
            Template::OrgInviteReminder { org: "Collège".into(), link: "dowze-note://o".into() },
            Template::NoteShared { title: "Chimie".into(), sender: "Léa".into(), message: Some("Pour demain <b>".into()), link: "https://x/n".into() },
            Template::NoteInvite { title: "Chimie".into(), sender: "Léa".into(), message: None, link: "https://x/n".into() },
            Template::McpConsent { link: "https://x/c".into() },
            Template::SchoolExportReady { student: "Alex".into(), link: "https://x/e".into(), days: 1 },
            Template::SchoolExportNotice { org: "Collège".into() },
            Template::SchoolErasure { org: "Collège".into(), at_ms: 1_797_000_000_000 },
        ];
        assert_eq!(samples.len(), Template::KEYS.len());
        for l in MAIL_LOCALES {
            for t in &samples {
                assert!(Template::KEYS.contains(&t.key()));
                let m = render("a@b.c", l, Some("Sam"), t);
                assert!(!m.subject.is_empty() && m.subject != "Dowze Note", "{l}/{}", t.key());
                assert!(!m.body.contains("{ $") && !m.body.contains('{'), "{l}/{} : {}", t.key(), m.body);
                let html = m.html.unwrap();
                assert!(!html.contains("<b>"), "HTML échappé");
                if let Some(link) = &m.link {
                    assert!(m.body.contains(link.as_str()) && html.contains(link.as_str()));
                }
            }
        }
        let fr = render("a@b.c", "fr-CA", None, &Template::ExportReady { link: "https://x".into(), days: 1 });
        assert!(fr.body.contains("1 jour.") && fr.body.starts_with("Bonjour,"), "{}", fr.body);
        let en = render("a@b.c", "de", Some("Kim"), &Template::DeletionScheduled { at_ms: 1_797_000_000_000 });
        assert!(en.body.starts_with("Hello Kim,") && en.body.contains("2026"), "{}", en.body);
    }
}
