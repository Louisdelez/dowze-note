//! Entrées iOS / iPadOS, partie UIKit : lecture des `UITouch` (réels, fusionnés, prédits) dans
//! un [`nb_ink::touch::RawTouch`], puis conversion, rejet de la paume et suivi des propriétés
//! estimées par `nb_ink::touch` (indépendant de la plateforme).
//!
//! État : vérifié par `cargo check/clippy --target aarch64-apple-ios` (sans SDK ni Xcode, donc
//! jamais lié ni exécuté). La vue `DowzeNoteInkView` (sous-classe de `UIView`) est posée au-dessus
//! de la vue Metal ; ses `touchesBegan/Moved/Ended/Cancelled` appellent `on_touches`, et
//! `touchesEstimatedPropertiesUpdated:` appelle `on_update` (corrections à appliquer avec
//! `EstimationTracker::resolve` puis `StrokeBuilder::update_sample`). winit ne transmet pas
//! l'`UIEvent` (ni fusionnés ni prédits) : cette vue est la raison d'être du module.

use crate::record::Phase;
use nb_ink::touch::{RawTouch, TouchKind};
use objc2::rc::Retained;
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_foundation::{NSObject, NSSet};
use objc2_ui_kit::{UIEvent, UIResponder, UITouch, UITouchType, UIView};

/// Lit un `UITouch` (repère de `view`).
pub fn read_touch(touch: &UITouch, view: &UIView, coalesced: bool, predicted: bool) -> RawTouch {
    let p = touch.preciseLocationInView(Some(view));
    let kind = match touch.r#type() {
        UITouchType::Pencil => TouchKind::Pencil,
        UITouchType::Direct => TouchKind::Finger,
        UITouchType::IndirectPointer => TouchKind::Pointer,
        _ => TouchKind::Indirect,
    };
    let pen = kind == TouchKind::Pencil;
    RawTouch {
        x: p.x,
        y: p.y,
        timestamp: touch.timestamp(),
        force: touch.force(),
        max_force: touch.maximumPossibleForce(),
        altitude: if pen { touch.altitudeAngle() } else { core::f64::consts::FRAC_PI_2 },
        azimuth: if pen { touch.azimuthAngleInView(Some(view)) } else { 0.0 },
        roll: if pen { touch.rollAngle() } else { 0.0 },
        kind,
        major_radius: touch.majorRadius(),
        estimated: touch.estimatedProperties().0 as u8,
        expecting_update: touch.estimatedPropertiesExpectingUpdates().0 as u8,
        update_index: touch.estimationUpdateIndex().map(|n| n.unsignedLongLongValue()),
        coalesced,
        predicted,
    }
}

/// Touchers fusionnés puis prédits d'un toucher pour un événement.
pub fn event_touches(touch: &UITouch, event: Option<&UIEvent>, view: &UIView) -> (Vec<RawTouch>, Vec<RawTouch>) {
    let Some(event) = event else {
        return (vec![read_touch(touch, view, false, false)], vec![]);
    };
    let coalesced: Vec<RawTouch> = event.coalescedTouchesForTouch(touch).map(|a| a.iter().map(|t| read_touch(&t, view, true, false)).collect()).unwrap_or_default();
    let predicted: Vec<RawTouch> = event.predictedTouchesForTouch(touch).map(|a| a.iter().map(|t| read_touch(&t, view, false, true)).collect()).unwrap_or_default();
    let coalesced = if coalesced.is_empty() { vec![read_touch(touch, view, false, false)] } else { coalesced };
    (coalesced, predicted)
}

/// Rappel des touchers : (phase, fusionnés, prédits).
pub type TouchCallback = Box<dyn Fn(Phase, Vec<RawTouch>, Vec<RawTouch>)>;
/// Rappel des corrections de propriétés estimées.
pub type UpdateCallback = Box<dyn Fn(Vec<RawTouch>)>;

pub struct InkViewIvars {
    pub on_touches: TouchCallback,
    pub on_update: UpdateCallback,
}

define_class!(
    /// Vue transparente qui capte le stylet et le doigt avec tous les échantillons.
    #[unsafe(super(UIView, UIResponder, NSObject))]
    #[name = "DowzeNoteInkView"]
    #[thread_kind = MainThreadOnly]
    #[ivars = InkViewIvars]
    pub struct DowzeNoteInkView;

    impl DowzeNoteInkView {
        #[unsafe(method(touchesBegan:withEvent:))]
        fn touches_began(&self, touches: &NSSet<UITouch>, event: Option<&UIEvent>) {
            self.forward(Phase::Down, touches, event);
        }

        #[unsafe(method(touchesMoved:withEvent:))]
        fn touches_moved(&self, touches: &NSSet<UITouch>, event: Option<&UIEvent>) {
            self.forward(Phase::Move, touches, event);
        }

        #[unsafe(method(touchesEnded:withEvent:))]
        fn touches_ended(&self, touches: &NSSet<UITouch>, event: Option<&UIEvent>) {
            self.forward(Phase::Up, touches, event);
        }

        #[unsafe(method(touchesCancelled:withEvent:))]
        fn touches_cancelled(&self, touches: &NSSet<UITouch>, event: Option<&UIEvent>) {
            self.forward(Phase::Up, touches, event);
        }

        #[unsafe(method(touchesEstimatedPropertiesUpdated:))]
        fn touches_updated(&self, touches: &NSSet<UITouch>) {
            let view: &UIView = self;
            let updates = touches.iter().map(|t| read_touch(&t, view, false, false)).collect();
            (self.ivars().on_update)(updates);
        }
    }
);

impl DowzeNoteInkView {
    pub fn new(mtm: MainThreadMarker, on_touches: TouchCallback, on_update: UpdateCallback) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(InkViewIvars { on_touches, on_update });
        unsafe { msg_send![super(this), init] }
    }

    fn forward(&self, phase: Phase, touches: &NSSet<UITouch>, event: Option<&UIEvent>) {
        let view: &UIView = self;
        for touch in touches.iter() {
            let (samples, predicted) = event_touches(&touch, event, view);
            (self.ivars().on_touches)(phase, samples, predicted);
        }
    }
}
