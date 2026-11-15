//! Lecteur SQLite minimal, en lecture seule et 100 % Rust, pour les paquets Anki sur `wasm32`
//! (pas de SQLite natif dans le navigateur). Il ne sait que parcourir les **arbres B de tables**
//! (pages 5 et 13), suivre les pages de débordement et décoder les enregistrements : assez pour
//! lire `sqlite_master` puis la table `notes` d'une collection Anki. Format de fichier :
//! <https://www.sqlite.org/fileformat2.html>. Ni index, ni journal WAL, ni écriture.

/// Valeur d'une colonne.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// NULL (ou alias de l'identifiant de ligne).
    Null,
    /// Entier.
    Int(i64),
    /// Réel.
    Real(f64),
    /// Texte.
    Text(String),
    /// Octets.
    Blob(Vec<u8>),
}

impl Value {
    /// Texte, si la valeur en est un.
    pub fn as_text(&self) -> Option<&str> {
        match self {
            Value::Text(s) => Some(s),
            _ => None,
        }
    }
    /// Entier, si la valeur en est un.
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(i) => Some(*i),
            _ => None,
        }
    }
}

/// Ligne : identifiant de ligne et colonnes.
pub type Row = (i64, Vec<Value>);

/// Base ouverte en mémoire.
pub struct Db<'a> {
    data: &'a [u8],
    page_size: usize,
    usable: usize,
    utf16: Option<bool>,
}

fn err(m: &str) -> String {
    format!("SQLite : {m}")
}

fn u16be(b: &[u8], o: usize) -> Result<usize, String> {
    b.get(o..o + 2).map(|x| u16::from_be_bytes([x[0], x[1]]) as usize).ok_or_else(|| err("page tronquée"))
}

fn u32be(b: &[u8], o: usize) -> Result<usize, String> {
    b.get(o..o + 4).map(|x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]) as usize).ok_or_else(|| err("page tronquée"))
}

/// Entier variable (1 à 9 octets) : valeur et longueur.
fn varint(b: &[u8], o: usize) -> Result<(u64, usize), String> {
    let mut v: u64 = 0;
    for i in 0..9 {
        let c = *b.get(o + i).ok_or_else(|| err("entier variable tronqué"))?;
        if i == 8 {
            return Ok(((v << 8) | c as u64, 9));
        }
        v = (v << 7) | (c & 0x7f) as u64;
        if c & 0x80 == 0 {
            return Ok((v, i + 1));
        }
    }
    unreachable!()
}

impl<'a> Db<'a> {
    /// Ouvre une base (fichier SQLite complet en mémoire).
    pub fn open(data: &'a [u8]) -> Result<Self, String> {
        if data.len() < 100 || &data[..16] != b"SQLite format 3\0" {
            return Err(err("en-tête absent"));
        }
        let ps = u16be(data, 16)?;
        let page_size = if ps == 1 { 65536 } else { ps };
        if !page_size.is_power_of_two() || page_size < 512 {
            return Err(err("taille de page invalide"));
        }
        let usable = page_size - data[20] as usize;
        let utf16 = match u32be(data, 56)? {
            2 => Some(false),
            3 => Some(true),
            _ => None,
        };
        Ok(Db { data, page_size, usable, utf16 })
    }

    fn page(&self, n: usize) -> Result<&'a [u8], String> {
        if n == 0 {
            return Err(err("page 0"));
        }
        let start = (n - 1) * self.page_size;
        self.data.get(start..start + self.page_size).ok_or_else(|| err("page hors du fichier"))
    }

    /// Toutes les lignes d'une table (racine `root`), dans l'ordre des identifiants.
    pub fn table(&self, root: usize) -> Result<Vec<Row>, String> {
        let mut out = Vec::new();
        self.walk(root, &mut out, 0)?;
        Ok(out)
    }

    fn walk(&self, n: usize, out: &mut Vec<Row>, depth: usize) -> Result<(), String> {
        if depth > 64 {
            return Err(err("arbre trop profond (fichier corrompu ?)"));
        }
        let page = self.page(n)?;
        let h = if n == 1 { 100 } else { 0 };
        let kind = *page.get(h).ok_or_else(|| err("page vide"))?;
        let cells = u16be(page, h + 3)?;
        match kind {
            5 => {
                let ptrs = h + 12;
                for i in 0..cells {
                    let c = u16be(page, ptrs + i * 2)?;
                    self.walk(u32be(page, c)?, out, depth + 1)?;
                }
                self.walk(u32be(page, h + 8)?, out, depth + 1)
            }
            13 => {
                let ptrs = h + 8;
                for i in 0..cells {
                    let c = u16be(page, ptrs + i * 2)?;
                    let (size, a) = varint(page, c)?;
                    let (rowid, b) = varint(page, c + a)?;
                    let payload = self.payload(page, c + a + b, size as usize)?;
                    out.push((rowid as i64, self.record(&payload)?));
                }
                Ok(())
            }
            _ => Err(err("page de table attendue")),
        }
    }

    /// Charge utile d'une cellule de feuille de table (avec ses pages de débordement).
    fn payload(&self, page: &[u8], at: usize, size: usize) -> Result<Vec<u8>, String> {
        let u = self.usable;
        let x = u - 35;
        let local = if size <= x {
            size
        } else {
            let m = (u - 12) * 32 / 255 - 23;
            let k = m + (size - m) % (u - 4);
            if k <= x {
                k
            } else {
                m
            }
        };
        let mut out = page.get(at..at + local).ok_or_else(|| err("cellule tronquée"))?.to_vec();
        let mut next = if local < size { u32be(page, at + local)? } else { 0 };
        let mut guard = 0;
        while out.len() < size {
            guard += 1;
            if next == 0 || guard > 1_000_000 {
                return Err(err("débordement interrompu"));
            }
            let p = self.page(next)?;
            next = u32be(p, 0)?;
            let take = (size - out.len()).min(u - 4);
            out.extend_from_slice(p.get(4..4 + take).ok_or_else(|| err("page de débordement tronquée"))?);
        }
        Ok(out)
    }

    fn text(&self, b: &[u8]) -> String {
        match self.utf16 {
            None => String::from_utf8_lossy(b).into_owned(),
            Some(be) => {
                let units: Vec<u16> = b.chunks_exact(2).map(|c| if be { u16::from_be_bytes([c[0], c[1]]) } else { u16::from_le_bytes([c[0], c[1]]) }).collect();
                String::from_utf16_lossy(&units)
            }
        }
    }

    fn record(&self, p: &[u8]) -> Result<Vec<Value>, String> {
        let (hlen, mut o) = varint(p, 0)?;
        let hlen = hlen as usize;
        let mut types = Vec::new();
        while o < hlen {
            let (t, n) = varint(p, o)?;
            types.push(t);
            o += n;
        }
        let mut at = hlen;
        let mut vals = Vec::with_capacity(types.len());
        let int = |b: &[u8]| -> i64 {
            let mut v: i64 = if b.first().is_some_and(|x| x & 0x80 != 0) { -1 } else { 0 };
            for x in b {
                v = (v << 8) | *x as i64;
            }
            v
        };
        for t in types {
            let len = match t {
                0 | 8 | 9 | 10 | 11 => 0,
                1 => 1,
                2 => 2,
                3 => 3,
                4 => 4,
                5 => 6,
                6 | 7 => 8,
                n if n >= 12 => ((n - 12) / 2) as usize,
                _ => 0,
            };
            let b = p.get(at..at + len).ok_or_else(|| err("enregistrement tronqué"))?;
            at += len;
            vals.push(match t {
                0 | 10 | 11 => Value::Null,
                1..=6 => Value::Int(int(b)),
                7 => Value::Real(f64::from_bits(u64::from_be_bytes(b.try_into().map_err(|_| err("réel"))?))),
                8 => Value::Int(0),
                9 => Value::Int(1),
                n if n % 2 == 0 => Value::Blob(b.to_vec()),
                _ => Value::Text(self.text(b)),
            });
        }
        Ok(vals)
    }

    /// Racine et instruction `CREATE` d'une table de `sqlite_master`.
    pub fn find_table(&self, name: &str) -> Result<Option<(usize, String)>, String> {
        for (_, cols) in self.table(1)? {
            let is_table = cols.first().and_then(Value::as_text) == Some("table");
            let n = cols.get(1).and_then(Value::as_text);
            if is_table && n.is_some_and(|n| n.eq_ignore_ascii_case(name)) {
                let root = cols.get(3).and_then(Value::as_int).unwrap_or(0) as usize;
                let sql = cols.get(4).and_then(Value::as_text).unwrap_or_default().to_string();
                return Ok(Some((root, sql)));
            }
        }
        Ok(None)
    }
}

/// Rang de la colonne `col` dans une instruction `CREATE TABLE t (a …, b …, …)` (contraintes de
/// table ignorées). Une colonne `INTEGER PRIMARY KEY` est un alias de l'identifiant de ligne :
/// sa valeur stockée est NULL.
pub fn column_index(sql: &str, col: &str) -> Option<(usize, bool)> {
    let body = &sql[sql.find('(')? + 1..sql.rfind(')')?];
    let mut depth = 0;
    let mut parts = Vec::new();
    let mut cur = String::new();
    for ch in body.chars() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(std::mem::take(&mut cur));
                continue;
            }
            _ => {}
        }
        cur.push(ch);
    }
    parts.push(cur);
    let mut i = 0;
    for p in parts {
        let p = p.trim();
        let first = p.split_whitespace().next().unwrap_or("").trim_matches(|c| c == '"' || c == '`' || c == '[' || c == ']');
        let upper = first.to_ascii_uppercase();
        if matches!(upper.as_str(), "PRIMARY" | "UNIQUE" | "CHECK" | "FOREIGN" | "CONSTRAINT") {
            continue;
        }
        if first.eq_ignore_ascii_case(col) {
            let rest = p.to_ascii_uppercase();
            let alias = rest.contains("INTEGER") && rest.contains("PRIMARY KEY");
            return Some((i, alias));
        }
        i += 1;
    }
    None
}

/// Champs `flds` de la table `notes` d'une collection Anki, par identifiant croissant.
pub fn anki_note_fields(db: &[u8]) -> Result<Vec<String>, String> {
    let db = Db::open(db)?;
    let (root, sql) = db.find_table("notes")?.ok_or_else(|| err("table notes absente"))?;
    let (idx, _) = column_index(&sql, "flds").ok_or_else(|| err("colonne flds absente"))?;
    Ok(db.table(root)?.into_iter().filter_map(|(_, cols)| cols.get(idx).and_then(Value::as_text).map(str::to_owned)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varints() {
        assert_eq!(varint(&[0x7f], 0).unwrap(), (0x7f, 1));
        assert_eq!(varint(&[0x81, 0x00], 0).unwrap(), (128, 2));
        assert_eq!(varint(&[0xff; 9], 0).unwrap().1, 9);
    }

    #[test]
    fn columns() {
        let sql = "CREATE TABLE notes (\n id integer primary key,\n guid text not null,\n mid integer not null,\n flds text not null, sfld integer, data text, UNIQUE(guid))";
        assert_eq!(column_index(sql, "flds"), Some((3, false)));
        assert_eq!(column_index(sql, "id"), Some((0, true)));
        assert_eq!(column_index(sql, "absent"), None);
    }

    /// Même résultat que SQLite lui-même, sur des bases construites par rusqlite (petites
    /// lignes, débordements, plusieurs niveaux d'arbre, tailles de page variées).
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn matches_rusqlite() {
        for page_size in [512usize, 1024, 4096, 65536] {
            let mut conn = rusqlite::Connection::open_in_memory().unwrap();
            conn.execute_batch(&format!("PRAGMA page_size = {page_size};")).unwrap();
            conn.execute_batch("CREATE TABLE col (id integer primary key, x text); CREATE TABLE notes (id integer primary key, guid text not null, mid integer not null, mod integer, usn integer, tags text, flds text not null, sfld integer, csum integer, flags integer, data text);").unwrap();
            let mut expected = Vec::new();
            for i in 0..1500i64 {
                let len = match i % 7 {
                    0 => 3000,
                    1 => 70_000,
                    _ => (i % 50) as usize,
                };
                let flds = format!("recto {i} é{}\x1fverso {i}", "x".repeat(len));
                conn.execute("INSERT INTO notes (id, guid, mid, mod, usn, tags, flds, sfld, csum, flags, data) VALUES (?1, ?2, 1, 2, -1, '', ?3, 0, 0, 0, '')", rusqlite::params![1_000_000 + i * 3, format!("g{i}"), flds]).unwrap();
                expected.push(flds);
            }
            let bytes = conn.serialize("main").unwrap().to_vec();
            assert_eq!(anki_note_fields(&bytes).unwrap(), expected, "page {page_size}");
        }
    }
}
