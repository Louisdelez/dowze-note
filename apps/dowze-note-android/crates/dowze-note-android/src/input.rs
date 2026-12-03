//! Raw stylus input: every `MotionEvent` passes through the hook installed in Slint's
//! (patched) Android backend before Slint sees it. The hook copies the pointer's current and
//! historical samples (pressure, tilt, orientation, tool type, buttons), classifies the touch
//! (palm rejection with `nb_ink::touch::PalmRejection`), swallows palms, tracks two-finger
//! pinches, and forwards hover events to the accessibility bridge (TalkBack's explore by touch).
//! The canvas callback then reads the stashed samples — Slint's own `PointerEvent` carries only
//! a position.

use std::cell::RefCell;

use dowze_note_android_core::input::{MotionSample, PenPolicy, Tool};
use nb_ink::touch::TouchRole;

#[cfg(target_os = "android")]
use i_slint_backend_android_activity::android_activity::input::{Axis, MotionAction, MotionEvent};

/// What the canvas callback needs about the gesture in progress.
#[derive(Clone, Debug, Default)]
pub struct PenFrame {
    /// Samples of the primary pointer since the last canvas callback (historical first).
    pub samples: Vec<MotionSample>,
    /// Role of the gesture (decided at the first contact).
    pub role: Option<TouchRole>,
    /// Stylus eraser end or barrel button at the first contact.
    pub eraser: bool,
    pub scale: f32,
    pub offset: (i32, i32),
    /// Event time (ns, CLOCK_MONOTONIC) of the newest input, for the latency measurement.
    pub last_event_ns: i64,
    /// Two-finger pinch: zoom factor accumulated since the last read, and its center
    /// (window physical px).
    pub pinch: Option<(f32, f32, f32)>,
    pinch_dist: Option<f32>,
    /// Pointer count of the last event.
    pub pointers: usize,
    /// Hover (stylus or explore by touch): last position, tool.
    pub hover: Option<(f32, f32, Tool)>,
    /// Canvas gesture in progress: offset from window logical coordinates to the pane's.
    /// Slint 1.18's Android backend turns touch moves into no `pointer-event` of kind `move`
    /// for a `TouchArea`, so the hook forwards the moves of a canvas gesture itself.
    pub canvas: Option<(f32, f32)>,
}

/// Starts (or ends, with `None`) forwarding the moves of the current gesture to the canvas.
pub fn set_canvas_gesture(offset: Option<(f32, f32)>) {
    PEN.with(|p| p.borrow_mut().canvas = offset);
}

thread_local! {
    pub static PEN: RefCell<PenFrame> = RefCell::new(PenFrame { scale: 1.0, ..Default::default() });
    pub static POLICY: RefCell<PenPolicy> = RefCell::new(PenPolicy::default());
}

/// Monotonic clock (ns), same base as `MotionEvent.getEventTime`.
pub fn now_ns() -> i64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    ts.tv_sec as i64 * 1_000_000_000 + ts.tv_nsec as i64
}

/// Takes the samples collected since the last call (the canvas callback consumes them).
pub fn take() -> (Vec<MotionSample>, Option<TouchRole>, bool, f32, (i32, i32)) {
    PEN.with(|p| {
        let mut p = p.borrow_mut();
        (std::mem::take(&mut p.samples), p.role, p.eraser, p.scale, p.offset)
    })
}

pub fn take_pinch() -> Option<(f32, f32, f32)> {
    PEN.with(|p| p.borrow_mut().pinch.take())
}

pub fn set_finger_draws(v: Option<bool>) {
    POLICY.with(|p| p.borrow_mut().finger_draws = v);
}

pub fn finger_draws() -> bool {
    POLICY.with(|p| {
        let p = p.borrow();
        p.finger_draws.unwrap_or(!p.pen_seen())
    })
}

pub fn pen_seen() -> bool {
    POLICY.with(|p| p.borrow().pen_seen())
}

#[cfg(target_os = "android")]
fn sample_of(p: &i_slint_backend_android_activity::android_activity::input::Pointer<'_>, time_ns: i64, buttons: u32) -> MotionSample {
    MotionSample {
        x: p.x(),
        y: p.y(),
        time_ns,
        pressure: p.pressure(),
        touch_major: p.touch_major(),
        orientation: p.orientation(),
        tilt: p.axis_value(Axis::Tilt),
        tool: Tool::from_raw(u32::from(p.tool_type()) as i32),
        buttons,
        historical: false,
    }
}

/// The hook (see `vendor/i-slint-backend-android-activity`). Returns `true` to swallow.
#[cfg(target_os = "android")]
pub fn hook(ev: &MotionEvent<'_>, scale: f32, offset: (i32, i32)) -> bool {
    let action = ev.action();
    let buttons = ev.button_state().0;
    let time = ev.event_time();
    let count = ev.pointer_count();
    // Hover: stylus hover (cursor preview) and TalkBack's explore by touch (finger hovers).
    if matches!(action, MotionAction::HoverEnter | MotionAction::HoverMove | MotionAction::HoverExit) {
        if let Some(p) = ev.pointers().next() {
            let tool = Tool::from_raw(u32::from(p.tool_type()) as i32);
            let (x, y) = (p.x(), p.y());
            PEN.with(|f| f.borrow_mut().hover = (action != MotionAction::HoverExit).then_some((x, y, tool)));
            let code = match action {
                MotionAction::HoverEnter => 9,
                MotionAction::HoverExit => 10,
                _ => 7,
            };
            if crate::a11y::forward_hover(code, x, y) {
                return true;
            }
        }
        return false;
    }
    let Some(primary) = ev.pointers().next() else { return false };
    let forward_move = action == MotionAction::Move;
    log::debug!("MotionEvent {action:?} ({:.0}, {:.0}) outil {:?} pression {:.2} historique {}", primary.x(), primary.y(), primary.tool_type(), primary.pressure(), primary.history().count());
    let mut swallow = false;
    PEN.with(|f| {
        let mut f = f.borrow_mut();
        f.scale = scale;
        f.offset = offset;
        f.last_event_ns = time;
        f.pointers = count;
        let current = sample_of(&primary, time, buttons);
        if action == MotionAction::Down {
            f.samples.clear();
            f.pinch_dist = None;
            f.eraser = current.is_eraser();
            let role = POLICY.with(|pol| pol.borrow_mut().role(&current, scale));
            f.role = Some(role);
            if role == TouchRole::Reject {
                swallow = true;
            }
        } else if f.role == Some(TouchRole::Reject) {
            swallow = true;
            if matches!(action, MotionAction::Up | MotionAction::Cancel) {
                f.role = None;
            }
        }
        // Coalesced samples of the primary pointer, oldest first, then the current one.
        if matches!(action, MotionAction::Move) {
            for h in primary.history() {
                f.samples.push(MotionSample {
                    x: h.x(),
                    y: h.y(),
                    time_ns: h.event_time(),
                    pressure: h.pressure(),
                    touch_major: h.touch_major(),
                    orientation: h.orientation(),
                    tilt: h.axis_value(Axis::Tilt),
                    tool: current.tool,
                    buttons,
                    historical: true,
                });
            }
        }
        f.samples.push(current);
        // Keep the stash bounded if the canvas does not consume (gesture over the chrome).
        if f.samples.len() > 512 {
            let n = f.samples.len() - 256;
            f.samples.drain(..n);
        }
        // Two fingers: pinch to zoom (Slint 1.18 gives the canvas only the first touch).
        if count >= 2 && f.role != Some(TouchRole::Reject) {
            let a = ev.pointer_at_index(0);
            let b = ev.pointer_at_index(1);
            let d = ((a.x() - b.x()).powi(2) + (a.y() - b.y()).powi(2)).sqrt();
            let (cx, cy) = ((a.x() + b.x()) / 2.0, (a.y() + b.y()) / 2.0);
            if let Some(d0) = f.pinch_dist {
                if d0 > 1.0 && d > 1.0 {
                    let k = d / d0;
                    let acc = f.pinch.map(|p| p.0).unwrap_or(1.0) * k;
                    f.pinch = Some((acc, cx, cy));
                }
            }
            f.pinch_dist = Some(d);
        } else {
            f.pinch_dist = None;
        }
        if matches!(action, MotionAction::Up | MotionAction::Cancel) {
            f.pinch_dist = None;
        }
    });
    // Canvas gesture: moves go straight to the editor (pane coordinates).
    if forward_move && !swallow {
        let target = PEN.with(|f| {
            let f = f.borrow();
            f.canvas.map(|(dx, dy)| ((primary.x() - offset.0 as f32) / scale + dx, (primary.y() - offset.1 as f32) / scale + dy))
        });
        if let Some((x, y)) = target {
            crate::app::canvas_move(x, y);
            return true;
        }
    }
    swallow
}

#[cfg(target_os = "android")]
pub fn install() {
    i_slint_backend_android_activity::set_motion_event_hook(Some(Box::new(hook)));
    // Back key (Android < 13, or 13+ when no predictive-back callback is registered and the
    // key still reaches the app): decided on key down, the matching key up is swallowed too.
    let mut swallow_up = false;
    i_slint_backend_android_activity::set_key_event_hook(Some(Box::new(move |k| {
        use i_slint_backend_android_activity::android_activity::input::{KeyAction, Keycode};
        if k.key_code() != Keycode::Back {
            return false;
        }
        match k.action() {
            KeyAction::Down => {
                if k.repeat_count() > 0 {
                    return swallow_up;
                }
                swallow_up = crate::app::system_back();
                swallow_up
            }
            KeyAction::Up => std::mem::take(&mut swallow_up),
            _ => false,
        }
    })));
}

#[cfg(not(target_os = "android"))]
pub fn install() {}
