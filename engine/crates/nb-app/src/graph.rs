//! Graphes de fonctions (fonction `plot`) : écran 37.
//!
//! Un graphe est une **entité du modèle** (`EntityBody::Graph`, ops `CreateGraph` /
//! `ModifyGraphs`, extension Dowze Note conservée en `.ntb` par `nb-ntb::ext`) qui porte ses
//! paramètres (fonctions, bornes, libellés, options, cadre) : il reste **éditable**. Sa géométrie
//! est recalculée par `nb-plot` et dessinée par `nb-render::graph` avec de vraies étiquettes
//! (`nb-text`, π et lettres compris).
//!
//! * [`insert_graph`] / [`update_graph`] / [`graph_spec`] : « Placer », « Modifier » ;
//! * [`GraphCommand`] / [`apply`] : surface simple pour les coquilles ;
//! * [`graph_from_selection`] / [`insert_graph_from_selection`] (avec `recognize`) :
//!   « Convertir → Graphique ».

use nb_ink::{vec2, InkConstants, Vec2};
use nb_model::entities::{EntityBody, GraphPatch, GraphState, PlacementState};
use nb_model::ids::{EntityId, PageId};
use nb_model::values::Point;
use nb_plot::{Graph, GraphSpec, PlotError};

use crate::editor::EditorController;

pub use nb_plot::model::{props_of, spec_of};
/// `nb-plot` pour les coquilles (paramètres `GraphSpec`).
pub use nb_plot;

/// Graphe placé.
#[derive(Clone, Debug)]
pub struct InsertedGraph {
    pub graph: EntityId,
    pub page: PageId,
    /// Coin haut-gauche (pt de page).
    pub origin: (f32, f32),
    /// Géométrie calculée (aperçu, points remarquables).
    pub plot: Graph,
}

/// « Placer » : valide les fonctions puis crée le graphe sur `page` à `origin` (pt de page),
/// ou au centre de la vue. Une étape d'annulation ; le graphe est sélectionné.
pub fn insert_graph(ed: &mut EditorController, spec: &GraphSpec, at: Option<(PageId, (f32, f32))>) -> Result<InsertedGraph, PlotError> {
    let plot = plot(spec)?;
    let (page, origin) = match at {
        Some(a) => a,
        None => {
            let i = ed.current_page().min(ed.pages.len().saturating_sub(1));
            let p = &ed.pages[i];
            let v = ed.viewport.visible();
            let cx = ((v.min.x + v.max.x) * 0.5 - p.rect.min.x - spec.width * 0.5).max(10.0);
            let cy = ((v.min.y + v.max.y) * 0.5 - p.rect.min.y - spec.height * 0.5).max(10.0);
            (p.id, (cx, cy))
        }
    };
    ed.close_group();
    let graph = ed.note.create_graph(page, Point::new(origin.0, origin.1), props_of(spec));
    ed.selection = vec![graph];
    ed.bump();
    Ok(InsertedGraph { graph, page, origin, plot })
}

fn graph_state(ed: &EditorController, id: EntityId) -> Option<(&GraphState, &PlacementState)> {
    let e = ed.note.state().live_entity(id)?;
    match (&e.body, &e.placement) {
        (EntityBody::Graph(g), Some(pl)) => Some((g, pl)),
        _ => None,
    }
}

/// Paramètres d'un graphe placé (« Modifier » rouvre l'éditeur avec eux). Taille = cadre
/// (sans l'échelle du placement).
pub fn graph_spec(ed: &EditorController, id: EntityId) -> Option<GraphSpec> {
    graph_state(ed, id).map(|(g, _)| spec_of(g, (1.0, 1.0)))
}

/// « Placer » en édition : écrit seulement les champs changés (une étape d'annulation).
pub fn update_graph(ed: &mut EditorController, id: EntityId, spec: &GraphSpec) -> Result<Graph, PlotError> {
    let plot = plot(spec)?;
    let Some((g, _)) = graph_state(ed, id) else { return Err(PlotError::Empty) };
    let new = props_of(spec);
    let old = g.props();
    let mut patch = GraphPatch::default();
    macro_rules! diff {
        ($($f:ident),*) => { $( if new.$f != old.$f { patch.$f = Some(new.$f.clone()); } )* };
    }
    diff!(size, functions, x_range, y_range, x_label, y_label, pi_units, graph_only, grid, key_points);
    if !patch.is_empty() {
        ed.close_group();
        ed.note.modify_graph(id, patch);
        ed.bump();
    }
    Ok(plot)
}

/// Graphe sous un point (document).
pub fn graph_at(ed: &EditorController, p: Vec2) -> Option<EntityId> {
    ed.note.state().live_entities().filter_map(|e| {
        let (EntityBody::Graph(g), Some(pl)) = (&e.body, &e.placement) else { return None };
        // Point ramené dans le repère du cadre (rotation et échelle du placement comprises).
        let m = placement_affine(pl, ed.page_origin(pl.page.value), (pl.scale.value.x, pl.scale.value.y));
        let q = m.inverse()?.apply(p);
        let s = g.size.value;
        (q.x >= 0.0 && q.y >= 0.0 && q.x <= s.width && q.y <= s.height).then_some((e.created_at, e.id))
    }).max().map(|x| x.1)
}

/// Repère du cadre → document : origine du placement, rotation, échelle `scale`.
pub(crate) fn placement_affine(pl: &PlacementState, page_origin: Vec2, scale: (f32, f32)) -> nb_ink::Affine {
    nb_ink::Affine::from_placement(vec2(pl.origin.value.x + page_origin.x, pl.origin.value.y + page_origin.y), pl.rotation.value, scale.0, scale.1)
}

/// Tracé d'aperçu (repère du graphe, pt ; origine en haut à gauche) : commandes de chemin SVG
/// (`M x y L …`), pour un `Path` de la coquille.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GraphPathView {
    pub commands: String,
    /// Couleur `0xRRGGBBAA`.
    pub color: u32,
    pub width: f32,
}

/// Étiquette d'aperçu (pt, repère du graphe).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GraphLabelView {
    pub text: String,
    pub x: f32,
    pub y: f32,
    /// 0 début, 1 milieu, 2 fin (ancrage horizontal).
    pub anchor: u8,
}

/// Point remarquable affiché dans l'éditeur. Les points confondus (même position) ne font
/// qu'une ligne : `labels` les nomme tous (« Racine de f », « Racine de g », « Intersection
/// f ∩ g »).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct KeyPointView {
    /// Type du premier point de la ligne : 0 racine, 1 minimum, 2 maximum, 3 intersection.
    pub kind: u8,
    pub x: f64,
    pub y: f64,
    /// Libellés localisés, un par point confondu.
    pub labels: Vec<String>,
    /// `labels` joints par « · ».
    pub label: String,
    /// Coordonnées affichées (« (0, 0) »).
    pub coords: String,
    /// Couleur de la pastille `0xRRGGBBAA` : celle de la courbe (gris neutre pour une
    /// intersection seule).
    pub color: u32,
}

/// Couleur neutre des intersections (pastille).
const INTERSECTION_COLOR: u32 = 0x6b_70_78_ff;

/// Nom d'une fonction : la lettre de « g(x) = … » si elle est donnée, sinon f puis g.
pub fn function_name(spec: &GraphSpec, i: usize) -> String {
    let src = spec.functions.get(i).map(|f| f.source.trim()).unwrap_or("");
    let mut ch = src.chars();
    if let (Some(c), Some('(')) = (ch.next(), ch.next()) {
        if c.is_alphabetic() && c != 'y' {
            return c.to_string();
        }
    }
    if i == 0 { "f" } else { "g" }.to_string()
}

/// Deux points remarquables confondus (même position, à l'écran comme dans les calculs).
fn coincident(a: &nb_plot::KeyPoint, b: &nb_plot::KeyPoint, g: &Graph) -> bool {
    let sx = (g.x_range.1 - g.x_range.0).abs().max(1e-12);
    let sy = (g.y_range.1 - g.y_range.0).abs().max(1e-12);
    ((a.x - b.x).abs() / sx < 1e-6 && (a.y - b.y).abs() / sy < 1e-6) || nb_plot::format_point(a.x, a.y) == nb_plot::format_point(b.x, b.y)
}

/// Libellé localisé d'un point remarquable.
fn key_label(k: &nb_plot::KeyPoint, spec: &GraphSpec) -> String {
    let name = |i: u8| function_name(spec, i as usize);
    let f = k.function.map(name).unwrap_or_else(|| name(0));
    match k.kind {
        nb_plot::KeyKind::Root => crate::i18n::t_args("graph-key-root", &[("name", f.into())]),
        nb_plot::KeyKind::Minimum => crate::i18n::t_args("graph-key-minimum", &[("name", f.into())]),
        nb_plot::KeyKind::Maximum => crate::i18n::t_args("graph-key-maximum", &[("name", f.into())]),
        nb_plot::KeyKind::Intersection => crate::i18n::t_args("graph-key-intersection", &[("f", name(0).into()), ("g", name(1).into())]),
    }
}

/// Points remarquables groupés par position (ordre : celui de `nb-plot`).
fn key_groups(g: &Graph) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, k) in g.key_points.iter().enumerate() {
        match groups.iter_mut().find(|grp| coincident(&g.key_points[grp[0]], k, g)) {
            Some(grp) => grp.push(i),
            None => groups.push(vec![i]),
        }
    }
    groups
}

/// Lignes de l'éditeur : une par position, libellés par fonction.
pub fn key_point_views(g: &Graph, spec: &GraphSpec) -> Vec<KeyPointView> {
    key_groups(g)
        .into_iter()
        .map(|grp| {
            let first = &g.key_points[grp[0]];
            let labels: Vec<String> = grp.iter().map(|&i| key_label(&g.key_points[i], spec)).collect();
            let color = grp
                .iter()
                .find_map(|&i| g.key_points[i].function)
                .and_then(|f| spec.functions.get(f as usize))
                .map_or(INTERSECTION_COLOR, |f| rgba_u32(f.color));
            KeyPointView {
                kind: match first.kind {
                    nb_plot::KeyKind::Root => 0,
                    nb_plot::KeyKind::Minimum => 1,
                    nb_plot::KeyKind::Maximum => 2,
                    nb_plot::KeyKind::Intersection => 3,
                },
                x: first.x,
                y: first.y,
                label: labels.join(" · "),
                labels,
                coords: nb_plot::format_point(first.x, first.y),
                color,
            }
        })
        .collect()
}

/// Tracé `nb-plot` dont les points confondus ne gardent qu'une étiquette de coordonnées (sans
/// cela, « (0, 0) » s'affiche une fois par fonction et par intersection autour de l'origine).
pub fn plot(spec: &GraphSpec) -> Result<Graph, PlotError> {
    let mut g = nb_plot::plot(spec)?;
    for grp in key_groups(&g) {
        if grp.len() < 2 {
            continue;
        }
        let k = g.key_points[grp[0]];
        let text = nb_plot::format_point(k.x, k.y);
        let mut seen = false;
        g.labels.retain(|l| {
            if l.text != text {
                return true;
            }
            let keep = !seen;
            seen = true;
            keep
        });
    }
    Ok(g)
}

/// Modèle de vue de l'éditeur de graphe (écran 37) : paramètres, erreur, aperçu, points
/// remarquables, et place proposée (conversion depuis l'écriture).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct GraphRecord {
    /// Graphe placé (`site:compteur`), vide pour un nouveau graphe.
    pub id: String,
    pub spec: GraphSpec,
    /// Erreur de l'expression (vide : tracé valide).
    pub error: String,
    pub preview: Vec<GraphPathView>,
    pub labels: Vec<GraphLabelView>,
    pub key_points: Vec<KeyPointView>,
    /// Place proposée : rang de page et coin haut-gauche (pt de page).
    pub place: Option<(u32, f32, f32)>,
}

fn rgba_u32(c: [u8; 4]) -> u32 {
    u32::from_be_bytes(c)
}

/// Modèle de vue d'un tracé (aperçu de l'éditeur, validation à la saisie).
pub fn record_of(id: String, spec: &GraphSpec) -> GraphRecord {
    let mut r = GraphRecord { id, spec: spec.clone(), ..Default::default() };
    match plot(spec) {
        Ok(g) => {
            for pl in &g.polylines {
                let mut cmd = String::new();
                for (i, p) in pl.points.iter().enumerate() {
                    cmd.push_str(&format!("{}{:.1} {:.1} ", if i == 0 { "M" } else { "L" }, p[0], p[1]));
                }
                if pl.closed {
                    cmd.push('Z');
                }
                if !cmd.is_empty() {
                    r.preview.push(GraphPathView { commands: cmd.trim_end().into(), color: rgba_u32(pl.color), width: pl.width });
                }
            }
            r.labels = g
                .labels
                .iter()
                .map(|l| GraphLabelView {
                    text: l.text.clone(),
                    x: l.pos[0],
                    y: l.pos[1],
                    anchor: match l.h {
                        nb_plot::HAnchor::Start => 0,
                        nb_plot::HAnchor::Middle => 1,
                        _ => 2,
                    },
                })
                .collect();
            r.key_points = key_point_views(&g, spec);
        }
        Err(e) => r.error = e.to_string(),
    }
    r
}

/// Le graphe sélectionné, s'il est seul dans la sélection.
pub fn selected_graph(ed: &EditorController) -> Option<EntityId> {
    match ed.selection.as_slice() {
        [id] if graph_state(ed, *id).is_some() => Some(*id),
        _ => None,
    }
}

/// Pivote un graphe d'un quart de tour autour de son centre (une étape d'annulation).
pub fn rotate_graph(ed: &mut EditorController, id: EntityId, clockwise: bool) -> bool {
    let Some((g, pl)) = graph_state(ed, id) else { return false };
    let (w, h) = (g.size.value.width, g.size.value.height);
    let page_origin = ed.page_origin(pl.page.value);
    let scale = (pl.scale.value.x, pl.scale.value.y);
    let m = placement_affine(pl, page_origin, scale);
    let center = m.apply(vec2(w * 0.5, h * 0.5));
    let rot = pl.rotation.value + if clockwise { core::f32::consts::FRAC_PI_2 } else { -core::f32::consts::FRAC_PI_2 };
    let m2 = nb_ink::Affine::from_placement(Vec2::ZERO, rot, scale.0, scale.1);
    let origin = center - m2.apply(vec2(w * 0.5, h * 0.5)) - page_origin;
    ed.close_group();
    ed.note.commit(nb_model::op::Payload::ModifyPlacements(vec![nb_model::op::PlacementChange {
        target: id,
        patch: nb_model::entities::PlacementPatch { origin: Some(Point::new(origin.x, origin.y)), rotation: Some(rot), ..Default::default() },
    }]));
    ed.bump();
    true
}

/// Commandes des coquilles.
#[derive(Clone, Debug, PartialEq)]
pub enum GraphCommand {
    /// « Placer » un nouveau graphe (point en pt de page, sinon centre de la vue).
    Insert { spec: GraphSpec, at: Option<(PageId, (f32, f32))> },
    /// « Placer » après « Modifier ».
    Update { graph: EntityId, spec: GraphSpec },
}

/// Applique une commande ; renvoie le graphe concerné.
pub fn apply(ed: &mut EditorController, cmd: GraphCommand) -> Result<EntityId, PlotError> {
    match cmd {
        GraphCommand::Insert { spec, at } => insert_graph(ed, &spec, at).map(|g| g.graph),
        GraphCommand::Update { graph, spec } => update_graph(ed, graph, &spec).map(|_| graph),
    }
}

/// Élément sélectionnable d'un graphe (cadre ; repère document).
pub(crate) fn selectable(id: EntityId, g: &GraphState, pl: &PlacementState, page_origin: Vec2, z: i64) -> nb_ink::select::Selectable<EntityId> {
    let s = g.size.value;
    let m = nb_ink::Affine::from_placement(vec2(pl.origin.value.x + page_origin.x, pl.origin.value.y + page_origin.y), pl.rotation.value, pl.scale.value.x, pl.scale.value.y);
    let pts: Vec<Vec2> = [vec2(0.0, 0.0), vec2(s.width, 0.0), vec2(s.width, s.height), vec2(0.0, s.height)].iter().map(|q| m.apply(*q)).collect();
    let mut b = nb_ink::Rect::EMPTY;
    for q in &pts {
        b.include(*q);
    }
    nb_ink::select::Selectable { id, geometry: nb_ink::select::HitGeometry::Polyline { points: pts, radius: 2.0, closed: true }, bounds: b, locked: pl.locked.value, z }
}

/// Maillage d'un graphe pour le canevas (repère document), rotation du placement comprise
/// (l'échelle est appliquée à la taille du graphe, les étiquettes gardent leur corps).
#[cfg(feature = "canvas")]
pub(crate) fn mesh(g: &GraphState, pl: &PlacementState, page_origin: Vec2, c: &InkConstants) -> Option<(nb_ink::Layer, nb_ink::Rect, nb_render::Mesh, Option<nb_render::Mesh>)> {
    thread_local! {
        static LABELS: std::cell::RefCell<nb_render::graph::LabelShaper> = std::cell::RefCell::new(nb_render::graph::LabelShaper::new());
    }
    let spec = spec_of(g, (pl.scale.value.x, pl.scale.value.y));
    let plot = plot(&spec).ok()?;
    let t = placement_affine(pl, page_origin, (1.0, 1.0));
    let m = LABELS.with(|l| nb_render::graph::graph_mesh_affine(&plot, &t, &mut l.borrow_mut(), c));
    Some((nb_ink::Layer::Ink, m.bounds?, m.mesh, None))
}

#[cfg(not(feature = "canvas"))]
#[allow(dead_code)]
fn _unused(_: &InkConstants) {}

/// Erreur de « Convertir → Graphique ».
#[cfg(feature = "recognize")]
#[derive(Clone, Debug, PartialEq)]
pub enum GraphFromInkError {
    Recognize(crate::recognize::ConvertError),
    /// Texte reconnu, mais pas une fonction de x (texte reconnu, erreur).
    NotAFunction(String, String),
    Plot(PlotError),
}

#[cfg(feature = "recognize")]
impl std::fmt::Display for GraphFromInkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GraphFromInkError::Recognize(e) => write!(f, "{e}"),
            GraphFromInkError::NotAFunction(t, e) => write!(f, "{} ({e})", crate::i18n::t_args("graph-not-a-function", &[("expression", t.as_str().into())])),
            GraphFromInkError::Plot(e) => write!(f, "{e}"),
        }
    }
}

/// « Convertir → Graphique » : paramètres d'un graphe à partir de l'écriture sélectionnée (une
/// ou deux lignes = une ou deux fonctions). La coquille ouvre ensuite l'éditeur de graphe
/// prérempli, puis appelle [`insert_graph`] sur « Placer ».
#[cfg(feature = "recognize")]
pub fn graph_from_selection(svc: &mut crate::recognize::RecognitionService, ed: &EditorController) -> Result<(GraphSpec, PageId, (f32, f32)), GraphFromInkError> {
    let mut sources: Vec<String> = Vec::new();
    let mut place = None;
    let text_attempt = svc.recognize_selection(ed);
    if let Ok((page, _, bb, rec)) = &text_attempt {
        place = Some((*page, (bb.x1 + 24.0, bb.y0)));
        for l in rec.lines.iter().take(2) {
            if let Ok(s) = nb_plot::function_from_recognized(&l.text) {
                sources.push(s);
            }
        }
    }
    if sources.is_empty() && svc.has_math_backend() {
        let (page, _, bb, latex) = svc.recognize_selection_latex(ed).map_err(GraphFromInkError::Recognize)?;
        place = Some((page, (bb.x1 + 24.0, bb.y0)));
        for part in latex.split("\\\\").take(2) {
            match nb_plot::function_from_recognized(part) {
                Ok(s) => sources.push(s),
                Err(e) => return Err(GraphFromInkError::NotAFunction(part.to_owned(), e.to_string())),
            }
        }
    }
    if sources.is_empty() {
        return match text_attempt {
            Err(e) => Err(GraphFromInkError::Recognize(e)),
            Ok((_, _, _, rec)) => Err(GraphFromInkError::NotAFunction(rec.text(), crate::i18n::t("graph-unreadable"))),
        };
    }
    let refs: Vec<&str> = sources.iter().map(|s| s.as_str()).collect();
    let spec = GraphSpec::of(&refs);
    nb_plot::parse_spec(&spec).map_err(GraphFromInkError::Plot)?;
    let (page, origin) = place.unwrap_or_default();
    // À droite de l'écriture si le graphe tient dans la page, sinon dessous.
    let pw = ed.pages.iter().find(|p| p.id == page).map(|p| p.rect.max.x - p.rect.min.x).unwrap_or(612.0);
    let origin = if origin.0 + spec.width <= pw { origin } else { (24.0f32.max(origin.0 - spec.width - 48.0).min(pw - spec.width).max(0.0), origin.1 + 40.0) };
    Ok((spec, page, origin))
}

/// « Convertir → Graphique » direct : reconnaît et place le graphe avec les réglages par défaut.
#[cfg(feature = "recognize")]
pub fn insert_graph_from_selection(svc: &mut crate::recognize::RecognitionService, ed: &mut EditorController) -> Result<InsertedGraph, GraphFromInkError> {
    let (spec, page, origin) = graph_from_selection(svc, ed)?;
    insert_graph(ed, &spec, Some((page, origin))).map_err(GraphFromInkError::Plot)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// f(x) = x et g(x) = x² : l'origine (racine de f, racine de g, intersection) est une seule
    /// ligne aux trois libellés, avec une seule étiquette « (0, 0) » sur le tracé ; (1, 1) reste
    /// une intersection ; les racines distinctes sont nommées par fonction.
    #[test]
    fn coincident_key_points_are_merged_and_named() {
        let spec = GraphSpec::of(&["x", "x^2"]);
        let r = record_of(String::new(), &spec);
        assert!(r.error.is_empty(), "{}", r.error);
        let origin: Vec<&KeyPointView> = r.key_points.iter().filter(|k| k.coords == "(0, 0)").collect();
        assert_eq!(origin.len(), 1, "{:?}", r.key_points);
        let o = origin[0];
        assert!(o.labels.contains(&"Racine de f".to_string()) && o.labels.contains(&"Racine de g".to_string()) && o.labels.contains(&"Intersection f ∩ g".to_string()), "{:?}", o.labels);
        assert_eq!(o.label, o.labels.join(" · "));
        assert_eq!(o.color, rgba_u32(spec.functions[0].color), "pastille de la courbe");
        assert!(r.key_points.iter().any(|k| k.coords == "(1, 1)" && k.labels == vec!["Intersection f ∩ g".to_string()] && k.color == INTERSECTION_COLOR));
        assert_eq!(r.labels.iter().filter(|l| l.text == "(0, 0)").count(), 1, "une étiquette à l'origine");
        // Racines distinctes, une fonction nommée « h ».
        let spec = GraphSpec::of(&["x - 1", "h(x) = x + 2"]);
        let r = record_of(String::new(), &spec);
        assert!(r.key_points.iter().any(|k| k.labels == vec!["Racine de f".to_string()] && k.coords == "(1, 0)"), "{:?}", r.key_points);
        assert!(r.key_points.iter().any(|k| k.labels == vec!["Racine de h".to_string()] && k.coords == "(-2, 0)"), "{:?}", r.key_points);
        // Une seule fonction : extremum nommé.
        let r = record_of(String::new(), &GraphSpec::of(&["x^2 - 4"]));
        assert!(r.key_points.iter().any(|k| k.labels == vec!["Minimum de f".to_string()]), "{:?}", r.key_points);
    }

    #[test]
    fn insert_edit_undo_and_select() {
        let mut ed = EditorController::blank(nb_model::ids::SiteId(3));
        let page = ed.pages[0].id;
        let mut spec = GraphSpec::of(&["x^2", "2x+3"]);
        spec.x_label = "temps".into();
        let g = insert_graph(&mut ed, &spec, Some((page, (40.0, 60.0)))).unwrap();
        assert_eq!(g.plot.key_points.iter().filter(|k| k.kind == nb_plot::KeyKind::Intersection).count(), 2);
        // Paramètres relus du modèle.
        let back = graph_spec(&ed, g.graph).unwrap();
        assert_eq!(back, spec);
        // Sélectionnable (cadre) et trouvé sous un point.
        let o = ed.pages[0].rect.min;
        assert_eq!(graph_at(&ed, o + vec2(100.0, 100.0)), Some(g.graph));
        assert!(ed.selectables().iter().any(|s| s.id == g.graph));
        // Modifier : une fonction, unités π.
        let mut s2 = back.clone();
        s2.functions.truncate(1);
        s2.functions[0].source = "sin x".into();
        s2.pi_units = true;
        update_graph(&mut ed, g.graph, &s2).unwrap();
        assert_eq!(graph_spec(&ed, g.graph).unwrap(), s2);
        assert!(ed.undo());
        assert_eq!(graph_spec(&ed, g.graph).unwrap(), spec);
        assert!(ed.undo());
        assert!(graph_spec(&ed, g.graph).is_none());
        // Expression invalide : rien n'est créé.
        let n = ed.note.log().len();
        assert!(insert_graph(&mut ed, &GraphSpec::of(&["2 +"]), None).is_err());
        assert_eq!(ed.note.log().len(), n);
        // Rotation (90°) : la sélection et la touche suivent le cadre tourné.
        let g2 = insert_graph(&mut ed, &GraphSpec::of(&["x"]), Some((page, (300.0, 100.0)))).unwrap().graph;
        ed.note.commit(nb_model::op::Payload::ModifyPlacements(vec![nb_model::op::PlacementChange {
            target: g2,
            patch: nb_model::entities::PlacementPatch { rotation: Some(std::f32::consts::FRAC_PI_2), ..Default::default() },
        }]));
        // Cadre 360 × 270 tourné de 90° autour de son origine (300, 100) : il occupe x ∈ [30, 300].
        assert_eq!(graph_at(&ed, o + vec2(250.0, 200.0)), Some(g2));
        assert_eq!(graph_at(&ed, o + vec2(450.0, 200.0)), None);
        let sel = ed.selectables().into_iter().find(|s| s.id == g2).unwrap();
        assert!(sel.bounds.min.x < o.x + 40.0 && sel.bounds.max.x < o.x + 301.0);
        // Commandes.
        let id = apply(&mut ed, GraphCommand::Insert { spec: GraphSpec::of(&["1/x"]), at: None }).unwrap();
        assert!(apply(&mut ed, GraphCommand::Update { graph: id, spec: GraphSpec::of(&["x"]) }).is_ok());
        // Copie (dupliquer) : le graphe garde ses paramètres.
        ed.selection = vec![id];
        ed.duplicate_selection();
        assert_eq!(ed.selection.len(), 1);
        assert_ne!(ed.selection[0], id);
        assert_eq!(graph_spec(&ed, ed.selection[0]).unwrap().functions[0].source, "x");
    }

    #[cfg(feature = "recognize")]
    #[test]
    fn convert_selection_to_graph() {
        use crate::recognize::tests::{editor_with_ink, Fake};
        let (mut ed, _) = editor_with_ink();
        let mut svc = crate::recognize::RecognitionService::default();
        svc.set_backend(Box::new(Fake(vec!["y=", "x²"])));
        let g = insert_graph_from_selection(&mut svc, &mut ed).unwrap();
        assert_eq!(graph_spec(&ed, g.graph).unwrap().functions[0].source, "y= x²");
        assert!(g.plot.key_points.iter().any(|k| k.kind == nb_plot::KeyKind::Minimum));
        let (mut ed, _) = editor_with_ink();
        svc.set_backend(Box::new(Fake(vec!["hello", "world"])));
        assert!(matches!(insert_graph_from_selection(&mut svc, &mut ed), Err(GraphFromInkError::NotAFunction(..))));
    }

    /// Commandes des coquilles : placer, relire, modifier, aperçu, pivoter, effet de sélection.
    #[test]
    fn graph_edit_commands() {
        use crate::commands::{entity_key, EditCommand as C, EditReply};
        let mut ed = EditorController::blank(nb_model::ids::SiteId(4));
        ed.resize(900.0, 700.0);
        // Aperçu : erreur pour une expression invalide, tracé et points remarquables sinon.
        let EditReply::Graph(bad) = ed.apply(C::PreviewGraph { spec: GraphSpec::of(&["2 +"]) }, 0.0) else { panic!() };
        assert!(!bad.error.is_empty() && bad.preview.is_empty());
        let mut spec = GraphSpec::of(&["sin x"]);
        spec.pi_units = true;
        let EditReply::Graph(ok) = ed.apply(C::PreviewGraph { spec: spec.clone() }, 0.0) else { panic!() };
        assert!(ok.error.is_empty());
        assert!(ok.preview.iter().any(|p| p.commands.starts_with('M')));
        assert!(ok.labels.iter().any(|l| l.text.contains('π')), "graduations en π");
        assert!(ok.key_points.iter().any(|k| k.kind == 0), "racines");
        // Placer à un endroit donné (page 0).
        let EditReply::Created { id } = ed.apply(C::InsertGraph { spec: spec.clone(), page: Some(0), origin: Some((50.0, 80.0)) }, 0.0) else { panic!() };
        assert_eq!(ed.selection.len(), 1);
        assert!(ed.selected_graph_any());
        let EditReply::Graph(g) = ed.apply(C::GraphOf { id: None }, 0.0) else { panic!() };
        assert_eq!((g.id.as_str(), g.spec.pi_units), (id.as_str(), true));
        // Modifier.
        let mut s2 = spec.clone();
        s2.functions[0].source = "x^2".into();
        assert_eq!(ed.apply(C::UpdateGraph { id: id.clone(), spec: s2.clone() }, 0.0), EditReply::Ok);
        let EditReply::Graph(g2) = ed.apply(C::GraphOf { id: Some(id.clone()) }, 0.0) else { panic!() };
        assert_eq!(g2.spec.functions[0].source, "x^2");
        // Pivoter : un quart de tour autour du centre (le centre ne bouge pas).
        let gid = crate::commands::parse_entity_key(&id).unwrap();
        let center = |ed: &EditorController| {
            let (g, pl) = graph_state(ed, gid).unwrap();
            let m = placement_affine(pl, ed.page_origin(pl.page.value), (1.0, 1.0));
            m.apply(vec2(g.size.value.width * 0.5, g.size.value.height * 0.5))
        };
        let c0 = center(&ed);
        assert_eq!(ed.apply(C::RotateGraph { clockwise: true }, 0.0), EditReply::Ok);
        let c1 = center(&ed);
        assert!((c0 - c1).length() < 0.01);
        assert!((graph_state(&ed, gid).unwrap().1.rotation.value - core::f32::consts::FRAC_PI_2).abs() < 1e-5);
        assert!(ed.undo());
        assert!(graph_state(&ed, gid).unwrap().1.rotation.value.abs() < 1e-5);
        // Sans graphe sélectionné : erreurs.
        ed.selection.clear();
        assert!(matches!(ed.apply(C::RotateGraph { clockwise: true }, 0.0), EditReply::Error { .. }));
        assert!(matches!(ed.apply(C::GraphOf { id: None }, 0.0), EditReply::Error { .. }));
        // Placer au centre de la vue.
        assert!(matches!(ed.apply(C::InsertGraph { spec: s2, page: None, origin: None }, 0.0), EditReply::Created { .. }));
        let _ = entity_key(gid);
    }
}
