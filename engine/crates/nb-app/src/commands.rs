//! Couche de commandes de l'éditeur, **commune aux trois coquilles** : chaque action d'édition
//! est une [`EditCommand`] (données simples) appliquée par [`EditorController::apply`], qui
//! renvoie une [`EditReply`]. `AppCore::dispatch(Command::Edit { handle, cmd })` passe par le
//! même chemin ; la coquille de bureau appelle `apply` directement sur ses panneaux.
//!
//! Conventions :
//! * coordonnées `x`, `y` : pixels logiques de la vue du canevas ;
//! * identifiants d'entité : texte `"site:compteur"` ([`entity_key`], [`parse_entity_key`]) ;
//! * couleurs : `u32` `0xRRGGBBAA` ;
//! * index de page à partir de 0 ; énumérations codées en `u8` (documentées sur chaque variante).

use nb_ink::{vec2, Rect, Vec2};
use nb_model::entities::{BlockPatch, EntityBody, PlacementPatch};
use nb_model::ids::{EntityId, OpId, SiteId};
use nb_model::op::{DeleteTarget, Payload, PlacementChange};
use nb_model::values::Point;

use crate::store::LibraryStore;
use crate::toolbox::{Dock, EraserMode, SelectMode, ShapeKind, StrokeKind, TapResult, ToolKind};
use crate::types::{Color, Insets, Layout, PageSize, PaperKind, PointerEvent};
use crate::EditorController;

/// Identifiant d'entité en texte : `"site:compteur"`.
pub fn entity_key(id: EntityId) -> String {
    format!("{}:{}", id.site.0, id.counter)
}

/// Lit un identifiant `"site:compteur"`.
pub fn parse_entity_key(s: &str) -> Option<EntityId> {
    let (a, b) = s.split_once(':')?;
    Some(OpId::new(SiteId(a.parse().ok()?), b.parse().ok()?))
}

/// Type d'outil par son nom (`"pen"`, `"pencil"`, `"highlighter"`, `"calligraphy"`, `"eraser"`,
/// `"lasso"`, `"shapes"`, `"text"`, `"insert"`, `"hand"`, `"zoom"`, `"tape"`, `"ruler"`,
/// `"laser"`, `"comment"`, `"record"`).
pub fn tool_kind(name: &str) -> Option<ToolKind> {
    Some(match name {
        "pen" => ToolKind::Pen,
        "pencil" => ToolKind::Pencil,
        "highlighter" => ToolKind::Highlighter,
        "calligraphy" => ToolKind::Calligraphy,
        "eraser" => ToolKind::Eraser,
        "lasso" => ToolKind::Lasso,
        "shapes" => ToolKind::Shapes,
        "text" => ToolKind::Text,
        "insert" => ToolKind::Insert,
        "hand" => ToolKind::Hand,
        "zoom" => ToolKind::ZoomView,
        "tape" => ToolKind::Tape,
        "ruler" => ToolKind::Ruler,
        "laser" => ToolKind::Laser,
        "comment" => ToolKind::Comment,
        "record" => ToolKind::Record,
        _ => return None,
    })
}

/// Cible d'une conversion de la sélection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertTarget {
    /// Écriture manuscrite → zone de texte.
    Text,
    /// Écriture mathématique → formule LaTeX.
    Latex,
    /// Expression ou tableau de valeurs → graphe tracé.
    Graph,
}

/// Commande d'édition (données simples).
#[derive(Clone, Debug, PartialEq)]
pub enum EditCommand {
    // --- Entrées et vue.
    /// Événement de pointeur complet ; réponse `Effect`.
    Pointer { event: PointerEvent },
    Resize { width: f32, height: f32 },
    SetInsets { top: f32, right: f32, bottom: f32, left: f32 },
    UpdateEstimated { estimation: u32, pressure: Option<f32>, altitude: Option<f32>, azimuth: Option<f32> },
    ZoomSet { percent: f32 },
    ZoomStep { dir: i32 },
    ZoomReset,
    /// Zoom continu (pincement) autour d'un point de la vue.
    ZoomBy { factor: f32, x: f32, y: f32 },
    Scroll { dx: f32, dy: f32 },
    Undo,
    Redo,
    // --- Sélection.
    SelectAll,
    ClearSelection,
    Cut,
    Copy,
    /// Coller ; `at` : centre de la copie (vue), sinon décalée de 20 pt.
    Paste { at: Option<(f32, f32)> },
    Duplicate,
    Delete,
    Recolor { rgba: u32 },
    /// Épaisseur (pt) et/ou trait (`stroke` : 0 pression, 1 fixe, 2 tirets, 3 points).
    Restyle { width: Option<f32>, stroke: Option<u8> },
    Group,
    Ungroup,
    /// Ordre : 0 premier plan, 1 avancer, 2 reculer, 3 arrière-plan.
    ZOrder { op: u8 },
    /// Verrouille la sélection (plus sélectionnable ni effaçable).
    Lock,
    /// Déverrouille tout ce qui est verrouillé sur la page courante ; réponse `Index` (nombre).
    UnlockPage,
    // --- Images.
    /// Insère une image ; `at` : centre (vue), sinon centre de la vue. Réponse `Created`.
    InsertImage { bytes: Vec<u8>, name: String, at: Option<(f32, f32)> },
    /// Rognage de l'image sélectionnée (une seule image).
    BeginCrop,
    CommitCrop,
    CancelCrop,
    /// Image entière (sans rognage), à la même place.
    ResetCrop,
    RotateImage { clockwise: bool },
    FlipImage { horizontal: bool },
    /// Convertit la sélection (écriture → texte, → LaTeX, → graphe tracé). Fonction `recognize` ;
    /// sans elle, répond « fonction non disponible ».
    ConvertSelection { target: ConvertTarget },
    /// Graphe (fonction `plot`) : « Placer » un nouveau graphe. `page` + `origin` (pt de page) :
    /// place proposée par [`EditCommand::GraphFromSelection`] ; sinon centre de la vue.
    #[cfg(feature = "plot")]
    InsertGraph { spec: nb_plot::GraphSpec, page: Option<u32>, origin: Option<(f32, f32)> },
    /// « Placer » après « Modifier » (`id` : `site:compteur`).
    #[cfg(feature = "plot")]
    UpdateGraph { id: String, spec: nb_plot::GraphSpec },
    /// Paramètres d'un graphe placé (`None` : le graphe sélectionné) → `EditReply::Graph`.
    #[cfg(feature = "plot")]
    GraphOf { id: Option<String> },
    /// Aperçu et validation dans l'éditeur de graphe (rien n'est modifié) → `EditReply::Graph`.
    #[cfg(feature = "plot")]
    PreviewGraph { spec: nb_plot::GraphSpec },
    /// « Convertir → Graphique » : paramètres lus dans l'écriture sélectionnée et place
    /// proposée, pour préremplir l'éditeur (fonction `recognize`) → `EditReply::Graph`.
    #[cfg(feature = "plot")]
    GraphFromSelection,
    /// Quart de tour du graphe sélectionné.
    #[cfg(feature = "plot")]
    RotateGraph { clockwise: bool },
    // --- Pages.
    GoToPage { index: u32 },
    PageStep { dir: i32 },
    /// Ajoute une page après `after` (défaut : page courante) ; réponse `Index`.
    AddPage { after: Option<u32> },
    DeletePage { index: u32 },
    DuplicatePage { index: u32 },
    MovePage { from: u32, to: u32 },
    RotatePage { index: u32, clockwise: bool },
    ToggleBookmark { index: u32 },
    /// Papier (`paper` : 0 vierge, 1 lignes, 2 quadrillage, 3 points ; `size` : 0 Letter, 1 A4,
    /// 2 Legal, 3 A5) d'une page ou de toutes (`page: None`).
    SetPaper { page: Option<u32>, paper: u8, size: u8 },
    /// 0 paginée, 1 sans pages, 2 tableau blanc.
    SetLayout { layout: u8 },
    // --- Outils.
    /// Toucher un outil de la boîte ; réponse `Tap` (0 activé, 1 plateau, 2 bascule, 3 inconnu).
    TapTool { id: u32 },
    ActivateTool { kind: String },
    ToggleRuler,
    ToggleZoomView,
    /// Couleur de l'outil visé (règle stylo / surligneur) ; recolore aussi la sélection.
    SetColor { rgba: u32 },
    /// Cran d'épaisseur 0…13.
    SetWidthStep { step: u32 },
    /// 0 pression, 1 fixe, 2 tirets, 3 points.
    SetStroke { kind: u8 },
    /// Niveau 0…3.
    SetStabilization { level: u8 },
    /// `mode` : 0 trait entier, 1 partielle ; `size` : index 0…11.
    SetEraser { mode: u8, size: u8 },
    /// 0 lasso libre, 1 rectangle.
    SetSelectMode { mode: u8 },
    /// `kind` : index du plateau des formes 0…7 ; côtés du polygone 5…8 ; remplissage.
    SetShape { kind: u8, sides: u8, fill: bool },
    AddPreset,
    ApplyPreset { index: u32 },
    RemovePreset { index: u32 },
    /// 0 haut, 1 bas, 2 gauche, 3 droite, 4 libre en (`x`, `y`).
    SetDock { dock: u8, x: f32, y: f32 },
    CustomiseBegin,
    CustomiseMove { from: u32, to: u32 },
    CustomiseDuplicate { index: u32 },
    CustomiseHide { index: u32 },
    CustomiseUnhide { index: u32 },
    /// `keep` : OK (vrai) ou Annuler.
    CustomiseDone { keep: bool },
    // --- Texte.
    SetText { id: String, text: String },
    TextFocus { id: String },
    TextDone { id: String },
    /// Mise en forme de `start..end` (caractères ; vide = toute la zone) ; `op` : 0 gras,
    /// 1 italique, 2 souligné, 3 barré, 4 puces, 5 numéros, 6 cases, 7 taille (`value`),
    /// 8 couleur (`rgba`), 9 commande « / » (`value` = index).
    FormatText { id: String, start: u32, end: u32, op: u8, value: f32, rgba: u32 },
    // --- Édition dans le canevas (session `nb-text`, fonction `text`). Le champ est ouvert par
    //     l'outil Texte (Pointer) ou par `TextFocus` ; `id` : `"site:compteur"` ou `"body"`.
    /// Touche : `"left"`, `"right"`, `"up"`, `"down"`, `"home"`, `"end"`, `"pageup"`,
    /// `"pagedown"`, `"backspace"`, `"delete"`, `"enter"`, `"tab"`, `"escape"`, ou un caractère
    /// avec ⌘ / Ctrl (raccourcis : B, I, U, K, A, C, X, V, Z…).
    TextKey { key: String, shift: bool, alt: bool, ctrl: bool, meta: bool },
    /// Texte tapé (ou validé par l'IME).
    TextInsert { text: String },
    /// Composition IME ; `cursor` : octets UTF-8 dans `text`.
    TextPreedit { text: String, cursor: Option<(u32, u32)> },
    TextCommitPreedit { text: String },
    TextCancelPreedit,
    /// Sélection en rangs de caractères.
    TextSetSelection { anchor: u32, focus: u32 },
    /// Différence du champ caché de la coquille ([`crate::ime::ime_diff`]) rejouée autour du
    /// curseur : déplacement, suppressions avant / après, insertion, déplacement.
    TextImeEdit { move_before: i32, delete_before: u32, delete_after: u32, insert: String, move_after: i32 },
    TextCopy,
    TextCut,
    /// Collage du presse-papiers du système (`html` : styles repris ; `match_style` : ⌘⇧V).
    TextPaste { plain: String, html: Option<String>, match_style: bool },
    /// Lien sur la sélection (sélection vide : `text` inséré, lié).
    TextSetLink { url: String, text: Option<String> },
    TextRemoveLink,
    /// Demande de lien (bouton) : renvoie `TextState` avec `edit_link`.
    TextLinkRequest,
    /// Lien sous un point de la vue (⌘ + clic) : `Text { open_link }`.
    LinkAt { x: f32, y: f32 },
    /// Termine l'édition en cours.
    TextEnd,
    // --- Recherche dans la note.
    Find { query: String, case_sensitive: bool, whole_word: bool },
    /// `dir` : +1 suivante, −1 précédente.
    FindStep { dir: i32 },
    ReplaceCurrent { replacement: String },
    ReplaceAll { replacement: String },
    FindClose,
    // --- Tableaux et formules.
    /// Tableau au point de la vue ou au centre.
    InsertTable { rows: u32, cols: u32, at: Option<(f32, f32)> },
    /// Sur la cellule éditée : 0 ligne dessous, 1 dessus, 2 colonne à droite, 3 à gauche,
    /// 4 supprimer la ligne, 5 la colonne, 6 basculer l'en-tête.
    TableOp { op: u8 },
    InsertMath { latex: String, at: Option<(f32, f32)> },
    SetMathLatex { id: String, latex: String },

    // --- Cartes d'étude (`study`) ; paquets et cartes : identifiants « site:compteur ».
    /// Paquets de la note (réponse `Study`).
    StudyDecks,
    /// Paquets et cartes d'un paquet.
    StudyCards { deck: String },
    StudyCreateDeck { name: String },
    StudyRenameDeck { deck: String, name: String },
    /// Paquet et cartes, une étape d'annulation.
    StudyDeleteDeck { deck: String },
    StudyAddCard { deck: String, front: String, back: String },
    StudyEditCard { card: String, front: String, back: String },
    StudySuspendCard { card: String, suspended: bool },
    StudyDeleteCard { card: String },
    /// Import TXT / CSV / `.apkg` (d'après `file_name` ; texte saisi si vide) dans un nouveau
    /// paquet ; `limit` : limite du plan (3 000 sans abonnement), `None` = illimité.
    StudyImport { deck_name: String, file_name: String, bytes: Vec<u8>, limit: Option<u32> },
    /// Export CSV (réponse `File`).
    StudyExportCsv { deck: String },
    /// Séance de révision (réponse `Study` avec `review`).
    StudyStart { deck: String },
    StudyReveal,
    /// 0 Again, 1 Hard, 2 Good, 3 Easy.
    StudyRate { rating: u8 },
    StudyEnd,

    // --- Formats (`formats`).
    /// Couche texte : 0 Markdown, 1 RTF, 2 texte brut (réponse `File`).
    ExportText { format: u8 },
    /// Images (nom, octets) en pages après la page `after` (à la fin si absent).
    ImportImagesAsPages { files: Vec<(String, Vec<u8>)>, after: Option<u32> },

    // --- Note, modèles, autocollants, image → encre, images de pages, vignettes.
    /// Titre de la note (200 caractères au plus).
    SetTitle { title: String },
    /// Titre courant (réponse `Title`).
    Title,
    /// Modèle de page (`templates::catalog`) : `size` 0 Letter, 1 A4, 2 Legal, 3 A5 ;
    /// `accent` `0xRRGGBBAA` ; `page` absent = nouvelle page à la fin, sinon fond de la page
    /// `page`. Réponse `Index` (page). Demande le service PDF (`apply_services`).
    InsertTemplate { id: String, size: u8, landscape: bool, accent: u32, page: Option<u32> },
    /// Enregistre la sélection comme autocollant (réponse `Created { id }` ; vignette ensuite par
    /// `Command::SetStickerThumbnail`).
    SaveSticker { name: String },
    /// Pose l'autocollant `id`, centré au point `at` de la vue (centre de la vue si absent).
    /// Réponse `Effect` (les entités posées deviennent la sélection).
    InsertSticker { id: String, at: Option<(f32, f32)> },
    /// Image (octets PNG / JPEG / GIF / WebP) vectorisée en traits, centrée au point `at` de la
    /// vue, plus grand côté `max_side` pt (320 si 0). Réponse `Effect`.
    InsertImageAsInk { bytes: Vec<u8>, at: Option<(f32, f32)>, max_side: f32, color: Option<u32> },
    /// Image sélectionnée → traits à sa place (l'image est retirée). Réponse `Effect`.
    ConvertImageToInk,
    /// Pages en images : `format` 0 PNG, 1 JPEG (`quality` 1…100) ; `scale` px par pt ;
    /// `pages` absentes = toutes. Réponse `Files`. Demande le service PDF.
    ExportPageImages { format: u8, quality: u8, scale: f32, pages: Option<Vec<u32>> },
    /// Vignettes à refaire (réponse `Thumbnails`) : la coquille les rend avec
    /// `CanvasView::begin_thumbnail` puis renvoie la vignette de la note par
    /// `Command::StoreThumbnail`.
    ThumbnailsDue,
}

/// Vignettes à refaire d'une note ouverte.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ThumbnailsRecord {
    /// La vignette de la note est périmée (assez d'ops depuis la dernière, ou aucune).
    pub note: bool,
    /// Pages : rang, identifiant stable (`site:compteur:rang`) et révision ; une vignette de page
    /// est à refaire quand sa révision change.
    pub pages: Vec<PageThumbKey>,
}

/// Clé de vignette d'une page.
#[derive(Clone, Debug, PartialEq)]
pub struct PageThumbKey {
    pub index: u32,
    pub page: String,
    pub revision: u64,
}

/// Résultat d'une commande de texte.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextRecord {
    pub changed: bool,
    /// À écrire dans le presse-papiers du système.
    pub clipboard_plain: Option<String>,
    pub clipboard_html: Option<String>,
    /// Lire le presse-papiers et répondre par `TextPaste`.
    pub wants_paste: bool,
    /// Lien à ouvrir.
    pub open_link: Option<String>,
    /// Popover de lien : (URL actuelle, texte sélectionné).
    pub edit_link: Option<(Option<String>, String)>,
    /// Ouvrir la barre de recherche.
    pub open_find: bool,
    /// La session est terminée.
    pub ended: bool,
    /// Recherche : occurrences, courante.
    pub find_count: u32,
    pub find_current: Option<u32>,
}

/// Effet d'une commande pour la coquille.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EffectRecord {
    pub content_changed: bool,
    /// Nouvelle zone de texte (à focaliser).
    pub new_text_box: Option<String>,
    /// Ouvrir le menu de sélection.
    pub selection_menu: bool,
    /// La sélection a changé.
    pub selection_changed: bool,
    pub selection: Vec<String>,
    /// Boîte de la sélection (vue, px logiques).
    pub selection_bounds: Option<crate::types::Rect>,
    /// Une seule image sélectionnée (rogner, pivoter, miroir).
    pub single_image: bool,
    /// Un seul graphe sélectionné (modifier, pivoter ; fonction `plot`).
    pub single_graph: bool,
    /// Rognage en cours.
    pub cropping: bool,
    /// Lien touché (⌘ + clic) : à ouvrir.
    pub open_link: Option<String>,
    /// Un champ de texte est en édition après l'événement (la coquille focalise sa source
    /// clavier / IME).
    pub text_editing: bool,
    /// Toucher d'un outil (`TapTool`) : 0 activé, 1 plateau à basculer, 2 bascule (règle,
    /// loupe, micro…), 3 inconnu.
    pub tap: Option<u8>,
}

/// Réponse d'une commande.
#[derive(Clone, Debug, PartialEq)]
pub enum EditReply {
    Ok,
    Effect(EffectRecord),
    Created { id: String },
    Index { value: i64 },
    Text(TextRecord),
    /// Cartes d'étude : paquets, cartes du paquet demandé, séance en cours.
    Study(crate::study::StudyView),
    /// Fichier produit (export).
    File(crate::formats::ExportFile),
    /// Plusieurs fichiers (images de pages).
    Files(Vec<crate::formats::ExportFile>),
    /// Titre de la note.
    Title { title: String },
    /// Vignettes à refaire.
    Thumbnails(ThumbnailsRecord),
    /// Éditeur de graphe (paramètres, aperçu, points remarquables).
    #[cfg(feature = "plot")]
    Graph(Box<crate::graph::GraphRecord>),
    Error { message: String },
}

fn err(m: impl AsRef<str>) -> EditReply {
    let m = m.as_ref();
    EditReply::Error { message: m.to_string() }
}

impl EditorController {
    /// Applique une commande (sans accès au stockage : `InsertImage` répond par une erreur ;
    /// voir [`EditorController::apply_with`]).
    pub fn apply(&mut self, cmd: EditCommand, now: f64) -> EditReply {
        self.apply_inner(cmd, now, None)
    }

    /// Applique une commande avec le stockage et le service PDF (modèles, images de pages).
    #[cfg(feature = "pdf")]
    pub fn apply_services(&mut self, cmd: EditCommand, now: f64, store: &dyn LibraryStore, pdf: &crate::pdf::PdfService) -> EditReply {
        use EditCommand as C;
        if self.read_only && !self.read_only_allows(&cmd) {
            return err(crate::i18n::t("editor-read-only"));
        }
        match cmd {
            C::InsertTemplate { id, size, landscape, accent, page } => {
                let size = match size {
                    1 => crate::types::PageSize::A4,
                    2 => crate::types::PageSize::Legal,
                    3 => crate::types::PageSize::A5,
                    _ => crate::types::PageSize::Letter,
                };
                if self.layout == Layout::Whiteboard {
                    return err(crate::i18n::t("editor-templates-whiteboard"));
                }
                let choice = crate::templates::TemplateChoice { id, size, landscape, accent: Color(accent) };
                match crate::templates::apply_template(pdf, self, store, &choice, page.map(|p| p as usize)) {
                    Ok(i) => {
                        self.go_to_page(i, now);
                        EditReply::Index { value: i as i64 }
                    }
                    Err(e) => EditReply::Error { message: e },
                }
            }
            C::ExportPageImages { format, quality, scale, pages } => {
                let fmt = if format == 1 { crate::image_export::ImageFormat::Jpeg(quality.clamp(1, 100)) } else { crate::image_export::ImageFormat::Png };
                let pages = pages.map(|v| v.into_iter().map(|p| p as usize).collect());
                match crate::image_export::export_page_images(pdf, self.note.state(), fmt, if scale > 0.0 { scale } else { 2.0 }, pages) {
                    Ok(files) => EditReply::Files(
                        files
                            .into_iter()
                            .map(|(file_name, bytes)| {
                                let mime = if format == 1 { "image/jpeg" } else { "image/png" }.to_string();
                                crate::formats::ExportFile { file_name, mime, bytes }
                            })
                            .collect(),
                    ),
                    Err(e) => EditReply::Error { message: e },
                }
            }
            other => self.apply_inner(other, now, Some(store)),
        }
    }

    /// Applique une commande avec le stockage (assets des images insérées).
    pub fn apply_with(&mut self, cmd: EditCommand, now: f64, store: &dyn LibraryStore) -> EditReply {
        self.apply_inner(cmd, now, Some(store))
    }

    /// Effet courant (sélection, rognage) sans événement.
    pub fn effect_record(&self, fx: &crate::editor::Effect, before: &[EntityId]) -> EffectRecord {
        let bounds = self.selection_bounds().map(|b| {
            let (x0, y0) = self.viewport.doc_to_screen(b.min);
            let (x1, y1) = self.viewport.doc_to_screen(b.max);
            crate::types::Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
        });
        EffectRecord {
            content_changed: fx.content_changed,
            new_text_box: fx.new_text_box.map(entity_key),
            selection_menu: fx.selection_menu,
            selection_changed: self.selection != before,
            selection: self.selection.iter().map(|i| entity_key(*i)).collect(),
            selection_bounds: bounds,
            single_image: self.selected_image().is_some(),
            single_graph: self.selected_graph_any(),
            cropping: self.crop.is_some(),
            open_link: fx.open_link.clone(),
            text_editing: self.editing_text.is_some(),
            tap: None,
        }
    }

    /// Commandes permises sur une note en lecture seule (vue, navigation, copie, révision).
    fn read_only_allows(&self, cmd: &EditCommand) -> bool {
        use crate::toolbox::ToolKind as K;
        use EditCommand as C;
        match cmd {
            C::Pointer { .. } => matches!(self.toolbox.active_kind(), K::Hand | K::Laser | K::Lasso | K::ZoomView),
            C::Resize { .. }
            | C::SetInsets { .. }
            | C::UpdateEstimated { .. }
            | C::ZoomSet { .. }
            | C::ZoomStep { .. }
            | C::ZoomReset
            | C::ZoomBy { .. }
            | C::Scroll { .. }
            | C::SelectAll
            | C::ClearSelection
            | C::Copy
            | C::GoToPage { .. }
            | C::PageStep { .. }
            | C::TapTool { .. }
            | C::ActivateTool { .. }
            | C::ToggleRuler
            | C::ToggleZoomView
            | C::SetWidthStep { .. }
            | C::SetStroke { .. }
            | C::SetStabilization { .. }
            | C::SetEraser { .. }
            | C::SetSelectMode { .. }
            | C::SetShape { .. }
            | C::SetDock { .. }
            | C::TextCopy
            | C::LinkAt { .. }
            | C::TextEnd
            | C::Find { .. }
            | C::FindStep { .. }
            | C::FindClose
            | C::StudyDecks
            | C::StudyCards { .. }
            | C::StudyExportCsv { .. }
            | C::StudyStart { .. }
            | C::StudyReveal
            | C::StudyRate { .. }
            | C::StudyEnd
            | C::ExportText { .. }
            | C::Title
            | C::ExportPageImages { .. }
            | C::ThumbnailsDue => true,
            _ => false,
        }
    }

    fn study_view(&self, store: Option<&dyn LibraryStore>, deck: Option<EntityId>) -> EditReply {
        let now = crate::now_ms();
        EditReply::Study(crate::study::StudyView {
            decks: crate::study::decks(self, store, now),
            cards: deck.map(|d| crate::study::cards(self, d)).unwrap_or_default(),
            review: crate::study::review(self, now),
        })
    }

    fn apply_inner(&mut self, cmd: EditCommand, now: f64, store: Option<&dyn LibraryStore>) -> EditReply {
        use EditCommand as C;
        if self.read_only && !self.read_only_allows(&cmd) {
            return err(crate::i18n::t("editor-read-only"));
        }
        let before = self.selection.clone();
        let fx_of = |ed: &Self, fx: crate::editor::Effect| EditReply::Effect(ed.effect_record(&fx, &before));
        match cmd {
            C::Pointer { event } => {
                let fx = self.pointer(&event, now);
                return fx_of(self, fx);
            }
            C::Resize { width, height } => self.resize(width, height),
            C::SetInsets { top, right, bottom, left } => self.set_insets(Insets { top, right, bottom, left }),
            C::UpdateEstimated { estimation, pressure, altitude, azimuth } => {
                if !self.update_estimated(estimation, pressure, altitude, azimuth) {
                    return err(crate::i18n::t("editor-sample-outside-stroke"));
                }
            }
            C::ZoomSet { percent } => self.set_zoom_percent(percent, None),
            C::ZoomStep { dir } => self.zoom_step(dir),
            C::ZoomReset => self.zoom_reset(),
            C::ZoomBy { factor, x, y } => self.zoom_by(factor, (x, y)),
            C::Scroll { dx, dy } => self.scroll_by(dx, dy, now),
            C::Undo => {
                self.crop = None;
                self.undo();
            }
            C::Redo => {
                self.crop = None;
                self.redo();
            }
            C::SelectAll => {
                self.select_all();
                return fx_of(self, crate::editor::Effect { selection_menu: !self.selection.is_empty(), ..Default::default() });
            }
            C::ClearSelection => {
                self.crop = None;
                self.clear_selection();
            }
            C::Cut => self.cut_selection(),
            C::Copy => self.copy_selection(),
            C::Paste { at } => {
                self.paste_at(at.map(|(x, y)| self.viewport.screen_to_doc(x, y)));
                return fx_of(self, crate::editor::Effect { content_changed: true, selection_menu: true, ..Default::default() });
            }
            C::Duplicate => self.duplicate_selection(),
            C::Delete => {
                self.crop = None;
                self.delete_selection();
            }
            C::Recolor { rgba } => self.restyle_selection(Color(rgba)),
            C::Restyle { width, stroke } => self.restyle_selection_style(width, stroke.map(stroke_kind)),
            C::Group => {
                if !self.group_selection() {
                    return err(crate::i18n::t("editor-select-two"));
                }
            }
            C::Ungroup => {
                if !self.ungroup_selection() {
                    return err(crate::i18n::t("editor-no-group"));
                }
            }
            C::ZOrder { op } => {
                if !self.z_order(op) {
                    return err(crate::i18n::t("editor-empty-selection"));
                }
            }
            C::Lock => {
                if !self.lock_selection() {
                    return err(crate::i18n::t("editor-empty-selection"));
                }
            }
            C::UnlockPage => return EditReply::Index { value: self.unlock_page() as i64 },
            C::InsertImage { bytes, name, at } => {
                let Some(store) = store else { return err(crate::i18n::t("editor-feature-unavailable")) };
                let at = at.map(|(x, y)| self.viewport.screen_to_doc(x, y));
                return match crate::images::insert_image_at(self, store, &bytes, &name, at, crate::images::MAX_INSERT_SIDE) {
                    Ok(id) => EditReply::Created { id: entity_key(id) },
                    Err(e) => EditReply::Error { message: e },
                };
            }
            C::BeginCrop => {
                if !self.begin_crop() {
                    return err(crate::i18n::t("editor-select-one-image"));
                }
            }
            C::CommitCrop => {
                self.commit_crop();
            }
            C::CancelCrop => {
                self.crop = None;
                self.bump_view();
            }
            C::ResetCrop => {
                if !self.reset_crop() {
                    return err(crate::i18n::t("editor-select-one-image"));
                }
            }
            C::RotateImage { clockwise } => {
                if !self.rotate_image(clockwise) {
                    return err(crate::i18n::t("editor-select-one-image"));
                }
            }
            C::FlipImage { horizontal } => {
                if !self.flip_image(horizontal) {
                    return err(crate::i18n::t("editor-select-one-image"));
                }
            }
            #[cfg(feature = "plot")]
            C::InsertGraph { spec, page, origin } => {
                let at = match (page, origin) {
                    (Some(p), Some(o)) => self.pages.get(p as usize).map(|pg| (pg.id, o)),
                    _ => None,
                };
                return match crate::graph::insert_graph(self, &spec, at) {
                    Ok(g) => EditReply::Created { id: entity_key(g.graph) },
                    Err(e) => err(e.to_string()),
                };
            }
            #[cfg(feature = "plot")]
            C::UpdateGraph { id, spec } => {
                let Some(id) = parse_entity_key(&id) else { return err(crate::i18n::t("editor-empty-selection")) };
                if let Err(e) = crate::graph::update_graph(self, id, &spec) {
                    return err(e.to_string());
                }
            }
            #[cfg(feature = "plot")]
            C::GraphOf { id } => {
                let id = match id {
                    Some(k) => parse_entity_key(&k),
                    None => crate::graph::selected_graph(self),
                };
                let Some(id) = id else { return err(crate::i18n::t("editor-empty-selection")) };
                let Some(spec) = crate::graph::graph_spec(self, id) else { return err(crate::i18n::t("editor-empty-selection")) };
                return EditReply::Graph(Box::new(crate::graph::record_of(entity_key(id), &spec)));
            }
            #[cfg(feature = "plot")]
            C::PreviewGraph { spec } => return EditReply::Graph(Box::new(crate::graph::record_of(String::new(), &spec))),
            #[cfg(feature = "plot")]
            C::GraphFromSelection => {
                #[cfg(feature = "recognize")]
                {
                    if self.selection.is_empty() {
                        return err(crate::i18n::t("editor-empty-selection"));
                    }
                    let r = crate::recognize::with_service(|svc| crate::graph::graph_from_selection(svc, self).map_err(|e| e.to_string()));
                    return match r {
                        Some(Ok((spec, page, origin))) => {
                            let mut rec = crate::graph::record_of(String::new(), &spec);
                            rec.place = self.pages.iter().position(|p| p.id == page).map(|i| (i as u32, origin.0, origin.1));
                            EditReply::Graph(Box::new(rec))
                        }
                        Some(Err(m)) => err(m),
                        None => err(crate::i18n::t("editor-feature-unavailable")),
                    };
                }
                #[cfg(not(feature = "recognize"))]
                return err(crate::i18n::t("editor-feature-unavailable"));
            }
            #[cfg(feature = "plot")]
            C::RotateGraph { clockwise } => {
                let Some(id) = crate::graph::selected_graph(self) else { return err(crate::i18n::t("editor-empty-selection")) };
                crate::graph::rotate_graph(self, id, clockwise);
            }
            C::ConvertSelection { target } => {
                let _ = target;
                if !crate::features::RECOGNIZE {
                    return err(crate::i18n::t("editor-feature-unavailable"));
                }
                // Module de reconnaissance (fonction `recognize`) : service installé par la coquille.
                #[cfg(feature = "recognize")]
                return crate::recognize::convert_command(self, target);
                #[cfg(not(feature = "recognize"))]
                {
                    if self.selection.is_empty() {
                        return err(crate::i18n::t("editor-empty-selection"));
                    }
                    return err(crate::i18n::t("editor-feature-unavailable"));
                }
            }
            C::GoToPage { index } => self.go_to_page(index as usize, now),
            C::PageStep { dir } => self.page_step(dir, now),
            C::AddPage { after } => return EditReply::Index { value: self.add_page(after.map(|a| a as usize), now) as i64 },
            C::DeletePage { index } => {
                if !self.delete_page(index as usize) {
                    return err(crate::i18n::t("editor-last-page"));
                }
            }
            C::DuplicatePage { index } => {
                self.duplicate_page(index as usize);
            }
            C::MovePage { from, to } => {
                self.move_page(from as usize, to as usize);
            }
            C::RotatePage { index, clockwise } => {
                if !self.rotate_page(index as usize, clockwise) {
                    return err(crate::i18n::t("editor-unknown-page"));
                }
            }
            C::ToggleBookmark { index } => self.toggle_bookmark(index as usize),
            C::SetPaper { page, paper, size } => {
                let pk = PaperKind::ALL[(paper as usize).min(3)];
                let sz = PageSize::ALL[(size as usize).min(3)];
                self.set_paper(page.map(|p| p as usize), pk, sz);
            }
            C::SetLayout { layout } => self.set_layout(match layout {
                1 => Layout::Pageless,
                2 => Layout::Whiteboard,
                _ => Layout::Paged,
            }),
            C::SetTitle { title } => self.set_title(&title),
            C::Title => return EditReply::Title { title: self.title() },
            C::InsertTemplate { .. } | C::ExportPageImages { .. } => return err(crate::i18n::t("editor-feature-unavailable")),
            C::SaveSticker { name } => {
                let Some(store) = store else { return err(crate::i18n::t("editor-feature-unavailable")) };
                let mut book = crate::stickers::StickerBook::load(store);
                let Some(st) = book.save_selection(self, &name) else { return err(crate::i18n::t("editor-empty-selection")) };
                if let Err(e) = book.save(store) {
                    return EditReply::Error { message: e.to_string() };
                }
                return EditReply::Created { id: st.id };
            }
            C::InsertSticker { id, at } => {
                let Some(store) = store else { return err(crate::i18n::t("editor-feature-unavailable")) };
                let book = crate::stickers::StickerBook::load(store);
                let at = at.map(|(x, y)| self.viewport.screen_to_doc(x, y));
                if book.insert(self, &id, at).is_empty() {
                    return err(crate::i18n::t("editor-unknown-sticker"));
                }
                let fx = crate::editor::Effect { content_changed: true, selection_menu: true, ..Default::default() };
                return fx_of(self, fx);
            }
            C::InsertImageAsInk { bytes, at, max_side, color } => {
                let Some((strokes, size)) = crate::vectorize::vectorize_image_bytes(&bytes, &crate::vectorize::VectorizeOptions::default()) else { return err(crate::i18n::t("editor-image-unreadable")) };
                let v = self.viewport.visible();
                let c = at.map(|(x, y)| self.viewport.screen_to_doc(x, y)).unwrap_or(vec2((v.min.x + v.max.x) * 0.5, (v.min.y + v.max.y) * 0.5));
                let max = if max_side > 0.0 { max_side } else { 320.0 };
                let (w, h) = (size.0.max(1) as f32, size.1.max(1) as f32);
                let k = (max / w).min(max / h);
                let target = Rect::new(c.x - w * k * 0.5, c.y - h * k * 0.5, c.x + w * k * 0.5, c.y + h * k * 0.5);
                let ids = crate::vectorize::insert_vectorized(self, &strokes, size, target, color.map(Color));
                if ids.is_empty() {
                    return err(crate::i18n::t("editor-no-strokes-in-image"));
                }
                self.selection = ids;
                let fx = crate::editor::Effect { content_changed: true, selection_menu: true, ..Default::default() };
                return fx_of(self, fx);
            }
            C::ConvertImageToInk => {
                let Some(store) = store else { return err(crate::i18n::t("editor-feature-unavailable")) };
                let Some((id, q)) = self.selection.iter().find_map(|id| crate::images::image_quad(self, *id).map(|q| (*id, q))) else { return err(crate::i18n::t("editor-no-image-selected")) };
                let Ok(Some(bytes)) = store.asset(&q.hash) else { return err(crate::i18n::t("editor-image-missing")) };
                let Some((strokes, size)) = crate::vectorize::vectorize_image_bytes(&bytes, &crate::vectorize::VectorizeOptions::default()) else { return err(crate::i18n::t("editor-image-unreadable")) };
                let mut r = Rect::EMPTY;
                for c in q.corners {
                    r.include(c);
                }
                let ids = crate::vectorize::insert_vectorized(self, &strokes, size, r, None);
                if ids.is_empty() {
                    return err(crate::i18n::t("editor-no-strokes-in-image"));
                }
                // L'image laisse la place aux traits (Annuler la rétablit).
                self.selection = vec![id];
                self.delete_selection();
                self.selection = ids;
                let fx = crate::editor::Effect { content_changed: true, selection_menu: true, ..Default::default() };
                return fx_of(self, fx);
            }
            C::ThumbnailsDue => {
                let revision = self.note.log().len() as u64;
                return EditReply::Thumbnails(ThumbnailsRecord {
                    note: self.thumbnail_due() || store.is_some_and(|s| s.thumbnail(self.note_id).ok().flatten().is_none()),
                    pages: self.pages.iter().map(|p| PageThumbKey { index: p.index as u32, page: format!("{}:{}:{}", p.id.op.site.0, p.id.op.counter, p.id.index), revision }).collect(),
                });
            }
            C::TapTool { id } => {
                let r = self.toolbox.tap(id);
                let code = match r {
                    TapResult::Activated => {
                        self.tool_changed();
                        0
                    }
                    TapResult::ToggleTray => 1,
                    TapResult::Toggled(ToolKind::Ruler) => {
                        self.toggle_ruler();
                        2
                    }
                    TapResult::Toggled(ToolKind::ZoomView) => {
                        self.toggle_zoom_view();
                        2
                    }
                    TapResult::Toggled(_) => 2,
                    TapResult::Unknown => 3,
                };
                let mut rec = self.effect_record(&crate::editor::Effect::default(), &before);
                rec.tap = Some(code);
                return EditReply::Effect(rec);
            }
            C::ActivateTool { kind } => {
                let Some(k) = tool_kind(&kind) else { return err(crate::i18n::t("editor-unknown-tool")) };
                if self.toolbox.activate_kind(k) {
                    self.tool_changed();
                }
            }
            C::ToggleRuler => self.toggle_ruler(),
            C::ToggleZoomView => self.toggle_zoom_view(),
            C::SetColor { rgba } => {
                let c = Color(rgba);
                self.toolbox.set_color(c);
                if !self.selection.is_empty() {
                    self.restyle_selection(c);
                }
            }
            C::SetWidthStep { step } => {
                self.toolbox.set_width(nb_ink::WIDTH_STEPS[(step as usize).min(13)].1);
            }
            C::SetStroke { kind } => {
                self.toolbox.set_stroke(stroke_kind(kind));
            }
            C::SetStabilization { level } => {
                if let Some(id) = self.toolbox.ink_target() {
                    self.toolbox.set_stabilization(id, crate::toolbox::STABILIZATION[(level as usize).min(3)]);
                }
            }
            C::SetEraser { mode, size } => {
                let m = if mode == 1 { EraserMode::Partial } else { EraserMode::Whole };
                self.toolbox.set_eraser(m, nb_ink::constants::ERASER_SIZES[(size as usize).min(11)]);
            }
            C::SetSelectMode { mode } => self.toolbox.set_select_mode(if mode == 1 { SelectMode::Rectangle } else { SelectMode::Freehand }),
            C::SetShape { kind, sides, fill } => {
                self.toolbox.set_shape(ShapeKind::TRAY[(kind as usize).min(7)]);
                if let Some(id) = self.toolbox.slots.iter().find(|x| x.kind == ToolKind::Shapes).map(|x| x.id) {
                    if let Some(mut st) = self.toolbox.get(id).map(|t| t.style) {
                        st.polygon_sides = sides.clamp(5, 8);
                        st.fill = fill.then_some(st.color);
                        self.toolbox.set_style(id, st);
                    }
                }
            }
            C::AddPreset => {
                if let Some(id) = self.toolbox.ink_target() {
                    self.toolbox.add_preset(id);
                }
            }
            C::ApplyPreset { index } => {
                if let Some(id) = self.toolbox.ink_target() {
                    self.toolbox.apply_preset(id, index as usize);
                }
            }
            C::RemovePreset { index } => {
                if let Some(id) = self.toolbox.ink_target() {
                    self.toolbox.remove_preset(id, index as usize);
                }
            }
            C::SetDock { dock, x, y } => {
                self.toolbox.dock = match dock {
                    1 => Dock::Bottom,
                    2 => Dock::Left,
                    3 => Dock::Right,
                    4 => Dock::Floating { x, y },
                    _ => Dock::Top,
                };
            }
            C::CustomiseBegin => self.toolbox.begin_customise(),
            C::CustomiseMove { from, to } => self.toolbox.customise_move(from as usize, to as usize),
            C::CustomiseDuplicate { index } => {
                self.toolbox.customise_duplicate(index as usize);
            }
            C::CustomiseHide { index } => self.toolbox.customise_hide(index as usize),
            C::CustomiseUnhide { index } => self.toolbox.customise_unhide(index as usize),
            C::CustomiseDone { keep } => {
                if keep {
                    self.toolbox.customise_done();
                } else {
                    self.toolbox.customise_cancel();
                }
                self.tool_changed();
            }
            C::SetText { id, text } => {
                let Some(eid) = parse_entity_key(&id) else { return err(crate::i18n::t("editor-invalid-id")) };
                self.set_text(eid, &text);
            }
            C::TextFocus { id } => {
                #[cfg(feature = "text")]
                {
                    if id == "body" {
                        if !self.body_editable() {
                            return err(crate::i18n::t("editor-pageless-hint"));
                        }
                        self.text_begin(crate::text_edit::FieldTarget::Body);
                    } else {
                        let Some(eid) = parse_entity_key(&id) else { return err(crate::i18n::t("editor-invalid-id")) };
                        self.text_begin(crate::text_edit::FieldTarget::Block(eid));
                    }
                }
                #[cfg(not(feature = "text"))]
                {
                    let Some(eid) = parse_entity_key(&id) else { return err(crate::i18n::t("editor-invalid-id")) };
                    self.editing_text = Some(eid);
                }
            }
            C::TextDone { id } => {
                #[cfg(feature = "text")]
                {
                    let _ = id;
                    self.text_end();
                }
                #[cfg(not(feature = "text"))]
                {
                    let Some(eid) = parse_entity_key(&id) else { return err(crate::i18n::t("editor-invalid-id")) };
                    if self.editing_text == Some(eid) {
                        self.editing_text = None;
                    }
                    self.text_box_done(eid);
                }
            }
            C::FormatText { id, start, end, op, value, rgba } => {
                let Some(eid) = parse_entity_key(&id) else { return err(crate::i18n::t("editor-invalid-id")) };
                #[cfg(feature = "text")]
                {
                    use crate::text::TextFormat as F;
                    let f = match op {
                        0 => F::Bold,
                        1 => F::Italic,
                        2 => F::Underline,
                        3 => F::Strikethrough,
                        4 => F::BulletList,
                        5 => F::NumberedList,
                        6 => F::Checklist,
                        7 => F::Size(value),
                        8 => F::Color(Color(rgba)),
                        _ => F::Slash(value.max(0.0) as usize),
                    };
                    // Champ en cours d'édition : sa sélection ; sinon la plage donnée.
                    if self.text_session.as_ref().is_some_and(|s| s.target.field() == eid) {
                        self.text_format_session(f);
                    } else {
                        self.close_group();
                        crate::text::format_text(&mut self.note, eid, (start.min(end) as usize, start.max(end) as usize), f, crate::now_ms());
                        self.touch();
                    }
                }
                #[cfg(not(feature = "text"))]
                {
                    let _ = (eid, start, end, op, value, rgba);
                    return err(crate::i18n::t("editor-feature-unavailable"));
                }
            }
            C::StudyDecks => return self.study_view(store, None),
            C::StudyCards { deck } => {
                let Some(d) = parse_entity_key(&deck) else { return err(crate::i18n::t("editor-unknown-deck")) };
                return self.study_view(store, Some(d));
            }
            C::StudyCreateDeck { name } => {
                let id = crate::study::create_deck(self, &name);
                return EditReply::Created { id: entity_key(id) };
            }
            C::StudyRenameDeck { deck, name } => {
                let Some(d) = parse_entity_key(&deck) else { return err(crate::i18n::t("editor-unknown-deck")) };
                crate::study::rename_deck(self, d, &name);
            }
            C::StudyDeleteDeck { deck } => {
                let Some(d) = parse_entity_key(&deck) else { return err(crate::i18n::t("editor-unknown-deck")) };
                crate::study::delete_deck(self, d);
            }
            C::StudyAddCard { deck, front, back } => {
                let Some(d) = parse_entity_key(&deck) else { return err(crate::i18n::t("editor-unknown-deck")) };
                let id = crate::study::add_card(self, d, &front, &back);
                return EditReply::Created { id: entity_key(id) };
            }
            C::StudyEditCard { card, front, back } => {
                let Some(c) = parse_entity_key(&card) else { return err(crate::i18n::t("editor-unknown-card")) };
                crate::study::edit_card(self, c, &front, &back);
            }
            C::StudySuspendCard { card, suspended } => {
                let Some(c) = parse_entity_key(&card) else { return err(crate::i18n::t("editor-unknown-card")) };
                crate::study::suspend_card(self, c, suspended);
            }
            C::StudyDeleteCard { card } => {
                let Some(c) = parse_entity_key(&card) else { return err(crate::i18n::t("editor-unknown-card")) };
                crate::study::delete_card(self, c);
            }
            C::StudyImport { deck_name, file_name, bytes, limit } => {
                return match crate::study::import(self, &deck_name, &file_name, &bytes, limit.map(|l| l as usize)) {
                    Ok((deck, _)) => EditReply::Created { id: entity_key(deck) },
                    Err(e) => EditReply::Error { message: e.to_string() },
                };
            }
            C::StudyExportCsv { deck } => {
                let Some(d) = parse_entity_key(&deck) else { return err(crate::i18n::t("editor-unknown-deck")) };
                let name = self.note.state().decks().iter().find(|x| x.id == d).map(|x| x.state.name.value.clone()).unwrap_or_else(|| "Cartes".into());
                return EditReply::File(crate::formats::ExportFile { file_name: format!("{name}.csv"), mime: "text/csv".into(), bytes: crate::study::export_csv(self, d).into_bytes() });
            }
            C::StudyStart { deck } => {
                let Some(d) = parse_entity_key(&deck) else { return err(crate::i18n::t("editor-unknown-deck")) };
                if crate::study::start(self, store, d, crate::now_ms()).is_none() {
                    return err(crate::i18n::t("editor-unknown-deck"));
                }
                return self.study_view(store, Some(d));
            }
            C::StudyReveal => {
                crate::study::reveal(self, crate::now_ms());
                return self.study_view(store, None);
            }
            C::StudyRate { rating } => {
                crate::study::rate(self, store, rating, crate::now_ms());
                return self.study_view(store, None);
            }
            C::StudyEnd => {
                crate::study::end(self);
                return self.study_view(store, None);
            }
            C::ExportText { format } => return EditReply::File(crate::formats::export_text(self.note.state(), crate::formats::TextFormat::from_index(format))),
            C::ImportImagesAsPages { files, after } => {
                let Some(store) = store else { return err(crate::i18n::t("editor-feature-unavailable")) };
                return match crate::formats::import_images_as_pages(self, store, &files, after.map(|a| a as usize)) {
                    Ok(i) => EditReply::Index { value: i as i64 },
                    Err(e) => EditReply::Error { message: e },
                };
            }
            #[cfg(feature = "text")]
            c @ (C::TextKey { .. }
            | C::TextInsert { .. }
            | C::TextPreedit { .. }
            | C::TextCommitPreedit { .. }
            | C::TextCancelPreedit
            | C::TextSetSelection { .. }
            | C::TextImeEdit { .. }
            | C::TextCopy
            | C::TextCut
            | C::TextPaste { .. }
            | C::TextSetLink { .. }
            | C::TextRemoveLink
            | C::TextLinkRequest
            | C::LinkAt { .. }
            | C::TextEnd
            | C::Find { .. }
            | C::FindStep { .. }
            | C::ReplaceCurrent { .. }
            | C::ReplaceAll { .. }
            | C::FindClose
            | C::InsertTable { .. }
            | C::TableOp { .. }
            | C::InsertMath { .. }
            | C::SetMathLatex { .. }) => return self.apply_text(c),
            #[cfg(not(feature = "text"))]
            _ => return err(crate::i18n::t("editor-feature-unavailable")),
        }
        self.bump_view();
        EditReply::Ok
    }

    #[cfg(feature = "text")]
    fn apply_text(&mut self, cmd: EditCommand) -> EditReply {
        use EditCommand as C;
        let mut rec = TextRecord::default();
        let from = |o: crate::text_edit::TextOutcome, rec: &mut TextRecord| {
            rec.changed = o.changed;
            if let Some(c) = o.clipboard {
                rec.clipboard_plain = Some(c.plain);
                rec.clipboard_html = c.html;
            }
            rec.wants_paste = o.wants_paste;
            rec.open_link = o.open_link;
            rec.edit_link = o.edit_link;
            rec.open_find = o.open_find;
            rec.ended = o.ended;
        };
        let doc = |ed: &Self, at: Option<(f32, f32)>| at.map(|(x, y)| ed.viewport.screen_to_doc(x, y));
        match cmd {
            C::TextKey { key, shift, alt, ctrl, meta } => from(self.text_key(&key, shift, alt, ctrl, meta), &mut rec),
            C::TextInsert { text } => from(self.text_insert(&text), &mut rec),
            C::TextPreedit { text, cursor } => self.text_preedit(&text, cursor.map(|(a, b)| (a as usize, b as usize))),
            C::TextCommitPreedit { text } => from(self.text_commit_preedit(&text), &mut rec),
            C::TextCancelPreedit => self.text_cancel_preedit(),
            C::TextSetSelection { anchor, focus } => self.text_set_selection(anchor as usize, focus as usize),
            C::TextImeEdit { move_before, delete_before, delete_after, insert, move_after } => {
                let e = crate::ime::ImeEdit { move_before, delete_before, delete_after, insert, move_after };
                from(self.text_apply_ime(&e), &mut rec)
            }
            C::TextCopy | C::TextCut => {
                let c = if matches!(cmd, C::TextCopy) { self.text_copy() } else { self.text_cut() };
                let Some(c) = c else { return err(crate::i18n::t("editor-no-text-editing")) };
                rec.changed = matches!(cmd, C::TextCut);
                rec.clipboard_plain = Some(c.plain);
                rec.clipboard_html = c.html;
            }
            C::TextPaste { plain, html, match_style } => from(self.text_paste(&plain, html.as_deref(), match_style), &mut rec),
            C::TextSetLink { url, text } => rec.changed = self.text_set_link(&url, text.as_deref()),
            C::TextRemoveLink => rec.changed = self.text_remove_link(),
            C::TextLinkRequest => rec.edit_link = self.text_link_request(),
            C::LinkAt { x, y } => rec.open_link = self.link_at(self.viewport.screen_to_doc(x, y)),
            C::TextEnd => {
                self.text_end();
                rec.ended = true;
            }
            C::Find { query, case_sensitive, whole_word } => {
                let (n, c) = self.find_in_note(&query, case_sensitive, whole_word);
                rec.find_count = n as u32;
                rec.find_current = c.map(|c| c as u32);
            }
            C::FindStep { dir } => {
                let (n, c) = self.find_step(dir);
                rec.find_count = n as u32;
                rec.find_current = c.map(|c| c as u32);
            }
            C::ReplaceCurrent { replacement } => {
                let (n, c) = self.replace_current(&replacement);
                rec.changed = true;
                rec.find_count = n as u32;
                rec.find_current = c.map(|c| c as u32);
            }
            C::ReplaceAll { replacement } => {
                let n = self.replace_all(&replacement);
                rec.changed = n > 0;
                rec.find_count = self.find_status().0 as u32;
                return if n > 0 { EditReply::Text(TextRecord { find_current: None, ..rec }) } else { EditReply::Text(rec) };
            }
            C::FindClose => self.find_close(),
            C::InsertTable { rows, cols, at } => {
                let at = doc(self, at);
                let id = self.insert_table(rows, cols, at);
                return EditReply::Created { id: entity_key(id) };
            }
            C::TableOp { op } => {
                if !self.table_op(op) {
                    return err(crate::i18n::t("editor-no-table-cell"));
                }
                rec.changed = true;
            }
            C::InsertMath { latex, at } => {
                let at = doc(self, at);
                let id = self.insert_math(&latex, at);
                return EditReply::Created { id: entity_key(id) };
            }
            C::SetMathLatex { id, latex } => {
                let Some(eid) = parse_entity_key(&id) else { return err(crate::i18n::t("editor-invalid-id")) };
                if !self.set_math_latex(eid, &latex) {
                    return err(crate::i18n::t("editor-not-a-formula"));
                }
                rec.changed = true;
            }
            _ => return err(crate::i18n::t("editor-feature-unavailable")),
        }
        EditReply::Text(rec)
    }

    // ------------------------------------------------------------------ sélection

    /// Ajoute aux identifiants les membres des groupes auxquels ils appartiennent.
    pub(crate) fn expand_groups(&self, ids: &[EntityId]) -> Vec<EntityId> {
        let mut out = ids.to_vec();
        for e in self.note.state().live_entities() {
            if let EntityBody::Group(g) = &e.body {
                let m = &g.members.value;
                if m.iter().any(|x| ids.contains(x)) {
                    out.extend(m.iter().copied().filter(|x| self.note.state().live_entity(*x).is_some()));
                }
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// Groupes vivants qui contiennent un des identifiants.
    fn groups_of(&self, ids: &[EntityId]) -> Vec<EntityId> {
        self.note
            .state()
            .live_entities()
            .filter(|e| matches!(&e.body, EntityBody::Group(g) if g.members.value.iter().any(|x| ids.contains(x))))
            .map(|e| e.id)
            .collect()
    }

    /// Groupe la sélection (au moins deux éléments) : les groupes existants sont fondus.
    pub fn group_selection(&mut self) -> bool {
        if self.selection.len() < 2 {
            return false;
        }
        self.close_group();
        let old: Vec<DeleteTarget> = self.groups_of(&self.selection).into_iter().map(DeleteTarget::Entity).collect();
        let mut p = Vec::new();
        if !old.is_empty() {
            p.push(Payload::SetDeleted { delete: old, revive: Vec::new() });
        }
        p.push(Payload::CreateGroup(nb_model::entities::GroupProps { members: self.selection.clone() }));
        self.note.commit_group(p);
        self.bump();
        true
    }

    /// Dégroupe : supprime les groupes qui contiennent la sélection.
    pub fn ungroup_selection(&mut self) -> bool {
        let groups = self.groups_of(&self.selection);
        if groups.is_empty() {
            return false;
        }
        self.close_group();
        self.note.commit(Payload::SetDeleted { delete: groups.into_iter().map(DeleteTarget::Entity).collect(), revive: Vec::new() });
        self.bump();
        true
    }

    /// Ordre Z effectif d'une entité : `z` explicite, sinon l'heure de création.
    pub fn effective_z(&self, id: EntityId) -> Option<i64> {
        let e = self.note.state().live_entity(id)?;
        let pl = e.placement.as_ref()?;
        Some(pl.z.value.unwrap_or(e.created_at))
    }

    /// Premier plan (0), avancer (1), reculer (2), arrière-plan (3) — sur la page de chaque
    /// élément sélectionné. Une étape d'annulation.
    pub fn z_order(&mut self, op: u8) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        let st = self.note.state();
        let sel = self.selection.clone();
        let page = st.live_entity(sel[0]).and_then(|e| e.page());
        // Autres entités placées de la même page, triées par ordre Z.
        let mut others: Vec<(i64, EntityId)> = st
            .live_entities()
            .filter(|e| e.page() == page && e.placement.is_some() && !sel.contains(&e.id))
            .filter_map(|e| Some((self.effective_z(e.id)?, e.id)))
            .collect();
        others.sort();
        let mut mine: Vec<(i64, EntityId)> = sel.iter().filter_map(|id| Some((self.effective_z(*id)?, *id))).collect();
        mine.sort();
        let (lo, hi) = (mine.first().map(|m| m.0).unwrap_or(0), mine.last().map(|m| m.0).unwrap_or(0));
        let base: i64 = match op {
            0 => others.last().map(|o| o.0 + 1).unwrap_or(hi),
            1 => others.iter().find(|o| o.0 > hi).map(|o| o.0 + 1).unwrap_or(hi),
            2 => others.iter().rev().find(|o| o.0 < lo).map(|o| o.0 - mine.len() as i64).unwrap_or(lo),
            _ => others.first().map(|o| o.0 - mine.len() as i64).unwrap_or(lo),
        };
        let changes: Vec<PlacementChange> = mine
            .iter()
            .enumerate()
            .map(|(i, (_, id))| PlacementChange { target: *id, patch: PlacementPatch { z: Some(Some(base + i as i64)), ..Default::default() } })
            .collect();
        self.close_group();
        self.note.commit(Payload::ModifyPlacements(changes));
        self.bump();
        true
    }

    /// Verrouille la sélection (la sélection est vidée).
    pub fn lock_selection(&mut self) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        self.close_group();
        let changes = self.selection.drain(..).map(|id| PlacementChange { target: id, patch: PlacementPatch { locked: Some(true), ..Default::default() } }).collect();
        self.note.commit(Payload::ModifyPlacements(changes));
        self.bump();
        true
    }

    /// Déverrouille tout ce qui est verrouillé sur la page courante ; renvoie le nombre.
    pub fn unlock_page(&mut self) -> usize {
        let page = self.pages.get(self.current_page()).map(|p| p.id);
        let ids: Vec<EntityId> = self.note.state().live_entities().filter(|e| e.page() == page && e.placement.as_ref().is_some_and(|p| p.locked.value)).map(|e| e.id).collect();
        if ids.is_empty() {
            return 0;
        }
        self.close_group();
        let n = ids.len();
        self.note.commit(Payload::ModifyPlacements(ids.into_iter().map(|id| PlacementChange { target: id, patch: PlacementPatch { locked: Some(false), ..Default::default() } }).collect()));
        self.bump();
        n
    }

    /// Épaisseur et type de trait de la sélection (encres ; bordure des formes).
    pub fn restyle_selection_style(&mut self, width: Option<f32>, stroke: Option<StrokeKind>) {
        let st = self.note.state();
        let inks: Vec<EntityId> = self.selection.iter().copied().filter(|id| matches!(st.entity(*id).map(|e| &e.body), Some(EntityBody::Ink(_)))).collect();
        let shapes: Vec<EntityId> = self.selection.iter().copied().filter(|id| matches!(st.entity(*id).map(|e| &e.body), Some(EntityBody::Shape(_)))).collect();
        let style = stroke.map(|s| s.to_ink());
        let mut p = Vec::new();
        if !inks.is_empty() {
            p.push(nb_ink::model::restyle_inks(inks, None, width, style));
        }
        if !shapes.is_empty() {
            p.push(nb_ink::model::restyle_shapes(shapes, None, None, width, style));
        }
        if p.is_empty() {
            return;
        }
        self.close_group();
        self.note.commit_group(p);
        self.bump();
    }

    /// Coller, la copie centrée sur `at` (document) si donné.
    pub fn paste_at(&mut self, at: Option<Vec2>) {
        let Some(at) = at else {
            self.paste();
            return;
        };
        let items = self.clipboard.clone();
        // Boîte de la copie : celle des entités d'origine si elles existent encore, sinon les
        // origines des placements.
        let mut b = Rect::EMPTY;
        for (pl, _) in &items {
            let o = self.page_origin(pl.page.value);
            b.include(vec2(pl.origin.value.x + o.x, pl.origin.value.y + o.y));
        }
        let src: Vec<EntityId> = self.clipboard_sources();
        if let Some(sb) = self.selectables().into_iter().filter(|s| src.contains(&s.id)).map(|s| s.bounds).reduce(|a, b| a.union(&b)) {
            b = sb;
        }
        if b.is_empty() {
            self.paste();
            return;
        }
        let c = vec2((b.min.x + b.max.x) * 0.5, (b.min.y + b.max.y) * 0.5);
        self.paste_items(items, at - c);
    }

    /// Entités vivantes identiques au presse-papiers (même corps et même placement).
    fn clipboard_sources(&self) -> Vec<EntityId> {
        let st = self.note.state();
        st.live_entities().filter(|e| self.clipboard.iter().any(|(pl, body)| e.placement.as_ref() == Some(pl) && &e.body == body)).map(|e| e.id).collect()
    }

    // ------------------------------------------------------------------ pages

    /// Pivote une page d'un quart de tour ; son contenu suit. Une étape d'annulation.
    pub fn rotate_page(&mut self, index: usize, clockwise: bool) -> bool {
        let Some(p) = self.pages.get(index).map(|p| p.id) else { return false };
        self.close_group();
        #[cfg(feature = "pdf")]
        {
            nb_pdf::import::rotate_pages(&mut self.note, &[p], clockwise);
        }
        #[cfg(not(feature = "pdf"))]
        {
            let Some(mut bg) = self.note.state().page_props.get(&p).map(|x| x.background.value.clone()) else { return false };
            bg.quarter_turns = (bg.quarter_turns + if clockwise { 1 } else { 3 }) % 4;
            self.note.commit(Payload::ModifyPages { pages: vec![p], patch: Box::new(nb_model::entities::PagePatch { background: Some(bg), bookmarked: None }), move_to: None });
        }
        self.refresh_pages();
        true
    }

    // ------------------------------------------------------------------ images

    /// Image sélectionnée, s'il n'y a qu'elle.
    /// Un seul graphe est-il sélectionné (toujours faux sans la fonction `plot`) ?
    pub fn selected_graph_any(&self) -> bool {
        #[cfg(feature = "plot")]
        return crate::graph::selected_graph(self).is_some();
        #[cfg(not(feature = "plot"))]
        false
    }

    pub fn selected_image(&self) -> Option<EntityId> {
        match self.selection.as_slice() {
            [id] => crate::crop::ImageFrame::of(self, *id).map(|_| *id),
            _ => None,
        }
    }

    /// Ouvre le rognage de l'image sélectionnée.
    pub fn begin_crop(&mut self) -> bool {
        let Some(id) = self.selected_image() else { return false };
        let Some(f) = crate::crop::ImageFrame::of(self, id) else { return false };
        self.crop = Some(crate::crop::CropSession::new(f));
        self.bump_view();
        true
    }

    /// Applique le rognage en cours (une étape d'annulation) ; vrai si le bloc a changé.
    pub fn commit_crop(&mut self) -> bool {
        let Some(s) = self.crop.take() else { return false };
        self.bump_view();
        let unchanged = (s.visible.min.x).abs() < 1e-3 && s.visible.min.y.abs() < 1e-3 && (s.visible.max.x - s.frame.w).abs() < 1e-3 && (s.visible.max.y - s.frame.h).abs() < 1e-3;
        if unchanged {
            return false;
        }
        let (block, place) = s.frame.patches_for(s.visible);
        self.close_group();
        self.note.commit(Payload::ModifyBlocks { blocks: vec![s.frame.id], placement: Box::new(place), patch: Box::new(block) });
        self.bump();
        true
    }

    /// Image entière, à la même place (dans le rognage en cours : zone gardée = image entière).
    pub fn reset_crop(&mut self) -> bool {
        if let Some(s) = self.crop.as_mut() {
            s.visible = s.full;
            self.bump_view();
            return true;
        }
        let Some(id) = self.selected_image() else { return false };
        let Some(f) = crate::crop::ImageFrame::of(self, id) else { return false };
        let (block, place) = f.patches_for(f.full_local());
        self.close_group();
        self.note.commit(Payload::ModifyBlocks { blocks: vec![id], placement: Box::new(place), patch: Box::new(block) });
        self.bump();
        true
    }

    /// Pivote l'image sélectionnée d'un quart de tour autour de son centre.
    pub fn rotate_image(&mut self, clockwise: bool) -> bool {
        let Some(id) = self.selected_image() else { return false };
        let Some(f) = crate::crop::ImageFrame::of(self, id) else { return false };
        self.crop = None;
        let center = f.m.apply(vec2(f.w * 0.5, f.h * 0.5));
        let rot = f.rotation + if clockwise { core::f32::consts::FRAC_PI_2 } else { -core::f32::consts::FRAC_PI_2 };
        let m = nb_ink::Affine::from_placement(Vec2::ZERO, rot, f.scale.0, f.scale.1);
        let origin = center - m.apply(vec2(f.w * 0.5, f.h * 0.5)) - f.page_origin;
        self.close_group();
        self.note.commit(Payload::ModifyPlacements(vec![PlacementChange {
            target: id,
            patch: PlacementPatch { origin: Some(Point::new(origin.x, origin.y)), rotation: Some(rot), ..Default::default() },
        }]));
        self.bump();
        true
    }

    /// Miroir horizontal ou vertical de l'image sélectionnée.
    pub fn flip_image(&mut self, horizontal: bool) -> bool {
        let Some(id) = self.selected_image() else { return false };
        let Some(f) = crate::crop::ImageFrame::of(self, id) else { return false };
        self.crop = None;
        let patch = if horizontal { BlockPatch { flip_horizontal: Some(!f.flip_h), ..Default::default() } } else { BlockPatch { flip_vertical: Some(!f.flip_v), ..Default::default() } };
        self.close_group();
        self.note.commit(Payload::ModifyBlocks { blocks: vec![id], placement: Box::default(), patch: Box::new(patch) });
        self.bump();
        true
    }
}

fn stroke_kind(k: u8) -> StrokeKind {
    match k {
        0 => StrokeKind::Variable,
        2 => StrokeKind::Dash,
        3 => StrokeKind::Dots,
        _ => StrokeKind::Fixed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{PointerPhase, PointerSample};
    use EditCommand as C;

    fn ed() -> EditorController {
        let mut e = EditorController::blank(SiteId(3));
        e.resize(900.0, 700.0);
        e
    }

    fn ev(phase: PointerPhase, x: f32, y: f32, t: f64) -> EditCommand {
        C::Pointer { event: PointerEvent::single(phase, PointerSample::mouse(x, y, t)) }
    }

    /// Trait horizontal à l'ordonnée `y` (vue).
    fn stroke(e: &mut EditorController, y: f32, t0: f64) {
        e.apply(C::ActivateTool { kind: "pen".into() }, t0);
        e.apply(ev(PointerPhase::Down, 100.0, y, t0), t0);
        for i in 1..10 {
            e.apply(ev(PointerPhase::Move, 100.0 + i as f32 * 20.0, y, t0 + i as f64 * 8.0), t0 + i as f64 * 8.0);
        }
        e.apply(ev(PointerPhase::Up, 300.0, y, t0 + 90.0), t0 + 90.0);
    }

    /// Sélection rectangulaire (vue).
    fn rect_select(e: &mut EditorController, a: (f32, f32), b: (f32, f32), t: f64) -> EditReply {
        e.apply(C::ActivateTool { kind: "lasso".into() }, t);
        e.apply(C::SetSelectMode { mode: 1 }, t);
        e.apply(ev(PointerPhase::Down, a.0, a.1, t), t);
        e.apply(ev(PointerPhase::Move, b.0, b.1, t + 10.0), t + 10.0);
        e.apply(ev(PointerPhase::Up, b.0, b.1, t + 20.0), t + 20.0)
    }

    fn inks(e: &EditorController) -> Vec<EntityId> {
        e.note.state().live_entities().filter(|x| matches!(x.body, EntityBody::Ink(_))).map(|x| x.id).collect()
    }

    #[test]
    fn pointer_reply_carries_effect() {
        let mut e = ed();
        stroke(&mut e, 200.0, 0.0);
        let EditReply::Effect(fx) = rect_select(&mut e, (50.0, 150.0), (400.0, 250.0), 5000.0) else { panic!() };
        assert!(fx.selection_changed && fx.selection_menu && fx.selection.len() == 1);
        let b = fx.selection_bounds.unwrap();
        assert!(b.x > 90.0 && b.x < 110.0 && b.w > 150.0, "{b:?}");
        e.apply(C::ActivateTool { kind: "text".into() }, 6000.0);
        let EditReply::Effect(fx) = e.apply(ev(PointerPhase::Down, 300.0, 400.0, 6000.0), 6000.0) else { panic!() };
        assert!(fx.new_text_box.is_some() && fx.content_changed);
        assert_eq!(parse_entity_key(fx.new_text_box.as_deref().unwrap()), e.editing_text);
    }

    #[test]
    fn z_order_lock_and_groups() {
        let mut e = ed();
        stroke(&mut e, 200.0, 0.0);
        stroke(&mut e, 260.0, 5000.0);
        stroke(&mut e, 320.0, 10000.0);
        let ids = inks(&e);
        // Premier plan pour le premier trait.
        e.selection = vec![ids[0]];
        assert_eq!(e.apply(C::ZOrder { op: 0 }, 0.0), EditReply::Ok);
        let z: Vec<i64> = ids.iter().map(|i| e.effective_z(*i).unwrap()).collect();
        assert!(z[0] > z[1] && z[0] > z[2], "{z:?}");
        assert_eq!(e.apply(C::ZOrder { op: 3 }, 0.0), EditReply::Ok);
        let z: Vec<i64> = ids.iter().map(|i| e.effective_z(*i).unwrap()).collect();
        assert!(z[0] < z[1] && z[0] < z[2], "{z:?}");
        e.apply(C::Undo, 0.0);
        assert!(e.effective_z(ids[0]).unwrap() > e.effective_z(ids[2]).unwrap());
        // Groupe : sélectionner un membre sélectionne le groupe.
        e.selection = vec![ids[1]];
        assert!(matches!(e.apply(C::Group, 0.0), EditReply::Error { .. }));
        e.selection = vec![ids[1], ids[2]];
        assert_eq!(e.apply(C::Group, 0.0), EditReply::Ok);
        e.apply(C::ClearSelection, 0.0);
        rect_select(&mut e, (50.0, 245.0), (400.0, 275.0), 20000.0);
        assert_eq!(e.selection.len(), 2, "le groupe entier");
        assert_eq!(e.apply(C::Ungroup, 0.0), EditReply::Ok);
        rect_select(&mut e, (50.0, 245.0), (400.0, 275.0), 21000.0);
        assert_eq!(e.selection, vec![ids[1]]);
        // Verrou : ni sélection, ni gomme.
        assert_eq!(e.apply(C::Lock, 0.0), EditReply::Ok);
        rect_select(&mut e, (50.0, 245.0), (400.0, 275.0), 22000.0);
        assert!(e.selection.is_empty());
        e.apply(C::SelectAll, 0.0);
        assert!(!e.selection.contains(&ids[1]));
        e.apply(C::ActivateTool { kind: "eraser".into() }, 0.0);
        e.apply(ev(PointerPhase::Down, 150.0, 260.0, 30000.0), 30000.0);
        e.apply(ev(PointerPhase::Move, 250.0, 260.0, 30010.0), 30010.0);
        e.apply(ev(PointerPhase::Up, 250.0, 260.0, 30020.0), 30020.0);
        assert!(inks(&e).contains(&ids[1]), "trait verrouillé intact");
        assert_eq!(e.apply(C::UnlockPage, 0.0), EditReply::Index { value: 1 });
    }

    #[test]
    fn pages_and_tool_setters() {
        let mut e = ed();
        let r0 = e.pages[0].rect;
        assert_eq!(e.apply(C::AddPage { after: Some(0) }, 0.0), EditReply::Index { value: 1 });
        assert_eq!(e.pages.len(), 2);
        assert_eq!(e.apply(C::RotatePage { index: 0, clockwise: true }, 0.0), EditReply::Ok);
        assert!((e.pages[0].rect.width() - r0.height()).abs() < 0.5);
        e.apply(C::Undo, 0.0);
        assert!((e.pages[0].rect.width() - r0.width()).abs() < 0.5);
        e.apply(C::SetPaper { page: Some(1), paper: 2, size: 1 }, 0.0);
        assert_eq!(e.pages[1].paper, PaperKind::Grid);
        e.apply(C::ToggleBookmark { index: 1 }, 0.0);
        assert!(e.pages[1].bookmarked);
        e.apply(C::MovePage { from: 1, to: 0 }, 0.0);
        assert!(e.pages[0].bookmarked);
        assert_eq!(e.apply(C::DeletePage { index: 0 }, 0.0), EditReply::Ok);
        assert!(matches!(e.apply(C::DeletePage { index: 0 }, 0.0), EditReply::Error { .. }));
        e.apply(C::SetLayout { layout: 1 }, 0.0);
        assert_eq!(e.layout, Layout::Pageless);
        // Outils.
        e.apply(C::ActivateTool { kind: "pen".into() }, 0.0);
        e.apply(C::SetColor { rgba: 0x1724cbff }, 0.0);
        e.apply(C::SetWidthStep { step: 9 }, 0.0);
        e.apply(C::SetStroke { kind: 2 }, 0.0);
        let t = e.toolbox.active();
        assert_eq!((t.style.color, t.style.width, t.style.stroke), (Color(0x1724cbff), nb_ink::WIDTH_STEPS[9].1, StrokeKind::Dash));
        e.apply(C::SetEraser { mode: 1, size: 3 }, 0.0);
        e.apply(C::SetShape { kind: 6, sides: 7, fill: true }, 0.0);
        let sh = e.toolbox.slots.iter().find(|x| x.kind == ToolKind::Shapes).unwrap();
        assert_eq!((sh.style.shape, sh.style.polygon_sides, sh.style.fill.is_some()), (ShapeKind::TRAY[6], 7, true));
        e.apply(C::SetDock { dock: 4, x: 30.0, y: 40.0 }, 0.0);
        assert_eq!(e.toolbox.dock, Dock::Floating { x: 30.0, y: 40.0 });
        let lasso = e.toolbox.slots.iter().find(|x| x.kind == ToolKind::Lasso).unwrap().id;
        assert!(matches!(e.apply(C::TapTool { id: lasso }, 0.0), EditReply::Effect(EffectRecord { tap: Some(0), .. })));
        assert_eq!(e.toolbox.active_kind(), ToolKind::Lasso);
        assert!(matches!(e.apply(C::TapTool { id: 9999 }, 0.0), EditReply::Effect(EffectRecord { tap: Some(3), .. })));
    }

    #[test]
    fn images_select_move_crop_rotate() {
        let srv = crate::store::memory_server();
        let store = srv.client();
        let mut e = ed();
        let png = {
            let img = image::RgbaImage::from_pixel(400, 200, image::Rgba([200, 30, 30, 255]));
            let mut out = Vec::new();
            image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
            out
        };
        assert!(matches!(e.apply(C::InsertImage { bytes: png.clone(), name: "a.png".into(), at: None }, 0.0), EditReply::Error { .. }));
        let EditReply::Created { id } = e.apply_with(C::InsertImage { bytes: png, name: "a.png".into(), at: Some((450.0, 350.0)) }, 0.0, &store) else { panic!() };
        let id = parse_entity_key(&id).unwrap();
        // Sélection rectangulaire, déplacement de 50 px.
        rect_select(&mut e, (20.0, 20.0), (880.0, 680.0), 1000.0);
        assert_eq!(e.selected_image(), Some(id));
        let f0 = crate::crop::ImageFrame::of(&e, id).unwrap();
        let (cx, cy) = e.viewport.doc_to_screen(f0.m.apply(vec2(f0.w * 0.5, f0.h * 0.5)));
        e.apply(ev(PointerPhase::Down, cx, cy, 2000.0), 2000.0);
        e.apply(ev(PointerPhase::Move, cx + 50.0, cy, 2010.0), 2010.0);
        e.apply(ev(PointerPhase::Up, cx + 50.0, cy, 2020.0), 2020.0);
        let f1 = crate::crop::ImageFrame::of(&e, id).unwrap();
        assert!((f1.origin.x - f0.origin.x - 50.0 / e.viewport.zoom).abs() < 0.01);
        // Rognage : la poignée droite recule de moitié.
        assert_eq!(e.apply(C::BeginCrop, 0.0), EditReply::Ok);
        let right = e.viewport.doc_to_screen(f1.m.apply(vec2(f1.w, f1.h * 0.5)));
        let half = f1.w * 0.5 * e.viewport.zoom;
        let EditReply::Effect(fx) = e.apply(ev(PointerPhase::Down, right.0, right.1, 3000.0), 3000.0) else { panic!() };
        assert!(fx.cropping);
        e.apply(ev(PointerPhase::Move, right.0 - half, right.1, 3010.0), 3010.0);
        e.apply(ev(PointerPhase::Up, right.0 - half, right.1, 3020.0), 3020.0);
        assert!(e.overlay().crop.is_some());
        assert_eq!(e.apply(C::CommitCrop, 0.0), EditReply::Ok);
        let f2 = crate::crop::ImageFrame::of(&e, id).unwrap();
        assert!((f2.w - f1.w * 0.5).abs() < 0.5 && (f2.origin.x - f1.origin.x).abs() < 0.01, "{f2:?}");
        assert!((f2.crop.2 - 200.0).abs() < 1.0 && f2.crop.0 == 0.0, "pixels gardés : {:?}", f2.crop);
        // La partie gauche reste à sa place.
        assert!((crate::images::image_quad(&e, id).unwrap().corners[0] - f1.m.apply(Vec2::ZERO)).length() < 0.01);
        e.apply(C::Undo, 0.0);
        assert_eq!(crate::crop::ImageFrame::of(&e, id).unwrap().w, f1.w);
        e.apply(C::Redo, 0.0);
        e.selection = vec![id];
        assert_eq!(e.apply(C::ResetCrop, 0.0), EditReply::Ok);
        assert_eq!(crate::crop::ImageFrame::of(&e, id).unwrap().crop, (0.0, 0.0, 400.0, 200.0));
        // Pivoter autour du centre, miroir.
        let c0 = { let f = crate::crop::ImageFrame::of(&e, id).unwrap(); f.m.apply(vec2(f.w * 0.5, f.h * 0.5)) };
        assert_eq!(e.apply(C::RotateImage { clockwise: true }, 0.0), EditReply::Ok);
        let f = crate::crop::ImageFrame::of(&e, id).unwrap();
        assert!((f.m.apply(vec2(f.w * 0.5, f.h * 0.5)) - c0).length() < 0.01);
        assert!((f.rotation - core::f32::consts::FRAC_PI_2).abs() < 1e-4);
        assert_eq!(e.apply(C::FlipImage { horizontal: true }, 0.0), EditReply::Ok);
        assert!(crate::crop::ImageFrame::of(&e, id).unwrap().flip_h);
        // Copier-coller au point, dupliquer, supprimer.
        e.apply(C::Copy, 0.0);
        let EditReply::Effect(fx) = e.apply(C::Paste { at: Some((200.0, 200.0)) }, 0.0) else { panic!() };
        assert_eq!(fx.selection.len(), 1);
        let b = fx.selection_bounds.unwrap();
        assert!(((b.x + b.w * 0.5) - 200.0).abs() < 1.0 && ((b.y + b.h * 0.5) - 200.0).abs() < 1.0, "{b:?}");
        e.apply(C::Delete, 0.0);
        assert!(e.selection.is_empty());
    }

    #[test]
    fn dispatch_edit_round_trip() {
        use crate::api::{AppCore, Command, Reply};
        let mut core = AppCore::in_memory().unwrap();
        let Reply::Created { id } = core.dispatch(Command::CreateNote) else { panic!() };
        let Reply::Opened { handle } = core.dispatch(Command::OpenNote { id }) else { panic!() };
        core.dispatch(Command::Resize { handle, width: 800.0, height: 600.0 });
        assert_eq!(core.dispatch(Command::Edit { handle, cmd: C::ActivateTool { kind: "highlighter".into() } }), Reply::Ok);
        core.dispatch(Command::Edit { handle, cmd: C::SetColor { rgba: 0xff00ffff } });
        assert_eq!(core.editors[&handle].toolbox.active().style.color, Color(0xff00ffff));
        assert_eq!(core.dispatch(Command::Edit { handle, cmd: C::AddPage { after: None } }), Reply::Index { value: 1 });
        let r = core.dispatch(Command::Pointer { handle, phase: 0, x: 100.0, y: 100.0, t: 0.0, pressure: 1.0, pen: false });
        assert!(matches!(r, Reply::Effect(_)));
        assert!(matches!(core.dispatch(Command::Edit { handle: 99, cmd: C::Undo }), Reply::Error { .. }));
    }

    #[test]
    fn convert_selection_hook_is_disabled_without_recognize() {
        let mut e = EditorController::blank(SiteId(9));
        e.resize(800.0, 600.0);
        let r = e.apply(EditCommand::ConvertSelection { target: ConvertTarget::Latex }, 0.0);
        assert_eq!(r, EditReply::Error { message: crate::i18n::t("editor-feature-unavailable") });
        assert_eq!(crate::features::RECOGNIZE, cfg!(feature = "recognize"));
        assert!(!crate::features::list().contains(&"transcribe") || cfg!(feature = "transcribe"));
    }

    /// Image de test : un cercle sombre (encodé en PNG).
    fn circle_png() -> Vec<u8> {
        let (w, h) = (120u32, 120u32);
        let mut px = vec![255u8; (w * h * 4) as usize];
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let d = (((x - 60) * (x - 60) + (y - 60) * (y - 60)) as f32).sqrt();
                if (d - 40.0).abs() <= 3.0 {
                    let i = ((y as u32 * w + x as u32) * 4) as usize;
                    px[i..i + 3].copy_from_slice(&[10, 10, 10]);
                }
            }
        }
        crate::images::encode_png(w, h, &px).unwrap()
    }

    #[test]
    fn title_stickers_image_ink_and_thumbnails_through_commands() {
        let srv = crate::store::memory_server();
        let store = srv.client();
        let mut e = ed();
        // Titre.
        assert_eq!(e.apply(C::SetTitle { title: "Cours 3".into() }, 0.0), EditReply::Ok);
        assert_eq!(e.apply(C::Title, 0.0), EditReply::Title { title: "Cours 3".into() });
        // Autocollant : sélection de deux traits enregistrée puis posée ailleurs.
        stroke(&mut e, 200.0, 0.0);
        stroke(&mut e, 260.0, 3000.0);
        e.apply(C::SelectAll, 0.0);
        let EditReply::Created { id: sticker } = e.apply_with(C::SaveSticker { name: "Étoile".into() }, 0.0, &store) else { panic!() };
        assert!(matches!(e.apply(C::SaveSticker { name: "x".into() }, 0.0), EditReply::Error { .. }), "stockage requis");
        e.apply(C::ClearSelection, 0.0);
        let EditReply::Effect(fx) = e.apply_with(C::InsertSticker { id: sticker.clone(), at: Some((400.0, 500.0)) }, 0.0, &store) else { panic!() };
        assert!(fx.content_changed && fx.selection.len() == 2);
        assert!(matches!(e.apply_with(C::InsertSticker { id: "inconnu".into(), at: None }, 0.0, &store), EditReply::Error { .. }));
        let inks = |e: &EditorController| e.note.state().live_entities().filter(|x| matches!(x.body, EntityBody::Ink(_))).count();
        assert_eq!(inks(&e), 4);
        // Image → encre (octets), puis image posée convertie.
        let png = circle_png();
        let EditReply::Effect(fx) = e.apply(C::InsertImageAsInk { bytes: png.clone(), at: Some((300.0, 300.0)), max_side: 100.0, color: None }, 0.0) else { panic!() };
        assert!(fx.content_changed && !fx.selection.is_empty());
        let n = inks(&e);
        assert!(n > 4);
        let r = e.apply_with(C::InsertImage { bytes: png, name: "rond.png".into(), at: None }, 0.0, &store);
        assert!(!matches!(r, EditReply::Error { .. }), "{r:?}");
        let blocks = |e: &EditorController| e.note.state().live_entities().filter(|x| matches!(x.body, EntityBody::Block(_))).count();
        assert_eq!(blocks(&e), 1);
        let only_image: Vec<EntityId> = e.note.state().live_entities().filter(|x| matches!(x.body, EntityBody::Block(_))).map(|x| x.id).collect();
        e.selection = only_image;
        assert!(matches!(e.apply_with(C::ConvertImageToInk, 0.0, &store), EditReply::Effect(_)));
        assert_eq!(blocks(&e), 0, "l'image laisse la place aux traits");
        assert!(inks(&e) > n);
        // Vignettes à refaire : note sans vignette, une clé par page.
        e.apply(C::AddPage { after: None }, 0.0);
        let EditReply::Thumbnails(t) = e.apply_with(C::ThumbnailsDue, 0.0, &store) else { panic!() };
        assert!(t.note);
        assert_eq!(t.pages.len(), 2);
        assert_ne!(t.pages[0].page, t.pages[1].page);
        // Outil touché : réponse « effet » avec le code du toucher.
        let lasso = e.toolbox.slots.iter().find(|s| s.kind == ToolKind::Lasso).unwrap().id;
        let EditReply::Effect(fx) = e.apply(C::TapTool { id: lasso }, 0.0) else { panic!() };
        assert_eq!(fx.tap, Some(0));
        // Services PDF requis.
        assert!(matches!(e.apply(C::ExportPageImages { format: 0, quality: 90, scale: 1.0, pages: None }, 0.0), EditReply::Error { .. }));
    }

    #[cfg(feature = "pdf")]
    #[test]
    fn templates_and_page_images_through_services() {
        let srv = crate::store::memory_server();
        let store = srv.client();
        let pdf = crate::pdf::PdfService::new();
        let mut e = ed();
        stroke(&mut e, 200.0, 0.0);
        let id = crate::templates::catalog()[0].id.to_string();
        let r = e.apply_services(C::InsertTemplate { id: id.clone(), size: 1, landscape: false, accent: 0x1d8582ff, page: None }, 0.0, &store, &pdf);
        assert_eq!(r, EditReply::Index { value: 1 });
        assert_eq!(e.pages.len(), 2);
        assert_eq!(e.pages[1].size, PageSize::A4);
        assert_eq!(e.apply_services(C::InsertTemplate { id: id.clone(), size: 0, landscape: true, accent: 0, page: Some(0) }, 0.0, &store, &pdf), EditReply::Index { value: 0 });
        assert!(matches!(e.apply_services(C::InsertTemplate { id: "inexistant".into(), size: 0, landscape: false, accent: 0, page: None }, 0.0, &store, &pdf), EditReply::Error { .. }));
        pdf.load_note_assets(e.note.state(), &store);
        let EditReply::Files(files) = e.apply_services(C::ExportPageImages { format: 1, quality: 80, scale: 0.5, pages: Some(vec![0]) }, 0.0, &store, &pdf) else { panic!() };
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].mime, "image/jpeg");
        assert!(files[0].bytes.starts_with(&[0xFF, 0xD8]));
        // Les autres commandes passent par le même chemin.
        assert_eq!(e.apply_services(C::Title, 0.0, &store, &pdf), EditReply::Title { title: String::new() });
    }
}
