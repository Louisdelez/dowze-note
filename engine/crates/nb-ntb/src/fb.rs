//! FlatBuffers minimal, écrit pour le journal `.ntb` (`docs/specs/format-ntb.md` §2).
//!
//! * Lecture : accès paresseux aux tables, vtables, scalaires facultatifs, structs en ligne,
//!   chaînes, vecteurs et unions (y compris les unions de **structs**, que `flatc` ne sait pas
//!   produire). Chaque accès contrôle les bornes du tampon, et seulement elles : un struct peut
//!   se trouver au-delà de la « taille d'objet » annoncée (§2.4).
//! * Écriture : on construit un arbre de [`TableNode`], puis [`finish`] le sérialise **d'avant en
//!   arrière** (chaque parent avant ses enfants, références `u32` positives), avec alignement
//!   naturel des scalaires et des structs, et vtables partagées. La sortie est déterministe.

use std::collections::HashMap;

/// Erreur de lecture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FbError {
    /// Position dans le tampon.
    pub pos: usize,
    /// Description.
    pub what: &'static str,
}

impl core::fmt::Display for FbError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} (octet {})", self.what, self.pos)
    }
}

impl std::error::Error for FbError {}

/// Résultat de lecture.
pub type FbResult<T> = Result<T, FbError>;

fn err<T>(pos: usize, what: &'static str) -> FbResult<T> {
    Err(FbError { pos, what })
}

fn slice(buf: &[u8], pos: usize, len: usize) -> FbResult<&[u8]> {
    buf.get(pos..pos.checked_add(len).ok_or(FbError { pos, what: "dépassement" })?)
        .ok_or(FbError { pos, what: "lecture hors du tampon" })
}

fn read_u32(buf: &[u8], pos: usize) -> FbResult<u32> {
    let s = slice(buf, pos, 4)?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn read_u16(buf: &[u8], pos: usize) -> FbResult<u16> {
    let s = slice(buf, pos, 2)?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

/// Table en lecture.
#[derive(Clone, Copy, Debug)]
pub struct Table<'a> {
    buf: &'a [u8],
    pos: usize,
    vt: usize,
    vt_len: usize,
}

/// Racine d'un tampon.
pub fn root(buf: &[u8]) -> FbResult<Table<'_>> {
    let off = read_u32(buf, 0)? as usize;
    Table::at(buf, off)
}

/// Scalaire petit-boutiste lisible depuis le tampon.
pub trait Scalar: Sized + Copy {
    /// Taille en octets.
    const SIZE: usize;
    /// Décode.
    fn from_le(b: &[u8]) -> Self;
}

macro_rules! scalar {
    ($($t:ty),*) => {$(
        impl Scalar for $t {
            const SIZE: usize = core::mem::size_of::<$t>();
            fn from_le(b: &[u8]) -> Self {
                let mut a = [0u8; core::mem::size_of::<$t>()];
                a.copy_from_slice(&b[..Self::SIZE]);
                <$t>::from_le_bytes(a)
            }
        }
    )*};
}
scalar!(u8, i8, u16, i16, u32, i32, u64, i64, f32);

impl<'a> Table<'a> {
    /// Table à la position absolue `pos`.
    pub fn at(buf: &'a [u8], pos: usize) -> FbResult<Table<'a>> {
        let s = i32::from_le_bytes(slice(buf, pos, 4)?.try_into().expect("4 octets"));
        let vt = (pos as i64 - s as i64).try_into().map_err(|_| FbError { pos, what: "vtable hors du tampon" })?;
        let vt_len = read_u16(buf, vt)? as usize;
        if vt_len < 4 || vt_len % 2 != 0 {
            return err(vt, "vtable mal formée");
        }
        slice(buf, vt, vt_len)?;
        Ok(Table { buf, pos, vt, vt_len })
    }

    /// Position absolue de la table.
    pub fn pos(&self) -> usize {
        self.pos
    }

    /// Nombre d'emplacements décrits par la vtable.
    pub fn slot_count(&self) -> usize {
        (self.vt_len - 4) / 2
    }

    fn field(&self, slot: u16) -> FbResult<Option<usize>> {
        let at = 4 + 2 * slot as usize;
        if at + 2 > self.vt_len {
            return Ok(None);
        }
        let off = read_u16(self.buf, self.vt + at)? as usize;
        Ok((off != 0).then_some(self.pos + off))
    }

    /// Scalaire facultatif.
    pub fn get<T: Scalar>(&self, slot: u16) -> FbResult<Option<T>> {
        match self.field(slot)? {
            Some(p) => Ok(Some(T::from_le(slice(self.buf, p, T::SIZE)?))),
            None => Ok(None),
        }
    }

    /// Scalaire avec valeur par défaut.
    pub fn get_or<T: Scalar>(&self, slot: u16, default: T) -> FbResult<T> {
        Ok(self.get(slot)?.unwrap_or(default))
    }

    /// Booléen facultatif (tout octet non nul vaut vrai).
    pub fn bool(&self, slot: u16) -> FbResult<Option<bool>> {
        Ok(self.get::<u8>(slot)?.map(|v| v != 0))
    }

    /// Struct en ligne de `size` octets.
    pub fn strukt(&self, slot: u16, size: usize) -> FbResult<Option<&'a [u8]>> {
        match self.field(slot)? {
            Some(p) => Ok(Some(slice(self.buf, p, size)?)),
            None => Ok(None),
        }
    }

    fn reference(&self, slot: u16) -> FbResult<Option<usize>> {
        match self.field(slot)? {
            Some(p) => {
                let rel = read_u32(self.buf, p)? as usize;
                Ok(Some(p.checked_add(rel).ok_or(FbError { pos: p, what: "référence invalide" })?))
            }
            None => Ok(None),
        }
    }

    /// Sous-table.
    pub fn table(&self, slot: u16) -> FbResult<Option<Table<'a>>> {
        self.reference(slot)?.map(|p| Table::at(self.buf, p)).transpose()
    }

    /// Chaîne UTF-8.
    pub fn string(&self, slot: u16) -> FbResult<Option<&'a str>> {
        let Some(p) = self.reference(slot)? else { return Ok(None) };
        let len = read_u32(self.buf, p)? as usize;
        let bytes = slice(self.buf, p + 4, len)?;
        core::str::from_utf8(bytes).map(Some).map_err(|_| FbError { pos: p, what: "chaîne non UTF-8" })
    }

    /// Vecteur d'octets (`[ubyte]`).
    pub fn bytes(&self, slot: u16) -> FbResult<Option<&'a [u8]>> {
        let Some(p) = self.reference(slot)? else { return Ok(None) };
        let len = read_u32(self.buf, p)? as usize;
        Ok(Some(slice(self.buf, p + 4, len)?))
    }

    /// Vecteur d'éléments de taille fixe (structs ou scalaires), éléments de `size` octets.
    pub fn structs(&self, slot: u16, size: usize) -> FbResult<Option<Vec<&'a [u8]>>> {
        let Some(p) = self.reference(slot)? else { return Ok(None) };
        let n = read_u32(self.buf, p)? as usize;
        let data = slice(self.buf, p + 4, n.checked_mul(size).ok_or(FbError { pos: p, what: "vecteur trop long" })?)?;
        Ok(Some(data.chunks_exact(size).collect()))
    }

    /// Vecteur de scalaires.
    pub fn scalars<T: Scalar>(&self, slot: u16) -> FbResult<Option<Vec<T>>> {
        Ok(self.structs(slot, T::SIZE)?.map(|v| v.into_iter().map(T::from_le).collect()))
    }

    /// Vecteur de tables.
    pub fn tables(&self, slot: u16) -> FbResult<Option<Vec<Table<'a>>>> {
        let Some(p) = self.reference(slot)? else { return Ok(None) };
        let n = read_u32(self.buf, p)? as usize;
        let mut out = Vec::with_capacity(n.min(1 << 16));
        for i in 0..n {
            let at = p + 4 + 4 * i;
            let rel = read_u32(self.buf, at)? as usize;
            out.push(Table::at(self.buf, at + rel)?);
        }
        Ok(Some(out))
    }

    /// Union : discriminant (emplacement `slot - 1`) et position absolue de la valeur.
    pub fn union(&self, slot: u16) -> FbResult<Option<(u8, usize)>> {
        let kind = self.get::<u8>(slot - 1)?.unwrap_or(0);
        if kind == 0 {
            return Ok(None);
        }
        Ok(self.reference(slot)?.map(|p| (kind, p)))
    }

    /// Table à une position absolue du même tampon (valeur d'union).
    pub fn table_at(&self, pos: usize) -> FbResult<Table<'a>> {
        Table::at(self.buf, pos)
    }

    /// Struct hors ligne (valeur d'union de structs).
    pub fn struct_at(&self, pos: usize, size: usize) -> FbResult<&'a [u8]> {
        slice(self.buf, pos, size)
    }
}

// --------------------------------------------------------------------------------- écriture

/// Champ d'une table en construction.
#[derive(Clone, Debug)]
enum Field {
    Inline { data: Vec<u8>, align: usize },
    Ref(Node),
}

/// Valeur hors ligne.
#[derive(Clone, Debug)]
enum Node {
    Table(TableNode),
    Str(String),
    /// Vecteur d'éléments de taille fixe (octets, scalaires, structs).
    Fixed { data: Vec<u8>, count: u32, align: usize },
    Tables(Vec<TableNode>),
    /// Struct hors ligne (union de structs).
    Struct { data: Vec<u8>, align: usize },
}

/// Table en construction.
#[derive(Clone, Debug, Default)]
pub struct TableNode {
    fields: Vec<(u16, Field)>,
}

/// Valeur scalaire encodable.
pub trait ScalarOut: Copy {
    /// Octets petit-boutistes.
    fn le(self) -> Vec<u8>;
}

macro_rules! scalar_out {
    ($($t:ty),*) => {$(
        impl ScalarOut for $t {
            fn le(self) -> Vec<u8> {
                self.to_le_bytes().to_vec()
            }
        }
    )*};
}
scalar_out!(u8, i8, u16, i16, u32, i32, u64, i64, f32);

impl TableNode {
    /// Table vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Vrai si aucun champ n'est présent.
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }

    /// Scalaire.
    pub fn put<T: ScalarOut>(&mut self, slot: u16, v: T) -> &mut Self {
        let data = v.le();
        let align = data.len();
        self.fields.push((slot, Field::Inline { data, align }));
        self
    }

    /// Scalaire facultatif.
    pub fn opt<T: ScalarOut>(&mut self, slot: u16, v: Option<T>) -> &mut Self {
        if let Some(v) = v {
            self.put(slot, v);
        }
        self
    }

    /// Scalaire écrit seulement s'il diffère de la valeur par défaut du schéma.
    pub fn put_ne<T: ScalarOut + PartialEq>(&mut self, slot: u16, v: T, default: T) -> &mut Self {
        if v != default {
            self.put(slot, v);
        }
        self
    }

    /// Booléen facultatif.
    pub fn opt_bool(&mut self, slot: u16, v: Option<bool>) -> &mut Self {
        self.opt(slot, v.map(u8::from))
    }

    /// Struct en ligne.
    pub fn strukt(&mut self, slot: u16, data: Vec<u8>, align: usize) -> &mut Self {
        self.fields.push((slot, Field::Inline { data, align }));
        self
    }

    /// Struct en ligne facultatif.
    pub fn opt_strukt(&mut self, slot: u16, data: Option<Vec<u8>>, align: usize) -> &mut Self {
        if let Some(d) = data {
            self.strukt(slot, d, align);
        }
        self
    }

    /// Sous-table.
    pub fn table(&mut self, slot: u16, t: TableNode) -> &mut Self {
        self.fields.push((slot, Field::Ref(Node::Table(t))));
        self
    }

    /// Sous-table facultative.
    pub fn opt_table(&mut self, slot: u16, t: Option<TableNode>) -> &mut Self {
        if let Some(t) = t {
            self.table(slot, t);
        }
        self
    }

    /// Chaîne.
    pub fn string(&mut self, slot: u16, s: &str) -> &mut Self {
        self.fields.push((slot, Field::Ref(Node::Str(s.to_owned()))));
        self
    }

    /// Chaîne facultative.
    pub fn opt_string(&mut self, slot: u16, s: Option<&str>) -> &mut Self {
        if let Some(s) = s {
            self.string(slot, s);
        }
        self
    }

    /// Vecteur d'octets.
    pub fn bytes(&mut self, slot: u16, b: &[u8]) -> &mut Self {
        self.fields.push((slot, Field::Ref(Node::Fixed { data: b.to_vec(), count: b.len() as u32, align: 1 })));
        self
    }

    /// Vecteur d'octets, omis s'il est vide.
    pub fn bytes_nonempty(&mut self, slot: u16, b: &[u8]) -> &mut Self {
        if !b.is_empty() {
            self.bytes(slot, b);
        }
        self
    }

    /// Vecteur de structs (ou de scalaires) déjà encodés, alignés sur `align`.
    pub fn structs(&mut self, slot: u16, items: &[Vec<u8>], align: usize) -> &mut Self {
        let data: Vec<u8> = items.iter().flatten().copied().collect();
        self.fields.push((slot, Field::Ref(Node::Fixed { data, count: items.len() as u32, align })));
        self
    }

    /// Vecteur de tables.
    pub fn tables(&mut self, slot: u16, items: Vec<TableNode>) -> &mut Self {
        self.fields.push((slot, Field::Ref(Node::Tables(items))));
        self
    }

    /// Union de tables : discriminant en `slot - 1`, valeur en `slot`.
    pub fn union_table(&mut self, slot: u16, kind: u8, t: TableNode) -> &mut Self {
        self.put(slot - 1, kind);
        self.fields.push((slot, Field::Ref(Node::Table(t))));
        self
    }

    /// Union de structs : le struct est écrit hors ligne.
    pub fn union_struct(&mut self, slot: u16, kind: u8, data: Vec<u8>, align: usize) -> &mut Self {
        self.put(slot - 1, kind);
        self.fields.push((slot, Field::Ref(Node::Struct { data, align })));
        self
    }
}

struct Writer {
    buf: Vec<u8>,
    vtables: HashMap<Vec<u8>, usize>,
}

impl Writer {
    fn pad_to(&mut self, align: usize) {
        while self.buf.len() % align != 0 {
            self.buf.push(0);
        }
    }

    fn patch(&mut self, at: usize, target: usize) {
        let rel = (target - at) as u32;
        self.buf[at..at + 4].copy_from_slice(&rel.to_le_bytes());
    }

    fn write_table(&mut self, t: &TableNode) -> usize {
        // Disposition : soffset (4 octets), puis champs triés par alignement décroissant.
        let mut order: Vec<usize> = (0..t.fields.len()).collect();
        let align_of = |f: &Field| match f {
            Field::Inline { align, .. } => *align,
            Field::Ref(_) => 4,
        };
        let size_of = |f: &Field| match f {
            Field::Inline { data, .. } => data.len(),
            Field::Ref(_) => 4,
        };
        order.sort_by(|a, b| align_of(&t.fields[*b].1).cmp(&align_of(&t.fields[*a].1)).then(t.fields[*a].0.cmp(&t.fields[*b].0)));
        let max_align = t.fields.iter().map(|(_, f)| align_of(f)).max().unwrap_or(4).max(4);
        let mut offsets = vec![0usize; t.fields.len()];
        let mut cur = 4usize;
        for &i in &order {
            let a = align_of(&t.fields[i].1);
            cur = cur.div_ceil(a) * a;
            offsets[i] = cur;
            cur += size_of(&t.fields[i].1);
        }
        let obj_size = cur.div_ceil(4) * 4;
        let n_slots = t.fields.iter().map(|(s, _)| *s as usize + 1).max().unwrap_or(0);
        let mut vt = Vec::with_capacity(4 + 2 * n_slots);
        vt.extend_from_slice(&((4 + 2 * n_slots) as u16).to_le_bytes());
        vt.extend_from_slice(&(obj_size as u16).to_le_bytes());
        let mut slots = vec![0u16; n_slots];
        for (i, (s, _)) in t.fields.iter().enumerate() {
            slots[*s as usize] = offsets[i] as u16;
        }
        for s in slots {
            vt.extend_from_slice(&s.to_le_bytes());
        }
        let vt_pos = match self.vtables.get(&vt) {
            Some(p) => *p,
            None => {
                self.pad_to(2);
                let p = self.buf.len();
                self.buf.extend_from_slice(&vt);
                self.vtables.insert(vt, p);
                p
            }
        };
        self.pad_to(max_align);
        let pos = self.buf.len();
        self.buf.resize(pos + obj_size, 0);
        let soff = (pos - vt_pos) as i32;
        self.buf[pos..pos + 4].copy_from_slice(&soff.to_le_bytes());
        let mut refs = Vec::new();
        for (i, (_, f)) in t.fields.iter().enumerate() {
            let at = pos + offsets[i];
            match f {
                Field::Inline { data, .. } => self.buf[at..at + data.len()].copy_from_slice(data),
                Field::Ref(n) => refs.push((at, n)),
            }
        }
        for (at, n) in refs {
            let target = self.write_node(n);
            self.patch(at, target);
        }
        pos
    }

    fn write_node(&mut self, n: &Node) -> usize {
        match n {
            Node::Table(t) => self.write_table(t),
            Node::Str(s) => {
                self.pad_to(4);
                let pos = self.buf.len();
                self.buf.extend_from_slice(&(s.len() as u32).to_le_bytes());
                self.buf.extend_from_slice(s.as_bytes());
                self.buf.push(0);
                pos
            }
            Node::Fixed { data, count, align } => {
                let a = (*align).max(4);
                self.pad_to(4);
                while (self.buf.len() + 4) % a != 0 {
                    self.buf.push(0);
                }
                let pos = self.buf.len();
                self.buf.extend_from_slice(&count.to_le_bytes());
                self.buf.extend_from_slice(data);
                pos
            }
            Node::Tables(items) => {
                self.pad_to(4);
                let pos = self.buf.len();
                self.buf.extend_from_slice(&(items.len() as u32).to_le_bytes());
                let first = self.buf.len();
                self.buf.resize(first + 4 * items.len(), 0);
                for (i, t) in items.iter().enumerate() {
                    let target = self.write_table(t);
                    self.patch(first + 4 * i, target);
                }
                pos
            }
            Node::Struct { data, align } => {
                self.pad_to((*align).max(4));
                let pos = self.buf.len();
                self.buf.extend_from_slice(data);
                pos
            }
        }
    }
}

/// Sérialise une table racine (pas d'identifiant de fichier ni de préfixe de taille).
pub fn finish(root: &TableNode) -> Vec<u8> {
    let mut w = Writer { buf: vec![0; 4], vtables: HashMap::new() };
    let pos = w.write_table(root);
    w.buf[0..4].copy_from_slice(&(pos as u32).to_le_bytes());
    w.pad_to(8);
    w.buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_all_field_kinds() {
        let mut child = TableNode::new();
        child.put(0, 7u32);
        let mut t = TableNode::new();
        t.put(0, 0x1234u16)
            .opt::<u64>(1, Some(u64::MAX - 1))
            .opt::<u32>(2, None)
            .strukt(3, vec![1, 2, 3, 4, 5, 6, 7, 8], 8)
            .string(4, "héllo")
            .bytes(5, &[9, 8, 7])
            .structs(6, &[vec![1, 0, 0, 0], vec![2, 0, 0, 0], vec![3, 0, 0, 0], vec![4, 0, 0, 0]], 4)
            .tables(7, vec![child.clone(), child.clone()])
            .union_table(9, 3, child)
            .union_struct(11, 2, vec![0xAA; 12], 4)
            .put(12, 1.5f32);
        let buf = finish(&t);
        let r = root(&buf).unwrap();
        assert_eq!(r.get::<u16>(0).unwrap(), Some(0x1234));
        assert_eq!(r.get::<u64>(1).unwrap(), Some(u64::MAX - 1));
        assert_eq!(r.get::<u32>(2).unwrap(), None);
        assert_eq!(r.strukt(3, 8).unwrap().unwrap(), &[1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(r.string(4).unwrap(), Some("héllo"));
        assert_eq!(r.bytes(5).unwrap(), Some(&[9u8, 8, 7][..]));
        assert_eq!(r.scalars::<u32>(6).unwrap(), Some(vec![1, 2, 3, 4]));
        let tabs = r.tables(7).unwrap().unwrap();
        assert_eq!(tabs.len(), 2);
        assert_eq!(tabs[1].get::<u32>(0).unwrap(), Some(7));
        let (k, p) = r.union(9).unwrap().unwrap();
        assert_eq!(k, 3);
        assert_eq!(r.table_at(p).unwrap().get::<u32>(0).unwrap(), Some(7));
        let (k, p) = r.union(11).unwrap().unwrap();
        assert_eq!(k, 2);
        assert_eq!(r.struct_at(p, 12).unwrap(), &[0xAA; 12]);
        assert_eq!(r.get::<f32>(12).unwrap(), Some(1.5));
        assert_eq!(r.get::<u8>(40).unwrap(), None); // au-delà de la vtable
        // Déterminisme et partage des vtables.
        assert_eq!(finish(&t), buf);
    }

    #[test]
    fn bounds_are_checked() {
        assert!(root(&[]).is_err());
        assert!(root(&[200, 0, 0, 0]).is_err());
        let mut t = TableNode::new();
        t.string(0, "abc");
        let mut buf = finish(&t);
        let n = buf.len();
        buf.truncate(n - 8);
        let r = root(&buf);
        assert!(r.is_err() || r.unwrap().string(0).is_err());
    }
}
