//! Blocs image : décodage des images insérées (PNG, JPEG, GIF, WebP) et insertion dans la note.
//!
//! Le canevas (`canvas`) dessine les blocs image avec `nb-render` (recadrage, miroirs, rotation
//! et échelle du placement) ; l'export PDF les reprend tels quels (`nb-pdf`).

use nb_ink::Vec2;
use nb_model::ids::{AssetHash, EntityId};
use nb_model::entities::BlockProps;
use nb_model::values::{AssetMeta, BlockKind, ImageAsset, Point, Size};

use crate::store::LibraryStore;
use crate::EditorController;

/// Plus grand côté gardé en mémoire GPU pour une image (px).
pub const MAX_TEXTURE_SIDE: u32 = 2048;
/// Plus grand côté d'une image insérée sur la page (pt), avant ajustement à la page.
pub const MAX_INSERT_SIDE: f32 = 360.0;

/// Image décodée, RGBA 8 bits non prémultiplié.
#[derive(Clone, Debug)]
pub struct DecodedImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    /// Taille d'origine (avant réduction).
    pub source_size: (u32, u32),
}

/// Type MIME reconnu à la signature (ou `None`).
pub fn sniff_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG") {
        Some("image/png")
    } else if bytes.starts_with(&[0xFF, 0xD8]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF8") {
        Some("image/gif")
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

/// Dimensions en pixels sans décoder toute l'image.
pub fn dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?.into_dimensions().ok()
}

/// Décode une image et la réduit à `max_side` px au plus.
pub fn decode(bytes: &[u8], max_side: u32) -> Option<DecodedImage> {
    let img = image::load_from_memory(bytes).ok()?;
    let source_size = (img.width(), img.height());
    let img = if img.width().max(img.height()) > max_side { img.resize(max_side, max_side, image::imageops::FilterType::Triangle) } else { img };
    let rgba = img.to_rgba8();
    Some(DecodedImage { width: rgba.width(), height: rgba.height(), pixels: rgba.into_raw(), source_size })
}

/// Encode des pixels RGBA en PNG.
pub fn encode_png(w: u32, h: u32, rgba: &[u8]) -> Option<Vec<u8>> {
    let img = image::RgbaImage::from_raw(w, h, rgba.to_vec())?;
    let mut out = Vec::new();
    image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).ok()?;
    Some(out)
}

/// Identifiant d'image pour le moteur de rendu (dérivé du SHA-512).
pub fn render_image_id(hash: &AssetHash) -> u64 {
    hash.0[0] ^ hash.0[1].rotate_left(17)
}

/// Géométrie d'un bloc image dans le document : quatre coins (haut-gauche, haut-droit,
/// bas-droit, bas-gauche, pt) et coordonnées de texture (recadrage en pixels de l'image, miroirs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageQuad {
    pub hash: AssetHash,
    pub corners: [Vec2; 4],
    pub uv: [Vec2; 4],
}

/// Quad d'un bloc image (`None` si l'entité n'est pas un bloc image placé sur une page connue).
pub fn image_quad(ed: &EditorController, id: EntityId) -> Option<ImageQuad> {
    let e = ed.note.state().live_entity(id)?;
    let nb_model::entities::EntityBody::Block(b) = &e.body else { return None };
    let st = &b.state;
    if st.kind.value != BlockKind::Image {
        return None;
    }
    let img = st.image.value.as_ref()?;
    let pl = e.placement.as_ref()?;
    let page = ed.pages.iter().find(|p| p.id == pl.page.value)?;
    let o = page.rect.min;
    let size = st.size.value;
    let m = nb_ink::Affine::from_placement(nb_ink::vec2(pl.origin.value.x + o.x, pl.origin.value.y + o.y), pl.rotation.value, pl.scale.value.x, pl.scale.value.y);
    let (w, h) = (size.width, size.height);
    let corners = [nb_ink::vec2(0.0, 0.0), nb_ink::vec2(w, 0.0), nb_ink::vec2(w, h), nb_ink::vec2(0.0, h)].map(|p| m.apply(p));
    // Recadrage : rectangle en pixels de l'image (taille intrinsèque), comme l'export PDF.
    let (iw, ih) = (img.pixel_size.width.max(1.0), img.pixel_size.height.max(1.0));
    let (u0, v0, u1, v1) = match st.crop.value {
        Some(c) if c.size.width > 0.0 && c.size.height > 0.0 => (c.origin.x / iw, c.origin.y / ih, (c.origin.x + c.size.width) / iw, (c.origin.y + c.size.height) / ih),
        _ => (0.0, 0.0, 1.0, 1.0),
    };
    let (u0, u1) = if st.flip_horizontal.value { (u1, u0) } else { (u0, u1) };
    let (v0, v1) = if st.flip_vertical.value { (v1, v0) } else { (v0, v1) };
    let uv = [nb_ink::vec2(u0, v0), nb_ink::vec2(u1, v0), nb_ink::vec2(u1, v1), nb_ink::vec2(u0, v1)];
    Some(ImageQuad { hash: img.meta.hash, corners, uv })
}

/// Insère une image (octets PNG/JPEG/GIF/WebP) au centre de la vue, sur la page visible :
/// l'asset est enregistré, le bloc créé (une étape d'annulation). Renvoie l'entité.
pub fn insert_image(ed: &mut EditorController, store: &dyn LibraryStore, bytes: &[u8], file_name: &str) -> Result<EntityId, String> {
    insert_image_at(ed, store, bytes, file_name, None, MAX_INSERT_SIDE)
}

/// Comme [`insert_image`], centrée sur `at` (pt de document : point de dépôt d'un glisser-déposer)
/// et de plus grand côté `max_side` (pt).
pub fn insert_image_at(ed: &mut EditorController, store: &dyn LibraryStore, bytes: &[u8], file_name: &str, at: Option<Vec2>, max_side: f32) -> Result<EntityId, String> {
    let mime = sniff_mime(bytes).ok_or_else(|| crate::i18n::t("import-image-format"))?;
    let (pw, ph) = dimensions(bytes).ok_or_else(|| crate::i18n::t("editor-image-unreadable"))?;
    let hash = store.put_asset(bytes, mime).map_err(|e| e.to_string())?;
    let v = ed.viewport.visible();
    let center = at.unwrap_or(nb_ink::vec2((v.min.x + v.max.x) * 0.5, (v.min.y + v.max.y) * 0.5));
    ed.ensure_page();
    let i = ed.page_at_doc(center);
    let page = ed.pages[i].clone();
    let pr = page.rect;
    // Taille : au plus MAX_INSERT_SIDE, et au plus 80 % de la page, proportions gardées.
    let (iw, ih) = (pw.max(1) as f32, ph.max(1) as f32);
    let limit = max_side.min(pr.width() * 0.8).min(pr.height() * 0.8);
    let s = (limit / iw).min(limit / ih).min(1.0);
    let (w, h) = (iw * s, ih * s);
    let cx = center.x.clamp(pr.min.x + w * 0.5, (pr.max.x - w * 0.5).max(pr.min.x + w * 0.5));
    let cy = center.y.clamp(pr.min.y + h * 0.5, (pr.max.y - h * 0.5).max(pr.min.y + h * 0.5));
    let origin = Point::new(cx - w * 0.5 - pr.min.x, cy - h * 0.5 - pr.min.y);
    let asset = ImageAsset { meta: AssetMeta { hash, file_name: file_name.to_string(), mime_type: mime.to_string(), file_size: bytes.len() as u64 }, pixel_size: Size::new(iw, ih) };
    ed.close_group();
    let id = ed.note.create_block(page.id, origin, BlockProps { kind: BlockKind::Image, size: Size::new(w, h), image: Some(asset), ..Default::default() }, None);
    ed.bump();
    Ok(id)
}

/// Images déposées ou importées → nouvelle note, une page par image (image centrée, proportions
/// gardées ; `nb_pdf::import::images_to_pages`). Titre : nom du premier fichier. Renvoie
/// l'identifiant de la note.
#[cfg(feature = "pdf")]
pub fn import_images_as_note<S: LibraryStore + crate::store::NoteStore>(lib: &mut crate::LibraryController<S>, files: &[(Vec<u8>, String)]) -> Result<crate::types::Id, String> {
    use nb_model::note::{Note, NoteHeader};
    let mut assets = Vec::new();
    for (bytes, name) in files {
        let mime = sniff_mime(bytes).ok_or_else(|| crate::i18n::t_args("import-image-format-named", &[("name", name.into())]))?;
        let (w, h) = dimensions(bytes).ok_or_else(|| crate::i18n::t_args("import-image-unreadable-named", &[("name", name.into())]))?;
        let hash = lib.store.put_asset(bytes, mime).map_err(|e| e.to_string())?;
        assets.push(ImageAsset { meta: AssetMeta { hash, file_name: name.clone(), mime_type: mime.into(), file_size: bytes.len() as u64 }, pixel_size: Size::new(w as f32, h as f32) });
    }
    if assets.is_empty() {
        return Err(crate::i18n::t("export-no-image"));
    }
    let id = crate::types::new_uuid();
    let now = crate::now_ms();
    let mut note = Note::new(NoteHeader { note_id: id, created_at: now, ..Default::default() }, nb_model::ids::SiteId(0));
    note.set_time(now);
    let stem = std::path::Path::new(&files[0].1).file_stem().and_then(|s| s.to_str()).unwrap_or("Images").to_string();
    note.commit(nb_model::op::Payload::SetMetadata(Box::new(nb_model::entities::MetadataPatch { title: Some(stem.clone()), ..Default::default() })));
    nb_pdf::import::images_to_pages(&mut note, None, &assets, &nb_pdf::import::ImagePagesOptions::default());
    let ops: Vec<_> = note.log().iter().cloned().collect();
    lib.store.append_ops(id, ops).map_err(|e| e.to_string())?;
    let mut summary = nb_store::NoteSummary::new(id, lib.workspace, stem, now);
    summary.page_count = note.state().page_count() as u32;
    summary.last_opened = Some(now);
    lib.add_imported(summary).map_err(|e| e.to_string())?;
    Ok(crate::types::id_of(id))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// PNG 4 × 2 (rouge à gauche, bleu à droite) fabriqué par le crate `image`.
    pub(crate) fn tiny_png() -> Vec<u8> {
        let mut img = image::RgbaImage::new(4, 2);
        for (x, _, p) in img.enumerate_pixels_mut() {
            *p = if x < 2 { image::Rgba([255, 0, 0, 255]) } else { image::Rgba([0, 0, 255, 255]) };
        }
        let mut out = Vec::new();
        image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
        out
    }

    #[test]
    fn insert_and_quad_with_crop_and_flip() {
        let srv = crate::store::memory_server();
        let client = srv.client();
        let mut ed = EditorController::blank(nb_model::ids::SiteId(5));
        ed.resize(800.0, 1000.0);
        let png = tiny_png();
        assert_eq!(sniff_mime(&png), Some("image/png"));
        assert_eq!(dimensions(&png), Some((4, 2)));
        let d = decode(&png, 2).unwrap();
        assert_eq!((d.width, d.height, d.source_size), (2, 1, (4, 2)));
        let id = insert_image(&mut ed, &client, &png, "essai.png").unwrap();
        let q = image_quad(&ed, id).unwrap();
        assert!(client.asset(&q.hash).unwrap().is_some());
        // Proportions 2:1 gardées.
        let w = q.corners[1].x - q.corners[0].x;
        let h = q.corners[3].y - q.corners[0].y;
        assert!((w / h - 2.0).abs() < 1e-3, "{w} × {h}");
        assert_eq!(q.uv[0], nb_ink::vec2(0.0, 0.0));
        // Recadrage sur la moitié droite, miroir horizontal.
        let p = nb_model::entities::BlockPatch { crop: Some(Some(nb_model::values::Rect { origin: Point::new(2.0, 0.0), size: Size::new(2.0, 2.0) })), flip_horizontal: Some(true), ..Default::default() };
        ed.note.commit(nb_model::op::Payload::ModifyBlocks { blocks: vec![id], placement: Box::default(), patch: Box::new(p) });
        let q = image_quad(&ed, id).unwrap();
        assert_eq!(q.uv[0], nb_ink::vec2(1.0, 0.0));
        assert_eq!(q.uv[1], nb_ink::vec2(0.5, 0.0));
        // Annuler deux fois retire le bloc.
        ed.undo();
        ed.undo();
        assert!(image_quad(&ed, id).is_none());
    }

    #[cfg(feature = "pdf")]
    #[test]
    fn dropped_images_become_a_note_with_one_page_each() {
        let srv = crate::store::memory_server();
        let mut lib = crate::LibraryController::new(srv.client()).unwrap();
        let png = tiny_png();
        let id = import_images_as_note(&mut lib, &[(png.clone(), "tableau.png".into()), (png, "suite.png".into())]).unwrap();
        let card = lib.view().notes.into_iter().find(|n| n.id == id).unwrap();
        assert_eq!(card.title, "tableau");
        assert_eq!(card.page_count, 2);
        let note = crate::store::NoteStore::open_note(&lib.store, crate::types::uuid_of(&id).unwrap(), nb_model::ids::SiteId(4)).unwrap();
        let blocks = note.state().live_entities().filter(|e| matches!(e.body, nb_model::entities::EntityBody::Block(_))).count();
        assert_eq!(blocks, 2);
        assert!(import_images_as_note(&mut lib, &[(b"pas une image".to_vec(), "x.txt".into())]).is_err());
    }
}
