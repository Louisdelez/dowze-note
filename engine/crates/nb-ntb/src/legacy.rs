//! Import des anciennes notes iOS (`.note` / `.nbn` zippé) en ops `nb-model`.
//!
//! Le décodage de l'archive à clés (`Session.plist`, `docs/FORMATS_NOTABILITY.md`) est celui du
//! prototype (`dowze-note-import`), qui produit un document à plat (`dowze_note_core::Note`) ; ce module le
//! convertit en journal d'ops Dowze Note : métadonnées, pages (papier ou **fond PDF vectoriel**,
//! retrouvé dans le paquet), traits, blocs de texte stylés, images, enregistrements.

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use dowze_note_core::{Element, InkKind, TextAlign};
use nb_model::entities::*;
use nb_model::ids::{AssetHash, SiteId};
use nb_model::note::{Note, NoteHeader};
use nb_model::op::{Op, Payload};
use nb_model::path::{self, PathElement, SampleAttrs, Segment};
use nb_model::text::{Alignment, CharStylePatch, ParagraphStylePatch};
use nb_model::values::*;

use crate::archive::sha512;

/// Note importée.
#[derive(Clone, Debug)]
pub struct LegacyNote {
    /// En-tête (titre dans les métadonnées).
    pub header: NoteHeader,
    /// Journal (site 0, ordre causal).
    pub ops: Vec<Op>,
    /// Assets par empreinte (PDF d'origine, images, audio).
    pub assets: BTreeMap<AssetHash, Vec<u8>>,
}

/// Erreur d'import.
#[derive(Debug)]
pub struct LegacyError(pub String);

impl core::fmt::Display for LegacyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "import .note : {}", self.0)
    }
}

impl std::error::Error for LegacyError {}

/// Importe un `.note` : décodage par `dowze-note-import`, puis conversion en ops. Les PDF du paquet
/// (`…/PDFs/<nom>`) sont repris tels quels comme fonds de page.
pub fn import_note(name: &str, bytes: &[u8], now: i64) -> Result<LegacyNote, LegacyError> {
    let note = dowze_note_import::notability::import_note_named(Some(name), bytes, now).map_err(|e| LegacyError(e.to_string()))?;
    let mut pdfs = BTreeMap::new();
    if let Ok(mut z) = zip::ZipArchive::new(Cursor::new(bytes)) {
        let names: Vec<String> = z.file_names().map(str::to_owned).collect();
        for n in names {
            if let Some(i) = n.find("PDFs/") {
                let file = n[i + 5..].to_owned();
                if file.is_empty() {
                    continue;
                }
                let mut data = Vec::new();
                if let Ok(mut f) = z.by_name(&n) {
                    if f.read_to_end(&mut data).is_ok() {
                        pdfs.insert(file, data);
                    }
                }
            }
        }
    }
    Ok(from_core_note(&note, &pdfs))
}

fn color(c: dowze_note_core::Color) -> Color {
    Color { r: c.r, g: c.g, b: c.b, a: c.a }
}

fn paper_of(p: &dowze_note_core::Paper) -> Paper {
    use dowze_note_core::paper::PaperStyle as S;
    let flair = match p.style {
        S::Blank => None,
        S::Lined | S::WideLined | S::LinedMargin | S::Cornell | S::Music => Some(Flair::Lines),
        S::Grid | S::SmallGrid | S::Isometric => Some(Flair::Grid),
        S::Dotted => Some(Flair::Dots),
    };
    Paper {
        flair,
        spacing: (p.spacing > 0.0).then_some(p.spacing),
        bleeds: false,
        centered: false,
        background: color(p.color.fill()),
        legacy_index: None,
    }
}

/// Page PDF d'origine d'un fond rastérisé par `dowze-note-import` (asset nommé « <fichier> p<n> »).
fn pdf_source<'a>(asset: &dowze_note_core::Asset, pdfs: &'a BTreeMap<String, Vec<u8>>) -> Option<(&'a String, &'a Vec<u8>, u32)> {
    let (file, page) = asset.name.rsplit_once(" p")?;
    let page: u32 = page.parse().ok()?;
    let (k, v) = pdfs.get_key_value(file)?;
    Some((k, v, page.checked_sub(1)?))
}

/// Convertit un document du prototype en journal d'ops. `pdfs` : PDF d'origine par nom de
/// fichier, pour retrouver les fonds de page vectoriels.
pub fn from_core_note(note: &dowze_note_core::Note, pdfs: &BTreeMap<String, Vec<u8>>) -> LegacyNote {
    let mut n = Note::new(NoteHeader { created_at: note.created, ..Default::default() }, SiteId(0));
    let mut assets: BTreeMap<AssetHash, Vec<u8>> = BTreeMap::new();
    let put_asset = |bytes: Vec<u8>, assets: &mut BTreeMap<AssetHash, Vec<u8>>| -> (AssetHash, u64) {
        let h = sha512(&bytes);
        let len = bytes.len() as u64;
        assets.entry(h).or_insert(bytes);
        (h, len)
    };
    let at = |t: i64| if t > 0 { t } else { note.created };
    n.set_time(note.created);
    n.commit(Payload::SetMetadata(MetadataPatch { title: Some(note.title.clone()), ..Default::default() }.into()));
    let rec_start: BTreeMap<&str, i64> = note.recordings.iter().map(|r| (r.id.as_str(), r.started)).collect();

    for (pi, page) in note.pages.iter().enumerate() {
        let size = Size::new(page.width(), page.height());
        let mut background = PageBackground { paper: Some(paper_of(&page.paper)), pdf: None, quarter_turns: 0, size, margins: Margins::uniform(0.0) };
        let mut raster_bg = None;
        if let Some(bg) = &page.background {
            if let Some(asset) = note.assets.get(&bg.asset) {
                match pdf_source(asset, pdfs) {
                    Some((file, bytes, index)) => {
                        let total = dowze_note_import::pdf::page_count(bytes).map(|c| c as u32).unwrap_or(index + 1);
                        let (hash, len) = put_asset(bytes.clone(), &mut assets);
                        background.paper = None;
                        background.pdf = Some(PdfPageSource {
                            meta: AssetMeta { hash, file_name: file.clone(), mime_type: "application/pdf".into(), file_size: len },
                            layout: PdfLayout::FitCropBox,
                            total_pages: total.max(index + 1),
                            pages_consumed: 1,
                            page_offset: index,
                            crop_boxes: vec![size],
                        });
                    }
                    None => raster_bg = Some(asset),
                }
            }
        }
        let after = pi.checked_sub(1);
        let pid = n.add_pages(after, 1, PageProps { background, bookmarked: page.bookmarked });
        if let Some(asset) = raster_bg {
            let (hash, len) = put_asset(asset.bytes(), &mut assets);
            let props = BlockProps {
                kind: BlockKind::Image,
                size,
                image: Some(ImageAsset { meta: AssetMeta { hash, file_name: asset.name.clone(), mime_type: asset.mime.clone(), file_size: len }, pixel_size: Size::new(asset.width as f32, asset.height as f32) }),
                ..Default::default()
            };
            n.commit(Payload::CreateBlock { placement: PlacementProps { page: pid, z: Some(0), locked: true, ..Default::default() }, props: props.into(), table: None });
        }

        for (ei, el) in page.elements.iter().enumerate() {
            let z = Some(ei as i64 + 1);
            n.set_time(at(el.created()));
            n.set_audio_time(el.audio().and_then(|a| rec_start.get(a.recording.as_str()).map(|s| s + a.offset_ms as i64)));
            match el {
                Element::Stroke(s) if !s.points.is_empty() => {
                    let o = s.points[0];
                    let variable = matches!(s.kind, InkKind::Pen | InkKind::Pencil | InkKind::Calligraphy);
                    let els: Vec<PathElement> = s
                        .points
                        .iter()
                        .enumerate()
                        .map(|(i, p)| {
                            let pt = Point::new(p.x - o.x, p.y - o.y);
                            PathElement {
                                segment: if i == 0 { Segment::MoveTo(pt) } else { Segment::LineTo(pt) },
                                attrs: Some(SampleAttrs {
                                    width: if variable { 0.32 + 1.05 * p.pressure } else { 1.0 },
                                    force: p.pressure,
                                    ..Default::default()
                                }),
                            }
                        })
                        .collect();
                    let (tool, style) = match s.kind {
                        InkKind::Pen | InkKind::Calligraphy => (Tool::Pen, StrokeStyle::VariableWidth),
                        InkKind::Ballpoint => (Tool::Pen, StrokeStyle::FixedWidth),
                        InkKind::Pencil => (Tool::Pencil, StrokeStyle::VariableWidth),
                        InkKind::Highlighter => (Tool::Highlighter, StrokeStyle::FixedWidth),
                        InkKind::Tape => (Tool::Tape, StrokeStyle::FixedWidth),
                    };
                    let props = InkProps {
                        tool,
                        style: if s.dashed { StrokeStyle::Dash } else { style },
                        tape_pattern: (tool == Tool::Tape).then_some(0),
                        color: color(s.color),
                        width: s.width,
                        path: path::encode(&els),
                        ..Default::default()
                    };
                    n.commit(Payload::CreateInk { placement: PlacementProps { page: pid, origin: Point::new(o.x, o.y), z, ..Default::default() }, props: props.into() });
                }
                Element::Stroke(_) => {}
                Element::Text(t) => {
                    let props = BlockProps {
                        kind: BlockKind::Text,
                        size: Size::new(t.rect.w, t.rect.h),
                        paper: t.background.map(|c| Paper { background: color(c), ..Default::default() }),
                        ..Default::default()
                    };
                    let b = n.commit(Payload::CreateBlock { placement: PlacementProps { page: pid, origin: Point::new(t.rect.x, t.rect.y), z, ..Default::default() }, props: props.into(), table: None });
                    if !t.text.is_empty() {
                        n.insert_text(b, 0, &t.text);
                        let len = t.text.chars().count();
                        let style = CharStylePatch {
                            bold: t.bold.then_some(true),
                            italic: t.italic.then_some(true),
                            underline: t.underline.then_some(true),
                            color: (t.color != dowze_note_core::Color::BLACK).then_some(Some(color(t.color))),
                            font_size: Some(Some(t.font_size)),
                            font_family: (t.font != "sans-serif").then(|| Some(t.font.clone())),
                            ..Default::default()
                        };
                        n.set_char_style(b, 0..len, style);
                        let alignment = match t.align {
                            TextAlign::Left => None,
                            TextAlign::Center => Some(Alignment::Center),
                            TextAlign::Right => Some(Alignment::Right),
                        };
                        if alignment.is_some() {
                            n.set_paragraph_style(b, 0..len, ParagraphStylePatch { alignment, ..Default::default() });
                        }
                    }
                }
                Element::Image(im) => {
                    let Some(asset) = note.assets.get(&im.asset) else { continue };
                    let (hash, len) = put_asset(asset.bytes(), &mut assets);
                    let props = BlockProps {
                        kind: BlockKind::Image,
                        size: Size::new(im.rect.w, im.rect.h),
                        image: Some(ImageAsset { meta: AssetMeta { hash, file_name: asset.name.clone(), mime_type: asset.mime.clone(), file_size: len }, pixel_size: Size::new(asset.width as f32, asset.height as f32) }),
                        crop: im.crop.map(|c| Rect { origin: Point::new(c.x, c.y), size: Size::new(c.w, c.h) }),
                        ..Default::default()
                    };
                    let placement = PlacementProps { page: pid, origin: Point::new(im.rect.x, im.rect.y), rotation: im.rotation.to_radians(), z, ..Default::default() };
                    n.commit(Payload::CreateBlock { placement, props: props.into(), table: None });
                }
            }
        }
        n.set_audio_time(None);
    }

    for r in &note.recordings {
        let Some(asset) = note.assets.get(&r.asset) else { continue };
        n.set_time(at(r.started));
        let (hash, len) = put_asset(asset.bytes(), &mut assets);
        n.commit(Payload::CreateRecording(
            RecordingProps {
                asset: AssetMeta { hash, file_name: asset.name.clone(), mime_type: asset.mime.clone(), file_size: len },
                start_time: r.started,
                end_time: r.started + r.duration_ms as i64,
                name: r.title.clone(),
                segments: Vec::new(),
                z: None,
            }
            .into(),
        ));
    }

    LegacyNote {
        header: NoteHeader { created_at: note.created, ..Default::default() },
        ops: n.log().iter().cloned().collect(),
        assets,
    }
}
