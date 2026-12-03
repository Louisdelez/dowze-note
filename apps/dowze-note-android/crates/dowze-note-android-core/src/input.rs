//! Android `MotionEvent` → Dowze Note ink samples, palm rejection, stylus eraser.
//!
//! The JNI-free half of the stylus pipeline: the app copies each pointer of a `MotionEvent`
//! (and each historical sample, oldest first) into a [`MotionSample`] — plain numbers — and this
//! module converts it to `nb_ink::touch::RawTouch`, the platform-neutral touch record shared with
//! the iOS shell, then classifies it with `nb_ink::touch::PalmRejection`.

use nb_ink::touch::{PalmRejection, RawTouch, TouchKind, TouchRole};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// `MotionEvent.TOOL_TYPE_*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tool {
    #[default]
    Unknown,
    Finger,
    Stylus,
    Mouse,
    Eraser,
    /// Hand palm (`TOOL_TYPE_PALM`, Android 13+ on some devices).
    Palm,
}

impl Tool {
    /// From the raw `TOOL_TYPE_*` value.
    pub fn from_raw(v: i32) -> Self {
        match v {
            1 => Tool::Finger,
            2 => Tool::Stylus,
            3 => Tool::Mouse,
            4 => Tool::Eraser,
            5 => Tool::Palm,
            _ => Tool::Unknown,
        }
    }
}

/// `MotionEvent.BUTTON_STYLUS_PRIMARY`: the barrel button (S Pen) means "erase" while held.
pub const BUTTON_STYLUS_PRIMARY: u32 = 0x20;

/// One pointer sample of a `MotionEvent` (current or historical), in physical pixels of the
/// window.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct MotionSample {
    pub x: f32,
    pub y: f32,
    /// `getEventTime` / `getHistoricalEventTime` (ns, `SystemClock.uptimeMillis` base).
    pub time_ns: i64,
    /// `AXIS_PRESSURE` (0..1, may exceed 1 on some digitizers).
    pub pressure: f32,
    /// `AXIS_TOUCH_MAJOR` (px): contact diameter.
    pub touch_major: f32,
    /// `AXIS_ORIENTATION` (rad; for a stylus: direction it points, 0 = up, +π/2 = right).
    pub orientation: f32,
    /// `AXIS_TILT` (rad; 0 = perpendicular to the screen, π/2 = flat).
    pub tilt: f32,
    pub tool: Tool,
    /// `getButtonState`.
    pub buttons: u32,
    /// Historical (coalesced) sample.
    pub historical: bool,
}

impl MotionSample {
    /// Stylus barrel button or eraser end.
    pub fn is_eraser(&self) -> bool {
        self.tool == Tool::Eraser || (self.tool == Tool::Stylus && self.buttons & BUTTON_STYLUS_PRIMARY != 0)
    }

    pub fn is_pen(&self) -> bool {
        matches!(self.tool, Tool::Stylus | Tool::Eraser)
    }

    /// Altitude (rad, π/2 = vertical), as Apple and `nb-ink` define it.
    pub fn altitude(&self) -> f64 {
        (FRAC_PI_2 - self.tilt as f64).clamp(0.0, FRAC_PI_2)
    }

    /// Azimuth (rad, 0 = toward +x, clockwise in y-down view coordinates, 0..2π).
    pub fn azimuth(&self) -> f64 {
        // Android orientation: 0 = toward −y (up), +π/2 = toward +x. Apple azimuth: 0 = +x.
        (self.orientation as f64 - FRAC_PI_2).rem_euclid(TAU)
    }
}

/// Converts a sample to the platform-neutral touch record (`x`, `y` in logical points of the
/// view: physical px minus the view origin, divided by the scale factor).
pub fn to_raw_touch(s: &MotionSample, scale: f32, origin: (f32, f32)) -> RawTouch {
    let scale = if scale > 0.0 { scale } else { 1.0 } as f64;
    let kind = match s.tool {
        Tool::Stylus | Tool::Eraser => TouchKind::Pencil,
        Tool::Mouse => TouchKind::Pointer,
        _ => TouchKind::Finger,
    };
    let pen = kind == TouchKind::Pencil;
    RawTouch {
        x: (s.x - origin.0) as f64 / scale,
        y: (s.y - origin.1) as f64 / scale,
        timestamp: s.time_ns as f64 / 1e9,
        force: if pen { s.pressure.clamp(0.0, 1.0) as f64 } else { 0.0 },
        max_force: if pen { 1.0 } else { 0.0 },
        altitude: if pen { s.altitude() } else { FRAC_PI_2 },
        azimuth: if pen { s.azimuth() } else { 0.0 },
        roll: 0.0,
        kind,
        major_radius: if s.tool == Tool::Palm { 1000.0 } else { s.touch_major as f64 / 2.0 / scale },
        estimated: 0,
        expecting_update: 0,
        update_index: None,
        coalesced: s.historical,
        predicted: false,
    }
}

/// Role of a touch: draw, navigate (scroll / zoom) or reject (palm).
pub fn classify(rejection: &PalmRejection, s: &MotionSample, scale: f32) -> TouchRole {
    if s.tool == Tool::Palm {
        return TouchRole::Reject;
    }
    rejection.classify(&to_raw_touch(s, scale, (0.0, 0.0)))
}

/// Tracks whether a stylus has been seen: Notability's default is "only the stylus writes" once
/// a pen is used, fingers write until then (devices without a pen).
#[derive(Clone, Debug)]
pub struct PenPolicy {
    pub rejection: PalmRejection,
    /// User setting "draw with finger" (`None` = automatic: until a pen is seen).
    pub finger_draws: Option<bool>,
    pen_seen: bool,
}

impl Default for PenPolicy {
    fn default() -> Self {
        Self { rejection: PalmRejection { pencil_only: false, ..Default::default() }, finger_draws: None, pen_seen: false }
    }
}

impl PenPolicy {
    /// Updates the policy with a sample and returns its role.
    pub fn role(&mut self, s: &MotionSample, scale: f32) -> TouchRole {
        if s.is_pen() {
            self.pen_seen = true;
        }
        let finger_draws = self.finger_draws.unwrap_or(!self.pen_seen);
        self.rejection.pencil_only = !finger_draws;
        classify(&self.rejection, s, scale)
    }

    pub fn pen_seen(&self) -> bool {
        self.pen_seen
    }
}

/// Normalises an angle to (−π, π].
pub fn wrap_pi(a: f64) -> f64 {
    let mut a = a.rem_euclid(TAU);
    if a > PI {
        a -= TAU;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pen(tilt: f32, orientation: f32) -> MotionSample {
        MotionSample { x: 300.0, y: 200.0, time_ns: 1_500_000_000, pressure: 0.5, touch_major: 4.0, orientation, tilt, tool: Tool::Stylus, ..Default::default() }
    }

    #[test]
    fn stylus_angles() {
        let s = pen(0.0, 0.0);
        assert!((s.altitude() - FRAC_PI_2).abs() < 1e-6);
        // Pointing up (−y) = azimuth 3π/2 in Apple's convention.
        assert!((s.azimuth() - 1.5 * PI).abs() < 1e-6);
        let s = pen(FRAC_PI_2 as f32 / 2.0, FRAC_PI_2 as f32);
        assert!((s.altitude() - FRAC_PI_2 / 2.0).abs() < 1e-6);
        assert!(s.azimuth().abs() < 1e-6, "pointing right = 0");
    }

    #[test]
    fn raw_touch_in_logical_points() {
        let t = to_raw_touch(&pen(0.2, 0.0), 2.0, (100.0, 0.0));
        assert_eq!((t.x, t.y), (100.0, 100.0));
        assert_eq!(t.kind, TouchKind::Pencil);
        assert_eq!(t.pressure(), Some(0.5));
        assert!((t.timestamp - 1.5).abs() < 1e-9);
        let f = to_raw_touch(&MotionSample { tool: Tool::Finger, touch_major: 40.0, ..Default::default() }, 2.0, (0.0, 0.0));
        assert_eq!(f.pressure(), None);
        assert_eq!(f.major_radius, 10.0);
    }

    #[test]
    fn eraser_end_and_button() {
        assert!(MotionSample { tool: Tool::Eraser, ..Default::default() }.is_eraser());
        assert!(MotionSample { tool: Tool::Stylus, buttons: BUTTON_STYLUS_PRIMARY, ..Default::default() }.is_eraser());
        assert!(!pen(0.0, 0.0).is_eraser());
    }

    #[test]
    fn palm_rejection_after_pen() {
        let mut p = PenPolicy::default();
        let finger = MotionSample { tool: Tool::Finger, touch_major: 20.0, ..Default::default() };
        assert_eq!(p.role(&finger, 1.0), TouchRole::Draw, "no pen yet: finger draws");
        assert_eq!(p.role(&pen(0.0, 0.0), 1.0), TouchRole::Draw);
        assert_eq!(p.role(&finger, 1.0), TouchRole::Navigate, "pen seen: finger scrolls");
        let palm = MotionSample { tool: Tool::Finger, touch_major: 120.0, ..Default::default() };
        assert_eq!(p.role(&palm, 1.0), TouchRole::Reject);
        assert_eq!(p.role(&MotionSample { tool: Tool::Palm, ..Default::default() }, 1.0), TouchRole::Reject);
        p.finger_draws = Some(true);
        assert_eq!(p.role(&finger, 1.0), TouchRole::Draw);
    }

    #[test]
    fn wrap() {
        assert!((wrap_pi(3.0 * PI / 2.0) + PI / 2.0).abs() < 1e-9);
    }
}
