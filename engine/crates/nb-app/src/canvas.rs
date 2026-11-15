//! Canevas GPU : synchronise un `nb_render::Renderer` avec la note d'un [`EditorController`]
//! et dessine la couche en direct (trait en cours, gomme, lasso, sélection, formes, règle,
//! laser, vue Zoom).
//!
//! La synchronisation est **incrémentale** : seules les entités citées par les ops arrivées
//! depuis la dernière image (création, dépendances) sont re-tessellées ; un changement de pages
//! ou de disposition reconstruit tout.
//!
//! Blocs image : dessinés par `nb-render` (quads texturés : recadrage, miroirs, rotation) ; les
//! octets viennent de la source d'assets de la coquille ([`CanvasView::set_asset_source`]) ou,
//! s'ils arrivent plus tard (Web : IndexedDB), de [`CanvasView::provide_image`].
//!
//! Vignettes : rendu hors écran puis **relecture asynchrone** ([`Readback`]) — non bloquante,
//! donc utilisable en wasm ; en natif, [`CanvasView::thumbnail_png`] attend le résultat.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use nb_ink::model::{decode_ink, ink_props};
use nb_ink::{Affine, InkConstants, Rgba8, StrokeBuilder, Vec2};
use nb_model::entities::EntityBody;
use nb_model::ids::{AssetHash, EntityId};
use nb_render::wgpu;
use nb_render::{Blend, Camera, Flair, FrameStats, LiveScene, Mesh, Page, Renderer, ShapeStyle, Space};

use crate::editor::{EditorController, PageInfo};
use crate::types::{Layout, PaperKind};

/// Identifiant de rendu d'une entité : (site << 32) | compteur.
pub fn render_id(id: EntityId) -> u64 {
    ((id.site.0 as u64) << 32) | id.counter as u64
}

const LIVE_CHUNK: usize = 24;
const LIVE_TAIL: usize = 6;

#[derive(Default)]
struct LiveCache {
    frozen: Mesh,
    upto: usize,
    straightened: bool,
}

/// Vue GPU d'une note.
pub struct CanvasView {
    pub c: InkConstants,
    pub renderer: Renderer,
    /// Entités présentes dans le moteur et leur boîte (pt de document).
    rendered: HashMap<u64, nb_ink::Rect>,
    seen_log: usize,
    pages_key: Vec<(nb_ink::Rect, PaperKind)>,
    layout: Layout,
    note_id: Option<nb_model::ids::Uuid>,
    hidden_preview: BTreeSet<EntityId>,
    /// Relecture audio : entités rendues autrement (opacité, fraction révélée).
    replay: HashMap<EntityId, (f32, f32)>,
    live: LiveCache,
    pub last_stats: FrameStats,
    /// Fonds PDF (fonction `pdf`).
    #[cfg(feature = "pdf")]
    pub pdf: Option<crate::pdf::PdfService>,
    /// Couche texte (fonction `text`).
    #[cfg(feature = "text")]
    pub text: Option<std::rc::Rc<crate::text::TextService>>,
    /// Révision du texte (session, composition, recherche) déjà dessinée.
    text_seen: u64,
    /// Génération des polices du dernier `sync` (Web : polices enregistrées après coup).
    fonts_seen: u64,
    /// Blocs image placés dans le moteur (identifiant de rendu → boîte).
    image_blocks: HashMap<u64, nb_ink::Rect>,
    /// Images déjà envoyées au GPU.
    images_loaded: HashSet<AssetHash>,
    /// Images attendues (octets pas encore disponibles).
    images_missing: BTreeSet<AssetHash>,
    asset_source: Option<AssetSource>,
    /// Identifiant de rendu de chaque entité : rang dans l'ordre Z (profondeur du moteur).
    rid_of: HashMap<EntityId, u64>,
    next_rank: u64,
    /// Bloc image montré en entier pendant un rognage.
    crop_shown: Option<(EntityId, [Vec2; 4])>,
}

/// Source des octets d'un asset (stockage de la coquille).
pub type AssetSource = Box<dyn Fn(&AssetHash) -> Option<Vec<u8>>>;

/// Zone d'une vignette.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ThumbnailArea {
    /// Vignette de la note (première page, ou contenu du tableau blanc).
    Note,
    /// Une page (gestionnaire de pages).
    Page(usize),
    /// Une zone du document (pt) : aperçu d'un autocollant, d'une sélection.
    Region(nb_ink::Rect),
}

/// Copie GPU → mémoire en cours (relecture asynchrone d'une vignette).
pub struct Readback {
    buffer: wgpu::Buffer,
    size: (u32, u32),
    padded_row: u32,
    bgra: bool,
    /// 0 en attente, 1 lisible, 2 échec.
    state: Arc<AtomicU8>,
}

impl Readback {
    /// Taille de l'image (px).
    pub fn size(&self) -> (u32, u32) {
        self.size
    }

    /// Non bloquant : `None` tant que la copie n'est pas lisible ; ensuite l'image RGBA (ou
    /// `Some(None)` en cas d'échec). En natif, fait avancer le périphérique ; dans un navigateur,
    /// la promesse de `mapAsync` s'en charge (rappeler à l'image suivante).
    pub fn try_take(&self, device: &wgpu::Device) -> Option<Option<Vec<u8>>> {
        #[cfg(not(target_arch = "wasm32"))]
        let _ = device.poll(wgpu::PollType::Poll);
        #[cfg(target_arch = "wasm32")]
        let _ = device;
        match self.state.load(Ordering::Acquire) {
            0 => None,
            1 => Some(self.read()),
            _ => Some(None),
        }
    }

    /// Bloquant (natif) : attend la copie.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn wait(self, device: &wgpu::Device) -> Option<Vec<u8>> {
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        if self.state.load(Ordering::Acquire) == 1 {
            self.read()
        } else {
            None
        }
    }

    /// PNG de l'image relue.
    pub fn png(&self, rgba: &[u8]) -> Option<Vec<u8>> {
        nb_render::offscreen::encode_png(self.size.0, self.size.1, rgba).ok()
    }

    fn read(&self) -> Option<Vec<u8>> {
        let slice = self.buffer.slice(..);
        let data = slice.get_mapped_range().ok()?;
        let (w, h) = self.size;
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for row in 0..h {
            let o = (row * self.padded_row) as usize;
            out.extend_from_slice(&data[o..o + (w * 4) as usize]);
        }
        drop(data);
        self.buffer.unmap();
        if self.bgra {
            for px in out.chunks_exact_mut(4) {
                px.swap(0, 2);
            }
        }
        Some(out)
    }
}

fn flair(p: PaperKind) -> Flair {
    match p {
        PaperKind::Blank => Flair::None,
        PaperKind::Lined => Flair::Lines,
        PaperKind::Grid => Flair::Grid,
        PaperKind::Dotted => Flair::Dots,
    }
}

impl CanvasView {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat, samples: u32) -> Self {
        let c = InkConstants::default();
        let renderer = Renderer::new(device, queue, format, samples, Page::letter(&c, Flair::Lines), &c);
        CanvasView {
            c,
            renderer,
            rendered: HashMap::new(),
            seen_log: 0,
            pages_key: Vec::new(),
            layout: Layout::Paged,
            note_id: None,
            hidden_preview: BTreeSet::new(),
            replay: HashMap::new(),
            live: LiveCache::default(),
            last_stats: FrameStats::default(),
            #[cfg(feature = "pdf")]
            pdf: None,
            #[cfg(feature = "text")]
            text: None,
            text_seen: u64::MAX,
            fonts_seen: u64::MAX,
            image_blocks: HashMap::new(),
            images_loaded: HashSet::new(),
            images_missing: BTreeSet::new(),
            asset_source: None,
            rid_of: HashMap::new(),
            next_rank: 1,
            crop_shown: None,
        }
    }

    /// Identifiant de rendu d'une entité (rang Z ; un nouvel élément passe devant).
    fn rid(&mut self, id: EntityId) -> u64 {
        if let Some(r) = self.rid_of.get(&id) {
            return *r;
        }
        let r = self.next_rank;
        self.next_rank += 1;
        self.rid_of.insert(id, r);
        r
    }

    /// Source des octets des images (p. ex. `LibraryStore::asset`).
    pub fn set_asset_source(&mut self, f: AssetSource) {
        self.asset_source = Some(f);
        self.images_missing.clear();
        self.note_id = None; // reconstruction : les blocs en attente retrouvent leur image
    }

    /// Images attendues par des blocs (octets à fournir par [`CanvasView::provide_image`]).
    pub fn missing_images(&self) -> Vec<AssetHash> {
        self.images_missing.iter().copied().collect()
    }

    /// Fournit les octets d'une image (chargement asynchrone de la coquille). Renvoie `false`
    /// si l'image est illisible.
    pub fn provide_image(&mut self, hash: AssetHash, bytes: &[u8]) -> bool {
        self.images_missing.remove(&hash);
        let Some(d) = crate::images::decode(bytes, crate::images::MAX_TEXTURE_SIDE) else { return false };
        self.renderer.set_image(crate::images::render_image_id(&hash), &nb_render::RgbaImage { width: d.width, height: d.height, pixels: d.pixels });
        self.images_loaded.insert(hash);
        true
    }

    /// Assets arrivés depuis (téléchargement de la synchronisation) : redemande les images
    /// attendues à la source d'assets et reconstruit les fonds de page (PDF chargés entre-temps).
    /// Renvoie le nombre d'images retrouvées.
    pub fn assets_arrived(&mut self) -> usize {
        let waiting: Vec<AssetHash> = std::mem::take(&mut self.images_missing).into_iter().collect();
        let mut found = 0;
        for h in waiting {
            self.ensure_image(h);
            if self.images_loaded.contains(&h) {
                found += 1;
            }
        }
        // Reconstruction complète au prochain `sync` (fonds PDF, blocs).
        self.note_id = None;
        found
    }

    fn ensure_image(&mut self, hash: AssetHash) {
        if self.images_loaded.contains(&hash) || self.images_missing.contains(&hash) {
            return;
        }
        let bytes = self.asset_source.as_ref().and_then(|f| f(&hash));
        match bytes {
            Some(b) => {
                if !self.provide_image(hash, &b) {
                    // Illisible : ne pas redemander à chaque image.
                    self.images_loaded.insert(hash);
                }
            }
            None => {
                self.images_missing.insert(hash);
            }
        }
    }

    fn clear_image_blocks(&mut self) {
        for rid in std::mem::take(&mut self.image_blocks).into_keys() {
            self.renderer.remove_image_block(rid);
        }
    }

    /// Couleur du « bureau » autour des pages (thème).
    pub fn set_desk(&mut self, rgba: [f64; 4]) {
        if self.renderer.opts.desk != rgba {
            self.renderer.opts.desk = rgba;
            self.renderer.invalidate_all();
        }
    }

    fn pages_of(&self, pages: &[PageInfo], layout: Layout) -> Vec<Page> {
        pages
            .iter()
            .map(|p| {
                let mut pg = Page::letter(&self.c, flair(p.paper));
                pg.rect = p.rect;
                if layout == Layout::Whiteboard {
                    pg.paper.flair = Flair::Dots;
                }
                pg
            })
            .collect()
    }

    /// Met le moteur de rendu à jour d'après la note.
    pub fn sync(&mut self, ed: &EditorController) {
        let key: Vec<(nb_ink::Rect, PaperKind)> = ed.pages.iter().map(|p| (p.rect, p.paper)).collect();
        let log_len = ed.note.log().len();
        // Polices enregistrées depuis la dernière image : couche texte, étiquettes de graphes et
        // tuiles sont à refaire.
        #[cfg(feature = "text")]
        let fonts_changed = {
            let g = nb_text::fonts::fonts_generation();
            let changed = self.fonts_seen != u64::MAX && g != self.fonts_seen;
            self.fonts_seen = g;
            changed
        };
        #[cfg(not(feature = "text"))]
        let fonts_changed = {
            let _ = self.fonts_seen;
            false
        };
        if fonts_changed {
            self.renderer.invalidate_all();
        }
        let full = fonts_changed || self.note_id != Some(ed.note_id) || key != self.pages_key || ed.layout != self.layout || log_len < self.seen_log;
        let mut text_dirty = full || ed.text_revision != self.text_seen;
        // Un changement d'ordre Z renumérote les profondeurs : reconstruction.
        let z_changed = !full
            && ed.note.log().iter().skip(self.seen_log).any(|op| match &op.payload {
                nb_model::op::Payload::ModifyPlacements(ch) => ch.iter().any(|c| c.patch.z.is_some()),
                nb_model::op::Payload::ModifyBlocks { placement, .. } | nb_model::op::Payload::ModifyInks { placement, .. } | nb_model::op::Payload::ModifyShapes { placement, .. } => placement.z.is_some(),
                _ => false,
            });
        let full = full || z_changed;
        for op in ed.note.log().iter().skip(if full { log_len } else { self.seen_log }) {
            use nb_model::op::Payload as P;
            text_dirty |= matches!(
                op.payload,
                P::InsertText { .. } | P::RemoveText { .. } | P::ReviveText { .. } | P::MoveText { .. } | P::SetCharStyle { .. } | P::SetParagraphStyle { .. } | P::ClearStyle { .. } | P::CreateBlock { .. } | P::ModifyBlocks { .. } | P::ModifyPlacements(_) | P::SetDeleted { .. }
            );
        }
        if full {
            let kind = match ed.layout {
                Layout::Paged => nb_render::LayoutKind::Paged,
                Layout::Pageless => nb_render::LayoutKind::Pageless,
                Layout::Whiteboard => nb_render::LayoutKind::Whiteboard,
            };
            let pages = self.pages_of(&ed.pages, ed.layout);
            let pages = if pages.is_empty() { vec![Page::letter(&self.c, Flair::Lines)] } else { pages };
            self.renderer.set_pages(pages, kind);
            #[cfg(feature = "pdf")]
            if let Some(svc) = &self.pdf {
                self.renderer.set_background_provider(svc.backgrounds(ed.note.state(), &ed.pages));
            }
            self.renderer.clear_strokes();
            self.rendered.clear();
            self.clear_image_blocks();
            self.hidden_preview.clear();
            self.crop_shown = None;
            // Profondeurs dans l'ordre Z (z explicite, sinon heure de création).
            let mut order: Vec<(i64, EntityId)> = ed.note.state().live_entities().filter_map(|e| Some((ed.effective_z(e.id)?, e.id))).collect();
            order.sort();
            self.rid_of.clear();
            self.next_rank = 1;
            for (_, id) in &order {
                self.rid(*id);
            }
            for (_, id) in order {
                self.add_entity(ed, id);
            }
            self.pages_key = key;
            self.layout = ed.layout;
            self.note_id = Some(ed.note_id);
        } else if log_len > self.seen_log {
            let mut dirty: BTreeSet<EntityId> = BTreeSet::new();
            let mut deps = Vec::new();
            for op in ed.note.log().iter().skip(self.seen_log) {
                dirty.insert(op.id);
                deps.clear();
                op.payload.dependencies(&mut deps);
                dirty.extend(deps.iter().copied());
                // Une suppression liste ses cibles dans la charge.
                if let nb_model::op::Payload::SetDeleted { delete, revive } = &op.payload {
                    for t in delete.iter().chain(revive.iter()) {
                        if let nb_model::op::DeleteTarget::Entity(e) = t {
                            dirty.insert(*e);
                        }
                    }
                }
                if let nb_model::op::Payload::ModifyPlacements(ch) = &op.payload {
                    dirty.extend(ch.iter().map(|c| c.target));
                }
                if let nb_model::op::Payload::ModifyInks { inks, .. } = &op.payload {
                    dirty.extend(inks.iter().copied());
                }
                if let nb_model::op::Payload::ModifyShapes { shapes, .. } = &op.payload {
                    dirty.extend(shapes.iter().copied());
                }
                if let nb_model::op::Payload::ModifyBlocks { blocks, .. } = &op.payload {
                    dirty.extend(blocks.iter().copied());
                }
            }
            for id in dirty {
                if let Some(rid) = self.rid_of.get(&id).copied() {
                    if self.rendered.remove(&rid).is_some() {
                        self.renderer.remove_stroke(rid);
                    }
                    if self.image_blocks.remove(&rid).is_some() {
                        self.renderer.remove_image_block(rid);
                    }
                }
                self.hidden_preview.remove(&id);
                if ed.note.state().live_entity(id).is_some() {
                    self.add_entity(ed, id);
                }
            }
        }
        self.seen_log = log_len;
        #[cfg(feature = "text")]
        if text_dirty {
            if let Some(svc) = &self.text {
                let runs = svc.page_runs(ed);
                let n = runs.pages.len();
                self.renderer.set_text_provider(Some(Box::new(runs)));
                for i in 0..n {
                    self.renderer.invalidate_text(i);
                }
            }
            self.text_seen = ed.text_revision;
        }
        #[cfg(not(feature = "text"))]
        let _ = text_dirty;
        // Gomme « trait entier » : les traits touchés quittent le contenu validé et sont montrés
        // pâlis dans la couche en direct jusqu'au relâchement.
        let ov = ed.overlay();
        let preview: BTreeSet<EntityId> = ov.erase_preview.iter().copied().collect();
        for id in preview.difference(&self.hidden_preview.clone()) {
            let rid = self.rid(*id);
            if self.rendered.remove(&rid).is_some() {
                self.renderer.remove_stroke(rid);
            }
        }
        for id in self.hidden_preview.clone().difference(&preview) {
            let rid = self.rid(*id);
            if ed.note.state().live_entity(*id).is_some() && !self.rendered.contains_key(&rid) {
                self.add_entity(ed, *id);
            }
        }
        self.hidden_preview = preview;
        // Rognage : l'image entière est montrée (atténuée hors de la zone gardée par la couche
        // en direct) ; à la fin, le bloc retrouve son aspect.
        let crop_id = ov.crop.map(|c| c.id);
        if self.crop_shown.is_some() && self.crop_shown.map(|c| c.0) != crop_id {
            if let Some((old, _)) = self.crop_shown.take() {
                let rid = self.rid(old);
                if self.image_blocks.remove(&rid).is_some() {
                    self.renderer.remove_image_block(rid);
                }
                if ed.note.state().live_entity(old).is_some() {
                    self.add_entity(ed, old);
                }
            }
        }
        if let Some(c) = ov.crop.filter(|c| self.crop_shown != Some((c.id, c.full))) {
            let rid = self.rid(c.id);
            self.ensure_image(c.hash);
            let b = nb_render::ImageBlock { image: crate::images::render_image_id(&c.hash), corners: c.full, uv: c.full_uv };
            self.image_blocks.insert(rid, b.bounds());
            self.renderer.set_image_block(rid, b);
            self.crop_shown = Some((c.id, c.full));
        }
    }

    /// Relecture synchronisée (`nb-audio`) : `Some((contrôleur, image))` pendant la lecture, `None`
    /// sinon. Les entités dont l'aspect change (futures atténuées ou masquées, trait en cours de
    /// tracé révélé progressivement) sont re-tessellées ; tout redevient normal hors lecture.
    #[cfg(feature = "audio")]
    pub fn apply_replay(&mut self, ed: &EditorController, r: Option<(&nb_audio::replay::ReplayController, &nb_audio::replay::ReplayFrame)>) {
        let mut touched: Vec<EntityId> = Vec::new();
        match r {
            None => {
                if self.replay.is_empty() {
                    return;
                }
                touched.extend(self.replay.keys().copied());
                self.replay.clear();
            }
            Some((ctl, frame)) => {
                let mut cand: BTreeSet<EntityId> = frame.changed.iter().copied().collect();
                cand.extend(frame.drawing.iter().map(|d| d.0));
                cand.extend(self.replay.keys().copied());
                for id in cand {
                    let st = ctl.entity_state(id);
                    let new = if st.opacity >= 0.999 && st.reveal >= 0.999 { None } else { Some(((st.opacity * 32.0).round() / 32.0, (st.reveal * 64.0).floor() / 64.0)) };
                    if self.replay.get(&id).copied() != new {
                        match new {
                            Some(v) => self.replay.insert(id, v),
                            None => self.replay.remove(&id),
                        };
                        touched.push(id);
                    }
                }
            }
        }
        for id in touched {
            self.refresh_entity(ed, id);
        }
    }

    /// Entités re-rendues pendant la relecture (tests, statistiques).
    pub fn replay_overrides(&self) -> usize {
        self.replay.len()
    }

    /// Re-tessellation d'une entité (aspect changé sans op).
    #[cfg_attr(not(feature = "audio"), allow(dead_code))]
    fn refresh_entity(&mut self, ed: &EditorController, id: EntityId) {
        if let Some(rid) = self.rid_of.get(&id).copied() {
            if self.rendered.remove(&rid).is_some() {
                self.renderer.remove_stroke(rid);
            }
        }
        if ed.note.state().live_entity(id).is_some() && !self.hidden_preview.contains(&id) {
            self.add_entity(ed, id);
        }
    }

    /// Maillage d'une entité en repère document.
    fn entity_mesh(&self, ed: &EditorController, id: EntityId) -> Option<(nb_ink::Layer, nb_ink::Rect, Mesh, Option<Mesh>)> {
        self.entity_mesh_revealed(ed, id, 1.0)
    }

    /// Idem, l'encre limitée à la fraction `reveal` de son chemin (relecture).
    fn entity_mesh_revealed(&self, ed: &EditorController, id: EntityId, reveal: f32) -> Option<(nb_ink::Layer, nb_ink::Rect, Mesh, Option<Mesh>)> {
        let e = ed.note.state().live_entity(id)?;
        let pl = e.placement.as_ref()?;
        let page = ed.pages.iter().find(|p| p.id == pl.page.value)?;
        let o = page.rect.min;
        match &e.body {
            EntityBody::Ink(ink) => {
                let mut placement = pl.clone();
                placement.origin.value = nb_model::values::Point::new(pl.origin.value.x + o.x, pl.origin.value.y + o.y);
                #[allow(unused_mut)]
                let mut props = ink_props(ink);
                #[cfg(feature = "audio")]
                if reveal < 0.999 {
                    if let Ok(el) = nb_model::path::decode(&props.path) {
                        props.path = nb_model::path::encode(&nb_audio::replay::partial_path(&el, reveal.max(0.0)));
                    }
                }
                #[cfg(not(feature = "audio"))]
                let _ = reveal;
                let d = decode_ink(&props, &placement, &self.c).ok()?;
                if d.custom.is_none() && d.fill.is_none() && d.strokes.len() == 1 {
                    let s = &d.strokes[0];
                    let m = nb_render::stroke_mesh(s, &self.c);
                    let lod = nb_render::stroke_mesh_lod(s, &self.c, 0.35);
                    Some((s.brush.layer(), m.bounds?, m.mesh, Some(lod)))
                } else {
                    let m = nb_render::decoded_ink_mesh(&d, &self.c);
                    let layer = d.strokes.first().map(|s| s.brush.layer()).unwrap_or(nb_ink::Layer::Ink);
                    Some((m.layer.unwrap_or(layer), m.bounds?, m.mesh, None))
                }
            }
            EntityBody::Shape(sh) => {
                let m = Affine::from_placement(nb_ink::vec2(pl.origin.value.x + o.x, pl.origin.value.y + o.y), pl.rotation.value, pl.scale.value.x, pl.scale.value.y);
                let st = ShapeStyle {
                    color: nb_ink::model::color_from_model(sh.color.value),
                    fill: sh.fill_color.value.map(nb_ink::model::color_from_model),
                    border: sh.border_width.value,
                    style: nb_ink::model::style_from_model(sh.style.value),
                    highlighter: sh.tool.value == nb_model::values::Tool::Highlighter,
                };
                let m = nb_render::shape_mesh(&sh.geometry.value, &m, &st, &self.c);
                Some((m.layer.unwrap_or(nb_ink::Layer::Ink), m.bounds?, m.mesh, None))
            }
            #[cfg(feature = "plot")]
            EntityBody::Graph(g) => crate::graph::mesh(g, pl, o, &self.c),
            _ => None,
        }
    }

    fn add_entity(&mut self, ed: &EditorController, id: EntityId) {
        if let Some(q) = crate::images::image_quad(ed, id) {
            self.ensure_image(q.hash);
            let b = nb_render::ImageBlock { image: crate::images::render_image_id(&q.hash), corners: q.corners, uv: q.uv };
            let rid = self.rid(id);
            self.image_blocks.insert(rid, b.bounds());
            self.renderer.set_image_block(rid, b);
            return;
        }
        let rs = self.replay.get(&id).copied();
        if rs.is_some_and(|(op, rev)| op <= 0.001 || rev <= 0.0) {
            return;
        }
        let m = match rs {
            Some((_, rev)) if rev < 0.999 => self.entity_mesh_revealed(ed, id, rev),
            _ => self.entity_mesh(ed, id),
        };
        if let Some((layer, bounds, mut mesh, mut lod)) = m {
            if mesh.is_empty() {
                return;
            }
            // Encre « future » atténuée : couleur ramenée vers le papier.
            if let Some((op, _)) = rs.filter(|(op, _)| *op < 0.999) {
                for v in &mut mesh.vertices {
                    for k in 0..3 {
                        v.color[k] = (v.color[k] as f32 * op + 255.0 * (1.0 - op)).round() as u8;
                    }
                }
                lod = None;
            }
            let rid = self.rid(id);
            self.renderer.add_stroke_lod(rid, layer, bounds, &mesh, lod.as_ref());
            self.rendered.insert(rid, bounds);
        }
    }

    /// Caméra du moteur (pixels physiques) d'après la vue de l'éditeur.
    pub fn camera(ed: &EditorController, size_px: (u32, u32), scale: f32) -> Camera {
        Camera { origin: ed.viewport.origin, zoom: ed.viewport.zoom * scale, size_px }
    }

    /// Couche en direct.
    pub fn live_scene(&mut self, ed: &EditorController, scale: f32, now_ms: f64) -> LiveScene {
        let mut live = LiveScene::default();
        let zoom = ed.viewport.zoom * scale;
        match ed.live_stroke() {
            Some((b, _)) => {
                let m = live_stroke_mesh(b, &mut self.live, &self.c);
                let blend = if b.brush().layer() == nb_ink::Layer::Highlight { Blend::Multiply } else { Blend::Over };
                live.push(m, blend, Space::Page);
            }
            None => self.live = LiveCache::default(),
        }
        let ov = ed.overlay();
        for id in &ov.erase_preview {
            if let Some((_, _, mut m, _)) = self.entity_mesh(ed, *id) {
                for v in &mut m.vertices {
                    v.opacity *= 0.3;
                }
                live.push(m, Blend::Over, Space::Page);
            }
        }
        if !ed.laser.is_empty() {
            let mut m = Mesh::default();
            let brush = ed.toolbox.slots.iter().find(|t| t.kind == crate::toolbox::ToolKind::Laser).and_then(|t| t.brush(&self.c, 0)).unwrap_or_else(|| nb_ink::Brush::laser(&self.c));
            nb_render::laser_mesh(&ed.laser, now_ms, &brush, &self.c, &mut m);
            live.push(m, Blend::Over, Space::Page);
        }
        let blue = Rgba8::rgb(0x1d, 0x85, 0x82);
        if let Some((c, r)) = ov.eraser {
            let mut m = Mesh::default();
            nb_render::ring_mesh(c, r, 1.2 / zoom * scale, Rgba8::rgba(60, 60, 70, 200), &mut m);
            live.push(m, Blend::Over, Space::Page);
        }
        if let Some(r) = &ov.ruler {
            live.push(nb_render::ruler_mesh(r, &self.c), Blend::Over, Space::Page);
        }
        if ov.lasso.len() > 1 {
            let mut m = Mesh::default();
            nb_render::polylines_mesh(std::slice::from_ref(&ov.lasso), 1.5 / zoom * scale, blue, true, &self.c, &mut m);
            live.push(m, Blend::Over, Space::Page);
        }
        let rect_line = |r: nb_ink::Rect| vec![r.min, nb_ink::vec2(r.max.x, r.min.y), r.max, nb_ink::vec2(r.min.x, r.max.y), r.min];
        if let Some(r) = ov.rubber_band {
            let mut m = Mesh::default();
            nb_render::polylines_mesh(&[rect_line(r)], 1.5 / zoom * scale, blue, true, &self.c, &mut m);
            live.push(m, Blend::Over, Space::Page);
        }
        if let Some(b) = ov.selection {
            live.push(nb_render::selection_mesh(&b, zoom, &self.c), Blend::Over, Space::Page);
        }
        // Texte : occurrences de la recherche, sélection (multiplication : le texte reste lisible)
        // et curseur.
        if !ov.find_matches.is_empty() || !ov.text_selection.is_empty() {
            let mut m = Mesh::default();
            for (r, cur) in &ov.find_matches {
                m.push_rect(*r, if *cur { Rgba8::rgb(0xff, 0xb3, 0x47) } else { Rgba8::rgb(0xff, 0xe8, 0x8a) });
            }
            for r in &ov.text_selection {
                m.push_rect(*r, Rgba8::rgb(0xb6, 0xe0, 0xdd));
            }
            live.push(m, Blend::Multiply, Space::Page);
        }
        if let Some(c) = ov.text_caret {
            let mut m = Mesh::default();
            let w = (1.6 / zoom * scale).max(c.width());
            m.push_rect(nb_ink::Rect::new(c.min.x, c.min.y, c.min.x + w, c.max.y), blue);
            live.push(m, Blend::Over, Space::Page);
        }
        if let Some((g, origin, color, width)) = &ov.shape_preview {
            let st = ShapeStyle { color: color.to_ink(), fill: None, border: *width, style: nb_ink::StrokeStyle::FixedWidth, highlighter: false };
            let m = nb_render::shape_mesh(g, &Affine::translate(*origin), &st, &self.c);
            live.push(m.mesh, Blend::Over, Space::Page);
        }
        if let Some(c) = &ov.crop {
            // Hors de la zone gardée : voile sombre (quatre trapèzes entre les deux cadres).
            let mut dim = Mesh::default();
            let col = [20u8, 22, 26, 140];
            for i in 0..4 {
                let j = (i + 1) % 4;
                let base = dim.vertices.len() as u32;
                for q in [c.full[i], c.full[j], c.visible[j], c.visible[i]] {
                    dim.vertices.push(nb_render::Vertex { pos: [q.x, q.y], z: 0.0, color: col, opacity: 1.0, kind: nb_render::mesh::kind::SOLID });
                }
                dim.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
            live.push(dim, Blend::Over, Space::Page);
            let mut border = Mesh::default();
            let mut ring: Vec<Vec2> = c.visible.to_vec();
            ring.push(c.visible[0]);
            nb_render::polylines_mesh(&[ring], 1.5 / zoom * scale, blue, false, &self.c, &mut border);
            live.push(border, Blend::Over, Space::Page);
            let (outer, inner) = (6.0 / zoom * scale, 4.5 / zoom * scale);
            let mut hb = Mesh::default();
            for h in c.handles {
                hb.push_rect(nb_ink::Rect::new(h.x - outer, h.y - outer, h.x + outer, h.y + outer), blue);
            }
            live.push(hb, Blend::Over, Space::Page);
            let mut hw = Mesh::default();
            for h in c.handles {
                hw.push_rect(nb_ink::Rect::new(h.x - inner, h.y - inner, h.x + inner, h.y + inner), Rgba8::rgb(255, 255, 255));
            }
            live.push(hw, Blend::Over, Space::Page);
        }
        if let Some(f) = ov.zoom_frame {
            let mut m = Mesh::default();
            nb_render::polylines_mesh(&[rect_line(f)], 1.5 / zoom * scale, blue, false, &self.c, &mut m);
            live.push(m, Blend::Over, Space::Page);
        }
        live
    }

    /// Rend une image dans `target` (taille en pixels physiques ; `scale` = facteur d'échelle).
    pub fn render(&mut self, target: &wgpu::TextureView, size_px: (u32, u32), scale: f32, ed: &EditorController, now_ms: f64) -> FrameStats {
        self.sync(ed);
        let cam = Self::camera(ed, size_px, scale);
        let live = self.live_scene(ed, scale, now_ms);
        let st = self.renderer.render(target, &cam, &live, now_ms as f32);
        // Vue Zoom : contenu du cadre agrandi dans le panneau du bas, avec le trait en cours.
        if let (Some(z), Some(panel)) = (ed.zoom_view, ed.zoom_panel()) {
            let panel = [panel.x * scale, panel.y * scale, panel.w * scale, panel.h * scale];
            let zc = Camera { origin: z.frame.min, zoom: panel[2] / z.frame.width(), size_px };
            let mut inset = LiveScene::default();
            let mut bg = Mesh::default();
            bg.push_rect(nb_ink::Rect::new(panel[0] - 4.0 * scale, panel[1] - 4.0 * scale, panel[0] + panel[2] + 4.0 * scale, panel[1] + panel[3] + 4.0 * scale), Rgba8::rgb(0x1d, 0x85, 0x82));
            let mut frame_live = LiveScene::default();
            frame_live.push(bg, Blend::Over, Space::Screen);
            self.renderer.render_view(target, size_px, &cam, None, &frame_live, now_ms as f32, false);
            if let Some((b, _)) = ed.live_stroke() {
                inset.push(live_stroke_mesh(b, &mut LiveCache::default(), &self.c), Blend::Over, Space::Page);
            }
            self.renderer.render_view(target, size_px, &zc, Some(panel), &inset, now_ms as f32, false);
        }
        self.last_stats = st;
        st
    }

    /// Tuiles encore à rendre (la coquille redessine tant qu'il en reste).
    pub fn pending(&self, ed: &EditorController, size_px: (u32, u32), scale: f32) -> bool {
        self.renderer.pending_tiles(&Self::camera(ed, size_px, scale)) > 0
    }

    /// Rectangle (pt de document) d'une vignette.
    fn thumbnail_rect(&self, ed: &EditorController, area: ThumbnailArea) -> Option<nb_ink::Rect> {
        match area {
            ThumbnailArea::Region(r) => (!r.is_empty() && r.width() > 0.5 && r.height() > 0.5).then_some(r),
            ThumbnailArea::Page(i) if ed.layout != Layout::Whiteboard => ed.pages.get(i).map(|p| p.rect),
            _ if ed.layout == Layout::Whiteboard => {
                // Tableau blanc : cadrer le contenu (la « page » couvre tout le plan), aux
                // proportions d'une page (largeur / hauteur ≈ 0,77).
                let mut r = nb_ink::Rect::EMPTY;
                for b in self.rendered.values().chain(self.image_blocks.values()) {
                    r = r.union(b);
                }
                let page = if r.is_empty() { nb_ink::Rect::new(-306.0, 0.0, 306.0, 792.0) } else { r.inflate(24.0) };
                let (cx, cy) = ((page.min.x + page.max.x) * 0.5, (page.min.y + page.max.y) * 0.5);
                let w = page.width().max(page.height() * 0.77);
                let h = w / 0.77;
                Some(nb_ink::Rect::new(cx - w * 0.5, cy - h * 0.5, cx + w * 0.5, cy + h * 0.5))
            }
            _ => ed.pages.first().map(|p| p.rect),
        }
    }

    /// Lance une vignette (plus petit côté `min_side` px) : rendu hors écran puis copie
    /// asynchrone. Renvoie `None` si des tuiles (fonds PDF) ne sont pas encore prêtes et que
    /// `force` est faux : les demandes sont parties, rappeler plus tard.
    pub fn begin_thumbnail(&mut self, ed: &EditorController, area: ThumbnailArea, min_side: u32, force: bool) -> Option<Readback> {
        self.sync(ed);
        let rect = self.thumbnail_rect(ed, area)?;
        // Côté le plus long borné (limite des textures : 8 192 px).
        let long = rect.width().max(rect.height()) / rect.width().min(rect.height()).max(1.0);
        let min_side = min_side.min((8192.0 / long.max(1.0)) as u32).max(1);
        let cam = nb_render::offscreen::thumbnail_camera(rect, min_side);
        let (w, h) = cam.size_px;
        if w == 0 || h == 0 {
            return None;
        }
        let device = self.renderer.device().clone();
        let queue = self.renderer.queue().clone();
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("nb-app vignette"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.renderer.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let budget = self.renderer.opts.tile_budget;
        self.renderer.opts.tile_budget = usize::MAX;
        self.renderer.render(&view, &cam, &LiveScene::default(), 0.0);
        self.renderer.opts.tile_budget = budget;
        if !force && self.renderer.pending_tiles(&cam) > 0 {
            return None;
        }
        let padded_row = (w * 4).div_ceil(256) * 256;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("nb-app relecture"),
            size: padded_row as u64 * h as u64,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut enc = device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded_row), rows_per_image: Some(h) } },
            wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        );
        queue.submit(Some(enc.finish()));
        let state = Arc::new(AtomicU8::new(0));
        let st = state.clone();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| st.store(if r.is_ok() { 1 } else { 2 }, Ordering::Release));
        let bgra = matches!(self.renderer.format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        Some(Readback { buffer, size: (w, h), padded_row, bgra, state })
    }

    /// Pipette : relit un pixel (`x`, `y` en pixels physiques) d'une texture rendue par ce
    /// canevas (cible `COPY_SRC`, format RGBA ou BGRA 8 bits). Relecture asynchrone comme les
    /// vignettes ; `Readback::try_take` donne 4 octets RGBA.
    pub fn begin_pixel_readback(&self, texture: &wgpu::Texture, x: u32, y: u32) -> Option<Readback> {
        let size = texture.size();
        if x >= size.width || y >= size.height {
            return None;
        }
        let device = self.renderer.device().clone();
        let queue = self.renderer.queue().clone();
        let padded_row = 256;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor { label: Some("nb-app pipette"), size: 256, usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let mut enc = device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(padded_row), rows_per_image: Some(1) } },
            wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        );
        queue.submit(Some(enc.finish()));
        let state = Arc::new(AtomicU8::new(0));
        let st = state.clone();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| st.store(if r.is_ok() { 1 } else { 2 }, Ordering::Release));
        let bgra = matches!(texture.format(), wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        Some(Readback { buffer, size: (1, 1), padded_row, bgra, state })
    }

    /// Vignette PNG, en attendant les fonds PDF (au plus ~1 s) puis la copie (natif).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn thumbnail_area_png(&mut self, ed: &EditorController, area: ThumbnailArea, min_side: u32) -> Option<Vec<u8>> {
        let mut rb = None;
        for attempt in 0..50 {
            rb = self.begin_thumbnail(ed, area, min_side, attempt == 49);
            if rb.is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let rb = rb?;
        let device = self.renderer.device().clone();
        let size = rb.size();
        let rgba = rb.wait(&device)?;
        nb_render::offscreen::encode_png(size.0, size.1, &rgba).ok()
    }

    /// Vignette PNG de la note (plus petit côté 432 px), rendue hors écran sur le même
    /// périphérique (natif ; sur le Web, [`CanvasView::begin_thumbnail`] puis
    /// [`Readback::try_take`]).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn thumbnail_png(&mut self, ed: &EditorController) -> Option<Vec<u8>> {
        self.thumbnail_area_png(ed, ThumbnailArea::Note, 432)
    }
}

fn live_stroke_mesh(b: &StrokeBuilder, cache: &mut LiveCache, c: &InkConstants) -> Mesh {
    let brush = b.brush();
    let mut m = Mesh::default();
    let chunked = matches!(brush.style, nb_ink::StrokeStyle::VariableWidth | nb_ink::StrokeStyle::FixedWidth);
    if !chunked {
        nb_render::points_mesh(&b.preview_points(), brush, c, &mut m);
        return m;
    }
    let pts = b.points();
    if b.is_straightened() != cache.straightened || cache.upto >= pts.len() && cache.upto > 0 {
        *cache = LiveCache { straightened: b.is_straightened(), ..Default::default() };
    }
    while pts.len() > cache.upto + LIVE_CHUNK + LIVE_TAIL {
        let end = cache.upto + LIVE_CHUNK;
        nb_render::points_mesh(&pts[cache.upto..=end], brush, c, &mut cache.frozen);
        cache.upto = end;
    }
    m.append(&cache.frozen);
    let mut tail: Vec<nb_ink::StrokePoint> = pts[cache.upto..].to_vec();
    tail.extend_from_slice(b.predicted());
    nb_render::points_mesh(&tail, brush, c, &mut m);
    let _ = Vec2::ZERO;
    m
}
