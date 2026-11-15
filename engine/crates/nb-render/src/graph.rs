//! Graphes de fonctions (fonction `graph`) : géométrie de `nb-plot` → maillage.
//!
//! Courbes, axes, graduations, quadrillage et marqueurs sont des polylignes épaissies (plume
//! bille) ; les **étiquettes** (chiffres, lettres, π, coordonnées) sont mises en page par
//! `nb-text` (parley, polices embarquées) et remplies en règle non nulle. Repère : document,
//! `origin` = coin haut-gauche du cadre du graphe.

use lyon_tessellation::geom::point;
use lyon_tessellation::path::Path;
use lyon_tessellation::{BuffersBuilder, FillOptions, FillTessellator, FillVertex, VertexBuffers};
use nb_ink::{vec2, InkConstants, Rect, Rgba8, Vec2};
use nb_plot::{Graph, HAnchor, Role, VAnchor};
pub use nb_text::label::LabelShaper;

use crate::mesh::{kind, polylines_mesh, Mesh, StrokeMesh, Vertex};

fn rgba(c: [u8; 4]) -> Rgba8 {
    Rgba8::rgba(c[0], c[1], c[2], c[3])
}

/// Contours remplis en règle non nulle (glyphes).
fn fill_nonzero(contours: &[Vec<Vec2>], color: Rgba8, mesh: &mut Mesh) {
    let mut b = Path::builder();
    let mut any = false;
    for c in contours.iter().filter(|c| c.len() >= 3) {
        b.begin(point(c[0].x, c[0].y));
        for p in &c[1..] {
            b.line_to(point(p.x, p.y));
        }
        b.end(true);
        any = true;
    }
    if !any {
        return;
    }
    let path = b.build();
    let mut buffers: VertexBuffers<Vertex, u32> = VertexBuffers::new();
    let col = [color.r, color.g, color.b, color.a];
    let base = mesh.vertices.len() as u32;
    let ok = FillTessellator::new().tessellate_path(
        &path,
        &FillOptions::non_zero().with_tolerance(0.02),
        &mut BuffersBuilder::new(&mut buffers, |v: FillVertex| {
            let p = v.position();
            Vertex { pos: [p.x, p.y], z: 0.0, color: col, opacity: 1.0, kind: kind::SOLID }
        }),
    );
    if ok.is_ok() {
        mesh.vertices.extend_from_slice(&buffers.vertices);
        mesh.indices.extend(buffers.indices.iter().map(|i| i + base));
    }
}

/// Maillage d'un graphe placé à `origin` (document), étiquettes comprises.
pub fn graph_mesh(graph: &Graph, origin: Vec2, labels: &mut LabelShaper, c: &InkConstants) -> StrokeMesh {
    graph_mesh_affine(graph, &nb_ink::Affine::translate(origin), labels, c)
}

/// Maillage d'un graphe transformé par `m` (repère du graphe → document : placement avec
/// rotation ; l'échelle est déjà dans la taille du graphe). Les épaisseurs restent exactes pour
/// une transformation rigide.
pub fn graph_mesh_affine(graph: &Graph, m: &nb_ink::Affine, labels: &mut LabelShaper, c: &InkConstants) -> StrokeMesh {
    let mut out = graph_mesh_local(graph, labels, c);
    let mut b = Rect::EMPTY;
    for v in &mut out.mesh.vertices {
        let p = m.apply(vec2(v.pos[0], v.pos[1]));
        v.pos = [p.x, p.y];
        b.include(p);
    }
    for q in [vec2(0.0, 0.0), vec2(graph.width, 0.0), vec2(graph.width, graph.height), vec2(0.0, graph.height)] {
        b.include(m.apply(q));
    }
    out.bounds = (!out.mesh.is_empty()).then_some(b);
    out
}

fn graph_mesh_local(graph: &Graph, labels: &mut LabelShaper, c: &InkConstants) -> StrokeMesh {
    let origin = Vec2::ZERO;
    let mut mesh = Mesh::default();
    // Ordre : quadrillage, axes et graduations, courbes, marqueurs (le premier dessiné est
    // dessous ; une même profondeur pour tout le graphe).
    let order = |r: Role| match r {
        Role::Grid => 0,
        Role::Axis | Role::Tick => 1,
        Role::Curve(_) => 2,
        Role::Marker => 3,
    };
    let mut lines: Vec<&nb_plot::Polyline> = graph.polylines.iter().collect();
    lines.sort_by_key(|p| std::cmp::Reverse(order(p.role)));
    for p in lines {
        let mut pts: Vec<Vec2> = p.points.iter().map(|q| origin + vec2(q[0], q[1])).collect();
        if p.closed {
            if let Some(f) = pts.first().copied() {
                pts.push(f);
            }
        }
        if pts.len() >= 2 {
            polylines_mesh(&[pts], p.width.max(0.3), rgba(p.color), false, c, &mut mesh);
        }
    }
    for l in &graph.labels {
        let o = labels.outline(&l.text, l.size);
        let x = match l.h {
            HAnchor::Start => l.pos[0],
            HAnchor::Middle => l.pos[0] - 0.5 * o.width,
            HAnchor::End => l.pos[0] - o.width,
        };
        let y = match l.v {
            VAnchor::Top => l.pos[1],
            VAnchor::Middle => l.pos[1] - 0.5 * o.height,
            VAnchor::Bottom => l.pos[1] - o.height,
        };
        let contours: Vec<Vec<Vec2>> = o.contours.iter().map(|c| c.iter().map(|p| origin + vec2(x + p[0], y + p[1])).collect()).collect();
        fill_nonzero(&contours, rgba(l.color), &mut mesh);
    }
    let mut b = Rect::EMPTY;
    for v in &mesh.vertices {
        b.include(vec2(v.pos[0], v.pos[1]));
    }
    let frame = Rect::new(origin.x, origin.y, origin.x + graph.width, origin.y + graph.height);
    StrokeMesh { layer: Some(nb_ink::Layer::Ink), bounds: (!mesh.is_empty()).then(|| b.union(&frame)), mesh }
}
