//! Échantillons d'entrée (stylet, doigt, souris), indépendants de la plateforme.
//!
//! Les coquilles plateforme (iOS `UITouch`, Android `MotionEvent`, Windows `WM_POINTER`,
//! web `PointerEvent`, winit) convertissent leurs événements en [`InputSample`] dans le
//! repère de la page (pt), puis les poussent dans un [`crate::StrokeBuilder`].

/// Type de pointeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PointerKind {
    /// Stylet (Apple Pencil, S Pen, stylet Windows/web).
    Pen,
    /// Doigt.
    Touch,
    /// Souris ou trackpad (pas de pression).
    #[default]
    Mouse,
}

/// Drapeaux d'un échantillon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SampleFlags(pub u8);

impl SampleFlags {
    /// Échantillon fusionné (coalesced) : intermédiaire entre deux événements livrés.
    pub const COALESCED: u8 = 1;
    /// Échantillon prédit : dessiné mais remplacé au prochain événement réel.
    pub const PREDICTED: u8 = 2;
    /// Propriétés estimées (iOS `estimatedProperties`) : la pression peut être corrigée plus tard.
    pub const ESTIMATED: u8 = 4;
    /// Survol (stylet proche de l'écran, sans contact).
    pub const HOVER: u8 = 8;

    pub fn has(self, f: u8) -> bool {
        self.0 & f != 0
    }
    pub fn with(self, f: u8) -> Self {
        Self(self.0 | f)
    }
}

/// Un échantillon d'entrée, en coordonnées de page (pt) et en millisecondes.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct InputSample {
    pub x: f32,
    pub y: f32,
    /// Horodatage en millisecondes (horloge monotone de la plateforme).
    pub t: f64,
    /// Pression normalisée 0..1 (`None` si l'appareil n'en donne pas).
    pub pressure: Option<f32>,
    /// Altitude du stylet en radians (0 = couché, π/2 = vertical).
    pub altitude: Option<f32>,
    /// Azimut en radians (0..2π) dans le repère de la page.
    pub azimuth: Option<f32>,
    /// Roulis (rotation autour de l'axe du stylet, Apple Pencil Pro), radians.
    pub roll: Option<f32>,
    /// Rayon du contact (pt de vue, `UITouch.majorRadius`, `PointerEvent.width/2`) : rejet de la
    /// paume, dessin au doigt.
    pub major_radius: Option<f32>,
    pub kind: PointerKind,
    pub flags: SampleFlags,
}

impl InputSample {
    pub fn new(x: f32, y: f32, t: f64) -> Self {
        Self { x, y, t, ..Default::default() }
    }
    pub fn pen(x: f32, y: f32, t: f64, pressure: f32) -> Self {
        Self { x, y, t, pressure: Some(pressure), kind: PointerKind::Pen, ..Default::default() }
    }
    pub fn with_tilt(mut self, altitude: f32, azimuth: f32) -> Self {
        self.altitude = Some(altitude);
        self.azimuth = Some(azimuth);
        self
    }
    pub fn predicted(mut self) -> Self {
        self.flags = self.flags.with(SampleFlags::PREDICTED);
        self
    }
    pub fn coalesced(mut self) -> Self {
        self.flags = self.flags.with(SampleFlags::COALESCED);
        self
    }
    pub fn is_predicted(&self) -> bool {
        self.flags.has(SampleFlags::PREDICTED)
    }
    pub fn pos(&self) -> crate::Vec2 {
        crate::vec2(self.x, self.y)
    }
}

/// Convertit l'inclinaison web (`tiltX`, `tiltY` en degrés) en altitude/azimut (radians).
pub fn tilt_to_altitude_azimuth(tilt_x_deg: f32, tilt_y_deg: f32) -> (f32, f32) {
    let tx = tilt_x_deg.to_radians().tan();
    let ty = tilt_y_deg.to_radians().tan();
    if tx == 0.0 && ty == 0.0 {
        return (core::f32::consts::FRAC_PI_2, 0.0);
    }
    let azimuth = ty.atan2(tx).rem_euclid(core::f32::consts::TAU);
    let altitude = (1.0 / (tx * tx + ty * ty).sqrt()).atan();
    (altitude, azimuth)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tilt_conversion() {
        let (alt, _) = tilt_to_altitude_azimuth(0.0, 0.0);
        assert!((alt - core::f32::consts::FRAC_PI_2).abs() < 1e-6);
        let (alt, az) = tilt_to_altitude_azimuth(45.0, 0.0);
        assert!((alt - core::f32::consts::FRAC_PI_4).abs() < 1e-4);
        assert!(az.abs() < 1e-6);
    }
}
