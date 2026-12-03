//! Images : détection du type et des dimensions sans décodage complet.

use dowze_note_core::{Asset, ImageEl, Rect};

pub fn mime_of(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(&[0x89, b'P', b'N', b'G']) {
        Some("image/png")
    } else if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if b.starts_with(b"GIF8") {
        Some("image/gif")
    } else if b.len() > 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

/// Dimensions en pixels (PNG, JPEG, GIF, WebP VP8/VP8L/VP8X).
pub fn dimensions(b: &[u8]) -> Option<(u32, u32)> {
    match mime_of(b)? {
        "image/png" if b.len() >= 24 => Some((
            u32::from_be_bytes([b[16], b[17], b[18], b[19]]),
            u32::from_be_bytes([b[20], b[21], b[22], b[23]]),
        )),
        "image/gif" if b.len() >= 10 => Some((u16::from_le_bytes([b[6], b[7]]) as u32, u16::from_le_bytes([b[8], b[9]]) as u32)),
        "image/jpeg" => {
            let mut i = 2;
            while i + 9 < b.len() {
                if b[i] != 0xFF {
                    i += 1;
                    continue;
                }
                let m = b[i + 1];
                let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
                if (0xC0..=0xCF).contains(&m) && m != 0xC4 && m != 0xC8 && m != 0xCC {
                    let h = u16::from_be_bytes([b[i + 5], b[i + 6]]) as u32;
                    let w = u16::from_be_bytes([b[i + 7], b[i + 8]]) as u32;
                    return Some((w, h));
                }
                i += 2 + len;
            }
            None
        }
        "image/webp" if b.len() >= 30 => match &b[12..16] {
            b"VP8X" => Some((
                1 + (b[24] as u32 | (b[25] as u32) << 8 | (b[26] as u32) << 16),
                1 + (b[27] as u32 | (b[28] as u32) << 8 | (b[29] as u32) << 16),
            )),
            b"VP8L" => {
                let v = u32::from_le_bytes([b[21], b[22], b[23], b[24]]);
                Some(((v & 0x3FFF) + 1, ((v >> 14) & 0x3FFF) + 1))
            }
            b"VP8 " => Some((
                (u16::from_le_bytes([b[26], b[27]]) & 0x3FFF) as u32,
                (u16::from_le_bytes([b[28], b[29]]) & 0x3FFF) as u32,
            )),
            _ => None,
        },
        _ => None,
    }
}

/// Crée un asset et un élément image centré dans une zone de `max_w` points.
pub fn image_element(name: &str, bytes: &[u8], x: f32, y: f32, max_w: f32) -> Option<(Asset, ImageEl)> {
    let mime = mime_of(bytes)?;
    let (pw, ph) = dimensions(bytes).unwrap_or((400, 300));
    let mut asset = Asset::from_bytes(mime, name, bytes);
    asset.width = pw;
    asset.height = ph;
    let w = (pw as f32 * 0.75).min(max_w).max(16.0);
    let h = w * ph as f32 / pw.max(1) as f32;
    let el = ImageEl { id: dowze_note_core::new_id(), rect: Rect::new(x, y, w, h), asset: asset.id.clone(), rotation: 0.0, created: 0, crop: None };
    Some((asset, el))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn png_dims() {
        let mut b = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
        b.extend_from_slice(&640u32.to_be_bytes());
        b.extend_from_slice(&480u32.to_be_bytes());
        assert_eq!(dimensions(&b), Some((640, 480)));
    }
}
