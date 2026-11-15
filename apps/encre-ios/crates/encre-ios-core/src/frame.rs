//! Cadence du `CADisplayLink`.
//!
//! ProMotion : 120 Hz pendant un trait ou une navigation (`preferredFrameRateRange`
//! min 80, max 120, préféré 120 ; `CADisableMinimumFrameDurationOnPhone` dans l'Info.plist
//! pour l'iPhone), 60 Hz pour les animations et les tuiles en attente, **pause** quand rien ne
//! bouge (économie d'énergie). Toute entrée réveille le lien d'affichage.

/// Plage de fréquences (`CAFrameRateRange`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RateRange {
    pub min: f32,
    pub max: f32,
    pub preferred: f32,
}

impl RateRange {
    pub const INTERACTIVE: RateRange = RateRange { min: 80.0, max: 120.0, preferred: 120.0 };
    pub const ANIMATION: RateRange = RateRange { min: 30.0, max: 120.0, preferred: 60.0 };
}

/// Ce qui occupe le canevas pendant cette image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Activity {
    pub drawing: bool,
    pub navigating: bool,
    /// Animations de l'éditeur (`EditorController::tick` → vrai : laser, navigateur…).
    pub animating: bool,
    /// Tuiles de page encore à rendre.
    pub tiles_pending: bool,
    /// Survol du Pencil (aperçu à suivre).
    pub hovering: bool,
}

impl Activity {
    fn interactive(&self) -> bool {
        self.drawing || self.navigating || self.hovering
    }
    fn busy(&self) -> bool {
        self.interactive() || self.animating || self.tiles_pending
    }
}

/// Décision après une image.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameDecision {
    /// `CADisplayLink.paused` à appliquer.
    pub paused: bool,
    pub range: RateRange,
}

/// Images calmes avant la mise en pause.
pub const IDLE_FRAMES_BEFORE_PAUSE: u32 = 12;

/// Régulateur.
#[derive(Clone, Debug, Default)]
pub struct FramePacer {
    idle: u32,
    paused: bool,
    dirty: bool,
    /// Statistiques : intervalle moyen (ms) lissé.
    pub frame_ms: f64,
    last_ts: Option<f64>,
}

impl FramePacer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Une entrée ou un changement demande une image : le lien reprend.
    pub fn request(&mut self) -> bool {
        self.dirty = true;
        self.idle = 0;
        let was = self.paused;
        self.paused = false;
        was
    }

    /// Faut-il dessiner cette image ?
    pub fn should_render(&self, a: &Activity) -> bool {
        self.dirty || a.busy()
    }

    /// Après une image (`timestamp` du `CADisplayLink`, en s).
    pub fn frame_done(&mut self, a: &Activity, timestamp: f64) -> FrameDecision {
        if let Some(l) = self.last_ts {
            let dt = (timestamp - l) * 1000.0;
            if dt > 0.0 && dt < 250.0 {
                self.frame_ms = if self.frame_ms == 0.0 { dt } else { self.frame_ms * 0.9 + dt * 0.1 };
            }
        }
        self.last_ts = Some(timestamp);
        self.dirty = false;
        if a.busy() {
            self.idle = 0;
        } else {
            self.idle += 1;
        }
        if self.idle >= IDLE_FRAMES_BEFORE_PAUSE {
            self.paused = true;
            self.last_ts = None;
        }
        FrameDecision { paused: self.paused, range: if a.interactive() { RateRange::INTERACTIVE } else { RateRange::ANIMATION } }
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pauses_when_idle_and_wakes_on_input() {
        let mut p = FramePacer::new();
        p.request();
        let draw = Activity { drawing: true, ..Default::default() };
        let d = p.frame_done(&draw, 0.0);
        assert_eq!((d.paused, d.range), (false, RateRange::INTERACTIVE));
        let d = p.frame_done(&draw, 1.0 / 120.0);
        assert!(!d.paused);
        assert!((p.frame_ms - 8.333).abs() < 0.01);
        let idle = Activity::default();
        let mut last = d;
        for i in 0..IDLE_FRAMES_BEFORE_PAUSE {
            assert!(!p.should_render(&idle) || i == 0);
            last = p.frame_done(&idle, 0.1 + i as f64 / 60.0);
        }
        assert!(last.paused);
        assert!(p.request());
        assert!(p.should_render(&idle));
        let t = Activity { tiles_pending: true, ..Default::default() };
        assert_eq!(p.frame_done(&t, 5.0).range, RateRange::ANIMATION);
    }
}
