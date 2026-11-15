//! Libellés VoiceOver (français) des contrôles de la coquille.

use nb_app::toolbox::ToolKind;

/// Libellé d'un outil de la boîte (`accessibilityLabel`).
pub fn tool_label(kind: ToolKind, label: &str) -> String {
    if label.is_empty() {
        kind.label_text()
    } else {
        label.to_owned()
    }
}

/// Indication (`accessibilityHint`) selon l'état.
pub fn tool_hint(kind: ToolKind, active: bool) -> &'static str {
    match (kind.is_selectable(), active, kind.has_tray()) {
        (false, _, _) => crate::l10n::tk("ios-a11y-touchez-deux-fois-activer-desactiver"),
        (true, true, true) => crate::l10n::tk("ios-a11y-outil-actif-touchez-deux-fois"),
        (true, true, false) => crate::l10n::tk("ios-a11y-outil-actif"),
        (true, false, _) => crate::l10n::tk("ios-a11y-touchez-deux-fois-choisir-cet"),
    }
}

/// Valeur du canevas (`accessibilityValue`).
pub fn canvas_value(page: u32, pages: u32, zoom_percent: f32) -> String {
    crate::l10n::t_args("ios-a11y-page-zoom", &[("page", (page + 1).into()), ("pages", pages.max(1).into()), ("zoom", (zoom_percent.round() as i32).into())])
}

/// Libellé d'une carte de note.
pub fn note_card(title: &str, subtitle: &str, favorite: bool) -> String {
    let t = if title.trim().is_empty() { crate::l10n::tk("ios-a11y-note-sans-titre") } else { title };
    if favorite {
        format!("{t}, {}, {subtitle}", crate::l10n::tk("ios-a11y-favorite"))
    } else {
        format!("{t}, {subtitle}")
    }
}

/// Libellé d'une couleur du nuancier.
pub fn swatch(rgb: u32) -> String {
    let name = match rgb {
        0x1c1d1f => crate::l10n::tk("ios-a11y-encre-noire"),
        0x5b6470 => crate::l10n::tk("ios-a11y-ardoise"),
        0x1d8582 => crate::l10n::tk("ios-a11y-sarcelle"),
        0x2a63c9 => crate::l10n::tk("ios-a11y-bleu"),
        0x6a3fb5 => crate::l10n::tk("ios-a11y-violet"),
        0xc2357a => crate::l10n::tk("ios-a11y-framboise"),
        0xd4473f => crate::l10n::tk("ios-a11y-rouge"),
        0xe0802b => crate::l10n::tk("ios-a11y-orange"),
        0xe8c12e => crate::l10n::tk("ios-a11y-jaune"),
        0x4f9d48 => crate::l10n::tk("ios-a11y-vert"),
        0x8a6a4a => crate::l10n::tk("ios-a11y-brun"),
        0xffffff => crate::l10n::tk("ios-a11y-blanc"),
        _ => return crate::l10n::t_args("ios-a11y-color-hex", &[("hex", format!("{rgb:06x}").into())]),
    };
    name.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn labels() {
        assert_eq!(tool_label(ToolKind::Pen, ""), "Stylo");
        assert_eq!(tool_label(ToolKind::Pen, "Stylo 2"), "Stylo 2");
        assert!(tool_hint(ToolKind::Ruler, false).contains("activer"));
        assert_eq!(canvas_value(0, 3, 124.6), "Page 1 sur 3, zoom 125 %");
        assert_eq!(note_card(" ", "Maths · hier", true), "Note sans titre, favorite, Maths · hier");
        for c in crate::theme::INK_SWATCHES {
            assert!(!swatch(c).starts_with("Couleur"));
        }
    }
}
