//! Couleurs personnalisées : roue chromatique TSV (teinte autour du cercle, saturation du centre
//! vers le bord, luminosité par un curseur) et pipette (`12-popover-stylo-surligneur.md`).
//!
//! Repère de la roue : point `(x, y)` dans le carré `[-1, 1]²`, centre = blanc (saturation 0),
//! bord = saturation 1, teinte 0° (rouge) vers la droite, sens horaire à l'écran (y vers le bas).

use crate::types::Color;

/// TSV (teinte en degrés, saturation et valeur 0…1) → RVB 8 bits.
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0) / 60.0;
    let (s, v) = (s.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
    let c = v * s;
    let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    let q = |f: f32| ((f + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    (q(r), q(g), q(b))
}

/// RVB 8 bits → TSV (teinte en degrés).
pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let (r, g, b) = (r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d <= f32::EPSILON {
        0.0
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let s = if max <= f32::EPSILON { 0.0 } else { d / max };
    (h, s, max)
}

/// Couleur d'un point de la roue (rayon borné à 1) à la luminosité `value`.
pub fn wheel_color(x: f32, y: f32, value: f32) -> Color {
    let r = (x * x + y * y).sqrt().min(1.0);
    let h = y.atan2(x).to_degrees();
    let (r8, g8, b8) = hsv_to_rgb(h, r, value);
    Color::rgb(r8, g8, b8)
}

/// Position d'une couleur dans la roue et sa luminosité : `(x, y, value)`.
pub fn wheel_position(c: Color) -> (f32, f32, f32) {
    let (h, s, v) = rgb_to_hsv(c.r(), c.g(), c.b());
    let a = h.to_radians();
    (s * a.cos(), s * a.sin(), v)
}

/// Image RGBA (non prémultipliée) de la roue, `size` × `size` px, à la luminosité `value` ;
/// transparente hors du disque, bord anticrénelé.
pub fn wheel_image(size: u32, value: f32) -> Vec<u8> {
    let mut px = vec![0u8; (size * size * 4) as usize];
    let half = size as f32 / 2.0;
    for j in 0..size {
        for i in 0..size {
            let x = (i as f32 + 0.5 - half) / half;
            let y = (j as f32 + 0.5 - half) / half;
            let d = (x * x + y * y).sqrt();
            let alpha = ((1.0 - d) * half + 0.5).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                continue;
            }
            let c = wheel_color(x, y, value);
            let o = ((j * size + i) * 4) as usize;
            px[o..o + 4].copy_from_slice(&[c.r(), c.g(), c.b(), (alpha * 255.0) as u8]);
        }
    }
    px
}

/// Couleur d'un pixel relu (RGBA, alpha prémultiplié ou non) posé sur du papier blanc : la
/// pipette donne une couleur opaque.
pub fn picked_color(rgba: [u8; 4]) -> Color {
    let a = rgba[3] as u32;
    let over = |c: u8| ((c as u32 * a + 255 * (255 - a)) / 255).min(255) as u8;
    Color::rgb(over(rgba[0]), over(rgba[1]), over(rgba[2]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_round_trip_and_wheel_geometry() {
        assert_eq!(hsv_to_rgb(0.0, 1.0, 1.0), (255, 0, 0));
        assert_eq!(hsv_to_rgb(120.0, 1.0, 1.0), (0, 255, 0));
        assert_eq!(hsv_to_rgb(240.0, 1.0, 0.5), (0, 0, 128));
        for (r, g, b) in [(29u8, 133u8, 130u8), (224, 162, 27), (10, 10, 10), (255, 255, 255)] {
            let (h, s, v) = rgb_to_hsv(r, g, b);
            let (r2, g2, b2) = hsv_to_rgb(h, s, v);
            assert!((r as i32 - r2 as i32).abs() <= 1 && (g as i32 - g2 as i32).abs() <= 1 && (b as i32 - b2 as i32).abs() <= 1);
        }
        // Centre blanc, bord droit rouge, bas (y > 0) vert-jaune → teinte 90°.
        assert_eq!(wheel_color(0.0, 0.0, 1.0), Color::rgb(255, 255, 255));
        assert_eq!(wheel_color(1.0, 0.0, 1.0), Color::rgb(255, 0, 0));
        assert_eq!(wheel_color(3.0, 0.0, 1.0), Color::rgb(255, 0, 0), "rayon borné");
        let c = Color::rgb(29, 133, 130);
        let (x, y, v) = wheel_position(c);
        let back = wheel_color(x, y, v);
        assert!((back.g() as i32 - 133).abs() <= 2 && (back.b() as i32 - 130).abs() <= 2);
        let img = wheel_image(64, 1.0);
        assert_eq!(img.len(), 64 * 64 * 4);
        assert_eq!(img[3], 0, "coin transparent");
        let mid = ((32 * 64 + 32) * 4) as usize;
        assert_eq!(img[mid + 3], 255);
        assert!(img[mid] > 240 && img[mid + 1] > 240, "centre presque blanc");
        assert_eq!(picked_color([0, 0, 0, 0]), Color::rgb(255, 255, 255));
        assert_eq!(picked_color([20, 40, 60, 255]), Color::rgb(20, 40, 60));
    }
}
