//! Arbitre des touchers du canevas.
//!
//! Le canevas reçoit lui-même tous les `UITouch` (`touchesBegan/Moved/Ended/Cancelled`) pour
//! garder les échantillons fusionnés et prédits ; les reconnaisseurs de gestes UIKit
//! annuleraient les touchers (`cancelsTouchesInView`) et ajouteraient du retard. Cet arbitre
//! décide donc, toucher par toucher, ce qui trace et ce qui navigue :
//!
//! * **Pencil** : trace toujours. Pendant un trait au Pencil, et pendant
//!   [`ArbiterConfig::palm_grace_ms`] après, les doigts sont ignorés (paume posée) ;
//! * **rejet de la paume** : un toucher plus large que [`ArbiterConfig::palm_radius`] (rayon
//!   majeur de `UITouch.majorRadius`) est ignoré ;
//! * **doigt** : si « dessiner au doigt » est activé, un doigt seul trace (le trait commence
//!   tout de suite pour ne pas ajouter de latence, et il est annulé si un second doigt arrive
//!   dans [`ArbiterConfig::second_finger_window_ms`]) ; sinon un doigt seul fait défiler ;
//! * **deux doigts** : pincer pour zoomer et glisser pour défiler ; un tap bref à deux doigts
//!   annule ; **trois doigts** : un tap bref rétablit (inventaire §25) ;
//! * **pointeur indirect** (souris, trackpad, `UITouchType.indirectPointer`) : trace comme un
//!   stylet sans pression (le défilement au trackpad arrive par `UIPanGestureRecognizer`).

use std::collections::BTreeMap;

use crate::geometry::Point;

/// Type de toucher : celui de `nb_ink::touch` (commun à toutes les coquilles).
pub use nb_ink::touch::TouchKind;

/// Phase (`UITouchPhase` réduite).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Began,
    Moved,
    Ended,
    Cancelled,
}

/// Un toucher vu par l'arbitre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    /// Identifiant stable pendant la vie du toucher (adresse du `UITouch`).
    pub id: u64,
    pub kind: TouchKind,
    pub phase: Phase,
    /// Position dans la vue (pt).
    pub pos: Point,
    /// Horodatage (ms).
    pub t: f64,
    /// Rayon majeur (pt), 0 si inconnu.
    pub major_radius: f64,
}

/// Phase d'un trait routé vers l'éditeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawPhase {
    Begin,
    Move,
    End,
    /// Le trait commencé doit être abandonné (second doigt, paume, annulation système).
    Cancel,
}

/// Phase de navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavPhase {
    Begin,
    Change,
    End,
}

/// Décision de l'arbitre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Output {
    /// Router ce toucher (et ses échantillons fusionnés/prédits) vers l'outil courant.
    Draw { id: u64, phase: DrawPhase },
    /// Navigation : déplacement (pt, incrémental), facteur de zoom incrémental, centre (pt).
    Navigate { phase: NavPhase, pan: Point, scale: f64, center: Point },
    /// Tap à deux doigts.
    Undo,
    /// Tap à trois doigts.
    Redo,
}

/// Réglages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArbiterConfig {
    /// « Dessiner au doigt » (réglage de Dowze Note, comme l'option de la référence).
    pub draw_with_finger: bool,
    /// Gestes d'annulation (tap à 2 doigts) et de rétablissement (tap à 3 doigts).
    pub tap_undo: bool,
    pub tap_redo: bool,
    /// Au-delà de ce rayon majeur (pt), le toucher est une paume.
    pub palm_radius: f64,
    /// Après un trait au Pencil, les doigts sont ignorés pendant ce délai (ms).
    pub palm_grace_ms: f64,
    /// Durée maximale d'un tap multi-doigts (ms).
    pub tap_max_ms: f64,
    /// Déplacement maximal d'un tap ou avant de commencer à naviguer (pt).
    pub slop: f64,
    /// Variation relative de l'écart des doigts qui déclenche le zoom.
    pub pinch_threshold: f64,
    /// Un second doigt arrivé dans ce délai annule le trait au doigt commencé (ms).
    pub second_finger_window_ms: f64,
}

impl Default for ArbiterConfig {
    fn default() -> Self {
        ArbiterConfig {
            draw_with_finger: false,
            tap_undo: true,
            tap_redo: true,
            palm_radius: 40.0,
            palm_grace_ms: 450.0,
            tap_max_ms: 300.0,
            slop: 10.0,
            pinch_threshold: 0.04,
            second_finger_window_ms: 150.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    start: Point,
    pos: Point,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Idle,
    /// Trait au Pencil ou au pointeur.
    PenDraw { id: u64 },
    /// Trait au doigt (annulable par un second doigt).
    FingerDraw { id: u64, began: f64 },
    /// Doigts posés, en attente : tap ou navigation.
    Fingers { began: f64, max: usize, tap: bool, navigating: bool },
}

/// Arbitre des touchers d'un canevas.
#[derive(Clone, Debug)]
pub struct TouchArbiter {
    pub config: ArbiterConfig,
    mode: Mode,
    fingers: BTreeMap<u64, Finger>,
    /// Touchers ignorés jusqu'à leur fin (paumes, doigts posés pendant un trait).
    ignored: Vec<u64>,
    last_pen_up: f64,
    /// Dernier centre et dernier écart moyen, pour les incréments.
    last_center: Point,
    last_spread: f64,
}

impl Default for TouchArbiter {
    fn default() -> Self {
        Self::new(ArbiterConfig::default())
    }
}

fn spread(points: &[Point]) -> f64 {
    let c = Point::centroid(points);
    if points.len() < 2 {
        return 0.0;
    }
    points.iter().map(|p| p.dist(c)).sum::<f64>() / points.len() as f64
}

impl TouchArbiter {
    pub fn new(config: ArbiterConfig) -> Self {
        TouchArbiter { config, mode: Mode::Idle, fingers: BTreeMap::new(), ignored: Vec::new(), last_pen_up: f64::NEG_INFINITY, last_center: Point::default(), last_spread: 0.0 }
    }

    /// Un trait est en cours (le canevas passe à 120 Hz).
    pub fn is_drawing(&self) -> bool {
        matches!(self.mode, Mode::PenDraw { .. } | Mode::FingerDraw { .. })
    }

    /// Une navigation est en cours.
    pub fn is_navigating(&self) -> bool {
        matches!(self.mode, Mode::Fingers { navigating: true, .. })
    }

    fn positions(&self) -> Vec<Point> {
        self.fingers.values().map(|f| f.pos).collect()
    }

    fn rebase(&mut self) {
        let p = self.positions();
        self.last_center = Point::centroid(&p);
        self.last_spread = spread(&p);
    }

    /// Traite un toucher et renvoie les décisions dans l'ordre.
    pub fn handle(&mut self, t: &Touch) -> Vec<Output> {
        let mut out = Vec::new();
        if t.kind == TouchKind::Indirect {
            return out;
        }
        if self.ignored.contains(&t.id) {
            if matches!(t.phase, Phase::Ended | Phase::Cancelled) {
                self.ignored.retain(|i| *i != t.id);
            }
            return out;
        }
        match t.kind {
            TouchKind::Pencil | TouchKind::Pointer => self.pen(t, &mut out),
            TouchKind::Finger => self.finger(t, &mut out),
            TouchKind::Indirect => {}
        }
        out
    }

    fn pen(&mut self, t: &Touch, out: &mut Vec<Output>) {
        match t.phase {
            Phase::Began => {
                // Le stylet l'emporte : trait au doigt abandonné, navigation terminée, doigts
                // présents considérés comme une paume.
                match self.mode {
                    Mode::FingerDraw { id, .. } => out.push(Output::Draw { id, phase: DrawPhase::Cancel }),
                    Mode::Fingers { navigating: true, .. } => out.push(Output::Navigate { phase: NavPhase::End, pan: Point::default(), scale: 1.0, center: self.last_center }),
                    Mode::PenDraw { id } if id != t.id => out.push(Output::Draw { id, phase: DrawPhase::End }),
                    _ => {}
                }
                let ids: Vec<u64> = self.fingers.keys().copied().collect();
                self.ignored.extend(ids);
                self.fingers.clear();
                self.mode = Mode::PenDraw { id: t.id };
                out.push(Output::Draw { id: t.id, phase: DrawPhase::Begin });
            }
            Phase::Moved => {
                if self.mode == (Mode::PenDraw { id: t.id }) {
                    out.push(Output::Draw { id: t.id, phase: DrawPhase::Move });
                }
            }
            Phase::Ended | Phase::Cancelled => {
                if self.mode == (Mode::PenDraw { id: t.id }) {
                    let phase = if t.phase == Phase::Ended { DrawPhase::End } else { DrawPhase::Cancel };
                    out.push(Output::Draw { id: t.id, phase });
                    self.mode = Mode::Idle;
                    if t.kind == TouchKind::Pencil {
                        self.last_pen_up = t.t;
                    }
                }
            }
        }
    }

    fn finger(&mut self, t: &Touch, out: &mut Vec<Output>) {
        let c = self.config;
        match t.phase {
            Phase::Began => {
                let palm = c.palm_radius > 0.0 && t.major_radius > c.palm_radius;
                let writing = matches!(self.mode, Mode::PenDraw { .. }) || t.t - self.last_pen_up < c.palm_grace_ms;
                if palm || writing {
                    self.ignored.push(t.id);
                    return;
                }
                self.fingers.insert(t.id, Finger { start: t.pos, pos: t.pos });
                let n = self.fingers.len();
                match self.mode {
                    Mode::Idle if n == 1 && c.draw_with_finger => {
                        self.mode = Mode::FingerDraw { id: t.id, began: t.t };
                        out.push(Output::Draw { id: t.id, phase: DrawPhase::Begin });
                    }
                    Mode::Idle => {
                        self.mode = Mode::Fingers { began: t.t, max: n, tap: n >= 2, navigating: false };
                    }
                    Mode::FingerDraw { id, began } => {
                        // Second doigt : le trait devient une navigation s'il est récent, sinon
                        // le second doigt est ignoré (on continue d'écrire).
                        if t.t - began <= c.second_finger_window_ms {
                            out.push(Output::Draw { id, phase: DrawPhase::Cancel });
                            self.mode = Mode::Fingers { began, max: n, tap: true, navigating: false };
                        } else {
                            self.fingers.remove(&t.id);
                            self.ignored.push(t.id);
                            return;
                        }
                    }
                    Mode::Fingers { began, max, tap, navigating } => {
                        // Un tap reste possible tant qu'on n'a ni bougé ni dépassé le délai.
                        let tap = (tap || max == 1) && !navigating && t.t - began <= c.tap_max_ms;
                        self.mode = Mode::Fingers { began, max: max.max(n), tap, navigating };
                    }
                    Mode::PenDraw { .. } => unreachable!("doigts ignorés pendant un trait"),
                }
                self.rebase();
            }
            Phase::Moved => {
                let Some(f) = self.fingers.get_mut(&t.id) else { return };
                f.pos = t.pos;
                let moved = f.pos.dist(f.start);
                match self.mode {
                    Mode::FingerDraw { id, .. } if id == t.id => out.push(Output::Draw { id, phase: DrawPhase::Move }),
                    Mode::Fingers { began, max, tap: _, navigating } => {
                        let p = self.positions();
                        let center = Point::centroid(&p);
                        let sp = spread(&p);
                        let pinch = if self.last_spread > 0.0 && sp > 0.0 { sp / self.last_spread } else { 1.0 };
                        let start_moved = moved > c.slop || (pinch - 1.0).abs() > c.pinch_threshold;
                        if !navigating && start_moved {
                            self.mode = Mode::Fingers { began, max, tap: false, navigating: true };
                            out.push(Output::Navigate { phase: NavPhase::Begin, pan: Point::default(), scale: 1.0, center: self.last_center });
                        }
                        if matches!(self.mode, Mode::Fingers { navigating: true, .. }) {
                            out.push(Output::Navigate { phase: NavPhase::Change, pan: center - self.last_center, scale: if p.len() >= 2 { pinch } else { 1.0 }, center });
                            self.last_center = center;
                            self.last_spread = sp;
                        } else if moved > c.slop {
                            self.mode = Mode::Fingers { began, max, tap: false, navigating };
                        }
                    }
                    _ => {}
                }
            }
            Phase::Ended | Phase::Cancelled => {
                if self.fingers.remove(&t.id).is_none() {
                    return;
                }
                let cancelled = t.phase == Phase::Cancelled;
                match self.mode {
                    Mode::FingerDraw { id, .. } if id == t.id => {
                        out.push(Output::Draw { id, phase: if cancelled { DrawPhase::Cancel } else { DrawPhase::End } });
                        self.mode = Mode::Idle;
                    }
                    Mode::Fingers { began, max, tap, navigating } => {
                        if self.fingers.is_empty() {
                            if navigating {
                                out.push(Output::Navigate { phase: NavPhase::End, pan: Point::default(), scale: 1.0, center: self.last_center });
                            } else if tap && !cancelled && t.t - began <= c.tap_max_ms {
                                match max {
                                    2 if c.tap_undo => out.push(Output::Undo),
                                    3 if c.tap_redo => out.push(Output::Redo),
                                    _ => {}
                                }
                            }
                            self.mode = Mode::Idle;
                        } else {
                            // Un doigt se lève : on recale le centre pour éviter un saut.
                            self.mode = Mode::Fingers { began, max, tap, navigating };
                            self.rebase();
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Annulation globale (`touchesCancelled` système, changement de note, alerte).
    pub fn reset(&mut self) -> Vec<Output> {
        let mut out = Vec::new();
        match self.mode {
            Mode::PenDraw { id } | Mode::FingerDraw { id, .. } => out.push(Output::Draw { id, phase: DrawPhase::Cancel }),
            Mode::Fingers { navigating: true, .. } => out.push(Output::Navigate { phase: NavPhase::End, pan: Point::default(), scale: 1.0, center: self.last_center }),
            _ => {}
        }
        self.mode = Mode::Idle;
        self.fingers.clear();
        self.ignored.clear();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tc(id: u64, kind: TouchKind, phase: Phase, x: f64, y: f64, t: f64) -> Touch {
        Touch { id, kind, phase, pos: Point::new(x, y), t, major_radius: 8.0 }
    }
    use Phase::*;
    use TouchKind::*;

    #[test]
    fn pencil_draws_and_palm_is_ignored() {
        let mut a = TouchArbiter::default();
        assert_eq!(a.handle(&tc(1, Pencil, Began, 10.0, 10.0, 0.0)), vec![Output::Draw { id: 1, phase: DrawPhase::Begin }]);
        // Paume posée pendant le trait : rien.
        assert!(a.handle(&tc(2, Finger, Began, 300.0, 300.0, 5.0)).is_empty());
        assert!(a.handle(&tc(2, Finger, Moved, 340.0, 300.0, 6.0)).is_empty());
        assert_eq!(a.handle(&tc(1, Pencil, Moved, 20.0, 10.0, 8.0)), vec![Output::Draw { id: 1, phase: DrawPhase::Move }]);
        assert_eq!(a.handle(&tc(1, Pencil, Ended, 30.0, 10.0, 16.0)), vec![Output::Draw { id: 1, phase: DrawPhase::End }]);
        assert!(a.handle(&tc(2, Finger, Ended, 340.0, 300.0, 20.0)).is_empty());
        // Juste après le Pencil, un doigt est encore ignoré (délai de grâce).
        assert!(a.handle(&tc(3, Finger, Began, 0.0, 0.0, 100.0)).is_empty());
        assert!(a.handle(&tc(3, Finger, Ended, 0.0, 0.0, 110.0)).is_empty());
        // Large rayon : paume.
        let mut big = tc(4, Finger, Began, 0.0, 0.0, 5000.0);
        big.major_radius = 60.0;
        assert!(a.handle(&big).is_empty());
    }

    #[test]
    fn two_and_three_finger_taps() {
        let mut a = TouchArbiter::default();
        a.handle(&tc(1, Finger, Began, 100.0, 100.0, 0.0));
        a.handle(&tc(2, Finger, Began, 160.0, 100.0, 20.0));
        a.handle(&tc(1, Finger, Ended, 100.0, 100.0, 120.0));
        assert_eq!(a.handle(&tc(2, Finger, Ended, 160.0, 100.0, 130.0)), vec![Output::Undo]);
        for (i, x) in [100.0, 150.0, 200.0].iter().enumerate() {
            a.handle(&tc(10 + i as u64, Finger, Began, *x, 100.0, 1000.0 + i as f64 * 10.0));
        }
        a.handle(&tc(10, Finger, Ended, 100.0, 100.0, 1100.0));
        a.handle(&tc(11, Finger, Ended, 150.0, 100.0, 1110.0));
        assert_eq!(a.handle(&tc(12, Finger, Ended, 200.0, 100.0, 1120.0)), vec![Output::Redo]);
        // Tap trop long : rien.
        a.handle(&tc(20, Finger, Began, 100.0, 100.0, 5000.0));
        a.handle(&tc(21, Finger, Began, 160.0, 100.0, 5010.0));
        a.handle(&tc(20, Finger, Ended, 100.0, 100.0, 5600.0));
        assert!(a.handle(&tc(21, Finger, Ended, 160.0, 100.0, 5610.0)).is_empty());
    }

    #[test]
    fn pinch_and_pan() {
        let mut a = TouchArbiter::default();
        a.handle(&tc(1, Finger, Began, 100.0, 100.0, 0.0));
        a.handle(&tc(2, Finger, Began, 200.0, 100.0, 5.0));
        let o = a.handle(&tc(2, Finger, Moved, 260.0, 100.0, 30.0));
        assert!(matches!(o[0], Output::Navigate { phase: NavPhase::Begin, .. }));
        let Output::Navigate { phase: NavPhase::Change, scale, pan, .. } = o[1] else { panic!("{o:?}") };
        assert!(scale > 1.5, "{scale}");
        assert!((pan.x - 30.0).abs() < 1e-9);
        assert!(a.is_navigating());
        let o = a.handle(&tc(1, Finger, Moved, 100.0, 150.0, 40.0));
        let Output::Navigate { pan, .. } = o[0] else { panic!() };
        assert!((pan.y - 25.0).abs() < 1e-9);
        a.handle(&tc(1, Finger, Ended, 100.0, 150.0, 60.0));
        assert_eq!(a.handle(&tc(2, Finger, Ended, 260.0, 100.0, 70.0)), vec![Output::Navigate { phase: NavPhase::End, pan: Point::default(), scale: 1.0, center: Point::new(260.0, 100.0) }]);
        // Un doigt sans « dessiner au doigt » : défilement.
        a.handle(&tc(5, Finger, Began, 0.0, 0.0, 1000.0));
        let o = a.handle(&tc(5, Finger, Moved, 0.0, 40.0, 1020.0));
        assert!(matches!(o[1], Output::Navigate { phase: NavPhase::Change, scale, .. } if scale == 1.0));
    }

    #[test]
    fn finger_drawing_cancelled_by_second_finger() {
        let mut a = TouchArbiter::new(ArbiterConfig { draw_with_finger: true, ..Default::default() });
        assert_eq!(a.handle(&tc(1, Finger, Began, 0.0, 0.0, 0.0)), vec![Output::Draw { id: 1, phase: DrawPhase::Begin }]);
        assert_eq!(a.handle(&tc(1, Finger, Moved, 4.0, 0.0, 8.0)), vec![Output::Draw { id: 1, phase: DrawPhase::Move }]);
        assert_eq!(a.handle(&tc(2, Finger, Began, 80.0, 0.0, 50.0)), vec![Output::Draw { id: 1, phase: DrawPhase::Cancel }]);
        a.handle(&tc(1, Finger, Ended, 4.0, 0.0, 120.0));
        assert_eq!(a.handle(&tc(2, Finger, Ended, 80.0, 0.0, 130.0)), vec![Output::Undo]);
        // Second doigt tardif : ignoré, le trait continue.
        a.handle(&tc(3, Finger, Began, 0.0, 0.0, 1000.0));
        assert!(a.handle(&tc(4, Finger, Began, 50.0, 0.0, 1400.0)).is_empty());
        assert_eq!(a.handle(&tc(3, Finger, Ended, 9.0, 0.0, 1500.0)), vec![Output::Draw { id: 3, phase: DrawPhase::End }]);
        assert!(a.handle(&tc(4, Finger, Ended, 50.0, 0.0, 1510.0)).is_empty());
    }

    #[test]
    fn pencil_interrupts_finger_stroke_and_reset() {
        let mut a = TouchArbiter::new(ArbiterConfig { draw_with_finger: true, ..Default::default() });
        a.handle(&tc(1, Finger, Began, 0.0, 0.0, 0.0));
        let o = a.handle(&tc(2, Pencil, Began, 5.0, 5.0, 10.0));
        assert_eq!(o, vec![Output::Draw { id: 1, phase: DrawPhase::Cancel }, Output::Draw { id: 2, phase: DrawPhase::Begin }]);
        assert!(a.handle(&tc(1, Finger, Ended, 0.0, 0.0, 20.0)).is_empty());
        assert_eq!(a.reset(), vec![Output::Draw { id: 2, phase: DrawPhase::Cancel }]);
        assert!(!a.is_drawing());
        // Pointeur (trackpad) : trace comme un stylet.
        assert_eq!(a.handle(&tc(9, Pointer, Began, 0.0, 0.0, 9000.0)), vec![Output::Draw { id: 9, phase: DrawPhase::Begin }]);
    }
}
