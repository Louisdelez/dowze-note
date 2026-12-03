//! Correspondance champ par champ entre les ops `nb-model` et les tables de
//! `docs/specs/format-ntb.fbs` (noms, `id` et valeurs par défaut identiques).
//!
//! L'encodage suppose des ops déjà « exprimables » en `.ntb` (voir [`crate::convert::to_ntb_ops`]) ; le
//! décodage produit des ops brutes, à résoudre puis normaliser ([`crate::convert::from_ntb_ops`]).

use nb_model::entities::*;
use nb_model::ids::{AssetHash, ItemId, OpId, SiteId, Uuid};
use nb_model::op::{DeleteTarget, MoveTarget, Op, Payload, PdfFieldChange, PlacementChange, BODY_TEXT};
use nb_model::text::{Alignment, Boundary, CharStylePatch, ListKind, ParagraphStylePatch, WritingDirection};
use nb_model::values::*;

use crate::fb::{FbError, FbResult, Table, TableNode};

/// Version de schéma écrite (`SchemaVersion`, base 1) : celle de l'application de référence.
pub const SCHEMA_VERSION: u16 = 21;

fn bad<T>(what: &'static str) -> FbResult<T> {
    Err(FbError { pos: 0, what })
}

// ------------------------------------------------------------------------------- structs

fn f32_at(b: &[u8], i: usize) -> f32 {
    f32::from_le_bytes(b[i..i + 4].try_into().expect("4 octets"))
}
fn u32_at(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i..i + 4].try_into().expect("4 octets"))
}
fn u64_at(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i..i + 8].try_into().expect("8 octets"))
}

/// `Id` : site u16, 2 octets de bourrage, timestamp u32.
pub fn enc_id(id: OpId) -> Vec<u8> {
    let mut v = Vec::with_capacity(8);
    v.extend_from_slice(&id.site.0.to_le_bytes());
    v.extend_from_slice(&[0, 0]);
    v.extend_from_slice(&id.counter.to_le_bytes());
    v
}
/// Décode un `Id`.
pub fn dec_id(b: &[u8]) -> OpId {
    OpId::new(SiteId(u16::from_le_bytes([b[0], b[1]])), u32_at(b, 4))
}
/// `SeqId` (12 octets).
pub fn enc_seq(id: ItemId) -> Vec<u8> {
    let mut v = enc_id(id.op);
    v.extend_from_slice(&id.index.to_le_bytes());
    v
}
/// Décode un `SeqId`.
pub fn dec_seq(b: &[u8]) -> ItemId {
    ItemId::new(dec_id(b), u32_at(b, 8))
}
fn enc_boundary(b: Boundary) -> Vec<u8> {
    let (loc, t) = match b {
        Boundary::Before(c) => (c, 0u8),
        Boundary::After(c) => (c, 1),
        Boundary::Start => (ItemId::default(), 2),
        Boundary::End => (ItemId::default(), 3),
    };
    let mut v = enc_seq(loc);
    v.extend_from_slice(&[t, 0, 0, 0]);
    v
}
fn dec_boundary(b: &[u8]) -> FbResult<Boundary> {
    let loc = dec_seq(b);
    Ok(match b[12] {
        0 => Boundary::Before(loc),
        1 => Boundary::After(loc),
        2 => Boundary::Start,
        3 => Boundary::End,
        _ => return bad("type de borne inconnu"),
    })
}
fn enc_color(c: Color) -> Vec<u8> {
    vec![c.r, c.g, c.b, c.a]
}
fn dec_color(b: &[u8]) -> Color {
    Color { r: b[0], g: b[1], b: b[2], a: b[3] }
}
fn enc_point(p: Point) -> Vec<u8> {
    [p.x.to_le_bytes(), p.y.to_le_bytes()].concat()
}
fn dec_point(b: &[u8]) -> Point {
    Point::new(f32_at(b, 0), f32_at(b, 4))
}
fn enc_size(s: Size) -> Vec<u8> {
    [s.width.to_le_bytes(), s.height.to_le_bytes()].concat()
}
fn dec_size(b: &[u8]) -> Size {
    Size::new(f32_at(b, 0), f32_at(b, 4))
}
fn enc_scale(s: Scale) -> Vec<u8> {
    enc_size(Size::new(s.x, s.y))
}
fn dec_scale(b: &[u8]) -> Scale {
    Scale { x: f32_at(b, 0), y: f32_at(b, 4) }
}
fn enc_rect(r: Rect) -> Vec<u8> {
    [enc_point(r.origin), enc_size(r.size)].concat()
}
fn dec_rect(b: &[u8]) -> Rect {
    Rect { origin: dec_point(b), size: dec_size(&b[8..]) }
}
fn enc_margins(m: Margins) -> Vec<u8> {
    [m.top, m.bottom, m.left, m.right].iter().flat_map(|v| v.to_le_bytes()).collect()
}
fn dec_margins(b: &[u8]) -> Margins {
    Margins { top: f32_at(b, 0), bottom: f32_at(b, 4), left: f32_at(b, 8), right: f32_at(b, 12) }
}
/// `AssetHash` : les 64 octets bruts du SHA-512 (format-ntb.md §1.2).
fn enc_hash(h: AssetHash) -> Vec<u8> {
    h.to_bytes().to_vec()
}
fn dec_hash(b: &[u8]) -> AssetHash {
    AssetHash::from_bytes(b[..64].try_into().expect("64 octets"))
}
fn enc_uuid(u: Uuid) -> Vec<u8> {
    let (l, h) = u.to_halves();
    [l.to_le_bytes(), h.to_le_bytes()].concat()
}
fn dec_uuid(b: &[u8]) -> Uuid {
    Uuid::from_halves(u64_at(b, 0), u64_at(b, 8))
}
fn enc_style_map(p: &StrokeParams) -> Vec<u8> {
    let mut v = p.pencil_seed.to_le_bytes().to_vec();
    v.extend(enc_point(p.pencil_reference));
    v.extend(p.dash_phase.to_le_bytes());
    v.extend(p.dash_period.to_le_bytes());
    v
}
fn dec_style_map(b: &[u8]) -> StrokeParams {
    StrokeParams {
        pencil_seed: i32::from_le_bytes(b[0..4].try_into().expect("4")),
        pencil_reference: dec_point(&b[4..]),
        dash_phase: f32_at(b, 12),
        dash_period: f32_at(b, 16),
    }
}
fn enc_segment(s: &RecordingSegment) -> Vec<u8> {
    [s.start_ms.to_le_bytes(), s.end_ms.to_le_bytes()].concat()
}
fn dec_segment(b: &[u8]) -> RecordingSegment {
    RecordingSegment { start_ms: u64_at(b, 0), end_ms: u64_at(b, 8) }
}
fn enc_axis_float(id: ItemId, v: f32) -> Vec<u8> {
    let mut b = enc_seq(id);
    b.extend(v.to_le_bytes());
    b
}
fn enc_axis_id(table: OpId, axis: Axis, id: ItemId) -> Vec<u8> {
    let mut b = enc_id(table);
    b.extend([axis as u8, 0, 0, 0]);
    b.extend(enc_seq(id));
    b
}
fn dec_axis_id(b: &[u8]) -> FbResult<DeleteTarget> {
    Ok(DeleteTarget::TableAxis { table: dec_id(b), axis: axis_from(b[8])?, id: dec_seq(&b[12..]) })
}

// ------------------------------------------------------------------------------- énumérations

macro_rules! enum_codec {
    ($from:ident, $t:ty, [$($v:expr),* $(,)?]) => {
        fn $from(x: u8) -> FbResult<$t> {
            const ALL: &[$t] = &[$($v),*];
            ALL.get(x as usize).copied().ok_or(FbError { pos: 0, what: concat!("valeur inconnue : ", stringify!($t)) })
        }
    };
}
enum_codec!(tool_from, Tool, [Tool::Pen, Tool::Pencil, Tool::Highlighter, Tool::Tape, Tool::WholeEraser, Tool::PartialEraser, Tool::Selection, Tool::Laser]);
enum_codec!(style_from, StrokeStyle, [StrokeStyle::VariableWidth, StrokeStyle::FixedWidth, StrokeStyle::Dash, StrokeStyle::Dots]);
enum_codec!(block_kind_from, BlockKind, [BlockKind::Text, BlockKind::Image, BlockKind::Math, BlockKind::Table]);
enum_codec!(corner_from, Corner, [Corner::Square, Corner::Round]);
enum_codec!(wrap_from, TextWrap, [TextWrap::PixelAlign, TextWrap::NoWrap]);
enum_codec!(layout_from, LayoutMode, [LayoutMode::Paged, LayoutMode::Pageless, LayoutMode::Whiteboard]);
enum_codec!(flair_from, Flair, [Flair::Lines, Flair::Dots, Flair::Grid]);
enum_codec!(pdf_layout_from, PdfLayout, [PdfLayout::DownscaleMaxBox, PdfLayout::DownscaleCropBox, PdfLayout::FitCropBox]);
enum_codec!(axis_from, Axis, [Axis::Rows, Axis::Columns]);
enum_codec!(side_from, Side, [Side::Top, Side::Bottom, Side::Left, Side::Right, Side::Auto]);
enum_codec!(path_from, ConnectorPath, [ConnectorPath::Orthogonal, ConnectorPath::Curved, ConnectorPath::Straight]);
enum_codec!(cap_from, Cap, [Cap::None, Cap::FilledTriangle, Cap::Arrow, Cap::Triangle, Cap::Diamond, Cap::FilledDiamond, Cap::Oval, Cap::FilledOval]);
enum_codec!(list_from, ListKind, [ListKind::None, ListKind::Bullet, ListKind::Number, ListKind::CheckBox, ListKind::BlockQuote, ListKind::CodeBlock]);
enum_codec!(unit_from, MeasureUnit, [MeasureUnit::Millimeters, MeasureUnit::Centimeters, MeasureUnit::Meters, MeasureUnit::Kilometers, MeasureUnit::Inches, MeasureUnit::Feet, MeasureUnit::Yards, MeasureUnit::Miles]);
enum_codec!(align_from, Alignment, [Alignment::Natural, Alignment::Left, Alignment::Center, Alignment::Right]);
enum_codec!(bend_pin_from, BendPin, [BendPin::X, BendPin::Y]);

fn enc_measure(m: MeasurementScale) -> Vec<u8> {
    let mut v = m.factor.to_le_bytes().to_vec();
    v.extend([m.unit as u8, 0, 0, 0]);
    v
}
fn dec_measure(b: &[u8]) -> FbResult<MeasurementScale> {
    Ok(MeasurementScale { factor: f32_at(b, 0), unit: unit_from(b[4])? })
}

// ------------------------------------------------------------------------------- enveloppes Set*

fn set_table(f: impl FnOnce(&mut TableNode)) -> TableNode {
    let mut t = TableNode::new();
    f(&mut t);
    t
}
fn set_string(v: Option<&str>) -> TableNode {
    set_table(|t| {
        t.opt_string(0, v);
    })
}
fn set_bool(v: Option<bool>) -> TableNode {
    set_table(|t| {
        t.opt_bool(0, v);
    })
}
fn set_color(v: Option<Color>) -> TableNode {
    set_table(|t| {
        t.opt_strukt(0, v.map(enc_color), 1);
    })
}
fn set_float(v: Option<f32>) -> TableNode {
    set_table(|t| {
        t.opt(0, v);
    })
}

/// Lit une enveloppe : `None` = absente ; `Some(None)` = présente sans valeur.
fn get_set<'a, T>(t: &Table<'a>, slot: u16, f: impl FnOnce(&Table<'a>) -> FbResult<Option<T>>) -> FbResult<Option<Option<T>>> {
    match t.table(slot)? {
        Some(env) => Ok(Some(f(&env)?)),
        None => Ok(None),
    }
}
fn get_set_string(t: &Table<'_>, slot: u16) -> FbResult<Option<Option<String>>> {
    get_set(t, slot, |e| Ok(e.string(0)?.map(str::to_owned)))
}
fn get_set_bool(t: &Table<'_>, slot: u16) -> FbResult<Option<Option<bool>>> {
    get_set(t, slot, |e| e.bool(0))
}
fn get_set_color(t: &Table<'_>, slot: u16) -> FbResult<Option<Option<Color>>> {
    get_set(t, slot, |e| Ok(e.strukt(0, 4)?.map(dec_color)))
}
fn get_set_float(t: &Table<'_>, slot: u16) -> FbResult<Option<Option<f32>>> {
    get_set(t, slot, |e| e.get::<f32>(0))
}
fn get_str(t: &Table<'_>, slot: u16) -> FbResult<Option<String>> {
    Ok(t.string(slot)?.map(str::to_owned))
}
fn get_id(t: &Table<'_>, slot: u16) -> FbResult<Option<OpId>> {
    Ok(t.strukt(slot, 8)?.map(dec_id))
}
fn get_seq(t: &Table<'_>, slot: u16) -> FbResult<Option<ItemId>> {
    Ok(t.strukt(slot, 12)?.map(dec_seq))
}
fn get_ids(t: &Table<'_>, slot: u16) -> FbResult<Vec<OpId>> {
    Ok(t.structs(slot, 8)?.unwrap_or_default().into_iter().map(dec_id).collect())
}
fn get_seqs(t: &Table<'_>, slot: u16) -> FbResult<Vec<ItemId>> {
    Ok(t.structs(slot, 12)?.unwrap_or_default().into_iter().map(dec_seq).collect())
}
fn ids(v: &[OpId]) -> Vec<Vec<u8>> {
    v.iter().map(|i| enc_id(*i)).collect()
}
fn seqs(v: &[ItemId]) -> Vec<Vec<u8>> {
    v.iter().map(|i| enc_seq(*i)).collect()
}
fn text_field(t: &mut TableNode, slot: u16, field: OpId) {
    if field != BODY_TEXT {
        t.strukt(slot, enc_id(field), 4);
    }
}
fn get_field(t: &Table<'_>, slot: u16) -> FbResult<OpId> {
    Ok(get_id(t, slot)?.unwrap_or(BODY_TEXT))
}

// ------------------------------------------------------------------------------- tables communes

fn enc_asset_meta(m: &AssetMeta) -> TableNode {
    let mut t = TableNode::new();
    t.strukt(0, enc_hash(m.hash), 8);
    if !m.file_name.is_empty() {
        t.string(1, &m.file_name);
    }
    if !m.mime_type.is_empty() {
        t.string(2, &m.mime_type);
    }
    t.put_ne(3, m.file_size as u32, 0);
    t
}
fn dec_asset_meta(t: Option<Table<'_>>) -> FbResult<AssetMeta> {
    let Some(t) = t else { return Ok(AssetMeta::default()) };
    Ok(AssetMeta {
        hash: t.strukt(0, 64)?.map(dec_hash).unwrap_or_default(),
        file_name: get_str(&t, 1)?.unwrap_or_default(),
        mime_type: get_str(&t, 2)?.unwrap_or_default(),
        file_size: t.get_or::<u32>(3, 0)? as u64,
    })
}

fn enc_paper(p: &Paper) -> TableNode {
    let mut t = TableNode::new();
    t.opt(0, p.flair.map(|f| f as u8))
        .opt(1, p.spacing)
        .opt_bool(2, p.bleeds.then_some(true))
        .opt_bool(3, p.centered.then_some(true))
        .strukt(4, enc_color(p.background), 1)
        .opt(5, p.legacy_index);
    t
}
fn dec_paper(t: &Table<'_>) -> FbResult<Paper> {
    Ok(Paper {
        flair: t.get::<u8>(0)?.map(flair_from).transpose()?,
        spacing: t.get(1)?,
        bleeds: t.bool(2)?.unwrap_or(false),
        centered: t.bool(3)?.unwrap_or(false),
        background: t.strukt(4, 4)?.map(dec_color).unwrap_or(Color::WHITE),
        legacy_index: t.get(5)?,
    })
}

fn enc_pdf(p: &PdfPageSource) -> TableNode {
    let mut t = TableNode::new();
    t.table(0, enc_asset_meta(&p.meta))
        .put_ne(1, p.layout as u8, PdfLayout::FitCropBox as u8)
        .put_ne(2, p.total_pages, 1)
        .put_ne(3, p.pages_consumed, 1)
        .put_ne(4, p.page_offset, 0);
    if !p.crop_boxes.is_empty() {
        let boxes: Vec<Vec<u8>> = p.crop_boxes.iter().map(|s| enc_size(*s)).collect();
        t.structs(5, &boxes, 4);
    }
    t
}
fn dec_pdf(t: &Table<'_>) -> FbResult<PdfPageSource> {
    Ok(PdfPageSource {
        meta: dec_asset_meta(t.table(0)?)?,
        layout: pdf_layout_from(t.get_or::<u8>(1, PdfLayout::FitCropBox as u8)?)?,
        total_pages: t.get_or(2, 1u32)?,
        pages_consumed: t.get_or(3, 1u32)?,
        page_offset: t.get_or(4, 0u32)?,
        crop_boxes: t.structs(5, 8)?.unwrap_or_default().into_iter().map(dec_size).collect(),
    })
}

fn enc_background(b: &PageBackground) -> TableNode {
    let mut t = TableNode::new();
    t.opt_table(0, b.paper.as_ref().map(enc_paper)).opt_table(1, b.pdf.as_ref().map(enc_pdf));
    if b.quarter_turns % 4 != 0 {
        t.put(2, (b.quarter_turns % 4) as f32 * core::f32::consts::FRAC_PI_2);
    }
    t.strukt(3, enc_size(b.size), 4).strukt(4, enc_margins(b.margins), 4);
    t
}
fn dec_background(t: &Table<'_>) -> FbResult<PageBackground> {
    let rot = t.get_or(2, 0f32)?;
    let quarter = (rot / core::f32::consts::FRAC_PI_2).round().rem_euclid(4.0) as u8;
    Ok(PageBackground {
        paper: t.table(0)?.map(|p| dec_paper(&p)).transpose()?,
        pdf: t.table(1)?.map(|p| dec_pdf(&p)).transpose()?,
        quarter_turns: quarter,
        size: t.strukt(3, 8)?.map(dec_size).unwrap_or(Size::LETTER),
        margins: t.strukt(4, 16)?.map(dec_margins).unwrap_or_default(),
    })
}

fn enc_image(i: &ImageAsset) -> TableNode {
    let mut t = TableNode::new();
    t.table(0, enc_asset_meta(&i.meta)).strukt(1, enc_size(i.pixel_size), 4);
    t
}
fn dec_image(t: &Table<'_>) -> FbResult<ImageAsset> {
    Ok(ImageAsset { meta: dec_asset_meta(t.table(0)?)?, pixel_size: t.strukt(1, 8)?.map(dec_size).unwrap_or_default() })
}

/// Placement des ops de création : `Page`, `Origin`, `Rotation`, `Scale` aux emplacements
/// donnés, `ZIndex` et `PositionLocked` facultatifs.
struct PlacementSlots {
    page: u16,
    origin: u16,
    rotation: u16,
    scale: u16,
    z: u16,
    locked: Option<u16>,
}

fn enc_create_placement(t: &mut TableNode, p: &PlacementProps, s: &PlacementSlots) {
    t.strukt(s.page, enc_seq(p.page), 4).strukt(s.origin, enc_point(p.origin), 4);
    if p.rotation != 0.0 {
        t.put(s.rotation, p.rotation);
    }
    if p.scale != Scale::default() {
        t.strukt(s.scale, enc_scale(p.scale), 4);
    }
    t.opt(s.z, p.z.map(|z| z as u64));
    if let Some(l) = s.locked {
        t.opt_bool(l, p.locked.then_some(true));
    }
}
fn dec_create_placement(t: &Table<'_>, s: &PlacementSlots) -> FbResult<PlacementProps> {
    Ok(PlacementProps {
        page: get_seq(t, s.page)?.unwrap_or_default(),
        origin: t.strukt(s.origin, 8)?.map(dec_point).unwrap_or_default(),
        rotation: t.get_or(s.rotation, 0f32)?,
        scale: t.strukt(s.scale, 8)?.map(dec_scale).unwrap_or_default(),
        z: t.get::<u64>(s.z)?.map(|z| z as i64),
        locked: match s.locked {
            Some(l) => t.bool(l)?.unwrap_or(false),
            None => false,
        },
    })
}

/// Placement des ops de modification : `Page` + `Origin` en ligne, `Rotation` / `Scale` en
/// enveloppes, `ZIndex` facultatif, `PositionLocked` facultatif.
fn enc_modify_placement(t: &mut TableNode, p: &PlacementPatch, s: &PlacementSlots) {
    t.opt_strukt(s.page, p.page.map(enc_seq), 4)
        .opt_strukt(s.origin, p.origin.map(enc_point), 4)
        .opt_table(s.rotation, p.rotation.map(|r| set_float(Some(r))))
        .opt_table(s.scale, p.scale.map(|sc| set_table(|e| {
            e.strukt(0, enc_scale(sc), 4);
        })))
        .opt(s.z, p.z.flatten().map(|z| z as u64));
    if let Some(l) = s.locked {
        t.opt_bool(l, p.locked);
    }
}
fn dec_modify_placement(t: &Table<'_>, s: &PlacementSlots) -> FbResult<PlacementPatch> {
    Ok(PlacementPatch {
        page: get_seq(t, s.page)?,
        origin: t.strukt(s.origin, 8)?.map(dec_point),
        rotation: get_set_float(t, s.rotation)?.map(|v| v.unwrap_or(0.0)),
        scale: get_set(t, s.scale, |e| Ok(e.strukt(0, 8)?.map(dec_scale)))?.map(|v| v.unwrap_or_default()),
        z: t.get::<u64>(s.z)?.map(|z| Some(z as i64)),
        locked: match s.locked {
            Some(l) => t.bool(l)?,
            None => None,
        },
    })
}

const INK_CREATE: PlacementSlots = PlacementSlots { page: 0, origin: 1, rotation: 2, scale: 3, z: 14, locked: None };
const INK_MODIFY: PlacementSlots = PlacementSlots { page: 1, origin: 2, rotation: 3, scale: 4, z: 13, locked: None };
const SHAPE_CREATE: PlacementSlots = PlacementSlots { page: 0, origin: 1, rotation: 2, scale: 3, z: 12, locked: Some(15) };
const SHAPE_MODIFY: PlacementSlots = PlacementSlots { page: 1, origin: 2, rotation: 3, scale: 4, z: 13, locked: Some(14) };
const BLOCK_CREATE: PlacementSlots = PlacementSlots { page: 2, origin: 3, rotation: 4, scale: 5, z: 9, locked: Some(20) };
const BLOCK_MODIFY: PlacementSlots = PlacementSlots { page: 2, origin: 3, rotation: 4, scale: 5, z: 9, locked: Some(17) };
const POSITION: PlacementSlots = PlacementSlots { page: 1, origin: 2, rotation: 3, scale: 4, z: 5, locked: None };

fn enc_geometry(g: &ShapeGeometry) -> (u8, TableNode) {
    let mut t = TableNode::new();
    match g {
        ShapeGeometry::Line { start, control1, control2, end, arrow_head } => {
            t.strukt(0, enc_point(*start), 4)
                .opt_strukt(1, control1.map(enc_point), 4)
                .opt_strukt(2, control2.map(enc_point), 4)
                .strukt(3, enc_point(*end), 4)
                .put_ne(4, u8::from(*arrow_head), 0);
            (1, t)
        }
        ShapeGeometry::Polygon { points } => {
            let pts: Vec<Vec<u8>> = points.iter().map(|p| enc_point(*p)).collect();
            t.structs(0, &pts, 4);
            (2, t)
        }
        ShapeGeometry::Ellipse { size } => {
            t.strukt(1, enc_size(*size), 4);
            (3, t)
        }
    }
}
fn dec_geometry(t: &Table<'_>, slot: u16) -> FbResult<Option<ShapeGeometry>> {
    let Some((kind, pos)) = t.union(slot)? else { return Ok(None) };
    let g = t.table_at(pos)?;
    Ok(Some(match kind {
        1 => ShapeGeometry::Line {
            start: g.strukt(0, 8)?.map(dec_point).unwrap_or_default(),
            control1: g.strukt(1, 8)?.map(dec_point),
            control2: g.strukt(2, 8)?.map(dec_point),
            end: g.strukt(3, 8)?.map(dec_point).unwrap_or_default(),
            arrow_head: g.get_or::<u8>(4, 0)? != 0,
        },
        2 => ShapeGeometry::Polygon { points: g.structs(0, 8)?.unwrap_or_default().into_iter().map(dec_point).collect() },
        3 => ShapeGeometry::Ellipse { size: g.strukt(1, 8)?.map(dec_size).unwrap_or_default() },
        _ => return bad("forme inconnue"),
    }))
}

fn enc_endpoint(t: &mut TableNode, slot: u16, e: &Endpoint) {
    match e {
        Endpoint::Attached { entity, side } => {
            let mut b = enc_id(*entity);
            b.extend([*side as u8, 0, 0, 0]);
            t.union_struct(slot, 1, b, 4);
        }
        Endpoint::Free { page, at } => {
            let mut b = enc_seq(*page);
            b.extend(enc_point(*at));
            t.union_struct(slot, 2, b, 4);
        }
        Endpoint::Fractional { entity, at } => {
            let mut b = enc_id(*entity);
            b.extend(enc_point(*at));
            t.union_struct(slot, 3, b, 4);
        }
    }
}
fn dec_endpoint(t: &Table<'_>, slot: u16) -> FbResult<Option<Endpoint>> {
    let Some((kind, pos)) = t.union(slot)? else { return Ok(None) };
    Ok(Some(match kind {
        1 => {
            let b = t.struct_at(pos, 12)?;
            Endpoint::Attached { entity: dec_id(b), side: side_from(b[8])? }
        }
        2 => {
            let b = t.struct_at(pos, 20)?;
            Endpoint::Free { page: dec_seq(b), at: dec_point(&b[12..]) }
        }
        3 => {
            let b = t.struct_at(pos, 16)?;
            Endpoint::Fractional { entity: dec_id(b), at: dec_point(&b[8..]) }
        }
        _ => return bad("extrémité inconnue"),
    }))
}

fn enc_bends(b: &[Bend]) -> Vec<Vec<u8>> {
    b.iter()
        .map(|b| {
            let mut v = vec![b.pin as u8, 0, 0, 0];
            v.extend(b.offset.to_le_bytes());
            v
        })
        .collect()
}
fn dec_bends(t: &Table<'_>, slot: u16) -> FbResult<Option<Vec<Bend>>> {
    t.structs(slot, 8)?
        .map(|v| v.into_iter().map(|b| Ok(Bend { pin: bend_pin_from(b[0])?, offset: f32_at(b, 4) })).collect())
        .transpose()
}

fn enc_anchor(t: &mut TableNode, slot: u16, a: &CommentAnchor) {
    match a {
        CommentAnchor::Canvas { page, origin } => {
            let mut b = enc_seq(*page);
            b.extend(enc_point(*origin));
            t.union_struct(slot, 1, b, 4);
        }
        CommentAnchor::Text { field, anchor, focus } => {
            let mut sel = TableNode::new();
            sel.strukt(0, enc_seq(*anchor), 4).strukt(1, enc_seq(*focus), 4);
            let mut ta = TableNode::new();
            text_field(&mut ta, 0, *field);
            ta.table(1, sel);
            t.union_table(slot, 2, ta);
        }
        CommentAnchor::Entities(es) => {
            let mut ea = TableNode::new();
            ea.structs(0, &ids(es), 4);
            t.union_table(slot, 3, ea);
        }
        CommentAnchor::Reply(root) => {
            t.union_struct(slot, 4, enc_id(*root), 4);
        }
    }
}
fn dec_anchor(t: &Table<'_>, slot: u16) -> FbResult<Option<CommentAnchor>> {
    let Some((kind, pos)) = t.union(slot)? else { return Ok(None) };
    Ok(Some(match kind {
        1 => {
            let b = t.struct_at(pos, 20)?;
            CommentAnchor::Canvas { page: dec_seq(b), origin: dec_point(&b[12..]) }
        }
        2 => {
            let ta = t.table_at(pos)?;
            let sel = ta.table(1)?;
            let (a, f) = match sel {
                Some(s) => (get_seq(&s, 0)?.unwrap_or_default(), get_seq(&s, 1)?.unwrap_or_default()),
                None => (ItemId::default(), ItemId::default()),
            };
            CommentAnchor::Text { field: get_field(&ta, 0)?, anchor: a, focus: f }
        }
        3 => CommentAnchor::Entities(get_ids(&t.table_at(pos)?, 0)?),
        4 => CommentAnchor::Reply(dec_id(t.struct_at(pos, 8)?)),
        _ => return bad("ancre inconnue"),
    }))
}

fn enc_table_init(i: &TableInit) -> TableNode {
    let mut t = TableNode::new();
    t.put(0, i.rows as u16).put(1, i.columns as u16).put(2, i.column_width).put(3, i.row_height).put_ne(4, u8::from(i.header_row), 0);
    if !i.column_widths.is_empty() {
        let v: Vec<Vec<u8>> = i.column_widths.iter().map(|w| w.to_le_bytes().to_vec()).collect();
        t.structs(5, &v, 4);
    }
    if !i.row_heights.is_empty() {
        let v: Vec<Vec<u8>> = i.row_heights.iter().map(|w| w.to_le_bytes().to_vec()).collect();
        t.structs(6, &v, 4);
    }
    t
}
fn dec_table_init(t: &Table<'_>) -> FbResult<TableInit> {
    Ok(TableInit {
        rows: t.get_or::<u16>(0, 0)? as u32,
        columns: t.get_or::<u16>(1, 0)? as u32,
        column_width: t.get_or(2, 0f32)?,
        row_height: t.get_or(3, 0f32)?,
        header_row: t.bool(4)?.unwrap_or(false),
        column_widths: t.scalars::<f32>(5)?.unwrap_or_default(),
        row_heights: t.scalars::<f32>(6)?.unwrap_or_default(),
    })
}

// ------------------------------------------------------------------------------- charges utiles

/// Encode une charge utile `.ntb`-exprimable : (discriminant, table). `None` pour une op
/// transitoire ou une extension Dowze Note (à réécrire au préalable, voir [`crate::convert::to_ntb_ops`]).
pub fn encode_payload(p: &Payload) -> Option<(u8, TableNode)> {
    let kind = p.ntb_kind()?;
    let mut t = TableNode::new();
    match p {
        Payload::SetMetadata(m) => {
            t.opt_table(0, m.title.as_deref().map(|s| set_string(Some(s))))
                .opt_table(1, m.page_background.as_ref().map(|b| set_table(|e| {
                    e.table(0, enc_background(b));
                })))
                .opt_table(2, m.handwriting_language.as_ref().map(|l| set_string(l.as_deref())))
                .opt_bool(3, m.align_text_to_lines)
                .opt_string(4, m.default_font_family.as_deref())
                .opt(5, m.default_font_size)
                .opt(6, m.layout.map(|l| l as u8))
                .opt_bool(7, m.block_wrap)
                .opt_table(8, m.cover_page.map(|c| set_table(|e| {
                    e.opt_strukt(0, c.map(enc_seq), 4);
                })))
                .opt_strukt(9, m.measurement_scale.map(enc_measure), 4)
                .opt_bool(10, m.measurements_shown);
        }
        Payload::AssetPersisted { hash } => {
            t.strukt(0, enc_hash(*hash), 8);
        }
        Payload::CreatePages { after, count, props } => {
            t.opt_strukt(0, after.map(enc_seq), 4)
                .table(1, enc_background(&props.background))
                .put_ne(2, *count, 1)
                .put_ne(3, u8::from(props.bookmarked), 0);
        }
        Payload::ModifyPages { pages, patch, move_to } => {
            t.structs(0, &seqs(pages), 4);
            if let Some(MoveTarget::After(to)) = move_to {
                let mut m = TableNode::new();
                m.opt_strukt(0, to.map(enc_seq), 4);
                t.table(1, m);
            }
            t.opt_table(2, patch.background.as_ref().map(|b| set_table(|e| {
                e.table(0, enc_background(b));
            })))
            .opt(3, patch.bookmarked.map(u8::from));
        }
        Payload::CreateRecording(r) => {
            let mut asset = TableNode::new();
            asset.table(0, enc_asset_meta(&r.asset));
            t.table(0, asset).put_ne(1, r.start_time as u64, 0).put_ne(2, r.end_time as u64, 0);
            if !r.name.is_empty() {
                t.string(3, &r.name);
            }
            if !r.segments.is_empty() {
                let s: Vec<Vec<u8>> = r.segments.iter().map(enc_segment).collect();
                t.structs(4, &s, 8);
            }
            t.opt(5, r.z.map(|z| z as u64));
        }
        Payload::ModifyRecording { recording, patch } => {
            t.strukt(0, enc_id(*recording), 4).opt_string(1, patch.name.as_deref());
            if let Some(s) = &patch.segments {
                let s: Vec<Vec<u8>> = s.iter().map(enc_segment).collect();
                t.structs(2, &s, 8);
            }
            t.opt(3, patch.z.flatten().map(|z| z as u64));
        }
        Payload::InsertText { field, after, text } => {
            t.opt_strukt(0, after.map(enc_seq), 4);
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => {
                    t.put(1, c as u32);
                    text_field(&mut t, 2, *field);
                }
                _ => {
                    t.string(1, text);
                    text_field(&mut t, 2, *field);
                }
            }
        }
        Payload::RemoveText { field, chars } if chars.len() == 1 => {
            t.strukt(0, enc_seq(chars[0]), 4);
            text_field(&mut t, 1, *field);
        }
        Payload::RemoveText { field, chars } | Payload::ReviveText { field, chars } => {
            t.structs(0, &seqs(chars), 4);
            text_field(&mut t, 1, *field);
        }
        Payload::SetCharStyle { field, start, end, style } => {
            t.strukt(0, enc_boundary(*start), 4).strukt(1, enc_boundary(*end), 4);
            text_field(&mut t, 2, *field);
            let s = style;
            t.opt_table(3, s.bold.map(|v| set_bool(Some(v))))
                .opt_table(4, s.italic.map(|v| set_bool(Some(v))))
                .opt_table(5, s.underline.map(|v| set_bool(Some(v))))
                .opt_table(6, s.highlight.map(set_color))
                .opt_table(7, s.font_family.as_ref().map(|v| set_string(v.as_deref())))
                .opt_table(8, s.font_size.map(set_float))
                .opt_table(9, s.color.map(set_color))
                .opt_table(10, s.link.as_ref().map(|v| set_string(v.as_deref())))
                .opt_table(11, s.superscript.map(|v| set_bool(Some(v))))
                .opt_table(12, s.subscript.map(|v| set_bool(Some(v))))
                .opt_table(13, s.strikethrough.map(|v| set_bool(Some(v))))
                .opt_table(14, s.code.map(|v| set_bool(Some(v))));
        }
        Payload::SetParagraphStyle { field, start, end, style } => {
            t.opt_strukt(0, start.map(enc_seq), 4).opt_strukt(1, end.map(enc_seq), 4);
            let s = style;
            t.opt_table(2, s.indent.map(|v| set_table(|e| {
                e.put(0, v);
            })))
            .opt_table(3, s.alignment.map(|a| set_table(|e| {
                e.opt(0, (a != Alignment::Natural).then_some(a as u8));
            })))
            .opt_table(4, s.line_spacing.map(|v| set_float(Some(v))))
            .opt_table(5, s.list.map(|l| set_table(|e| {
                e.put(0, l as u8);
            })));
            // `IsChecked` est obsolète : les cases passent par `UpdateCheckbox`.
            text_field(&mut t, 7, *field);
            t.opt_table(8, s.code_language.as_ref().map(|l| set_string(l.as_deref())))
                .opt_table(9, s.direction.map(|d| set_table(|e| {
                    e.opt(0, match d {
                        WritingDirection::Natural => None,
                        WritingDirection::LeftToRight => Some(0i8),
                        WritingDirection::RightToLeft => Some(1i8),
                    });
                })));
        }
        Payload::ClearStyle { field, start, end, paragraph } => {
            t.strukt(0, enc_boundary(*start), 4).strukt(1, enc_boundary(*end), 4).put_ne(2, u8::from(*paragraph), 0);
            text_field(&mut t, 3, *field);
        }
        Payload::CreateInk { placement, props } => {
            enc_create_placement(&mut t, placement, &INK_CREATE);
            let i = props;
            t.put_ne(4, i.tool as u8, 0)
                .put_ne(5, i.style as u8, 0)
                .opt(6, i.tape_pattern)
                .strukt(7, enc_color(i.color), 1)
                .put_ne(8, i.width, 0.0)
                .bytes_nonempty(9, &i.path);
            if let Some(c) = &i.custom_path {
                t.bytes(10, c);
            }
            if let Some(f) = &i.fill_path {
                t.bytes(11, f);
            }
            t.opt_strukt(12, i.fill_color.map(enc_color), 1);
            if !i.style_map.is_empty() {
                let v: Vec<Vec<u8>> = i.style_map.iter().map(enc_style_map).collect();
                t.structs(13, &v, 4);
            }
            t.opt(15, i.audio_duration)
                .opt(16, i.nib_angle)
                .opt(17, i.nib_flatness)
                .put_ne(18, i.effects, 0)
                .put_ne(19, u8::from(i.effects_tinted), 1);
        }
        Payload::AppendInkPath { ink, elements, estimated } => {
            t.strukt(0, enc_id(*ink), 4).bytes_nonempty(1, elements).bytes_nonempty(2, estimated);
        }
        Payload::ModifyInks { inks, placement, patch } => {
            t.structs(0, &ids(inks), 4);
            enc_modify_placement(&mut t, placement, &INK_MODIFY);
            let i = patch;
            t.opt(5, i.style.map(|s| s as u8))
                .opt_strukt(6, i.color.map(enc_color), 1)
                .opt(7, i.width);
            if let Some(p) = &i.path {
                t.bytes(8, p);
            }
            if let Some(Some(c)) = &i.custom_path {
                t.bytes(9, c);
            }
            if let Some(Some(f)) = &i.fill_path {
                t.bytes(10, f);
            }
            t.opt_table(11, i.fill_color.map(set_color));
            if let Some(sm) = &i.style_map {
                let v: Vec<Vec<u8>> = sm.iter().map(enc_style_map).collect();
                t.structs(12, &v, 4);
            }
            t.opt(14, i.nib_angle.flatten())
                .opt(15, i.nib_flatness.flatten())
                .opt(16, i.tape_pattern.flatten())
                .opt(17, i.effects)
                .opt(18, i.effects_tinted.map(u8::from));
        }
        Payload::CreateShape { placement, props } => {
            enc_create_placement(&mut t, placement, &SHAPE_CREATE);
            let s = props;
            let (k, g) = enc_geometry(&s.geometry);
            t.union_table(5, k, g)
                .put_ne(6, s.tool as u8, 0)
                .put_ne(7, s.style as u8, StrokeStyle::FixedWidth as u8)
                .opt(8, s.tape_pattern)
                .strukt(9, enc_color(s.color), 1)
                .put_ne(10, s.border_width, 4.0)
                .opt_strukt(11, s.fill_color.map(enc_color), 1)
                .put_ne(13, u8::from(s.smart_highlight), 0)
                .opt(14, s.force)
                .put_ne(16, s.effects, 0)
                .put_ne(17, u8::from(s.effects_tinted), 1)
                .opt(18, s.measurement_unit.map(|u| u as u8));
        }
        Payload::ModifyShapes { shapes, placement, patch } => {
            t.structs(0, &ids(shapes), 4);
            enc_modify_placement(&mut t, placement, &SHAPE_MODIFY);
            let s = patch;
            if let Some(g) = &s.geometry {
                let (k, g) = enc_geometry(g);
                t.union_table(6, k, g);
            }
            t.opt(7, s.tool.map(|v| v as u8))
                .opt(8, s.style.map(|v| v as u8))
                .opt(9, s.tape_pattern.flatten())
                .opt_strukt(10, s.color.map(enc_color), 1)
                .opt(11, s.border_width)
                .opt_table(12, s.fill_color.map(set_color))
                .opt(15, s.effects)
                .opt(16, s.effects_tinted.map(u8::from))
                .opt(17, s.measurement_unit.flatten().map(|u| u as u8));
        }
        Payload::CreateGroup(g) => {
            t.structs(0, &ids(&g.members), 4);
        }
        Payload::ModifyGroup { group, patch } => {
            t.strukt(0, enc_id(*group), 4);
            if let Some(m) = &patch.members {
                t.structs(1, &ids(m), 4);
            }
        }
        Payload::CreateBlock { placement, props, table } => {
            enc_create_placement(&mut t, placement, &BLOCK_CREATE);
            let b = props;
            t.put_ne(0, b.kind as u8, 0)
                .put_ne(1, b.corner as u8, 0)
                .strukt(6, enc_size(b.size), 4)
                .put_ne(7, b.text_wrap as u8, 0)
                .put_ne(8, u8::from(b.caption), 0)
                .opt_table(10, b.image.as_ref().map(enc_image))
                .opt_strukt(11, b.crop.map(enc_rect), 4)
                .opt_string(12, b.web_url.as_deref())
                .opt_string(13, b.math_latex.as_deref())
                .opt_strukt(14, b.math_color.map(enc_color), 1)
                .opt_table(15, b.paper.as_ref().map(enc_paper))
                .put_ne(16, u8::from(b.flip_horizontal), 0)
                .put_ne(17, u8::from(b.flip_vertical), 0)
                .put_ne(18, u8::from(b.fit_width_to_text), 0)
                .opt_strukt(19, b.margins.map(enc_margins), 4);
            let init = match (b.kind, table) {
                (BlockKind::Table, Some(i)) => Some((**i).clone()),
                (BlockKind::Table, None) => Some(TableInit::default()),
                _ => None,
            };
            t.opt_table(21, init.as_ref().map(enc_table_init));
        }
        Payload::ModifyBlocks { blocks, placement, patch } => {
            t.structs(0, &ids(blocks), 4);
            enc_modify_placement(&mut t, placement, &BLOCK_MODIFY);
            let b = patch;
            t.opt(1, b.corner.map(|v| v as u8))
                .opt_strukt(6, b.size.map(enc_size), 4)
                .opt(7, b.text_wrap.map(|v| v as u8))
                .opt(8, b.caption.map(u8::from))
                .opt_table(10, b.math_latex.as_ref().map(|v| set_string(v.as_deref())))
                .opt_table(11, b.math_color.map(set_color))
                .opt_table(12, b.crop.map(|r| set_table(|e| {
                    e.opt_strukt(0, r.map(enc_rect), 4);
                })))
                .opt_table(13, b.paper.as_ref().map(|p| set_table(|e| {
                    e.opt_table(0, p.as_ref().map(enc_paper));
                })))
                .opt(14, b.flip_horizontal.map(u8::from))
                .opt(15, b.flip_vertical.map(u8::from))
                .opt(16, b.fit_width_to_text.map(u8::from));
        }
        Payload::ModifyPlacements(changes) => {
            let mods: Vec<TableNode> = changes
                .iter()
                .map(|c| {
                    let mut m = TableNode::new();
                    m.strukt(0, enc_id(c.target), 4);
                    enc_modify_placement(&mut m, &c.patch, &POSITION);
                    m
                })
                .collect();
            t.tables(0, mods);
        }
        Payload::SetDeleted { delete, revive } => {
            let pick = |list: &[DeleteTarget], f: &dyn Fn(&DeleteTarget) -> Option<Vec<u8>>| -> Vec<Vec<u8>> {
                list.iter().filter_map(f).collect()
            };
            let ent = |d: &DeleteTarget| match d {
                DeleteTarget::Entity(e) => Some(enc_id(*e)),
                _ => None,
            };
            let page = |d: &DeleteTarget| match d {
                DeleteTarget::Page(p) => Some(enc_seq(*p)),
                _ => None,
            };
            let axis = |d: &DeleteTarget| match d {
                DeleteTarget::TableAxis { table, axis, id } => Some(enc_axis_id(*table, *axis, *id)),
                _ => None,
            };
            for (slot, list, f) in [
                (0u16, delete, &ent as &dyn Fn(&DeleteTarget) -> Option<Vec<u8>>),
                (1, revive, &ent),
                (2, delete, &page),
                (3, revive, &page),
                (4, delete, &axis),
                (5, revive, &axis),
            ] {
                let v = pick(list, f);
                if !v.is_empty() {
                    t.structs(slot, &v, 4);
                }
            }
        }
        Payload::SetPdfField(f) => {
            t.strukt(0, enc_hash(f.asset), 8).string(1, &f.key);
            match &f.value {
                Some(PdfFieldValue::Bool(b)) => {
                    t.put(2, 1u8).put(4, u8::from(*b));
                }
                Some(PdfFieldValue::Text(s)) => {
                    t.string(3, s);
                }
                None => {
                    t.string(3, "");
                }
            }
        }
        Payload::SetCheckbox { field, paragraph, checked } => {
            text_field(&mut t, 0, *field);
            t.opt_strukt(1, paragraph.map(enc_seq), 4).put_ne(2, u8::from(*checked), 0);
        }
        Payload::CreateComment(c) => {
            enc_anchor(&mut t, 1, &c.anchor);
            t.string(2, &c.text);
        }
        Payload::ModifyComment { comment, patch } => {
            t.strukt(0, enc_id(*comment), 4);
            if let Some(CommentAnchor::Canvas { page, origin }) = &patch.anchor {
                let mut b = enc_seq(*page);
                b.extend(enc_point(*origin));
                t.strukt(1, b, 4);
            }
            t.opt_table(2, patch.text.as_deref().map(|s| set_string(Some(s))))
                .opt_table(3, patch.resolved.map(|r| set_bool(Some(r))));
        }
        Payload::CreateConnector { props, .. } => {
            let c = props;
            enc_endpoint(&mut t, 1, &c.start);
            enc_endpoint(&mut t, 3, &c.end);
            t.put_ne(4, c.path_style as u8, 0);
            if !c.bends.is_empty() {
                t.structs(5, &enc_bends(&c.bends), 4);
            }
            t.put_ne(6, c.start_cap as u8, 0)
                .put_ne(7, c.end_cap as u8, Cap::FilledTriangle as u8)
                .put_ne(8, c.tool as u8, 0)
                .put_ne(9, c.style as u8, StrokeStyle::FixedWidth as u8)
                .strukt(10, enc_color(c.color), 1)
                .put_ne(11, c.border_width, 4.0)
                .opt(14, c.label_position);
            if let Payload::CreateConnector { placement, .. } = p {
                t.opt(12, placement.z.map(|z| z as u64)).opt_bool(13, placement.locked.then_some(true));
            }
        }
        Payload::ModifyConnectors { connectors, placement, patch } => {
            t.structs(0, &ids(connectors), 4);
            let c = patch;
            if let Some(e) = &c.start {
                enc_endpoint(&mut t, 2, e);
            }
            if let Some(e) = &c.end {
                enc_endpoint(&mut t, 4, e);
            }
            t.opt(5, c.path_style.map(|v| v as u8));
            if let Some(b) = &c.bends {
                t.structs(6, &enc_bends(b), 4);
            }
            t.opt(7, c.start_cap.map(|v| v as u8))
                .opt(8, c.end_cap.map(|v| v as u8))
                .opt(9, c.tool.map(|v| v as u8))
                .opt(10, c.style.map(|v| v as u8))
                .opt_strukt(11, c.color.map(enc_color), 1)
                .opt(12, c.border_width)
                .opt(13, placement.z.flatten().map(|z| z as u64))
                .opt_bool(14, placement.locked)
                .opt_table(15, c.label_position.map(set_float));
        }
        Payload::ModifyTable { table, column_widths, row_heights, header_row } => {
            t.strukt(0, enc_id(*table), 4);
            if !column_widths.is_empty() {
                let v: Vec<Vec<u8>> = column_widths.iter().map(|(a, w)| enc_axis_float(*a, *w)).collect();
                t.structs(1, &v, 4);
            }
            if !row_heights.is_empty() {
                let v: Vec<Vec<u8>> = row_heights.iter().map(|(a, w)| enc_axis_float(*a, *w)).collect();
                t.structs(2, &v, 4);
            }
            t.opt_table(3, header_row.map(|h| set_bool(Some(h))));
        }
        Payload::CreateTableCell(c) => {
            t.strukt(0, enc_id(c.table), 4).strukt(1, enc_seq(c.row), 4).strukt(2, enc_seq(c.column), 4);
        }
        Payload::InsertTableAxis { table, axis, after, count, sizes } => {
            t.strukt(0, enc_id(*table), 4)
                .put_ne(1, *axis as u8, 0)
                .opt_strukt(2, after.map(enc_seq), 4)
                .put(3, *count as u16);
            if !sizes.is_empty() {
                let v: Vec<Vec<u8>> = sizes.iter().map(|s| s.to_le_bytes().to_vec()).collect();
                t.structs(4, &v, 4);
            }
        }
        Payload::EndTransient { .. }
        | Payload::Presence(_)
        | Payload::MoveText { .. }
        | Payload::Neutralized
        | Payload::Study(_)
        | Payload::CreateGraph { .. }
        | Payload::ModifyGraphs { .. } => {
            return None;
        }
    }
    Some((kind, t))
}

/// Encode une op (table `Op`).
pub fn encode_op(op: &Op) -> Option<TableNode> {
    let (kind, payload) = encode_payload(&op.payload)?;
    let mut t = TableNode::new();
    t.strukt(0, enc_id(op.id), 4)
        .put_ne(1, op.client_time as u64, 0)
        .opt(2, op.server_time.map(|v| v as u64))
        .opt(3, op.audio_time.map(|v| v as u64))
        .union_table(5, kind, payload);
    Some(t)
}

/// Décode une table `Op`. Les ops transitoires (`TransientInteraction`, présence, fin
/// d'interaction) renvoient `None`. Le rang `seq` est laissé à 0 (voir
/// `nb_model::log::normalize_foreign_ops`).
pub fn decode_op(t: &Table<'_>) -> FbResult<Option<Op>> {
    if t.table(6)?.is_some() {
        return Ok(None);
    }
    let id = get_id(t, 0)?.ok_or(FbError { pos: t.pos(), what: "op sans Id" })?;
    let Some((kind, pos)) = t.union(5)? else { return bad("op sans charge utile") };
    if kind == 26 || kind == 29 {
        return Ok(None);
    }
    let p = t.table_at(pos)?;
    let payload = decode_payload(kind, &p)?;
    Ok(Some(Op {
        id,
        seq: 0,
        client_time: t.get_or(1, 0u64)? as i64,
        server_time: t.get::<u64>(2)?.map(|v| v as i64),
        audio_time: t.get::<u64>(3)?.map(|v| v as i64),
        transient: None,
        payload,
    }))
}

fn decode_payload(kind: u8, t: &Table<'_>) -> FbResult<Payload> {
    Ok(match kind {
        1 => Payload::SetMetadata(Box::new(MetadataPatch {
            title: get_set_string(t, 0)?.map(Option::unwrap_or_default),
            page_background: get_set(t, 1, |e| e.table(0)?.map(|b| dec_background(&b)).transpose())?
                .map(Option::unwrap_or_default),
            handwriting_language: get_set_string(t, 2)?,
            align_text_to_lines: t.bool(3)?,
            default_font_family: get_str(t, 4)?,
            default_font_size: t.get(5)?,
            layout: t.get::<u8>(6)?.map(layout_from).transpose()?,
            block_wrap: t.bool(7)?,
            cover_page: get_set(t, 8, |e| get_seq(e, 0))?,
            measurement_scale: t.strukt(9, 8)?.map(dec_measure).transpose()?,
            measurements_shown: t.bool(10)?,
        })),
        2 => Payload::AssetPersisted { hash: t.strukt(0, 64)?.map(dec_hash).unwrap_or_default() },
        3 => Payload::CreatePages {
            after: get_seq(t, 0)?,
            count: t.get_or(2, 1u32)?,
            props: Box::new(PageProps {
                // Absent : fond par défaut de la note, résolu à l'import (crate::import).
                background: t.table(1)?.map(|b| dec_background(&b)).transpose()?.unwrap_or_else(missing_background),
                bookmarked: t.get_or::<u8>(3, 0)? != 0,
            }),
        },
        4 => Payload::ModifyPages {
            pages: get_seqs(t, 0)?,
            patch: Box::new(PagePatch {
                background: get_set(t, 2, |e| e.table(0)?.map(|b| dec_background(&b)).transpose())?
                    .map(Option::unwrap_or_default),
                bookmarked: t.get::<u8>(3)?.map(|v| v != 0),
            }),
            move_to: t.table(1)?.map(|m| get_seq(&m, 0)).transpose()?.map(MoveTarget::After),
        },
        5 => Payload::CreateRecording(Box::new(RecordingProps {
            asset: dec_asset_meta(t.table(0)?.and_then(|a| a.table(0).ok().flatten()))?,
            start_time: t.get_or(1, 0u64)? as i64,
            end_time: t.get_or(2, 0u64)? as i64,
            name: get_str(t, 3)?.unwrap_or_default(),
            segments: t.structs(4, 16)?.unwrap_or_default().into_iter().map(dec_segment).collect(),
            z: t.get::<u64>(5)?.map(|z| z as i64),
        })),
        6 => Payload::ModifyRecording {
            recording: get_id(t, 0)?.unwrap_or_default(),
            patch: Box::new(RecordingPatch {
                name: get_str(t, 1)?,
                segments: t.structs(2, 16)?.map(|v| v.into_iter().map(dec_segment).collect()),
                z: t.get::<u64>(3)?.map(|z| Some(z as i64)),
                ..Default::default()
            }),
        },
        7 => {
            let c = char::from_u32(t.get_or(1, 0u32)?).ok_or(FbError { pos: t.pos(), what: "point de code invalide" })?;
            Payload::InsertText { field: get_field(t, 2)?, after: get_seq(t, 0)?, text: c.to_string() }
        }
        8 => Payload::InsertText { field: get_field(t, 2)?, after: get_seq(t, 0)?, text: get_str(t, 1)?.unwrap_or_default() },
        9 => Payload::RemoveText { field: get_field(t, 1)?, chars: get_seq(t, 0)?.into_iter().collect() },
        10 => Payload::RemoveText { field: get_field(t, 1)?, chars: get_seqs(t, 0)? },
        11 => Payload::ReviveText { field: get_field(t, 1)?, chars: get_seqs(t, 0)? },
        12 => {
            let b = |v: Option<Option<bool>>| v.map(|x| x.unwrap_or(false));
            Payload::SetCharStyle {
                field: get_field(t, 2)?,
                start: t.strukt(0, 16)?.map(dec_boundary).transpose()?.unwrap_or(Boundary::Start),
                end: t.strukt(1, 16)?.map(dec_boundary).transpose()?.unwrap_or(Boundary::End),
                style: Box::new(CharStylePatch {
                    bold: b(get_set_bool(t, 3)?),
                    italic: b(get_set_bool(t, 4)?),
                    underline: b(get_set_bool(t, 5)?),
                    highlight: get_set_color(t, 6)?,
                    font_family: get_set_string(t, 7)?,
                    font_size: get_set_float(t, 8)?,
                    color: get_set_color(t, 9)?,
                    link: get_set_string(t, 10)?,
                    superscript: b(get_set_bool(t, 11)?),
                    subscript: b(get_set_bool(t, 12)?),
                    strikethrough: b(get_set_bool(t, 13)?),
                    code: b(get_set_bool(t, 14)?),
                }),
            }
        }
        13 => Payload::SetParagraphStyle {
            field: get_field(t, 7)?,
            start: get_seq(t, 0)?,
            end: get_seq(t, 1)?,
            style: Box::new(ParagraphStylePatch {
                indent: get_set(t, 2, |e| e.get::<u8>(0))?.map(Option::unwrap_or_default),
                alignment: get_set(t, 3, |e| e.get::<u8>(0)?.map(align_from).transpose())?.map(Option::unwrap_or_default),
                line_spacing: get_set_float(t, 4)?.map(|v| v.unwrap_or(1.0)),
                list: get_set(t, 5, |e| e.get::<u8>(0)?.map(list_from).transpose())?.map(Option::unwrap_or_default),
                checked: t.bool(6)?,
                code_language: get_set_string(t, 8)?,
                direction: get_set(t, 9, |e| e.get::<i8>(0))?.map(|v| match v {
                    None => WritingDirection::Natural,
                    Some(0) => WritingDirection::LeftToRight,
                    Some(_) => WritingDirection::RightToLeft,
                }),
            }),
        },
        14 => Payload::ClearStyle {
            field: get_field(t, 3)?,
            start: t.strukt(0, 16)?.map(dec_boundary).transpose()?.unwrap_or(Boundary::Start),
            end: t.strukt(1, 16)?.map(dec_boundary).transpose()?.unwrap_or(Boundary::End),
            paragraph: t.bool(2)?.unwrap_or(false),
        },
        15 => Payload::CreateInk {
            placement: dec_create_placement(t, &INK_CREATE)?,
            props: Box::new(InkProps {
                tool: tool_from(t.get_or(4, 0u8)?)?,
                style: style_from(t.get_or(5, 0u8)?)?,
                tape_pattern: t.get(6)?,
                color: t.strukt(7, 4)?.map(dec_color).unwrap_or(Color { r: 0, g: 0, b: 0, a: 0 }),
                width: t.get_or(8, 0f32)?,
                path: t.bytes(9)?.unwrap_or_default().to_vec(),
                custom_path: t.bytes(10)?.map(<[u8]>::to_vec),
                fill_path: t.bytes(11)?.map(<[u8]>::to_vec),
                fill_color: t.strukt(12, 4)?.map(dec_color),
                style_map: t.structs(13, 20)?.unwrap_or_default().into_iter().map(dec_style_map).collect(),
                audio_duration: t.get(15)?,
                nib_angle: t.get(16)?,
                nib_flatness: t.get(17)?,
                effects: t.get_or(18, 0u64)?,
                effects_tinted: t.bool(19)?.unwrap_or(true),
            }),
        },
        16 => Payload::AppendInkPath {
            ink: get_id(t, 0)?.unwrap_or_default(),
            elements: t.bytes(1)?.unwrap_or_default().to_vec(),
            estimated: t.bytes(2)?.unwrap_or_default().to_vec(),
        },
        17 => Payload::ModifyInks {
            inks: get_ids(t, 0)?,
            placement: Box::new(dec_modify_placement(t, &INK_MODIFY)?),
            patch: Box::new(InkPatch {
                style: t.get::<u8>(5)?.map(style_from).transpose()?,
                color: t.strukt(6, 4)?.map(dec_color),
                width: t.get(7)?,
                path: t.bytes(8)?.map(<[u8]>::to_vec),
                custom_path: t.bytes(9)?.map(|b| Some(b.to_vec())),
                fill_path: t.bytes(10)?.map(|b| Some(b.to_vec())),
                fill_color: get_set_color(t, 11)?,
                style_map: t.structs(12, 20)?.map(|v| v.into_iter().map(dec_style_map).collect()),
                nib_angle: t.get(14)?.map(Some),
                nib_flatness: t.get(15)?.map(Some),
                tape_pattern: t.get(16)?.map(Some),
                effects: t.get(17)?,
                effects_tinted: t.bool(18)?,
                ..Default::default()
            }),
        },
        18 => Payload::CreateShape {
            placement: dec_create_placement(t, &SHAPE_CREATE)?,
            props: Box::new(ShapeProps {
                geometry: dec_geometry(t, 5)?.unwrap_or_default(),
                tool: tool_from(t.get_or(6, 0u8)?)?,
                style: style_from(t.get_or(7, StrokeStyle::FixedWidth as u8)?)?,
                tape_pattern: t.get(8)?,
                color: t.strukt(9, 4)?.map(dec_color).unwrap_or(Color { r: 0, g: 0, b: 0, a: 0 }),
                border_width: t.get_or(10, 4f32)?,
                fill_color: t.strukt(11, 4)?.map(dec_color),
                smart_highlight: t.bool(13)?.unwrap_or(false),
                force: t.get(14)?,
                effects: t.get_or(16, 0u64)?,
                effects_tinted: t.bool(17)?.unwrap_or(true),
                measurement_unit: t.get::<u8>(18)?.map(unit_from).transpose()?,
            }),
        },
        19 => Payload::ModifyShapes {
            shapes: get_ids(t, 0)?,
            placement: Box::new(dec_modify_placement(t, &SHAPE_MODIFY)?),
            patch: Box::new(ShapePatch {
                geometry: dec_geometry(t, 6)?,
                tool: t.get::<u8>(7)?.map(tool_from).transpose()?,
                style: t.get::<u8>(8)?.map(style_from).transpose()?,
                tape_pattern: t.get(9)?.map(Some),
                color: t.strukt(10, 4)?.map(dec_color),
                border_width: t.get(11)?,
                fill_color: get_set_color(t, 12)?,
                effects: t.get(15)?,
                effects_tinted: t.bool(16)?,
                measurement_unit: t.get::<u8>(17)?.map(unit_from).transpose()?.map(Some),
                ..Default::default()
            }),
        },
        20 => Payload::CreateGroup(GroupProps { members: get_ids(t, 0)? }),
        21 => Payload::ModifyGroup {
            group: get_id(t, 0)?.unwrap_or_default(),
            patch: GroupPatch { members: t.structs(1, 8)?.map(|v| v.into_iter().map(dec_id).collect()) },
        },
        22 => {
            let kind = block_kind_from(t.get_or(0, 0u8)?)?;
            Payload::CreateBlock {
                placement: dec_create_placement(t, &BLOCK_CREATE)?,
                props: Box::new(BlockProps {
                    kind,
                    corner: corner_from(t.get_or(1, 0u8)?)?,
                    size: t.strukt(6, 8)?.map(dec_size).unwrap_or(Size::new(240.0, 120.0)),
                    text_wrap: wrap_from(t.get_or(7, 0u8)?)?,
                    caption: t.bool(8)?.unwrap_or(false),
                    image: t.table(10)?.map(|i| dec_image(&i)).transpose()?,
                    crop: t.strukt(11, 16)?.map(dec_rect),
                    web_url: get_str(t, 12)?,
                    math_latex: get_str(t, 13)?,
                    math_color: t.strukt(14, 4)?.map(dec_color),
                    paper: t.table(15)?.map(|p| dec_paper(&p)).transpose()?,
                    flip_horizontal: t.bool(16)?.unwrap_or(false),
                    flip_vertical: t.bool(17)?.unwrap_or(false),
                    fit_width_to_text: t.bool(18)?.unwrap_or(false),
                    margins: t.strukt(19, 16)?.map(dec_margins),
                }),
                table: t.table(21)?.map(|i| dec_table_init(&i)).transpose()?.map(Box::new),
            }
        }
        23 => Payload::ModifyBlocks {
            blocks: get_ids(t, 0)?,
            placement: Box::new(dec_modify_placement(t, &BLOCK_MODIFY)?),
            patch: Box::new(BlockPatch {
                corner: t.get::<u8>(1)?.map(corner_from).transpose()?,
                size: t.strukt(6, 8)?.map(dec_size),
                text_wrap: t.get::<u8>(7)?.map(wrap_from).transpose()?,
                caption: t.bool(8)?,
                math_latex: get_set_string(t, 10)?,
                math_color: get_set_color(t, 11)?,
                crop: get_set(t, 12, |e| Ok(e.strukt(0, 16)?.map(dec_rect)))?,
                paper: get_set(t, 13, |e| e.table(0)?.map(|p| dec_paper(&p)).transpose())?,
                flip_horizontal: t.bool(14)?,
                flip_vertical: t.bool(15)?,
                fit_width_to_text: t.bool(16)?,
                ..Default::default()
            }),
        },
        24 => {
            let mut changes = Vec::new();
            for m in t.tables(0)?.unwrap_or_default() {
                changes.push(PlacementChange { target: get_id(&m, 0)?.unwrap_or_default(), patch: dec_modify_placement(&m, &POSITION)? });
            }
            Payload::ModifyPlacements(changes)
        }
        25 => {
            let mut delete = Vec::new();
            let mut revive = Vec::new();
            for (slot, list) in [(0u16, &mut delete), (1, &mut revive)] {
                list.extend(get_ids(t, slot)?.into_iter().map(DeleteTarget::Entity));
            }
            for (slot, list) in [(2u16, &mut delete), (3, &mut revive)] {
                list.extend(get_seqs(t, slot)?.into_iter().map(DeleteTarget::Page));
            }
            for (slot, list) in [(4u16, &mut delete), (5, &mut revive)] {
                for b in t.structs(slot, 24)?.unwrap_or_default() {
                    list.push(dec_axis_id(b)?);
                }
            }
            Payload::SetDeleted { delete, revive }
        }
        27 => {
            let value = if t.get_or::<u8>(2, 0)? == 1 {
                Some(PdfFieldValue::Bool(t.bool(4)?.unwrap_or(false)))
            } else {
                Some(PdfFieldValue::Text(get_str(t, 3)?.unwrap_or_default()))
            };
            Payload::SetPdfField(Box::new(PdfFieldChange {
                asset: t.strukt(0, 64)?.map(dec_hash).unwrap_or_default(),
                key: get_str(t, 1)?.unwrap_or_default(),
                value,
            }))
        }
        28 => Payload::SetCheckbox { field: get_field(t, 0)?, paragraph: get_seq(t, 1)?, checked: t.bool(2)?.unwrap_or(false) },
        30 => Payload::CreateComment(Box::new(CommentProps {
            anchor: dec_anchor(t, 1)?.unwrap_or_default(),
            text: get_str(t, 2)?.unwrap_or_default(),
            resolved: false,
        })),
        31 => Payload::ModifyComment {
            comment: get_id(t, 0)?.unwrap_or_default(),
            patch: Box::new(CommentPatch {
                anchor: t.strukt(1, 20)?.map(|b| CommentAnchor::Canvas { page: dec_seq(b), origin: dec_point(&b[12..]) }),
                text: get_set_string(t, 2)?.map(Option::unwrap_or_default),
                resolved: get_set_bool(t, 3)?.map(|v| v.unwrap_or(false)),
            }),
        },
        32 => Payload::CreateConnector {
            // Les connecteurs `.ntb` n'ont ni page ni origine : la page est résolue à l'import.
            placement: PlacementProps {
                z: t.get::<u64>(12)?.map(|z| z as i64),
                locked: t.bool(13)?.unwrap_or(false),
                ..Default::default()
            },
            props: Box::new(ConnectorProps {
                start: dec_endpoint(t, 1)?.unwrap_or_default(),
                end: dec_endpoint(t, 3)?.unwrap_or_default(),
                path_style: path_from(t.get_or(4, 0u8)?)?,
                bends: dec_bends(t, 5)?.unwrap_or_default(),
                start_cap: cap_from(t.get_or(6, 0u8)?)?,
                end_cap: cap_from(t.get_or(7, Cap::FilledTriangle as u8)?)?,
                tool: tool_from(t.get_or(8, 0u8)?)?,
                style: style_from(t.get_or(9, StrokeStyle::FixedWidth as u8)?)?,
                color: t.strukt(10, 4)?.map(dec_color).unwrap_or(Color { r: 0, g: 0, b: 0, a: 0 }),
                border_width: t.get_or(11, 4f32)?,
                label_position: t.get(14)?,
            }),
        },
        33 => Payload::ModifyConnectors {
            connectors: get_ids(t, 0)?,
            placement: Box::new(PlacementPatch {
                z: t.get::<u64>(13)?.map(|z| Some(z as i64)),
                locked: t.bool(14)?,
                ..Default::default()
            }),
            patch: Box::new(ConnectorPatch {
                start: dec_endpoint(t, 2)?,
                end: dec_endpoint(t, 4)?,
                path_style: t.get::<u8>(5)?.map(path_from).transpose()?,
                bends: dec_bends(t, 6)?,
                start_cap: t.get::<u8>(7)?.map(cap_from).transpose()?,
                end_cap: t.get::<u8>(8)?.map(cap_from).transpose()?,
                tool: t.get::<u8>(9)?.map(tool_from).transpose()?,
                style: t.get::<u8>(10)?.map(style_from).transpose()?,
                color: t.strukt(11, 4)?.map(dec_color),
                border_width: t.get(12)?,
                label_position: get_set_float(t, 15)?,
            }),
        },
        34 => {
            let af = |slot: u16| -> FbResult<Vec<(ItemId, f32)>> {
                Ok(t.structs(slot, 16)?.unwrap_or_default().into_iter().map(|b| (dec_seq(b), f32_at(b, 12))).collect())
            };
            Payload::ModifyTable {
                table: get_id(t, 0)?.unwrap_or_default(),
                column_widths: af(1)?,
                row_heights: af(2)?,
                header_row: get_set_bool(t, 3)?.map(|v| v.unwrap_or(false)),
            }
        }
        35 => Payload::CreateTableCell(TableCell {
            table: get_id(t, 0)?.unwrap_or_default(),
            row: get_seq(t, 1)?.unwrap_or_default(),
            column: get_seq(t, 2)?.unwrap_or_default(),
        }),
        36 => Payload::InsertTableAxis {
            table: get_id(t, 0)?.unwrap_or_default(),
            axis: axis_from(t.get_or(1, 0u8)?)?,
            after: get_seq(t, 2)?,
            count: t.get_or::<u16>(3, 0)? as u32,
            sizes: t.scalars::<f32>(4)?.unwrap_or_default(),
        },
        _ => return bad("type d'op inconnu"),
    })
}

/// Fond « absent » d'un `CreatePage` : marqueur résolu à l'import par le fond par défaut de la
/// note (taille nulle, impossible dans un fichier valide).
pub(crate) fn missing_background() -> PageBackground {
    PageBackground { paper: None, pdf: None, quarter_turns: 0, size: Size::new(0.0, 0.0), margins: Margins::uniform(0.0) }
}

/// En-tête `NoteBundle`.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct BundleHeader {
    /// `NoteId`.
    pub note_id: Uuid,
    /// `LegacyNoteId`.
    pub legacy_note_id: Option<Uuid>,
    /// `EditorSite`.
    pub editor_site: u16,
    /// `EditorUserId`.
    pub editor_user_id: Option<String>,
    /// `CreatedAt` (ms Unix).
    pub created_at: i64,
    /// `CreatorUserId`.
    pub creator_user_id: Option<String>,
    /// `SchemaVersion`.
    pub schema_version: u16,
}

/// Encode un `NoteBundle`.
pub fn encode_bundle(h: &BundleHeader, ops: &[Op]) -> Vec<u8> {
    let mut t = TableNode::new();
    t.strukt(0, enc_uuid(h.note_id), 8)
        .opt_strukt(1, h.legacy_note_id.map(enc_uuid), 8)
        .put_ne(2, h.editor_site, 0)
        .opt_string(3, h.editor_user_id.as_deref())
        .put_ne(4, h.created_at as u64, 0)
        .opt_string(5, h.creator_user_id.as_deref())
        .tables(6, ops.iter().filter_map(encode_op).collect())
        .put(7, h.schema_version);
    crate::fb::finish(&t)
}

/// Décode un `NoteBundle` : en-tête et ops durables (dans l'ordre du fichier).
pub fn decode_bundle(buf: &[u8]) -> FbResult<(BundleHeader, Vec<Op>)> {
    let t = crate::fb::root(buf)?;
    let h = BundleHeader {
        note_id: t.strukt(0, 16)?.map(dec_uuid).unwrap_or_default(),
        legacy_note_id: t.strukt(1, 16)?.map(dec_uuid),
        editor_site: t.get_or(2, 0u16)?,
        editor_user_id: get_str(&t, 3)?,
        created_at: t.get_or(4, 0u64)? as i64,
        creator_user_id: get_str(&t, 5)?,
        schema_version: t.get_or(7, 0u16)?,
    };
    let mut ops = Vec::new();
    for o in t.tables(6)?.unwrap_or_default() {
        if let Some(op) = decode_op(&o)? {
            ops.push(op);
        }
    }
    Ok((h, ops))
}
