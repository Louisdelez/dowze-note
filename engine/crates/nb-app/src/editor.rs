//! Contrôleur de l'éditeur (`10-editeur.md`, `11` à `16`, `23-gestionnaire-pages.md`,
//! `32-regle.md`, `33-vue-zoom.md`, `35-laser.md`, `etats-ui.md` §1–§2).
//!
//! Chaîne : entrée de la plateforme ([`PointerEvent`], pixels de la vue) → `nb-ink`
//! (`StrokeBuilder`, gomme, sélection, formes) → ops `nb-model` (`Note::commit`) → journal
//! persisté (`NoteStore`) → `canvas` (synchronise `nb-render` à partir des ops).
//!
//! Aucune dépendance au GPU : la coquille dessine la couche en direct à partir de
//! [`EditorController::overlay`] et du trait en cours ([`EditorController::live_stroke`]).

use nb_ink::eraser::{whole_stroke_hits, EraserPath};
use nb_ink::laser::LaserTrail;
use nb_ink::model::{decode_ink, erase_payloads, ink_props};
use nb_ink::select::{HitGeometry, Selectable};
use nb_ink::shapes::{Recognized, RecognizeOptions};
use nb_ink::tools::{Ruler, RulerEdge, ZoomView};
use nb_ink::{vec2, InkConstants, InputSample, Prediction, Rect, StrokeBuilder, Vec2};
use nb_model::entities::{EntityBody, MetadataPatch, PagePatch, PageProps};
use nb_model::ids::{EntityId, PageId, SiteId};
use nb_model::note::{Note, NoteHeader};
use nb_model::op::{DeleteTarget, Payload};
use nb_model::values::{PageBackground, Paper, Point, ShapeGeometry, Size};

use crate::store::NoteStore;
use crate::toolbox::{EraserMode, SelectMode, ShapeKind, ToolInstance, ToolKind, Toolbox};
use std::collections::HashMap;

use crate::types::{Color, Insets, Layout, PageSize, PaperKind, PointerEvent, PointerKind, PointerPhase, PointerSample};
use crate::zoom;

/// Écart entre deux pages empilées (pt).
pub const PAGE_GAP: f32 = 24.0;
/// Marge au-dessus de la première page à l'ouverture (px, `noteScrollY = -32`).
pub const OPEN_TOP_MARGIN: f32 = 32.0;
/// Marge latérale pour l'ajustement en largeur (px).
pub const FIT_MARGIN: f32 = 24.0;
/// Navigateur de pages masqué 2 500 ms après la dernière activité.
pub const PAGE_NAVIGATOR_MS: f64 = 2500.0;
/// Bandeau « hors des pages » : 2 500 ms.
pub const BANNER_MS: f64 = 2500.0;
/// Défilement au clavier : 50 px par flèche.
pub const KEY_SCROLL_PX: f32 = 50.0;
/// Vignette de la note rafraîchie après ce nombre d'ops locales écrites (et à la fermeture).
pub const THUMBNAIL_EVERY_OPS: usize = 40;

/// Vue du canevas : origine (pt du document au coin haut-gauche) et zoom (px logiques / pt).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub origin: Vec2,
    pub zoom: f32,
    /// Taille de la vue en px logiques.
    pub size: (f32, f32),
}

impl Viewport {
    pub fn screen_to_doc(&self, x: f32, y: f32) -> Vec2 {
        vec2(self.origin.x + x / self.zoom, self.origin.y + y / self.zoom)
    }
    pub fn doc_to_screen(&self, p: Vec2) -> (f32, f32) {
        ((p.x - self.origin.x) * self.zoom, (p.y - self.origin.y) * self.zoom)
    }
    pub fn visible(&self) -> Rect {
        Rect::new(self.origin.x, self.origin.y, self.origin.x + self.size.0 / self.zoom, self.origin.y + self.size.1 / self.zoom)
    }
}

/// Page affichée.
#[derive(Clone, Debug, PartialEq)]
pub struct PageInfo {
    pub id: PageId,
    pub index: usize,
    /// Rectangle dans le document (pt).
    pub rect: Rect,
    pub paper: PaperKind,
    pub size: PageSize,
    pub bookmarked: bool,
}

/// Bloc de texte (affiché par la coquille par-dessus le canevas tant que `nb-text` n'est pas
/// branché au rendu).
#[derive(Clone, Debug, PartialEq)]
pub struct TextBoxView {
    pub id: EntityId,
    /// Rectangle à l'écran (px logiques).
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub text: String,
    pub font_size: f32,
}

/// Couche d'interface en direct (dessinée par le canevas, repère du document).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Overlay {
    pub lasso: Vec<Vec2>,
    pub rubber_band: Option<Rect>,
    pub selection: Option<Rect>,
    pub eraser: Option<(Vec2, f32)>,
    pub shape_preview: Option<(ShapeGeometry, Vec2, Color, f32)>,
    /// Traits qui seront effacés au relâchement (gomme « trait entier »).
    pub erase_preview: Vec<EntityId>,
    pub ruler: Option<Ruler>,
    pub zoom_frame: Option<Rect>,
    /// Rognage d'image en cours (image entière, zone gardée, poignées).
    pub crop: Option<crate::crop::CropOverlay>,
    /// Curseur du texte édité (pt du document).
    pub text_caret: Option<Rect>,
    /// Sélection du texte édité, une boîte par ligne.
    pub text_selection: Vec<Rect>,
    /// Occurrences de la recherche (`true` : courante).
    pub find_matches: Vec<(Rect, bool)>,
}

/// Bandeau transitoire.
#[derive(Clone, Debug, PartialEq)]
pub struct Banner {
    pub text: String,
    pub until_ms: f64,
}

/// Effet d'un événement, pour la coquille.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Effect {
    /// Le contenu a changé (ops émises).
    pub content_changed: bool,
    /// Bloc de texte créé (la coquille lui donne le focus).
    pub new_text_box: Option<EntityId>,
    /// Ouvrir la barre de sélection.
    pub selection_menu: bool,
    /// Lien touché (⌘ + clic) : la coquille l'ouvre.
    pub open_link: Option<String>,
    /// Un champ de texte existant passe en édition (curseur posé).
    pub text_focus: bool,
}

/// Geste en cours.
#[derive(Clone, Debug)]
pub(crate) enum Gesture {
    None,
    Ink { builder: Box<StrokeBuilder>, page: usize },
    Erase { last: Vec2, mode: EraserMode, radius: f32, whole: Vec<EntityId> },
    Lasso { mode: SelectMode, points: Vec<Vec2> },
    MoveSelection { start: Vec2, current: Vec2 },
    Shape { start: Vec2, current: Vec2, page: usize },
    Pan { last: (f32, f32) },
    Laser,
    /// Poignée de rognage tirée (l'état est dans `EditorController::crop`).
    Crop,
    /// Sélection de texte au pointeur (session de texte).
    #[cfg_attr(not(feature = "text"), allow(dead_code))]
    TextSelect,
}

/// Contrôleur d'une note ouverte.
pub struct EditorController {
    pub c: InkConstants,
    pub note: Note,
    pub note_id: nb_model::ids::Uuid,
    pub toolbox: Toolbox,
    pub viewport: Viewport,
    pub pages: Vec<PageInfo>,
    pub layout: Layout,
    pub selection: Vec<EntityId>,
    pub laser: LaserTrail,
    pub ruler: Option<Ruler>,
    ruler_edge: Option<RulerEdge>,
    pub zoom_view: Option<ZoomView>,
    pub(crate) gesture: Gesture,
    pub hover: Option<Vec2>,
    /// Réglages de l'éditeur.
    pub shape_detection: bool,
    pub prediction: bool,
    pub draw_with_mouse: bool,
    pub default_paper: PaperKind,
    pub default_size: PageSize,
    /// Fin du dernier trait (regroupement d'annulation : < 1 s → même étape).
    last_ink_end: Option<f64>,
    group_open: bool,
    persisted: usize,
    /// Rang du journal déjà remis aux autres vues de la note (`take_view_ops`).
    fan_seen: usize,
    ink_raw: InkRaw,
    /// Temps audio courant de la note (`None` hors enregistrement de cette note), fixé par la
    /// coquille avant chaque validation ([`EditorController::set_audio_time`]).
    pub audio_time: Option<i64>,
    /// Trait en cours : temps audio et instant (ms de l'entrée) du poser du stylet.
    stroke_audio: Option<(i64, f64)>,
    /// Marges de contenu de la vue (boîte à outils, zone sûre).
    pub insets: Insets,
    /// Ops locales écrites depuis la dernière vignette.
    pub ops_since_thumbnail: usize,
    /// Rang du journal jusqu'auquel l'index de recherche a vu les ops.
    index_seen: usize,
    /// Note en lecture seule (accès retiré par la synchronisation) : seules la vue, la
    /// navigation et la copie restent permises.
    pub read_only: bool,
    /// Révisions de cartes d'étude en cours (fonction `study`).
    pub study: crate::study::StudyState,
    /// Révision du contenu (ops) et de la vue (zoom, défilement, outils).
    pub revision: u64,
    pub view_revision: u64,
    pub banner: Option<Banner>,
    pub navigator_until: f64,
    seed: u32,
    last_shape: ShapeKind,
    pub(crate) clipboard: Vec<(nb_model::entities::PlacementState, EntityBody)>,
    /// Rognage d'image en cours.
    pub crop: Option<crate::crop::CropSession>,
    fitted: bool,
    /// Champ de texte en cours d'édition (zone, cellule, `BODY_TEXT`).
    pub editing_text: Option<EntityId>,
    /// Session d'édition du texte (`nb_text::TextEditor`).
    #[cfg(feature = "text")]
    pub text_session: Option<crate::text_edit::TextSession>,
    /// Service de texte partagé avec la coquille (polices, moteur) ; créé au besoin.
    #[cfg(feature = "text")]
    pub text_service: Option<std::rc::Rc<crate::text::TextService>>,
    /// Recherche dans la note (⌘F).
    #[cfg(feature = "text")]
    pub find: Option<crate::text_edit::NoteFind>,
    /// Dernier clic de l'outil Texte (instant, point, nombre de clics).
    #[cfg(feature = "text")]
    pub(crate) text_clicks: (f64, Vec2, u8),
    /// Conventions clavier du texte : Apple (⌘ principal, ⌥ par mot) ou autres (Ctrl).
    #[cfg(feature = "text")]
    pub text_keys_apple: bool,
    /// Change à chaque modification visible du texte (session, composition, recherche) : la
    /// couche texte du canevas se reconstruit.
    pub text_revision: u64,
}

fn page_rects(layout: Layout, sizes: &[(f32, f32)]) -> Vec<Rect> {
    match layout {
        Layout::Whiteboard => vec![Rect::new(-1.0e5, -1.0e5, 1.0e5, 1.0e5); sizes.len().min(1)],
        _ => {
            let gap = if layout == Layout::Pageless { 0.0 } else { PAGE_GAP };
            let width = sizes.iter().map(|s| s.0).fold(0.0, f32::max);
            let mut y = 0.0;
            sizes
                .iter()
                .map(|(w, h)| {
                    let x = (width - w) * 0.5;
                    let r = Rect::new(x, y, x + w, y + h);
                    y += h + gap;
                    r
                })
                .collect()
        }
    }
}

fn sample_of(s: &PointerSample, p: Vec2) -> InputSample {
    let mut i = InputSample::new(p.x, p.y, s.t);
    if s.kind == PointerKind::Pen {
        i.pressure = Some(s.pressure);
        i.kind = nb_ink::PointerKind::Pen;
        i.altitude = s.altitude;
        i.azimuth = s.azimuth;
        i.roll = s.roll;
        if s.estimation.is_some() {
            i.flags = i.flags.with(nb_ink::SampleFlags::ESTIMATED);
        }
    }
    i
}

/// Échantillons bruts du trait en cours, pour appliquer les propriétés définitives (iOS) : le
/// trait est rejoué à la levée avec les valeurs corrigées.
#[derive(Default)]
struct InkRaw {
    samples: Vec<InputSample>,
    /// Identifiant d'estimation → rang dans `samples`.
    estimates: HashMap<u32, usize>,
    corrected: bool,
}

impl InkRaw {
    fn push(&mut self, s: InputSample, estimation: Option<u32>) {
        if let Some(e) = estimation {
            self.estimates.insert(e, self.samples.len());
        }
        self.samples.push(s);
    }
}

/// Fond d'une nouvelle page (papier et format des réglages).
pub fn initial_background(c: &InkConstants, paper: PaperKind, size: PageSize) -> PageBackground {
    let (w, h) = size.points();
    PageBackground {
        paper: Some(Paper { flair: paper.to_model(), spacing: Some(c.paper_spacing), ..Paper::default() }),
        size: Size::new(w, h),
        ..PageBackground::default()
    }
}

/// Ops de création d'une note **à sa création locale** : fond par défaut et première page, sous
/// le site `site`. Jamais à l'ouverture (voir `EditorController::new`).
pub fn first_page_ops(note_id: nb_model::ids::Uuid, site: SiteId, paper: PaperKind, size: PageSize) -> Vec<nb_model::op::Op> {
    let mut note = Note::new(NoteHeader { note_id, created_at: crate::now_ms(), ..Default::default() }, site);
    note.set_time(crate::now_ms());
    let bg = initial_background(&InkConstants::default(), paper, size);
    note.commit_untracked(Payload::SetMetadata(Box::new(MetadataPatch { page_background: Some(bg.clone()), ..Default::default() })));
    note.commit_untracked(Payload::CreatePages { after: None, count: 1, props: PageProps { background: bg, bookmarked: false }.into() });
    note.log().iter().cloned().collect()
}

impl EditorController {
    /// Note neuve ou rouverte. Une note sans page reçoit une page au papier par défaut.
    pub fn new(mut note: Note, toolbox: Toolbox, default_paper: PaperKind, default_size: PageSize) -> Self {
        let c = InkConstants::default();
        let note_id = note.header().note_id;
        let persisted = note.log().len();
        let mut e = EditorController {
            c,
            note_id,
            toolbox,
            viewport: Viewport { origin: vec2(0.0, -OPEN_TOP_MARGIN), zoom: 1.0, size: (800.0, 600.0) },
            pages: Vec::new(),
            layout: Layout::Paged,
            selection: Vec::new(),
            laser: LaserTrail::new(c.laser_fade_ms),
            ruler: None,
            ruler_edge: None,
            zoom_view: None,
            gesture: Gesture::None,
            hover: None,
            shape_detection: true,
            prediction: true,
            draw_with_mouse: true,
            default_paper,
            default_size,
            last_ink_end: None,
            group_open: false,
            persisted,
            fan_seen: 0,
            ops_since_thumbnail: 0,
            index_seen: persisted,
            read_only: false,
            study: Default::default(),
            ink_raw: InkRaw::default(),
            audio_time: None,
            stroke_audio: None,
            insets: Insets::default(),
            revision: 1,
            view_revision: 1,
            banner: None,
            navigator_until: 0.0,
            seed: 0x9e37_79b9,
            last_shape: ShapeKind::Rectangle,
            clipboard: Vec::new(),
            crop: None,
            fitted: false,
            editing_text: None,
            #[cfg(feature = "text")]
            text_session: None,
            #[cfg(feature = "text")]
            text_service: None,
            #[cfg(feature = "text")]
            find: None,
            #[cfg(feature = "text")]
            text_clicks: (-1.0e9, Vec2::ZERO, 0),
            #[cfg(feature = "text")]
            text_keys_apple: !cfg!(any(windows, target_os = "linux", target_os = "android")),
            text_revision: 0,
            note: {
                note.set_time(crate::now_ms());
                note
            },
        };
        // Pas de première page à l'ouverture : elle est écrite à la création locale de la note
        // (`first_page_ops`). Ouvrir une note vide (partagée, pas encore synchronisée) ne doit rien
        // écrire, sinon chaque appareil ajouterait sa propre première page. Une note restée vide
        // reçoit une page au premier contenu (`ensure_page`).
        e.fan_seen = e.note.log().len();
        e.refresh_pages();
        e
    }

    /// Ajoute la première page d'une note encore vide (au premier contenu), sans entrée
    /// d'annulation. Renvoie `true` si une page a été créée.
    pub fn ensure_page(&mut self) -> bool {
        if self.note.state().page_count() > 0 || self.read_only {
            return false;
        }
        let bg = self.background_for(self.default_paper, self.default_size);
        if self.note.state().metadata.page_background.value.paper.is_none() && self.note.state().metadata.page_background.value.pdf.is_none() {
            self.note.commit_untracked(Payload::SetMetadata(Box::new(MetadataPatch { page_background: Some(bg.clone()), ..Default::default() })));
        }
        self.note.commit_untracked(Payload::CreatePages { after: None, count: 1, props: PageProps { background: bg, bookmarked: false }.into() });
        self.refresh_pages();
        self.bump();
        true
    }

    /// Ops locales émises depuis le dernier appel, à remettre aux autres vues de la même note
    /// sur cet appareil (`receive_from_view`). Toutes les vues d'une note partagent un site :
    /// une seule réplique par appareil, comme l'attend le serveur.
    pub fn take_view_ops(&mut self) -> Vec<nb_model::op::Op> {
        let log = self.note.log();
        let site = self.note.site();
        let from = self.fan_seen.min(log.len());
        let ops = log.iter().skip(from).filter(|o| o.id.site == site).cloned().collect();
        self.fan_seen = log.len();
        ops
    }

    /// Ops d'une autre vue de la même note (même site) : appliquées tout de suite, avant toute
    /// nouvelle op locale, pour que les rangs du site restent contigus.
    pub fn receive_from_view(&mut self, store: &dyn NoteStore, ops: Vec<nb_model::op::Op>) {
        if ops.is_empty() {
            return;
        }
        self.receive_remote(store, ops);
        self.fan_seen = self.note.log().len();
        self.bump();
    }

    /// Note vierge en mémoire (tests, invité).
    pub fn blank(site: SiteId) -> Self {
        let note = Note::new(NoteHeader { note_id: crate::types::new_uuid(), created_at: crate::now_ms(), ..Default::default() }, site);
        let mut e = EditorController::new(note, Toolbox::new(&InkConstants::default()), PaperKind::Lined, PageSize::Letter);
        e.ensure_page();
        e
    }

    fn background_for(&self, paper: PaperKind, size: PageSize) -> PageBackground {
        initial_background(&self.c, paper, size)
    }

    /// Temps audio des prochaines ops (`service.audio_time(note, now)` ; `None` hors
    /// enregistrement de cette note).
    pub fn set_audio_time(&mut self, t: Option<i64>) {
        self.audio_time = t;
        self.note.set_audio_time(t);
    }

    /// Des ops audio (enregistrement validé, montage) viennent d'être appliquées à la note.
    pub fn audio_ops_applied(&mut self) {
        self.bump();
    }

    /// Entités sous le point `p` (pt de document), de la plus haute à la plus basse.
    pub fn entities_at(&self, p: Vec2, tol: f32) -> Vec<EntityId> {
        let mut hits: Vec<(i64, EntityId)> = Vec::new();
        for s in self.selectables() {
            if !s.bounds.inflate(tol).contains(p) {
                continue;
            }
            let hit = match &s.geometry {
                nb_ink::select::HitGeometry::Polyline { points, radius, closed } => {
                    let r = radius + tol;
                    let n = points.len();
                    let near = (0..n.saturating_sub(1)).any(|i| seg_dist(p, points[i], points[i + 1]) <= r)
                        || (*closed && n > 2 && seg_dist(p, points[n - 1], points[0]) <= r)
                        || (n == 1 && points[0].distance(p) <= r);
                    near || (*closed && n > 2 && point_in_polygon(p, points))
                }
                nb_ink::select::HitGeometry::Polygon { points, border, .. } => {
                    let n = points.len();
                    n > 2 && (point_in_polygon(p, points) || (0..n).any(|i| seg_dist(p, points[i], points[(i + 1) % n]) <= border + tol))
                }
                _ => true,
            };
            if hit && !hits.iter().any(|(_, id)| *id == s.id) {
                hits.push((s.z, s.id));
            }
        }
        hits.sort_by_key(|h| std::cmp::Reverse(h.0));
        hits.into_iter().map(|(_, id)| id).collect()
    }

    pub(crate) fn bump(&mut self) {
        self.revision += 1;
        self.view_revision += 1;
    }

    pub(crate) fn bump_view(&mut self) {
        self.view_revision += 1;
    }

    /// Relit pages et disposition depuis l'état (après des ops de pages).
    pub fn refresh_pages(&mut self) {
        let st = self.note.state();
        self.layout = Layout::from_model(st.metadata.layout.value);
        #[allow(clippy::type_complexity)]
        let infos: Vec<(PageId, PageSize, PaperKind, bool, (f32, f32))> = st
            .pages()
            .map(|p| {
                let bg = &p.props.background.value;
                let (w, h) = if bg.size.width > 1.0 { (bg.size.width, bg.size.height) } else { (612.0, 792.0) };
                let (w, h) = if bg.quarter_turns % 2 == 1 { (h, w) } else { (w, h) };
                (p.id, PageSize::from_points(w, h), PaperKind::from_model(bg.paper.as_ref().and_then(|x| x.flair)), p.props.bookmarked.value, (w, h))
            })
            .collect();
        let sizes: Vec<(f32, f32)> = infos.iter().map(|i| i.4).collect();
        let rects = page_rects(self.layout, &sizes);
        self.pages = infos
            .into_iter()
            .enumerate()
            .map(|(i, (id, size, paper, bookmarked, _))| PageInfo { id, index: i, rect: rects.get(i).copied().unwrap_or(rects[0]), paper, size, bookmarked })
            .collect();
        if self.layout == Layout::Whiteboard {
            // Une seule surface infinie : toutes les pages partagent le même rectangle.
            for p in &mut self.pages {
                p.rect = rects[0];
            }
        }
        self.bump();
    }

    pub fn title(&self) -> String {
        self.note.state().metadata.title.value.clone()
    }

    /// Titre (200 caractères au plus).
    pub fn set_title(&mut self, t: &str) {
        let t: String = t.trim().chars().take(crate::library::TITLE_MAX).collect();
        if t != self.title() {
            self.close_group();
            self.note.commit(Payload::SetMetadata(Box::new(MetadataPatch { title: Some(t), ..Default::default() })));
            self.bump();
        }
    }

    // ------------------------------------------------------------------ vue

    /// Rectangle englobant du document.
    pub fn document_rect(&self) -> Rect {
        self.pages.iter().map(|p| p.rect).reduce(|a, b| a.union(&b)).unwrap_or(Rect::new(0.0, 0.0, 612.0, 792.0))
    }

    /// Échelle « largeur de page ajustée » (100 %).
    pub fn fit_zoom(&self) -> f32 {
        let w = self.pages.iter().map(|p| p.rect.width()).fold(0.0, f32::max).clamp(100.0, 2000.0);
        ((self.viewport.size.0 - self.insets.left - self.insets.right - 2.0 * FIT_MARGIN) / w).max(0.05)
    }

    pub fn zoom_percent(&self) -> f32 {
        zoom::percent_for_scale(self.viewport.zoom, self.fit_zoom())
    }

    /// Redimensionnement de la vue ; au premier appel, la page est ajustée en largeur et
    /// ouverte 32 px sous son bord supérieur.
    pub fn resize(&mut self, w: f32, h: f32) {
        if w < 10.0 || h < 10.0 {
            return;
        }
        let old_fit = self.fit_zoom();
        let pct = self.zoom_percent();
        self.viewport.size = (w, h);
        if !self.fitted {
            self.fitted = true;
            self.viewport.zoom = self.fit_zoom();
            let doc = self.document_rect();
            let first = self.pages.first().map(|p| p.rect).unwrap_or(doc);
            let cx = if self.layout == Layout::Whiteboard { 0.0 } else { (first.min.x + first.max.x) * 0.5 };
            let content_cx = self.insets.left + (w - self.insets.left - self.insets.right) * 0.5;
            self.viewport.origin = vec2(cx - content_cx / self.viewport.zoom, if self.layout == Layout::Whiteboard { 0.0 } else { first.min.y } - (self.insets.top + OPEN_TOP_MARGIN) / self.viewport.zoom);
        } else if (old_fit - self.fit_zoom()).abs() > 1e-6 {
            // Le haut de la vue reste en place (pas de saut vertical quand la vue se rétrécit).
            let top = self.viewport.origin.y;
            self.set_zoom_percent(pct, None);
            self.viewport.origin.y = top;
            self.clamp_scroll();
            // La largeur de la vue a changé (panneau latéral, vue partagée) : page recentrée.
            if self.layout != Layout::Whiteboard && pct <= 100.5 {
                let r = self.current_page_rect();
                let content_cx = self.insets.left + (w - self.insets.left - self.insets.right) * 0.5;
                self.viewport.origin.x = (r.min.x + r.max.x) * 0.5 - content_cx / self.viewport.zoom;
            }
        }
        self.bump_view();
    }

    /// Marges de contenu (boîte à outils ancrée, zone sûre) : l'ajustement en largeur, la
    /// position d'ouverture et le défilement les respectent.
    pub fn set_insets(&mut self, insets: Insets) {
        if self.insets == insets {
            return;
        }
        let pct = self.zoom_percent();
        self.insets = insets;
        if self.fitted {
            self.set_zoom_percent(pct, None);
            self.clamp_scroll();
        }
        self.bump_view();
    }

    /// Redimensionnement avec marges de contenu.
    pub fn resize_with_insets(&mut self, w: f32, h: f32, insets: Insets) {
        self.insets = insets;
        self.resize(w, h);
    }

    /// Corrige les propriétés estimées d'un échantillon déjà envoyé (iOS
    /// `touchesEstimatedPropertiesUpdated`) : `estimation` est l'identifiant reçu dans
    /// [`PointerSample::estimation`]. Appliqué au trait en cours (rejoué à la levée) ; renvoie
    /// `false` si l'échantillon n'appartient plus au trait en cours (correction arrivée trop tard).
    pub fn update_estimated(&mut self, estimation: u32, pressure: Option<f32>, altitude: Option<f32>, azimuth: Option<f32>) -> bool {
        if !matches!(self.gesture, Gesture::Ink { .. }) {
            return false;
        }
        let Some(&i) = self.ink_raw.estimates.get(&estimation) else { return false };
        let s = &mut self.ink_raw.samples[i];
        if pressure.is_some() {
            s.pressure = pressure;
        }
        if altitude.is_some() {
            s.altitude = altitude;
        }
        if azimuth.is_some() {
            s.azimuth = azimuth;
        }
        self.ink_raw.estimates.remove(&estimation);
        self.ink_raw.corrected = true;
        true
    }

    /// Zoom à un pourcentage autour d'un point de la vue (centre par défaut).
    pub fn set_zoom_percent(&mut self, percent: f32, around: Option<(f32, f32)>) {
        let s = zoom::scale_for_percent(percent, self.fit_zoom());
        self.set_zoom_scale(s, around);
    }

    fn set_zoom_scale(&mut self, s: f32, around: Option<(f32, f32)>) {
        let fit = self.fit_zoom();
        let s = zoom::clamp_scale(s, fit);
        let (ax, ay) = around.unwrap_or((self.viewport.size.0 * 0.5, self.viewport.size.1 * 0.5));
        let anchor = self.viewport.screen_to_doc(ax, ay);
        self.viewport.zoom = s;
        self.viewport.origin = vec2(anchor.x - ax / s, anchor.y - ay / s);
        self.clamp_scroll();
        self.bump_view();
    }

    /// Zoom continu (pincement, ⌘ + molette).
    pub fn zoom_by(&mut self, factor: f32, around: (f32, f32)) {
        let s = self.viewport.zoom * factor;
        self.set_zoom_scale(s, Some(around));
    }

    /// Boutons − / + : cran suivant.
    pub fn zoom_step(&mut self, dir: i32) {
        let p = zoom::step(self.zoom_percent(), dir);
        self.set_zoom_percent(p, None);
    }

    /// ⌘0 : 100 % (largeur ajustée), centré horizontalement.
    pub fn zoom_reset(&mut self) {
        self.set_zoom_percent(100.0, None);
        let first = self.current_page_rect();
        self.viewport.origin.x = (first.min.x + first.max.x) * 0.5 - self.viewport.size.0 * 0.5 / self.viewport.zoom;
        self.bump_view();
    }

    /// Défilement en px de la vue.
    pub fn scroll_by(&mut self, dx: f32, dy: f32, now: f64) {
        self.viewport.origin = self.viewport.origin + vec2(dx / self.viewport.zoom, dy / self.viewport.zoom);
        self.clamp_scroll();
        self.navigator_until = now + PAGE_NAVIGATOR_MS;
        self.bump_view();
    }

    fn clamp_scroll(&mut self) {
        if self.layout == Layout::Whiteboard {
            return;
        }
        let doc = self.document_rect();
        let v = self.viewport;
        let ins = self.insets;
        let vw = (v.size.0 - ins.left - ins.right).max(1.0) / v.zoom;
        let vh = v.size.1 / v.zoom;
        let margin = 200.0 / v.zoom;
        let (left, top) = (ins.left / v.zoom, ins.top / v.zoom);
        let (minx, maxx) = if vw >= doc.width() + 2.0 * margin {
            let c = (doc.min.x + doc.max.x) * 0.5 - vw * 0.5 - left;
            (c, c)
        } else {
            (doc.min.x - margin - left, doc.max.x + margin - vw - left)
        };
        let miny = doc.min.y - OPEN_TOP_MARGIN / v.zoom - top - margin;
        let maxy = (doc.max.y + margin - vh).max(miny);
        self.viewport.origin.x = self.viewport.origin.x.clamp(minx.min(maxx), maxx.max(minx));
        self.viewport.origin.y = self.viewport.origin.y.clamp(miny, maxy);
    }

    /// Page sous le centre de la vue (navigateur de pages).
    pub fn current_page(&self) -> usize {
        let v = self.viewport.visible();
        let cy = (v.min.y + v.max.y) * 0.5;
        self.pages.iter().position(|p| cy <= p.rect.max.y + PAGE_GAP * 0.5).unwrap_or(self.pages.len().saturating_sub(1))
    }

    fn current_page_rect(&self) -> Rect {
        self.pages.get(self.current_page()).map(|p| p.rect).unwrap_or(self.document_rect())
    }

    /// Aller à la page `index` (borné), haut de page 32 px sous le haut de la vue.
    pub fn go_to_page(&mut self, index: usize, now: f64) {
        if let Some(p) = self.pages.get(index.min(self.pages.len().saturating_sub(1))) {
            self.viewport.origin.y = p.rect.min.y - OPEN_TOP_MARGIN / self.viewport.zoom;
            self.clamp_scroll();
            self.navigator_until = now + PAGE_NAVIGATOR_MS;
            self.bump_view();
        }
    }

    /// Page précédente / suivante.
    pub fn page_step(&mut self, dir: i32, now: f64) {
        let i = (self.current_page() as i32 + dir).clamp(0, self.pages.len() as i32 - 1) as usize;
        self.go_to_page(i, now);
    }

    /// Navigateur visible (2 500 ms après la dernière activité, ou survolé).
    pub fn navigator_visible(&self, now: f64, hovered: bool) -> bool {
        hovered || now < self.navigator_until
    }

    // ------------------------------------------------------------------ pages

    pub(crate) fn page_at_doc(&self, p: Vec2) -> usize {
        if let Some(i) = self.pages.iter().position(|pg| pg.rect.contains(p)) {
            return i;
        }
        // Le plus proche verticalement.
        self.pages
            .iter()
            .enumerate()
            .min_by(|a, b| {
                let d = |r: &Rect| if p.y < r.min.y { r.min.y - p.y } else if p.y > r.max.y { p.y - r.max.y } else { 0.0 };
                d(&a.1.rect).total_cmp(&d(&b.1.rect))
            })
            .map(|(i, _)| i)
            .unwrap_or(0)
    }

    pub(crate) fn page_origin(&self, page: PageId) -> Vec2 {
        self.pages.iter().find(|p| p.id == page).map(|p| p.rect.min).unwrap_or(Vec2::ZERO)
    }

    /// Ajoute une page après `after` (défaut : page courante) avec le papier de la note.
    pub fn add_page(&mut self, after: Option<usize>, now: f64) -> usize {
        self.close_group();
        let after = after.unwrap_or_else(|| self.current_page());
        let bg = self.pages.get(after).and_then(|p| self.note.state().pages().find(|v| v.id == p.id).map(|v| v.props.background.value.clone())).unwrap_or_else(|| self.background_for(self.default_paper, self.default_size));
        let bg = PageBackground { pdf: None, ..bg };
        self.note.add_pages(Some(after), 1, PageProps { background: bg, bookmarked: false });
        self.refresh_pages();
        self.go_to_page(after + 1, now);
        after + 1
    }

    /// Supprime une page (au moins une page reste).
    pub fn delete_page(&mut self, index: usize) -> bool {
        if self.pages.len() <= 1 {
            return false;
        }
        let Some(p) = self.pages.get(index).map(|p| p.id) else { return false };
        self.close_group();
        self.note.set_deleted(vec![DeleteTarget::Page(p)], true);
        self.selection.clear();
        self.refresh_pages();
        true
    }

    /// Réordonne (gestionnaire de pages).
    pub fn move_page(&mut self, from: usize, to: usize) -> bool {
        self.close_group();
        let ok = self.note.move_page(from, to).is_some();
        if ok {
            self.refresh_pages();
        }
        ok
    }

    /// Duplique une page (fond seulement ; le contenu est recopié).
    pub fn duplicate_page(&mut self, index: usize) -> bool {
        let Some(src) = self.pages.get(index).map(|p| p.id) else { return false };
        self.close_group();
        let bg = self.note.state().pages().find(|v| v.id == src).map(|v| v.props.background.value.clone()).unwrap_or_default();
        self.note.undo_manager().begin_group();
        let new_page = self.note.add_pages(Some(index), 1, PageProps { background: bg, bookmarked: false });
        let ents: Vec<(nb_model::entities::PlacementState, EntityBody)> = self
            .note
            .state()
            .entities_on_page(src)
            .iter()
            .filter_map(|e| Some((e.placement.clone()?, e.body.clone())))
            .collect();
        for (pl, body) in ents {
            if let Some(Payload::CreateInk { mut placement, props }) = nb_ink::model::duplicate(&pl, &body, Vec2::ZERO) {
                placement.page = new_page;
                self.note.commit(Payload::CreateInk { placement, props });
            } else if let Some(Payload::CreateShape { mut placement, props }) = nb_ink::model::duplicate(&pl, &body, Vec2::ZERO) {
                placement.page = new_page;
                self.note.commit(Payload::CreateShape { placement, props });
            }
        }
        self.note.undo_manager().end_group();
        self.refresh_pages();
        true
    }

    pub fn toggle_bookmark(&mut self, index: usize) {
        if let Some(p) = self.pages.get(index) {
            let (id, b) = (p.id, p.bookmarked);
            self.close_group();
            self.note.commit(Payload::ModifyPages { pages: vec![id], patch: Box::new(PagePatch { bookmarked: Some(!b), ..Default::default() }), move_to: None });
            self.refresh_pages();
        }
    }

    /// Papier d'une page (`Some(i)`) ou de toutes les pages (et des pages futures).
    pub fn set_paper(&mut self, page: Option<usize>, paper: PaperKind, size: PageSize) {
        self.close_group();
        let targets: Vec<PageId> = match page {
            Some(i) => self.pages.get(i).map(|p| vec![p.id]).unwrap_or_default(),
            None => self.pages.iter().map(|p| p.id).collect(),
        };
        let bg = self.background_for(paper, size);
        self.note.undo_manager().begin_group();
        if page.is_none() {
            self.default_paper = paper;
            self.default_size = size;
            self.note.commit(Payload::SetMetadata(Box::new(MetadataPatch { page_background: Some(bg.clone()), ..Default::default() })));
        }
        if !targets.is_empty() {
            self.note.commit(Payload::ModifyPages { pages: targets, patch: Box::new(PagePatch { background: Some(bg), ..Default::default() }), move_to: None });
        }
        self.note.undo_manager().end_group();
        self.refresh_pages();
    }

    /// Disposition (après confirmation dans la coquille).
    pub fn set_layout(&mut self, l: Layout) {
        if l == self.layout {
            return;
        }
        self.close_group();
        self.note.commit(Payload::SetMetadata(Box::new(MetadataPatch { layout: Some(l.to_model()), ..Default::default() })));
        self.refresh_pages();
        self.fitted = false;
        let (w, h) = self.viewport.size;
        self.resize(w, h);
    }

    // ------------------------------------------------------------------ outils

    /// L'outil actif a changé : le geste en cours est abandonné.
    pub fn tool_changed(&mut self) {
        self.crop = None;
        #[cfg(feature = "text")]
        if self.toolbox.active_kind() != ToolKind::Text {
            self.text_end();
        }
        if !matches!(self.toolbox.active_kind(), ToolKind::Lasso) {
            self.selection.clear();
        }
        self.gesture = Gesture::None;
        self.bump_view();
    }

    pub fn toggle_ruler(&mut self) {
        self.ruler = match self.ruler {
            Some(_) => None,
            None => {
                let v = self.viewport.visible();
                Some(Ruler { center: vec2((v.min.x + v.max.x) * 0.5, (v.min.y + v.max.y) * 0.5), angle: 0.0, ..Ruler::default() })
            }
        };
        self.bump_view();
    }

    pub fn toggle_zoom_view(&mut self) {
        self.zoom_view = match self.zoom_view {
            Some(_) => None,
            None => {
                let p = self.current_page_rect();
                let m = self.c.page_margin;
                let w = 180.0;
                let ratio = (self.viewport.size.0 - 24.0) / (self.viewport.size.1 * 0.3).clamp(80.0, 320.0);
                let top = p.min.y + 100.0;
                Some(ZoomView::new(Rect::new(p.min.x + m, top, p.min.x + m + w, top + w / ratio), (self.viewport.size.0 - 24.0, (self.viewport.size.1 * 0.3).clamp(80.0, 320.0)), p.min.x + m, p.max.x - m))
            }
        };
        self.bump_view();
    }

    /// Panneau de la vue Zoom (px logiques), en bas de la vue.
    pub fn zoom_panel(&self) -> Option<crate::types::Rect> {
        self.zoom_view.map(|_| {
            let (w, h) = self.viewport.size;
            let ph = (h * 0.3).clamp(80.0, 320.0);
            crate::types::Rect { x: 12.0, y: h - ph - 12.0, w: w - 24.0, h: ph }
        })
    }

    /// Point de la vue → document, en passant par le panneau de la vue Zoom s'il est dessous.
    pub fn screen_to_doc(&self, x: f32, y: f32) -> Vec2 {
        if let (Some(z), Some(p)) = (self.zoom_view, self.zoom_panel()) {
            if p.contains(crate::types::Point { x, y }) {
                return z.panel_to_page(vec2(x - p.x, y - p.y));
            }
        }
        self.viewport.screen_to_doc(x, y)
    }

    fn active(&self) -> ToolInstance {
        self.toolbox.active().clone()
    }

    // ------------------------------------------------------------------ entrées

    /// Événement de pointeur (pixels logiques de la vue du canevas).
    pub fn pointer(&mut self, ev: &PointerEvent, now: f64) -> Effect {
        self.note.set_time(crate::now_ms());
        let mut fx = Effect::default();
        let Some(last) = ev.samples.last().copied() else { return fx };
        let (vp, zv, panel) = (self.viewport, self.zoom_view, self.zoom_panel());
        let doc = move |s: &PointerSample| -> Vec2 {
            if let (Some(z), Some(p)) = (zv, panel) {
                if p.contains(crate::types::Point { x: s.x, y: s.y }) {
                    return z.panel_to_page(vec2(s.x - p.x, s.y - p.y));
                }
            }
            vp.screen_to_doc(s.x, s.y)
        };
        let p = doc(&last);
        self.hover = Some(p);
        let tool = self.active();
        let pan_with_mouse = !self.draw_with_mouse && last.kind == PointerKind::Mouse;
        match ev.phase {
            PointerPhase::Down => {
                // Rognage d'image : poignées, ou toucher hors de la zone gardée = appliquer.
                if let Some(s) = self.crop.as_mut() {
                    let tol = 14.0 / self.viewport.zoom.max(0.01);
                    if let Some(h) = s.hit(p, tol) {
                        let l = s.frame.to_local(p);
                        s.drag = Some((h, l, s.visible));
                        self.gesture = Gesture::Crop;
                    } else {
                        let l = s.frame.to_local(p);
                        if !s.visible.contains(l) {
                            fx.content_changed = self.commit_crop();
                            fx.selection_menu = !self.selection.is_empty();
                        }
                    }
                    self.bump_view();
                    return fx;
                }
                #[cfg(feature = "text")]
                {
                    // ⌘ + clic sur un lien : ouvert, quel que soit l'outil.
                    if ev.command && tool.kind != ToolKind::Text {
                        if let Some(url) = self.link_at(p) {
                            fx.open_link = Some(url);
                            return fx;
                        }
                    }
                    if tool.kind != ToolKind::Text && self.text_session.is_some() {
                        self.text_end();
                    }
                }
                // Vue Zoom : un trait commencé dans le panneau est converti en repère page.
                if tool.kind == ToolKind::Hand || pan_with_mouse {
                    self.gesture = Gesture::Pan { last: (last.x, last.y) };
                    return fx;
                }
                if self.pages.is_empty() && matches!(tool.kind, ToolKind::Pen | ToolKind::Pencil | ToolKind::Highlighter | ToolKind::Calligraphy | ToolKind::Tape | ToolKind::Shapes | ToolKind::Text) {
                    self.ensure_page();
                }
                if self.pages.is_empty() {
                    return fx;
                }
                match tool.kind {
                    ToolKind::Pen | ToolKind::Pencil | ToolKind::Highlighter | ToolKind::Calligraphy | ToolKind::Tape => {
                        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                        let Some(mut brush) = tool.brush(&self.c, self.seed) else { return fx };
                        brush.straighten_on_hold = true;
                        let page = self.page_at_doc(p);
                        let mut first = sample_of(&last, p);
                        if let Some(r) = self.ruler {
                            self.ruler_edge = r.capture_edge(p, brush.width);
                            if let Some(e) = self.ruler_edge {
                                let q = r.snap_to_edge(p, e, brush.width * 1.29);
                                first.x = q.x;
                                first.y = q.y;
                            }
                        }
                        self.ink_raw = InkRaw::default();
                        self.ink_raw.push(first, last.estimation);
                        self.stroke_audio = self.audio_time.map(|a| (a, first.t));
                        let mut b = StrokeBuilder::begin(brush, &self.c, &first);
                        b.set_prediction(if self.prediction { Prediction::Auto } else { Prediction::Off });
                        self.gesture = Gesture::Ink { builder: Box::new(b), page };
                    }
                    ToolKind::Laser => {
                        self.laser.push(p, last.t);
                        self.gesture = Gesture::Laser;
                    }
                    ToolKind::Eraser => {
                        self.close_group();
                        let radius = tool.style.width * 0.5;
                        self.note.undo_manager().begin_group();
                        self.gesture = Gesture::Erase { last: p, mode: tool.style.eraser, radius, whole: Vec::new() };
                        self.erase_segment(p, p, &mut fx);
                    }
                    ToolKind::Lasso => {
                        if self.selection_bounds().is_some_and(|b| b.contains(p)) {
                            self.gesture = Gesture::MoveSelection { start: p, current: p };
                        } else {
                            self.selection.clear();
                            self.gesture = Gesture::Lasso { mode: tool.style.select, points: vec![p] };
                        }
                    }
                    ToolKind::Shapes => {
                        let page = self.page_at_doc(p);
                        self.gesture = Gesture::Shape { start: p, current: p, page };
                    }
                    ToolKind::Text => {
                        #[cfg(feature = "text")]
                        {
                            let o = self.text_pointer_down(p, ev.shift, ev.command, now);
                            if o.hit {
                                fx.open_link = o.open_link;
                                fx.content_changed = o.changed;
                                fx.text_focus = true;
                                self.gesture = Gesture::TextSelect;
                                return fx;
                            }
                            self.text_end();
                        }
                        let id = self.create_text_box(p);
                        // La nouvelle zone passe en édition (la coquille lui donne le focus).
                        self.editing_text = Some(id);
                        #[cfg(feature = "text")]
                        self.text_begin(crate::text_edit::FieldTarget::Block(id));
                        fx.new_text_box = Some(id);
                        fx.content_changed = true;
                    }
                    _ => {}
                }
            }
            PointerPhase::Move => {
                let gesture = std::mem::replace(&mut self.gesture, Gesture::None);
                self.gesture = match gesture {
                    Gesture::Pan { last: l } => {
                        self.scroll_by(l.0 - last.x, l.1 - last.y, now);
                        Gesture::Pan { last: (last.x, last.y) }
                    }
                    Gesture::Ink { mut builder, page } => {
                        let co: Vec<InputSample> = ev.samples.iter().map(|s| self.snap(sample_of(s, doc(s)), builder.brush().width)).collect();
                        let pr: Vec<InputSample> = ev.predicted.iter().map(|s| self.snap(sample_of(s, doc(s)), builder.brush().width)).collect();
                        for (smp, src) in co.iter().zip(&ev.samples) {
                            self.ink_raw.push(*smp, src.estimation);
                        }
                        builder.add_event(&co, &pr);
                        Gesture::Ink { builder, page }
                    }
                    Gesture::Laser => {
                        for s in &ev.samples {
                            self.laser.push(doc(s), s.t);
                        }
                        Gesture::Laser
                    }
                    Gesture::Erase { last: prev, mode, radius, whole } => {
                        self.gesture = Gesture::Erase { last: prev, mode, radius, whole };
                        let step = (self.c.eraser_decimation_factor * radius * 2.0).max(1.0);
                        let mut a = prev;
                        for s in &ev.samples {
                            let q = doc(s);
                            if q.distance(a) >= step {
                                self.erase_segment(a, q, &mut fx);
                                a = q;
                            }
                        }
                        if let Gesture::Erase { last, .. } = &mut self.gesture {
                            *last = a;
                        }
                        std::mem::replace(&mut self.gesture, Gesture::None)
                    }
                    Gesture::Lasso { mode, mut points } => {
                        match mode {
                            SelectMode::Freehand => {
                                for s in &ev.samples {
                                    nb_ink::select::lasso_push(&mut points, doc(s));
                                }
                            }
                            SelectMode::Rectangle => {
                                points.truncate(1);
                                points.push(p);
                            }
                        }
                        Gesture::Lasso { mode, points }
                    }
                    Gesture::MoveSelection { start, .. } => Gesture::MoveSelection { start, current: p },
                    Gesture::Crop => {
                        if let Some(s) = self.crop.as_mut() {
                            if let Some((h, start, orig)) = s.drag {
                                let l = s.frame.to_local(p);
                                s.visible = crate::crop::drag(orig, s.full, h, l - start);
                            }
                        }
                        Gesture::Crop
                    }
                    Gesture::Shape { start, page, .. } => Gesture::Shape { start, current: p, page },
                    Gesture::TextSelect => {
                        #[cfg(feature = "text")]
                        self.text_pointer_drag(p);
                        Gesture::TextSelect
                    }
                    g => g,
                };
                self.bump_view();
            }
            PointerPhase::Up | PointerPhase::Cancel => {
                let cancel = ev.phase == PointerPhase::Cancel;
                let gesture = std::mem::replace(&mut self.gesture, Gesture::None);
                match gesture {
                    Gesture::Ink { mut builder, page } if !cancel => {
                        for s in &ev.samples {
                            let smp = self.snap(sample_of(s, doc(s)), builder.brush().width);
                            self.ink_raw.push(smp, s.estimation);
                            builder.add(&smp);
                        }
                        let raw = std::mem::take(&mut self.ink_raw);
                        let stroke = if raw.corrected && !builder.is_straightened() && !raw.samples.is_empty() {
                            // Propriétés définitives reçues : trait rejoué avec les valeurs corrigées.
                            let mut b = StrokeBuilder::begin(*builder.brush(), &self.c, &raw.samples[0]);
                            for smp in &raw.samples[1..] {
                                b.add(smp);
                            }
                            b.finish()
                        } else {
                            builder.finish()
                        };
                        let last_pt = stroke.points.last().map(|q| q.pos);
                        self.commit_stroke(stroke, page, last.t);
                        if let (Some(z), Some(l)) = (self.zoom_view.as_mut(), last_pt) {
                            z.after_stroke(l);
                        }
                        fx.content_changed = true;
                    }
                    Gesture::Laser => self.laser.lift(last.t),
                    Gesture::Erase { last: prev, mode, radius, whole } => {
                        self.gesture = Gesture::Erase { last: prev, mode, radius, whole };
                        if !cancel && prev.distance(p) > 0.0 {
                            self.erase_segment(prev, p, &mut fx);
                        }
                        if let Gesture::Erase { whole, .. } = std::mem::replace(&mut self.gesture, Gesture::None) {
                            if !whole.is_empty() && !cancel {
                                let targets = whole.into_iter().map(DeleteTarget::Entity).collect();
                                self.note.commit(Payload::SetDeleted { delete: targets, revive: Vec::new() });
                                fx.content_changed = true;
                            }
                        }
                        self.note.undo_manager().end_group();
                        self.revision += 1;
                    }
                    Gesture::Lasso { mode, points } if !cancel => {
                        self.selection = self.select_with(mode, &points);
                        fx.selection_menu = !self.selection.is_empty();
                    }
                    Gesture::MoveSelection { start, .. } if !cancel => {
                        let d = p - start;
                        if d.length() > 0.01 {
                            self.close_group();
                            let ids = self.selection.clone();
                            self.note.translate(&ids, d.x, d.y);
                            self.check_out_of_bounds(now);
                            fx.content_changed = true;
                        }
                        fx.selection_menu = true;
                    }
                    Gesture::Shape { start, page, .. } if !cancel => {
                        fx.content_changed = self.commit_drawn_shape(start, p, page);
                    }
                    Gesture::TextSelect => {
                        #[cfg(feature = "text")]
                        self.text_pointer_up();
                    }
                    Gesture::Crop => {
                        if let Some(s) = self.crop.as_mut() {
                            if cancel {
                                if let Some((_, _, orig)) = s.drag {
                                    s.visible = orig;
                                }
                            }
                            s.drag = None;
                        }
                    }
                    _ => {}
                }
                self.ruler_edge = None;
                self.bump();
            }
        }
        fx
    }

    fn snap(&self, mut s: InputSample, width: f32) -> InputSample {
        if let (Some(r), Some(e)) = (self.ruler, self.ruler_edge) {
            let q = r.snap_to_edge(s.pos(), e, width * 1.29);
            s.x = q.x;
            s.y = q.y;
        }
        s
    }

    /// Tâches d'image : maintien → ligne droite ou forme parfaite, laser. Renvoie vrai s'il faut
    /// redessiner en continu.
    pub fn tick(&mut self, now: f64) -> bool {
        let mut animate = false;
        if let Gesture::Ink { builder, page } = &mut self.gesture {
            builder.update_hold(now);
            animate = true;
            let pen_like = matches!(builder.brush().tool, nb_ink::Tool::Pen | nb_ink::Tool::Pencil);
            if self.shape_detection && pen_like && builder.held(now) {
                let pts: Vec<Vec2> = builder.points().iter().map(|p| p.pos).collect();
                if let Some(rec) = nb_ink::shapes::recognize(&pts, &RecognizeOptions::default()) {
                    let brush = *builder.brush();
                    let page = *page;
                    self.gesture = Gesture::None;
                    self.commit_shape(rec, &brush, page);
                    self.bump();
                }
            }
        }
        self.laser.prune(now);
        animate || !self.laser.is_empty()
    }

    /// Regroupement d'annulation : un trait commencé moins de 1 s après la fin du précédent
    /// rejoint la même étape.
    fn commit_stroke(&mut self, mut stroke: nb_ink::Stroke, page: usize, t_end: f64) {
        let Some(pg) = self.pages.get(page) else { return };
        let (pid, origin) = (pg.id, pg.rect.min);
        for q in &mut stroke.points {
            q.pos = q.pos - origin;
        }
        let t0 = stroke.points.first().map(|q| q.t).unwrap_or(t_end);
        let grouped = self.group_open && self.last_ink_end.is_some_and(|t| t0 - t >= 0.0 && t0 - t < self.c.undo_group_ink_ms as f64);
        if !grouped {
            self.close_group();
            self.note.undo_manager().begin_group();
            self.group_open = true;
        }
        let tape = if stroke.brush.tool == nb_ink::Tool::Tape { Some(stroke.brush.tape_pattern as i8) } else { None };
        let mut payload = nb_ink::model::create_ink(pid, &stroke, None, tape, &self.c);
        // Audio : temps du poser du stylet et durée du tracé (levée − poser).
        match self.stroke_audio.take() {
            Some((at, t_down)) => {
                if let nb_model::op::Payload::CreateInk { props, .. } = &mut payload {
                    props.audio_duration = Some((t_end - t_down).max(0.0).round().min(u32::MAX as f64) as u32);
                }
                self.note.set_audio_time(Some(at));
                self.note.commit(payload);
                self.note.set_audio_time(self.audio_time);
            }
            None => {
                self.note.commit(payload);
            }
        }
        self.last_ink_end = stroke.points.last().map(|q| q.t).or(Some(t_end));
        self.revision += 1;
    }

    /// Ferme le groupe d'annulation ouvert (toute autre action).
    pub(crate) fn close_group(&mut self) {
        if self.group_open {
            self.note.undo_manager().end_group();
            self.group_open = false;
        }
        self.last_ink_end = None;
    }

    fn commit_shape(&mut self, mut rec: Recognized, brush: &nb_ink::Brush, page: usize) {
        let Some(pg) = self.pages.get(page) else { return };
        let (pid, origin) = (pg.id, pg.rect.min);
        rec.origin = rec.origin - origin;
        self.close_group();
        self.note.commit(nb_ink::model::create_shape(pid, &rec, brush, None));
        self.revision += 1;
    }

    /// Outil Formes : glisser de `a` à `b`.
    fn commit_drawn_shape(&mut self, a: Vec2, b: Vec2, page: usize) -> bool {
        if a.distance(b) < 3.0 {
            return false;
        }
        let tool = self.active();
        let Some(mut brush) = tool.brush(&self.c, 0) else { return false };
        brush.width = tool.style.width;
        let Some((geometry, origin)) = shape_geometry(tool.style.shape, tool.style.polygon_sides, a, b) else { return false };
        let kind = match tool.style.shape {
            ShapeKind::Line => nb_ink::shapes::ShapeKind::Line,
            ShapeKind::Arrow => nb_ink::shapes::ShapeKind::Arrow,
            ShapeKind::Ellipse => nb_ink::shapes::ShapeKind::Ellipse,
            ShapeKind::Triangle => nb_ink::shapes::ShapeKind::Triangle,
            ShapeKind::Star => nb_ink::shapes::ShapeKind::Star,
            ShapeKind::Diamond => nb_ink::shapes::ShapeKind::Diamond,
            ShapeKind::Polygon => nb_ink::shapes::ShapeKind::Polygon(tool.style.polygon_sides.clamp(5, 8)),
            ShapeKind::Rectangle => nb_ink::shapes::ShapeKind::Rectangle,
        };
        let rec = Recognized { kind, origin, rotation: 0.0, geometry };
        let Some(pg) = self.pages.get(page) else { return false };
        let (pid, po) = (pg.id, pg.rect.min);
        self.close_group();
        let mut rec = rec;
        rec.origin = rec.origin - po;
        self.note.commit(nb_ink::model::create_shape(pid, &rec, &brush, tool.style.fill.map(|c| c.to_ink())));
        if tool.style.shape == ShapeKind::Arrow {
            self.toolbox.shape_used(self.last_shape);
        } else {
            self.last_shape = tool.style.shape;
        }
        self.revision += 1;
        true
    }

    /// Aperçu de la forme en cours (outil Formes).
    fn shape_preview(&self) -> Option<(ShapeGeometry, Vec2, Color, f32)> {
        if let Gesture::Shape { start, current, .. } = &self.gesture {
            let t = self.toolbox.active();
            let (g, o) = shape_geometry(t.style.shape, t.style.polygon_sides, *start, *current)?;
            return Some((g, o, t.style.color, t.style.width));
        }
        None
    }

    // ------------------------------------------------------------------ gomme

    /// Encres vivantes décodées en repère document : (id, trait, contour exact).
    fn inks_in(&self, area: Rect) -> Vec<(EntityId, nb_ink::model::DecodedInk, PageId)> {
        let st = self.note.state();
        let mut out = Vec::new();
        for e in st.live_entities() {
            let (EntityBody::Ink(ink), Some(pl)) = (&e.body, &e.placement) else { continue };
            if pl.locked.value {
                continue;
            }
            let o = self.page_origin(pl.page.value);
            let mut placement = pl.clone();
            placement.origin.value = Point::new(pl.origin.value.x + o.x, pl.origin.value.y + o.y);
            let Ok(d) = decode_ink(&ink_props(ink), &placement, &self.c) else { continue };
            let b = d.strokes.iter().map(|s| s.bounds()).reduce(|a, b| a.union(&b)).unwrap_or(Rect::EMPTY);
            let b = match &d.custom {
                Some(sh) => nb_ink::boolean::shapes_bounds(sh).union(&b),
                None => b,
            };
            if b.intersects(&area) {
                out.push((e.id, d, pl.page.value));
            }
        }
        out
    }

    fn erase_segment(&mut self, a: Vec2, b: Vec2, fx: &mut Effect) {
        let (mode, radius, already) = match &self.gesture {
            Gesture::Erase { mode, radius, whole, .. } => (*mode, *radius, whole.clone()),
            _ => return,
        };
        let path = if a == b { EraserPath::segment(a, b, radius) } else { EraserPath::new(vec![a, b], radius) };
        let mut cands = self.inks_in(path.bounds());
        match mode {
            EraserMode::Whole => {
                cands.retain(|(id, _, _)| !already.contains(id));
                let strokes: Vec<nb_ink::Stroke> = cands.iter().map(|(_, d, _)| d.strokes.first().cloned().unwrap_or_else(|| nb_ink::Stroke::new(nb_ink::Brush::ballpoint(&self.c), Vec::new()))).collect();
                let refs: Vec<&nb_ink::Stroke> = strokes.iter().collect();
                let hits = whole_stroke_hits(&refs, &path, true);
                if let Gesture::Erase { whole, .. } = &mut self.gesture {
                    for i in hits {
                        whole.push(cands[i].0);
                    }
                }
                self.bump_view();
            }
            EraserMode::Partial => {
                let mut payloads = Vec::new();
                for (id, d, page) in &cands {
                    let Some(stroke) = d.strokes.first() else { continue };
                    if let Some(pieces) = nb_ink::boolean::erase_exact(stroke, d.custom.as_deref(), &path, &self.c) {
                        // Retour en repère page.
                        let o = self.page_origin(*page);
                        let pieces: Vec<nb_ink::boolean::ErasedPiece> = pieces
                            .into_iter()
                            .map(|mut pc| {
                                for q in &mut pc.stroke.points {
                                    q.pos = q.pos - o;
                                }
                                for q in pc.shapes.iter_mut().flatten().flatten() {
                                    *q = *q - o;
                                }
                                pc
                            })
                            .collect();
                        let tape = if stroke.brush.tool == nb_ink::Tool::Tape { Some(stroke.brush.tape_pattern as i8) } else { None };
                        payloads.extend(erase_payloads(*page, *id, &pieces, tape, &self.c));
                    }
                }
                if !payloads.is_empty() {
                    for pl in payloads {
                        self.note.commit(pl);
                    }
                    fx.content_changed = true;
                    self.revision += 1;
                }
            }
        }
    }

    // ------------------------------------------------------------------ sélection

    pub(crate) fn selectables(&self) -> Vec<Selectable<EntityId>> {
        let st = self.note.state();
        let mut out = Vec::new();
        for e in st.live_entities() {
            let Some(pl) = &e.placement else { continue };
            let o = self.page_origin(pl.page.value);
            let locked = pl.locked.value;
            match &e.body {
                EntityBody::Ink(ink) => {
                    let mut placement = pl.clone();
                    placement.origin.value = Point::new(pl.origin.value.x + o.x, pl.origin.value.y + o.y);
                    if let Ok(d) = decode_ink(&ink_props(ink), &placement, &self.c) {
                        for s in &d.strokes {
                            out.push(Selectable {
                                id: e.id,
                                geometry: HitGeometry::Polyline { points: s.points.iter().map(|p| p.pos).collect(), radius: s.brush.width * 0.5, closed: false },
                                bounds: s.bounds(),
                                locked,
                                z: e.created_at,
                            });
                        }
                    }
                }
                EntityBody::Shape(sh) => {
                    let m = nb_ink::Affine::from_placement(vec2(pl.origin.value.x + o.x, pl.origin.value.y + o.y), pl.rotation.value, pl.scale.value.x, pl.scale.value.y);
                    let (pts, closed) = nb_ink::shapes::shape_polyline(&sh.geometry.value, &m, 0.5);
                    let mut b = Rect::EMPTY;
                    for p in &pts {
                        b.include(*p);
                    }
                    out.push(Selectable { id: e.id, geometry: HitGeometry::Polyline { points: pts, radius: sh.border_width.value * 0.5 + 2.0, closed }, bounds: b, locked, z: e.created_at });
                }
                EntityBody::Block(blk) => {
                    let s = blk.state.size.value;
                    let m = nb_ink::Affine::from_placement(vec2(pl.origin.value.x + o.x, pl.origin.value.y + o.y), pl.rotation.value, pl.scale.value.x, pl.scale.value.y);
                    let pts: Vec<Vec2> = [vec2(0.0, 0.0), vec2(s.width, 0.0), vec2(s.width, s.height), vec2(0.0, s.height)].iter().map(|q| m.apply(*q)).collect();
                    let mut b = Rect::EMPTY;
                    for q in &pts {
                        b.include(*q);
                    }
                    out.push(Selectable { id: e.id, geometry: HitGeometry::Polyline { points: pts, radius: 2.0, closed: true }, bounds: b, locked, z: e.created_at });
                }
                #[cfg(feature = "plot")]
                EntityBody::Graph(g) => out.push(crate::graph::selectable(e.id, g, pl, o, e.created_at)),
                _ => {}
            }
        }
        out
    }

    fn select_with(&self, mode: SelectMode, points: &[Vec2]) -> Vec<EntityId> {
        let items = self.selectables();
        let ids = match mode {
            SelectMode::Freehand if points.len() >= 3 => nb_ink::select::lasso_select(&items, points),
            SelectMode::Rectangle if points.len() == 2 => {
                let mut r = Rect::EMPTY;
                r.include(points[0]);
                r.include(points[1]);
                nb_ink::select::rect_select(&items, &r)
            }
            _ => Vec::new(),
        };
        let mut ids = self.expand_groups(&ids);
        ids.sort();
        ids.dedup();
        ids
    }

    /// Boîte englobante de la sélection (document).
    pub fn selection_bounds(&self) -> Option<Rect> {
        if self.selection.is_empty() {
            return None;
        }
        self.selectables().into_iter().filter(|s| self.selection.contains(&s.id)).map(|s| s.bounds).reduce(|a, b| a.union(&b))
    }

    pub fn select_all(&mut self) {
        let page = self.pages.get(self.current_page()).map(|p| p.id);
        self.selection = self.note.state().live_entities().filter(|e| e.page() == page && e.placement.as_ref().is_some_and(|pl| !pl.locked.value)).map(|e| e.id).collect();
        self.bump_view();
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
        self.bump_view();
    }

    pub fn delete_selection(&mut self) -> bool {
        if self.selection.is_empty() {
            return false;
        }
        self.close_group();
        let t = self.selection.drain(..).map(DeleteTarget::Entity).collect();
        self.note.commit(Payload::SetDeleted { delete: t, revive: Vec::new() });
        self.bump();
        true
    }

    /// Duplique la sélection décalée de 20 pt (une étape d'annulation).
    pub fn duplicate_selection(&mut self) {
        let items: Vec<_> = self.selection.iter().filter_map(|id| {
            let e = self.note.state().entity(*id)?;
            Some((e.placement.clone()?, e.body.clone()))
        }).collect();
        self.paste_items(items, vec2(20.0, 20.0));
    }

    pub fn copy_selection(&mut self) {
        self.clipboard = self.selection.iter().filter_map(|id| {
            let e = self.note.state().entity(*id)?;
            Some((e.placement.clone()?, e.body.clone()))
        }).collect();
    }

    pub fn cut_selection(&mut self) {
        self.copy_selection();
        self.delete_selection();
    }

    pub fn can_paste(&self) -> bool {
        !self.clipboard.is_empty()
    }

    /// Coller : chaque collage décale la copie.
    pub fn paste(&mut self) {
        let items = self.clipboard.clone();
        self.paste_items(items, vec2(20.0, 20.0));
        for (pl, _) in &mut self.clipboard {
            pl.origin.value = Point::new(pl.origin.value.x + 20.0, pl.origin.value.y + 20.0);
        }
    }

    pub(crate) fn paste_items(&mut self, items: Vec<(nb_model::entities::PlacementState, EntityBody)>, offset: Vec2) {
        if items.is_empty() {
            return;
        }
        self.close_group();
        let payloads: Vec<Payload> = items.iter().filter_map(|(pl, body)| duplicate_payload(pl, body, offset)).collect();
        let ids = self.note.commit_group(payloads);
        self.selection = ids;
        self.bump();
    }

    /// Recolore la sélection (encres et formes).
    pub fn restyle_selection(&mut self, color: Color) {
        let (inks, shapes): (Vec<EntityId>, Vec<EntityId>) = self.selection.iter().partition(|id| matches!(self.note.state().entity(**id).map(|e| &e.body), Some(EntityBody::Ink(_))));
        let shapes: Vec<EntityId> = shapes.into_iter().filter(|id| matches!(self.note.state().entity(*id).map(|e| &e.body), Some(EntityBody::Shape(_)))).collect();
        self.close_group();
        let mut p = Vec::new();
        if !inks.is_empty() {
            p.push(nb_ink::model::restyle_inks(inks, Some(color.to_ink()), None, None));
        }
        if !shapes.is_empty() {
            p.push(nb_ink::model::restyle_shapes(shapes, Some(color.to_ink()), None, None, None));
        }
        self.note.commit_group(p);
        self.bump();
    }

    pub(crate) fn check_out_of_bounds(&mut self, now: f64) {
        if self.layout != Layout::Paged {
            return;
        }
        if let Some(b) = self.selection_bounds() {
            if !self.pages.iter().any(|p| p.rect.contains(b.min) && p.rect.contains(b.max)) {
                self.banner = Some(Banner { text: crate::i18n::t("editor-pageless-hint"), until_ms: now + BANNER_MS });
            }
        }
    }

    // ------------------------------------------------------------------ texte

    fn create_text_box(&mut self, p: Vec2) -> EntityId {
        let i = self.page_at_doc(p);
        let pg = &self.pages[i];
        let (pid, o) = (pg.id, pg.rect.min);
        self.close_group();
        let id = self.note.create_text_block(pid, Point::new(p.x - o.x, (p.y - o.y - 12.0).max(0.0)));
        self.bump();
        id
    }

    /// Remplace le texte d'un bloc (diff préfixe/suffixe → `InsertText` / `RemoveText`).
    pub fn set_text(&mut self, id: EntityId, new: &str) {
        let old = self.note.state().text(id).map(|t| t.plain_text()).unwrap_or_default();
        if old == new {
            return;
        }
        let a: Vec<char> = old.chars().collect();
        let b: Vec<char> = new.chars().collect();
        let pre = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
        let suf = a[pre..].iter().rev().zip(b[pre..].iter().rev()).take_while(|(x, y)| x == y).count();
        self.close_group();
        self.note.undo_manager().begin_group();
        if a.len() - suf > pre {
            self.note.delete_text(id, pre..a.len() - suf);
        }
        let ins: String = b[pre..b.len() - suf].iter().collect();
        self.note.insert_text(id, pre, &ins);
        self.note.undo_manager().end_group();
        self.revision += 1;
    }

    /// Le contenu a été modifié par un service externe (mise en forme du texte, import).
    pub fn touch(&mut self) {
        self.close_group();
        self.bump();
    }

    /// Bloc vide abandonné : supprimé (sans étape d'annulation propre).
    pub fn text_box_done(&mut self, id: EntityId) {
        let empty = self.note.state().text(id).map(|t| t.is_empty()).unwrap_or(true);
        if empty && self.note.state().live_entity(id).is_some() {
            self.note.set_deleted(vec![DeleteTarget::Entity(id)], true);
            self.bump();
        }
    }

    /// Blocs de texte visibles, en px de la vue.
    pub fn text_boxes(&self) -> Vec<TextBoxView> {
        let st = self.note.state();
        let v = self.viewport.visible();
        let mut out = Vec::new();
        for e in st.live_entities() {
            let (EntityBody::Block(b), Some(pl)) = (&e.body, &e.placement) else { continue };
            if b.state.kind.value != nb_model::values::BlockKind::Text {
                continue;
            }
            let o = self.page_origin(pl.page.value);
            let s = b.state.size.value;
            let r = Rect::new(pl.origin.value.x + o.x, pl.origin.value.y + o.y, pl.origin.value.x + o.x + s.width, pl.origin.value.y + o.y + s.height.max(24.0));
            if !r.intersects(&v) {
                continue;
            }
            let (x, y) = self.viewport.doc_to_screen(r.min);
            out.push(TextBoxView {
                id: e.id,
                x,
                y,
                w: s.width * self.viewport.zoom,
                h: s.height.max(24.0) * self.viewport.zoom,
                text: st.text(e.id).map(|t| t.plain_text()).unwrap_or_default(),
                font_size: st.metadata.default_font_size.value * self.viewport.zoom,
            });
        }
        out
    }

    // ------------------------------------------------------------------ annuler / rétablir

    pub fn can_undo(&self) -> bool {
        self.note.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.note.can_redo()
    }

    pub fn undo(&mut self) -> bool {
        #[cfg(feature = "text")]
        if let Some(r) = self.text_undo(false) {
            self.refresh_pages();
            return r;
        }
        self.group_open = false;
        self.last_ink_end = None;
        self.gesture = Gesture::None;
        let ok = !self.note.undo().is_empty();
        self.selection.retain(|id| self.note.state().live_entity(*id).is_some());
        self.refresh_pages();
        ok
    }

    pub fn redo(&mut self) -> bool {
        #[cfg(feature = "text")]
        if let Some(r) = self.text_undo(true) {
            self.refresh_pages();
            return r;
        }
        self.group_open = false;
        let ok = !self.note.redo().is_empty();
        self.refresh_pages();
        ok
    }

    // ------------------------------------------------------------------ persistance

    /// Écrit les ops locales non encore persistées (journal d'écriture anticipée).
    pub fn flush(&mut self, store: &dyn NoteStore) -> usize {
        let log = self.note.log();
        if log.len() <= self.persisted {
            return 0;
        }
        let ops: Vec<nb_model::op::Op> = log.iter().skip(self.persisted).filter(|o| o.id.site == self.note.site()).cloned().collect();
        self.persisted = log.len();
        let _ = self.note.take_outgoing(usize::MAX);
        let n = ops.len();
        if n > 0 {
            let _ = store.append_ops(self.note_id, ops);
            self.ops_since_thumbnail += n;
        }
        n
    }

    /// Ops du journal (locales et distantes) que l'index de recherche n'a pas encore vues.
    pub fn take_ops_for_index(&mut self) -> Vec<nb_model::op::Op> {
        let log = self.note.log();
        let ops: Vec<nb_model::op::Op> = log.iter().skip(self.index_seen).cloned().collect();
        self.index_seen = log.len();
        ops
    }

    /// La vignette de la note est-elle à refaire (assez d'ops depuis la dernière) ?
    pub fn thumbnail_due(&self) -> bool {
        self.ops_since_thumbnail >= THUMBNAIL_EVERY_OPS
    }

    /// La vignette vient d'être enregistrée.
    pub fn thumbnail_saved(&mut self) {
        self.ops_since_thumbnail = 0;
    }

    /// Rouvre la note depuis le stockage sous le site `site` (réplica attribué par le serveur,
    /// les ops du site provisoire ayant été réécrites dans le stockage). L'historique
    /// d'annulation de la session repart de zéro.
    pub fn reopen(&mut self, store: &dyn NoteStore, site: SiteId) {
        self.flush(store);
        self.close_group();
        let Ok(mut note) = store.open_note(self.note_id, site) else { return };
        note.set_time(crate::now_ms());
        self.note = note;
        self.persisted = self.note.log().len();
        self.fan_seen = self.persisted;
        self.index_seen = 0;
        self.selection.clear();
        self.refresh_pages();
        self.bump();
        #[cfg(feature = "text")]
        self.text_sync_remote();
    }

    /// Ops d'une autre fenêtre sur la même note.
    pub fn receive_remote(&mut self, store: &dyn NoteStore, ops: Vec<nb_model::op::Op>) {
        self.flush(store);
        self.note.receive_all(ops);
        self.persisted = self.note.log().len();
        self.refresh_pages();
        #[cfg(feature = "text")]
        self.text_sync_remote();
    }

    // ------------------------------------------------------------------ dessin

    /// Couche en direct de l'interface (repère document).
    pub fn overlay(&self) -> Overlay {
        let tool = self.toolbox.active();
        let mut o = Overlay { ruler: self.ruler, zoom_frame: self.zoom_view.map(|z| z.frame), ..Default::default() };
        match &self.gesture {
            Gesture::Lasso { mode: SelectMode::Freehand, points } => o.lasso = points.clone(),
            Gesture::Lasso { mode: SelectMode::Rectangle, points } if points.len() == 2 => {
                let mut r = Rect::EMPTY;
                r.include(points[0]);
                r.include(points[1]);
                o.rubber_band = Some(r);
            }
            Gesture::Erase { whole, .. } => o.erase_preview = whole.clone(),
            _ => {}
        }
        if let Some(b) = self.selection_bounds().filter(|_| self.crop.is_none()) {
            let d = match &self.gesture {
                Gesture::MoveSelection { start, current } => *current - *start,
                _ => Vec2::ZERO,
            };
            o.selection = Some(Rect { min: b.min + d, max: b.max + d });
        }
        if tool.kind == ToolKind::Eraser {
            if let Some(h) = self.hover {
                o.eraser = Some((h, tool.style.width * 0.5));
            }
        }
        o.shape_preview = self.shape_preview();
        o.crop = self.crop.as_ref().map(|s| s.overlay());
        #[cfg(feature = "text")]
        {
            let (c, sel, found) = self.text_marks();
            o.text_caret = c;
            o.text_selection = sel;
            o.find_matches = found;
        }
        o
    }

    /// Trait en cours (aperçu en direct) : points stables + prédits, pinceau.
    pub fn live_stroke(&self) -> Option<(&StrokeBuilder, PageId)> {
        match &self.gesture {
            Gesture::Ink { builder, page } => self.pages.get(*page).map(|p| (builder.as_ref(), p.id)),
            _ => None,
        }
    }

    /// Un geste est-il en cours (la coquille anime) ?
    pub fn is_drawing(&self) -> bool {
        !matches!(self.gesture, Gesture::None)
    }
}

/// Copie d'une entité décalée de `offset` : encre et formes (`nb-ink`), blocs image et maths
/// (les blocs de texte, dont le contenu vit à part, ne sont pas copiés ainsi).
fn duplicate_payload(pl: &nb_model::entities::PlacementState, body: &EntityBody, offset: Vec2) -> Option<Payload> {
    if let EntityBody::Block(b) = body {
        if !matches!(b.state.kind.value, nb_model::values::BlockKind::Image | nb_model::values::BlockKind::Math) {
            return None;
        }
        let placement = nb_model::entities::PlacementProps {
            page: pl.page.value,
            origin: Point::new(pl.origin.value.x + offset.x, pl.origin.value.y + offset.y),
            rotation: pl.rotation.value,
            scale: pl.scale.value,
            z: None,
            locked: false,
        };
        return Some(Payload::CreateBlock { placement, props: Box::new(b.state.props()), table: None });
    }
    nb_ink::model::duplicate(pl, body, offset)
}

/// Géométrie d'une forme tracée de `a` à `b` (repère document) : (géométrie, origine).
fn shape_geometry(kind: ShapeKind, sides: u8, a: Vec2, b: Vec2) -> Option<(ShapeGeometry, Vec2)> {
    let min = vec2(a.x.min(b.x), a.y.min(b.y));
    let (w, h) = ((a.x - b.x).abs().max(1.0), (a.y - b.y).abs().max(1.0));
    let p = |x: f32, y: f32| Point::new(x, y);
    let poly = |pts: Vec<Point>| ShapeGeometry::Polygon { points: pts };
    let g = match kind {
        ShapeKind::Line | ShapeKind::Arrow => {
            return Some((ShapeGeometry::Line { start: p(0.0, 0.0), control1: None, control2: None, end: p(b.x - a.x, b.y - a.y), arrow_head: kind == ShapeKind::Arrow }, a));
        }
        ShapeKind::Rectangle => poly(vec![p(0.0, 0.0), p(w, 0.0), p(w, h), p(0.0, h)]),
        ShapeKind::Ellipse => ShapeGeometry::Ellipse { size: Size::new(w, h) },
        ShapeKind::Triangle => poly(vec![p(w * 0.5, 0.0), p(w, h), p(0.0, h)]),
        ShapeKind::Diamond => poly(vec![p(w * 0.5, 0.0), p(w, h * 0.5), p(w * 0.5, h), p(0.0, h * 0.5)]),
        ShapeKind::Polygon => {
            let n = sides.clamp(3, 12) as usize;
            poly((0..n).map(|i| {
                let t = std::f32::consts::TAU * i as f32 / n as f32 - std::f32::consts::FRAC_PI_2;
                p(w * 0.5 + t.cos() * w * 0.5, h * 0.5 + t.sin() * h * 0.5)
            }).collect())
        }
        ShapeKind::Star => poly((0..10).map(|i| {
            let t = std::f32::consts::TAU * i as f32 / 10.0 - std::f32::consts::FRAC_PI_2;
            let r = if i % 2 == 0 { 1.0 } else { 0.42 };
            p(w * 0.5 + t.cos() * w * 0.5 * r, h * 0.5 + t.sin() * h * 0.5 * r)
        }).collect()),
    };
    Some((g, min))
}

fn seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let l2 = ab.x * ab.x + ab.y * ab.y;
    let t = if l2 <= 1e-9 { 0.0 } else { (((p.x - a.x) * ab.x + (p.y - a.y) * ab.y) / l2).clamp(0.0, 1.0) };
    p.distance(vec2(a.x + ab.x * t, a.y + ab.y * t))
}

fn point_in_polygon(p: Vec2, pts: &[Vec2]) -> bool {
    let mut inside = false;
    let mut j = pts.len() - 1;
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::PointerEvent;

    fn ev(phase: PointerPhase, x: f32, y: f32, t: f64) -> PointerEvent {
        PointerEvent::single(phase, PointerSample::mouse(x, y, t))
    }

    fn draw(e: &mut EditorController, y: f32, t0: f64) {
        e.pointer(&ev(PointerPhase::Down, 100.0, y, t0), t0);
        for i in 1..20 {
            let t = t0 + i as f64 * 8.0;
            e.pointer(&ev(PointerPhase::Move, 100.0 + i as f32 * 6.0, y + (i as f32 * 0.4).sin() * 5.0, t), t);
        }
        e.pointer(&ev(PointerPhase::Up, 220.0, y, t0 + 170.0), t0 + 170.0);
    }

    fn inks(e: &EditorController) -> usize {
        e.note.state().live_entities().filter(|x| matches!(x.body, EntityBody::Ink(_))).count()
    }

    fn editor() -> EditorController {
        let mut e = EditorController::blank(SiteId(3));
        e.resize(900.0, 700.0);
        e
    }

    /// Trait au stylet ; `correct` : pression définitive envoyée avant la levée.
    fn pen_stroke(e: &mut EditorController, y: f32, t0: f64, pressure: f32, correct: Option<f32>) -> f32 {
        let smp = |i: u32, t: f64| PointerSample { x: 100.0 + i as f32 * 6.0, y, t, pressure, kind: PointerKind::Pen, estimation: correct.map(|_| i), ..Default::default() };
        for i in 0..20u32 {
            let t = t0 + i as f64 * 8.0;
            let ph = if i == 0 { PointerPhase::Down } else { PointerPhase::Move };
            e.pointer(&PointerEvent::single(ph, smp(i, t)), t);
        }
        if let Some(p) = correct {
            for i in 0..20u32 {
                assert!(e.update_estimated(i, Some(p), None, None));
            }
            assert!(!e.update_estimated(99, Some(p), None, None));
        }
        e.pointer(&PointerEvent::single(PointerPhase::Up, smp(20, t0 + 170.0)), t0 + 170.0);
        // Largeur maximale du dernier trait validé.
        let st = e.note.state();
        let last = st.live_entities().filter(|x| matches!(x.body, EntityBody::Ink(_))).last().unwrap();
        let EntityBody::Ink(ink) = &last.body else { unreachable!() };
        let d = nb_ink::model::decode_ink(&nb_ink::model::ink_props(ink), last.placement.as_ref().unwrap(), &e.c).unwrap();
        d.strokes[0].points.iter().map(|p| p.width).fold(0.0, f32::max)
    }

    #[test]
    fn estimated_pressure_corrected_before_lift() {
        let mut e = editor();
        e.toolbox.activate_kind(crate::toolbox::ToolKind::Pen);
        e.toolbox.set_stroke(crate::toolbox::StrokeKind::Variable);
        let light = pen_stroke(&mut e, 200.0, 0.0, 0.1, None);
        let firm = pen_stroke(&mut e, 260.0, 5000.0, 1.0, None);
        let corrected = pen_stroke(&mut e, 320.0, 10000.0, 0.1, Some(1.0));
        assert!(firm > light * 1.2, "la pression compte : {light} / {firm}");
        assert!((corrected - firm).abs() < 1e-3, "trait rejoué avec la pression définitive : {corrected} / {firm}");
        // Hors d'un trait : refusé.
        assert!(!e.update_estimated(0, Some(1.0), None, None));
    }

    #[test]
    fn content_insets_shift_fit_and_opening() {
        let mut e = EditorController::blank(SiteId(3));
        e.resize_with_insets(900.0, 700.0, Insets { top: 60.0, left: 80.0, right: 0.0, bottom: 0.0 });
        let fit_inset = e.fit_zoom();
        let (x, y) = e.viewport.doc_to_screen(e.pages[0].rect.min);
        assert!((y - 92.0).abs() < 0.01, "32 px sous la marge du haut : {y}");
        assert!((x - (80.0 + FIT_MARGIN)).abs() < 0.5, "page à droite de la boîte à outils : {x}");
        e.set_insets(Insets::default());
        assert!(e.fit_zoom() > fit_inset);
        assert!((e.zoom_percent() - 100.0).abs() < 0.01);
    }

    #[test]
    fn opens_fit_width_32px_below_top() {
        let e = editor();
        assert_eq!(e.pages.len(), 1);
        assert!((e.zoom_percent() - 100.0).abs() < 0.01);
        let (_, y) = e.viewport.doc_to_screen(e.pages[0].rect.min);
        assert!((y - 32.0).abs() < 0.01);
        assert!(!e.can_undo(), "la page initiale n'est pas annulable");
    }

    #[test]
    fn ink_strokes_grouped_within_one_second() {
        let mut e = editor();
        draw(&mut e, 200.0, 0.0);
        draw(&mut e, 260.0, 400.0); // commence 230 ms après la fin du précédent
        draw(&mut e, 320.0, 5000.0); // plus d'une seconde après
        assert_eq!(inks(&e), 3);
        e.undo();
        assert_eq!(inks(&e), 2);
        e.undo();
        assert_eq!(inks(&e), 0, "les deux premiers traits forment une seule étape");
        e.redo();
        assert_eq!(inks(&e), 2);
    }

    #[test]
    fn eraser_whole_and_partial() {
        let mut e = editor();
        draw(&mut e, 200.0, 0.0);
        e.toolbox.activate_kind(ToolKind::Eraser);
        e.tool_changed();
        // Gomme trait entier : aperçu pendant le glisser, suppression au relâchement.
        e.pointer(&ev(PointerPhase::Down, 150.0, 150.0, 9000.0), 9000.0);
        e.pointer(&ev(PointerPhase::Move, 150.0, 250.0, 9010.0), 9010.0);
        assert_eq!(e.overlay().erase_preview.len(), 1);
        assert_eq!(inks(&e), 1);
        e.pointer(&ev(PointerPhase::Up, 150.0, 250.0, 9020.0), 9020.0);
        assert_eq!(inks(&e), 0);
        e.undo();
        assert_eq!(inks(&e), 1);
        // Gomme partielle : le trait est coupé en deux.
        e.toolbox.set_eraser(EraserMode::Partial, 12.0);
        e.pointer(&ev(PointerPhase::Down, 160.0, 150.0, 9100.0), 9100.0);
        e.pointer(&ev(PointerPhase::Move, 160.0, 250.0, 9110.0), 9110.0);
        e.pointer(&ev(PointerPhase::Up, 160.0, 250.0, 9120.0), 9120.0);
        assert_eq!(inks(&e), 2);
        e.undo();
        assert_eq!(inks(&e), 1, "un passage de gomme = une étape");
    }

    #[test]
    fn lasso_select_move_delete_paste() {
        let mut e = editor();
        draw(&mut e, 200.0, 0.0);
        e.toolbox.activate_kind(ToolKind::Lasso);
        e.tool_changed();
        let pts = [(80.0, 170.0), (260.0, 170.0), (260.0, 240.0), (80.0, 240.0), (80.0, 170.0)];
        e.pointer(&ev(PointerPhase::Down, pts[0].0, pts[0].1, 0.0), 0.0);
        for (i, p) in pts.iter().enumerate().skip(1) {
            e.pointer(&ev(PointerPhase::Move, p.0, p.1, i as f64), i as f64);
        }
        let fx = e.pointer(&ev(PointerPhase::Up, 80.0, 170.0, 9.0), 9.0);
        assert!(fx.selection_menu);
        assert_eq!(e.selection.len(), 1);
        let b0 = e.selection_bounds().unwrap();
        let (sx, sy) = e.viewport.doc_to_screen(vec2((b0.min.x + b0.max.x) * 0.5, (b0.min.y + b0.max.y) * 0.5));
        e.pointer(&ev(PointerPhase::Down, sx, sy, 20.0), 20.0);
        e.pointer(&ev(PointerPhase::Move, sx + 50.0, sy, 21.0), 21.0);
        e.pointer(&ev(PointerPhase::Up, sx + 50.0, sy, 22.0), 22.0);
        let b1 = e.selection_bounds().unwrap();
        assert!((b1.min.x - b0.min.x - 50.0 / e.viewport.zoom).abs() < 0.5);
        e.copy_selection();
        e.paste();
        assert_eq!(inks(&e), 2);
        e.delete_selection();
        assert_eq!(inks(&e), 1);
    }

    #[test]
    fn pages_paper_layout_zoom() {
        let mut e = editor();
        e.add_page(None, 0.0);
        e.add_page(Some(0), 0.0);
        assert_eq!(e.pages.len(), 3);
        assert!(e.pages[1].rect.min.y > e.pages[0].rect.max.y);
        e.set_paper(Some(1), PaperKind::Grid, PageSize::A4);
        assert_eq!(e.pages[1].paper, PaperKind::Grid);
        assert_eq!(e.pages[1].size, PageSize::A4);
        e.move_page(2, 0);
        e.delete_page(0);
        assert_eq!(e.pages.len(), 2);
        e.set_layout(Layout::Pageless);
        assert_eq!(e.pages[1].rect.min.y, e.pages[0].rect.max.y);
        e.zoom_step(1);
        assert!((e.zoom_percent() - 125.0).abs() < 0.01);
        e.set_zoom_percent(1000.0, None);
        assert!((e.zoom_percent() - 500.0).abs() < 0.01);
        e.zoom_reset();
        assert!((e.zoom_percent() - 100.0).abs() < 0.01);
        e.go_to_page(1, 0.0);
        assert_eq!(e.current_page(), 1);
        assert!(e.navigator_visible(1000.0, false) && !e.navigator_visible(3000.0, false));
    }

    #[test]
    fn shapes_text_and_title() {
        let mut e = editor();
        e.toolbox.letter_shortcut('o', false);
        e.tool_changed();
        e.pointer(&ev(PointerPhase::Down, 100.0, 300.0, 0.0), 0.0);
        e.pointer(&ev(PointerPhase::Move, 200.0, 380.0, 1.0), 1.0);
        assert!(e.overlay().shape_preview.is_some());
        e.pointer(&ev(PointerPhase::Up, 200.0, 380.0, 2.0), 2.0);
        assert_eq!(e.note.state().live_entities().filter(|x| matches!(x.body, EntityBody::Shape(_))).count(), 1);
        e.toolbox.activate_kind(ToolKind::Text);
        e.tool_changed();
        let fx = e.pointer(&ev(PointerPhase::Down, 120.0, 500.0, 3.0), 3.0);
        let id = fx.new_text_box.unwrap();
        e.set_text(id, "Bonjour");
        e.set_text(id, "Bonjour, élève");
        assert_eq!(e.text_boxes()[0].text, "Bonjour, élève");
        e.set_title(&"x".repeat(300));
        assert_eq!(e.title().chars().count(), 200);
        // Hors de la zone existante (un clic dedans la ferait passer en édition).
        let empty = e.pointer(&ev(PointerPhase::Down, 600.0, 650.0, 4.0), 4.0).new_text_box.unwrap();
        e.text_box_done(empty);
        assert_eq!(e.text_boxes().len(), 1, "un bloc vide abandonné disparaît");
    }

    #[test]
    fn persistence_through_store() {
        let srv = crate::store::memory_server();
        let client = srv.client();
        let mut e = editor();
        draw(&mut e, 200.0, 0.0);
        e.set_title("Persistée");
        assert!(e.flush(&client) > 0);
        let reopened = crate::store::NoteStore::open_note(&client, e.note_id, SiteId(9)).unwrap();
        assert_eq!(reopened.state().metadata.title.value, "Persistée");
        assert_eq!(reopened.state().live_entities().count(), 1);
    }

    /// Deux appareils ouvrent la même note : l'ouverture n'écrit rien ; la note créée
    /// localement porte déjà sa page ; une note vide reçoit sa page au premier contenu.
    #[test]
    fn first_page_written_at_creation_not_on_open() {
        use crate::store::NoteStore;
        let open = |client: &crate::store::Client, id, site| {
            let n = NoteStore::open_note(client, id, SiteId(site)).unwrap();
            EditorController::new(n, Toolbox::new(&InkConstants::default()), PaperKind::Grid, PageSize::A4)
        };
        // Note créée sur l'appareil A (avec sa page), connue de B par synchronisation.
        let (sa, sb) = (crate::store::memory_server(), crate::store::memory_server());
        let (ca, cb) = (sa.client(), sb.client());
        let mut lib = crate::LibraryController::new(sa.client()).unwrap();
        let id = crate::types::uuid_of(&lib.create_note(None).unwrap()).unwrap();
        let created: Vec<_> = open(&ca, id, 1).note.log().iter().cloned().collect();
        assert_eq!(created.len(), 2, "fond + première page");
        NoteStore::append_ops(&cb, id, created).unwrap();
        let (mut a, mut b) = (open(&ca, id, 2), open(&cb, id, 3));
        assert_eq!((a.note.log().len(), b.note.log().len()), (2, 2), "l'ouverture n'écrit rien");
        a.note.receive_all(b.note.log().iter().cloned().collect::<Vec<_>>());
        b.note.receive_all(a.note.log().iter().cloned().collect::<Vec<_>>());
        assert_eq!((a.note.state().page_count(), b.note.state().page_count()), (1, 1));
        // Note vide créée ailleurs (serveur) : deux ouvertures, aucune page écrite ; le premier
        // trait crée la page, une seule après fusion.
        let empty = crate::types::new_uuid();
        let (mut a, mut b) = (open(&ca, empty, 4), open(&cb, empty, 5));
        assert_eq!((a.note.log().len(), b.note.log().len(), a.pages.len()), (0, 0, 0));
        a.resize(900.0, 700.0);
        b.resize(900.0, 700.0);
        draw(&mut a, 200.0, 0.0);
        assert_eq!((a.pages.len(), inks(&a)), (1, 1));
        assert!(!a.can_undo() || { a.undo(); a.pages.len() == 1 }, "la page créée au premier contenu n'est pas annulable");
        b.receive_remote(&cb, a.note.log().iter().cloned().collect());
        assert_eq!(b.note.state().page_count(), 1);
        a.note.receive_all(b.note.log().iter().cloned().collect::<Vec<_>>());
        assert_eq!(a.note.state().page_count(), 1);
        // Une note vide ne plante pas sur les outils sans contenu.
        let mut c = open(&ca, crate::types::new_uuid(), 6);
        c.resize(900.0, 700.0);
        c.toolbox.activate_kind(crate::toolbox::ToolKind::Lasso);
        draw(&mut c, 200.0, 0.0);
        assert_eq!(c.pages.len(), 0);
    }
}
