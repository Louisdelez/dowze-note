//! Couleur RGBA 8 bits (non prémultipliée, espace sRGB), comme `Color{bitsR,G,B,A:u8}` du modèle.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    /// Depuis `0xRRGGBB`.
    pub const fn from_u24(v: u32) -> Self {
        Self::rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }
    /// Lit `#rgb`, `#rrggbb`, `#rrggbbaa` ou `rgba(r,g,b,a)` (a entre 0 et 1).
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim();
        if let Some(h) = s.strip_prefix('#') {
            let p = |i: usize, n: usize| u8::from_str_radix(h.get(i..i + n)?, 16).ok();
            return match h.len() {
                3 => Some(Self::rgb(p(0, 1)? * 17, p(1, 1)? * 17, p(2, 1)? * 17)),
                6 => Some(Self::rgb(p(0, 2)?, p(2, 2)?, p(4, 2)?)),
                8 => Some(Self::rgba(p(0, 2)?, p(2, 2)?, p(4, 2)?, p(6, 2)?)),
                _ => None,
            };
        }
        let inner = s.strip_prefix("rgba(").or_else(|| s.strip_prefix("rgb("))?.strip_suffix(')')?;
        let parts: Vec<f32> = inner.split(',').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
        match parts.as_slice() {
            [r, g, b] => Some(Self::rgb(*r as u8, *g as u8, *b as u8)),
            [r, g, b, a] => Some(Self::rgba(*r as u8, *g as u8, *b as u8, (a * 255.0).round() as u8)),
            _ => None,
        }
    }
    pub fn to_hex(&self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
    pub fn with_alpha_f(self, a: f32) -> Self {
        Self { a: (a.clamp(0.0, 1.0) * 255.0).round() as u8, ..self }
    }
    pub fn alpha_f(&self) -> f32 {
        self.a as f32 / 255.0
    }
    pub fn to_f32(&self) -> [f32; 4] {
        [self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0, self.a as f32 / 255.0]
    }
    /// Interpolation linéaire composante par composante.
    pub fn lerp(self, o: Self, t: f32) -> Self {
        let l = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Self::rgba(l(self.r, o.r), l(self.g, o.g), l(self.b, o.b), l(self.a, o.a))
    }
}

/// Nuance `shade` (0 = foncée … 4 = claire) de la teinte `hue` de la grille 14 × 5.
/// Les nuances intermédiaires sont interpolées (table exacte à reprendre de la spec).
pub fn palette_color(hue: usize, shade: usize) -> Rgba8 {
    let (dark, light) = crate::constants::PALETTE_HUES[hue % 14];
    if hue % 14 == 13 {
        // Gris : valeurs exactes connues.
        const GREYS: [u32; 5] = [0x080808, 0x525252, 0x949494, 0xDCDCDC, 0xFFFFFF];
        return Rgba8::from_u24(GREYS[shade.min(4)]);
    }
    Rgba8::from_u24(dark).lerp(Rgba8::from_u24(light), shade.min(4) as f32 / 4.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parse() {
        assert_eq!(Rgba8::parse("#fff600"), Some(Rgba8::rgb(255, 246, 0)));
        assert_eq!(Rgba8::parse("rgba(167,182,208,1)"), Some(Rgba8::rgb(167, 182, 208)));
        assert_eq!(Rgba8::parse("#000"), Some(Rgba8::rgb(0, 0, 0)));
        assert_eq!(Rgba8::rgb(1, 2, 3).to_hex(), "#010203");
        assert_eq!(palette_color(0, 0), Rgba8::from_u24(0xA40848));
        assert_eq!(palette_color(0, 4), Rgba8::from_u24(0xF383A8));
    }
}
