//! Codec des chemins de trait (`docs/specs/format-ntb.md` §5), identique octet pour octet au
//! format des champs `EncodedCenterPath` / `EncodedCustomPath` / `EncodedFillPath` et des lots
//! `AddPathElements` : un vecteur encodé se recopie tel quel entre `.ntb` et Dowze Note.
//!
//! * En-tête de 3 octets : `version << 3 | précision` (version 0 ; précision 0 = `f16`,
//!   1 = `f32`), puis le nombre d'éléments en u16 petit-boutiste.
//! * Chaque élément : un octet de type (`0` cubique, `1` quadratique, `2` ligne, `3` moveto,
//!   attribués ; `4`–`7` mêmes types sans attributs), puis 1 à 3 points (4 octets en `f16`, 8 en
//!   `f32`), puis, pour un élément attribué, 6 octets : multiplicateur de largeur `f16`, force
//!   `f16`, altitude `u8` (π/2 × v / 255) et azimut `u8` (2π × v / 256).
//! * Coordonnées relatives à l'origine de l'entité ; un chemin non vide commence par un moveto ;
//!   un moveto interne ouvre un sous-chemin (gomme partielle).
//! * Précision choisie à l'écriture : `f32` dès qu'un élément a son premier point hors de
//!   [−256, 256], sinon `f16`. Les lots diffusés en direct sont toujours en `f32`.

use half::f16;
use serde::{Deserialize, Serialize};

use crate::values::Point;

/// Version du codec écrite et acceptée.
pub const PATH_VERSION: u8 = 0;
/// Borne au-delà de laquelle l'écrivain passe en `f32`.
pub const HALF_RANGE: f32 = 256.0;

/// Précision des coordonnées.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Precision {
    /// `f16` (`bits16`).
    #[default]
    Half,
    /// `f32` (`bits32`).
    Single,
}

/// Géométrie d'un élément de chemin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    /// Déplacement (ouvre un sous-chemin).
    MoveTo(Point),
    /// Segment de droite.
    LineTo(Point),
    /// Courbe quadratique (contrôle, fin).
    QuadTo(Point, Point),
    /// Courbe cubique (contrôle 1, contrôle 2, fin).
    CubicTo(Point, Point, Point),
}

impl Segment {
    fn code(&self) -> u8 {
        match self {
            Segment::CubicTo(..) => 0,
            Segment::QuadTo(..) => 1,
            Segment::LineTo(_) => 2,
            Segment::MoveTo(_) => 3,
        }
    }

    /// Point final.
    pub fn end(&self) -> Point {
        match *self {
            Segment::MoveTo(p) | Segment::LineTo(p) | Segment::QuadTo(_, p) | Segment::CubicTo(_, _, p) => p,
        }
    }

    /// Premier point écrit (sert au choix de la précision).
    pub fn first_point(&self) -> Point {
        match *self {
            Segment::MoveTo(p) | Segment::LineTo(p) | Segment::QuadTo(p, _) | Segment::CubicTo(p, _, _) => p,
        }
    }

    /// Vrai pour un moveto.
    pub fn is_move(&self) -> bool {
        matches!(self, Segment::MoveTo(_))
    }
}

/// Attributs d'échantillon du stylet à l'ancre qui termine l'élément.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleAttrs {
    /// Multiplicateur de la largeur de base de l'encre (défaut 1).
    pub width: f32,
    /// Force du stylet (défaut 1, peut dépasser 1).
    pub force: f32,
    /// Altitude en radians (0..π/2 ; π/2 = stylet vertical).
    pub altitude: f32,
    /// Azimut en radians (0..2π).
    pub azimuth: f32,
}

impl Default for SampleAttrs {
    fn default() -> Self {
        SampleAttrs { width: 1.0, force: 1.0, altitude: core::f32::consts::FRAC_PI_2, azimuth: 0.0 }
    }
}

/// Élément de chemin décodé.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathElement {
    /// Géométrie.
    pub segment: Segment,
    /// Attributs, si l'élément est attribué.
    pub attrs: Option<SampleAttrs>,
}

/// Erreur de codec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathError {
    /// En-tête absent ou incomplet.
    MissingHeader,
    /// Version de codec plus récente que celle connue (« encodage périmé »).
    UnsupportedVersion(u8),
    /// Précision inconnue dans l'en-tête.
    UnknownPrecision(u8),
    /// Octet de type inconnu.
    UnknownElement {
        /// Position de l'octet de type.
        offset: usize,
        /// Valeur lue.
        code: u8,
    },
    /// Données tronquées.
    Truncated {
        /// Position de l'élément incomplet.
        offset: usize,
    },
    /// Octets en trop après le dernier élément annoncé.
    TrailingBytes {
        /// Position du premier octet en trop.
        offset: usize,
    },
    /// Plus de 65 535 éléments dans un vecteur.
    TooManyElements(usize),
}

impl core::fmt::Display for PathError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PathError::MissingHeader => f.write_str("en-tête de chemin absent"),
            PathError::UnsupportedVersion(v) => write!(f, "version de chemin {v} non prise en charge"),
            PathError::UnknownPrecision(p) => write!(f, "précision de chemin {p} inconnue"),
            PathError::UnknownElement { offset, code } => {
                write!(f, "type d'élément de chemin inconnu {code} à l'octet {offset}")
            }
            PathError::Truncated { offset } => write!(f, "chemin tronqué à l'octet {offset}"),
            PathError::TrailingBytes { offset } => write!(f, "octets en trop à partir de {offset}"),
            PathError::TooManyElements(n) => write!(f, "{n} éléments (65 535 au plus)"),
        }
    }
}

impl std::error::Error for PathError {}

/// Quantifie une altitude (radians) sur un octet : `round(a × 255 / (π/2))`, borné.
pub fn quantize_altitude(rad: f32) -> u8 {
    (rad.clamp(0.0, core::f32::consts::FRAC_PI_2) * 255.0 / core::f32::consts::FRAC_PI_2).round() as u8
}

/// Quantifie un azimut (radians) sur un octet : angle ramené dans [0, 2π), 256 se replie sur 0.
pub fn quantize_azimuth(rad: f32) -> u8 {
    let tau = core::f32::consts::TAU;
    ((rad.rem_euclid(tau) * 256.0 / tau).round() as u32 % 256) as u8
}

fn dequantize_altitude(v: u8) -> f32 {
    core::f32::consts::FRAC_PI_2 * v as f32 / 255.0
}

fn dequantize_azimuth(v: u8) -> f32 {
    core::f32::consts::TAU * v as f32 / 256.0
}

/// Précision que choisit l'écrivain : `f32` si un élément a son premier point hors de
/// [−256, 256].
pub fn choose_precision(elements: &[PathElement]) -> Precision {
    let out = |v: f32| !(-HALF_RANGE..=HALF_RANGE).contains(&v);
    if elements.iter().any(|e| {
        let p = e.segment.first_point();
        out(p.x) || out(p.y)
    }) {
        Precision::Single
    } else {
        Precision::Half
    }
}

/// Encode avec la précision choisie automatiquement. Un chemin vide donne un vecteur vide
/// (champ absent). Panique au-delà de 65 535 éléments (voir [`encode_with`]).
pub fn encode(elements: &[PathElement]) -> Vec<u8> {
    encode_with(elements, choose_precision(elements)).expect("au plus 65 535 éléments")
}

/// Encode avec la précision choisie automatiquement, en signalant un dépassement de taille.
pub fn encode_with_checked(elements: &[PathElement]) -> Result<Vec<u8>, PathError> {
    encode_with(elements, choose_precision(elements))
}

/// Encode avec une précision imposée.
pub fn encode_with(elements: &[PathElement], precision: Precision) -> Result<Vec<u8>, PathError> {
    if elements.is_empty() {
        return Ok(Vec::new());
    }
    let n = u16::try_from(elements.len()).map_err(|_| PathError::TooManyElements(elements.len()))?;
    let mut out = Vec::with_capacity(3 + elements.len() * 19);
    out.push((PATH_VERSION << 3) | u8::from(precision == Precision::Single));
    out.extend_from_slice(&n.to_le_bytes());
    for e in elements {
        out.push(e.segment.code() + if e.attrs.is_some() { 0 } else { 4 });
        let mut put = |p: Point| match precision {
            Precision::Half => {
                out.extend_from_slice(&f16::from_f32(p.x).to_bits().to_le_bytes());
                out.extend_from_slice(&f16::from_f32(p.y).to_bits().to_le_bytes());
            }
            Precision::Single => {
                out.extend_from_slice(&p.x.to_le_bytes());
                out.extend_from_slice(&p.y.to_le_bytes());
            }
        };
        match e.segment {
            Segment::MoveTo(p) | Segment::LineTo(p) => put(p),
            Segment::QuadTo(c, p) => {
                put(c);
                put(p);
            }
            Segment::CubicTo(c1, c2, p) => {
                put(c1);
                put(c2);
                put(p);
            }
        }
        if let Some(a) = e.attrs {
            out.extend_from_slice(&f16::from_f32(a.width.max(0.0)).to_bits().to_le_bytes());
            out.extend_from_slice(&f16::from_f32(a.force.max(0.0)).to_bits().to_le_bytes());
            out.push(quantize_altitude(a.altitude));
            out.push(quantize_azimuth(a.azimuth));
        }
    }
    Ok(out)
}

/// Lit l'en-tête : précision et nombre d'éléments. Un vecteur vide vaut « 0 élément ».
pub fn header(bytes: &[u8]) -> Result<(Precision, u16), PathError> {
    if bytes.is_empty() {
        return Ok((Precision::Half, 0));
    }
    if bytes.len() < 3 {
        return Err(PathError::MissingHeader);
    }
    let version = bytes[0] >> 3;
    if version > PATH_VERSION {
        return Err(PathError::UnsupportedVersion(version));
    }
    let precision = match bytes[0] & 0b111 {
        0 => Precision::Half,
        1 => Precision::Single,
        p => return Err(PathError::UnknownPrecision(p)),
    };
    Ok((precision, u16::from_le_bytes([bytes[1], bytes[2]])))
}

/// Nombre d'éléments annoncé par l'en-tête.
pub fn count(bytes: &[u8]) -> Result<usize, PathError> {
    header(bytes).map(|(_, n)| n as usize)
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let s = self.bytes.get(self.pos..self.pos + N)?;
        self.pos += N;
        let mut a = [0u8; N];
        a.copy_from_slice(s);
        Some(a)
    }

    fn half(&mut self) -> Option<f32> {
        Some(f16::from_bits(u16::from_le_bytes(self.take::<2>()?)).to_f32())
    }

    fn point(&mut self, precision: Precision) -> Option<Point> {
        Some(match precision {
            Precision::Half => Point::new(self.half()?, self.half()?),
            Precision::Single => {
                Point::new(f32::from_le_bytes(self.take::<4>()?), f32::from_le_bytes(self.take::<4>()?))
            }
        })
    }

    fn element(&mut self, code: u8, precision: Precision) -> Option<PathElement> {
        let segment = match code % 4 {
            0 => Segment::CubicTo(self.point(precision)?, self.point(precision)?, self.point(precision)?),
            1 => Segment::QuadTo(self.point(precision)?, self.point(precision)?),
            2 => Segment::LineTo(self.point(precision)?),
            _ => Segment::MoveTo(self.point(precision)?),
        };
        let attrs = if code < 4 {
            let width = self.half()?;
            let force = self.half()?;
            let [alt, az] = self.take::<2>()?;
            Some(SampleAttrs { width, force, altitude: dequantize_altitude(alt), azimuth: dequantize_azimuth(az) })
        } else {
            None
        };
        Some(PathElement { segment, attrs })
    }
}

/// Décode en appelant `f` pour chaque élément. Vérifie que la longueur consommée égale celle du
/// vecteur.
pub fn for_each(bytes: &[u8], mut f: impl FnMut(PathElement)) -> Result<(), PathError> {
    let (precision, n) = header(bytes)?;
    if bytes.is_empty() {
        return Ok(());
    }
    let mut r = Reader { bytes, pos: 3 };
    for _ in 0..n {
        let offset = r.pos;
        let [code] = r.take::<1>().ok_or(PathError::Truncated { offset })?;
        if code > 7 {
            return Err(PathError::UnknownElement { offset, code });
        }
        f(r.element(code, precision).ok_or(PathError::Truncated { offset })?);
    }
    if r.pos != bytes.len() {
        return Err(PathError::TrailingBytes { offset: r.pos });
    }
    Ok(())
}

/// Décode un vecteur.
pub fn decode(bytes: &[u8]) -> Result<Vec<PathElement>, PathError> {
    let mut out = Vec::with_capacity(count(bytes).unwrap_or(0));
    for_each(bytes, |e| out.push(e))?;
    Ok(out)
}

/// Ajoute un lot `AddPathElements` à un chemin : si le chemin a déjà des éléments, les moveto de
/// tête du lot sont ignorés (ils prolongent le même sous-chemin).
pub fn append_batch(path: &mut Vec<PathElement>, batch: &[PathElement]) {
    let skip = if path.is_empty() { 0 } else { batch.iter().take_while(|e| e.segment.is_move()).count() };
    path.extend_from_slice(&batch[skip..]);
}

/// Encodeur incrémental d'un trait en cours : accumule les éléments confirmés et produit des
/// lots `AddPathElements` (toujours en `f32`, comme l'application de référence). Un lot ne
/// doit pas dépasser 65 535 éléments ; l'appelant l'envoie bien avant.
#[derive(Clone, Debug, Default)]
pub struct StreamingEncoder {
    pending: Vec<PathElement>,
    total_elements: usize,
}

impl StreamingEncoder {
    /// Nouvel encodeur.
    pub fn new() -> Self {
        Self::default()
    }

    /// Ajoute un élément confirmé.
    pub fn push(&mut self, element: PathElement) {
        self.pending.push(element);
        self.total_elements += 1;
    }

    /// Nombre d'éléments en attente d'envoi.
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    /// Nombre total d'éléments poussés.
    pub fn total_elements(&self) -> usize {
        self.total_elements
    }

    /// Récupère le lot en attente, encodé (à placer dans `AppendInkPath::elements`).
    pub fn take_batch(&mut self) -> Vec<u8> {
        let batch = core::mem::take(&mut self.pending);
        encode_with(&batch, Precision::Single).expect("lot de 65 535 éléments au plus")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(width: f32, force: f32, alt: u8, az: u8) -> Option<SampleAttrs> {
        Some(SampleAttrs { width, force, altitude: dequantize_altitude(alt), azimuth: dequantize_azimuth(az) })
    }

    /// Exemple A de la spécification (format-ntb.md §5.6), 44 octets. NB : la spécification
    /// annonce le contrôle 1 en (13, 0) mais ses octets `00 4a` codent 12,0 en f16 (13 = `80 4a`) ;
    /// on reproduit les octets, donc (12, 0).
    #[test]
    fn spec_example_a_bytes() {
        let els = vec![
            PathElement { segment: Segment::MoveTo(Point::new(0.0, 0.0)), attrs: a(1.0, 0.5, 255, 0) },
            PathElement { segment: Segment::LineTo(Point::new(10.0, 0.0)), attrs: a(1.0, 0.75, 128, 64) },
            PathElement {
                segment: Segment::CubicTo(Point::new(12.0, 0.0), Point::new(17.0, 2.0), Point::new(20.0, 5.0)),
                attrs: a(1.25, 1.0, 128, 64),
            },
        ];
        let bytes = encode(&els);
        let expected: Vec<u8> = vec![
            0x00, 0x03, 0x00, //
            0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x3c, 0x00, 0x38, 0xff, 0x00, //
            0x02, 0x00, 0x49, 0x00, 0x00, 0x00, 0x3c, 0x00, 0x3a, 0x80, 0x40, //
            0x00, 0x00, 0x4a, 0x00, 0x00, 0x40, 0x4c, 0x00, 0x40, 0x00, 0x4d, 0x00, 0x45, 0x00, 0x3d, 0x00, 0x3c,
            0x80, 0x40,
        ];
        assert_eq!(bytes.len(), 44);
        assert_eq!(bytes, expected);
        let back = decode(&bytes).unwrap();
        assert_eq!(back.len(), 3);
        assert_eq!(back[2].segment, els[2].segment);
    }

    /// Exemple B de la spécification : bascule en f32, 48 octets, deux sous-chemins.
    #[test]
    fn spec_example_b_bytes() {
        let p = |x, y| PathElement { segment: Segment::LineTo(Point::new(x, y)), attrs: None };
        let m = |x, y| PathElement { segment: Segment::MoveTo(Point::new(x, y)), attrs: None };
        let els = vec![m(0.0, 0.0), p(300.5, 0.0), p(300.5, 40.0), m(0.0, 40.0), p(10.0, 40.0)];
        assert_eq!(choose_precision(&els), Precision::Single);
        let bytes = encode(&els);
        assert_eq!(bytes.len(), 48);
        assert_eq!(&bytes[..3], &[0x01, 0x05, 0x00]);
        assert_eq!(&bytes[3..12], &[0x07, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&bytes[12..21], &[0x06, 0x00, 0x40, 0x96, 0x43, 0, 0, 0, 0]);
        assert_eq!(decode(&bytes).unwrap(), els);
    }

    #[test]
    fn errors_and_empty() {
        assert_eq!(decode(&[]).unwrap(), vec![]);
        assert_eq!(decode(&[0, 1]), Err(PathError::MissingHeader));
        assert_eq!(decode(&[1 << 3, 0, 0]), Err(PathError::UnsupportedVersion(1)));
        assert_eq!(decode(&[0, 1, 0, 9]), Err(PathError::UnknownElement { offset: 3, code: 9 }));
        assert_eq!(decode(&[0, 1, 0, 6, 0, 0]), Err(PathError::Truncated { offset: 3 }));
        assert_eq!(decode(&[0, 1, 0, 7, 0, 0, 0, 0, 7]), Err(PathError::TrailingBytes { offset: 8 }));
        assert_eq!(quantize_azimuth(core::f32::consts::TAU - 0.001), 0);
        assert_eq!(quantize_altitude(core::f32::consts::FRAC_PI_2), 255);
    }

    #[test]
    fn append_skips_leading_moves_and_streaming_is_f32() {
        let mv = PathElement { segment: Segment::MoveTo(Point::new(1.0, 1.0)), attrs: None };
        let ln = PathElement { segment: Segment::LineTo(Point::new(2.0, 2.0)), attrs: Some(SampleAttrs::default()) };
        let mut path = vec![];
        append_batch(&mut path, &[mv, ln]);
        append_batch(&mut path, &[mv, mv, ln]);
        assert_eq!(path, vec![mv, ln, ln]);
        let mut enc = StreamingEncoder::new();
        enc.push(mv);
        enc.push(ln);
        let batch = enc.take_batch();
        assert_eq!(header(&batch).unwrap(), (Precision::Single, 2));
        assert_eq!(enc.pending_len(), 0);
        assert_eq!(enc.total_elements(), 2);
        assert_eq!(decode(&batch).unwrap(), vec![mv, ln]);
    }
}
