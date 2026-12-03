//! `CADisplayLink` (ProMotion jusqu'à 120 Hz) et horloge de Core Animation.

use dowze_note_ios_core::frame::RateRange;
use objc2::rc::Retained;
use objc2::MainThreadMarker;
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes};
use objc2_quartz_core::{CADisplayLink, CAFrameRateRange};

use crate::ui::util::ActionTarget;

/// `CACurrentMediaTime()` (s) : même horloge que `UITouch.timestamp`.
pub fn media_time() -> f64 {
    objc2_quartz_core::CACurrentMediaTime()
}

/// Lien d'affichage dont chaque image appelle `on_frame(timestamp)`. Le lien **retient** sa
/// cible : `on_frame` ne doit capturer la vue que faiblement. Renvoie le lien (à invalider)
/// et la cible.
pub fn create(mtm: MainThreadMarker, on_frame: impl Fn(f64) + 'static) -> (Retained<CADisplayLink>, Retained<ActionTarget>) {
    let target = ActionTarget::new(mtm, move |sender| {
        if let Some(l) = sender.downcast_ref::<CADisplayLink>() {
            on_frame(l.timestamp());
        }
    });
    let link = unsafe { CADisplayLink::displayLinkWithTarget_selector(&target, ActionTarget::sel()) };
    set_rate(&link, RateRange::INTERACTIVE);
    unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
    link.setPaused(true);
    (link, target)
}

/// Plage de fréquences préférée.
pub fn set_rate(link: &CADisplayLink, r: RateRange) {
    link.setPreferredFrameRateRange(CAFrameRateRange { minimum: r.min, maximum: r.max, preferred: r.preferred });
}
