//! Chemins compacts `EncodedCenterPath` / `EncodedCustomPath` / `EncodedFillPath`
//! (`docs/specs/format-ntb.md` §5, qui corrige REA §4.3).
//!
//! Disposition binaire, little-endian :
//!
//! | octets | contenu |
//! |---|---|
//! | 1 | en-tête : `version << 3 | précision` (version 0 ; précision 0 = `bits16`, 1 = `bits32`) |
//! | 2 | nombre d'éléments, u16 |
//! | puis, par élément : 1 | type : `attributedcubic=0, attributedquadratic=1, attributedline=2, attributedmoveto=3, nonattributed…=4..7` |
//! | 4 ou 8 par point | x, y en float16 ou float32 ; 1 point (moveto, line), 2 (quadratic), 3 (cubic : c1, c2, fin) |
//! | 6 si attribué | multiplicateur de largeur f16 (× `Width` de l'encre, défaut 1), force f16 (défaut 1, peut dépasser 1), altitude u8 (π/2·v/255), azimut u8 (2π·v/256) |
//!
//! Les coordonnées sont relatives à l'`Origin` de l'encre ; le premier élément est un moveto
//! (en général en (0, 0)) ; un moveto interne ouvre un sous-chemin. L'attribut d'un élément est
//! celui de l'ancre qui le termine. L'écrivain choisit `bits32` dès qu'un premier point d'élément
//! sort de [−256, 256].

use crate::geom::{vec2, Vec2};
use core::f32::consts::{FRAC_PI_2, TAU};
use half::f16;

/// Type d'élément.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementKind {
    Cubic = 0,
    Quadratic = 1,
    Line = 2,
    MoveTo = 3,
}

impl ElementKind {
    pub fn point_count(self) -> usize {
        match self {
            ElementKind::Cubic => 3,
            ElementKind::Quadratic => 2,
            ElementKind::Line | ElementKind::MoveTo => 1,
        }
    }
}

/// Attributs d'un élément.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attrs {
    /// Multiplicateur de largeur (largeur rendue = `Width` de l'encre × multiplicateur).
    pub width: f32,
    pub force: f32,
    /// Radians, 0..π/2.
    pub altitude: f32,
    /// Radians, 0..2π.
    pub azimuth: f32,
}

impl Default for Attrs {
    fn default() -> Self {
        Self { width: 1.0, force: 1.0, altitude: FRAC_PI_2, azimuth: 0.0 }
    }
}

/// Un élément de chemin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathElement {
    pub kind: ElementKind,
    /// Points utilisés : `kind.point_count()` premiers.
    pub pts: [Vec2; 3],
    pub attrs: Option<Attrs>,
}

impl PathElement {
    pub fn move_to(p: Vec2, attrs: Option<Attrs>) -> Self {
        Self { kind: ElementKind::MoveTo, pts: [p, Vec2::ZERO, Vec2::ZERO], attrs }
    }
    pub fn line_to(p: Vec2, attrs: Option<Attrs>) -> Self {
        Self { kind: ElementKind::Line, pts: [p, Vec2::ZERO, Vec2::ZERO], attrs }
    }
    pub fn quad_to(c: Vec2, p: Vec2, attrs: Option<Attrs>) -> Self {
        Self { kind: ElementKind::Quadratic, pts: [c, p, Vec2::ZERO], attrs }
    }
    pub fn cubic_to(c1: Vec2, c2: Vec2, p: Vec2, attrs: Option<Attrs>) -> Self {
        Self { kind: ElementKind::Cubic, pts: [c1, c2, p], attrs }
    }
    /// Point d'arrivée.
    pub fn end(&self) -> Vec2 {
        self.pts[self.kind.point_count() - 1]
    }
    /// Taille encodée en octets.
    pub fn encoded_len(&self, precision: Precision) -> usize {
        1 + self.kind.point_count() * precision.point_bytes() + if self.attrs.is_some() { 6 } else { 0 }
    }
}

/// Précision des coordonnées.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Precision {
    /// float16 (défaut de Notability).
    #[default]
    Bits16,
    /// float32.
    Bits32,
}

impl Precision {
    pub fn point_bytes(self) -> usize {
        match self {
            Precision::Bits16 => 4,
            Precision::Bits32 => 8,
        }
    }
}

/// Version de format écrite (un lecteur refuse une version supérieure).
pub const PATH_FORMAT_VERSION: u8 = 0;

/// Précision choisie par l'écrivain de référence : `bits32` si un premier point d'élément sort
/// de [−256, 256], sinon `bits16`.
pub fn auto_precision(elements: &[PathElement]) -> Precision {
    let out = elements.iter().any(|e| e.pts[0].x.abs() > 256.0 || e.pts[0].y.abs() > 256.0);
    if out {
        Precision::Bits32
    } else {
        Precision::Bits16
    }
}

/// Erreur de décodage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecodeError {
    /// En-tête absent ou version non gérée.
    BadHeader { version: u8 },
    /// Le nombre d'éléments annoncé ne correspond pas aux octets.
    CountMismatch { announced: usize, found: usize },
    /// Type d'élément inconnu à cette position.
    BadKind { offset: usize, kind: u8 },
    /// Données tronquées.
    Truncated { offset: usize },
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DecodeError::BadHeader { version } => write!(f, "en-tête de chemin invalide (version {version})"),
            DecodeError::CountMismatch { announced, found } => write!(f, "{announced} éléments annoncés, {found} lus"),
            DecodeError::BadKind { offset, kind } => write!(f, "type d'élément {kind} inconnu à l'octet {offset}"),
            DecodeError::Truncated { offset } => write!(f, "chemin tronqué à l'octet {offset}"),
        }
    }
}

impl std::error::Error for DecodeError {}

/// Quantifie une altitude (0..π/2) sur 255 pas.
pub fn quantize_altitude(a: f32) -> u8 {
    ((a / FRAC_PI_2).clamp(0.0, 1.0) * 255.0).round() as u8
}
pub fn dequantize_altitude(q: u8) -> f32 {
    q as f32 / 255.0 * FRAC_PI_2
}
/// Quantifie un azimut (0..2π) sur 256 pas.
pub fn quantize_azimuth(a: f32) -> u8 {
    ((a.rem_euclid(TAU) / TAU * 256.0).round() as u32 % 256) as u8
}
pub fn dequantize_azimuth(q: u8) -> f32 {
    q as f32 / 256.0 * TAU
}

/// Encode une suite d'éléments (en-tête de 3 octets compris). Au plus 65 535 éléments.
pub fn encode(elements: &[PathElement], precision: Precision) -> Vec<u8> {
    let elements = &elements[..elements.len().min(u16::MAX as usize)];
    let mut out = Vec::with_capacity(3 + elements.iter().map(|e| e.encoded_len(precision)).sum::<usize>());
    out.push((PATH_FORMAT_VERSION << 3) | if precision == Precision::Bits32 { 1 } else { 0 });
    out.extend_from_slice(&(elements.len() as u16).to_le_bytes());
    for e in elements {
        let code = e.kind as u8 + if e.attrs.is_some() { 0 } else { 4 };
        out.push(code);
        for p in &e.pts[..e.kind.point_count()] {
            match precision {
                Precision::Bits16 => {
                    out.extend_from_slice(&f16::from_f32(p.x).to_le_bytes());
                    out.extend_from_slice(&f16::from_f32(p.y).to_le_bytes());
                }
                Precision::Bits32 => {
                    out.extend_from_slice(&p.x.to_le_bytes());
                    out.extend_from_slice(&p.y.to_le_bytes());
                }
            }
        }
        if let Some(a) = e.attrs {
            out.extend_from_slice(&f16::from_f32(a.width).to_le_bytes());
            out.extend_from_slice(&f16::from_f32(a.force).to_le_bytes());
            out.push(quantize_altitude(a.altitude));
            out.push(quantize_azimuth(a.azimuth));
        }
    }
    out
}

/// Lit l'en-tête : (précision, nombre d'éléments).
pub fn read_header(bytes: &[u8]) -> Result<(Precision, usize), DecodeError> {
    if bytes.len() < 3 {
        return Err(DecodeError::Truncated { offset: 0 });
    }
    let version = bytes[0] >> 3;
    if version > PATH_FORMAT_VERSION || bytes[0] & 0b110 != 0 {
        return Err(DecodeError::BadHeader { version });
    }
    let precision = if bytes[0] & 1 == 1 { Precision::Bits32 } else { Precision::Bits16 };
    Ok((precision, u16::from_le_bytes([bytes[1], bytes[2]]) as usize))
}

/// Décode un chemin complet (en-tête compris). La longueur consommée doit égaler la longueur
/// du vecteur et le nombre d'éléments celui de l'en-tête.
pub fn decode(bytes: &[u8]) -> Result<Vec<PathElement>, DecodeError> {
    let (precision, count) = read_header(bytes)?;
    let out = decode_elements(&bytes[3..], precision).map_err(|e| match e {
        DecodeError::BadKind { offset, kind } => DecodeError::BadKind { offset: offset + 3, kind },
        DecodeError::Truncated { offset } => DecodeError::Truncated { offset: offset + 3 },
        e => e,
    })?;
    if out.len() != count {
        return Err(DecodeError::CountMismatch { announced: count, found: out.len() });
    }
    Ok(out)
}

/// Décode des éléments sans en-tête.
pub fn decode_elements(bytes: &[u8], precision: Precision) -> Result<Vec<PathElement>, DecodeError> {
    let mut out = Vec::new();
    let mut i = 0;
    let need = |i: usize, n: usize| if i + n <= bytes.len() { Ok(()) } else { Err(DecodeError::Truncated { offset: i }) };
    let rd16 = |i: usize| f16::from_le_bytes([bytes[i], bytes[i + 1]]).to_f32();
    let rd32 = |i: usize| f32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    while i < bytes.len() {
        let code = bytes[i];
        let kind = match code % 4 {
            0 => ElementKind::Cubic,
            1 => ElementKind::Quadratic,
            2 => ElementKind::Line,
            _ => ElementKind::MoveTo,
        };
        if code > 7 {
            return Err(DecodeError::BadKind { offset: i, kind: code });
        }
        let attributed = code < 4;
        i += 1;
        let mut pts = [Vec2::ZERO; 3];
        for p in pts.iter_mut().take(kind.point_count()) {
            need(i, precision.point_bytes())?;
            *p = match precision {
                Precision::Bits16 => vec2(rd16(i), rd16(i + 2)),
                Precision::Bits32 => vec2(rd32(i), rd32(i + 4)),
            };
            i += precision.point_bytes();
        }
        let attrs = if attributed {
            need(i, 6)?;
            let a = Attrs {
                width: rd16(i),
                force: rd16(i + 2),
                altitude: dequantize_altitude(bytes[i + 4]),
                azimuth: dequantize_azimuth(bytes[i + 5]),
            };
            i += 6;
            Some(a)
        } else {
            None
        };
        out.push(PathElement { kind, pts, attrs });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        s.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
    }

    /// Exemple A de `format-ntb.md` §5.6, octet pour octet.
    #[test]
    fn spec_example_a() {
        let bytes = hex(
            "00 03 00 \
             03 00 00 00 00 00 3c 00 38 ff 00 \
             02 00 49 00 00 00 3c 00 3a 80 40 \
             00 00 4a 00 00 40 4c 00 40 00 4d 00 45 00 3d 00 3c 80 40",
        );
        assert_eq!(bytes.len(), 44);
        let els = decode(&bytes).unwrap();
        assert_eq!(els.len(), 3);
        assert_eq!(els[0].kind, ElementKind::MoveTo);
        assert_eq!(els[0].attrs.unwrap().force, 0.5);
        assert_eq!(els[1].end(), vec2(10.0, 0.0));
        assert!((els[1].attrs.unwrap().altitude - FRAC_PI_2 * 128.0 / 255.0).abs() < 1e-6);
        assert_eq!(els[1].attrs.unwrap().azimuth, FRAC_PI_2);
        // Erratum de la spec : `00 4a` = f16 0x4A00 = 12,0 (et non 13 comme annoncé).
        assert_eq!(els[2].pts, [vec2(12.0, 0.0), vec2(17.0, 2.0), vec2(20.0, 5.0)]);
        assert_eq!(els[2].attrs.unwrap().width, 1.25);
        assert_eq!(auto_precision(&els), Precision::Bits16);
        assert_eq!(encode(&els, Precision::Bits16), bytes);
    }

    /// Exemple B : contour non attribué en float32, deux sous-chemins.
    #[test]
    fn spec_example_b() {
        let bytes = hex(
            "01 05 00 07 00 00 00 00 00 00 00 00 06 00 40 96 43 00 00 00 00 06 00 40 96 43 00 00 20 42 \
             07 00 00 00 00 00 00 20 42 06 00 00 20 41 00 00 20 42",
        );
        assert_eq!(bytes.len(), 48);
        let els = decode(&bytes).unwrap();
        assert_eq!(els[1].end(), vec2(300.5, 0.0));
        assert_eq!(els[3].kind, ElementKind::MoveTo);
        assert_eq!(auto_precision(&els), Precision::Bits32);
        assert_eq!(encode(&els, Precision::Bits32), bytes);
    }

    #[test]
    fn quantization() {
        for q in 0..=255u8 {
            assert_eq!(quantize_azimuth(dequantize_azimuth(q)), q);
            assert_eq!(quantize_altitude(dequantize_altitude(q)), q);
        }
        assert_eq!(quantize_azimuth(TAU), 0);
    }

    #[test]
    fn errors() {
        assert_eq!(decode(&[0x08, 0, 0]), Err(DecodeError::BadHeader { version: 1 }));
        assert_eq!(decode(&[0, 1, 0, 9]), Err(DecodeError::BadKind { offset: 3, kind: 9 }));
        assert_eq!(decode(&[0, 1, 0, 3, 0, 0]), Err(DecodeError::Truncated { offset: 4 }));
        assert_eq!(decode(&[0, 2, 0, 7, 0, 0, 0, 0]), Err(DecodeError::CountMismatch { announced: 2, found: 1 }));
    }
}
