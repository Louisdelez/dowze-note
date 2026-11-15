//! Règles du zoom (`10-editeur.md` §4 et §7) :
//!
//! * le pourcentage affiché est relatif à la **largeur de page ajustée** (100 %) ;
//! * 10–100 % : interpolation entre l'échelle minimale (0,2 × ajustement) et l'ajustement ;
//!   100–500 % : entre l'ajustement et un maximum proportionnel (5 × ajustement) ;
//! * crans des boutons − / + : 10, 25, 50, 75, 100, 125 … 500 (pas de 25) ;
//! * menu du pourcentage : 10, 25, 50, 75, 100, 200, 300, 400, 500 ;
//! * une échelle à moins de 6 % de l'ajustement s'y aimante.

pub const MIN_PERCENT: f32 = 10.0;
pub const MAX_PERCENT: f32 = 500.0;
/// Échelle minimale, relative à l'ajustement.
pub const MIN_SCALE_RATIO: f32 = 0.2;
/// Échelle maximale, relative à l'ajustement.
pub const MAX_SCALE_RATIO: f32 = 5.0;
pub const SNAP: f32 = 0.06;
pub const MENU: [f32; 9] = [10.0, 25.0, 50.0, 75.0, 100.0, 200.0, 300.0, 400.0, 500.0];

/// Crans des boutons − / +.
pub fn steps() -> Vec<f32> {
    let mut v = vec![10.0];
    let mut p = 25.0;
    while p <= MAX_PERCENT {
        v.push(p);
        p += 25.0;
    }
    v
}

/// Échelle (pixels par point) d'un pourcentage, pour une échelle d'ajustement `fit`.
pub fn scale_for_percent(percent: f32, fit: f32) -> f32 {
    let p = percent.clamp(MIN_PERCENT, MAX_PERCENT);
    if p <= 100.0 {
        let t = (p - MIN_PERCENT) / (100.0 - MIN_PERCENT);
        fit * (MIN_SCALE_RATIO + (1.0 - MIN_SCALE_RATIO) * t)
    } else {
        let t = (p - 100.0) / (MAX_PERCENT - 100.0);
        fit * (1.0 + (MAX_SCALE_RATIO - 1.0) * t)
    }
}

/// Pourcentage d'une échelle (inverse de [`scale_for_percent`]).
pub fn percent_for_scale(scale: f32, fit: f32) -> f32 {
    if fit <= 0.0 {
        return 100.0;
    }
    let r = scale / fit;
    let p = if r <= 1.0 {
        MIN_PERCENT + (r - MIN_SCALE_RATIO) / (1.0 - MIN_SCALE_RATIO) * (100.0 - MIN_PERCENT)
    } else {
        100.0 + (r - 1.0) / (MAX_SCALE_RATIO - 1.0) * (MAX_PERCENT - 100.0)
    };
    p.clamp(MIN_PERCENT, MAX_PERCENT)
}

/// Borne une échelle et l'aimante à l'ajustement si elle en est à moins de 6 %.
pub fn clamp_scale(scale: f32, fit: f32) -> f32 {
    let s = scale.clamp(fit * MIN_SCALE_RATIO, fit * MAX_SCALE_RATIO);
    if ((s - fit) / fit).abs() < SNAP {
        fit
    } else {
        s
    }
}

/// Cran suivant (`dir` > 0) ou précédent du pourcentage courant.
pub fn step(percent: f32, dir: i32) -> f32 {
    let st = steps();
    if dir > 0 {
        st.iter().copied().find(|p| *p > percent + 0.01).unwrap_or(MAX_PERCENT)
    } else {
        st.iter().rev().copied().find(|p| *p < percent - 0.01).unwrap_or(MIN_PERCENT)
    }
}

/// Le bouton est-il actif (désactivé aux bornes) ?
pub fn can_step(percent: f32, dir: i32) -> bool {
    if dir > 0 {
        percent < MAX_PERCENT - 0.01
    } else {
        percent > MIN_PERCENT + 0.01
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapping_roundtrip_and_bounds() {
        let fit = 1.3;
        assert!((scale_for_percent(100.0, fit) - fit).abs() < 1e-6);
        assert!((scale_for_percent(10.0, fit) - 0.2 * fit).abs() < 1e-6);
        assert!((scale_for_percent(500.0, fit) - 5.0 * fit).abs() < 1e-5);
        for p in [10.0, 33.0, 75.0, 100.0, 180.0, 500.0] {
            assert!((percent_for_scale(scale_for_percent(p, fit), fit) - p).abs() < 1e-3);
        }
        assert_eq!(scale_for_percent(5000.0, fit), 5.0 * fit);
    }

    #[test]
    fn steps_and_snap() {
        assert_eq!(step(100.0, 1), 125.0);
        assert_eq!(step(100.0, -1), 75.0);
        assert_eq!(step(10.0, -1), 10.0);
        assert_eq!(step(12.0, -1), 10.0);
        assert_eq!(step(480.0, 1), 500.0);
        assert!(!can_step(500.0, 1) && !can_step(10.0, -1));
        assert_eq!(clamp_scale(1.04, 1.0), 1.0);
        assert_eq!(clamp_scale(1.2, 1.0), 1.2);
        assert_eq!(clamp_scale(100.0, 1.0), 5.0);
        assert_eq!(steps().len(), 21);
    }
}
