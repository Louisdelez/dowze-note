//! Moteurs de rendu PDF derrière un trait commun.
//!
//! | Moteur | Cibles | Rôle |
//! |---|---|---|
//! | [`pdfium::PdfiumBackend`] (fonction `pdfium`) | macOS, Windows, Linux, Android, iOS | rendu et texte de référence (moteur de Chromium), bibliothèque dynamique chargée à l'exécution |
//! | [`hayro::HayroBackend`] | partout, dont `wasm32` | 100 % Rust ; secours quand pdfium manque |
//!
//! La **structure** (plan, liens, champs de formulaire) est lue par le même code pour les deux
//! moteurs ([`crate::structure`], sur `hayro-syntax`) : résultats identiques sur toutes les
//! plateformes.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::geom::{quarter_turn, Affine, RectF};
use crate::structure::{FormField, Link, OutlineItem};
use crate::text::TextPage;
use crate::PdfError;

pub mod cache;
pub mod hayro;
#[cfg(all(feature = "pdfium", not(target_arch = "wasm32")))]
pub mod pdfium;

/// Géométrie d'une page PDF.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageInfo {
    /// MediaBox, espace utilisateur PDF (y vers le haut).
    pub media_box: RectF,
    /// CropBox intersectée avec la MediaBox, espace utilisateur.
    pub crop_box: RectF,
    /// `/Rotate` normalisé : 0, 90, 180 ou 270 (sens horaire).
    pub rotate: u16,
}

impl PageInfo {
    /// Taille de la page rendue (CropBox, `/Rotate` compris), en points.
    pub fn rendered_size(&self) -> (f32, f32) {
        let (w, h) = (self.crop_box.width().max(1.0), self.crop_box.height().max(1.0));
        if self.rotate % 180 == 90 {
            (h, w)
        } else {
            (w, h)
        }
    }

    /// Espace utilisateur (y vers le haut) → espace de page rendue (y vers le bas, `/Rotate`).
    pub fn user_to_rendered(&self) -> Affine {
        let c = self.crop_box;
        let flip = Affine([1.0, 0.0, 0.0, -1.0, -(c.x0 as f64), c.y1 as f64]);
        flip.then(&quarter_turn((self.rotate / 90) as u8, c.width(), c.height()))
    }

    /// MediaBox exprimée dans l'espace de page rendue.
    pub fn media_box_rendered(&self) -> RectF {
        self.user_to_rendered().map_rect(&self.media_box)
    }
}

/// Image RGBA 8 bits **prémultipliée**, sRGB, lignes contiguës (pas = `width × 4`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitmap {
    /// Largeur en pixels.
    pub width: u32,
    /// Hauteur en pixels.
    pub height: u32,
    /// Pixels.
    pub data: Vec<u8>,
}

impl Bitmap {
    /// Image transparente.
    pub fn new(width: u32, height: u32) -> Self {
        Bitmap { width, height, data: vec![0; width as usize * height as usize * 4] }
    }
    /// Taille mémoire des pixels.
    pub fn byte_size(&self) -> usize {
        self.data.len()
    }
    /// Pixel prémultiplié.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * self.width as usize + x as usize) * 4;
        [self.data[i], self.data[i + 1], self.data[i + 2], self.data[i + 3]]
    }
    /// Pixels non prémultipliés (pour PNG/JPEG).
    pub fn to_straight_rgba(&self) -> Vec<u8> {
        let mut out = self.data.clone();
        for p in out.as_chunks_mut::<4>().0 {
            let a = p[3] as u32;
            if a != 0 && a != 255 {
                for c in &mut p[..3] {
                    *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
                }
            }
        }
        out
    }
    /// Compose l'image sur un fond opaque.
    pub fn flatten_on(&mut self, bg: [u8; 3]) {
        for p in self.data.as_chunks_mut::<4>().0 {
            let ia = 255 - p[3] as u32;
            for k in 0..3 {
                p[k] = (p[k] as u32 + (bg[k] as u32 * ia + 127) / 255).min(255) as u8;
            }
            p[3] = 255;
        }
    }
    /// Pose une couleur opaque **sous** l'image, dans le rectangle `r` (pixels).
    pub fn underlay_rect(&mut self, r: &RectF, color: [u8; 3]) {
        let x0 = r.x0.floor().max(0.0) as u32;
        let y0 = r.y0.floor().max(0.0) as u32;
        let x1 = (r.x1.ceil().max(0.0) as u32).min(self.width);
        let y1 = (r.y1.ceil().max(0.0) as u32).min(self.height);
        for y in y0..y1 {
            // Couverture fractionnaire sur les bords (anticrénelage simple).
            let cy = coverage(y as f32, r.y0, r.y1);
            for x in x0..x1 {
                let cov = cy * coverage(x as f32, r.x0, r.x1);
                if cov <= 0.0 {
                    continue;
                }
                let i = (y as usize * self.width as usize + x as usize) * 4;
                let p = &mut self.data[i..i + 4];
                let ia = (255 - p[3] as u32) as f32 / 255.0 * cov;
                for k in 0..3 {
                    p[k] = (p[k] as f32 + color[k] as f32 * ia).round().min(255.0) as u8;
                }
                p[3] = (p[3] as f32 + 255.0 * ia).round().min(255.0) as u8;
            }
        }
    }
    /// Encode en PNG (non prémultiplié).
    pub fn to_png(&self) -> Result<Vec<u8>, PdfError> {
        let mut out = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut out, self.width, self.height);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().map_err(|e| PdfError::Render(e.to_string()))?;
            w.write_image_data(&self.to_straight_rgba()).map_err(|e| PdfError::Render(e.to_string()))?;
        }
        Ok(out)
    }
    /// Décode un PNG RGBA 8 bits (images de référence des tests).
    pub fn from_png(bytes: &[u8]) -> Result<Bitmap, PdfError> {
        let mut dec = png::Decoder::new(std::io::Cursor::new(bytes));
        dec.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut reader = dec.read_info().map_err(|e| PdfError::Invalid(e.to_string()))?;
        let mut buf = vec![0; reader.output_buffer_size().unwrap_or(0)];
        let info = reader.next_frame(&mut buf).map_err(|e| PdfError::Invalid(e.to_string()))?;
        buf.truncate(info.buffer_size());
        let (w, h) = (info.width, info.height);
        let mut data = match info.color_type {
            png::ColorType::Rgba => buf,
            png::ColorType::GrayscaleAlpha => buf.as_chunks::<2>().0.iter().flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
            other => return Err(PdfError::Invalid(format!("PNG {other:?}"))),
        };
        for p in data.as_chunks_mut::<4>().0 {
            let a = p[3] as u32;
            for c in &mut p[..3] {
                *c = ((*c as u32 * a + 127) / 255) as u8;
            }
        }
        Ok(Bitmap { width: w, height: h, data })
    }
}

fn coverage(px: f32, a: f32, b: f32) -> f32 {
    ((px + 1.0).min(b) - px.max(a)).clamp(0.0, 1.0)
}

/// Jeton d'annulation partagé entre le demandeur et le fil de rendu.
#[derive(Clone, Debug, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    /// Nouveau jeton.
    pub fn new() -> Self {
        Self::default()
    }
    /// Demande l'annulation.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    /// Annulation demandée ?
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Demande de rendu d'une zone de page.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderRequest {
    /// Page (base 0).
    pub page: usize,
    /// Espace de page rendue (pt) → pixels de l'image.
    pub transform: Affine,
    /// Largeur de l'image.
    pub width: u32,
    /// Hauteur de l'image.
    pub height: u32,
    /// Couleur posée sous la page (blanc pour une page PDF) ; `None` : fond transparent.
    pub page_background: Option<[u8; 3]>,
    /// Dessiner les annotations (champs de formulaire compris).
    pub annotations: bool,
}

/// Document PDF ouvert. Les implémentations sont `Send + Sync` : l'interface et les fils de
/// tuiles partagent le même document.
pub trait PdfDocument: Send + Sync {
    /// Nom du moteur (`"pdfium"`, `"hayro"`).
    fn backend_name(&self) -> &'static str;
    /// Identifiant stable du contenu (clé des caches de tuiles).
    fn id(&self) -> u64;
    /// Octets (déchiffrés si le document a été ouvert avec un mot de passe et déchiffré).
    fn data(&self) -> Arc<[u8]>;
    /// Nombre de pages.
    fn page_count(&self) -> usize;
    /// Géométrie d'une page.
    fn page_info(&self, page: usize) -> Result<PageInfo, PdfError>;
    /// Rend une zone de page. `cancel` est consulté avant le rendu (et pendant, si le moteur le
    /// permet) : une demande annulée renvoie [`PdfError::Cancelled`].
    fn render(&self, req: &RenderRequest, cancel: &CancelToken) -> Result<Bitmap, PdfError>;
    /// Texte de la page, avec la boîte de chaque caractère (espace de page rendue).
    fn text(&self, page: usize) -> Result<TextPage, PdfError>;
    /// Plan (signets).
    fn outline(&self) -> Result<Vec<OutlineItem>, PdfError>;
    /// Liens d'une page.
    fn links(&self, page: usize) -> Result<Vec<Link>, PdfError>;
    /// Champs de formulaire.
    fn form_fields(&self) -> Result<Vec<FormField>, PdfError>;
}

/// Fabrique de documents.
pub trait PdfBackend: Send + Sync {
    /// Nom du moteur.
    fn name(&self) -> &'static str;
    /// Ouvre un document. Renvoie [`PdfError::PasswordRequired`] s'il faut un mot de passe
    /// (ou si celui fourni est faux).
    fn open(&self, data: Arc<[u8]>, password: Option<&str>) -> Result<Arc<dyn PdfDocument>, PdfError>;
}

/// Demande de mot de passe à l'utilisateur (crochet de l'interface).
pub trait PasswordPrompt {
    /// `attempt` commence à 1 ; `None` = l'utilisateur annule.
    fn request(&mut self, attempt: u32) -> Option<String>;
}

impl<F: FnMut(u32) -> Option<String>> PasswordPrompt for F {
    fn request(&mut self, attempt: u32) -> Option<String> {
        self(attempt)
    }
}

/// Nombre maximal de saisies proposées avant d'abandonner.
pub const MAX_PASSWORD_ATTEMPTS: u32 = 5;

/// Ouvre un document en demandant le mot de passe tant qu'il le faut (sans mot de passe
/// d'abord, puis jusqu'à [`MAX_PASSWORD_ATTEMPTS`] saisies).
pub fn open_with_prompt(
    backend: &dyn PdfBackend,
    data: Arc<[u8]>,
    prompt: &mut dyn PasswordPrompt,
) -> Result<(Arc<dyn PdfDocument>, Option<String>), PdfError> {
    match backend.open(data.clone(), None) {
        Err(PdfError::PasswordRequired) => {}
        other => return other.map(|d| (d, None)),
    }
    for attempt in 1..=MAX_PASSWORD_ATTEMPTS {
        let Some(pw) = prompt.request(attempt) else { return Err(PdfError::Cancelled) };
        match backend.open(data.clone(), Some(&pw)) {
            Err(PdfError::PasswordRequired) => continue,
            other => return other.map(|d| (d, Some(pw))),
        }
    }
    Err(PdfError::PasswordRequired)
}

/// Moteur par défaut : pdfium s'il est compilé et que sa bibliothèque se charge, sinon hayro.
pub fn default_backend() -> Arc<dyn PdfBackend> {
    #[cfg(all(feature = "pdfium", not(target_arch = "wasm32")))]
    if let Ok(b) = pdfium::PdfiumBackend::shared() {
        return b;
    }
    Arc::new(hayro::HayroBackend::new())
}

/// Identifiant de contenu rapide (FNV-1a sur la taille, le début et la fin du fichier).
pub(crate) fn content_id(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: u8| {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    };
    for b in (data.len() as u64).to_le_bytes() {
        eat(b);
    }
    let n = data.len();
    let head = &data[..n.min(64 * 1024)];
    let tail = &data[n.saturating_sub(64 * 1024)..];
    head.iter().chain(tail.iter()).for_each(|&b| eat(b));
    // Échantillonnage du milieu (gros fichiers).
    let step = (n / 4096).max(1);
    data.iter().step_by(step).for_each(|&b| eat(b));
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rendered_space_with_rotation() {
        let info = PageInfo {
            media_box: RectF::new(0.0, 0.0, 200.0, 100.0),
            crop_box: RectF::new(0.0, 0.0, 200.0, 100.0),
            rotate: 90,
        };
        assert_eq!(info.rendered_size(), (100.0, 200.0));
        // Coin haut gauche de l'espace utilisateur (0, 100) → haut droite une fois tourné.
        assert_eq!(info.user_to_rendered().apply(0.0, 100.0), (100.0, 0.0));
        let flat = PageInfo { rotate: 0, ..info };
        assert_eq!(flat.user_to_rendered().apply(0.0, 100.0), (0.0, 0.0));
        assert_eq!(flat.user_to_rendered().apply(200.0, 0.0), (200.0, 100.0));
    }

    #[test]
    fn bitmap_underlay_and_png() {
        let mut b = Bitmap::new(4, 2);
        b.underlay_rect(&RectF::new(0.0, 0.0, 2.0, 2.0), [255, 255, 255]);
        assert_eq!(b.pixel(0, 0), [255, 255, 255, 255]);
        assert_eq!(b.pixel(3, 0), [0, 0, 0, 0]);
        let png = b.to_png().unwrap();
        assert_eq!(Bitmap::from_png(&png).unwrap(), b);
    }
}
