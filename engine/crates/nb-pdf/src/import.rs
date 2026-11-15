//! Import d'un PDF (ou d'images) dans une note, et actions du gestionnaire de pages sur les pages
//! PDF : pivoter, supprimer, réordonner, copier le fond.
//!
//! Correspondance avec `.ntb` (`format-ntb.md` §6.4) : un import émet un `CreatePages` par plage
//! de pages PDF consécutives de même taille ; chaque op porte un `PdfPageSource`
//! (`PDFAsset`) avec `page_offset` = première page, `pages_consumed` = nombre de pages,
//! `crop_boxes` = une taille par page, `total_pages`. La page de rang *i* affiche la page
//! `page_offset + i` (`NoteState::pdf_page_index`). Une modification de fond (rotation, collage)
//! vise une page à la fois avec une source d'**une** page (`pages_consumed` = 1).

use std::sync::Arc;

use nb_model::entities::{BlockProps, PagePatch, PageProps};
use nb_model::ids::{AssetHash, OpId, PageId};
use nb_model::note::Note;
use nb_model::op::{DeleteTarget, Payload};
use nb_model::state::NoteState;
use nb_model::values::{AssetMeta, BlockKind, ImageAsset, Margins, PageBackground, Paper, PdfLayout, PdfPageSource, Point, Size};

use crate::assets::asset_meta;
use crate::backend::{PdfBackend, PdfDocument};
use crate::geom::{natural_page_size, RectF};
use crate::structure::OutlineItem;
use crate::PdfError;

/// « Ajouter de l'espace » à l'import (`07-import.md` §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AddSpace {
    /// Aucune marge ajoutée.
    #[default]
    None,
    /// Bande vierge à gauche.
    Left,
    /// Bande vierge à droite.
    Right,
    /// Bandes vierges des deux côtés.
    Both,
}

/// Options d'import.
#[derive(Clone, Debug, PartialEq)]
pub struct ImportOptions {
    /// Ajustement des pages (`FitAndCropBox` par défaut, REA §3.3).
    pub layout: PdfLayout,
    /// Marge ajoutée.
    pub add_space: AddSpace,
    /// Largeur de chaque bande ajoutée, en fraction de la largeur de la page PDF. Valeur non
    /// documentée par Notability (question ouverte 1 de `07-import.md`) : 0,5 par défaut.
    pub space_ratio: f32,
    /// Papier sous les pages PDF (`None` : pas de papier ; la zone hors PDF reste blanche).
    pub paper: Option<Paper>,
    /// Marges d'écriture des pages créées.
    pub margins: Margins,
    /// Pages PDF à importer (`None` : toutes).
    pub pages: Option<core::ops::Range<usize>>,
}

impl Default for ImportOptions {
    fn default() -> Self {
        ImportOptions {
            layout: PdfLayout::FitCropBox,
            add_space: AddSpace::None,
            space_ratio: 0.5,
            paper: None,
            margins: Margins::uniform(0.0),
            pages: None,
        }
    }
}

/// PDF prêt à importer : octets de l'asset (déchiffrés, marges ajoutées), métadonnées,
/// document ouvert, plan.
pub struct PreparedPdf {
    /// Octets à stocker comme asset (SHA-512 = `meta.hash`).
    pub bytes: Arc<[u8]>,
    /// Métadonnées de l'asset.
    pub meta: AssetMeta,
    /// Document ouvert sur `bytes`.
    pub doc: Arc<dyn PdfDocument>,
    /// Plan du PDF (filtre « Plans » du gestionnaire de pages).
    pub outline: Vec<OutlineItem>,
}

/// Prépare un PDF : ouverture (mot de passe éventuel), **déchiffrement** de l'asset stocké (le
/// rendu et l'export n'auront plus besoin du mot de passe), marge ajoutée.
pub fn prepare(
    backend: &dyn PdfBackend,
    bytes: Arc<[u8]>,
    file_name: &str,
    password: Option<&str>,
    opts: &ImportOptions,
) -> Result<PreparedPdf, PdfError> {
    let mut bytes = bytes;
    if let Some(pw) = password {
        bytes = crate::forms::decrypt(&bytes, pw)?.into();
    }
    let mut doc = backend.open(bytes.clone(), None)?;
    if opts.add_space != AddSpace::None {
        bytes = add_space(&bytes, &*doc, opts.add_space, opts.space_ratio)?.into();
        doc = backend.open(bytes.clone(), None)?;
    }
    let outline = doc.outline().unwrap_or_default();
    Ok(PreparedPdf { meta: asset_meta(&bytes, file_name, "application/pdf"), bytes, doc, outline })
}

/// Élargit la CropBox (et la MediaBox) de chaque page pour y ménager une bande vierge, côté
/// affiché (après `/Rotate`).
pub fn add_space(bytes: &[u8], doc: &dyn PdfDocument, side: AddSpace, ratio: f32) -> Result<Vec<u8>, PdfError> {
    let mut d = crate::forms::load(bytes, None)?;
    let pages: Vec<lopdf::ObjectId> = d.get_pages().values().copied().collect();
    for (i, pid) in pages.iter().enumerate() {
        let info = doc.page_info(i)?;
        let (w, h) = info.rendered_size();
        let extra = w * ratio.max(0.0);
        let r = match side {
            AddSpace::None => continue,
            AddSpace::Left => RectF::new(-extra, 0.0, w, h),
            AddSpace::Right => RectF::new(0.0, 0.0, w + extra, h),
            AddSpace::Both => RectF::new(-extra, 0.0, w + extra, h),
        };
        let to_user = info.user_to_rendered().invert().ok_or_else(|| PdfError::Invalid("page dégénérée".into()))?;
        let crop = to_user.map_rect(&r);
        let media = crop.union(&info.media_box);
        let arr = |r: RectF| -> Vec<lopdf::Object> { vec![r.x0.into(), r.y0.into(), r.x1.into(), r.y1.into()] };
        let p = d.get_dictionary_mut(*pid).map_err(|e| PdfError::Invalid(e.to_string()))?;
        p.set("MediaBox", arr(media));
        p.set("CropBox", arr(crop));
    }
    crate::forms::save(&mut d)
}

/// Plage de pages PDF consécutives de même taille de page de note.
#[derive(Clone, Debug, PartialEq)]
pub struct PageRun {
    /// Première page PDF.
    pub first: u32,
    /// Nombre de pages.
    pub count: u32,
    /// Taille des pages de note.
    pub size: Size,
    /// Taille de la boîte de référence de chaque page.
    pub boxes: Vec<Size>,
}

/// Découpe les pages en plages de même taille (une op `CreatePages` par plage).
pub fn page_runs(doc: &dyn PdfDocument, opts: &ImportOptions) -> Result<Vec<PageRun>, PdfError> {
    let range = opts.pages.clone().unwrap_or(0..doc.page_count());
    let mut runs: Vec<PageRun> = Vec::new();
    for i in range {
        let info = doc.page_info(i)?;
        let size = natural_page_size(opts.layout, &info);
        let size = Size::new((size.width * 100.0).round() / 100.0, (size.height * 100.0).round() / 100.0);
        match runs.last_mut() {
            Some(r) if r.size == size && r.first + r.count == i as u32 => {
                r.count += 1;
                r.boxes.push(size);
            }
            _ => runs.push(PageRun { first: i as u32, count: 1, size, boxes: vec![size] }),
        }
    }
    Ok(runs)
}

/// Fond d'une plage de pages.
pub fn run_background(meta: &AssetMeta, total_pages: u32, run: &PageRun, opts: &ImportOptions) -> PageBackground {
    PageBackground {
        paper: opts.paper.clone(),
        pdf: Some(PdfPageSource {
            meta: meta.clone(),
            layout: opts.layout,
            total_pages,
            pages_consumed: run.count,
            page_offset: run.first,
            crop_boxes: run.boxes.clone(),
        }),
        quarter_turns: 0,
        size: run.size,
        margins: opts.margins,
    }
}

/// Insère les pages du PDF après la page de rang `after` (`None` : en tête ; utiliser
/// `Some(page_count - 1)` pour « ajouter à la fin », comme un PDF glissé sur une note ouverte).
/// Une seule étape d'annulation. Renvoie les pages créées, dans l'ordre.
pub fn insert_pdf(note: &mut Note, after: Option<usize>, pdf: &PreparedPdf, opts: &ImportOptions) -> Result<Vec<PageId>, PdfError> {
    let runs = page_runs(&*pdf.doc, opts)?;
    let total = pdf.doc.page_count() as u32;
    let mut anchor = after.and_then(|i| note.state().pages.nth_slot(i));
    let mut created = Vec::new();
    note.undo_manager().begin_group();
    for run in &runs {
        let props = PageProps { background: run_background(&pdf.meta, total, run, opts), bookmarked: false };
        let id = note.commit(Payload::CreatePages { after: anchor, count: run.count, props: Box::new(props) });
        created.extend((0..run.count).map(|i| id.item(i)));
        anchor = Some(id.item(run.count - 1));
    }
    note.undo_manager().end_group();
    Ok(created)
}

/// Crée une note depuis un PDF : titre = nom du fichier sans extension.
pub fn note_from_pdf(note: &mut Note, file_name: &str, pdf: &PreparedPdf, opts: &ImportOptions) -> Result<Vec<PageId>, PdfError> {
    let title = file_name.strip_suffix(".pdf").or_else(|| file_name.strip_suffix(".PDF")).unwrap_or(file_name);
    note.commit(Payload::SetMetadata(Box::new(nb_model::entities::MetadataPatch { title: Some(title.chars().take(200).collect()), ..Default::default() })));
    let after = note.state().page_count().checked_sub(1);
    insert_pdf(note, after, pdf, opts)
}

/// Rang d'une page dans sa source PDF (registre du modèle).
pub fn pdf_rank(state: &NoteState, page: PageId) -> u32 {
    state.page_pdf_rank.get(&page).map_or(0, |r| r.value)
}

/// Fond d'une page ramené à une source d'**une** page (celle qu'elle affiche) : c'est la forme à
/// poser par `ModifyPages`, à copier (« Copier le fond ») ou à coller.
pub fn single_page_background(state: &NoteState, page: PageId) -> Option<PageBackground> {
    let mut bg = state.page_props.get(&page)?.background.value.clone();
    if let Some(src) = bg.pdf.as_mut() {
        let rank = pdf_rank(state, page) as usize;
        let index = state.pdf_page_index(page)?;
        let b = src.crop_boxes.get(rank).copied().or_else(|| src.crop_boxes.first().copied()).unwrap_or(bg.size);
        src.page_offset = index;
        src.pages_consumed = 1;
        src.crop_boxes = vec![b];
    }
    Some(bg)
}

/// Pivote des pages d'un quart de tour (`clockwise`) ou dans l'autre sens. Les pages sans fond
/// PDF pivotent aussi (taille échangée). Les entités placées sur la page **suivent** la rotation
/// (origine transformée, rotation ± π/2), comme les extrémités libres des connecteurs : elles
/// restent sur le contenu qu'elles annotent. Une seule étape d'annulation.
pub fn rotate_pages(note: &mut Note, pages: &[PageId], clockwise: bool) -> Vec<OpId> {
    use nb_model::entities::{ConnectorPatch, EntityBody, PlacementPatch};
    use nb_model::op::PlacementChange;
    use nb_model::values::Endpoint;
    let mut payloads = Vec::new();
    for p in pages {
        let Some(mut bg) = single_page_background(note.state(), *p) else { continue };
        let old = crate::geom::displayed_size(&bg);
        let q = if clockwise { 1 } else { 3 };
        let turn = crate::geom::quarter_turn(q, old.width, old.height);
        let da = if clockwise { core::f32::consts::FRAC_PI_2 } else { -core::f32::consts::FRAC_PI_2 };
        bg.quarter_turns = (bg.quarter_turns + q) % 4;
        payloads.push(Payload::ModifyPages { pages: vec![*p], patch: Box::new(PagePatch { background: Some(bg), bookmarked: None }), move_to: None });
        let state = note.state();
        let mut changes = Vec::new();
        let mut connectors = Vec::new();
        for e in state.entities_on_page(*p) {
            if let Some(pl) = &e.placement {
                let o = pl.origin.value;
                let (x, y) = turn.apply_f32(o.x, o.y);
                changes.push(PlacementChange {
                    target: e.id,
                    patch: PlacementPatch { origin: Some(Point::new(x, y)), rotation: Some(pl.rotation.value + da), ..Default::default() },
                });
            }
        }
        for e in state.live_entities() {
            let EntityBody::Connector(c) = &e.body else { continue };
            let mv = |ep: &Endpoint| match ep {
                Endpoint::Free { page, at } if page == p => {
                    let (x, y) = turn.apply_f32(at.x, at.y);
                    Some(Endpoint::Free { page: *page, at: Point::new(x, y) })
                }
                _ => None,
            };
            let (s, t) = (mv(&c.start.value), mv(&c.end.value));
            if s.is_some() || t.is_some() {
                connectors.push((e.id, ConnectorPatch { start: s, end: t, ..Default::default() }));
            }
        }
        if !changes.is_empty() {
            payloads.push(Payload::ModifyPlacements(changes));
        }
        for (id, patch) in connectors {
            payloads.push(Payload::ModifyConnectors { connectors: vec![id], placement: Box::default(), patch: Box::new(patch) });
        }
    }
    note.commit_group(payloads)
}

/// Supprime des pages (pierres tombales ressuscitables).
pub fn delete_pages(note: &mut Note, pages: &[PageId]) -> OpId {
    note.set_deleted(pages.iter().map(|p| DeleteTarget::Page(*p)).collect(), true)
}

/// Déplace la page de rang `from` au rang `to` (trieur de pages).
pub fn move_page(note: &mut Note, from: usize, to: usize) -> Option<OpId> {
    note.move_page(from, to)
}

/// « Copier le fond » : fond PDF d'une page, prêt à coller.
pub fn copy_page_background(state: &NoteState, page: PageId) -> Option<PageBackground> {
    single_page_background(state, page).filter(|bg| bg.pdf.is_some())
}

/// Colle un fond sur des pages existantes (une op par page : chaque source ne consomme qu'une
/// page).
pub fn paste_background(note: &mut Note, pages: &[PageId], bg: &PageBackground) -> Vec<OpId> {
    let payloads: Vec<Payload> = pages
        .iter()
        .map(|p| Payload::ModifyPages { pages: vec![*p], patch: Box::new(PagePatch { background: Some(bg.clone()), bookmarked: None }), move_to: None })
        .collect();
    note.commit_group(payloads)
}

/// Colle un fond dans une nouvelle page, après la page de rang `after` (les planners se collent
/// après une page, pas par-dessus).
pub fn paste_background_as_page(note: &mut Note, after: Option<usize>, bg: &PageBackground) -> PageId {
    note.add_pages(after, 1, PageProps { background: bg.clone(), bookmarked: false })
}

/// Pages de la note qui affichent les pages d'un PDF : `[(page PDF, page de note)]`.
pub fn pages_of_asset(state: &NoteState, asset: &AssetHash) -> Vec<(u32, PageId)> {
    state
        .pages()
        .filter(|p| p.props.background.value.pdf.as_ref().is_some_and(|s| s.meta.hash == *asset))
        .filter_map(|p| Some((state.pdf_page_index(p.id)?, p.id)))
        .collect()
}

/// Plan d'un PDF rapporté aux pages de la note (filtre « Plans », 3 niveaux affichés).
#[derive(Clone, Debug, PartialEq)]
pub struct NoteOutlineItem {
    /// Titre.
    pub title: String,
    /// Page de note (absente si la page PDF a été supprimée ou n'a pas été importée).
    pub page: Option<PageId>,
    /// Ordonnée de destination dans la page de note.
    pub top: Option<f32>,
    /// Sous-entrées.
    pub children: Vec<NoteOutlineItem>,
}

/// Rapporte le plan d'un PDF aux pages de la note.
pub fn note_outline(state: &NoteState, asset: &AssetHash, doc: &dyn PdfDocument, outline: &[OutlineItem]) -> Vec<NoteOutlineItem> {
    let pages = pages_of_asset(state, asset);
    fn walk(items: &[OutlineItem], pages: &[(u32, PageId)], state: &NoteState, doc: &dyn PdfDocument) -> Vec<NoteOutlineItem> {
        items
            .iter()
            .map(|it| {
                let page = it.page.and_then(|pi| pages.iter().find(|(i, _)| *i as usize == pi).map(|(_, p)| *p));
                let top = match (page, it.top, it.page) {
                    (Some(p), Some(t), Some(pi)) => (|| {
                        let bg = &state.page_props.get(&p)?.background.value;
                        let pl = crate::geom::placement(bg, &doc.page_info(pi).ok()?)?;
                        Some(pl.transform.apply_f32(0.0, t).1)
                    })(),
                    _ => None,
                };
                NoteOutlineItem { title: it.title.clone(), page, top, children: walk(&it.children, pages, state, doc) }
            })
            .collect()
    }
    walk(outline, &pages, state, doc)
}

/// Options « images en pages ».
#[derive(Clone, Debug, PartialEq)]
pub struct ImagePagesOptions {
    /// Taille de page (`None` : la taille de l'image à 72 ppp, bornée par `max_size`).
    pub page_size: Option<Size>,
    /// Taille maximale d'une page dimensionnée sur l'image.
    pub max_size: Size,
    /// Marge autour de l'image.
    pub inset: f32,
    /// Papier des pages.
    pub paper: Option<Paper>,
}

impl Default for ImagePagesOptions {
    fn default() -> Self {
        ImagePagesOptions { page_size: Some(Size::LETTER), max_size: Size::new(1224.0, 1584.0), inset: 36.0, paper: Some(Paper::default()) }
    }
}

/// Une page par image (scans, photos) : l'image est posée en bloc image centré, proportions
/// gardées. Une étape d'annulation. Renvoie les pages créées.
pub fn images_to_pages(note: &mut Note, after: Option<usize>, images: &[ImageAsset], opts: &ImagePagesOptions) -> Vec<PageId> {
    let mut anchor = after;
    let mut out = Vec::new();
    note.undo_manager().begin_group();
    for img in images {
        let (iw, ih) = (img.pixel_size.width.max(1.0), img.pixel_size.height.max(1.0));
        let size = opts.page_size.unwrap_or_else(|| {
            let s = (opts.max_size.width / iw).min(opts.max_size.height / ih).min(1.0);
            Size::new((iw * s + 2.0 * opts.inset).round(), (ih * s + 2.0 * opts.inset).round())
        });
        let bg = PageBackground { paper: opts.paper.clone(), pdf: None, quarter_turns: 0, size, margins: Margins::uniform(opts.inset) };
        let page = note.add_pages(anchor, 1, PageProps { background: bg, bookmarked: false });
        let (aw, ah) = (size.width - 2.0 * opts.inset, size.height - 2.0 * opts.inset);
        let s = (aw / iw).min(ah / ih);
        let (w, h) = (iw * s, ih * s);
        let origin = Point::new((size.width - w) * 0.5, (size.height - h) * 0.5);
        note.create_block(page, origin, BlockProps { kind: BlockKind::Image, size: Size::new(w, h), image: Some(img.clone()), ..Default::default() }, None);
        anchor = Some(note.state().pages.ids().position(|p| p == page).unwrap_or(0));
        out.push(page);
    }
    note.undo_manager().end_group();
    out
}
