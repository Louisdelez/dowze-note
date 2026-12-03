//! Audio (spec 26) : configuration de `AVAudioSession` et relais des notifications du système
//! vers le service audio unique de `nb-app` (`nb-audio` : capture cpal / Core Audio, segments,
//! lecture, relecture), même contrat que le bureau.
//!
//! * catégorie `playAndRecord`, mode `spokenAudio`, haut-parleur par défaut, Bluetooth ;
//! * `UIBackgroundModes = audio` (Info.plist) : la capture continue en arrière-plan ;
//! * interruptions (appel, Siri…), changements de route (micro débranché, AirPods), passage en
//!   arrière-plan → `AudioCommand::Interruption` (`dowze_note_ios_core::audio_session`) ;
//! * autorisation du micro demandée de façon asynchrone avant le premier enregistrement.
//!
//! État : compile pour iOS ; jamais exécuté (pas de Xcode).

use std::cell::RefCell;
use std::ptr::NonNull;

use block2::RcBlock;
use dowze_note_ios_core::audio_session::{interruption_command, SessionEvent};
use objc2::rc::Retained;
use objc2::runtime::{Bool, ProtocolObject};
use objc2_avf_audio::{
    AVAudioApplication, AVAudioSession, AVAudioSessionCategoryOptions, AVAudioSessionCategoryPlayAndRecord, AVAudioSessionInterruptionNotification, AVAudioSessionInterruptionOptionKey,
    AVAudioSessionInterruptionTypeKey, AVAudioSessionModeSpokenAudio, AVAudioSessionRouteChangeNotification, AVAudioSessionRouteChangeReasonKey,
};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSNumber, NSObjectProtocol, NSOperationQueue, NSString};

use crate::app::state;

thread_local! {
    static OBSERVERS: RefCell<Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>>> = const { RefCell::new(Vec::new()) };
}

/// Catégorie de session au lancement ; l'activation a lieu au premier enregistrement ou à la
/// première lecture (Core Audio l'active à l'ouverture du flux).
pub fn configure_session_category() {
    unsafe {
        let s = AVAudioSession::sharedInstance();
        let (Some(cat), Some(mode)) = (AVAudioSessionCategoryPlayAndRecord, AVAudioSessionModeSpokenAudio) else { return };
        let opts = AVAudioSessionCategoryOptions::DefaultToSpeaker | AVAudioSessionCategoryOptions::AllowBluetoothHFP;
        if let Err(e) = s.setCategory_mode_options_error(cat, mode, opts) {
            log::warn!("dowze-note: catégorie audio refusée : {}", e.localizedDescription());
        }
    }
    observe(unsafe { AVAudioSessionInterruptionNotification }, interruption_event);
    observe(unsafe { AVAudioSessionRouteChangeNotification }, route_event);
}

/// Session active (avant d'enregistrer) ; inactive à l'arrêt pour rendre la main aux autres apps.
pub fn set_active(on: bool) {
    unsafe {
        if let Err(e) = AVAudioSession::sharedInstance().setActive_error(on) {
            log::warn!("dowze-note: session audio ({on}) : {}", e.localizedDescription());
        }
    }
}

/// Passage en arrière-plan de l'app (délégué de scène).
pub fn app_did_enter_background() {
    forward(SessionEvent::Background);
}

/// Demande l'autorisation du micro (`NSMicrophoneUsageDescription`) ; `done(accordée)` est
/// appelé sur le thread principal.
pub fn request_permission(done: impl Fn(bool) + 'static) {
    let done = std::sync::Mutex::new(Some(done));
    let main_cb = std::sync::Arc::new(dispatch2::MainThreadBound::new(done, objc2::MainThreadMarker::new().expect("thread principal")));
    let block = RcBlock::new(move |granted: Bool| {
        let cb = main_cb.clone();
        let g = granted.as_bool();
        dispatch2::DispatchQueue::main().exec_async(move || {
            let mtm = objc2::MainThreadMarker::new().expect("thread principal");
            if let Some(f) = cb.get(mtm).lock().ok().and_then(|mut o| o.take()) {
                f(g);
            }
        });
    });
    unsafe { AVAudioApplication::requestRecordPermissionWithCompletionHandler(&block) };
}

fn forward(ev: SessionEvent) {
    if let Some(cmd) = interruption_command(&ev) {
        state::audio(None, cmd);
    }
}

fn number(n: &NSNotification, key: Option<&'static NSString>) -> Option<u64> {
    let info = n.userInfo()?;
    let v = info.objectForKey(key?)?;
    v.downcast_ref::<NSNumber>().map(|n| n.as_u64())
}

fn interruption_event(n: &NSNotification) -> Option<SessionEvent> {
    match number(n, unsafe { AVAudioSessionInterruptionTypeKey })? {
        1 => Some(SessionEvent::InterruptionBegan),
        0 => Some(SessionEvent::InterruptionEnded { should_resume: number(n, unsafe { AVAudioSessionInterruptionOptionKey }).unwrap_or(0) & 1 != 0 }),
        _ => None,
    }
}

fn route_event(n: &NSNotification) -> Option<SessionEvent> {
    let reason = number(n, unsafe { AVAudioSessionRouteChangeReasonKey })?;
    let input = unsafe { AVAudioSession::sharedInstance().currentRoute().inputs().firstObject().map(|p| p.portName().to_string()) };
    Some(SessionEvent::RouteChanged { reason, input })
}

fn observe(name: Option<&'static NSString>, map: fn(&NSNotification) -> Option<SessionEvent>) {
    let Some(name) = name else { return };
    let block = RcBlock::new(move |n: NonNull<NSNotification>| {
        if let Some(ev) = map(unsafe { n.as_ref() }) {
            forward(ev);
        }
    });
    let center = NSNotificationCenter::defaultCenter();
    let token = unsafe { center.addObserverForName_object_queue_usingBlock(Some(name), None, Some(&NSOperationQueue::mainQueue()), &block) };
    OBSERVERS.with(|o| o.borrow_mut().push(token));
}
