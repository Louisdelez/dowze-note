//! Entrées stylet et gestes natifs, hors de Slint (dont le `PointerEvent` n'a ni pression, ni
//! inclinaison, ni type de pointeur, et qui ne reçoit pas le pincement du trackpad).
//!
//! * macOS : moniteur local `NSEvent` (objc2) qui lit `pressure`, `tilt` et le sous-type
//!   « tablette » de chaque événement souris **avant** winit ; la proximité de tablette donne le
//!   côté gomme du stylet ; `NSEventTypeMagnify` (pincement du trackpad) est remis au rappel
//!   enregistré par [`set_pinch_handler`].
//! * Windows : `WM_POINTER` par sous-classement de la fenêtre winit ([`install_for_window`]) :
//!   pression (0…1024), inclinaison X/Y (degrés), gomme / stylet retourné, bouton du stylet. Le
//!   message continue ensuite vers winit, qui produit les événements souris habituels.
//! * Linux : rien de plus que winit (pas de pression).
//!
//! L'état est par fil (`thread_local`) : tout arrive sur le fil de l'interface.

use std::cell::{Cell, RefCell};

/// Dernier état connu du stylet.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PenState {
    pub is_pen: bool,
    pub pressure: f32,
    /// Inclinaison −1…1 (x, y) ; −1/1 ≈ ±90°.
    pub tilt: (f32, f32),
    /// Côté gomme, stylet retourné, ou bouton du stylet appuyé.
    pub eraser: bool,
}

/// Rappel de pincement : facteur multiplicatif, position (px logiques, origine en haut à gauche).
pub type PinchHandler = Box<dyn Fn(f32, f32, f32)>;

thread_local! {
    static PEN: Cell<PenState> = const { Cell::new(PenState { is_pen: false, pressure: 1.0, tilt: (0.0, 0.0), eraser: false }) };
    /// Côté gomme signalé par la proximité de tablette (macOS), conservé jusqu'à la sortie.
    static ERASER_PROXIMITY: Cell<bool> = const { Cell::new(false) };
    static PINCH: RefCell<Option<PinchHandler>> = const { RefCell::new(None) };
}

pub fn pen_state() -> PenState {
    PEN.with(|p| p.get())
}

/// Le stylet gomme-t-il (côté gomme, stylet retourné, bouton) ? La coquille passe alors à la
/// gomme le temps du trait.
pub fn eraser_active() -> bool {
    let p = pen_state();
    p.is_pen && p.eraser
}

/// Rappel du pincement du trackpad (macOS) : `f(facteur, x, y)`, à relier à
/// `EditorController::zoom_by(facteur, (x, y))` après conversion dans le repère du panneau.
pub fn set_pinch_handler(f: PinchHandler) {
    PINCH.with(|p| *p.borrow_mut() = Some(f));
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn pinch(factor: f32, x: f32, y: f32) {
    PINCH.with(|p| {
        if let Some(f) = p.borrow().as_ref() {
            f(factor, x, y);
        }
    });
}

/// Altitude / azimut (rad) d'après l'inclinaison (−1…1 ≈ ±90°).
pub fn tilt_to_angles(t: (f32, f32)) -> (f32, f32) {
    let (tx, ty) = (t.0 * 90.0, t.1 * 90.0);
    nb_ink::sample::tilt_to_altitude_azimuth(tx, ty)
}

/// Facteur de zoom d'un pincement à partir de la « magnification » AppKit (incrément relatif).
pub fn pinch_factor(magnification: f64) -> f32 {
    (1.0 + magnification).clamp(0.5, 2.0) as f32
}

#[cfg(target_os = "macos")]
pub fn install() {
    use block2::RcBlock;
    use objc2_app_kit::{NSEvent, NSEventMask, NSEventSubtype, NSEventType, NSPointingDeviceType};
    use std::ptr::NonNull;

    let mask = NSEventMask::LeftMouseDown
        | NSEventMask::LeftMouseDragged
        | NSEventMask::LeftMouseUp
        | NSEventMask::TabletPoint
        | NSEventMask::TabletProximity
        | NSEventMask::MouseMoved
        | NSEventMask::Magnify
        | NSEventMask::SmartMagnify;
    let block = RcBlock::new(|ev: NonNull<NSEvent>| -> *mut NSEvent {
        // SAFETY : AppKit passe un événement valide pendant l'appel du moniteur.
        let e = unsafe { ev.as_ref() };
        let ty = e.r#type();
        // Pincement du trackpad (zoom) ; double-tape à deux doigts = zoom intelligent (×2 / ÷2
        // laissé à la coquille : facteur 2).
        if ty == NSEventType::Magnify || ty == NSEventType::SmartMagnify {
            let (x, y) = window_point(e);
            let f = if ty == NSEventType::Magnify { pinch_factor(e.magnification()) } else { 2.0 };
            pinch(f, x, y);
            return ev.as_ptr();
        }
        // Proximité : quel bout du stylet approche (pointe ou gomme).
        let proximity = ty == NSEventType::TabletProximity || e.subtype() == NSEventSubtype::TabletProximity;
        if proximity && matches!(ty, NSEventType::TabletProximity) {
            let entering = e.isEnteringProximity();
            ERASER_PROXIMITY.with(|c| c.set(entering && e.pointingDeviceType() == NSPointingDeviceType::Eraser));
            return ev.as_ptr();
        }
        let tablet = ty == NSEventType::TabletPoint || (matches!(ty, NSEventType::LeftMouseDown | NSEventType::LeftMouseDragged | NSEventType::LeftMouseUp) && e.subtype() == NSEventSubtype::TabletPoint);
        let st = if tablet {
            let t = e.tilt();
            PenState { is_pen: true, pressure: e.pressure().clamp(0.0, 1.0), tilt: (t.x as f32, t.y as f32), eraser: ERASER_PROXIMITY.with(|c| c.get()) }
        } else {
            PenState { is_pen: false, pressure: 1.0, tilt: (0.0, 0.0), eraser: false }
        };
        PEN.with(|p| p.set(st));
        ev.as_ptr()
    });
    // SAFETY : le moniteur vit toute la durée du programme (jeton volontairement conservé).
    let token = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &block) };
    std::mem::forget(token);
    std::mem::forget(block);
}

/// Position de l'événement en points de la vue de contenu, origine en haut à gauche (= px
/// logiques de Slint).
#[cfg(target_os = "macos")]
fn window_point(e: &objc2_app_kit::NSEvent) -> (f32, f32) {
    let p = e.locationInWindow();
    let h = objc2::MainThreadMarker::new().and_then(|mtm| e.window(mtm)).and_then(|w| w.contentView()).map(|v| v.frame().size.height).unwrap_or(0.0);
    (p.x as f32, (h - p.y) as f32)
}

#[cfg(not(target_os = "macos"))]
pub fn install() {}

/// Branche les entrées natives propres à une fenêtre (Windows : `WM_POINTER`). Sans effet
/// ailleurs. La fenêtre winit n'existe qu'une fois la boucle d'événements lancée : le
/// sous-classement se fait au premier événement de fenêtre reçu.
#[cfg(windows)]
pub fn install_for_window(w: &slint::Window) {
    use slint::winit_030::{EventResult, WinitWindowAccessor};
    if win::try_install(w) {
        return;
    }
    let done = Cell::new(false);
    w.on_winit_window_event(move |w, _ev| {
        if !done.get() {
            done.set(win::try_install(w));
        }
        EventResult::Propagate
    });
}

#[cfg(not(windows))]
pub fn install_for_window(_w: &slint::Window) {}

#[cfg(windows)]
mod win {
    //! `WM_POINTER` : sous-classement de la fenêtre winit.

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::Input::Pointer::{GetPointerPenInfo, GetPointerType, POINTER_FLAG_INCONTACT, POINTER_PEN_INFO};
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{PEN_FLAG_BARREL, PEN_FLAG_ERASER, PEN_FLAG_INVERTED, POINTER_INPUT_TYPE, PT_PEN, WM_POINTERDOWN, WM_POINTERLEAVE, WM_POINTERUP, WM_POINTERUPDATE};

    use super::{PenState, PEN};

    /// Identifiant de notre sous-classe.
    const SUBCLASS_ID: usize = 0x456e_6372; // « Encr »

    /// Pression `WM_POINTER` (0…1024) → 0…1.
    pub fn pressure_of(raw: u32) -> f32 {
        (raw as f32 / 1024.0).clamp(0.0, 1.0)
    }

    /// Inclinaison `WM_POINTER` (degrés, −90…90) → −1…1 (repère de `tilt_to_angles`).
    pub fn tilt_of(tx: i32, ty: i32) -> (f32, f32) {
        ((tx as f32 / 90.0).clamp(-1.0, 1.0), (ty as f32 / 90.0).clamp(-1.0, 1.0))
    }

    unsafe extern "system" fn subclass_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, _id: usize, _data: usize) -> LRESULT {
        if matches!(msg, WM_POINTERDOWN | WM_POINTERUPDATE | WM_POINTERUP | WM_POINTERLEAVE) {
            // GET_POINTERID_WPARAM : mot de poids faible.
            let id = (wparam & 0xFFFF) as u32;
            let mut ty: POINTER_INPUT_TYPE = 0;
            // SAFETY : appels Win32 avec des tampons locaux valides, sur le fil de la fenêtre.
            let is_pen = unsafe { GetPointerType(id, &mut ty) } != 0 && ty == PT_PEN;
            let st = if is_pen {
                let mut info: POINTER_PEN_INFO = unsafe { std::mem::zeroed() };
                if unsafe { GetPointerPenInfo(id, &mut info) } != 0 {
                    let touching = info.pointerInfo.pointerFlags & POINTER_FLAG_INCONTACT != 0;
                    let flags = info.penFlags;
                    PenState {
                        is_pen: true,
                        pressure: if touching { pressure_of(info.pressure) } else { 0.0 },
                        tilt: tilt_of(info.tiltX, info.tiltY),
                        eraser: flags & (PEN_FLAG_ERASER | PEN_FLAG_INVERTED | PEN_FLAG_BARREL) != 0,
                    }
                } else {
                    PenState { is_pen: true, pressure: 1.0, tilt: (0.0, 0.0), eraser: false }
                }
            } else {
                PenState { is_pen: false, pressure: 1.0, tilt: (0.0, 0.0), eraser: false }
            };
            PEN.with(|p| p.set(st));
        }
        // Le message poursuit son chemin : winit en tire les événements souris.
        unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
    }

    /// Sous-classe la fenêtre `hwnd` (idempotent : même identifiant de sous-classe).
    pub fn subclass(hwnd: HWND) -> bool {
        // SAFETY : `hwnd` est la fenêtre winit vivante, appelée sur son fil.
        unsafe { SetWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID, 0) != 0 }
    }

    /// HWND de la fenêtre Slint (winit), s'il existe déjà.
    fn hwnd_of(w: &slint::Window) -> Option<HWND> {
        use slint::winit_030::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use slint::winit_030::WinitWindowAccessor;
        w.with_winit_window(|ww| match ww.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(h.hwnd.get() as HWND),
            _ => None,
        })
        .flatten()
    }

    /// Sous-classe la fenêtre si elle existe déjà ; `false` sinon (réessayer plus tard).
    pub fn try_install(w: &slint::Window) -> bool {
        let Some(h) = hwnd_of(w) else { return false };
        if !subclass(h) {
            eprintln!("WM_POINTER : sous-classement impossible");
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinch_factor_is_bounded_and_relative() {
        assert!((pinch_factor(0.1) - 1.1).abs() < 1e-6);
        assert!((pinch_factor(-0.05) - 0.95).abs() < 1e-6);
        assert_eq!(pinch_factor(5.0), 2.0);
        assert_eq!(pinch_factor(-3.0), 0.5);
    }

    #[test]
    fn pinch_handler_receives_events() {
        let got = std::rc::Rc::new(Cell::new((0.0, 0.0, 0.0)));
        let g = got.clone();
        set_pinch_handler(Box::new(move |f, x, y| g.set((f, x, y))));
        pinch(1.25, 10.0, 20.0);
        assert_eq!(got.get(), (1.25, 10.0, 20.0));
    }

    #[test]
    fn eraser_needs_pen() {
        PEN.with(|p| p.set(PenState { is_pen: false, pressure: 1.0, tilt: (0.0, 0.0), eraser: true }));
        assert!(!eraser_active());
        PEN.with(|p| p.set(PenState { is_pen: true, pressure: 0.5, tilt: (0.0, 0.0), eraser: true }));
        assert!(eraser_active());
    }
}
