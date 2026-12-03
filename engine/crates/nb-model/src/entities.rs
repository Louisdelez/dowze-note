//! Entités de la note et leur état matérialisé.
//!
//! Chaque type d'entité est décrit par un trio `Props` / `Patch` / `State` généré par
//! `lww_record!` : un registre LWW par champ.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ids::{AxisId, EntityId, OpId, PageId};
use crate::lww::{lww_record, Reg};
use crate::rga::Rga;
use crate::values::*;

lww_record! {
    /// Placement d'une entité du canevas : page, position, rotation, échelle, ordre Z, verrou.
    PlacementProps / PlacementPatch / PlacementState {
        /// Page.
        page: PageId = PageId::default(),
        /// Origine dans la page.
        origin: Point = Point::default(),
        /// Rotation en radians.
        rotation: f32 = 0.0,
        /// Échelle.
        scale: Scale = Scale::default(),
        /// Ordre Z explicite (plus grand = au-dessus). Absent : le `client_time` de l'op de
        /// création, si bien qu'une entité plus récente passe devant.
        z: Option<i64> = None,
        /// Position verrouillée.
        locked: bool = false,
    }
}

lww_record! {
    /// Métadonnées de la note.
    MetadataProps / MetadataPatch / MetadataState {
        /// Titre (200 caractères au plus dans l'interface).
        title: String = String::new(),
        /// Fond par défaut des nouvelles pages.
        page_background: PageBackground = PageBackground::default(),
        /// Langue de reconnaissance de l'écriture (BCP 47).
        handwriting_language: Option<String> = None,
        /// Aligner le texte sur les lignes du papier.
        align_text_to_lines: bool = false,
        /// Police par défaut.
        default_font_family: String = String::from("Inter"),
        /// Taille de police par défaut.
        default_font_size: f32 = 14.0,
        /// Mode de mise en page.
        layout: LayoutMode = LayoutMode::Paged,
        /// Habillage du texte autour des blocs.
        block_wrap: bool = false,
        /// Page de couverture.
        cover_page: Option<PageId> = None,
        /// Échelle de mesure.
        measurement_scale: MeasurementScale = MeasurementScale::default(),
        /// Afficher les mesures.
        measurements_shown: bool = false,
    }
}

lww_record! {
    /// Propriétés d'une page.
    PageProps / PagePatch / PageState {
        /// Fond.
        background: PageBackground = PageBackground::default(),
        /// Signet.
        bookmarked: bool = false,
    }
}

lww_record! {
    /// Trait d'encre.
    InkProps / InkPatch / InkState {
        /// Outil.
        tool: Tool = Tool::Pen,
        /// Style.
        style: StrokeStyle = StrokeStyle::VariableWidth,
        /// Motif du ruban d'étude (seulement pour l'outil `Tape`).
        tape_pattern: Option<i8> = None,
        /// Couleur.
        color: Color = Color::BLACK,
        /// Largeur de base.
        width: f32 = 2.0,
        /// Chemin central encodé (voir [`crate::path`]).
        path: Vec<u8> = Vec::new(),
        /// Contour personnalisé encodé.
        custom_path: Option<Vec<u8>> = None,
        /// Chemin de remplissage encodé.
        fill_path: Option<Vec<u8>> = None,
        /// Couleur de remplissage.
        fill_color: Option<Color> = None,
        /// Paramètres de rendu persistés, un par sous-chemin (`StyleMap`).
        style_map: Vec<StrokeParams> = Vec::new(),
        /// Durée audio associée au trait (ms).
        audio_duration: Option<u32> = None,
        /// Angle de plume (calligraphie).
        nib_angle: Option<u16> = None,
        /// Aplatissement de plume.
        nib_flatness: Option<u16> = None,
        /// Effets d'encre (champ de bits).
        effects: u64 = 0,
        /// Effets teintés.
        effects_tinted: bool = true,
    }
}

lww_record! {
    /// Forme parfaite.
    ShapeProps / ShapePatch / ShapeState {
        /// Géométrie.
        geometry: ShapeGeometry = ShapeGeometry::default(),
        /// Outil.
        tool: Tool = Tool::Pen,
        /// Style de bordure.
        style: StrokeStyle = StrokeStyle::FixedWidth,
        /// Motif du ruban d'étude (seulement pour l'outil `Tape`).
        tape_pattern: Option<i8> = None,
        /// Couleur de bordure.
        color: Color = Color::BLACK,
        /// Épaisseur de bordure.
        border_width: f32 = 4.0,
        /// Remplissage.
        fill_color: Option<Color> = None,
        /// Surligneur intelligent.
        smart_highlight: bool = false,
        /// Force du tracé.
        force: Option<f32> = None,
        /// Effets d'encre.
        effects: u64 = 0,
        /// Effets teintés.
        effects_tinted: bool = true,
        /// Unité de mesure affichée.
        measurement_unit: Option<MeasureUnit> = None,
    }
}

lww_record! {
    /// Bloc (texte, image, maths, tableau).
    BlockProps / BlockPatch / BlockState {
        /// Type.
        kind: BlockKind = BlockKind::Text,
        /// Coins.
        corner: Corner = Corner::Square,
        /// Taille.
        size: Size = Size::new(240.0, 120.0),
        /// Habillage.
        text_wrap: TextWrap = TextWrap::PixelAlign,
        /// Légende affichée.
        caption: bool = false,
        /// Image.
        image: Option<ImageAsset> = None,
        /// Recadrage de l'image.
        crop: Option<Rect> = None,
        /// URL d'origine.
        web_url: Option<String> = None,
        /// Source LaTeX.
        math_latex: Option<String> = None,
        /// Couleur de la formule.
        math_color: Option<Color> = None,
        /// Papier du bloc.
        paper: Option<Paper> = None,
        /// Miroir horizontal.
        flip_horizontal: bool = false,
        /// Miroir vertical.
        flip_vertical: bool = false,
        /// Largeur ajustée au texte.
        fit_width_to_text: bool = false,
        /// Marges internes.
        margins: Option<Margins> = None,
    }
}

lww_record! {
    /// Graphe de fonctions (extension Dowze Note, écran 37) : paramètres éditables ; la géométrie est
    /// recalculée par `nb-plot` au rendu.
    GraphProps / GraphPatch / GraphState {
        /// Cadre du bloc (pt).
        size: Size = Size::new(360.0, 270.0),
        /// Une ou deux fonctions.
        functions: Vec<GraphFunction> = Vec::new(),
        /// Bornes X imposées (`None` : automatiques).
        x_range: Option<GraphRange> = None,
        /// Bornes Y imposées (`None` : automatiques).
        y_range: Option<GraphRange> = None,
        /// Libellé de l'axe X.
        x_label: String = String::new(),
        /// Libellé de l'axe Y.
        y_label: String = String::new(),
        /// Graduations X en multiples de π.
        pi_units: bool = false,
        /// Courbes seules, sans axes.
        graph_only: bool = false,
        /// Quadrillage.
        grid: bool = true,
        /// Points remarquables (racines, extremums, intersections).
        key_points: bool = true,
        /// Épaisseur des courbes (pt).
        line_width: f32 = 2.0,
        /// Corps des étiquettes (pt).
        label_size: f32 = 9.0,
    }
}

lww_record! {
    /// Connecteur entre entités.
    ConnectorProps / ConnectorPatch / ConnectorState {
        /// Extrémité de départ.
        start: Endpoint = Endpoint::default(),
        /// Extrémité d'arrivée.
        end: Endpoint = Endpoint::default(),
        /// Tracé.
        path_style: ConnectorPath = ConnectorPath::Orthogonal,
        /// Coudes.
        bends: Vec<Bend> = Vec::new(),
        /// Terminaison de départ.
        start_cap: Cap = Cap::None,
        /// Terminaison d'arrivée.
        end_cap: Cap = Cap::FilledTriangle,
        /// Outil.
        tool: Tool = Tool::Pen,
        /// Style.
        style: StrokeStyle = StrokeStyle::FixedWidth,
        /// Couleur.
        color: Color = Color::BLACK,
        /// Épaisseur.
        border_width: f32 = 4.0,
        /// Position de l'étiquette le long du tracé (0..1).
        label_position: Option<f32> = None,
    }
}

lww_record! {
    /// Groupe d'entités.
    GroupProps / GroupPatch / GroupState {
        /// Membres.
        members: Vec<EntityId> = Vec::new(),
    }
}

lww_record! {
    /// Enregistrement audio.
    RecordingProps / RecordingPatch / RecordingState {
        /// Asset audio.
        asset: AssetMeta = AssetMeta::default(),
        /// Début (ms epoch).
        start_time: i64 = 0,
        /// Fin (ms epoch).
        end_time: i64 = 0,
        /// Nom.
        name: String = String::new(),
        /// Segmentation (pauses/reprises).
        segments: Vec<RecordingSegment> = Vec::new(),
        /// Ordre d'affichage (absent : `client_time` de la création).
        z: Option<i64> = None,
    }
}

lww_record! {
    /// Commentaire.
    CommentProps / CommentPatch / CommentState {
        /// Ancre.
        anchor: CommentAnchor = CommentAnchor::default(),
        /// Texte.
        text: String = String::new(),
        /// Résolu.
        resolved: bool = false,
    }
}

/// Trait d'encre matérialisé : propriétés + segments ajoutés en direct.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InkEntity {
    /// Propriétés.
    pub state: InkState,
    /// Lots d'éléments ajoutés par `AppendInkPath`, triés par op.
    pub appended: Vec<(OpId, Vec<u8>)>,
    /// Éléments estimés (prédits) du lot le plus récent.
    pub estimated: Option<(OpId, Vec<u8>)>,
}

impl InkEntity {
    /// Éléments du chemin central : chemin de base (création ou dernière réécriture) + lots
    /// définitifs ajoutés après elle (moveto de tête ignorés), sans la queue provisoire.
    pub fn path_elements(&self) -> Result<Vec<crate::path::PathElement>, crate::path::PathError> {
        let base = &self.state.path;
        let mut out = crate::path::decode(&base.value)?;
        for (id, bytes) in &self.appended {
            if *id > base.stamp {
                crate::path::append_batch(&mut out, &crate::path::decode(bytes)?);
            }
        }
        Ok(out)
    }

    /// Chemin central complet, encodé (même format que `EncodedCenterPath`). Sans lot ajouté,
    /// c'est le vecteur de base tel quel.
    pub fn full_path(&self) -> Result<Vec<u8>, crate::path::PathError> {
        if self.appended.iter().all(|(id, _)| *id <= self.state.path.stamp) {
            return Ok(self.state.path.value.clone());
        }
        crate::path::encode_with_checked(&self.path_elements()?)
    }

    /// Éléments estimés à afficher après le chemin (s'ils sont postérieurs à la réécriture).
    pub fn estimated_path(&self) -> Option<&[u8]> {
        self.estimated
            .as_ref()
            .filter(|(id, _)| *id > self.state.path.stamp)
            .map(|(_, b)| b.as_slice())
    }

    pub(crate) fn append(&mut self, op: OpId, elements: &[u8], estimated: &[u8]) -> bool {
        let mut changed = false;
        if !elements.is_empty() {
            if let Err(i) = self.appended.binary_search_by(|(id, _)| id.cmp(&op)) {
                self.appended.insert(i, (op, elements.to_vec()));
                changed = true;
            }
        }
        if self.estimated.as_ref().is_none_or(|(id, _)| op > *id) {
            self.estimated = Some((op, estimated.to_vec()));
            changed = true;
        }
        changed
    }
}

/// Tableau matérialisé (porté par un bloc de type tableau).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TableState {
    /// Lignes.
    pub rows: Rga<()>,
    /// Colonnes.
    pub columns: Rga<()>,
    /// Hauteurs de ligne et largeurs de colonne.
    pub sizes: BTreeMap<(Axis, AxisId), Reg<f32>>,
    /// Ligne d'en-tête.
    pub header_row: Reg<bool>,
    /// Cellules créées, par (ligne, colonne). La plus ancienne gagne en cas de création
    /// concurrente.
    pub cells: BTreeMap<(AxisId, AxisId), Vec<EntityId>>,
}

impl TableState {
    pub(crate) fn new(op: OpId, init: &TableInit) -> Self {
        let mut t = TableState {
            rows: Rga::new(),
            columns: Rga::new(),
            sizes: BTreeMap::new(),
            header_row: Reg::new(init.header_row, op),
            cells: BTreeMap::new(),
        };
        let _ = t.rows.insert(None, op.item(0), (0..init.rows).map(|_| ()));
        let _ = t.columns.insert(None, op.item(0), (0..init.columns).map(|_| ()));
        for i in 0..init.rows {
            let h = init.row_heights.get(i as usize).copied().unwrap_or(init.row_height);
            t.sizes.insert((Axis::Rows, op.item(i)), Reg::new(h, op));
        }
        for j in 0..init.columns {
            let w = init.column_widths.get(j as usize).copied().unwrap_or(init.column_width);
            t.sizes.insert((Axis::Columns, op.item(j)), Reg::new(w, op));
        }
        t
    }

    /// Séquence d'un axe.
    pub fn axis(&self, axis: Axis) -> &Rga<()> {
        match axis {
            Axis::Rows => &self.rows,
            Axis::Columns => &self.columns,
        }
    }

    pub(crate) fn axis_mut(&mut self, axis: Axis) -> &mut Rga<()> {
        match axis {
            Axis::Rows => &mut self.rows,
            Axis::Columns => &mut self.columns,
        }
    }

    /// Taille d'une ligne ou d'une colonne.
    pub fn size_of(&self, axis: Axis, id: AxisId) -> Option<f32> {
        self.sizes.get(&(axis, id)).map(|r| r.value)
    }

    /// Cellule gagnante en (ligne, colonne).
    pub fn cell(&self, row: AxisId, column: AxisId) -> Option<EntityId> {
        self.cells.get(&(row, column)).and_then(|v| v.first().copied())
    }
}

/// Bloc matérialisé.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BlockEntity {
    /// Propriétés.
    pub state: BlockState,
    /// Tableau, pour un bloc de type tableau.
    pub table: Option<TableState>,
}

/// Cellule de tableau (son texte est le champ de texte de l'entité).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableCell {
    /// Bloc tableau.
    pub table: EntityId,
    /// Ligne.
    pub row: AxisId,
    /// Colonne.
    pub column: AxisId,
}

/// Contenu spécifique d'une entité.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EntityBody {
    /// Trait.
    Ink(InkEntity),
    /// Forme.
    Shape(ShapeState),
    /// Bloc (encadré : variante volumineuse).
    Block(Box<BlockEntity>),
    /// Connecteur.
    Connector(ConnectorState),
    /// Groupe.
    Group(GroupState),
    /// Enregistrement.
    Recording(RecordingState),
    /// Commentaire.
    Comment(CommentState),
    /// Cellule de tableau.
    TableCell(TableCell),
    /// Paquet de cartes d'étude.
    Deck(crate::study::DeckState),
    /// Carte d'étude.
    Card(Box<crate::study::CardState>),
    /// Graphe de fonctions (extension Dowze Note ; encadré : variante volumineuse).
    Graph(Box<GraphState>),
}

/// Type d'entité (pour les filtres et les vues).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EntityKind {
    /// Trait.
    Ink,
    /// Forme.
    Shape,
    /// Bloc.
    Block,
    /// Connecteur.
    Connector,
    /// Groupe.
    Group,
    /// Enregistrement.
    Recording,
    /// Commentaire.
    Comment,
    /// Cellule de tableau.
    TableCell,
    /// Paquet de cartes.
    Deck,
    /// Carte.
    Card,
    /// Graphe de fonctions.
    Graph,
}

impl EntityBody {
    /// Type.
    pub fn kind(&self) -> EntityKind {
        match self {
            EntityBody::Ink(_) => EntityKind::Ink,
            EntityBody::Shape(_) => EntityKind::Shape,
            EntityBody::Block(_) => EntityKind::Block,
            EntityBody::Connector(_) => EntityKind::Connector,
            EntityBody::Group(_) => EntityKind::Group,
            EntityBody::Recording(_) => EntityKind::Recording,
            EntityBody::Comment(_) => EntityKind::Comment,
            EntityBody::TableCell(_) => EntityKind::TableCell,
            EntityBody::Deck(_) => EntityKind::Deck,
            EntityBody::Card(_) => EntityKind::Card,
            EntityBody::Graph(_) => EntityKind::Graph,
        }
    }
}

/// Entité matérialisée.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entity {
    /// Identifiant (op de création).
    pub id: EntityId,
    /// Suppression (pierre tombale) avec résurrection.
    pub deleted: Reg<bool>,
    /// Placement (entités du canevas).
    pub placement: Option<PlacementState>,
    /// Temps sur l'horloge audio de la note à la création (`audio_time`, sinon `client_time`).
    pub audio_time: i64,
    /// `client_time` de l'op de création (ordre Z implicite).
    pub created_at: i64,
    /// Contenu.
    pub body: EntityBody,
}

impl Entity {
    /// Vrai si l'entité est visible (non supprimée).
    pub fn is_live(&self) -> bool {
        !self.deleted.value
    }

    /// Page de l'entité.
    pub fn page(&self) -> Option<PageId> {
        self.placement.as_ref().map(|p| p.page.value)
    }

    /// Ordre Z effectif : valeur explicite, sinon `client_time` de la création.
    pub fn z(&self) -> i64 {
        let explicit = match (&self.placement, &self.body) {
            (Some(p), _) => p.z.value,
            (None, EntityBody::Recording(r)) => r.z.value,
            _ => None,
        };
        explicit.unwrap_or(self.created_at)
    }
}
