//! Couleurs de Dowze Note (identité originale : neutres « papier chaud », accent sarcelle), mêmes
//! valeurs que la coquille de bureau (`apps/dowze-note-desktop/ui/theme.slint`). La coquille en fait
//! des `UIColor` dynamiques (`colorWithDynamicProvider:`) qui suivent le mode sombre.

/// Jeton de couleur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Background,
    Surface,
    Surface2,
    Sidebar,
    Text,
    TextDim,
    Border,
    Accent,
    AccentSoft,
    OnAccent,
    Danger,
    /// Fond autour des pages du canevas.
    Desk,
    /// Ombre de la boîte à outils flottante.
    Shadow,
}

const fn hex(v: u32) -> [f64; 4] {
    [((v >> 24) & 0xff) as f64 / 255.0, ((v >> 16) & 0xff) as f64 / 255.0, ((v >> 8) & 0xff) as f64 / 255.0, (v & 0xff) as f64 / 255.0]
}

/// RVBA 0…1.
pub fn rgba(token: Token, dark: bool) -> [f64; 4] {
    use Token::*;
    let v = match (token, dark) {
        (Background, false) => 0xf5f3eeff,
        (Background, true) => 0x141619ff,
        (Surface, false) => 0xffffffff,
        (Surface, true) => 0x1e2125ff,
        (Surface2, false) => 0xeeebe4ff,
        (Surface2, true) => 0x282c31ff,
        (Sidebar, false) => 0xebe7deff,
        (Sidebar, true) => 0x181a1eff,
        (Text, false) => 0x1c1d1fff,
        (Text, true) => 0xecebe7ff,
        (TextDim, false) => 0x6a6964ff,
        (TextDim, true) => 0x9a9fa6ff,
        (Border, false) => 0xdad5caff,
        (Border, true) => 0x353a40ff,
        (Accent, false) => 0x1d8582ff,
        (Accent, true) => 0x45b8b0ff,
        (AccentSoft, false) => 0x1d858222,
        (AccentSoft, true) => 0x45b8b033,
        (OnAccent, _) => 0xffffffff,
        (Danger, _) => 0xd4473fff,
        (Desk, false) => 0xe6e3dbff,
        (Desk, true) => 0x1f2126ff,
        (Shadow, false) => 0x0000002a,
        (Shadow, true) => 0x00000088,
    };
    hex(v)
}

/// Palette rapide du popover de style (spec 12) : couleurs de Dowze Note, pas celles de la référence.
pub const INK_SWATCHES: [u32; 12] = [0x1c1d1f, 0x5b6470, 0x1d8582, 0x2a63c9, 0x6a3fb5, 0xc2357a, 0xd4473f, 0xe0802b, 0xe8c12e, 0x4f9d48, 0x8a6a4a, 0xffffff];

/// Couleur `0xRRGGBB` → RVBA 0…1.
pub fn rgb24(v: u32) -> [f64; 4] {
    hex((v << 8) | 0xff)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accent() {
        let a = rgba(Token::Accent, false);
        assert!((a[1] - 0x85 as f64 / 255.0).abs() < 1e-9 && a[3] == 1.0);
        assert_eq!(rgb24(0xffffff), [1.0; 4]);
    }
}
