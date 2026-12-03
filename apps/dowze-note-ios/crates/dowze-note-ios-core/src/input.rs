//! Conversion des `UITouch` pour `nb-app`.
//!
//! La partie commune à toutes les coquilles vit dans `nb_ink::touch` (réexportée ici) :
//! [`RawTouch`] (un `UITouch` en nombres), [`TouchKind`], [`props`], [`PalmRejection`] et
//! [`EstimationTracker`] (`estimationUpdateIndex` → valeurs définitives). Ce module n'ajoute que
//! ce qui est propre à `nb-app` : l'échantillon `PointerSample` (repère de la vue, avec roulis et
//! indice d'estimation) et l'événement `PointerEvent` (fusionnés + prédits) envoyé par
//! `Command::PointerEvent`. Les corrections tardives partent par `Command::UpdateEstimated`
//! ([`estimated_update`]).

use nb_app::types::{PointerEvent, PointerPhase, PointerSample};
pub use nb_ink::touch::{props, EstimationTracker, PalmRejection, PropertyUpdate, RawTouch, TouchKind, TouchRole};

/// Échantillon `nb-app` (repère de la vue, pt UIKit = px logiques). Pression 1 sans capteur.
pub fn to_pointer_sample(t: &RawTouch) -> PointerSample {
    let pen = t.kind == TouchKind::Pencil;
    PointerSample {
        x: t.x as f32,
        y: t.y as f32,
        t: t.t_ms(),
        pressure: t.pressure().unwrap_or(1.0),
        altitude: pen.then_some(t.altitude as f32),
        azimuth: pen.then_some(t.azimuth as f32),
        kind: t.pointer_kind().into_app(),
        roll: (pen && t.roll != 0.0).then_some(t.roll as f32),
        estimation: if t.expecting_update != 0 { t.update_index.map(|i| i as u32) } else { None },
    }
}

/// `nb_ink::PointerKind` → `nb_app::types::PointerKind`.
trait IntoApp {
    fn into_app(self) -> nb_app::types::PointerKind;
}
impl IntoApp for nb_ink::PointerKind {
    fn into_app(self) -> nb_app::types::PointerKind {
        match self {
            nb_ink::PointerKind::Pen => nb_app::types::PointerKind::Pen,
            nb_ink::PointerKind::Touch => nb_app::types::PointerKind::Touch,
            nb_ink::PointerKind::Mouse => nb_app::types::PointerKind::Mouse,
        }
    }
}

/// Événement `nb-app` à partir des touchers fusionnés (au moins le toucher lui-même) et
/// prédits d'un `UIEvent`.
pub fn pointer_event(phase: PointerPhase, coalesced: &[RawTouch], predicted: &[RawTouch], shift: bool, command: bool) -> PointerEvent {
    let mut samples: Vec<PointerSample> = coalesced.iter().map(to_pointer_sample).collect();
    // Doublons (même échantillon livré deux fois) retirés, comme le filtre de référence.
    samples.dedup_by(|b, a| (b.t - a.t).abs() < 0.001 && b.x == a.x && b.y == a.y);
    let predicted = if matches!(phase, PointerPhase::Up | PointerPhase::Cancel) { Vec::new() } else { predicted.iter().map(to_pointer_sample).collect() };
    PointerEvent { phase, samples, predicted, shift, command }
}

/// Correction reçue par `touchesEstimatedPropertiesUpdated:` → arguments de
/// `Command::UpdateEstimated` : (indice d'estimation, pression, altitude, azimut). `None` si le
/// toucher n'était pas suivi ou n'apporte rien.
pub fn estimated_update(tracker: &mut EstimationTracker, t: &RawTouch) -> Option<(u32, PropertyUpdate)> {
    let idx = t.update_index? as u32;
    let (_, u) = tracker.resolve(t)?;
    (!u.is_empty()).then_some((idx, u))
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_app::types::PointerKind;

    fn pen(x: f64, t: f64, force: f64) -> RawTouch {
        RawTouch { x, y: 10.0, timestamp: t, force, max_force: 4.0, altitude: 1.2, azimuth: 0.5, kind: TouchKind::Pencil, ..Default::default() }
    }

    #[test]
    fn conversion() {
        let s = to_pointer_sample(&pen(3.0, 1.5, 2.0));
        assert_eq!((s.x, s.t, s.pressure, s.kind), (3.0, 1500.0, 0.5, PointerKind::Pen));
        assert_eq!(s.altitude, Some(1.2));
        let f = to_pointer_sample(&RawTouch { kind: TouchKind::Finger, force: 0.0, ..pen(0.0, 0.0, 0.0) });
        assert_eq!((f.pressure, f.altitude, f.kind), (1.0, None, PointerKind::Touch));
        let mut r = pen(10.0, 2.0, 4.0);
        r.roll = 0.3;
        r.update_index = Some(9);
        r.expecting_update = props::FORCE;
        let s = to_pointer_sample(&r);
        assert_eq!((s.roll, s.estimation), (Some(0.3), Some(9)));
    }

    #[test]
    fn event_drops_duplicates_and_prediction_on_up() {
        let a = pen(1.0, 1.0, 1.0);
        let e = pointer_event(PointerPhase::Move, &[a, a, pen(2.0, 1.004, 1.0)], &[pen(3.0, 1.012, 1.0)], false, false);
        assert_eq!((e.samples.len(), e.predicted.len()), (2, 1));
        let up = pointer_event(PointerPhase::Up, &[a], &[a], false, false);
        assert!(up.predicted.is_empty());
    }

    #[test]
    fn estimated_properties_become_commands() {
        let mut tr = EstimationTracker::default();
        let mut a = pen(1.0, 1.0, 1.0);
        a.update_index = Some(7);
        a.expecting_update = props::FORCE | props::AZIMUTH;
        tr.register(&a, 1);
        let mut u = a;
        u.force = 3.0;
        u.expecting_update = props::AZIMUTH;
        let (i, p) = estimated_update(&mut tr, &u).unwrap();
        assert_eq!((i, p.force, p.azimuth), (7, Some(0.75), None));
        u.expecting_update = 0;
        u.azimuth = 0.9;
        let (_, p) = estimated_update(&mut tr, &u).unwrap();
        assert_eq!((p.force, p.azimuth), (None, Some(0.9)));
        assert!(tr.is_empty());
        assert!(estimated_update(&mut tr, &u).is_none());
    }
}
