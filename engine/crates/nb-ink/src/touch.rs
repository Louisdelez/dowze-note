//! Touchers iOS / iPadOS, partie indépendante de la plateforme.
//!
//! La coquille UIKit (`apps/dowze-note-ios`, `spikes/s2-canvas/src/ios_input.rs`) lit chaque `UITouch`
//! (réel, fusionné ou prédit) dans un [`RawTouch`] — des nombres, sans UIKit — puis ce module :
//!
//! * produit l'[`InputSample`] dans le repère de la page ;
//! * décide si un toucher est une paume ([`PalmRejection`], rayon `majorRadius`) ;
//! * suit les **propriétés estimées** : iPadOS livre d'abord force / altitude / azimut estimés
//!   (`estimatedPropertiesExpectingUpdates`), puis les valeurs définitives par
//!   `touchesEstimatedPropertiesUpdated:` avec le même `estimationUpdateIndex`.
//!   [`EstimationTracker`] relie cet indice au point du trait, que
//!   [`crate::StrokeBuilder::update_sample`] (trait en cours) ou [`crate::stroke::refine_point`]
//!   (trait validé) corrige.

use crate::sample::{InputSample, PointerKind, SampleFlags};
use std::collections::BTreeMap;

/// Propriétés d'un toucher (`UITouchProperties`, masque de bits).
pub mod props {
    pub const FORCE: u8 = 1 << 0;
    pub const AZIMUTH: u8 = 1 << 1;
    pub const ALTITUDE: u8 = 1 << 2;
    pub const LOCATION: u8 = 1 << 3;
    pub const ROLL: u8 = 1 << 4;
}

/// Type de toucher (`UITouchType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TouchKind {
    /// Doigt (`Direct`).
    #[default]
    Finger,
    /// Apple Pencil (`Pencil`).
    Pencil,
    /// Pointeur indirect (souris, trackpad : `IndirectPointer`).
    Pointer,
    /// Toucher indirect (télécommande : `Indirect`).
    Indirect,
}

/// Un `UITouch` lu par la coquille.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RawTouch {
    /// `preciseLocationInView:` (pt de la vue).
    pub x: f64,
    pub y: f64,
    /// `timestamp` (s depuis le démarrage, horloge de `CACurrentMediaTime`).
    pub timestamp: f64,
    pub force: f64,
    pub max_force: f64,
    /// `altitudeAngle` (rad, π/2 = vertical).
    pub altitude: f64,
    /// `azimuthAngleInView:` (rad).
    pub azimuth: f64,
    /// `rollAngle` (rad, iOS 17.5+, Pencil Pro), 0 sinon.
    pub roll: f64,
    pub kind: TouchKind,
    /// `majorRadius` (pt) : rayon du contact (doigt, paume).
    pub major_radius: f64,
    /// `estimatedProperties` (masque [`props`]).
    pub estimated: u8,
    /// `estimatedPropertiesExpectingUpdates` (masque [`props`]).
    pub expecting_update: u8,
    /// `estimationUpdateIndex` (`None` si nil).
    pub update_index: Option<u64>,
    pub coalesced: bool,
    pub predicted: bool,
}

impl RawTouch {
    /// Horodatage en ms.
    pub fn t_ms(&self) -> f64 {
        self.timestamp * 1000.0
    }

    /// Pression normalisée du Pencil (`force / maximumPossibleForce`), `None` pour le reste.
    pub fn pressure(&self) -> Option<f32> {
        (self.kind == TouchKind::Pencil && self.max_force > 0.0).then(|| (self.force / self.max_force).clamp(0.0, 1.0) as f32)
    }

    pub fn pointer_kind(&self) -> PointerKind {
        match self.kind {
            TouchKind::Pencil => PointerKind::Pen,
            TouchKind::Finger => PointerKind::Touch,
            TouchKind::Pointer | TouchKind::Indirect => PointerKind::Mouse,
        }
    }

    /// Échantillon `nb-ink` dans le repère de la page (`to_page` : pt de vue → pt de page).
    pub fn to_input_sample(&self, to_page: impl Fn(f64, f64) -> (f32, f32)) -> InputSample {
        let (x, y) = to_page(self.x, self.y);
        let pen = self.kind == TouchKind::Pencil;
        let mut flags = SampleFlags::default();
        if self.coalesced {
            flags = flags.with(SampleFlags::COALESCED);
        }
        if self.predicted {
            flags = flags.with(SampleFlags::PREDICTED);
        }
        if self.expecting_update != 0 {
            flags = flags.with(SampleFlags::ESTIMATED);
        }
        InputSample {
            x,
            y,
            t: self.t_ms(),
            pressure: self.pressure(),
            altitude: pen.then_some(self.altitude as f32),
            azimuth: pen.then_some(self.azimuth as f32),
            roll: (pen && self.roll != 0.0).then_some(self.roll as f32),
            major_radius: (self.major_radius > 0.0).then_some(self.major_radius as f32),
            kind: self.pointer_kind(),
            flags,
        }
    }

    /// Valeurs corrigées portées par ce toucher (`touchesEstimatedPropertiesUpdated:`) :
    /// seules les propriétés qui étaient attendues et ne le sont plus.
    pub fn property_update(&self, previously_expected: u8) -> PropertyUpdate {
        let resolved = previously_expected & !self.expecting_update;
        PropertyUpdate {
            force: (resolved & props::FORCE != 0).then(|| self.pressure()).flatten(),
            altitude: (resolved & props::ALTITUDE != 0).then_some(self.altitude as f32),
            azimuth: (resolved & props::AZIMUTH != 0).then_some(self.azimuth as f32),
        }
    }
}

/// Valeurs définitives d'un échantillon (pression normalisée, altitude, azimut).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PropertyUpdate {
    pub force: Option<f32>,
    pub altitude: Option<f32>,
    pub azimuth: Option<f32>,
}

impl PropertyUpdate {
    pub fn is_empty(&self) -> bool {
        self.force.is_none() && self.altitude.is_none() && self.azimuth.is_none()
    }
}

/// Rejet de la paume et choix « doigt pour dessiner ».
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PalmRejection {
    /// Seul le Pencil écrit (le doigt fait défiler) — comportement par défaut avec un Pencil.
    pub pencil_only: bool,
    /// Au-delà de ce rayon de contact (pt), un toucher est une paume [?].
    pub max_finger_radius: f32,
}

impl Default for PalmRejection {
    fn default() -> Self {
        Self { pencil_only: true, max_finger_radius: 24.0 }
    }
}

/// Rôle d'un toucher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TouchRole {
    /// Écrit avec l'outil courant.
    Draw,
    /// Fait défiler / zoome (geste).
    Navigate,
    /// Ignoré (paume).
    Reject,
}

impl PalmRejection {
    pub fn classify(&self, t: &RawTouch) -> TouchRole {
        match t.kind {
            TouchKind::Pencil | TouchKind::Pointer => TouchRole::Draw,
            TouchKind::Indirect => TouchRole::Navigate,
            TouchKind::Finger if t.major_radius as f32 > self.max_finger_radius => TouchRole::Reject,
            TouchKind::Finger if self.pencil_only => TouchRole::Navigate,
            TouchKind::Finger => TouchRole::Draw,
        }
    }
}

/// Relie `estimationUpdateIndex` → indice du point dans le trait en cours ou validé.
#[derive(Clone, Debug, Default)]
pub struct EstimationTracker {
    pending: BTreeMap<u64, (usize, u8)>,
}

impl EstimationTracker {
    /// Enregistre un échantillon qui attend des corrections (`point` = indice renvoyé par
    /// [`crate::StrokeBuilder::add_indexed`]).
    pub fn register(&mut self, touch: &RawTouch, point: usize) {
        if let (Some(i), true) = (touch.update_index, touch.expecting_update != 0) {
            self.pending.insert(i, (point, touch.expecting_update));
        }
    }

    /// Correction reçue : indice du point et valeurs définitives. L'entrée est oubliée quand
    /// plus aucune propriété n'est attendue.
    pub fn resolve(&mut self, touch: &RawTouch) -> Option<(usize, PropertyUpdate)> {
        let idx = touch.update_index?;
        let (point, expected) = *self.pending.get(&idx)?;
        let update = touch.property_update(expected);
        if touch.expecting_update == 0 {
            self.pending.remove(&idx);
        } else {
            self.pending.insert(idx, (point, touch.expecting_update));
        }
        Some((point, update))
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
    pub fn clear(&mut self) {
        self.pending.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::InkConstants;
    use crate::stroke::StrokeBuilder;
    use crate::tool::Brush;

    fn pencil(x: f64, t: f64, force: f64, update: Option<u64>) -> RawTouch {
        RawTouch {
            x,
            y: 100.0,
            timestamp: t,
            force,
            max_force: 4.0,
            altitude: 1.2,
            kind: TouchKind::Pencil,
            major_radius: 0.25,
            expecting_update: if update.is_some() { props::FORCE } else { 0 },
            update_index: update,
            ..Default::default()
        }
    }

    #[test]
    fn conversion_and_palm() {
        let s = pencil(10.0, 1.0, 2.0, None).to_input_sample(|x, y| (x as f32 * 0.5, y as f32 * 0.5));
        assert_eq!((s.x, s.y, s.t), (5.0, 50.0, 1000.0));
        assert_eq!(s.pressure, Some(0.5));
        assert_eq!(s.major_radius, Some(0.25));
        assert_eq!(s.kind, PointerKind::Pen);
        let palm = RawTouch { kind: TouchKind::Finger, major_radius: 40.0, ..Default::default() };
        let finger = RawTouch { kind: TouchKind::Finger, major_radius: 8.0, ..Default::default() };
        let pr = PalmRejection::default();
        assert_eq!(pr.classify(&palm), TouchRole::Reject);
        assert_eq!(pr.classify(&finger), TouchRole::Navigate);
        assert_eq!(PalmRejection { pencil_only: false, ..pr }.classify(&finger), TouchRole::Draw);
        assert_eq!(pr.classify(&pencil(0.0, 0.0, 1.0, None)), TouchRole::Draw);
    }

    #[test]
    fn late_force_refines_live_stroke() {
        let c = InkConstants::default();
        let mut tracker = EstimationTracker::default();
        let first = pencil(0.0, 0.0, 2.0, None);
        let mut b = StrokeBuilder::begin(Brush::fountain(&c), &c, &first.to_input_sample(|x, y| (x as f32, y as f32)));
        b.set_prediction(crate::stroke::Prediction::Off);
        for k in 1..40u64 {
            // Force estimée faible (0,4 / 4 = 0,1), corrigée plus tard à 3,6 / 4 = 0,9.
            let t = pencil(k as f64 * 2.0, k as f64 * 0.004, 0.4, Some(k));
            if let Some(i) = b.add_indexed(&t.to_input_sample(|x, y| (x as f32, y as f32))) {
                tracker.register(&t, i);
            }
        }
        let _ = b.take_dirty();
        let thin = b.points()[20].width;
        let fixed = RawTouch { force: 3.6, expecting_update: 0, ..pencil(40.0, 0.08, 3.6, Some(20)) };
        let (i, up) = tracker.resolve(&fixed).unwrap();
        assert_eq!(up.force, Some(0.9));
        assert!(b.update_sample(i, up.force, up.altitude, up.azimuth));
        assert!(b.points()[i].width > thin * 1.5, "{} vs {thin}", b.points()[i].width);
        assert_eq!(b.points()[i].force, 0.9);
        // Fenêtre à re-tesseller : à partir de deux points avant.
        assert_eq!(b.take_dirty(), Some(i.saturating_sub(2)));
        assert_eq!(b.take_dirty(), None);
        assert!(tracker.resolve(&fixed).is_none(), "entrée oubliée une fois résolue");
    }
}
