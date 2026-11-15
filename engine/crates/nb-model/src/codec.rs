//! Sérialisation binaire compacte (postcard : entiers en varint, pas de schéma embarqué).
//!
//! * Une op seule ([`encode_op`]) n'a pas d'en-tête : c'est la forme stockée ligne à ligne
//!   dans la base locale et envoyée sur le réseau à l'intérieur d'un message versionné.
//! * Les lots d'ops et les instantanés portent une enveloppe `b"ENCR"` + type + version de
//!   format (u16 LE), pour détecter un fichier étranger ou trop récent.
//!
//! La correspondance avec le format FlatBuffers `.ntb` relèvera d'un crate séparé (couche de
//! conversion `nb_model::Op` ↔ ops `.ntb`) ; ce module ne dépend d'aucun format externe.

use serde::{de::DeserializeOwned, Serialize};

use crate::op::Op;

/// Signature des enveloppes.
pub const MAGIC: [u8; 4] = *b"ENCR";
/// Version du format binaire. À incrémenter à toute modification incompatible des types
/// sérialisés (ajout d'une variante en fin d'enum compris pour les lecteurs anciens).
pub const FORMAT_VERSION: u16 = 1;

/// Type de contenu d'une enveloppe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ContentKind {
    /// Lot d'ops.
    Ops = 1,
    /// Instantané d'état.
    Snapshot = 2,
    /// Base d'historique (état compacté + vecteur de version).
    HistoryBase = 3,
}

/// Erreur de (dé)codage.
#[derive(Debug, PartialEq, Eq)]
pub enum CodecError {
    /// Signature absente.
    BadMagic,
    /// Type de contenu inattendu.
    WrongKind {
        /// Attendu.
        expected: u8,
        /// Trouvé.
        found: u8,
    },
    /// Version de format non prise en charge.
    UnsupportedVersion(u16),
    /// Données corrompues.
    Postcard(String),
}

impl core::fmt::Display for CodecError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            CodecError::BadMagic => f.write_str("signature ENCR absente"),
            CodecError::WrongKind { expected, found } => write!(f, "contenu {found}, attendu {expected}"),
            CodecError::UnsupportedVersion(v) => write!(f, "version de format {v} non prise en charge"),
            CodecError::Postcard(e) => write!(f, "données invalides : {e}"),
        }
    }
}

impl std::error::Error for CodecError {}

impl From<postcard::Error> for CodecError {
    fn from(e: postcard::Error) -> Self {
        CodecError::Postcard(e.to_string())
    }
}

/// Encode une valeur sans enveloppe.
pub fn to_bytes<T: Serialize + ?Sized>(value: &T) -> Vec<u8> {
    postcard::to_allocvec(value).expect("la sérialisation postcard vers un Vec ne peut pas échouer")
}

/// Décode une valeur sans enveloppe.
pub fn from_bytes<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, CodecError> {
    Ok(postcard::from_bytes(bytes)?)
}

/// Encode avec enveloppe.
pub fn wrap<T: Serialize + ?Sized>(kind: ContentKind, value: &T) -> Vec<u8> {
    let mut out = Vec::with_capacity(64);
    out.extend_from_slice(&MAGIC);
    out.push(kind as u8);
    out.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    postcard::to_extend(value, out).expect("la sérialisation postcard vers un Vec ne peut pas échouer")
}

/// Décode une enveloppe.
pub fn unwrap<T: DeserializeOwned>(kind: ContentKind, bytes: &[u8]) -> Result<T, CodecError> {
    if bytes.len() < 7 || bytes[..4] != MAGIC {
        return Err(CodecError::BadMagic);
    }
    if bytes[4] != kind as u8 {
        return Err(CodecError::WrongKind { expected: kind as u8, found: bytes[4] });
    }
    let v = u16::from_le_bytes([bytes[5], bytes[6]]);
    if v != FORMAT_VERSION {
        return Err(CodecError::UnsupportedVersion(v));
    }
    from_bytes(&bytes[7..])
}

/// Encode une op (sans enveloppe).
pub fn encode_op(op: &Op) -> Vec<u8> {
    to_bytes(op)
}

/// Décode une op (sans enveloppe).
pub fn decode_op(bytes: &[u8]) -> Result<Op, CodecError> {
    from_bytes(bytes)
}

/// Encode un lot d'ops (avec enveloppe).
pub fn encode_ops<'a>(ops: impl IntoIterator<Item = &'a Op>) -> Vec<u8> {
    let v: Vec<&Op> = ops.into_iter().collect();
    wrap(ContentKind::Ops, &v)
}

/// Décode un lot d'ops.
pub fn decode_ops(bytes: &[u8]) -> Result<Vec<Op>, CodecError> {
    unwrap(ContentKind::Ops, bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::{InkProps, PlacementProps};
    use crate::ids::{OpId, SiteId};
    use crate::op::Payload;

    #[test]
    fn op_roundtrip_and_envelope() {
        let op = Op {
            id: OpId::new(SiteId(3), 1234),
            seq: 7,
            client_time: 1_700_000_000_000,
            server_time: None,
            audio_time: Some(42_000),
            transient: None,
            payload: Payload::CreateInk { placement: PlacementProps::default(), props: InkProps::default().into() },
        };
        let b = encode_op(&op);
        assert_eq!(decode_op(&b).unwrap(), op);
        let batch = encode_ops([&op, &op]);
        assert_eq!(decode_ops(&batch).unwrap().len(), 2);
        assert_eq!(decode_ops(&b), Err(CodecError::BadMagic));
        let mut bad = batch.clone();
        bad[5] = 99;
        assert_eq!(decode_ops(&bad), Err(CodecError::UnsupportedVersion(99)));
        let mut wrong = batch;
        wrong[4] = ContentKind::Snapshot as u8;
        assert!(matches!(decode_ops(&wrong), Err(CodecError::WrongKind { .. })));
    }
}
