//! Mode nuit : inversion des pages PDF **au rendu** (les données ne changent pas).
//!
//! Notability inverse les PDF, images comprises, mais pas les images importées
//! (`INVENTAIRE_FONCTIONS.md` §7, « Mode nuit et papier ») : l'inversion s'applique donc aux
//! tuiles de fond PDF, pas aux blocs image.

use crate::backend::Bitmap;

/// Style d'inversion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
pub enum Inversion {
    /// Pas d'inversion.
    #[default]
    None,
    /// Négatif complet `c → 1 − c` (noir ↔ blanc, couleurs complémentaires).
    Full,
    /// Inversion de la luminance en gardant la teinte (`c → c + (1 − 2·Y)`), plus douce pour les
    /// figures en couleur.
    Luminance,
}

/// Applique l'inversion à une image prémultipliée (alpha conservé).
pub fn invert(bmp: &mut Bitmap, mode: Inversion) {
    match mode {
        Inversion::None => {}
        Inversion::Full => {
            for p in bmp.data.as_chunks_mut::<4>().0 {
                let a = p[3];
                for c in &mut p[..3] {
                    *c = a.saturating_sub(*c);
                }
            }
        }
        Inversion::Luminance => {
            for p in bmp.data.as_chunks_mut::<4>().0 {
                let a = p[3] as f32;
                if a == 0.0 {
                    continue;
                }
                let (r, g, b) = (p[0] as f32 / a, p[1] as f32 / a, p[2] as f32 / a);
                let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                let d = 1.0 - 2.0 * y;
                for (k, v) in [r, g, b].into_iter().enumerate() {
                    p[k] = ((v + d).clamp(0.0, 1.0) * a).round() as u8;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_and_luminance() {
        let mut b = Bitmap { width: 2, height: 1, data: vec![255, 255, 255, 255, 0, 0, 0, 128] };
        invert(&mut b, Inversion::Full);
        assert_eq!(b.data, vec![0, 0, 0, 255, 128, 128, 128, 128]);
        let mut w = Bitmap { width: 1, height: 1, data: vec![255, 255, 255, 255] };
        invert(&mut w, Inversion::Luminance);
        assert_eq!(w.data, vec![0, 0, 0, 255]);
        // Rouge pur : la teinte reste rouge.
        let mut r = Bitmap { width: 1, height: 1, data: vec![255, 0, 0, 255] };
        invert(&mut r, Inversion::Luminance);
        assert!(r.data[0] > r.data[1] && r.data[0] > r.data[2]);
    }
}
