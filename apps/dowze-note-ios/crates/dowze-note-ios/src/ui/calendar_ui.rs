//! Calendrier : connexion (Google, Microsoft par `ASWebAuthenticationSession`, lien ICS), bloc
//! « À venir » avec ses actions, carte de rappel, import de syllabus (sélecteur de documents →
//! analyse par le serveur → relecture → « Ajouter le cours »).

use dowze_note_ios_core::l10n::tk;
use nb_app::calendar::{CalendarCommand, CalendarReply, ConnectionState, HomeState};
use nb_calendar::agenda::{PrimaryAction, Timing};
use nb_calendar::syllabus::{ImportSource, Phase};
use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_ui_kit::{UIFontTextStyleBody, UIFontTextStyleCallout, UIFontTextStyleFootnote, UIStackView};

use super::list_panel::ListPanel;
use super::util;
use crate::app::state::{self, Change};
use crate::services::{self, calendar};

fn time_of(ms: i64) -> String {
    nb_app::library::format_date(ms, nb_app::now_ms(), true)
}

fn timing(t: &Timing, minutes: i64) -> String {
    match t {
        Timing::HappeningNow => tk("ios-calendar-cours-2").into(),
        Timing::StartingSoon => dowze_note_ios_core::l10n::t_args("ios-calendar-in-minutes", &[("minutes", minutes.into())]),
        Timing::Later => String::new(),
        Timing::Ended => tk("ios-calendar-termine").into(),
    }
}

/// Panneau « Calendrier » (bibliothèque).
pub fn calendar_panel(mtm: MainThreadMarker) -> Retained<ListPanel> {
    let panel = ListPanel::new(mtm, tk("ios-calendar-calendrier"), |p, stack| {
        let now = nb_app::now_ms();
        let Some(v) = state::with(|a| a.core.calendar_view(now)) else {
            p.text(stack, tk("ios-calendar-calendrier-indisponible"), unsafe { UIFontTextStyleBody });
            return;
        };
        if let Some(card) = &v.reminder {
            p.header(stack, &card.title);
            p.text(stack, &format!("{} – {}", time_of(card.start_ms), time_of(card.end_ms)), unsafe { UIFontTextStyleFootnote });
            if card.needs_consent_modal {
                p.text(stack, tk("ios-calendar-pensez-prevenir-participants-avant-enregistrer"), unsafe { UIFontTextStyleCallout });
            }
            p.row(stack, tk("ios-common-enregistrer"), tk("ios-calendar-ouvre-note-lance-enregistrement"), "record.circle", Some(Box::new(|| {
                calendar(CalendarCommand::ReminderRecord);
            })), None);
            if card.join_url.is_some() {
                p.row(stack, tk("ios-calendar-rejoindre-reunion"), "", "video", Some(Box::new(|| {
                    calendar(CalendarCommand::ReminderJoin);
                })), None);
            }
            p.row(stack, tk("ios-calendar-ignorer"), "", "xmark", Some(Box::new(|| {
                calendar(CalendarCommand::ReminderDismiss);
            })), None);
        }
        connection_section(p, stack, &v);
        p.header(stack, &dowze_note_ios_core::l10n::t_args("ios-calendar-upcoming", &[("day", v.day.label.as_str().into())]));
        match v.home {
            HomeState::Loading => p.text(stack, tk("ios-calendar-chargement-evenements"), unsafe { UIFontTextStyleFootnote }),
            HomeState::NoEvents => p.text(stack, tk("ios-calendar-aucun-evenement-venir"), unsafe { UIFontTextStyleFootnote }),
            HomeState::NoAccess => p.text(stack, tk("ios-calendar-compte-connecte-ne-donne-pas"), unsafe { UIFontTextStyleFootnote }),
            HomeState::Reconnect => p.text(stack, tk("ios-calendar-acces-calendrier-expire-reconnectez"), unsafe { UIFontTextStyleFootnote }),
            HomeState::LoadFailed => p.text(stack, tk("ios-calendar-impossible-charger-evenements"), unsafe { UIFontTextStyleFootnote }),
            _ => {}
        }
        let items = if v.day.items.is_empty() && v.day.day_offset == 0 { v.upcoming.clone() } else { v.day.items.clone() };
        for it in items {
            let o = &it.occurrence;
            let when = if o.all_day { tk("ios-calendar-toute-journee").to_owned() } else { time_of(o.start_ms) };
            let t = timing(&it.timing, it.minutes_until_start);
            let sub = if t.is_empty() { when } else { format!("{when} · {t}") };
            let key = o.event_key.clone();
            let (title, symbol) = match &it.action {
                PrimaryAction::OpenNote { .. } => (o.title.clone(), "doc.text"),
                PrimaryAction::Record => (o.title.clone(), "record.circle"),
                PrimaryAction::StartNote => (o.title.clone(), "square.and.pencil"),
            };
            let record = matches!(it.action, PrimaryAction::Record);
            p.row(stack, &title, &sub, symbol, Some(Box::new(move || {
                if let CalendarReply::Note { note_id, .. } = calendar(CalendarCommand::NewNoteForEvent { event_key: key.clone() }) {
                    if record {
                        services::open_note_and_record(&note_id);
                    }
                }
            })), None);
        }
        let off = v.day.day_offset;
        if off > 0 {
            p.row(stack, tk("ios-calendar-jour-precedent"), "", "chevron.left", Some(Box::new(move || {
                calendar(CalendarCommand::ShowDay { offset: off - 1 });
            })), None);
        }
        p.row(stack, tk("ios-calendar-jour-suivant"), "", "chevron.right", Some(Box::new(move || {
            calendar(CalendarCommand::ShowDay { offset: off + 1 });
        })), None);
        syllabus_section(p, stack, &v);
    });
    panel.reload_on(|c| matches!(c, Change::Calendar));
    calendar(CalendarCommand::Refresh);
    panel
}

fn connection_section(p: &ListPanel, stack: &UIStackView, v: &nb_app::calendar::CalendarView) {
    p.header(stack, tk("ios-calendar-comptes"));
    match &v.connection {
        ConnectionState::Connecting { provider } => p.text(stack, &dowze_note_ios_core::l10n::t_args("ios-calendar-connecting", &[("provider", provider.as_str().into())]), unsafe { UIFontTextStyleFootnote }),
        ConnectionState::Error { reason } => p.text(stack, &dowze_note_ios_core::l10n::t_args("ios-calendar-connect-error", &[("reason", reason.as_str().into())]), unsafe { UIFontTextStyleFootnote }),
        _ => {}
    }
    for c in &v.connections {
        let id = c.connection_id.clone();
        let weak = p.weak();
        let name = format!("{} · {}", provider_name(&c.provider), c.account_email);
        let health = match c.health.as_str() {
            "revoked" => tk("ios-calendar-reconnecter"),
            "no_access" => tk("ios-calendar-sans-acces-agenda"),
            "refresh_failing" => "Synchronisation en échec",
            _ => tk("ios-calendar-connecte"),
        };
        p.row(stack, &name, health, "calendar", Some(Box::new(move || {
            let Some(vc) = weak.load() else { return };
            let id = id.clone();
            util::confirm(&vc, tk("ios-calendar-deconnecter-ce-calendrier"), tk("ios-calendar-evenements-ce-compte-ne-seront"), tk("ios-calendar-deconnecter"), move || {
                calendar(CalendarCommand::Disconnect { connection_id: id.clone() });
            });
        })), None);
    }
    if let Some(ics) = &v.ics {
        p.row(stack, &dowze_note_ios_core::l10n::t_args("ios-calendar-ics-link", &[("host", ics.host.as_str().into())]), tk("ios-calendar-toucher-retirer"), "link", Some(Box::new(|| {
            calendar(CalendarCommand::DisconnectIcs);
        })), None);
    }
    for (prov, label) in [("google", tk("ios-calendar-connecter-google-agenda")), ("microsoft", tk("ios-calendar-connecter-outlook-microsoft"))] {
        if v.connections.iter().any(|c| c.provider == prov) {
            continue;
        }
        p.row(stack, label, "", "person.crop.circle.badge.plus", Some(Box::new(move || {
            calendar(CalendarCommand::Connect { provider: prov.into(), return_to: Some(format!("{}://calendar-connected", dowze_note_ios_core::links::SCHEME)) });
        })), None);
    }
    let weak = p.weak();
    p.row(stack, tk("ios-calendar-ajouter-url-calendrier"), tk("ios-calendar-flux-ics-webcal"), "link.badge.plus", Some(Box::new(move || {
        let Some(vc) = weak.load() else { return };
        util::prompt(&vc, tk("ios-calendar-url-calendrier"), "", tk("ios-common-ajouter"), |url| {
            if !url.trim().is_empty() {
                calendar(CalendarCommand::ConnectIcs { url: url.trim().to_owned() });
            }
        });
    })), None);
    let sub = match v.last_fetched_ms {
        _ if v.syncing => tk("ios-calendar-synchronisation").to_owned(),
        Some(t) => dowze_note_ios_core::l10n::t_args("ios-calendar-last-update", &[("time", time_of(t).into())]),
        None => String::new(),
    };
    p.row(stack, tk("ios-calendar-synchroniser"), &sub, "arrow.triangle.2.circlepath", Some(Box::new(|| {
        calendar(CalendarCommand::SyncNow);
    })), None);
}

fn provider_name(p: &str) -> &str {
    match p {
        "google" => "Google",
        "microsoft" => "Microsoft",
        p => p,
    }
}

fn syllabus_section(p: &ListPanel, stack: &UIStackView, v: &nb_app::calendar::CalendarView) {
    p.header(stack, tk("ios-calendar-cours"));
    let s = &v.syllabus;
    match &s.phase {
        Phase::Idle => {
            let weak = p.weak();
            p.row(stack, tk("ios-calendar-importer-syllabus"), tk("ios-calendar-pdf-plan-cours"), "doc.badge.plus", Some(Box::new(move || {
                let Some(vc) = weak.load() else { return };
                // Le syllabus est analysé par l'IA du serveur : accord d'abord.
                let w2 = vc.weak();
                crate::account::ai_gate(&vc, dowze_note_ios_core::consent::AiFeature::Syllabus, move || {
                    let Some(vc) = w2.load() else { return };
                    super::share::pick_file(&vc, &["com.adobe.pdf", "public.plain-text"], |name, bytes| {
                        calendar(CalendarCommand::SyllabusStart { source: ImportSource::Settings, file_name: name, bytes });
                    });
                });
            })), None);
        }
        Phase::Parsing { .. } => p.text(stack, &dowze_note_ios_core::l10n::t_args("ios-calendar-parsing", &[("name", s.file_name.clone().unwrap_or_default().into())]), unsafe { UIFontTextStyleCallout }),
        Phase::Submitting => p.text(stack, tk("ios-calendar-ajout-cours"), unsafe { UIFontTextStyleCallout }),
        Phase::Failed { .. } => {
            let primary = s.failure.as_ref().map(|f| f.primary).unwrap_or("close");
            p.text(stack, tk("ios-calendar-analyse-syllabus-echoue"), unsafe { UIFontTextStyleCallout });
            if primary != "close" {
                p.row(stack, tk("ios-common-reessayer"), "", "arrow.clockwise", Some(Box::new(|| {
                    calendar(CalendarCommand::SyllabusRetry);
                })), None);
            }
            p.row(stack, tk("ios-calendar-fermer"), "", "xmark", Some(Box::new(|| {
                calendar(CalendarCommand::SyllabusClose);
            })), None);
        }
        Phase::Review => {
            let Some(r) = &s.review else { return };
            let weak = p.weak();
            let name = r.course_name.clone();
            p.row(stack, &r.course_name, tk("ios-calendar-nom-cours-toucher-modifier"), "book.closed", Some(Box::new(move || {
                let Some(vc) = weak.load() else { return };
                util::prompt(&vc, tk("ios-calendar-nom-cours"), &name, tk("ios-common-ok"), |n| {
                    calendar(CalendarCommand::SyllabusSetCourseName { name: n });
                });
            })), None);
            if let Some(m) = &r.meeting_time_line {
                p.text(stack, m, unsafe { UIFontTextStyleFootnote });
            }
            for (i, c) in r.classes.iter().enumerate() {
                p.row(stack, &c.title, &format!("{}–{}", c.start.format("%H:%M"), c.end.format("%H:%M")), "clock", None, Some(util::menu("", vec![Retained::into_super(util::destructive(util::action(tk("ios-common-retirer"), Some("trash"), p.mtm(), move || {
                    calendar(CalendarCommand::SyllabusRemoveClass { index: i });
                })))], p.mtm())));
            }
            for (i, d) in r.dates.iter().enumerate() {
                p.row(stack, &d.title, &d.date.format("%d/%m/%Y").to_string(), if d.include { "checkmark.square" } else { "square" }, Some(Box::new(move || {
                    calendar(CalendarCommand::SyllabusToggleDate { index: i });
                })), None);
            }
            p.row(stack, tk("ios-calendar-ajouter-cours"), "", "plus.circle.fill", Some(Box::new(|| {
                calendar(CalendarCommand::SyllabusSubmit);
            })), None);
            p.row(stack, tk("ios-common-annuler"), "", "xmark", Some(Box::new(|| {
                calendar(CalendarCommand::SyllabusClose);
            })), None);
        }
    }
    for c in &v.courses {
        p.text(stack, &format!("{} · {}", c.course.name, c.sessions.join(" ; ")), unsafe { UIFontTextStyleFootnote });
    }
}
