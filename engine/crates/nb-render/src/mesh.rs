//! Tessellation des contours de `nb-ink` en maillages GPU (lyon, règle non nulle).

use bytemuck::{Pod, Zeroable};
use lyon_tessellation::math::point;
use lyon_tessellation::path::Path;
use lyon_tessellation::{BuffersBuilder, FillOptions, FillTessellator, FillVertex, VertexBuffers};
use nb_ink::laser::LaserTrail;
use nb_ink::{stroke_outline, Brush, InkConstants, Layer, Outline, OutlineVertex, PenKind, Rect, Rgba8, Stroke, StrokePoint, Vec2};

/// Modes de fragment (8 bits bas de `Vertex::kind`, la graine du crayon dans les 24 bits hauts).
pub mod kind {
    pub const SOLID: u32 = 0;
    pub const PENCIL: u32 = 1;
    pub const TAPE: u32 = 2;
}

/// Sommet GPU : 24 octets. `z` est la profondeur du trait (attribuée par le moteur de rendu) :
/// tous les morceaux d'un même trait partagent la même profondeur, et le test `Less` fait que
/// chaque échantillon n'est écrit qu'une fois par trait (union sans double mélange).
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable, PartialEq)]
pub struct Vertex {
    pub pos: [f32; 2],
    pub z: f32,
    pub color: [u8; 4],
    pub opacity: f32,
    pub kind: u32,
}

impl Vertex {
    pub const ATTRIBS: [wgpu::VertexAttribute; 5] =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32, 2 => Unorm8x4, 3 => Float32, 4 => Uint32];
    pub fn layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: core::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &Self::ATTRIBS,
        }
    }
}

/// Maillage indexé.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }
    pub fn clear(&mut self) {
        self.vertices.clear();
        self.indices.clear();
    }
    pub fn append(&mut self, o: &Mesh) {
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&o.vertices);
        self.indices.extend(o.indices.iter().map(|i| i + base));
    }
    /// Rectangle plein (repère courant).
    pub fn push_rect(&mut self, r: Rect, color: Rgba8) {
        let base = self.vertices.len() as u32;
        let c = [color.r, color.g, color.b, color.a];
        for p in [[r.min.x, r.min.y], [r.max.x, r.min.y], [r.max.x, r.max.y], [r.min.x, r.max.y]] {
            self.vertices.push(Vertex { pos: p, z: 0.0, color: c, opacity: 1.0, kind: kind::SOLID });
        }
        self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// Tessellation d'un contour : éventails pour les morceaux convexes, lyon (règle non nulle)
/// pour chaque morceau courbe, séparément. L'union des morceaux est faite au GPU (profondeur).
pub fn tessellate_outline(outline: &Outline, color: Rgba8, kind: u32, tolerance: f32, mesh: &mut Mesh) {
    let col = [color.r, color.g, color.b, color.a];
    let mut tess: Option<FillTessellator> = None;
    for (ci, c) in outline.contours.iter().enumerate() {
        if c.len() < 3 {
            continue;
        }
        let base = mesh.vertices.len() as u32;
        if outline.convex.get(ci).copied().unwrap_or(false) {
            mesh.vertices.extend(c.iter().map(|v| Vertex { pos: [v.pos.x, v.pos.y], z: 0.0, color: col, opacity: v.opacity, kind }));
            for k in 1..c.len() as u32 - 1 {
                mesh.indices.extend_from_slice(&[base, base + k, base + k + 1]);
            }
            continue;
        }
        let mut b = Path::builder_with_attributes(1);
        let OutlineVertex { pos, opacity } = c[0];
        b.begin(point(pos.x, pos.y), &[opacity]);
        for v in &c[1..] {
            b.line_to(point(v.pos.x, v.pos.y), &[v.opacity]);
        }
        b.end(true);
        let path = b.build();
        let mut buffers: VertexBuffers<Vertex, u32> = VertexBuffers::new();
        let res = tess.get_or_insert_with(FillTessellator::new).tessellate_path(
            &path,
            &FillOptions::non_zero().with_tolerance(tolerance),
            &mut BuffersBuilder::new(&mut buffers, |mut v: FillVertex| {
                let p = v.position();
                let op = v.interpolated_attributes().first().copied().unwrap_or(1.0);
                Vertex { pos: [p.x, p.y], z: 0.0, color: col, opacity: op, kind }
            }),
        );
        if let Err(e) = res {
            log::warn!("tessellation échouée : {e:?}");
            continue;
        }
        mesh.vertices.extend_from_slice(&buffers.vertices);
        mesh.indices.extend(buffers.indices.iter().map(|i| i + base));
    }
}

/// Maillage d'un trait, prêt pour le GPU.
#[derive(Clone, Debug, Default)]
pub struct StrokeMesh {
    pub layer: Option<Layer>,
    pub mesh: Mesh,
    pub bounds: Option<Rect>,
}

fn kind_for(brush: &Brush) -> u32 {
    match brush.kind() {
        PenKind::Pencil => kind::PENCIL | ((brush.seed & 0x00ff_ffff) << 8),
        PenKind::Tape => kind::TAPE | ((brush.tape_pattern as u32 & 0xff) << 8) | ((brush.tape_revealed as u32) << 16),
        _ => kind::SOLID,
    }
}

/// Tessellation d'une suite de points avec un pinceau (trait en direct ou validé).
pub fn points_mesh(points: &[StrokePoint], brush: &Brush, c: &InkConstants, mesh: &mut Mesh) {
    let outline = stroke_outline(points, brush, c);
    tessellate_outline(&outline, brush.color, kind_for(brush), c.tolerance(brush.width), mesh);
}

/// Tessellation d'un trait validé.
pub fn stroke_mesh(stroke: &Stroke, c: &InkConstants) -> StrokeMesh {
    let mut mesh = Mesh::default();
    points_mesh(&stroke.points, &stroke.brush, c, &mut mesh);
    StrokeMesh { layer: Some(stroke.brush.layer()), mesh, bounds: Some(stroke.bounds()) }
}

/// Traînée laser : halo large et translucide + cœur, opacité qui décroît avec l'âge.
pub fn laser_mesh(trail: &LaserTrail, now_ms: f64, brush: &Brush, c: &InkConstants, mesh: &mut Mesh) {
    let segs = trail.segments(now_ms);
    let mut runs: Vec<Vec<StrokePoint>> = Vec::new();
    for (a, b, aa, ab) in segs {
        let pa = StrokePoint { opacity: aa, ..StrokePoint::new(a, brush.width) };
        let pb = StrokePoint { opacity: ab, ..StrokePoint::new(b, brush.width) };
        match runs.last_mut() {
            Some(r) if r.last().map(|p| p.pos) == Some(a) => r.push(pb),
            _ => runs.push(vec![pa, pb]),
        }
    }
    let mut halo = *brush;
    halo.width = brush.width * 3.0;
    halo.color = brush.color.with_alpha_f(0.22);
    let mut core = *brush;
    core.color = Rgba8::rgb(255, 250, 250);
    core.width = brush.width * 0.45;
    // Trois couches superposées : profondeur relative 0 (halo), 1, 2 (cœur au-dessus).
    for (layer, (b, wk)) in [(halo, 3.0), (*brush, 1.0), (core, 0.45)].into_iter().enumerate() {
        for run in &runs {
            let pts: Vec<StrokePoint> = run.iter().map(|p| StrokePoint { width: brush.width * wk * (0.4 + 0.6 * p.opacity), ..*p }).collect();
            let outline = stroke_outline(&pts, &b, c);
            let start = mesh.vertices.len();
            tessellate_outline(&outline, b.color, kind::SOLID, c.tolerance(b.width) * 2.0, mesh);
            for v in &mut mesh.vertices[start..] {
                v.z = layer as f32;
            }
        }
    }
}

/// Anneau (curseur de gomme) : bande de triangles.
pub fn ring_mesh(center: Vec2, radius: f32, thickness: f32, color: Rgba8, mesh: &mut Mesh) {
    let n = 64u32;
    let base = mesh.vertices.len() as u32;
    let col = [color.r, color.g, color.b, color.a];
    for i in 0..n {
        let a = i as f32 / n as f32 * core::f32::consts::TAU;
        let d = Vec2 { x: a.cos(), y: a.sin() };
        for r in [radius + thickness * 0.5, (radius - thickness * 0.5).max(0.0)] {
            let p = center + d * r;
            mesh.vertices.push(Vertex { pos: [p.x, p.y], z: 0.0, color: col, opacity: 1.0, kind: kind::SOLID });
        }
    }
    for i in 0..n {
        let (o0, i0) = (base + 2 * i, base + 2 * i + 1);
        let (o1, i1) = (base + 2 * ((i + 1) % n), base + 2 * ((i + 1) % n) + 1);
        mesh.indices.extend_from_slice(&[o0, o1, i0, i0, o1, i1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nb_ink::synth;

    #[test]
    fn stroke_tessellates() {
        let c = InkConstants::default();
        let s = nb_ink::build_stroke(Brush::fountain(&c), &c, &synth::wave(nb_ink::vec2(10.0, 50.0), 200.0, 20.0, 0.0)).unwrap();
        let m = stroke_mesh(&s, &c);
        assert!(m.mesh.indices.len() > 30);
        assert_eq!(m.mesh.indices.len() % 3, 0);
        assert!(m.mesh.indices.iter().all(|&i| (i as usize) < m.mesh.vertices.len()));
        // Aire tessellée ≈ aire attendue (longueur × largeur moyenne), à 25 % près.
        let mut area = 0.0;
        for t in m.mesh.indices.chunks(3) {
            let [a, b, cc] = [t[0], t[1], t[2]].map(|i| m.mesh.vertices[i as usize].pos);
            area += ((b[0] - a[0]) * (cc[1] - a[1]) - (cc[0] - a[0]) * (b[1] - a[1])).abs() * 0.5;
        }
        let mean_w = s.points.iter().map(|p| p.width).sum::<f32>() / s.points.len() as f32;
        let expected = s.length() * mean_w;
        // Les morceaux se chevauchent (union au GPU) : l'aire cumulée majore l'aire réelle.
        assert!(area > expected * 0.8 && area < expected * 3.0, "{area} vs {expected}");
    }
}

// ------------------------------------------------------------------------------------------
// Chemins personnalisés, formes, connecteurs, niveau de détail, superpositions
// ------------------------------------------------------------------------------------------

use nb_ink::boolean::Shape as InkShape;

/// Formes (contour extérieur + trous) remplies en pair-impair : chemins personnalisés et de
/// remplissage (`EncodedCustomPath`, `EncodedFillPath`).
pub fn shapes_mesh(shapes: &[InkShape], color: Rgba8, kind: u32, opacity: f32, tolerance: f32, mesh: &mut Mesh) {
    let mut b = Path::builder();
    let mut any = false;
    for c in shapes.iter().flatten() {
        if c.len() < 3 {
            continue;
        }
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
    let res = FillTessellator::new().tessellate_path(
        &path,
        &FillOptions::even_odd().with_tolerance(tolerance),
        &mut BuffersBuilder::new(&mut buffers, |v: FillVertex| {
            let p = v.position();
            Vertex { pos: [p.x, p.y], z: 0.0, color: col, opacity, kind }
        }),
    );
    if res.is_ok() {
        mesh.vertices.extend_from_slice(&buffers.vertices);
        mesh.indices.extend(buffers.indices.iter().map(|i| i + base));
    }
}

/// Maillage d'une encre décodée du modèle : remplissage, puis contour personnalisé (s'il existe)
/// ou contour calculé ; tirets/points coupés = motif ∩ contour personnalisé.
pub fn decoded_ink_mesh(ink: &nb_ink::model::DecodedInk, c: &InkConstants) -> StrokeMesh {
    let mut mesh = Mesh::default();
    let mut bounds = Rect::EMPTY;
    let Some(first) = ink.strokes.first() else { return StrokeMesh::default() };
    let brush = first.brush;
    if let Some((fill, col)) = &ink.fill {
        shapes_mesh(fill, *col, kind::SOLID, 1.0, c.tolerance(1.0), &mut mesh);
        bounds = bounds.union(&nb_ink::boolean::shapes_bounds(fill));
    }
    let fill_end = mesh.vertices.len();
    match &ink.custom {
        Some(shapes) => {
            let opacity = first.points.iter().map(|p| p.opacity).sum::<f32>() / first.points.len().max(1) as f32;
            let shapes = if matches!(brush.style, nb_ink::StrokeStyle::Dash | nb_ink::StrokeStyle::Dots) {
                ink.strokes.iter().flat_map(|s| nb_ink::boolean::dashed_custom(s, shapes, c)).collect()
            } else {
                shapes.clone()
            };
            shapes_mesh(&shapes, brush.color, kind_for(&brush), opacity, c.tolerance(brush.width), &mut mesh);
            bounds = bounds.union(&nb_ink::boolean::shapes_bounds(&shapes));
        }
        None => {
            for s in &ink.strokes {
                points_mesh(&s.points, &s.brush, c, &mut mesh);
                bounds = bounds.union(&s.bounds());
            }
        }
    }
    if fill_end > 0 {
        for v in &mut mesh.vertices[fill_end..] {
            v.z = 1.0;
        }
    }
    StrokeMesh { layer: Some(brush.layer()), mesh, bounds: Some(bounds) }
}

/// Maillage de niveau de détail (zooms faibles) : ligne centrale simplifiée à `tol` pt et arcs
/// grossiers. Environ 3 à 5 fois moins de sommets.
pub fn stroke_mesh_lod(stroke: &Stroke, c: &InkConstants, tol: f32) -> Mesh {
    let mut lc = *c;
    lc.arc_tolerance = tol;
    lc.outline_spacing = (tol * 4.0).max(c.outline_spacing);
    let pts = nb_ink::simplify::simplify(&stroke.points, tol, 0.25);
    let mut mesh = Mesh::default();
    points_mesh(&pts, &stroke.brush, &lc, &mut mesh);
    mesh
}

/// Paramètres de tracé d'une forme ou d'un connecteur.
#[derive(Clone, Copy, Debug)]
pub struct ShapeStyle {
    pub color: Rgba8,
    pub fill: Option<Rgba8>,
    pub border: f32,
    pub style: nb_ink::StrokeStyle,
    /// Outil surligneur : couche « sous l'encre ».
    pub highlighter: bool,
}

fn border_brush(st: &ShapeStyle, c: &InkConstants) -> Brush {
    let mut b = match st.style {
        nb_ink::StrokeStyle::Dash => Brush::dashed(c),
        nb_ink::StrokeStyle::Dots => Brush::dotted(c),
        _ => Brush::ballpoint(c),
    };
    b.color = st.color;
    b.width = st.border;
    b
}

/// Polyligne → points de trait densifiés linéairement (côtés droits, coins nets ; fermée : on
/// reboucle sur le premier côté pour que la jointure soit ronde).
fn polyline_points(pts: &[Vec2], closed: bool, w: f32) -> Vec<StrokePoint> {
    let mut path: Vec<Vec2> = pts.to_vec();
    if closed && pts.len() > 2 {
        path.push(pts[0]);
        path.push(pts[0].lerp(pts[1], 0.5));
    }
    let step = (w * 0.25).clamp(0.2, 1.0);
    let mut v = Vec::with_capacity(path.len() * 4);
    for (i, p) in path.iter().enumerate() {
        if i > 0 {
            let a = path[i - 1];
            let n = ((a.distance(*p) / step).ceil() as usize).clamp(1, 4096);
            for k in 1..n {
                v.push(StrokePoint::new(a.lerp(*p, k as f32 / n as f32), w));
            }
        }
        v.push(StrokePoint::new(*p, w));
    }
    v
}

/// Maillage d'une forme du modèle (`ShapeGeometry` + placement) : remplissage puis contour
/// (bordure, défaut 4, style plein / tirets / points), pointe de flèche.
pub fn shape_mesh(geometry: &nb_model::values::ShapeGeometry, placement: &nb_ink::Affine, st: &ShapeStyle, c: &InkConstants) -> StrokeMesh {
    let (pts, closed) = nb_ink::shapes::shape_polyline(geometry, placement, c.tolerance(st.border.max(1.0)));
    let mut mesh = Mesh::default();
    let mut bounds = Rect::EMPTY;
    for p in &pts {
        bounds.include_circle(*p, st.border * 0.5 + 1.0);
    }
    if let (Some(fill), true) = (st.fill, closed) {
        shapes_mesh(&[vec![pts.clone()]], fill, kind::SOLID, 1.0, 0.05, &mut mesh);
    }
    if st.border > 0.0 {
        let b = border_brush(st, c);
        let mut line = pts.clone();
        // Ligne à flèche : la hampe s'arrête sous la pointe.
        if let nb_model::values::ShapeGeometry::Line { arrow_head: true, .. } = geometry {
            if line.len() >= 2 {
                let n = line.len();
                let dir = line[n - 1] - line[n - 2];
                let head = nb_ink::shapes::arrow_head(line[n - 1], dir, st.border);
                shapes_mesh(&[vec![head.clone()]], st.color, kind::SOLID, 1.0, 0.05, &mut mesh);
                let back = (st.border * 3.0).max(8.0) * 0.8;
                line = nb_ink::connector::trim(&line, 0.0, back);
            }
        }
        let sp = polyline_points(&line, closed, st.border);
        let outline = nb_ink::stroke_outline(&sp, &b, c);
        let start = mesh.vertices.len();
        tessellate_outline(&outline, b.color, kind::SOLID, c.tolerance(st.border), &mut mesh);
        // Contour au-dessus du remplissage du même objet.
        for v in &mut mesh.vertices[start..] {
            v.z = 1.0;
        }
    }
    let layer = if st.highlighter { Layer::Highlight } else { Layer::Ink };
    StrokeMesh { layer: Some(layer), mesh, bounds: Some(bounds) }
}

/// Maillage d'un connecteur : route + extrémités décoratives.
pub fn connector_mesh(route: &[Vec2], start_cap: nb_model::values::Cap, end_cap: nb_model::values::Cap, st: &ShapeStyle, c: &InkConstants) -> StrokeMesh {
    let mut mesh = Mesh::default();
    let mut bounds = Rect::EMPTY;
    if route.len() < 2 {
        return StrokeMesh::default();
    }
    let n = route.len();
    let caps = [
        (start_cap, route[0], route[0] - route[1]),
        (end_cap, route[n - 1], route[n - 1] - route[n - 2]),
    ];
    let mut setback = [0.0f32; 2];
    for (k, (cap, tip, dir)) in caps.iter().enumerate() {
        if let Some(g) = nb_ink::connector::cap_geometry(*cap, *tip, *dir, st.border) {
            setback[k] = g.setback;
            if g.filled {
                shapes_mesh(&[vec![g.polygon.clone()]], st.color, kind::SOLID, 1.0, 0.05, &mut mesh);
            } else {
                let b = border_brush(&ShapeStyle { style: nb_ink::StrokeStyle::FixedWidth, ..*st }, c);
                let sp = polyline_points(&g.polygon, !g.open, st.border);
                tessellate_outline(&nb_ink::stroke_outline(&sp, &b, c), st.color, kind::SOLID, c.tolerance(st.border), &mut mesh);
            }
            for p in &g.polygon {
                bounds.include_circle(*p, st.border);
            }
        }
    }
    let line = nb_ink::connector::trim(route, setback[0], setback[1]);
    let b = border_brush(st, c);
    let sp = polyline_points(&line, false, st.border);
    tessellate_outline(&nb_ink::stroke_outline(&sp, &b, c), st.color, kind::SOLID, c.tolerance(st.border), &mut mesh);
    for p in route {
        bounds.include_circle(*p, st.border);
    }
    StrokeMesh { layer: Some(Layer::Ink), mesh, bounds: Some(bounds) }
}

/// Place les sommets à partir de `from` dans la sous-couche `z` (ordre relatif à l'intérieur
/// d'un même élément : plus grand = dessus).
pub fn raise(mesh: &mut Mesh, from: usize, z: f32) {
    for v in &mut mesh.vertices[from..] {
        v.z = z;
    }
}

/// Polylignes épaissies (superpositions : sélection, règle, guides, étiquettes).
pub fn polylines_mesh(lines: &[Vec<Vec2>], width: f32, color: Rgba8, dashed: bool, c: &InkConstants, mesh: &mut Mesh) {
    let mut b = if dashed { Brush::dashed(c) } else { Brush::ballpoint(c) };
    b.width = width;
    b.color = color;
    for l in lines {
        let pts = polyline_points(l, false, width);
        let o = stroke_outline(&pts, &b, c);
        tessellate_outline(&o, color, kind::SOLID, (width * 0.1).max(0.01), mesh);
    }
}

/// Texte de la petite police au trait.
pub fn label_mesh(text: &str, origin: Vec2, size: f32, color: Rgba8, c: &InkConstants, mesh: &mut Mesh) {
    let lines = nb_ink::glyphs::text_strokes(text, origin, size);
    polylines_mesh(&lines, (size * 0.12).max(0.3), color, false, c, mesh);
}

/// Superposition de sélection : boîte en tirets, poignées carrées, poignée de rotation.
pub fn selection_mesh(bounds: &Rect, zoom: f32, c: &InkConstants) -> Mesh {
    let mut m = Mesh::default();
    let px = 1.0 / zoom.max(1e-3);
    let blue = Rgba8::rgb(0x2f, 0x7c, 0xf6);
    let b = *bounds;
    let corners = vec![b.min, nb_ink::vec2(b.max.x, b.min.y), b.max, nb_ink::vec2(b.min.x, b.max.y), b.min];
    polylines_mesh(&[corners], 1.5 * px, blue, true, c, &mut m);
    let off = 24.0 * px;
    for (h, p) in nb_ink::select::transform_handles(&b, off) {
        let r = 5.0 * px;
        let rect = Rect::new(p.x - r, p.y - r, p.x + r, p.y + r);
        if h == nb_ink::select::TransformHandle::Rotate {
            ring_mesh(p, r, 2.0 * px, blue, &mut m);
            let top = nb_ink::vec2((b.min.x + b.max.x) * 0.5, b.min.y);
            polylines_mesh(&[vec![top, p + nb_ink::vec2(0.0, r)]], 1.0 * px, blue, false, c, &mut m);
        } else {
            let s = m.vertices.len();
            m.push_rect(rect.inflate(px), blue);
            raise(&mut m, s, 1.0);
            let s = m.vertices.len();
            m.push_rect(rect, Rgba8::rgb(255, 255, 255));
            raise(&mut m, s, 2.0);
        }
    }
    m
}

/// Règle : corps translucide, graduations, angle affiché.
pub fn ruler_mesh(r: &nb_ink::tools::Ruler, c: &InkConstants) -> Mesh {
    let mut m = Mesh::default();
    let body = r.polygon();
    shapes_mesh(&[vec![body.to_vec()]], Rgba8::rgba(120, 130, 150, 90), kind::SOLID, 1.0, 0.05, &mut m);
    let (a, bb) = r.edge(nb_ink::tools::RulerEdge::Top);
    let u = (bb - a).normalize_or(nb_ink::vec2(1.0, 0.0));
    let n = nb_ink::vec2(-u.y, u.x);
    let ticks: Vec<Vec<Vec2>> = r.ticks(true).into_iter().map(|(t, rel)| vec![a + u * t, a + u * t + n * (r.width * 0.35 * rel)]).collect();
    let s = m.vertices.len();
    polylines_mesh(&ticks, 0.5, Rgba8::rgba(40, 40, 50, 220), false, c, &mut m);
    raise(&mut m, s, 1.0);
    let label = format!("{:.0}°", r.angle_degrees());
    let size = r.width * 0.3;
    let w = nb_ink::glyphs::text_width(&label, size);
    // Étiquette posée à plat au centre (la police n'est pas tournée).
    let s = m.vertices.len();
    label_mesh(&label, r.center - nb_ink::vec2(w * 0.5, size * 0.1), size, Rgba8::rgb(20, 20, 30), c, &mut m);
    raise(&mut m, s, 2.0);
    m
}

/// Pastille d'étiquette de mesure (hauteur 20, largeur texte + 16, rayon 10) et son texte.
pub fn measure_label_mesh(text: &str, center: Vec2, bg: Rgba8, c: &InkConstants) -> Mesh {
    let mut m = Mesh::default();
    let size = 9.0;
    let tw = nb_ink::glyphs::text_width(text, size);
    let (rect, radius) = nb_ink::tools::label_box(center, tw);
    // Pastille = capsule horizontale.
    let mut b = Brush::ballpoint(c);
    b.width = radius * 2.0;
    let pts = vec![StrokePoint::new(nb_ink::vec2(rect.min.x + radius, center.y), b.width), StrokePoint::new(nb_ink::vec2(rect.max.x - radius, center.y), b.width)];
    tessellate_outline(&stroke_outline(&pts, &b, c), bg, kind::SOLID, 0.05, &mut m);
    let fg = if nb_ink::tools::label_text_is_black([bg.r, bg.g, bg.b]) { Rgba8::rgb(0, 0, 0) } else { Rgba8::rgb(255, 255, 255) };
    let start = m.vertices.len();
    label_mesh(text, nb_ink::vec2(center.x - tw * 0.5, center.y - size * 0.5), size, fg, c, &mut m);
    for v in &mut m.vertices[start..] {
        v.z = 1.0;
    }
    m
}
