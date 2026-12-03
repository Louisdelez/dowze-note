//! Opérations du journal.
//!
//! Une [`Op`] porte un identifiant de Lamport, un numéro de séquence dense par site (pour des
//! vecteurs de version exacts), les horodatages client / serveur / audio et une charge utile
//! [`Payload`]. Les charges couvrent les 36 types d'op de `docs/specs/format-ntb.fbs`
//! ([`Payload::ntb_kind`] ; table de correspondance dans le README du crate).

use serde::{Deserialize, Serialize};

use crate::entities::*;
use crate::ids::{AssetHash, AxisId, CharId, EntityId, ItemId, OpId, PageId, SiteId};
use crate::text::{Boundary, CharStylePatch, ParagraphStylePatch};
use crate::values::*;

/// Champ de texte du **corps de la note** (`TextField` absent dans `.ntb`).
pub const BODY_TEXT: EntityId = OpId::ZERO;

/// Interaction transitoire (glisser en cours, aperçu) : l'op n'est pas persistée et expire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transient {
    /// Interaction à laquelle l'op appartient.
    pub interaction: OpId,
    /// Expiration après la dernière op de l'interaction (ms).
    pub timeout_ms: Option<u32>,
}

/// Opération du journal.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Op {
    /// Identifiant de Lamport.
    pub id: OpId,
    /// Rang dense de l'op parmi celles de son site (1, 2, 3…). `0` pour une op transitoire.
    pub seq: u32,
    /// Horodatage client (ms epoch).
    pub client_time: i64,
    /// Horodatage serveur (ms epoch), fixé à l'acquittement.
    pub server_time: Option<i64>,
    /// Horloge audio de la note (ms epoch Unix, même horloge que `StartTime`/`EndTime` des
    /// enregistrements, cf. `format-ntb.md` §6.12), pour la relecture synchronisée.
    pub audio_time: Option<i64>,
    /// Interaction transitoire.
    pub transient: Option<Transient>,
    /// Charge utile.
    pub payload: Payload,
}

impl Op {
    /// Site émetteur.
    pub fn site(&self) -> SiteId {
        self.id.site
    }

    /// Horodatage de référence pour l'historique : serveur si connu, sinon client.
    pub fn time(&self) -> i64 {
        self.server_time.unwrap_or(self.client_time)
    }

    /// Temps sur l'horloge audio de la note (ms) : `audio_time`, sinon `client_time`.
    pub fn audio_clock(&self) -> i64 {
        self.audio_time.unwrap_or(self.client_time)
    }

    /// Vrai si l'op est transitoire (présence, aperçu) et ne doit pas être persistée.
    pub fn is_transient(&self) -> bool {
        self.transient.is_some() || self.payload.is_transient()
    }
}

/// Modification de placement d'une entité (lot `ModifyPlacements`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlacementChange {
    /// Entité.
    pub target: EntityId,
    /// Champs modifiés.
    pub patch: PlacementPatch,
}

/// Cible d'une suppression / résurrection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DeleteTarget {
    /// Entité du canevas.
    Entity(EntityId),
    /// Page.
    Page(PageId),
    /// Ligne ou colonne de tableau.
    TableAxis {
        /// Bloc tableau.
        table: EntityId,
        /// Axe.
        axis: Axis,
        /// Ligne ou colonne.
        id: AxisId,
    },
    /// Marque de style d'un champ de texte.
    Mark {
        /// Champ.
        field: EntityId,
        /// Marque (op créatrice).
        mark: OpId,
    },
}

/// Destination d'un déplacement dans une séquence.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MoveTarget {
    /// Après cet emplacement (`None` = au début), dans de nouveaux emplacements `(op, i)`.
    After(Option<ItemId>),
    /// Retour de chaque élément dans un de ses emplacements existants (même ordre que les
    /// éléments) ; utilisé par l'annulation.
    Restore(Vec<ItemId>),
}

/// Valeur d'un champ de formulaire PDF.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PdfFieldChange {
    /// PDF.
    pub asset: AssetHash,
    /// Nom du champ.
    pub key: String,
    /// Valeur (`None` = valeur d'origine du PDF).
    pub value: Option<PdfFieldValue>,
}

/// Présence d'un pair (curseur, sélection, outil).
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct PresenceInfo {
    /// Page du curseur.
    pub page: Option<PageId>,
    /// Position du curseur.
    pub cursor: Option<Point>,
    /// Entités sélectionnées.
    pub selection: Vec<EntityId>,
    /// Outil.
    pub tool: PeerTool,
    /// Sélection de texte `(champ, ancre, focus)`.
    pub text_selection: Option<(EntityId, Boundary, Boundary)>,
    /// Enregistrement audio en cours.
    pub recording: bool,
}

/// Charge utile d'une op. Les numéros sont ceux du type `.ntb` correspondant
/// ([`Payload::ntb_kind`]) ; `InsertChar`/`InsertString` et `RemoveChar`/`RemoveChars` sont
/// fusionnés, `MoveText` est une extension.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Payload {
    /// 1. Modifie les métadonnées de la note.
    SetMetadata(Box<MetadataPatch>),
    /// 2. Le serveur confirme qu'un asset est stocké (site serveur).
    AssetPersisted {
        /// Asset.
        hash: AssetHash,
    },
    /// 3. Crée `count` pages `(op, 0..count)` après la page `after`.
    CreatePages {
        /// Emplacement d'ancrage (`None` = début).
        after: Option<PageId>,
        /// Nombre de pages.
        count: u32,
        /// Propriétés initiales.
        props: Box<PageProps>,
    },
    /// 4. Modifie des pages : fond, signet et déplacement facultatif (trieur de pages ; les
    ///    pages déplacées restent contiguës, dans l'ordre de la liste).
    ModifyPages {
        /// Pages.
        pages: Vec<PageId>,
        /// Champs.
        patch: Box<PagePatch>,
        /// Déplacement (`MoveTo` de `.ntb`).
        move_to: Option<MoveTarget>,
    },
    /// 5. Crée un enregistrement audio.
    CreateRecording(Box<RecordingProps>),
    /// 6. Modifie un enregistrement (nom, segmentation…).
    ModifyRecording {
        /// Enregistrement.
        recording: EntityId,
        /// Champs.
        patch: Box<RecordingPatch>,
    },
    /// 7–8. Insère du texte (un ou plusieurs caractères `(op, i)`) après un emplacement.
    InsertText {
        /// Champ : entité propriétaire (bloc texte, cellule, connecteur…) ou [`BODY_TEXT`].
        field: EntityId,
        /// Emplacement d'ancrage (`None` = début).
        after: Option<CharId>,
        /// Texte.
        text: String,
    },
    /// 9–10. Supprime des caractères.
    RemoveText {
        /// Champ.
        field: EntityId,
        /// Caractères.
        chars: Vec<CharId>,
    },
    /// 11. Ressuscite des caractères.
    ReviveText {
        /// Champ.
        field: EntityId,
        /// Caractères.
        chars: Vec<CharId>,
    },
    /// Extension Dowze Note (sans équivalent `.ntb`) : déplace des caractères (de façon contiguë).
    MoveText {
        /// Champ.
        field: EntityId,
        /// Caractères, dans l'ordre voulu.
        chars: Vec<CharId>,
        /// Destination.
        to: MoveTarget,
    },
    /// 12. Applique des attributs de caractère sur une plage (marque `op`).
    SetCharStyle {
        /// Champ.
        field: EntityId,
        /// Début.
        start: Boundary,
        /// Fin.
        end: Boundary,
        /// Attributs.
        style: Box<CharStylePatch>,
    },
    /// 13. Applique des attributs de paragraphe (marque `op`) aux paragraphes dont la clé
    ///     (saut de ligne qui les précède) est dans `[start, end)`.
    SetParagraphStyle {
        /// Champ.
        field: EntityId,
        /// Saut de ligne qui ouvre la plage (`None` = premier paragraphe).
        start: Option<CharId>,
        /// Saut de ligne qui ferme la plage, exclu (`None` = fin du texte).
        end: Option<CharId>,
        /// Attributs.
        style: Box<ParagraphStylePatch>,
    },
    /// 14. Efface les styles (de caractère ou de paragraphe) sur une plage.
    ClearStyle {
        /// Champ.
        field: EntityId,
        /// Début.
        start: Boundary,
        /// Fin.
        end: Boundary,
        /// Styles de paragraphe plutôt que de caractère.
        paragraph: bool,
    },
    /// 15. Crée un trait.
    CreateInk {
        /// Placement.
        placement: PlacementProps,
        /// Propriétés.
        props: Box<InkProps>,
    },
    /// 16. Ajoute des éléments de chemin à un trait en cours (diffusion en direct).
    AppendInkPath {
        /// Trait.
        ink: EntityId,
        /// Éléments confirmés (encodés).
        elements: Vec<u8>,
        /// Éléments estimés (prédits, remplacés par le lot suivant).
        estimated: Vec<u8>,
    },
    /// 17. Modifie des traits.
    ModifyInks {
        /// Traits.
        inks: Vec<EntityId>,
        /// Placement.
        placement: Box<PlacementPatch>,
        /// Champs.
        patch: Box<InkPatch>,
    },
    /// 18. Crée une forme.
    CreateShape {
        /// Placement.
        placement: PlacementProps,
        /// Propriétés.
        props: Box<ShapeProps>,
    },
    /// 19. Modifie des formes.
    ModifyShapes {
        /// Formes.
        shapes: Vec<EntityId>,
        /// Placement.
        placement: Box<PlacementPatch>,
        /// Champs.
        patch: Box<ShapePatch>,
    },
    /// 20. Crée un groupe.
    CreateGroup(GroupProps),
    /// 21. Modifie un groupe.
    ModifyGroup {
        /// Groupe.
        group: EntityId,
        /// Champs.
        patch: GroupPatch,
    },
    /// 22. Crée un bloc (avec son tableau initial pour un bloc tableau).
    CreateBlock {
        /// Placement.
        placement: PlacementProps,
        /// Propriétés.
        props: Box<BlockProps>,
        /// Tableau initial (lignes `(op, i)`, colonnes `(op, j)`).
        table: Option<Box<TableInit>>,
    },
    /// 23. Modifie des blocs.
    ModifyBlocks {
        /// Blocs.
        blocks: Vec<EntityId>,
        /// Placement.
        placement: Box<PlacementPatch>,
        /// Champs.
        patch: Box<BlockPatch>,
    },
    /// 24. Modifie le placement (page, position, rotation, échelle, ordre Z) d'un lot d'entités.
    ModifyPlacements(Vec<PlacementChange>),
    /// 25. Supprime et/ou ressuscite des entités, pages, axes de tableau ou marques.
    SetDeleted {
        /// Cibles à supprimer.
        delete: Vec<DeleteTarget>,
        /// Cibles à ressusciter.
        revive: Vec<DeleteTarget>,
    },
    /// 26. Fin d'une interaction transitoire.
    EndTransient {
        /// Interaction.
        interaction: OpId,
        /// Op persistée qui la remplace.
        replaced_by: Option<OpId>,
    },
    /// 27. Valeur d'un champ de formulaire PDF.
    SetPdfField(Box<PdfFieldChange>),
    /// 28. Coche ou décoche la case d'un paragraphe.
    SetCheckbox {
        /// Champ.
        field: EntityId,
        /// Saut de ligne qui précède le paragraphe (`None` = premier paragraphe).
        paragraph: Option<CharId>,
        /// État.
        checked: bool,
    },
    /// 29. Présence d'un pair (transitoire).
    Presence(Box<PresenceInfo>),
    /// 30. Crée un commentaire.
    CreateComment(Box<CommentProps>),
    /// 31. Modifie un commentaire (texte, ancre, résolution).
    ModifyComment {
        /// Commentaire.
        comment: EntityId,
        /// Champs.
        patch: Box<CommentPatch>,
    },
    /// 32. Crée un connecteur.
    CreateConnector {
        /// Placement.
        placement: PlacementProps,
        /// Propriétés.
        props: Box<ConnectorProps>,
    },
    /// 33. Modifie des connecteurs.
    ModifyConnectors {
        /// Connecteurs.
        connectors: Vec<EntityId>,
        /// Placement.
        placement: Box<PlacementPatch>,
        /// Champs.
        patch: Box<ConnectorPatch>,
    },
    /// 34. Modifie un tableau (tailles des axes, ligne d'en-tête).
    ModifyTable {
        /// Bloc tableau.
        table: EntityId,
        /// Largeurs de colonnes.
        column_widths: Vec<(AxisId, f32)>,
        /// Hauteurs de lignes.
        row_heights: Vec<(AxisId, f32)>,
        /// Ligne d'en-tête.
        header_row: Option<bool>,
    },
    /// 35. Crée une cellule de tableau (porteuse d'un champ de texte).
    CreateTableCell(TableCell),
    /// Op locale refusée définitivement par le serveur et neutralisée : sans effet, elle garde
    /// sa place (rang `seq`) dans le journal pour que la suite des ops du site reste continue.
    /// Jamais exportée en `.ntb`.
    Neutralized,
    /// 36. Insère `count` lignes ou colonnes `(op, 0..count)` après `after`.
    InsertTableAxis {
        /// Bloc tableau.
        table: EntityId,
        /// Axe.
        axis: Axis,
        /// Emplacement d'ancrage (`None` = début).
        after: Option<AxisId>,
        /// Nombre.
        count: u32,
        /// Tailles (sinon 0 → taille par défaut du rendu).
        sizes: Vec<f32>,
    },
    /// Extension Dowze Note : paquets et cartes d'étude ([`crate::study`]). Jamais exportée en `.ntb`.
    Study(Box<crate::study::StudyOp>),
    /// Extension Dowze Note : crée un graphe de fonctions (écran 37). Sans équivalent `.ntb` : conservé
    /// dans une entrée d'extension de l'archive (`nb-ntb`).
    CreateGraph {
        /// Placement.
        placement: PlacementProps,
        /// Paramètres.
        props: Box<GraphProps>,
    },
    /// Extension Dowze Note : modifie des graphes (paramètres, cadre, placement).
    ModifyGraphs {
        /// Graphes.
        graphs: Vec<EntityId>,
        /// Placement.
        placement: Box<PlacementPatch>,
        /// Champs.
        patch: Box<GraphPatch>,
    },
}

/// Discriminant stable d'une charge utile (1..=35, propre à Dowze Note ; voir
/// [`Payload::ntb_kind`] pour le discriminant `.ntb`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(u8)]
#[allow(missing_docs)]
pub enum PayloadKind {
    SetMetadata = 1,
    AssetPersisted,
    CreatePages,
    ModifyPages,
    CreateRecording,
    ModifyRecording,
    InsertText,
    RemoveText,
    ReviveText,
    MoveText,
    SetCharStyle,
    SetParagraphStyle,
    ClearStyle,
    CreateInk,
    AppendInkPath,
    ModifyInks,
    CreateShape,
    ModifyShapes,
    CreateGroup,
    ModifyGroup,
    CreateBlock,
    ModifyBlocks,
    ModifyPlacements,
    SetDeleted,
    EndTransient,
    SetPdfField,
    SetCheckbox,
    Presence,
    CreateComment,
    ModifyComment,
    CreateConnector,
    ModifyConnectors,
    ModifyTable,
    CreateTableCell,
    InsertTableAxis,
    Neutralized,
    Study,
    CreateGraph,
    ModifyGraphs,
}

impl Payload {
    /// Discriminant.
    pub fn kind(&self) -> PayloadKind {
        use PayloadKind as K;
        match self {
            Payload::SetMetadata(_) => K::SetMetadata,
            Payload::AssetPersisted { .. } => K::AssetPersisted,
            Payload::CreatePages { .. } => K::CreatePages,
            Payload::ModifyPages { .. } => K::ModifyPages,
            Payload::CreateRecording(_) => K::CreateRecording,
            Payload::ModifyRecording { .. } => K::ModifyRecording,
            Payload::InsertText { .. } => K::InsertText,
            Payload::RemoveText { .. } => K::RemoveText,
            Payload::ReviveText { .. } => K::ReviveText,
            Payload::MoveText { .. } => K::MoveText,
            Payload::SetCharStyle { .. } => K::SetCharStyle,
            Payload::SetParagraphStyle { .. } => K::SetParagraphStyle,
            Payload::ClearStyle { .. } => K::ClearStyle,
            Payload::CreateInk { .. } => K::CreateInk,
            Payload::AppendInkPath { .. } => K::AppendInkPath,
            Payload::ModifyInks { .. } => K::ModifyInks,
            Payload::CreateShape { .. } => K::CreateShape,
            Payload::ModifyShapes { .. } => K::ModifyShapes,
            Payload::CreateGroup(_) => K::CreateGroup,
            Payload::ModifyGroup { .. } => K::ModifyGroup,
            Payload::CreateBlock { .. } => K::CreateBlock,
            Payload::ModifyBlocks { .. } => K::ModifyBlocks,
            Payload::ModifyPlacements(_) => K::ModifyPlacements,
            Payload::SetDeleted { .. } => K::SetDeleted,
            Payload::EndTransient { .. } => K::EndTransient,
            Payload::SetPdfField(_) => K::SetPdfField,
            Payload::SetCheckbox { .. } => K::SetCheckbox,
            Payload::Presence(_) => K::Presence,
            Payload::CreateComment(_) => K::CreateComment,
            Payload::ModifyComment { .. } => K::ModifyComment,
            Payload::CreateConnector { .. } => K::CreateConnector,
            Payload::ModifyConnectors { .. } => K::ModifyConnectors,
            Payload::ModifyTable { .. } => K::ModifyTable,
            Payload::CreateTableCell(_) => K::CreateTableCell,
            Payload::InsertTableAxis { .. } => K::InsertTableAxis,
            Payload::Neutralized => K::Neutralized,
            Payload::Study(_) => K::Study,
            Payload::CreateGraph { .. } => K::CreateGraph,
            Payload::ModifyGraphs { .. } => K::ModifyGraphs,
        }
    }

    /// Discriminant du type d'op `.ntb` correspondant (`format-ntb.fbs`, union `Payload`), ou
    /// `None` pour une extension de Dowze Note sans équivalent (déplacement de texte, suppression de
    /// marque seule) que le convertisseur `.ntb` doit réécrire.
    pub fn ntb_kind(&self) -> Option<u8> {
        Some(match self {
            Payload::SetMetadata(_) => 1,
            Payload::AssetPersisted { .. } => 2,
            Payload::CreatePages { .. } => 3,
            Payload::ModifyPages { .. } => 4,
            Payload::CreateRecording(_) => 5,
            Payload::ModifyRecording { .. } => 6,
            Payload::InsertText { text, .. } => {
                if text.chars().count() == 1 {
                    7
                } else {
                    8
                }
            }
            Payload::RemoveText { chars, .. } => {
                if chars.len() == 1 {
                    9
                } else {
                    10
                }
            }
            Payload::ReviveText { .. } => 11,
            Payload::MoveText { .. } | Payload::Neutralized | Payload::Study(_) | Payload::CreateGraph { .. } | Payload::ModifyGraphs { .. } => return None,
            Payload::SetCharStyle { .. } => 12,
            Payload::SetParagraphStyle { .. } => 13,
            Payload::ClearStyle { .. } => 14,
            Payload::CreateInk { .. } => 15,
            Payload::AppendInkPath { .. } => 16,
            Payload::ModifyInks { .. } => 17,
            Payload::CreateShape { .. } => 18,
            Payload::ModifyShapes { .. } => 19,
            Payload::CreateGroup(_) => 20,
            Payload::ModifyGroup { .. } => 21,
            Payload::CreateBlock { .. } => 22,
            Payload::ModifyBlocks { .. } => 23,
            Payload::ModifyPlacements(_) => 24,
            Payload::SetDeleted { delete, revive } => {
                if delete.iter().chain(revive).any(|t| matches!(t, DeleteTarget::Mark { .. })) {
                    return None;
                }
                25
            }
            Payload::EndTransient { .. } => 26,
            Payload::SetPdfField(_) => 27,
            Payload::SetCheckbox { .. } => 28,
            Payload::Presence(_) => 29,
            Payload::CreateComment(_) => 30,
            Payload::ModifyComment { .. } => 31,
            Payload::CreateConnector { .. } => 32,
            Payload::ModifyConnectors { .. } => 33,
            Payload::ModifyTable { .. } => 34,
            Payload::CreateTableCell(_) => 35,
            Payload::InsertTableAxis { .. } => 36,
        })
    }

    /// Assets référencés par cette op (images, PDF de fond, enregistrements, images de cartes),
    /// avec leurs métadonnées quand l'op les porte : à téléverser après un commit local, à
    /// télécharger après la réception d'une op distante. Les empreintes nulles sont ignorées.
    pub fn assets(&self) -> Vec<crate::values::AssetMeta> {
        use crate::values::{AssetMeta, PageBackground};
        let mut out: Vec<AssetMeta> = Vec::new();
        let bg = |b: &PageBackground, out: &mut Vec<AssetMeta>| out.extend(b.pdf.as_ref().map(|p| p.meta.clone()));
        let hash_only = |h: AssetHash| AssetMeta { hash: h, ..Default::default() };
        match self {
            Payload::SetMetadata(m) => {
                if let Some(b) = &m.page_background {
                    bg(b, &mut out);
                }
            }
            Payload::AssetPersisted { hash } => out.push(hash_only(*hash)),
            Payload::CreatePages { props, .. } => bg(&props.background, &mut out),
            Payload::ModifyPages { patch, .. } => {
                if let Some(b) = &patch.background {
                    bg(b, &mut out);
                }
            }
            Payload::CreateRecording(r) => out.push(r.asset.clone()),
            Payload::ModifyRecording { patch, .. } => out.extend(patch.asset.clone()),
            Payload::CreateBlock { props, .. } => out.extend(props.image.as_ref().map(|i| i.meta.clone())),
            Payload::ModifyBlocks { patch, .. } => out.extend(patch.image.clone().flatten().map(|i| i.meta)),
            Payload::Study(s) => {
                let faces: Vec<&crate::study::CardFace> = match &**s {
                    crate::study::StudyOp::CreateCard(c) => vec![&c.front, &c.back],
                    crate::study::StudyOp::ModifyCard { patch, .. } => patch.front.iter().chain(patch.back.iter()).collect(),
                    _ => Vec::new(),
                };
                out.extend(faces.into_iter().filter_map(|f| f.image).map(hash_only));
            }
            _ => {}
        }
        out.retain(|m| m.hash != AssetHash::default());
        out.sort_by_key(|m| m.hash);
        out.dedup_by_key(|m| m.hash);
        out
    }

    /// Vrai pour les charges toujours transitoires (présence, fin d'interaction).
    pub fn is_transient(&self) -> bool {
        matches!(self, Payload::Presence(_) | Payload::EndTransient { .. })
    }

    /// Ops dont celle-ci dépend causalement : toute référence à une entité, une page, un
    /// caractère, un axe ou une marque nomme l'op qui l'a créé. Une op n'est appliquée que
    /// lorsque toutes ses dépendances l'ont été (livraison hors ordre).
    pub fn dependencies(&self, out: &mut Vec<OpId>) {
        fn b(out: &mut Vec<OpId>, x: &Boundary) {
            if let Some(c) = x.char_id() {
                out.push(c.op);
            }
        }
        fn endpoint(out: &mut Vec<OpId>, e: &Endpoint) {
            match e {
                Endpoint::Attached { entity, .. } | Endpoint::Fractional { entity, .. } => out.push(*entity),
                Endpoint::Free { page, .. } => out.push(page.op),
            }
        }
        fn anchor(out: &mut Vec<OpId>, a: &CommentAnchor) {
            match a {
                CommentAnchor::Canvas { page, .. } => out.push(page.op),
                CommentAnchor::Text { field, anchor, focus } => {
                    out.push(*field);
                    out.push(anchor.op);
                    out.push(focus.op);
                }
                CommentAnchor::Entities(es) => out.extend(es.iter().copied()),
                CommentAnchor::Reply(c) => out.push(*c),
            }
        }
        fn placement(out: &mut Vec<OpId>, p: &PlacementPatch) {
            if let Some(page) = &p.page {
                out.push(page.op);
            }
        }
        fn move_target(out: &mut Vec<OpId>, t: &MoveTarget) {
            match t {
                MoveTarget::After(a) => out.extend(a.map(|i| i.op)),
                MoveTarget::Restore(slots) => out.extend(slots.iter().map(|s| s.op)),
            }
        }
        match self {
            Payload::SetMetadata(p) => {
                if let Some(Some(page)) = &p.cover_page {
                    out.push(page.op);
                }
            }
            Payload::AssetPersisted { .. }
            | Payload::EndTransient { .. }
            | Payload::SetPdfField(_)
            | Payload::Neutralized => {}
            Payload::Study(s) => s.dependencies(out),
            Payload::CreatePages { after, .. } => out.extend(after.map(|a| a.op)),
            Payload::ModifyPages { pages, move_to, .. } => {
                out.extend(pages.iter().map(|p| p.op));
                if let Some(t) = move_to {
                    move_target(out, t);
                }
            }
            Payload::CreateRecording(_) => {}
            Payload::ModifyRecording { recording, .. } => out.push(*recording),
            Payload::InsertText { field, after, .. } => {
                out.push(*field);
                out.extend(after.map(|a| a.op));
            }
            Payload::RemoveText { field, chars } | Payload::ReviveText { field, chars } => {
                out.push(*field);
                out.extend(chars.iter().map(|c| c.op));
            }
            Payload::MoveText { field, chars, to } => {
                out.push(*field);
                out.extend(chars.iter().map(|c| c.op));
                move_target(out, to);
            }
            Payload::SetCharStyle { field, start, end, .. } | Payload::ClearStyle { field, start, end, .. } => {
                out.push(*field);
                b(out, start);
                b(out, end);
            }
            Payload::SetParagraphStyle { field, start, end, .. } => {
                out.push(*field);
                out.extend(start.iter().chain(end.iter()).map(|c| c.op));
            }
            Payload::CreateInk { placement: p, .. }
            | Payload::CreateShape { placement: p, .. }
            | Payload::CreateBlock { placement: p, .. }
            | Payload::CreateGraph { placement: p, .. } => out.push(p.page.op),
            Payload::CreateConnector { placement: p, props } => {
                out.push(p.page.op);
                endpoint(out, &props.start);
                endpoint(out, &props.end);
            }
            Payload::AppendInkPath { ink, .. } => out.push(*ink),
            Payload::ModifyInks { inks: ids, placement: p, .. }
            | Payload::ModifyShapes { shapes: ids, placement: p, .. }
            | Payload::ModifyBlocks { blocks: ids, placement: p, .. }
            | Payload::ModifyGraphs { graphs: ids, placement: p, .. } => {
                out.extend(ids.iter().copied());
                placement(out, p);
            }
            Payload::ModifyConnectors { connectors, placement: p, patch } => {
                out.extend(connectors.iter().copied());
                placement(out, p);
                if let Some(e) = &patch.start {
                    endpoint(out, e);
                }
                if let Some(e) = &patch.end {
                    endpoint(out, e);
                }
            }
            Payload::CreateGroup(g) => out.extend(g.members.iter().copied()),
            Payload::ModifyGroup { group, patch } => {
                out.push(*group);
                if let Some(m) = &patch.members {
                    out.extend(m.iter().copied());
                }
            }
            Payload::ModifyPlacements(changes) => {
                for c in changes {
                    out.push(c.target);
                    placement(out, &c.patch);
                }
            }
            Payload::SetDeleted { delete, revive } => {
                for t in delete.iter().chain(revive) {
                    match t {
                        DeleteTarget::Entity(e) => out.push(*e),
                        DeleteTarget::Page(p) => out.push(p.op),
                        DeleteTarget::TableAxis { table, id, .. } => {
                            out.push(*table);
                            out.push(id.op);
                        }
                        DeleteTarget::Mark { field, mark } => {
                            out.push(*field);
                            out.push(*mark);
                        }
                    }
                }
            }
            Payload::SetCheckbox { field, paragraph, .. } => {
                out.push(*field);
                out.extend(paragraph.map(|p| p.op));
            }
            Payload::Presence(_) => {}
            Payload::CreateComment(c) => anchor(out, &c.anchor),
            Payload::ModifyComment { comment, patch } => {
                out.push(*comment);
                if let Some(a) = &patch.anchor {
                    anchor(out, a);
                }
            }
            Payload::ModifyTable { table, column_widths, row_heights, .. } => {
                out.push(*table);
                out.extend(column_widths.iter().chain(row_heights).map(|(a, _)| a.op));
            }
            Payload::CreateTableCell(c) => {
                out.push(c.table);
                out.push(c.row.op);
                out.push(c.column.op);
            }
            Payload::InsertTableAxis { table, after, .. } => {
                out.push(*table);
                out.extend(after.map(|a| a.op));
            }
        }
    }
}
