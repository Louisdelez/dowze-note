//! Table unique des constantes du moteur d'encre.
//!
//! Toutes les valeurs réglables vivent ici, dans **une seule structure** [`InkConstants`].
//! Sources : `docs/specs/constantes-rendu.md` (R5, noté `§n`), `docs/specs/pipeline-traits.md`,
//! `docs/ANALYSE_REA.md` §5. [`InkConstants::apply_text`] lit des lignes `clé = valeur` ou des
//! lignes de tableau Markdown `| clé | valeur |` (clé = nom de champ) : une table mesurée sur
//! iPad pourra remplacer ces valeurs sans toucher au code.
//!
//! `[O]` = valeur observée dans le bundle Desktop/Web ; `[iPad]` = comportement iPad non
//! observable dans ce bundle, valeur provisoire du spike à mesurer au banc (PLAN §2.3).

use crate::color::Rgba8;

/// Table « libellé du curseur → largeur en points » (14 crans, REA §5) `[O]`.
pub const WIDTH_STEPS: [(f32, f32); 14] = [
    (1.0, 0.5),
    (1.5, 0.75),
    (2.0, 1.0),
    (2.5, 1.25),
    (3.0, 1.5),
    (4.0, 2.0),
    (5.0, 3.0),
    (6.0, 4.0),
    (7.0, 5.0),
    (8.0, 7.5),
    (9.0, 10.0),
    (10.0, 15.0),
    (11.0, 20.0),
    (12.0, 30.0),
];

/// Tailles de gomme vues dans le bundle (usage probable) `[O]`.
pub const ERASER_SIZES: [f32; 12] = [5., 7., 9., 12., 15., 18., 20., 25., 30., 40., 50., 60.];

/// Palette compacte du popover de style (16 couleurs) `[O]`.
pub const COMPACT_PALETTE: [u32; 16] = [
    0xe14e41, 0xeda138, 0xfcec61, 0x5ac561, 0x307140, 0x5cc4db, 0x4498f7, 0x1724cb, 0xea33ce,
    0x961dc0, 0x5b2f8b, 0x8d683d, 0x000000, 0x969696, 0xd9d9d9, 0xffffff,
];

/// Teintes extrêmes (foncée, claire) de la grille 14 × 5 (REA §5) `[O]`. Les nuances
/// intermédiaires ne sont pas dans la doc : on les interpole en attendant la table complète.
pub const PALETTE_HUES: [(u32, u32); 14] = [
    (0xA40848, 0xF383A8),
    (0xBF1818, 0xED8F8F),
    (0xED5E00, 0xFFC673),
    (0xF89E15, 0xFFF493),
    (0x1E7022, 0x9BD19D),
    (0x005B4D, 0x73C5BD),
    (0x007783, 0x73DAE7),
    (0x0957B9, 0x56ADF5),
    (0x182588, 0x959ED6),
    (0x351796, 0xAB93D7),
    (0x5C0D8F, 0xC888D3),
    (0x273840, 0xA7B7BE),
    (0x3F241E, 0xB4A19A),
    (0x080808, 0xFFFFFF),
];

/// Valeur d'un champ de la table, pour la lecture texte.
pub trait ConstValue: Sized {
    fn parse_const(s: &str) -> Option<Self>;
    fn format_const(&self) -> String;
}

impl ConstValue for f32 {
    fn parse_const(s: &str) -> Option<Self> {
        s.trim().trim_end_matches("pt").trim().replace(',', ".").parse().ok()
    }
    fn format_const(&self) -> String {
        format!("{self}")
    }
}

impl ConstValue for Rgba8 {
    fn parse_const(s: &str) -> Option<Self> {
        Rgba8::parse(s.trim())
    }
    fn format_const(&self) -> String {
        self.to_hex()
    }
}

macro_rules! ink_constants {
    ($( $(#[doc = $doc:expr])* $name:ident : $ty:ty = $val:expr ;)*) => {
        /// Toutes les constantes du moteur (voir la documentation du module).
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct InkConstants {
            $( $(#[doc = $doc])* pub $name: $ty, )*
        }

        impl Default for InkConstants {
            fn default() -> Self {
                Self { $( $name: $val, )* }
            }
        }

        impl InkConstants {
            /// Noms de tous les champs, dans l'ordre de déclaration.
            pub const KEYS: &'static [&'static str] = &[ $( stringify!($name), )* ];

            /// Affecte un champ par son nom. Renvoie `false` si la clé est inconnue ou la valeur invalide.
            pub fn set(&mut self, key: &str, value: &str) -> bool {
                match key {
                    $( stringify!($name) => match <$ty as ConstValue>::parse_const(value) {
                        Some(v) => { self.$name = v; true }
                        None => false,
                    }, )*
                    _ => false,
                }
            }

            /// Valeur d'un champ formatée en texte.
            pub fn get(&self, key: &str) -> Option<String> {
                match key {
                    $( stringify!($name) => Some(self.$name.format_const()), )*
                    _ => None,
                }
            }
        }
    };
}

ink_constants! {
    // ---- Valeurs par défaut des outils [O] ----
    /// Largeur du stylo par défaut (pt) [O].
    pen_width: f32 = 2.0;
    /// Couleur du stylo par défaut [O].
    pen_color: Rgba8 = Rgba8::rgb(0, 0, 0);
    /// Largeur du surligneur par défaut (pt) [O].
    highlighter_width: f32 = 12.0;
    /// Couleur du surligneur par défaut [O].
    highlighter_color: Rgba8 = Rgba8::rgb(0xff, 0xf6, 0x00);
    /// Opacité du surligneur écrite par Dowze Note (`highlighterAlpha`, iPad `0x6B`) [O] §6.
    highlighter_alpha: f32 = 0.42;
    /// Opacité écrite à la création par le Desktop (à accepter à la lecture) [O] §6.
    highlighter_alpha_desktop: f32 = 0.35;
    /// Largeur de gomme par défaut (diamètre, pt) [O].
    eraser_width: f32 = 20.0;
    /// Largeur du crayon par défaut (pt).
    pencil_width: f32 = 2.0;
    /// Largeur de la plume calligraphique (grand axe, pt).
    calligraphy_width: f32 = 5.0;
    /// Angle de plume par défaut (degrés ; 0 = plat, 30/45 droitiers, négatif gauchers).
    calligraphy_nib_angle_deg: f32 = 30.0;
    /// Aplatissement de la plume (0 = ronde, 1 = lame).
    calligraphy_flatness: f32 = 0.85;
    /// Petit axe minimal de la plume, en fraction du grand axe.
    calligraphy_min_minor_ratio: f32 = 0.12;
    /// Largeur du ruban d'étude (pt).
    tape_width: f32 = 18.0;
    /// Couleur du ruban d'étude.
    tape_color: Rgba8 = Rgba8::rgb(0x56, 0xad, 0xf5);
    /// Opacité d'un ruban révélé.
    tape_revealed_alpha: f32 = 0.18;
    /// Largeur du laser (pt).
    laser_width: f32 = 4.0;
    /// Couleur du laser.
    laser_color: Rgba8 = Rgba8::rgb(0xff, 0x2d, 0x2d);
    /// Durée d'effacement de la traînée laser (ms).
    laser_fade_ms: f32 = 650.0;

    // ---- Papier et page [O] ----
    /// Épaisseur des lignes du papier (pt) [O].
    paper_line_width: f32 = 0.5;
    /// Rayon des points du papier pointé (pt) [O].
    paper_dot_radius: f32 = 1.0;
    /// Espacement de base des lignes (pt) [O, multiple de base 24].
    paper_spacing: f32 = 24.0;
    /// Couleur de ligne par défaut [O] rgba(167,182,208,1).
    paper_line_color: Rgba8 = Rgba8::rgb(167, 182, 208);
    /// Couleur de fond du papier [O].
    paper_background: Rgba8 = Rgba8::rgb(255, 255, 255);
    /// Largeur de page par défaut, US Letter (pt) [O].
    page_width: f32 = 612.0;
    /// Hauteur de page par défaut (pt) [O].
    page_height: f32 = 792.0;
    /// Marges de page (pt) [O].
    page_margin: f32 = 36.0;

    // ---- Filtrage des échantillons [O] §1.1, pipeline-traits §3.1 ----
    /// Écart de temps minimal entre deux échantillons conservés (ms) [O] `_minTimeDiff`.
    min_time_diff_ms: f32 = 0.001;
    /// Points de contrôle des cubiques de Hermite, en fraction de la tangente [O].
    hermite_control: f32 = 0.333;
    /// Tangente maximale (unités) au-delà de laquelle un segment devient une droite [O] (1000).
    hermite_max_tangent: f32 = 1000.0;

    // ---- Loi vitesse → largeur du Desktop/Web [O] §1.2 ----
    /// Rapport « vitesse maximale » pour w = 1 pt.
    velocity_min_ratio_w1: f32 = 0.27;
    /// Rapport « vitesse maximale » pour w = 30 pt.
    velocity_min_ratio_w30: f32 = 0.6;
    /// Facteur « au repos » pour w = 1 pt (un trait fin est rendu ~30 % plus épais).
    velocity_scale_w1: f32 = 1.3;
    /// Facteur « au repos » pour w = 30 pt.
    velocity_scale_w30: f32 = 1.0;
    /// Vitesse de normalisation (unités/ms) `_maxVelocity`.
    velocity_max: f32 = 700.0;
    /// Sensibilité au-delà de 20 pt.
    velocity_sensitivity_wide: f32 = 0.7;
    /// Appliquer cette loi aux styles `FixedWidth` (1) ou non (0) — [?] à vérifier visuellement.
    velocity_law_fixed_width: f32 = 1.0;
    /// Moyenne glissante du multiplicateur (nombre de valeurs) `_lengthOfWidthAverage`.
    width_average_len: f32 = 4.0;
    /// Variation maximale du multiplicateur par pas retenu (×0,8 … ×1/0,8) `_maxWidthChangeRatio`.
    width_change_ratio: f32 = 0.8;

    // ---- Lissage iPad (filtre One-Euro) [iPad] ----
    /// Niveau de stabilisation par défaut (0 / 0,3 / 0,6 / 1,0 ; défaut 0,3) — [iPad].
    stabilization: f32 = 0.3;
    /// Fréquence de coupure minimale (Hz) au niveau 0+.
    one_euro_min_cutoff_low: f32 = 12.0;
    /// Fréquence de coupure minimale (Hz) au niveau 1.
    one_euro_min_cutoff_high: f32 = 0.9;
    /// Coefficient de vitesse β (1/pt) au niveau 0+.
    one_euro_beta_low: f32 = 0.05;
    /// Coefficient de vitesse β (1/pt) au niveau 1.
    one_euro_beta_high: f32 = 0.004;
    /// Coupure du filtre de la dérivée (Hz).
    one_euro_d_cutoff: f32 = 1.0;
    /// Lissage de la pression (Hz de coupure).
    pressure_cutoff_hz: f32 = 14.0;
    /// Distance minimale entre deux échantillons conservés (pt) ; 0 = seulement les doublons [O].
    min_sample_spacing: f32 = 0.0;

    // ---- Prédiction ----
    /// Horizon de la prédiction interne (ms) quand la plateforme n'en fournit pas.
    predict_ms: f32 = 12.0;
    /// Distance maximale prédite, en multiples de la largeur du trait (+ 2 pt).
    predict_max_width_factor: f32 = 6.0;

    // ---- Stylo-plume (largeur variable) ----
    /// Facteur de largeur à pression nulle.
    fountain_min_ratio: f32 = 0.35;
    /// Facteur de largeur à pression maximale.
    fountain_max_ratio: f32 = 1.65;
    /// Exposant de la courbe de pression.
    fountain_pressure_gamma: f32 = 1.0;
    /// Force stockée quand l'appareil n'en donne pas [O] (`defaultAttributeForce`).
    default_force: f32 = 1.0;
    /// Pression supposée par les modèles de plume quand l'appareil n'en donne pas.
    nominal_pressure: f32 = 0.5;
    /// Amincissement maximal dû à la vitesse (fraction).
    fountain_velocity_thinning: f32 = 0.32;
    /// Vitesse (pt/s) à laquelle l'amincissement est complet.
    fountain_velocity_ref: f32 = 1100.0;
    /// Longueur de l'effilement de départ, en multiples de la largeur.
    taper_start_factor: f32 = 2.2;
    /// Longueur de l'effilement de fin, en multiples de la largeur.
    taper_end_factor: f32 = 3.0;
    /// Longueur maximale d'un effilement (pt).
    taper_max_len: f32 = 10.0;
    /// Facteur de largeur à l'extrémité effilée.
    taper_min_ratio: f32 = 0.18;

    // ---- Crayon ----
    /// Opacité à pression nulle.
    pencil_opacity_min: f32 = 0.30;
    /// Opacité à pression maximale.
    pencil_opacity_max: f32 = 0.95;
    /// Élargissement maximal quand le crayon est couché (altitude 0).
    pencil_tilt_width_max: f32 = 3.5;
    /// Taille d'un grain de papier (pt), ancré dans la page (graine par trait) — [iPad].
    pencil_grain_size: f32 = 0.42;
    /// Alpha minimal du grain [O] §5.1 (`ALPHA_MIN`).
    pencil_grain_alpha_min: f32 = 0.15;
    /// Alpha maximal du grain [O] §5.1 (`ALPHA_MAX`).
    pencil_grain_alpha_max: f32 = 0.5;
    /// Web : cellule de bruit = largeur de vue / 300 px (`NOISE_GRANULARITY`) [O] (non utilisé :
    /// Dowze Note ancre le grain dans la page comme l'iPad semble le faire avec la graine).
    pencil_grain_view_cells: f32 = 300.0;

    // ---- Tirets et pointillés [O] §4 ----
    /// Tiret : longueur pleine = facteur × w (bouts carrés).
    dash_on_factor: f32 = 2.0;
    /// Tiret : longueur vide = facteur × w.
    dash_off_factor: f32 = 1.0;
    /// Point : longueur pleine = facteur × w (bouts ronds → disque de diamètre w).
    dots_on_factor: f32 = 0.001;
    /// Point : longueur vide = facteur × w.
    dots_off_factor: f32 = 2.0;

    // ---- Contour et tessellation ----
    /// Pas de rééchantillonnage de la ligne centrale (pt).
    outline_spacing: f32 = 0.6;
    /// Tolérance de facettisation des arcs (pt) du spike, plus fine que la référence pour rester
    /// lisse aux forts zooms. La tolérance utilisée est min(celle-ci, référence ci-dessous).
    arc_tolerance: f32 = 0.015;
    /// Erreur de courbe maximale de référence = min(facteur × w, max) [O] §3.
    outline_tolerance_factor: f32 = 0.05;
    outline_tolerance_max: f32 = 0.25;
    /// Fusion des sommets successifs plus proches que cette distance [O] §3 (consignée, non
    /// appliquée : elle abîmerait les traits fins aux forts zooms).
    outline_merge_distance: f32 = 0.35;

    // ---- Ajustement des éléments de chemin ----
    /// Erreur de position maximale de l'ajustement en cubiques (pt).
    fit_tolerance: f32 = 0.06;
    /// Erreur de largeur maximale tolérée (fraction de la largeur locale).
    fit_width_tolerance: f32 = 0.05;
    /// Tolérance de simplification Douglas-Peucker avant ajustement (pt).
    simplify_tolerance: f32 = 0.02;

    // ---- Maintien (ligne droite) ----
    /// Durée de maintien immobile qui redresse le trait (ms) [O] §6 (`tU = 400`).
    hold_ms: f32 = 400.0;
    /// Mouvement toléré pendant le maintien (pt).
    hold_tolerance: f32 = 2.0;

    // ---- Interaction [O] §7, §8, §14 ----
    /// Diamètre minimal de touche sur un trait (px écran) : max(largeur × zoom, 10 px).
    hit_min_px: f32 = 10.0;
    /// Gomme : un point n'est gardé que s'il est à ≥ max(facteur × taille, 1) du précédent.
    eraser_decimation_factor: f32 = 0.5;
    /// Regroupement d'annulation : traits espacés de moins de … ms annulés ensemble.
    undo_group_ink_ms: f32 = 1000.0;
}

impl InkConstants {
    /// Applique un texte de constantes. Formats acceptés, une entrée par ligne :
    /// `clé = valeur`, `clé: valeur` ou une ligne de tableau Markdown `| clé | valeur | …`.
    /// Les accents graves autour des clés sont ignorés. Renvoie la liste des clés appliquées.
    pub fn apply_text(&mut self, text: &str) -> Vec<String> {
        let mut applied = Vec::new();
        for line in text.lines() {
            let line = line.trim();
            let (k, v) = if line.starts_with('|') {
                let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
                if cells.len() < 2 {
                    continue;
                }
                (cells[0], cells[1])
            } else if let Some((k, v)) = line.split_once('=').or_else(|| line.split_once(':')) {
                (k.trim(), v.trim())
            } else {
                continue;
            };
            let k = k.trim_matches('`').trim();
            // Commentaire de fin de ligne : « # » précédé d'un espace (les couleurs #rrggbb restent).
            let v = v.split(" #").next().unwrap_or("").trim().trim_matches('`').trim();
            if self.set(k, v) {
                applied.push(k.to_string());
            }
        }
        applied
    }

    /// Exporte la table au format `clé = valeur`.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        for k in Self::KEYS {
            s.push_str(k);
            s.push_str(" = ");
            s.push_str(&self.get(k).unwrap_or_default());
            s.push('\n');
        }
        s
    }
}

impl InkConstants {
    /// Erreur de courbe de référence pour une largeur `w` : min(0,05·w ; 0,25) [O].
    pub fn reference_tolerance(&self, w: f32) -> f32 {
        (self.outline_tolerance_factor * w).min(self.outline_tolerance_max)
    }
    /// Tolérance effective de facettisation.
    pub fn tolerance(&self, w: f32) -> f32 {
        self.arc_tolerance.min(self.reference_tolerance(w)).max(1e-4)
    }
    /// Loi vitesse → largeur du Desktop/Web : multiplicateur brut pour une largeur `w` (pt) et
    /// une vitesse `v` (unités/ms).
    pub fn velocity_multiplier(&self, w: f32, v: f32) -> f32 {
        let k = ((w - 1.0) / 29.0).clamp(0.0, 1.0);
        let o = self.velocity_min_ratio_w1 + (self.velocity_min_ratio_w30 - self.velocity_min_ratio_w1) * k;
        let s = self.velocity_scale_w1 + (self.velocity_scale_w30 - self.velocity_scale_w1) * k;
        let c = if w > 20.0 { self.velocity_sensitivity_wide } else { 1.0 };
        let l = (v * c / self.velocity_max).clamp(0.0, 1.0);
        s * (o * l + (1.0 - l))
    }
}

/// Index du cran le plus proche d'une largeur donnée.
pub fn nearest_width_step(width: f32) -> usize {
    let mut best = 0;
    let mut best_d = f32::MAX;
    for (i, (_, w)) in WIDTH_STEPS.iter().enumerate() {
        let d = (w.ln() - width.max(0.01).ln()).abs();
        if d < best_d {
            best_d = d;
            best = i;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_text_roundtrip() {
        let c = InkConstants::default();
        assert_eq!(c.highlighter_alpha, 0.42);
        assert_eq!(c.highlighter_color, Rgba8::rgb(0xff, 0xf6, 0));
        let mut d = InkConstants { pen_width: 9.0, ..c };
        let applied = d.apply_text(&c.to_text());
        assert_eq!(applied.len(), InkConstants::KEYS.len());
        assert_eq!(d, c);
    }

    #[test]
    fn markdown_table_lines() {
        let mut c = InkConstants::default();
        let md = "| Clé | Valeur |\n|---|---|\n| `paper_line_width` | 0,75 pt |\n| highlighter_color | #ff00ff |\n";
        let applied = c.apply_text(md);
        assert_eq!(applied, vec!["paper_line_width", "highlighter_color"]);
        assert_eq!(c.paper_line_width, 0.75);
        assert_eq!(c.highlighter_color, Rgba8::rgb(255, 0, 255));
    }

    #[test]
    fn width_steps() {
        assert_eq!(WIDTH_STEPS[nearest_width_step(2.0)].1, 2.0);
        assert_eq!(WIDTH_STEPS[nearest_width_step(0.1)].1, 0.5);
        assert_eq!(WIDTH_STEPS[nearest_width_step(100.0)].1, 30.0);
    }
}
