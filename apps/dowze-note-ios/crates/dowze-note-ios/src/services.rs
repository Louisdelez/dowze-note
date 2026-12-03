//! Services de la phase 3+ branchés sur l'app : reconnaissance (Apple Vision), transcription
//! (whisper.cpp), calendrier (requêtes, rappels en notification locale, OAuth par
//! `ASWebAuthenticationSession` vers `dowze-note://`), abonnement (StoreKit d'origine, configuration
//! gérée), actions de Learn et du chat. Les contrôleurs sont ceux de `nb-app` ; la coquille ne
//! fait que les E/S de la plateforme.

use dowze_note_ios_core::l10n::tk;
use std::cell::RefCell;
use std::ptr::NonNull;

use block2::RcBlock;
use nb_app::billing::{BillingCommand, BillingReply, Gate, StoreAction, StoreKind, StoreResult};
use nb_app::calendar::{CalendarCommand, CalendarReply};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, AllocAnyThread, MainThreadMarker, MainThreadOnly};
use objc2_authentication_services::{ASWebAuthenticationPresentationContextProviding, ASWebAuthenticationSession};
use objc2_foundation::{NSArray, NSDictionary, NSError, NSNumber, NSSet, NSString, NSURL};

use crate::app::state::{self, Change};
use crate::net;

/// Ouverture d'une note par la fenêtre active (posée par la scène) : rappels du calendrier,
/// outils du chat, notifications.
type OpenNote = Box<dyn Fn(&str, bool)>;

thread_local! {
    static OPEN_NOTE: RefCell<Option<OpenNote>> = const { RefCell::new(None) };
    static LAST_LEARN: RefCell<Vec<nb_app::learn::LearnRecord>> = const { RefCell::new(Vec::new()) };
    static LAST_WAKE: RefCell<Option<i64>> = const { RefCell::new(None) };
    /// Objets Objective-C à garder vivants (délégués, session web, observateurs).
    static KEEP: RefCell<Vec<Box<dyn std::any::Any>>> = const { RefCell::new(Vec::new()) };
}

fn keep(o: impl std::any::Any) {
    KEEP.with(|k| k.borrow_mut().push(Box::new(o)));
}

/// La fenêtre active sait ouvrir une note (`record` : démarrer l'enregistrement ensuite).
pub fn set_note_opener(f: impl Fn(&str, bool) + 'static) {
    OPEN_NOTE.with(|o| *o.borrow_mut() = Some(Box::new(f)));
}

fn open_note(id: &str, record: bool) {
    OPEN_NOTE.with(|o| {
        if let Some(f) = o.borrow().as_ref() {
            f(id, record);
        }
    });
}

/// Ouvre la note `id` et lance l'enregistrement.
pub fn open_note_and_record(id: &str) {
    open_note(id, true);
}

/// Ouvre une URL dans Safari (ou l'app associée).
pub fn open_url(url: &str, mtm: MainThreadMarker) {
    if let Some(u) = NSURL::URLWithString(&NSString::from_str(url)) {
        let app = objc2_ui_kit::UIApplication::sharedApplication(mtm);
        unsafe { app.openURL_options_completionHandler(&u, &NSDictionary::new(), None) };
    }
}

// ===================================================================== démarrage

/// Branche les services (après `state::init`).
pub fn init(mtm: MainThreadMarker) {
    // Reconnaissance : Apple Vision (écriture par ligne, OCR des pages) ; Convertir → Texte /
    // Maths / Graphique par `EditCommand::ConvertSelection`, indexation au repos.
    let svc = state::with(|a| nb_app::recognize::RecognitionService::load(&a.core.lib.store));
    if let Some(mut svc) = svc {
        svc.set_backend(Box::new(nb_recognize::backends::vision::VisionRecognizer::new(nb_recognize::backends::vision::VisionMode::Line)));
        if let Some(ocr) = nb_recognize::backends::default_ocr(None) {
            svc.set_ocr_backend(ocr);
        }
        nb_app::recognize::install(svc);
    }
    // Transcription locale (whisper.cpp, modèles téléchargés au premier usage).
    #[cfg(feature = "transcribe")]
    state::with(|a| {
        let cache = crate::files::support_dir().join("cache");
        match nb_app::transcribe::TranscribeController::native(&a.core.lib.store, &cache) {
            Ok(c) => {
                let streams = crate::files::audio_dir().join("audio-streams");
                a.core.enable_transcribe(c, Some(streams.to_string_lossy().into_owned()));
            }
            Err(e) => log::warn!("dowze-note: transcription indisponible : {e}"),
        }
    });
    // Calendrier et abonnement : contrôleurs du cœur (`Command::Calendar` / `Command::Billing`),
    // requêtes servies par la file réseau (`pump_net`). Le compte (`SyncConfigure`) active leurs
    // requêtes au serveur.
    let tz = objc2_foundation::NSTimeZone::localTimeZone().name().to_string();
    calendar(CalendarCommand::SetTimezone { name: tz });
    billing(BillingCommand::SetManagedConfig { config: managed_config() });
    billing(BillingCommand::SetStore { store: StoreKind::AppStore, products: dowze_note_ios_core::store_kit::products(|_| None) });
    crate::account::init();
    storekit::start(mtm);
    notifications::setup(mtm);
    observe_managed_config();
    state::observe(|c| {
        if let Change::Toast(t) = c {
            show_toast(t);
        }
    });
}

/// Message bref en bas de la fenêtre active (3 s), annoncé par VoiceOver.
pub fn show_toast(text: &str) {
    let Some(mtm) = MainThreadMarker::new() else { return };
    let Some(win) = key_window(mtm) else { return };
    let l = crate::ui::util::label(&format!("  {text}  "), unsafe { objc2_ui_kit::UIFontTextStyleCallout }, mtm);
    l.setNumberOfLines(0);
    l.setTextAlignment(objc2_ui_kit::NSTextAlignment::Center);
    unsafe { l.setTextColor(Some(&objc2_ui_kit::UIColor::whiteColor())) };
    l.setBackgroundColor(Some(&objc2_ui_kit::UIColor::blackColor().colorWithAlphaComponent(0.8)));
    l.layer().setCornerRadius(12.0);
    l.setClipsToBounds(true);
    l.setTranslatesAutoresizingMaskIntoConstraints(false);
    win.addSubview(&l);
    let g = win.safeAreaLayoutGuide();
    crate::ui::util::activate(&[
        l.bottomAnchor().constraintEqualToAnchor_constant(&g.bottomAnchor(), -24.0),
        l.centerXAnchor().constraintEqualToAnchor(&g.centerXAnchor()),
        l.widthAnchor().constraintLessThanOrEqualToAnchor_multiplier(&g.widthAnchor(), 0.85),
    ]);
    unsafe { objc2_ui_kit::UIAccessibilityPostNotification(objc2_ui_kit::UIAccessibilityAnnouncementNotification, Some(&NSString::from_str(text))) };
    let label = std::cell::Cell::new(Some(l));
    let block = RcBlock::new(move |_t: NonNull<objc2_foundation::NSTimer>| {
        if let Some(l) = label.take() {
            l.removeFromSuperview();
        }
    });
    // SAFETY : minuterie sur la boucle principale ; le bloc est copié par Foundation.
    let _ = unsafe { objc2_foundation::NSTimer::scheduledTimerWithTimeInterval_repeats_block(3.0, false, &block) };
}

/// Configuration gérée : dictionnaire `com.apple.configuration.managed` de `NSUserDefaults`.
pub fn managed_config() -> nb_app::billing::ManagedConfig {
    use dowze_note_ios_core::managed::{MapSource, PlistValue, MANAGED_KEY};
    let d = objc2_foundation::NSUserDefaults::standardUserDefaults();
    let Some(dict) = d.dictionaryForKey(&NSString::from_str(MANAGED_KEY)) else { return nb_app::billing::ManagedConfig::read(&nb_app::billing::Unmanaged) };
    fn conv(v: &AnyObject) -> PlistValue {
        if let Some(s) = v.downcast_ref::<NSString>() {
            return PlistValue::Str(s.to_string());
        }
        if let Some(n) = v.downcast_ref::<NSNumber>() {
            // `NSNumber` booléen : type Objective-C « c ».
            let t = n.objCType();
            let ty = unsafe { std::ffi::CStr::from_ptr(t.as_ptr()) }.to_bytes();
            return match ty {
                b"c" | b"B" => PlistValue::Bool(n.as_bool()),
                b"d" | b"f" => PlistValue::Real(n.as_f64()),
                _ => PlistValue::Int(n.as_i64()),
            };
        }
        if let Some(a) = v.downcast_ref::<NSArray>() {
            return PlistValue::Array(a.iter().map(|x| conv(&x)).collect());
        }
        PlistValue::Other
    }
    let (keys, vals) = dict.to_vecs();
    let entries: Vec<(String, PlistValue)> = keys.iter().zip(vals.iter()).map(|(k, v)| (k.to_string(), conv(v))).collect();
    nb_app::billing::ManagedConfig::read(&MapSource::from_plist(entries))
}

/// Relit la configuration gérée quand les réglages changent (`NSUserDefaultsDidChangeNotification`).
fn observe_managed_config() {
    LAST_MANAGED.with(|l| *l.borrow_mut() = Some(managed_config()));
    let block = RcBlock::new(|_n: NonNull<objc2_foundation::NSNotification>| {
        // Toute écriture dans NSUserDefaults prévient : ne relayer que les vrais changements.
        let config = managed_config();
        if LAST_MANAGED.with(|l| l.replace(Some(config.clone())) != Some(config.clone())) {
            billing(BillingCommand::SetManagedConfig { config });
        }
    });
    let center = objc2_foundation::NSNotificationCenter::defaultCenter();
    let token = unsafe { center.addObserverForName_object_queue_usingBlock(Some(objc2_foundation::NSUserDefaultsDidChangeNotification), None, Some(&objc2_foundation::NSOperationQueue::mainQueue()), &block) };
    keep(token);
}

// ===================================================================== horloge

/// Pas d'horloge (≈ 4 fois par seconde, ~60 pendant l'audio) : requêtes, rappels,
/// indexation de l'écriture, Learn.
pub fn tick() {
    let now = nb_app::now_ms();
    state::with(|a| a.ticks += 1);
    crate::account::tick(now);
    pump_net();
    if due(0, now, 1000) {
        // Carte de rappel (avancée par `Tick` dans le cœur) : vue, avis et notification du
        // prochain réveil.
        after_calendar();
        schedule_reminder(now);
    }
    // Indexation de l'écriture au repos : toutes les 2 s environ, une page au plus (Vision est
    // synchrone), notes ouvertes d'abord.
    if due(1, now, 2000) {
        state::with(|a| {
            let core = &mut a.core;
            for e in core.editors.values() {
                let worked = nb_app::recognize::with_service(|s| {
                    s.on_editor(e);
                    s.pump(e.note_id, e.note.state(), &mut core.lib.search, now)
                });
                if worked == Some(true) {
                    break;
                }
            }
        });
    }
    if due(3, now, 250) {
        learn_tick();
    }
    #[cfg(feature = "transcribe")]
    if due(2, now, 250) {
        transcript_tick();
    }
}

#[cfg(feature = "transcribe")]
thread_local! {
    static LAST_TRANSCRIPT: RefCell<std::collections::HashMap<u64, nb_app::transcribe::TranscriptViewRecord>> = RefCell::new(std::collections::HashMap::new());
}

/// Transcriptions des notes ouvertes : diffusion `Transcript` (avec le sous-titre en direct) à
/// chaque changement (avancement, segments, direct, modèles).
#[cfg(feature = "transcribe")]
fn transcript_tick() {
    let recs: Vec<(u64, nb_app::transcribe::TranscriptViewRecord)> = state::with(|a| {
        let handles: Vec<u64> = a.core.editors.keys().copied().collect();
        handles.into_iter().map(|h| (h, a.core.transcript_record(Some(h)))).collect()
    })
    .unwrap_or_default();
    let mut changed = Vec::new();
    LAST_TRANSCRIPT.with(|l| {
        let mut l = l.borrow_mut();
        l.retain(|h, _| recs.iter().any(|(x, _)| x == h));
        for (h, r) in recs {
            if l.get(&h) != Some(&r) {
                let caption = r.live.as_ref().map(|lv| dowze_note_ios_core::transcript_ui::caption(&lv.stable, &lv.tail, 140));
                changed.push((h, caption));
                l.insert(h, r);
            }
        }
    });
    for (handle, caption) in changed {
        state::broadcast(&Change::Transcript { handle, caption });
    }
}

thread_local! {
    static LAST_RUN: std::cell::Cell<[i64; 4]> = const { std::cell::Cell::new([0; 4]) };
}

/// Tâche périodique `slot` due (au plus une fois par `period_ms`, quelle que soit la cadence
/// de l'horloge : 4 Hz au repos, bien plus pendant l'audio).
fn due(slot: usize, now: i64, period_ms: i64) -> bool {
    LAST_RUN.with(|l| {
        let mut v = l.get();
        if now - v[slot] < period_ms {
            return false;
        }
        v[slot] = now;
        l.set(v);
        true
    })
}

/// File réseau du cœur (calendrier, abonnement, synchronisation) : chaque requête est exécutée
/// et sa réponse rendue par `NetResponse` ; les requêtes qu'elle déclenche partent aussitôt.
pub fn pump_net() {
    let reqs = match state::dispatch(nb_app::api::Command::TakeNetRequests) {
        nb_app::api::Reply::NetRequests(v) => v,
        _ => return,
    };
    for r in reqs {
        net::execute_record(r, Box::new(|id, status, body, content_type| {
            match state::dispatch(nb_app::api::Command::NetResponse { id, status, body, content_type }) {
                nb_app::api::Reply::Calendar(r) => calendar_reply(&r),
                nb_app::api::Reply::Billing(r) => {
                    billing_reply(&r);
                    storekit::settle();
                    state::broadcast(&Change::Billing);
                }
                _ => {}
            }
            pump_net();
        }));
    }
}

fn learn_tick() {
    // Modèles de vue de la bibliothèque et des notes ouvertes : diffusion `Learn` s'ils changent.
    let (recs, actions, notices) = state::with(|a| {
        let mut handles: Vec<u64> = a.core.editors.keys().copied().collect();
        handles.sort_unstable();
        let mut recs = vec![a.core.learn_record(None)];
        recs.extend(handles.into_iter().map(|h| a.core.learn_record(Some(h))));
        (recs, a.core.take_learn_actions(), a.core.take_learn_notices())
    })
    .unwrap_or_default();
    let changed = LAST_LEARN.with(|l| {
        let mut l = l.borrow_mut();
        let c = *l != recs;
        *l = recs;
        c
    });
    for n in notices {
        state::broadcast(&Change::Toast(n.text));
    }
    let mtm = MainThreadMarker::new().expect("thread principal");
    for act in actions {
        use nb_app::learn::{LearnAction, LearnCommand};
        match act {
            LearnAction::RunTool { tool_call_id, tool, note_id } => {
                // Outils acceptés exécutés par la coquille, puis résultat renvoyé au chat.
                let ok = match (tool.as_str(), note_id.as_deref()) {
                    ("open_note", Some(id)) => {
                        open_note(id, false);
                        true
                    }
                    ("start_recording", Some(id)) => {
                        open_note(id, true);
                        true
                    }
                    ("open_learn", _) => {
                        state::broadcast(&Change::Learn);
                        true
                    }
                    _ => false,
                };
                state::dispatch(nb_app::api::Command::Learn { handle: None, cmd: LearnCommand::ChatToolResult { tool_call_id, ok, text: String::new() } });
            }
            LearnAction::OpenUrl { url } => open_url(&url, mtm),
            LearnAction::PdfReady { file_name, bytes, .. } => {
                if let Err(e) = crate::files::import_bytes(bytes, &file_name) {
                    state::broadcast(&Change::Toast(e));
                }
            }
            LearnAction::NoteCreated { title, .. } => state::broadcast(&Change::Toast(dowze_note_ios_core::l10n::t_args("ios-learn-note-created", &[("title", title.as_str().into())]))),
        }
    }
    if changed {
        state::broadcast(&Change::Learn);
    }
}

// ===================================================================== calendrier

/// Commande du calendrier (réponse traitée : navigateur, note, enregistrement, lien).
pub fn calendar(cmd: CalendarCommand) -> CalendarReply {
    let r = match state::dispatch(nb_app::api::Command::Calendar(cmd)) {
        nb_app::api::Reply::Calendar(r) => r,
        nb_app::api::Reply::Error { message } => CalendarReply::Error { message },
        _ => CalendarReply::Ok,
    };
    calendar_reply(&r);
    pump_net();
    r
}

/// Réponse du calendrier : navigateur (OAuth), note, enregistrement, lien de réunion.
fn calendar_reply(r: &CalendarReply) {
    let mtm = MainThreadMarker::new().expect("thread principal");
    match r {
        CalendarReply::OpenUrl { url } => web_auth(url, mtm),
        CalendarReply::Note { note_id, .. } => open_note(note_id, false),
        CalendarReply::Record { note_id, intent } => {
            open_note(note_id, intent.start_recording);
            if let Some(u) = &intent.open_url {
                open_url(u, mtm);
            }
        }
        CalendarReply::Join { url: Some(u) } => open_url(u, mtm),
        CalendarReply::Created { .. } => state::notify_library(),
        _ => {}
    }
    after_calendar();
}

/// Avis du calendrier en toasts ; diffusion de la vue si elle a changé.
fn after_calendar() {
    let now = nb_app::now_ms();
    let (view, notices) = state::with(|a| (a.core.calendar_view(now), a.core.take_calendar_notices())).unzip();
    for n in notices.unwrap_or_default() {
        state::broadcast(&Change::Toast(calendar_notice(&n)));
    }
    if LAST_CAL.with(|l| l.replace(view.clone()) != view) {
        state::broadcast(&Change::Calendar);
    }
}

thread_local! {
    static LAST_CAL: RefCell<Option<nb_app::calendar::CalendarView>> = const { RefCell::new(None) };
    static LAST_MANAGED: RefCell<Option<nb_app::billing::ManagedConfig>> = const { RefCell::new(None) };
}

fn calendar_notice(n: &nb_app::calendar::CalendarNotice) -> String {
    use nb_app::calendar::CalendarNotice as N;
    match n {
        N::SyncComplete => tk("ios-services-calendrier-synchronise").into(),
        N::SyncFailed => tk("ios-services-synchronisation-calendrier-echoue").into(),
        N::DisconnectFailed => tk("ios-services-deconnexion-impossible").into(),
        N::IcsError { .. } => tk("ios-services-lien-calendrier-illisible").into(),
        N::IcsConnected { host } => dowze_note_ios_core::l10n::t_args("ios-calendar-ics-connected", &[("host", host.as_str().into())]),
        N::ConnectFailed => tk("ios-services-connexion-calendrier-impossible").into(),
        N::MicrosoftRevokeHint => tk("ios-services-retirez-aussi-acces-encre-votre").into(),
    }
}

/// Programme la notification du prochain rappel (une seule à la fois).
fn schedule_reminder(now: i64) {
    let info = state::with(|a| {
        let v = a.core.calendar_view(now);
        let first = v.upcoming.first().map(|u| (u.occurrence.title.clone(), u.occurrence.start_ms));
        (v.next_wake_ms, first)
    });
    let Some((next, first)) = info else { return };
    let changed = LAST_WAKE.with(|w| w.replace(next) != next);
    if !changed {
        return;
    }
    match (dowze_note_ios_core::reminders::delay_seconds(next, now), first) {
        (Some(delay), Some((title, start))) => {
            let minutes = (start - next.unwrap_or(now)) / 60_000;
            notifications::schedule(&title, minutes, delay);
        }
        _ => notifications::cancel(),
    }
}

// ===================================================================== abonnement

/// Commande de l'abonnement (réponse traitée : magasin, navigateur, administrateur).
pub fn billing(cmd: BillingCommand) -> BillingReply {
    let r = match state::dispatch(nb_app::api::Command::Billing(cmd)) {
        nb_app::api::Reply::Billing(r) => r,
        nb_app::api::Reply::Error { message } => BillingReply::Error { message },
        _ => BillingReply::Ok,
    };
    billing_reply(&r);
    state::broadcast(&Change::Billing);
    pump_net();
    r
}

/// Réponse de l'abonnement : magasin, navigateur, administrateur.
fn billing_reply(r: &BillingReply) {
    let mtm = MainThreadMarker::new().expect("thread principal");
    match r {
        BillingReply::OpenUrl { url } => open_url(url, mtm),
        BillingReply::Store { action } => match action {
            StoreAction::AppStorePurchase { product_id, app_account_token } => storekit::purchase(product_id, app_account_token),
            StoreAction::CollectRestore => storekit::restore(),
            // `showManageSubscriptions` est réservé à StoreKit 2 (Swift) : page d'abonnements.
            StoreAction::OpenStoreSubscriptions { .. } => open_url("https://apps.apple.com/account/subscriptions", mtm),
            StoreAction::PlayPurchase { .. } => {}
        },
        BillingReply::ContactAdmin => state::broadcast(&Change::Toast(dowze_note_ios_core::l10n::t("billing-contact-admin"))),
        _ => {}
    }
}

/// Porte d'une action : `true` si permise ; sinon feuille d'incitation sur `vc`.
pub fn gate(vc: &objc2_ui_kit::UIViewController, g: Gate) -> bool {
    let Some(d) = state::with(|a| a.core.billing_check(g)) else { return true };
    match dowze_note_ios_core::paywall::sheet(&d) {
        None => !matches!(d, nb_app::billing::Decision::Hidden),
        Some(mut s) => {
            // Offre suggérée par le cœur (nom localisé d'après l'identifiant de l'offre).
            s.upgrade_to = state::with(|a| a.core.billing_upgrade_for(&d)).flatten().map(|p| p.name);
            crate::ui::billing_ui::present_paywall(vc, &s);
            false
        }
    }
}

// ===================================================================== OAuth

define_class!(
    /// Fournit la fenêtre d'ancrage de `ASWebAuthenticationSession`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteWebAuthAnchor"]
    pub struct WebAuthAnchor;

    unsafe impl NSObjectProtocol for WebAuthAnchor {}

    unsafe impl ASWebAuthenticationPresentationContextProviding for WebAuthAnchor {
        #[unsafe(method_id(presentationAnchorForWebAuthenticationSession:))]
        fn anchor(&self, _s: &ASWebAuthenticationSession) -> Retained<objc2_ui_kit::UIWindow> {
            key_window(self.mtm()).unwrap_or_else(|| objc2_ui_kit::UIWindow::new(self.mtm()))
        }
    }
);

pub fn key_window(mtm: MainThreadMarker) -> Option<Retained<objc2_ui_kit::UIWindow>> {
    let app = objc2_ui_kit::UIApplication::sharedApplication(mtm);
    app.connectedScenes().iter().filter_map(|s| s.downcast::<objc2_ui_kit::UIWindowScene>().ok()).find_map(|ws| ws.windows().iter().find(|w| w.isKeyWindow()))
}

/// Connexion d'un calendrier (Google, Microsoft) : page d'autorisation dans une session web
/// sécurisée, retour par `dowze-note://calendar-connected` (`initWithURL:callback:` n'existe qu'à partir
/// d'iOS 17.4 ; la cible minimale est 17.0).
#[allow(deprecated)]
pub fn web_auth(url: &str, mtm: MainThreadMarker) {
    let Some(u) = NSURL::URLWithString(&NSString::from_str(url)) else { return };
    let block = RcBlock::new(|cb: *mut NSURL, _e: *mut NSError| {
        if let Some(back) = unsafe { cb.as_ref() }.and_then(|u| u.absoluteString()) {
            let back = back.to_string();
            dispatch2::DispatchQueue::main().exec_async(move || {
                route_link(&back);
            });
        }
    });
    let session = unsafe { ASWebAuthenticationSession::initWithURL_callbackURLScheme_completionHandler(ASWebAuthenticationSession::alloc(), &u, Some(&NSString::from_str(dowze_note_ios_core::links::SCHEME)), RcBlock::as_ptr(&block)) };
    let anchor: Retained<WebAuthAnchor> = unsafe { msg_send![WebAuthAnchor::alloc(mtm), init] };
    unsafe { session.setPresentationContextProvider(Some(ProtocolObject::from_ref(&*anchor))) };
    unsafe { session.start() };
    keep(anchor);
    keep(session);
}

/// Lien `dowze-note://` reçu (scène ou session web).
pub fn route_link(url: &str) -> bool {
    use dowze_note_ios_core::links::{parse, Link};
    match parse(url) {
        Link::CalendarConnected(u) => {
            calendar(CalendarCommand::OAuthReturned { url: u });
            true
        }
        Link::Billing(u) => {
            billing(BillingCommand::StripeReturned { url: u });
            true
        }
        Link::Note(id) => {
            open_note(&id, false);
            true
        }
        Link::MagicLink(token) => {
            crate::account::verify_magic(&token);
            true
        }
        Link::Unknown => false,
    }
}

// ===================================================================== notifications

pub mod notifications {
    //! Carte de rappel en notification locale (`UNUserNotificationCenter`), action
    //! « Enregistrer ».
    use super::*;
    use dowze_note_ios_core::reminders::{content, ACTION_JOIN, ACTION_RECORD, CATEGORY, REQUEST_ID};
    use objc2_user_notifications::{
        UNAuthorizationOptions, UNMutableNotificationContent, UNNotification, UNNotificationAction, UNNotificationActionOptions, UNNotificationCategory, UNNotificationCategoryOptions, UNNotificationPresentationOptions,
        UNNotificationRequest, UNNotificationResponse, UNNotificationSound, UNTimeIntervalNotificationTrigger, UNUserNotificationCenter, UNUserNotificationCenterDelegate,
    };

    define_class!(
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "DowzeNoteNotificationDelegate"]
        pub struct NotificationDelegate;

        unsafe impl NSObjectProtocol for NotificationDelegate {}

        unsafe impl UNUserNotificationCenterDelegate for NotificationDelegate {
            /// App au premier plan : bannière et son, plus la carte dans l'app.
            #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
            fn will_present(&self, _c: &UNUserNotificationCenter, _n: &UNNotification, done: &block2::DynBlock<dyn Fn(UNNotificationPresentationOptions)>) {
                calendar(CalendarCommand::ReminderTick);
                done.call((UNNotificationPresentationOptions::Banner | UNNotificationPresentationOptions::Sound,));
            }

            #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
            fn did_receive(&self, _c: &UNUserNotificationCenter, r: &UNNotificationResponse, done: &block2::DynBlock<dyn Fn()>) {
                let action = r.actionIdentifier().to_string();
                calendar(CalendarCommand::ReminderTick);
                if action == ACTION_RECORD {
                    calendar(CalendarCommand::ReminderRecord);
                } else if action == ACTION_JOIN {
                    calendar(CalendarCommand::ReminderJoin);
                }
                done.call(());
            }
        }
    );

    /// Catégorie, actions, délégué, autorisation.
    pub fn setup(mtm: MainThreadMarker) {
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let record = UNNotificationAction::actionWithIdentifier_title_options(&NSString::from_str(ACTION_RECORD), &NSString::from_str(tk("ios-common-enregistrer")), UNNotificationActionOptions::Foreground);
        let join = UNNotificationAction::actionWithIdentifier_title_options(&NSString::from_str(ACTION_JOIN), &NSString::from_str(tk("ios-services-rejoindre")), UNNotificationActionOptions::Foreground);
        let actions = NSArray::from_retained_slice(&[record, join]);
        let cat = UNNotificationCategory::categoryWithIdentifier_actions_intentIdentifiers_options(&NSString::from_str(CATEGORY), &actions, &NSArray::new(), UNNotificationCategoryOptions::empty());
        center.setNotificationCategories(&NSSet::from_retained_slice(&[cat]));
        let d: Retained<NotificationDelegate> = unsafe { msg_send![NotificationDelegate::alloc(mtm), init] };
        center.setDelegate(Some(ProtocolObject::from_ref(&*d)));
        keep(d);
        let block = RcBlock::new(|_ok: Bool, _e: *mut NSError| {});
        center.requestAuthorizationWithOptions_completionHandler(UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound, &block);
    }

    /// Notification du prochain rappel dans `delay` secondes.
    pub fn schedule(event_title: &str, minutes: i64, delay: f64) {
        let (title, body) = content(event_title, minutes);
        let c = UNMutableNotificationContent::new();
        c.setTitle(&NSString::from_str(&title));
        c.setBody(&NSString::from_str(&body));
        c.setCategoryIdentifier(&NSString::from_str(CATEGORY));
        c.setSound(Some(&UNNotificationSound::defaultSound()));
        let trigger = UNTimeIntervalNotificationTrigger::triggerWithTimeInterval_repeats(delay, false);
        let req = UNNotificationRequest::requestWithIdentifier_content_trigger(&NSString::from_str(REQUEST_ID), &c, Some(&trigger));
        let center = UNUserNotificationCenter::currentNotificationCenter();
        cancel();
        center.addNotificationRequest_withCompletionHandler(&req, None);
    }

    /// Retire la notification programmée.
    pub fn cancel() {
        let center = UNUserNotificationCenter::currentNotificationCenter();
        center.removePendingNotificationRequestsWithIdentifiers(&NSArray::from_retained_slice(&[NSString::from_str(REQUEST_ID)]));
    }
}

// ===================================================================== StoreKit

#[allow(deprecated)]
pub mod storekit {
    //! StoreKit d'origine (`SKPaymentQueue`, `SKProductsRequest`) : StoreKit 2 n'a pas d'API
    //! Objective-C. Achat avec `applicationUsername` = `appAccountToken`, vérification par
    //! l'identifiant de transaction (`dowze_note_ios_core::store_kit`).
    use super::*;
    use dowze_note_ios_core::store_kit::{application_username, outcome, RestoreCollector, TxOutcome, PRODUCTS};
    use objc2_store_kit::{SKMutablePayment, SKPaymentQueue, SKPaymentTransaction, SKPaymentTransactionObserver, SKProduct, SKProductsRequest, SKProductsRequestDelegate, SKProductsResponse, SKRequest, SKRequestDelegate};

    thread_local! {
        static PRODUCTS_LOADED: RefCell<Vec<Retained<SKProduct>>> = const { RefCell::new(Vec::new()) };
        static RESTORE: RefCell<RestoreCollector> = RefCell::new(RestoreCollector::default());
        /// Achats en cours de vérification par le serveur (terminés une fois le résultat connu).
        static PENDING: RefCell<Vec<Retained<SKPaymentTransaction>>> = const { RefCell::new(Vec::new()) };
    }

    define_class!(
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "DowzeNoteStoreObserver"]
        pub struct StoreObserver;

        unsafe impl NSObjectProtocol for StoreObserver {}

        unsafe impl SKPaymentTransactionObserver for StoreObserver {
            #[unsafe(method(paymentQueue:updatedTransactions:))]
            fn updated(&self, queue: &SKPaymentQueue, txs: &NSArray<SKPaymentTransaction>) {
                for tx in txs.iter() {
                    handle(queue, &tx);
                }
            }

            #[unsafe(method(paymentQueueRestoreCompletedTransactionsFinished:))]
            fn restore_finished(&self, _q: &SKPaymentQueue) {
                let ids = RESTORE.with(|r| r.borrow_mut().finish());
                if ids.is_empty() {
                    state::broadcast(&Change::Toast(dowze_note_ios_core::l10n::t("billing-restore-none")));
                }
                // Un seul `POST /v1/billing/restore` (identifiants dédoublonnés par le cœur).
                billing(BillingCommand::RestoreAppleTransactions { transaction_ids: ids });
            }

            #[unsafe(method(paymentQueue:restoreCompletedTransactionsFailedWithError:))]
            fn restore_failed(&self, _q: &SKPaymentQueue, e: &NSError) {
                RESTORE.with(|r| r.borrow_mut().finish());
                state::broadcast(&Change::Toast(dowze_note_ios_core::l10n::t_args("billing-restore-failed", &[("reason", e.localizedDescription().to_string().into())])));
            }
        }

        unsafe impl SKRequestDelegate for StoreObserver {}

        unsafe impl SKProductsRequestDelegate for StoreObserver {
            #[unsafe(method(productsRequest:didReceiveResponse:))]
            fn products(&self, _r: &SKProductsRequest, resp: &SKProductsResponse) {
                let list: Vec<Retained<SKProduct>> = unsafe { resp.products() }.iter().collect();
                let prices: Vec<(String, String)> = list.iter().map(|p| unsafe { (p.productIdentifier().to_string(), price_text(p)) }).collect();
                PRODUCTS_LOADED.with(|l| *l.borrow_mut() = list);
                billing(BillingCommand::SetStore { store: StoreKind::AppStore, products: dowze_note_ios_core::store_kit::products(|id| prices.iter().find(|(p, _)| p == id).map(|(_, t)| t.clone())) });
            }
        }
    );

    fn price_text(p: &SKProduct) -> String {
        let f = objc2_foundation::NSNumberFormatter::new();
        unsafe {
            f.setNumberStyle(objc2_foundation::NSNumberFormatterStyle::CurrencyStyle);
            f.setLocale(Some(&p.priceLocale()));
            f.stringFromNumber(&p.price()).map(|s| s.to_string()).unwrap_or_default()
        }
    }

    /// Observateur de la file et demande des produits (au lancement).
    pub fn start(mtm: MainThreadMarker) {
        let obs: Retained<StoreObserver> = unsafe { msg_send![StoreObserver::alloc(mtm), init] };
        unsafe { SKPaymentQueue::defaultQueue().addTransactionObserver(ProtocolObject::from_ref(&*obs)) };
        let ids: Vec<Retained<NSString>> = PRODUCTS.iter().map(|(id, _, _)| NSString::from_str(id)).collect();
        let set = NSSet::from_retained_slice(&ids);
        let req = unsafe { SKProductsRequest::initWithProductIdentifiers(SKProductsRequest::alloc(), &set) };
        unsafe {
            req.setDelegate(Some(ProtocolObject::from_ref(&*obs)));
            let r: &SKRequest = &req;
            r.start();
        }
        keep(obs);
        keep(req);
    }

    /// Achat (`StoreAction::AppStorePurchase`).
    pub fn purchase(product_id: &str, token: &str) {
        let product = PRODUCTS_LOADED.with(|l| l.borrow().iter().find(|p| unsafe { p.productIdentifier() }.to_string() == product_id).cloned());
        let Some(p) = product else {
            billing(BillingCommand::StoreResult { result: StoreResult::Failed { message: tk("ios-services-produit-indisponible-app-store").into() } });
            return;
        };
        if !unsafe { SKPaymentQueue::canMakePayments() } {
            billing(BillingCommand::StoreResult { result: StoreResult::Failed { message: tk("ios-services-achats-desactives-cet-appareil").into() } });
            return;
        }
        let payment = unsafe { SKMutablePayment::paymentWithProduct(&p) };
        // Jeton du compte (UUID) : Apple le recopie en `appAccountToken` dans la transaction.
        if let Some(u) = application_username(token) {
            unsafe { payment.setApplicationUsername(Some(&NSString::from_str(&u))) };
        }
        unsafe { SKPaymentQueue::defaultQueue().addPayment(&payment) };
    }

    /// « Restaurer les achats ».
    pub fn restore() {
        RESTORE.with(|r| r.borrow_mut().start());
        unsafe { SKPaymentQueue::defaultQueue().restoreCompletedTransactions() };
    }

    fn handle(queue: &SKPaymentQueue, tx: &SKPaymentTransaction) {
        let (state_raw, id, orig, code, text) = unsafe {
            let e = tx.error();
            (
                tx.transactionState().0,
                tx.transactionIdentifier().map(|s| s.to_string()),
                tx.originalTransaction().and_then(|o| o.transactionIdentifier()).map(|s| s.to_string()),
                e.as_ref().map(|e| e.code()),
                e.as_ref().map(|e| e.localizedDescription().to_string()),
            )
        };
        match outcome(state_raw, id.as_deref(), orig.as_deref(), code, text.as_deref()) {
            TxOutcome::Wait => {}
            TxOutcome::Verify { transaction_id } => {
                // Le cœur appelle `POST /v1/billing/apple/transactions` (« Vérification… »).
                PENDING.with(|p| {
                    let mut p = p.borrow_mut();
                    if !p.iter().any(|x| std::ptr::eq(&**x, tx)) {
                        p.push(objc2::Message::retain(tx));
                    }
                });
                billing(BillingCommand::StoreResult { result: StoreResult::AppStoreTransaction { transaction_id } });
            }
            TxOutcome::Restored { transaction_id } => {
                RESTORE.with(|r| r.borrow_mut().add(&transaction_id));
                unsafe { queue.finishTransaction(tx) };
            }
            TxOutcome::Pending => {
                billing(BillingCommand::StoreResult { result: StoreResult::Pending });
            }
            TxOutcome::Cancelled => {
                billing(BillingCommand::StoreResult { result: StoreResult::Cancelled });
                unsafe { queue.finishTransaction(tx) };
            }
            TxOutcome::Failed { message } => {
                billing(BillingCommand::StoreResult { result: StoreResult::Failed { message } });
                unsafe { queue.finishTransaction(tx) };
            }
        }
    }

    /// Après une réponse de l'abonnement : les achats vérifiés (ou refusés pour de bon) sont
    /// terminés ; en cas d'échec réseau ils restent ouverts et StoreKit les représentera.
    pub fn settle() {
        use nb_app::billing::{PurchaseError, PurchaseState};
        if PENDING.with(|p| p.borrow().is_empty()) {
            return;
        }
        let Some(v) = state::with(|a| a.core.billing_view(nb_app::now_ms())) else { return };
        let finish = match &v.purchase {
            PurchaseState::Succeeded { .. } => true,
            PurchaseState::Failed { error } => !matches!(error, PurchaseError::Network),
            _ => false,
        };
        if finish {
            for tx in PENDING.with(|p| std::mem::take(&mut *p.borrow_mut())) {
                unsafe { SKPaymentQueue::defaultQueue().finishTransaction(&tx) };
            }
        }
    }
}

#[allow(dead_code)]
fn _unused(_: &AnyObject) {}
