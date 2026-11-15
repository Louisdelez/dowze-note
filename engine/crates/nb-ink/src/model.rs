//! Pont avec `nb-model` : encres, formes et placements du modèle ↔ géométrie de `nb-ink`, et
//! construction des ops (gomme, formes, sélection) sans structures parallèles.

use crate::boolean::{contours_to_shapes, decode_contours, encode_shapes, ErasedPiece, Shape};
use crate::color::Rgba8;
use crate::constants::InkConstants;
use crate::fit::EncodedStroke;
use crate::geom::{vec2, Affine, Vec2};
use crate::shapes::{pt, Recognized};
use crate::stroke::Stroke;
use crate::tool::{Brush, Nib, StrokeStyle, Tool};
use nb_model::entities::{GroupProps, InkEntity, InkPatch, InkProps, PlacementPatch, PlacementProps, PlacementState, ShapePatch, ShapeProps};
use nb_model::ids::{EntityId, PageId};
use nb_model::op::{DeleteTarget, Payload, PlacementChange};
use nb_model::values::{Color, Point, Scale, StrokeParams};

pub fn color_to_model(c: Rgba8) -> Color {
    Color { r: c.r, g: c.g, b: c.b, a: c.a }
}
pub fn color_from_model(c: Color) -> Rgba8 {
    Rgba8::rgba(c.r, c.g, c.b, c.a)
}

pub fn tool_to_model(t: Tool) -> nb_model::values::Tool {
    use nb_model::values::Tool as M;
    match t {
        Tool::Pen => M::Pen,
        Tool::Pencil => M::Pencil,
        Tool::Highlighter => M::Highlighter,
        Tool::Tape => M::Tape,
        Tool::WholeEraser => M::WholeEraser,
        Tool::PartialEraser => M::PartialEraser,
        Tool::Selection => M::Selection,
        Tool::Laser => M::Laser,
    }
}

pub fn tool_from_model(t: nb_model::values::Tool) -> Tool {
    use nb_model::values::Tool as M;
    match t {
        M::Pen => Tool::Pen,
        M::Pencil => Tool::Pencil,
        M::Highlighter => Tool::Highlighter,
        M::Tape => Tool::Tape,
        M::WholeEraser => Tool::WholeEraser,
        M::PartialEraser => Tool::PartialEraser,
        M::Selection => Tool::Selection,
        M::Laser => Tool::Laser,
    }
}

pub fn style_to_model(s: StrokeStyle) -> nb_model::values::StrokeStyle {
    use nb_model::values::StrokeStyle as M;
    match s {
        StrokeStyle::VariableWidth => M::VariableWidth,
        StrokeStyle::FixedWidth => M::FixedWidth,
        StrokeStyle::Dash => M::Dash,
        StrokeStyle::Dots => M::Dots,
    }
}

pub fn style_from_model(s: nb_model::values::StrokeStyle) -> StrokeStyle {
    use nb_model::values::StrokeStyle as M;
    match s {
        M::VariableWidth => StrokeStyle::VariableWidth,
        M::FixedWidth => StrokeStyle::FixedWidth,
        M::Dash => StrokeStyle::Dash,
        M::Dots => StrokeStyle::Dots,
    }
}

/// Transformation de placement (origine, rotation, échelle) → page.
pub fn placement_affine(p: &PlacementState) -> Affine {
    Affine::from_placement(vec2(p.origin.value.x, p.origin.value.y), p.rotation.value, p.scale.value.x, p.scale.value.y)
}

/// Pinceau d'une encre du modèle.
pub fn brush_from_ink(props: &InkProps, c: &InkConstants) -> Brush {
    let mut b = Brush::fountain(c);
    b.tool = tool_from_model(props.tool);
    b.style = style_from_model(props.style);
    b.color = color_from_model(props.color);
    b.width = props.width;
    b.nib = match (props.nib_angle, props.nib_flatness) {
        (Some(a), Some(f)) => Some(Nib { follow_roll: false, ..Nib::from_model(a as i16, f as i16) }),
        _ => None,
    };
    if let Some(sm) = props.style_map.first() {
        b.seed = sm.pencil_seed as u32;
        b.dash_phase = sm.dash_phase;
        b.dash_period = sm.dash_period;
    }
    b
}

/// Valeurs courantes d'une encre matérialisée.
pub fn ink_props(ink: &InkEntity) -> InkProps {
    let s = &ink.state;
    InkProps {
        tool: s.tool.value,
        style: s.style.value,
        tape_pattern: s.tape_pattern.value,
        color: s.color.value,
        width: s.width.value,
        path: ink.full_path().unwrap_or_else(|_| s.path.value.clone()),
        custom_path: s.custom_path.value.clone(),
        fill_path: s.fill_path.value.clone(),
        fill_color: s.fill_color.value,
        style_map: s.style_map.value.clone(),
        audio_duration: s.audio_duration.value,
        nib_angle: s.nib_angle.value,
        nib_flatness: s.nib_flatness.value,
        effects: s.effects.value,
        effects_tinted: s.effects_tinted.value,
    }
}

/// Encre du modèle décodée en coordonnées de page : traits (un par sous-chemin), contour
/// personnalisé et remplissage éventuels.
#[derive(Clone, Debug)]
pub struct DecodedInk {
    pub strokes: Vec<Stroke>,
    pub custom: Option<Vec<Shape>>,
    pub fill: Option<(Vec<Shape>, Rgba8)>,
}

pub fn decode_ink(props: &InkProps, placement: &PlacementState, c: &InkConstants) -> Result<DecodedInk, crate::encoding::DecodeError> {
    let brush = brush_from_ink(props, c);
    let m = placement_affine(placement);
    let enc = EncodedStroke { brush, origin: Vec2::ZERO, path: props.path.clone() };
    let mut strokes = enc.decode_all(c)?;
    let scale = (m.determinant().abs()).sqrt();
    for s in &mut strokes {
        for p in &mut s.points {
            p.pos = m.apply(p.pos);
            p.width *= scale;
        }
        s.brush.width *= scale;
    }
    let shapes_of = |bytes: &Option<Vec<u8>>| -> Result<Option<Vec<Shape>>, crate::encoding::DecodeError> {
        match bytes {
            Some(b) if !b.is_empty() => {
                let cs: Vec<Vec<Vec2>> = decode_contours(b, Vec2::ZERO, 0.5)?.into_iter().map(|c| c.into_iter().map(|p| m.apply(p)).collect()).collect();
                Ok(Some(contours_to_shapes(&cs)))
            }
            _ => Ok(None),
        }
    };
    let custom = shapes_of(&props.custom_path)?;
    let fill = shapes_of(&props.fill_path)?.map(|s| (s, color_from_model(props.fill_color.unwrap_or(props.color))));
    Ok(DecodedInk { strokes, custom, fill })
}

/// `CreateInk` d'un trait (origine = premier point, chemin relatif).
pub fn create_ink(page: PageId, stroke: &Stroke, custom: Option<&[Shape]>, tape_pattern: Option<i8>, c: &InkConstants) -> Payload {
    let enc = EncodedStroke::encode(stroke, c);
    let b = &stroke.brush;
    let style_map = if b.seed != 0 || b.dash_phase != 0.0 || b.dash_period != 0.0 {
        vec![StrokeParams { pencil_seed: b.seed as i32, pencil_reference: Point::default(), dash_phase: b.dash_phase, dash_period: b.dash_period }]
    } else {
        Vec::new()
    };
    let (nib_angle, nib_flatness) = match b.nib {
        Some(n) => {
            let (a, f) = n.to_model();
            (Some(a as u16), Some(f as u16))
        }
        None => (None, None),
    };
    let props = InkProps {
        tool: tool_to_model(b.tool),
        style: style_to_model(b.style),
        tape_pattern: if b.tool == Tool::Tape { tape_pattern } else { None },
        color: color_to_model(b.color),
        width: b.width,
        path: enc.path,
        custom_path: custom.map(|s| encode_shapes(s, enc.origin)),
        style_map,
        nib_angle,
        nib_flatness,
        ..InkProps::default()
    };
    Payload::CreateInk { placement: PlacementProps { page, origin: Point::new(enc.origin.x, enc.origin.y), ..PlacementProps::default() }, props: Box::new(props) }
}

/// Lot de la gomme partielle : suppression de l'original **avant** les créations (référence).
pub fn erase_payloads(page: PageId, original: EntityId, pieces: &[ErasedPiece], tape_pattern: Option<i8>, c: &InkConstants) -> Vec<Payload> {
    let mut out = vec![Payload::SetDeleted { delete: vec![DeleteTarget::Entity(original)], revive: Vec::new() }];
    for p in pieces {
        out.push(create_ink(page, &p.stroke, Some(&p.shapes), tape_pattern, c));
    }
    out
}

/// `CreateShape` d'une forme reconnue (bordure = largeur du pinceau, défaut 4).
pub fn create_shape(page: PageId, r: &Recognized, brush: &Brush, fill: Option<Rgba8>) -> Payload {
    let props = ShapeProps {
        geometry: r.geometry.clone(),
        tool: tool_to_model(brush.tool),
        style: style_to_model(if brush.style == StrokeStyle::VariableWidth { StrokeStyle::FixedWidth } else { brush.style }),
        color: color_to_model(brush.color),
        border_width: brush.width,
        fill_color: fill.map(color_to_model),
        ..ShapeProps::default()
    };
    Payload::CreateShape {
        placement: PlacementProps { page, origin: pt(r.origin), rotation: r.rotation, ..PlacementProps::default() },
        props: Box::new(props),
    }
}

/// Patch de placement après une transformation de sélection (`None` si non représentable).
pub fn transform_patch(m: &Affine, p: &PlacementState) -> Option<PlacementPatch> {
    let (o, rot, sx, sy) = crate::select::transform_placement(m, vec2(p.origin.value.x, p.origin.value.y), p.rotation.value, p.scale.value.x, p.scale.value.y)?;
    Some(PlacementPatch { origin: Some(Point::new(o.x, o.y)), rotation: Some(rot), scale: Some(Scale { x: sx, y: sy }), ..PlacementPatch::default() })
}

pub fn modify_placements(changes: Vec<(EntityId, PlacementPatch)>) -> Payload {
    Payload::ModifyPlacements(changes.into_iter().map(|(target, patch)| PlacementChange { target, patch }).collect())
}

/// Recolorer / restyler des encres.
pub fn restyle_inks(inks: Vec<EntityId>, color: Option<Rgba8>, width: Option<f32>, style: Option<StrokeStyle>) -> Payload {
    Payload::ModifyInks {
        inks,
        placement: Box::default(),
        patch: Box::new(InkPatch { color: color.map(color_to_model), width, style: style.map(style_to_model), ..InkPatch::default() }),
    }
}

/// Recolorer / restyler des formes (contour, remplissage, épaisseur, style).
pub fn restyle_shapes(shapes: Vec<EntityId>, color: Option<Rgba8>, fill: Option<Option<Rgba8>>, border: Option<f32>, style: Option<StrokeStyle>) -> Payload {
    Payload::ModifyShapes {
        shapes,
        placement: Box::default(),
        patch: Box::new(ShapePatch {
            color: color.map(color_to_model),
            fill_color: fill.map(|f| f.map(color_to_model)),
            border_width: border,
            style: style.map(style_to_model),
            ..ShapePatch::default()
        }),
    }
}

pub fn group(members: Vec<EntityId>) -> Payload {
    Payload::CreateGroup(GroupProps { members })
}

/// Dégrouper = supprimer l'entité groupe (les membres restent).
pub fn ungroup(group: EntityId) -> Payload {
    Payload::SetDeleted { delete: vec![DeleteTarget::Entity(group)], revive: Vec::new() }
}

/// Ordre z : `z` explicite pour chaque entité (premier plan = max + 1…).
pub fn set_z(ids: &[EntityId], first_z: i64) -> Payload {
    modify_placements(ids.iter().enumerate().map(|(i, id)| (*id, PlacementPatch { z: Some(Some(first_z + i as i64)), ..PlacementPatch::default() })).collect())
}

pub fn set_locked(ids: &[EntityId], locked: bool) -> Payload {
    modify_placements(ids.iter().map(|id| (*id, PlacementPatch { locked: Some(locked), ..PlacementPatch::default() })).collect())
}

/// Duplique (ou colle) une encre ou une forme décalée de `offset`.
pub fn duplicate(placement: &PlacementState, body: &nb_model::entities::EntityBody, offset: Vec2) -> Option<Payload> {
    let mut pl = PlacementProps {
        page: placement.page.value,
        origin: Point::new(placement.origin.value.x + offset.x, placement.origin.value.y + offset.y),
        rotation: placement.rotation.value,
        scale: placement.scale.value,
        z: None,
        locked: false,
    };
    match body {
        nb_model::entities::EntityBody::Ink(ink) => Some(Payload::CreateInk { placement: pl, props: Box::new(ink_props(ink)) }),
        nb_model::entities::EntityBody::Shape(s) => {
            pl.locked = false;
            let props = ShapeProps {
                geometry: s.geometry.value.clone(),
                tool: s.tool.value,
                style: s.style.value,
                tape_pattern: s.tape_pattern.value,
                color: s.color.value,
                border_width: s.border_width.value,
                fill_color: s.fill_color.value,
                smart_highlight: s.smart_highlight.value,
                force: s.force.value,
                effects: s.effects.value,
                effects_tinted: s.effects_tinted.value,
                measurement_unit: s.measurement_unit.value,
            };
            Some(Payload::CreateShape { placement: pl, props: Box::new(props) })
        }
        nb_model::entities::EntityBody::Graph(g) => Some(Payload::CreateGraph { placement: pl, props: Box::new(g.props()) }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eraser::EraserPath;
    use crate::sample::InputSample;
    use crate::stroke::build_stroke;
    use nb_model::prelude::{Note, NoteHeader, SiteId};

    #[test]
    fn ink_roundtrip_through_note_and_exact_erase() {
        let c = InkConstants::default();
        let mut note = Note::new(NoteHeader::default(), SiteId(1));
        let page = note.append_page();
        let samples: Vec<InputSample> = (0..60).map(|i| InputSample::new(50.0 + i as f32 * 2.0, 80.0, i as f64 * 8.0)).collect();
        let stroke = build_stroke(Brush::ballpoint(&c), &c, &samples).unwrap();
        note.commit(create_ink(page, &stroke, None, None, &c));
        let state = note.state();
        let (id, ink, placement) = state
            .live_entities()
            .find_map(|e| match &e.body {
                nb_model::entities::EntityBody::Ink(i) => Some((e.id, i.clone(), e.placement.clone().unwrap())),
                _ => None,
            })
            .unwrap();
        let dec = decode_ink(&ink_props(&ink), &placement, &c).unwrap();
        assert_eq!(dec.strokes.len(), 1);
        assert!((dec.strokes[0].points[0].pos - vec2(50.0, 80.0)).length() < 0.05);
        // Gomme exacte au milieu → suppression puis deux encres avec chemin personnalisé.
        let pieces = crate::boolean::erase_exact(&dec.strokes[0], None, &EraserPath::segment(vec2(110.0, 60.0), vec2(110.0, 100.0), 5.0), &c).unwrap();
        let ops = erase_payloads(page, id, &pieces, None, &c);
        assert!(matches!(ops[0], Payload::SetDeleted { .. }));
        note.commit_group(ops);
        let inks: Vec<_> = note.state().live_entities().filter_map(|e| match &e.body {
            nb_model::entities::EntityBody::Ink(i) => Some((i.clone(), e.placement.clone().unwrap())),
            _ => None,
        }).collect();
        assert_eq!(inks.len(), 2);
        for (i, p) in inks {
            let d = decode_ink(&ink_props(&i), &p, &c).unwrap();
            assert!(d.custom.is_some());
        }
    }

    #[test]
    fn transform_patch_moves_origin() {
        let c = InkConstants::default();
        let mut note = Note::new(NoteHeader::default(), SiteId(1));
        let page = note.append_page();
        let stroke = build_stroke(Brush::ballpoint(&c), &c, &[InputSample::new(10.0, 10.0, 0.0), InputSample::new(20.0, 10.0, 8.0)]).unwrap();
        note.commit(create_ink(page, &stroke, None, None, &c));
        let e = note.state().live_entities().next().unwrap().clone();
        let patch = transform_patch(&Affine::translate(vec2(5.0, -5.0)), e.placement.as_ref().unwrap()).unwrap();
        note.commit(modify_placements(vec![(e.id, patch)]));
        let o = note.state().entity(e.id).unwrap().placement.as_ref().unwrap().origin.value;
        assert!((o.x - 15.0).abs() < 1e-3 && (o.y - 5.0).abs() < 1e-3);
    }
}
