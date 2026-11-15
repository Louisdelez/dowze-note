//! Identifiants : sites, horloges de Lamport, identifiants d'éléments de séquence, UUID et empreintes
//! d'assets.

use core::fmt;
use serde::{Deserialize, Serialize};

/// Identifiant d'un site (un appareil / une session d'édition) dans une note.
///
/// Chaque replica qui écrit dans une note reçoit un site distinct, attribué par le serveur.
/// [`SiteId::SERVER`] est réservé aux ops émises par le serveur (par exemple
/// [`Payload::AssetPersisted`](crate::op::Payload::AssetPersisted)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct SiteId(pub u16);

impl SiteId {
    /// Site réservé au serveur.
    pub const SERVER: SiteId = SiteId(u16::MAX);
    /// Premier site **provisoire** : plage `[0xF000, 0xFFF0)` réservée aux sessions d'édition
    /// d'un appareil qui n'a pas encore de réplica pour la note. Le serveur n'attribue jamais de
    /// réplica dans cette plage, et une op provisoire n'est jamais envoyée : elle est réécrite sur
    /// le réplica ([`crate::resite`]) avant tout envoi.
    pub const PROVISIONAL_START: u16 = 0xF000;
    /// Fin (exclue) de la plage provisoire.
    pub const PROVISIONAL_END: u16 = 0xFFF0;

    /// Vrai pour un site de la plage provisoire.
    pub const fn is_provisional(self) -> bool {
        self.0 >= Self::PROVISIONAL_START && self.0 < Self::PROVISIONAL_END
    }

    /// Site provisoire n° `n` (modulo la taille de la plage).
    pub const fn provisional(n: u32) -> SiteId {
        SiteId(Self::PROVISIONAL_START + (n % (Self::PROVISIONAL_END - Self::PROVISIONAL_START) as u32) as u16)
    }
}

impl fmt::Display for SiteId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "s{}", self.0)
    }
}

/// Identifiant d'op : horloge de Lamport `(counter, site)`.
///
/// L'ordre total est d'abord le compteur, puis le site : c'est l'ordre utilisé par tous les
/// registres « dernier écrivain gagnant » (LWW) et par l'intégration RGA. Un site produit toujours
/// des compteurs strictement croissants, et un compteur local est toujours supérieur à celui de
/// toutes les ops déjà vues (propriété de Lamport), ce qui garantit qu'un élément inséré a un
/// identifiant supérieur à celui de son ancre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct OpId {
    /// Compteur de Lamport.
    pub counter: u32,
    /// Site émetteur.
    pub site: SiteId,
}

impl OpId {
    /// Identifiant nul, inférieur à tout identifiant réel (compteur 0, site 0).
    pub const ZERO: OpId = OpId { counter: 0, site: SiteId(0) };

    /// Construit un identifiant.
    pub const fn new(site: SiteId, counter: u32) -> Self {
        OpId { counter, site }
    }

    /// Premier élément de séquence créé par cette op (`index` 0).
    pub const fn item(self, index: u32) -> ItemId {
        ItemId { op: self, index }
    }
}

impl Ord for OpId {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.counter.cmp(&other.counter).then(self.site.cmp(&other.site))
    }
}

impl PartialOrd for OpId {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for OpId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}@{}", self.counter, self.site)
    }
}

/// Identifiant d'un élément de séquence : l'op qui l'a créé et son rang dans cette op.
///
/// Une op `InsertText` de *n* caractères crée les éléments `(op, 0) … (op, n-1)` ; une op
/// `CreatePages` de *n* pages crée `(op, 0) … (op, n-1)`. L'ordre total est celui de l'op, puis
/// du rang.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct ItemId {
    /// Op créatrice.
    pub op: OpId,
    /// Rang dans l'op.
    pub index: u32,
}

impl ItemId {
    /// Construit un identifiant d'élément.
    pub const fn new(op: OpId, index: u32) -> Self {
        ItemId { op, index }
    }
}

impl fmt::Display for ItemId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.op, self.index)
    }
}

/// Identifiant d'une entité du canevas (trait, forme, bloc, connecteur, groupe, enregistrement,
/// commentaire, cellule de tableau) : l'identifiant de l'op qui l'a créée.
pub type EntityId = OpId;
/// Identifiant d'une page (élément de la séquence des pages).
pub type PageId = ItemId;
/// Identifiant d'un caractère (élément d'une séquence de texte).
pub type CharId = ItemId;
/// Identifiant d'une ligne ou d'une colonne de tableau.
pub type AxisId = ItemId;

/// UUID 128 bits (identifiant de note, d'utilisateur…). Généré par l'hôte : ce crate ne tire
/// aucun aléa lui-même (déterminisme, compatibilité wasm).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct Uuid(pub u128);

impl Uuid {
    /// UUID nul.
    pub const NIL: Uuid = Uuid(0);

    /// Construit un UUID v4 à partir de 16 octets aléatoires fournis par l'hôte.
    pub fn from_random_bytes(mut bytes: [u8; 16]) -> Self {
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        Uuid(u128::from_be_bytes(bytes))
    }

    /// Moitiés basse et haute (correspondance avec les structures `{bitsLow, bitsHigh}`).
    pub fn to_halves(self) -> (u64, u64) {
        (self.0 as u64, (self.0 >> 64) as u64)
    }

    /// Reconstruit depuis les moitiés basse et haute.
    pub fn from_halves(low: u64, high: u64) -> Self {
        Uuid(((high as u128) << 64) | low as u128)
    }
}

impl fmt::Display for Uuid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let b = self.0.to_be_bytes();
        for (i, byte) in b.iter().enumerate() {
            if matches!(i, 4 | 6 | 8 | 10) {
                f.write_str("-")?;
            }
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

/// Empreinte SHA-512 d'un asset (PDF, image, audio), en 8 mots de 64 bits.
///
/// Les assets sont adressés par leur contenu ; le calcul du hash est fait par l'hôte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct AssetHash(pub [u64; 8]);

impl AssetHash {
    /// Construit depuis les 64 octets du condensat (gros-boutiste, ordre de `sha512`).
    pub fn from_bytes(bytes: &[u8; 64]) -> Self {
        let mut words = [0u64; 8];
        for (i, w) in words.iter_mut().enumerate() {
            let mut chunk = [0u8; 8];
            chunk.copy_from_slice(&bytes[i * 8..i * 8 + 8]);
            *w = u64::from_be_bytes(chunk);
        }
        AssetHash(words)
    }

    /// Les 64 octets du condensat.
    pub fn to_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        for (i, w) in self.0.iter().enumerate() {
            out[i * 8..i * 8 + 8].copy_from_slice(&w.to_be_bytes());
        }
        out
    }
}

impl fmt::Display for AssetHash {
    /// Hexadécimal sur 128 caractères (nom de fichier des assets).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for w in self.0 {
            write!(f, "{w:016x}")?;
        }
        Ok(())
    }
}

/// Hachage rapide et déterministe (FxHash) pour les index internes. Pas de graine aléatoire :
/// identique sur toutes les plateformes, y compris `wasm32-unknown-unknown`.
#[derive(Default, Clone, Copy)]
pub(crate) struct FxHasher {
    hash: u64,
}

const FX_SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;

impl FxHasher {
    #[inline]
    fn add(&mut self, word: u64) {
        self.hash = (self.hash.rotate_left(5) ^ word).wrapping_mul(FX_SEED);
    }
}

impl core::hash::Hasher for FxHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut buf = [0u8; 8];
            buf[..chunk.len()].copy_from_slice(chunk);
            self.add(u64::from_le_bytes(buf));
        }
    }
    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u16(&mut self, i: u16) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.hash
    }
}

/// `HashMap` à hachage déterministe.
pub(crate) type FxHashMap<K, V> =
    std::collections::HashMap<K, V, core::hash::BuildHasherDefault<FxHasher>>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn op_order_is_counter_then_site() {
        let a = OpId::new(SiteId(9), 1);
        let b = OpId::new(SiteId(1), 2);
        let c = OpId::new(SiteId(2), 2);
        assert!(a < b && b < c);
        assert!(a.item(5) < b.item(0));
        assert!(b.item(0) < b.item(1));
    }

    #[test]
    fn uuid_roundtrip_and_display() {
        let u = Uuid::from_random_bytes([0xab; 16]);
        let (l, h) = u.to_halves();
        assert_eq!(Uuid::from_halves(l, h), u);
        let s = u.to_string();
        assert_eq!(s.len(), 36);
        assert_eq!(&s[14..15], "4");
    }

    #[test]
    fn asset_hash_bytes_roundtrip() {
        let mut bytes = [0u8; 64];
        for (i, b) in bytes.iter_mut().enumerate() {
            *b = i as u8;
        }
        let h = AssetHash::from_bytes(&bytes);
        assert_eq!(h.to_bytes(), bytes);
        assert_eq!(h.to_string().len(), 128);
        assert!(h.to_string().starts_with("0001020304050607"));
    }
}
