//! Import d'images en pages : une page par image, image centrée dans les marges et réduite pour
//! tenir dans la page (jamais agrandie). Les octets vont dans le magasin d'assets (`nb-store`).
//!
//! Formats reconnus par leur en-tête, sans décodage : PNG, JPEG, GIF, WebP, BMP. HEIC est refusé
//! ici (décodage par la plateforme, puis réimport en JPEG).

use nb_model::entities::{BlockProps, PageProps};
use nb_model::ids::{EntityId, PageId};
use nb_model::note::Note;
use nb_model::values::{AssetMeta, BlockKind, ImageAsset, Point, Size};
use nb_store::{Store, StoreError};

/// Format et taille en pixels d'une image d'après son en-tête.
pub fn sniff(bytes: &[u8]) -> Option<(&'static str, u32, u32)> {
    let be16 = |i: usize| bytes.get(i..i + 2).map(|b| u16::from_be_bytes([b[0], b[1]]) as u32);
    let le16 = |i: usize| bytes.get(i..i + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as u32);
    let be32 = |i: usize| bytes.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let le24 = |i: usize| bytes.get(i..i + 3).map(|b| b[0] as u32 | (b[1] as u32) << 8 | (b[2] as u32) << 16);
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(("image/png", be32(16)?, be32(20)?));
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some(("image/gif", le16(6)?, le16(8)?));
    }
    if bytes.starts_with(b"BM") {
        let w = bytes.get(18..22).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))?;
        let h = bytes.get(22..26).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]))?;
        return Some(("image/bmp", w.unsigned_abs(), h.unsigned_abs()));
    }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        return match bytes.get(12..16)? {
            b"VP8 " => Some(("image/webp", le16(26)? & 0x3fff, le16(28)? & 0x3fff)),
            b"VP8L" => {
                let b = bytes.get(21..25)?;
                let v = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
                Some(("image/webp", (v & 0x3fff) + 1, ((v >> 14) & 0x3fff) + 1))
            }
            b"VP8X" => Some(("image/webp", le24(24)? + 1, le24(27)? + 1)),
            _ => None,
        };
    }
    if bytes.starts_with(&[0xff, 0xd8]) {
        let mut i = 2;
        while i + 4 <= bytes.len() {
            if bytes[i] != 0xff {
                i += 1;
                continue;
            }
            let marker = bytes[i + 1];
            if marker == 0xff {
                i += 1;
                continue;
            }
            if matches!(marker, 0xd0..=0xd9 | 0x01) {
                i += 2;
                continue;
            }
            let len = be16(i + 2)? as usize;
            // SOF0..SOF15 sauf DHT (C4), JPG (C8), DAC (CC).
            if matches!(marker, 0xc0..=0xcf) && !matches!(marker, 0xc4 | 0xc8 | 0xcc) {
                return Some(("image/jpeg", be16(i + 7)?, be16(i + 5)?));
            }
            i += 2 + len;
        }
    }
    None
}

/// Erreur d'import d'image.
#[derive(Debug)]
pub enum ImageImportError {
    /// Format non reconnu (nom du fichier).
    Unsupported(String),
    /// Stockage.
    Store(StoreError),
}

impl core::fmt::Display for ImageImportError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ImageImportError::Unsupported(n) => write!(f, "format d'image non reconnu : {n}"),
            ImageImportError::Store(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ImageImportError {}

/// Rectangle de l'image dans la page : dans les marges, centrée, échelle ≤ 1 (1 pixel = 1 point).
pub fn fit(page: Size, margins: nb_model::values::Margins, px: Size) -> (Point, Size) {
    let aw = (page.width - margins.left - margins.right).max(1.0);
    let ah = (page.height - margins.top - margins.bottom).max(1.0);
    let k = (aw / px.width.max(1.0)).min(ah / px.height.max(1.0)).min(1.0);
    let size = Size::new(px.width * k, px.height * k);
    (Point::new(margins.left + (aw - size.width) / 2.0, margins.top + (ah - size.height) / 2.0), size)
}

/// Importe des images : une page par image après la page de rang `after` (`None` = à la fin),
/// en une étape d'annulation par image. Renvoie (page, bloc image) pour chacune.
pub fn import_images(
    note: &mut Note,
    store: &mut dyn Store,
    files: &[(String, Vec<u8>)],
    after: Option<usize>,
) -> Result<Vec<(PageId, EntityId)>, ImageImportError> {
    // Tout vérifier d'abord : pas d'import partiel sur un fichier refusé.
    let mut sniffed = Vec::with_capacity(files.len());
    for (name, bytes) in files {
        sniffed.push(sniff(bytes).ok_or_else(|| ImageImportError::Unsupported(name.clone()))?);
    }
    let mut out = Vec::new();
    let mut at = after.or_else(|| note.state().page_count().checked_sub(1));
    for ((name, bytes), (mime, w, h)) in files.iter().zip(sniffed) {
        let hash = store.put_asset(bytes, mime).map_err(ImageImportError::Store)?;
        let background = note.state().metadata.page_background.value.clone();
        let (origin, size) = fit(background.size, background.margins, Size::new(w as f32, h as f32));
        note.undo_manager().begin_group();
        let page = note.add_pages(at, 1, PageProps { background, bookmarked: false });
        let asset = ImageAsset {
            meta: AssetMeta { hash, file_name: name.clone(), mime_type: mime.into(), file_size: bytes.len() as u64 },
            pixel_size: Size::new(w as f32, h as f32),
        };
        let block = note.create_block(page, origin, BlockProps { kind: BlockKind::Image, size, image: Some(asset), ..Default::default() }, None);
        note.undo_manager().end_group();
        out.push((page, block));
        at = Some(at.map_or(0, |i| i + 1));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sniffs_headers() {
        let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        png.extend(640u32.to_be_bytes());
        png.extend(480u32.to_be_bytes());
        assert_eq!(sniff(&png), Some(("image/png", 640, 480)));
        let gif = [b"GIF89a".as_slice(), &[0x20, 0x03, 0x58, 0x02]].concat();
        assert_eq!(sniff(&gif), Some(("image/gif", 800, 600)));
        // JPEG : APP0 puis SOF0 (hauteur 100, largeur 200).
        let jpg = [0xff, 0xd8, 0xff, 0xe0, 0x00, 0x04, 0, 0, 0xff, 0xc0, 0x00, 0x11, 0x08, 0x00, 0x64, 0x00, 0xc8, 0x03];
        assert_eq!(sniff(&jpg), Some(("image/jpeg", 200, 100)));
        let mut webp = b"RIFF\0\0\0\0WEBPVP8X".to_vec();
        webp.extend([0u8; 8]);
        webp.extend([0x3f, 0x01, 0x00, 0xef, 0x00, 0x00]); // 320 x 240
        assert_eq!(sniff(&webp), Some(("image/webp", 320, 240)));
        assert_eq!(sniff(b"nope"), None);
    }

    #[test]
    fn fits_inside_margins() {
        let m = nb_model::values::Margins { left: 36.0, right: 36.0, top: 36.0, bottom: 36.0 };
        let (o, s) = fit(Size::new(612.0, 792.0), m, Size::new(5400.0, 3600.0));
        assert!((s.width - 540.0).abs() < 1e-3 && (s.height - 360.0).abs() < 1e-3);
        assert!((o.x - 36.0).abs() < 1e-3 && (o.y - 216.0).abs() < 1e-3);
        let (_, small) = fit(Size::new(612.0, 792.0), m, Size::new(100.0, 50.0));
        assert_eq!(small, Size::new(100.0, 50.0));
    }
}
