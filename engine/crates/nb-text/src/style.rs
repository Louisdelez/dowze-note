//! Valeurs par défaut du texte (REA §5, `ecrans/16-texte.md` §4) et thème de rendu.
//!
//! Toutes les longueurs sont en points de page (1/72 po), comme dans `nb-model`.

use nb_model::text::CharStyle;
use nb_model::values::{Color, Margins, Size};

/// Police par défaut (Desktop/Web).
pub const DEFAULT_FONT_FAMILY: &str = "Inter";
/// Taille par défaut.
pub const DEFAULT_FONT_SIZE: f32 = 14.0;
/// Couleur du texte par défaut `#171a20`.
pub const DEFAULT_TEXT_COLOR: Color = Color::rgb(0x17, 0x1a, 0x20);
/// Couleur des liens `#4278ff` (soulignés).
pub const LINK_COLOR: Color = Color::rgb(0x42, 0x78, 0xff);
/// Liste des tailles proposées.
pub const FONT_SIZES: [f32; 16] = [8., 9., 10., 12., 14., 16., 18., 21., 24., 28., 30., 34., 36., 48., 60., 72.];
/// Borne basse d'une taille saisie.
pub const MIN_FONT_SIZE: f32 = 4.0;
/// Borne haute d'une taille saisie.
pub const MAX_FONT_SIZE: f32 = 144.0;
/// Polices proposées sur Desktop/Web (ordre du menu).
pub const FONT_FAMILIES: [&str; 11] = [
    "Arial",
    "Times New Roman",
    "Courier New",
    "Verdana",
    "Tahoma",
    "Trebuchet MS",
    "Georgia",
    "Comic Sans MS",
    "Helvetica",
    "Inter",
    "Calibri",
];
/// Police à chasse fixe (code en ligne, blocs de code) — embarquée.
pub const MONO_FONT_FAMILY: &str = "JetBrains Mono";
/// Taille par défaut d'un bloc texte (Desktop/Web).
pub const TEXT_BOX_SIZE: Size = Size { width: 240.0, height: 120.0 };
/// Marges internes d'un bloc texte (haut 3, bas 10, gauche 5, droite 5).
pub const TEXT_BOX_MARGINS: Margins = Margins { top: 3.0, bottom: 10.0, left: 5.0, right: 5.0 };
/// Variante actuelle des marges internes (3, 3, 5, 5).
pub const TEXT_BOX_MARGINS_COMPACT: Margins = Margins { top: 3.0, bottom: 3.0, left: 5.0, right: 5.0 };
/// Marge de page par défaut.
pub const PAGE_MARGIN: f32 = 36.0;
/// Page Letter par défaut.
pub const LETTER: Size = Size { width: 612.0, height: 792.0 };

/// Borne une taille saisie (4–144) ; `None` si hors bornes (la saisie est refusée).
pub fn validate_font_size(size: f32) -> Option<f32> {
    (size.is_finite() && (MIN_FONT_SIZE..=MAX_FONT_SIZE).contains(&size)).then_some(size)
}

/// Styles prédéfinis (menu « Styles »).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextPreset {
    /// Grand titre, 36 gras.
    LargeTitle,
    /// Titre 1, 30 gras.
    Heading1,
    /// Titre 2, 24 gras.
    Heading2,
    /// Titre 3, 18 gras.
    Heading3,
    /// Corps, 14.
    Body,
    /// Légende, 12.
    Caption,
}

impl TextPreset {
    /// Tous les styles, dans l'ordre du menu.
    pub const ALL: [TextPreset; 6] = [
        TextPreset::LargeTitle,
        TextPreset::Heading1,
        TextPreset::Heading2,
        TextPreset::Heading3,
        TextPreset::Body,
        TextPreset::Caption,
    ];

    /// Taille en points.
    pub fn size(self) -> f32 {
        match self {
            TextPreset::LargeTitle => 36.0,
            TextPreset::Heading1 => 30.0,
            TextPreset::Heading2 => 24.0,
            TextPreset::Heading3 => 18.0,
            TextPreset::Body => 14.0,
            TextPreset::Caption => 12.0,
        }
    }

    /// Gras.
    pub fn bold(self) -> bool {
        matches!(self, TextPreset::LargeTitle | TextPreset::Heading1 | TextPreset::Heading2 | TextPreset::Heading3)
    }

    /// Clé de traduction (`chaines-par-ecran.md`).
    pub fn key(self) -> &'static str {
        match self {
            TextPreset::LargeTitle => "largeTitle",
            TextPreset::Heading1 => "heading1",
            TextPreset::Heading2 => "heading2",
            TextPreset::Heading3 => "heading3",
            TextPreset::Body => "body",
            TextPreset::Caption => "caption",
        }
    }

    /// Libellé français.
    pub fn label_fr(self) -> &'static str {
        match self {
            TextPreset::LargeTitle => "Grand titre",
            TextPreset::Heading1 => "Titre 1",
            TextPreset::Heading2 => "Titre 2",
            TextPreset::Heading3 => "Titre 3",
            TextPreset::Body => "Corps",
            TextPreset::Caption => "Légende",
        }
    }

    /// Style prédéfini correspondant à une taille (le bouton affiche « Personnalisé » sinon).
    /// Comme sur le Web, seule la taille est comparée.
    pub fn from_size(size: f32) -> Option<TextPreset> {
        TextPreset::ALL.into_iter().find(|p| (p.size() - size).abs() < 0.01)
    }

    /// Niveau Markdown (`#` = 1) d'un titre.
    pub fn heading_level(self) -> Option<u8> {
        match self {
            TextPreset::LargeTitle | TextPreset::Heading1 => Some(1),
            TextPreset::Heading2 => Some(2),
            TextPreset::Heading3 => Some(3),
            _ => None,
        }
    }

    /// Titre pour un niveau Markdown.
    pub fn from_heading_level(level: u8) -> TextPreset {
        match level {
            1 => TextPreset::Heading1,
            2 => TextPreset::Heading2,
            3 => TextPreset::Heading3,
            _ => TextPreset::Body,
        }
    }
}

/// Valeurs par défaut d'un champ (police et taille de la note, couleurs).
#[derive(Clone, Debug, PartialEq)]
pub struct TextDefaults {
    /// Police par défaut de la note.
    pub font_family: String,
    /// Taille par défaut.
    pub font_size: f32,
    /// Couleur du texte.
    pub color: Color,
    /// Couleur des liens.
    pub link_color: Color,
}

impl Default for TextDefaults {
    fn default() -> Self {
        TextDefaults {
            font_family: DEFAULT_FONT_FAMILY.to_owned(),
            font_size: DEFAULT_FONT_SIZE,
            color: DEFAULT_TEXT_COLOR,
            link_color: LINK_COLOR,
        }
    }
}

impl TextDefaults {
    /// Valeurs tirées des métadonnées de la note.
    pub fn from_metadata(m: &nb_model::entities::MetadataState) -> Self {
        TextDefaults {
            font_family: m.default_font_family.value.clone(),
            font_size: m.default_font_size.value,
            ..Default::default()
        }
    }

    /// Taille effective d'un style.
    pub fn size_of(&self, s: &CharStyle) -> f32 {
        s.font_size.unwrap_or(self.font_size)
    }

    /// Famille effective d'un style.
    pub fn family_of<'a>(&'a self, s: &'a CharStyle) -> &'a str {
        s.font_family.as_deref().unwrap_or(&self.font_family)
    }
}

/// Mesures et couleurs des décorations (listes, citations, code, cases). Les valeurs iPad sont
/// à mesurer (`docs/specs/constantes-rendu.md` §17) ; celles-ci suivent le rendu Web.
#[derive(Clone, Debug, PartialEq)]
pub struct TextTheme {
    /// Retrait par niveau d'indentation.
    pub indent_step: f32,
    /// Gouttière réservée à la puce / au numéro / à la case d'une liste.
    pub list_gutter: f32,
    /// Couleur des puces et numéros (`None` = couleur du texte).
    pub marker_color: Option<Color>,
    /// Bordure des cases à cocher.
    pub checkbox_border: Color,
    /// Remplissage d'une case cochée.
    pub checkbox_fill: Color,
    /// Barre verticale des citations.
    pub quote_bar: Color,
    /// Épaisseur de la barre de citation.
    pub quote_bar_width: f32,
    /// Retrait du texte d'une citation après la barre.
    pub quote_padding: f32,
    /// Couleur du texte d'une citation (`None` = inchangée).
    pub quote_text: Option<Color>,
    /// Fond des blocs de code.
    pub code_block_bg: Color,
    /// Marge intérieure des blocs de code (haut/bas, gauche/droite).
    pub code_block_padding: (f32, f32),
    /// Rayon des coins des blocs de code.
    pub code_block_radius: f32,
    /// Espace avant et après un bloc de code ou une citation.
    pub block_spacing: f32,
    /// Fond du code en ligne.
    pub inline_code_bg: Color,
    /// Texte du code en ligne (`None` = inchangé).
    pub inline_code_text: Option<Color>,
    /// Échelle de taille pour le code (rapport à la taille du texte).
    pub code_scale: f32,
    /// Couleur du soulignement de saisie IME.
    pub preedit_underline: Color,
    /// Couleur du trait ondulé du correcteur.
    pub misspelling: Color,
    /// Échelle des exposants et indices.
    pub script_scale: f32,
    /// Atténuation (alpha 0–255) du texte d'une case cochée (255 = aucune).
    pub checked_text_alpha: u8,
    /// Couleur des lignes de tableau.
    pub table_grid: Color,
    /// Fond de la ligne d'en-tête d'un tableau.
    pub table_header_bg: Color,
    /// Marge intérieure des cellules (haut/bas, gauche/droite).
    pub table_cell_padding: (f32, f32),
}

impl Default for TextTheme {
    fn default() -> Self {
        TextTheme {
            indent_step: 24.0,
            list_gutter: 24.0,
            marker_color: None,
            checkbox_border: Color::rgb(0x8a, 0x8f, 0x98),
            checkbox_fill: LINK_COLOR,
            quote_bar: Color::rgb(0xd0, 0xd4, 0xdb),
            quote_bar_width: 3.0,
            quote_padding: 13.0,
            quote_text: Some(Color::rgb(0x4b, 0x50, 0x5a)),
            code_block_bg: Color::rgb(0xf3, 0xf4, 0xf6),
            code_block_padding: (10.0, 12.0),
            code_block_radius: 6.0,
            block_spacing: 6.0,
            inline_code_bg: Color::rgb(0xee, 0xf0, 0xf3),
            inline_code_text: Some(Color::rgb(0xc7, 0x25, 0x4e)),
            code_scale: 0.93,
            preedit_underline: Color::rgb(0x17, 0x1a, 0x20),
            misspelling: Color::rgb(0xe5, 0x39, 0x35),
            script_scale: 0.7,
            checked_text_alpha: 140,
            table_grid: Color::rgb(0xd0, 0xd4, 0xdb),
            table_header_bg: Color::rgb(0xf3, 0xf4, 0xf6),
            table_cell_padding: (6.0, 8.0),
        }
    }
}

/// Analyse une couleur `#rrggbb` / `#rrggbbaa` / `#rgb`.
pub fn parse_hex_color(s: &str) -> Option<Color> {
    let h = s.trim().strip_prefix('#')?;
    let v = |i: usize, n: usize| u8::from_str_radix(h.get(i..i + n)?, 16).ok();
    match h.len() {
        3 => Some(Color::rgb(v(0, 1)? * 17, v(1, 1)? * 17, v(2, 1)? * 17)),
        6 => Some(Color::rgb(v(0, 2)?, v(2, 2)?, v(4, 2)?)),
        8 => Some(Color { r: v(0, 2)?, g: v(2, 2)?, b: v(4, 2)?, a: v(6, 2)? }),
        _ => None,
    }
}

/// Couleur en `#rrggbb` (alpha omis s'il vaut 255).
pub fn color_to_hex(c: Color) -> String {
    if c.a == 255 {
        format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
    } else {
        format!("#{:02x}{:02x}{:02x}{:02x}", c.r, c.g, c.b, c.a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_and_bounds() {
        assert_eq!(TextPreset::from_size(30.0), Some(TextPreset::Heading1));
        assert_eq!(TextPreset::from_size(13.0), None);
        assert!(TextPreset::Heading3.bold() && !TextPreset::Body.bold());
        assert_eq!(validate_font_size(3.0), None);
        assert_eq!(validate_font_size(144.0), Some(144.0));
        assert_eq!(parse_hex_color("#4278ff"), Some(LINK_COLOR));
        assert_eq!(color_to_hex(DEFAULT_TEXT_COLOR), "#171a20");
    }
}
