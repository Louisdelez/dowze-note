//! Valeurs simples du modèle : géométrie, couleurs, énumérations, fonds de page, assets.
//!
//! Les valeurs par défaut reprennent celles observées (`docs/ANALYSE_REA.md` §5) : page US Letter
//! 612×792 pt, marges 36 pt, bordure de forme 4, police Inter 14 pt…

use crate::ids::{AssetHash, PageId};
use serde::{Deserialize, Serialize};

/// Point en points typographiques (1/72 po), repère de la page.
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Point {
    /// Abscisse.
    pub x: f32,
    /// Ordonnée (vers le bas).
    pub y: f32,
}

impl Point {
    /// Construit un point.
    pub const fn new(x: f32, y: f32) -> Self {
        Point { x, y }
    }
}

/// Taille en points.
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Size {
    /// Largeur.
    pub width: f32,
    /// Hauteur.
    pub height: f32,
}

impl Size {
    /// Construit une taille.
    pub const fn new(width: f32, height: f32) -> Self {
        Size { width, height }
    }
    /// Page US Letter (taille par défaut).
    pub const LETTER: Size = Size::new(612.0, 792.0);
    /// Page A4.
    pub const A4: Size = Size::new(595.28, 841.89);
}

/// Facteurs d'échelle d'une entité.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scale {
    /// Échelle horizontale.
    pub x: f32,
    /// Échelle verticale.
    pub y: f32,
}

impl Default for Scale {
    fn default() -> Self {
        Scale { x: 1.0, y: 1.0 }
    }
}

/// Rectangle (origine + taille).
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Rect {
    /// Coin supérieur gauche.
    pub origin: Point,
    /// Taille.
    pub size: Size,
}

/// Marges (haut, bas, gauche, droite).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Margins {
    /// Haut.
    pub top: f32,
    /// Bas.
    pub bottom: f32,
    /// Gauche.
    pub left: f32,
    /// Droite.
    pub right: f32,
}

impl Margins {
    /// Marges uniformes.
    pub const fn uniform(v: f32) -> Self {
        Margins { top: v, bottom: v, left: v, right: v }
    }
}

impl Default for Margins {
    /// 36 pt (0,5 po) de chaque côté.
    fn default() -> Self {
        Margins::uniform(36.0)
    }
}

/// Couleur RGBA 8 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Color {
    /// Rouge.
    pub r: u8,
    /// Vert.
    pub g: u8,
    /// Bleu.
    pub b: u8,
    /// Alpha.
    pub a: u8,
}

impl Color {
    /// Couleur opaque.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Color { r, g, b, a: 255 }
    }
    /// Noir opaque (couleur du stylo par défaut).
    pub const BLACK: Color = Color::rgb(0, 0, 0);
    /// Blanc opaque (fond de papier par défaut).
    pub const WHITE: Color = Color::rgb(255, 255, 255);
    /// Jaune du surligneur par défaut (`#fff600`).
    pub const HIGHLIGHTER: Color = Color::rgb(0xff, 0xf6, 0x00);
}

impl Default for Color {
    fn default() -> Self {
        Color::BLACK
    }
}

/// Mode de mise en page d'une note.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LayoutMode {
    /// Pages successives de taille fixe.
    #[default]
    Paged,
    /// Défilement continu sans saut de page.
    Pageless,
    /// Tableau blanc infini.
    Whiteboard,
}

/// Unité de mesure (outil de mesure).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MeasureUnit {
    /// Millimètres.
    Millimeters,
    /// Centimètres.
    #[default]
    Centimeters,
    /// Mètres.
    Meters,
    /// Kilomètres.
    Kilometers,
    /// Pouces.
    Inches,
    /// Pieds.
    Feet,
    /// Yards.
    Yards,
    /// Miles.
    Miles,
}

/// Échelle de mesure de la note (1 pt de page = `factor` unités).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MeasurementScale {
    /// Facteur.
    pub factor: f32,
    /// Unité.
    pub unit: MeasureUnit,
}

impl Default for MeasurementScale {
    fn default() -> Self {
        // 1 pt = 1/72 po = 0,03528 cm.
        MeasurementScale { factor: 2.54 / 72.0, unit: MeasureUnit::Centimeters }
    }
}

/// Outil qui a produit un trait ou une forme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Tool {
    /// Stylo.
    #[default]
    Pen,
    /// Crayon (texture granuleuse).
    Pencil,
    /// Surligneur (sous l'encre, α 0,42).
    Highlighter,
    /// Ruban d'étude.
    Tape,
    /// Gomme objet (non persistée).
    WholeEraser,
    /// Gomme partielle (non persistée).
    PartialEraser,
    /// Sélection.
    Selection,
    /// Pointeur laser (éphémère).
    Laser,
}

/// Style de tracé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StrokeStyle {
    /// Largeur variable (pression).
    #[default]
    VariableWidth,
    /// Largeur fixe.
    FixedWidth,
    /// Tirets.
    Dash,
    /// Pointillés.
    Dots,
}

/// Paramètres de rendu persistés d'un trait (graine du crayon, phase des tirets…).
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct StrokeParams {
    /// Graine de la texture du crayon (0 = absent).
    pub pencil_seed: i32,
    /// Point de référence de la texture du crayon.
    pub pencil_reference: Point,
    /// Phase des tirets.
    pub dash_phase: f32,
    /// Période des tirets.
    pub dash_period: f32,
}

/// Géométrie d'une forme parfaite.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ShapeGeometry {
    /// Ligne droite ou courbe de Bézier cubique (points de contrôle facultatifs).
    Line {
        /// Début.
        start: Point,
        /// Premier point de contrôle.
        control1: Option<Point>,
        /// Second point de contrôle.
        control2: Option<Point>,
        /// Fin.
        end: Point,
        /// Pointe de flèche à l'extrémité (`ArrowHead::Single`).
        arrow_head: bool,
    },
    /// Polygone fermé (6 côtés par défaut dans l'interface).
    Polygon {
        /// Sommets.
        points: Vec<Point>,
    },
    /// Ellipse inscrite dans `size`.
    Ellipse {
        /// Taille du rectangle englobant.
        size: Size,
    },
}

impl Default for ShapeGeometry {
    fn default() -> Self {
        ShapeGeometry::Ellipse { size: Size::new(100.0, 100.0) }
    }
}

/// Type de bloc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BlockKind {
    /// Bloc de texte riche.
    #[default]
    Text,
    /// Image (recadrage, miroir, légende).
    Image,
    /// Formule LaTeX.
    Math,
    /// Tableau.
    Table,
}

/// Forme des coins d'un bloc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Corner {
    /// Coins droits.
    #[default]
    Square,
    /// Coins arrondis.
    Round,
}

/// Habillage du texte autour d'un bloc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TextWrap {
    /// Habillage aligné au pixel.
    #[default]
    PixelAlign,
    /// Pas d'habillage.
    NoWrap,
}

/// Côté d'une entité pour l'accroche d'un connecteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Side {
    /// Haut.
    Top,
    /// Bas.
    Bottom,
    /// Gauche.
    Left,
    /// Droite.
    Right,
    /// Choisi automatiquement.
    #[default]
    Auto,
}

/// Extrémité d'un connecteur.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Endpoint {
    /// Accroché au milieu d'un côté d'une entité.
    Attached {
        /// Entité cible.
        entity: crate::ids::EntityId,
        /// Côté.
        side: Side,
    },
    /// Accroché à une position relative (0..1) dans le cadre d'une entité.
    Fractional {
        /// Entité cible.
        entity: crate::ids::EntityId,
        /// Position relative.
        at: Point,
    },
    /// Libre sur une page.
    Free {
        /// Page.
        page: PageId,
        /// Position.
        at: Point,
    },
}

impl Default for Endpoint {
    fn default() -> Self {
        Endpoint::Free { page: PageId::default(), at: Point::default() }
    }
}

/// Tracé d'un connecteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ConnectorPath {
    /// Segments orthogonaux.
    #[default]
    Orthogonal,
    /// Courbe.
    Curved,
    /// Droit.
    Straight,
}

/// Coude d'un connecteur orthogonal.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bend {
    /// Axe épinglé.
    pub pin: BendPin,
    /// Décalage.
    pub offset: f32,
}

/// Axe épinglé d'un coude.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BendPin {
    /// Coordonnée X fixée.
    X,
    /// Coordonnée Y fixée.
    Y,
}

/// Terminaison d'un connecteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Cap {
    /// Aucune.
    #[default]
    None,
    /// Triangle plein.
    FilledTriangle,
    /// Flèche ouverte.
    Arrow,
    /// Triangle vide.
    Triangle,
    /// Losange vide.
    Diamond,
    /// Losange plein.
    FilledDiamond,
    /// Ovale vide.
    Oval,
    /// Ovale plein.
    FilledOval,
}

/// Motif de papier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Flair {
    /// Lignes.
    Lines,
    /// Points.
    Dots,
    /// Quadrillage.
    Grid,
}

/// Papier d'une page ou d'un bloc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Paper {
    /// Motif (absent = papier vierge).
    pub flair: Option<Flair>,
    /// Espacement du motif en points.
    pub spacing: Option<f32>,
    /// Le motif déborde dans les marges.
    pub bleeds: bool,
    /// Le motif est centré.
    pub centered: bool,
    /// Couleur de fond (opaque).
    pub background: Color,
    /// Index de papier hérité (1–15), pour les notes anciennes.
    pub legacy_index: Option<u8>,
}

impl Default for Paper {
    fn default() -> Self {
        Paper {
            flair: None,
            spacing: None,
            bleeds: false,
            centered: false,
            background: Color::WHITE,
            legacy_index: None,
        }
    }
}

/// Métadonnées d'un asset adressé par contenu.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct AssetMeta {
    /// SHA-512 du contenu.
    pub hash: AssetHash,
    /// Nom de fichier d'origine.
    pub file_name: String,
    /// Type MIME.
    pub mime_type: String,
    /// Taille en octets.
    pub file_size: u64,
}

/// Image insérée.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct ImageAsset {
    /// Asset.
    pub meta: AssetMeta,
    /// Taille intrinsèque en pixels.
    pub pixel_size: Size,
}

/// Mise à l'échelle d'une page PDF dans la page de la note.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PdfLayout {
    /// Réduction et MediaBox maximale.
    DownscaleMaxBox,
    /// Réduction et CropBox.
    DownscaleCropBox,
    /// Ajustement et CropBox.
    #[default]
    FitCropBox,
}

/// Plage de pages PDF adossée à des pages de la note (`PDFAsset` de `.ntb`).
///
/// La page de rang *i* parmi les pages visées par l'op (rang dans un `CreatePages`, ou position
/// dans la liste d'un `ModifyPages`) affiche la page PDF `page_offset + i` : voir
/// [`NoteState::pdf_page_index`](crate::state::NoteState::pdf_page_index).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PdfPageSource {
    /// Asset PDF.
    pub meta: AssetMeta,
    /// Comportement de mise en page.
    pub layout: PdfLayout,
    /// Nombre total de pages du PDF.
    pub total_pages: u32,
    /// Nombre de pages de note adossées (= nombre de pages visées par l'op).
    pub pages_consumed: u32,
    /// Première page PDF utilisée (base 0).
    pub page_offset: u32,
    /// Une taille par page consommée.
    pub crop_boxes: Vec<Size>,
}

impl Default for PdfPageSource {
    fn default() -> Self {
        PdfPageSource {
            meta: AssetMeta::default(),
            layout: PdfLayout::default(),
            total_pages: 1,
            pages_consumed: 1,
            page_offset: 0,
            crop_boxes: Vec::new(),
        }
    }
}

/// Fond d'une page : papier et/ou page PDF, rotation, taille, marges.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PageBackground {
    /// Papier.
    pub paper: Option<Paper>,
    /// Page PDF.
    pub pdf: Option<PdfPageSource>,
    /// Rotation en quarts de tour (0..=3).
    pub quarter_turns: u8,
    /// Taille de la page (obligatoire pour une page PDF).
    pub size: Size,
    /// Marges (ne dépassent pas la page).
    pub margins: Margins,
}

impl Default for PageBackground {
    fn default() -> Self {
        PageBackground {
            paper: Some(Paper::default()),
            pdf: None,
            quarter_turns: 0,
            size: Size::LETTER,
            margins: Margins::default(),
        }
    }
}

impl PageBackground {
    /// Vérifie les contraintes observées : rotation en quarts de tour, taille positive, marges
    /// qui ne dépassent pas la page.
    pub fn is_valid(&self) -> bool {
        let m = &self.margins;
        self.quarter_turns < 4
            && self.size.width > 0.0
            && self.size.height > 0.0
            && m.left + m.right <= self.size.width
            && m.top + m.bottom <= self.size.height
    }
}

/// Segment d'un enregistrement audio (ms depuis le début de l'enregistrement).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RecordingSegment {
    /// Début.
    pub start_ms: u64,
    /// Fin.
    pub end_ms: u64,
}

/// Valeur d'un champ de formulaire PDF.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PdfFieldValue {
    /// Champ texte.
    Text(String),
    /// Case à cocher / bouton.
    Bool(bool),
}

/// Ancre d'un commentaire.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CommentAnchor {
    /// Épingle posée en un point d'une page.
    Canvas {
        /// Page.
        page: PageId,
        /// Point.
        origin: Point,
    },
    /// Sélection de texte (`TextAnchor`).
    Text {
        /// Champ de texte.
        field: crate::ids::EntityId,
        /// Caractère d'ancre de la sélection.
        anchor: crate::ids::CharId,
        /// Caractère de focus de la sélection.
        focus: crate::ids::CharId,
    },
    /// Une ou plusieurs entités.
    Entities(Vec<crate::ids::EntityId>),
    /// Réponse à un autre commentaire.
    Reply(crate::ids::EntityId),
}

impl Default for CommentAnchor {
    fn default() -> Self {
        CommentAnchor::Entities(Vec::new())
    }
}

/// Axe d'un tableau.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Axis {
    /// Lignes.
    Rows,
    /// Colonnes.
    Columns,
}

/// Initialisation d'un tableau à la création du bloc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TableInit {
    /// Nombre de lignes.
    pub rows: u32,
    /// Nombre de colonnes.
    pub columns: u32,
    /// Largeur par défaut d'une colonne.
    pub column_width: f32,
    /// Hauteur par défaut d'une ligne.
    pub row_height: f32,
    /// Première ligne en en-tête.
    pub header_row: bool,
    /// Largeurs explicites (prioritaires sur `column_width`).
    pub column_widths: Vec<f32>,
    /// Hauteurs explicites (prioritaires sur `row_height`).
    pub row_heights: Vec<f32>,
}

impl Default for TableInit {
    fn default() -> Self {
        TableInit {
            rows: 2,
            columns: 2,
            column_width: 120.0,
            row_height: 32.0,
            header_row: false,
            column_widths: Vec::new(),
            row_heights: Vec::new(),
        }
    }
}

/// Outil affiché pour un pair (présence).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PeerTool {
    /// Pointeur.
    #[default]
    Pointer,
    /// Stylo.
    Pen,
    /// Surligneur.
    Highlighter,
    /// Gomme.
    Eraser,
}

/// Fonction d'un graphe (extension Dowze Note) : source telle que saisie ou reconnue (`x^2`,
/// `f(x) = sin x`) et couleur de sa courbe.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphFunction {
    /// Expression (syntaxe de `nb-plot`).
    pub source: String,
    /// Couleur de la courbe.
    pub color: Color,
}

/// Bornes d'un axe de graphe (`min < max`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphRange {
    /// Minimum.
    pub min: f64,
    /// Maximum.
    pub max: f64,
}
