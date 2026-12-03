use serde::{Deserialize, Serialize};

/// Couleur RGBA 8 bits par canal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    #[serde(default = "opaque")]
    pub a: u8,
}

fn opaque() -> u8 {
    255
}

impl Color {
    pub const BLACK: Color = Color::rgb(0x1c, 0x1c, 0x1e);
    pub const WHITE: Color = Color::rgb(0xff, 0xff, 0xff);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// `#rrggbb` ou `#rrggbbaa`.
    pub fn from_hex(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('#');
        let p = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
        match s.len() {
            6 => Some(Self::rgb(p(0)?, p(2)?, p(4)?)),
            8 => Some(Self::rgba(p(0)?, p(2)?, p(4)?, p(6)?)),
            3 => {
                let c = |i: usize| u8::from_str_radix(s.get(i..i + 1)?, 16).ok().map(|v| v * 17);
                Some(Self::rgb(c(0)?, c(1)?, c(2)?))
            }
            _ => None,
        }
    }

    pub fn to_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }

    /// Couleur CSS `rgb()` sans alpha (l'opacité est gérée séparément).
    pub fn css_rgb(self) -> String {
        format!("rgb({},{},{})", self.r, self.g, self.b)
    }

    pub fn alpha_f32(self) -> f32 {
        self.a as f32 / 255.0
    }

    /// Composantes normalisées 0..1 (pour le PDF).
    pub fn unit(self) -> (f32, f32, f32) {
        (self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0)
    }

    /// Luminance relative approximative, utilisée pour inverser l'encre
    /// noire sur papier sombre.
    pub fn luminance(self) -> f32 {
        let (r, g, b) = self.unit();
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::BLACK
    }
}

/// Palette par défaut des stylos (originale, inspirée des usages courants
/// de prise de notes : noir, gris, bleu, rouge, vert, violet, orange, rose…).
pub const PEN_PALETTE: &[Color] = &[
    Color::rgb(0x1c, 0x1c, 0x1e),
    Color::rgb(0x6e, 0x6e, 0x73),
    Color::rgb(0x1f, 0x5f, 0xd1),
    Color::rgb(0x0a, 0x9b, 0xd8),
    Color::rgb(0xd6, 0x2d, 0x2d),
    Color::rgb(0xe8, 0x77, 0x1a),
    Color::rgb(0x2f, 0x9e, 0x44),
    Color::rgb(0x7b, 0x3f, 0xd1),
    Color::rgb(0xd6, 0x3a, 0x8f),
    Color::rgb(0x8a, 0x5a, 0x2b),
    Color::rgb(0xff, 0xff, 0xff),
];

/// Palette des surligneurs.
pub const HIGHLIGHTER_PALETTE: &[Color] = &[
    Color::rgb(0xff, 0xe0, 0x3d),
    Color::rgb(0x8e, 0xf0, 0x7a),
    Color::rgb(0x6f, 0xd3, 0xff),
    Color::rgb(0xff, 0x8f, 0xc7),
    Color::rgb(0xff, 0xb3, 0x47),
    Color::rgb(0xc3, 0x9b, 0xff),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hex_roundtrip() {
        let c = Color::from_hex("#1f5fd1").unwrap();
        assert_eq!(c.to_hex(), "#1f5fd1");
        assert_eq!(Color::from_hex("fff").unwrap(), Color::WHITE);
        assert_eq!(Color::from_hex("#11223344").unwrap().a, 0x44);
    }
}
