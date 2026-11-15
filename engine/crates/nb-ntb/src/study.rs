//! Import et export de cartes d'étude : saisie manuelle, TXT, CSV, paquets Anki `.apkg`.
//!
//! Formats acceptés (inventaire §13, « Import de flashcards ») :
//!
//! * **saisie manuelle** : terme et définition séparés par une tabulation ou une virgule ; cartes
//!   séparées par un retour à la ligne ou un point-virgule ;
//! * **TXT** (export texte d'Anki) : une carte par ligne, champs séparés par une tabulation, en-têtes
//!   `#separator:…`, `#html:…` reconnus ;
//! * **CSV** (RFC 4180, séparateur détecté parmi `,` `;` tabulation) : deux premières colonnes ;
//! * **APKG** (Anki) : base SQLite `collection.anki2` / `collection.anki21`, ou
//!   `collection.anki21b` compressée en zstd ; deux premiers champs de chaque note, HTML réduit à
//!   du texte, textes à trous `{{c1::…}}` convertis ; ni audio ni images. Natif : `rusqlite` ;
//!   `wasm32` : lecteur SQLite minimal en lecture seule ([`crate::sqlite_read`]).
//!
//! Les plans sans Plus/Pro sont limités à [`FREE_IMPORT_CARD_LIMIT`] cartes importées
//! (`offres-quotas.md`) ; le serveur reste l'arbitre (`learnQuotaExceeded`).

use nb_model::ids::EntityId;
use nb_model::note::Note;
use nb_model::state::NoteState;
use nb_model::study::{CardFace, CardOrigin, CardProps, DeckProps};

/// Limite d'import des plans sans Plus/Pro.
pub const FREE_IMPORT_CARD_LIMIT: usize = 3000;

/// Carte lue dans un fichier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedCard {
    /// Recto.
    pub front: String,
    /// Verso.
    pub back: String,
}

/// Format d'import.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StudyFormat {
    /// Saisie manuelle.
    Manual,
    /// Texte Anki.
    Txt,
    /// CSV.
    Csv,
    /// Paquet Anki.
    Apkg,
}

impl StudyFormat {
    /// Format d'après l'extension du fichier.
    pub fn from_file_name(name: &str) -> Option<Self> {
        let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
        Some(match ext.as_str() {
            "txt" => StudyFormat::Txt,
            "csv" | "tsv" => StudyFormat::Csv,
            "apkg" | "colpkg" => StudyFormat::Apkg,
            _ => return None,
        })
    }
}

/// Erreur d'import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StudyImportError {
    /// Aucune carte trouvée.
    Empty,
    /// Trop de cartes pour le plan (`flashcardImportErrorQuotaExceeded`).
    QuotaExceeded {
        /// Cartes trouvées.
        count: usize,
        /// Limite.
        limit: usize,
    },
    /// Fichier illisible.
    Format(String),
    /// Format non pris en charge sur cette cible.
    Unsupported(&'static str),
}

impl core::fmt::Display for StudyImportError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            StudyImportError::Empty => write!(f, "aucune carte trouvée"),
            StudyImportError::QuotaExceeded { count, limit } => write!(f, "{count} cartes : la limite est de {limit}"),
            StudyImportError::Format(e) => write!(f, "fichier illisible : {e}"),
            StudyImportError::Unsupported(w) => write!(f, "non pris en charge : {w}"),
        }
    }
}

impl std::error::Error for StudyImportError {}

fn card(front: &str, back: &str) -> Option<ImportedCard> {
    let (front, back) = (front.trim(), back.trim());
    (!front.is_empty() || !back.is_empty()).then(|| ImportedCard { front: front.to_owned(), back: back.to_owned() })
}

/// Saisie manuelle : `terme<TAB|,>définition`, cartes séparées par `\n` ou `;`.
pub fn parse_manual(text: &str) -> Vec<ImportedCard> {
    text.split(['\n', ';'])
        .filter_map(|line| {
            let line = line.trim_end_matches('\r');
            let (f, b) = line.split_once('\t').or_else(|| line.split_once(',')).unwrap_or((line, ""));
            card(f, b)
        })
        .collect()
}

/// Texte exporté par Anki (champs séparés par une tabulation par défaut).
pub fn parse_txt(text: &str) -> Vec<ImportedCard> {
    let mut sep = '\t';
    let mut html = false;
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(h) = line.strip_prefix('#') {
            if let Some((k, v)) = h.split_once(':') {
                match (k.trim(), v.trim()) {
                    ("separator", "tab" | "Tab") => sep = '\t',
                    ("separator", "comma" | "Comma") => sep = ',',
                    ("separator", "semicolon" | "Semicolon") => sep = ';',
                    ("separator", "pipe" | "Pipe") => sep = '|',
                    ("separator", "space" | "Space") => sep = ' ',
                    ("separator", s) if s.chars().count() == 1 => sep = s.chars().next().unwrap_or('\t'),
                    ("html", v) => html = v == "true",
                    _ => {}
                }
            }
            continue;
        }
        let fields = split_record(line, sep);
        let f = fields.first().map(String::as_str).unwrap_or("");
        let b = fields.get(1).map(String::as_str).unwrap_or("");
        let (f, b) = if html { (html_to_text(f), html_to_text(b)) } else { (f.to_owned(), b.to_owned()) };
        if let Some(c) = card(&f, &b) {
            out.push(c);
        }
    }
    if out.is_empty() {
        parse_manual(text)
    } else {
        out
    }
}

/// Découpe une ligne avec guillemets (RFC 4180 ; `""` = guillemet).
fn split_record(line: &str, sep: char) -> Vec<String> {
    parse_csv_records(line, sep).into_iter().next().unwrap_or_default()
}

/// Enregistrements CSV (les champs entre guillemets peuvent contenir des retours à la ligne).
fn parse_csv_records(text: &str, sep: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut at_start = true;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        match c {
            '"' if at_start => {
                quoted = true;
                at_start = false;
            }
            c if c == sep => {
                row.push(core::mem::take(&mut field));
                at_start = true;
            }
            '\r' => {}
            '\n' => {
                row.push(core::mem::take(&mut field));
                rows.push(core::mem::take(&mut row));
                at_start = true;
            }
            c => {
                field.push(c);
                at_start = false;
            }
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

fn detect_separator(text: &str) -> char {
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    [('\t', first.matches('\t').count()), (';', first.matches(';').count()), (',', first.matches(',').count())]
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .filter(|(_, n)| *n > 0)
        .map_or(',', |(c, _)| c)
}

const HEADERS: [&str; 8] = ["front", "back", "term", "definition", "question", "answer", "recto", "verso"];

/// CSV : deux premières colonnes ; une ligne d'en-tête reconnue (`front,back`, `term,definition`…)
/// est ignorée.
pub fn parse_csv(text: &str) -> Vec<ImportedCard> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let rows = parse_csv_records(text, detect_separator(text));
    rows.iter()
        .enumerate()
        .filter(|(i, r)| {
            *i > 0 || !(r.len() >= 2 && r[..2].iter().all(|f| HEADERS.contains(&f.trim().to_lowercase().as_str())))
        })
        .filter_map(|(_, r)| card(r.first().map_or("", String::as_str), r.get(1).map_or("", String::as_str)))
        .collect()
}

/// Échappe un champ CSV.
fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_owned()
    }
}

/// Exporte un paquet en CSV (`front,back`, texte des faces).
pub fn export_csv(state: &NoteState, deck: EntityId) -> String {
    let mut out = String::from("front,back\r\n");
    for c in state.cards(deck) {
        out.push_str(&csv_field(&c.state.front.value.text));
        out.push(',');
        out.push_str(&csv_field(&c.state.back.value.text));
        out.push_str("\r\n");
    }
    out
}

// ---------------------------------------------------------------------------------- HTML d'Anki

/// Réduit un champ HTML d'Anki à du texte : balises retirées (`<br>`, `<div>`, `<p>`, `<li>` →
/// retour à la ligne), entités décodées, `[sound:…]` et images retirés.
pub fn html_to_text(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(i) = rest.find(['<', '&', '[']) {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        if rest.starts_with('<') {
            let Some(end) = rest.find('>') else {
                out.push_str(rest);
                rest = "";
                break;
            };
            let tag = rest[1..end].trim_start_matches('/').to_ascii_lowercase();
            let name: String = tag.chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
            if matches!(name.as_str(), "br" | "div" | "p" | "li" | "tr") && !out.ends_with('\n') && !out.is_empty() {
                out.push('\n');
            }
            rest = &rest[end + 1..];
        } else if rest.starts_with('&') {
            let end = rest.find(';').filter(|e| *e <= 10);
            let decoded = end.and_then(|e| {
                let ent = &rest[1..e];
                match ent {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    "nbsp" => Some(' '),
                    _ => ent
                        .strip_prefix("#x")
                        .or_else(|| ent.strip_prefix("#X"))
                        .and_then(|h| u32::from_str_radix(h, 16).ok())
                        .or_else(|| ent.strip_prefix('#').and_then(|d| d.parse().ok()))
                        .and_then(char::from_u32),
                }
            });
            match (decoded, end) {
                (Some(c), Some(e)) => {
                    out.push(c);
                    rest = &rest[e + 1..];
                }
                _ => {
                    out.push('&');
                    rest = &rest[1..];
                }
            }
        } else if rest.starts_with("[sound:") {
            rest = rest.find(']').map_or("", |e| &rest[e + 1..]);
        } else {
            out.push('[');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out.lines().map(str::trim).collect::<Vec<_>>().join("\n").trim().to_owned()
}

/// Texte à trous : recto avec `[…]` (ou l'indice), verso révélé.
fn cloze(text: &str) -> Option<(String, String)> {
    if !text.contains("{{c") {
        return None;
    }
    let (mut front, mut back) = (String::new(), String::new());
    let mut rest = text;
    while let Some(i) = rest.find("{{c") {
        let Some(end) = rest[i..].find("}}") else { break };
        let inner = &rest[i + 2..i + end];
        let body = inner.split_once("::").map_or(inner, |(_, b)| b);
        let (answer, hint) = body.split_once("::").map_or((body, None), |(a, h)| (a, Some(h)));
        front.push_str(&rest[..i]);
        back.push_str(&rest[..i]);
        front.push_str(&format!("[{}]", hint.unwrap_or("…")));
        back.push_str(answer);
        rest = &rest[i + end + 2..];
    }
    front.push_str(rest);
    back.push_str(rest);
    Some((front, back))
}

/// Carte depuis les champs d'une note Anki (séparés par `\x1f`).
pub fn anki_note_to_card(flds: &str) -> Option<ImportedCard> {
    let mut fields = flds.split('\x1f').map(html_to_text);
    let first = fields.next().unwrap_or_default();
    let second = fields.next().unwrap_or_default();
    if let Some((f, b)) = cloze(&first) {
        let b = if second.is_empty() { b } else { format!("{b}\n{second}") };
        return card(&f, &b);
    }
    card(&first, &second)
}

/// Base SQLite d'un paquet Anki (`collection.anki21b` décompressée, sinon `anki21`, `anki2`).
fn apkg_collection(bytes: &[u8]) -> Result<Vec<u8>, StudyImportError> {
    use std::io::Read;
    let fmt = |e: &dyn core::fmt::Display| StudyImportError::Format(e.to_string());
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| fmt(&e))?;
    for (name, zstd) in [("collection.anki21b", true), ("collection.anki21", false), ("collection.anki2", false)] {
        let Ok(mut f) = zip.by_name(name) else { continue };
        let mut raw = Vec::new();
        f.read_to_end(&mut raw).map_err(|e| fmt(&e))?;
        return Ok(if zstd {
            let mut out = Vec::new();
            ruzstd::decoding::StreamingDecoder::new(&raw[..])
                .map_err(|e| fmt(&e))?
                .read_to_end(&mut out)
                .map_err(|e| fmt(&e))?;
            out
        } else {
            raw
        });
    }
    Err(StudyImportError::Format("collection Anki absente".into()))
}

/// Paquet Anki (natif : SQLite par `rusqlite`).
#[cfg(not(target_arch = "wasm32"))]
pub fn parse_apkg(bytes: &[u8]) -> Result<Vec<ImportedCard>, StudyImportError> {
    let fmt = |e: &dyn core::fmt::Display| StudyImportError::Format(e.to_string());
    let db = apkg_collection(bytes)?;
    let mut conn = rusqlite::Connection::open_in_memory().map_err(|e| fmt(&e))?;
    conn.deserialize_read_exact("main", &db[..], db.len(), true).map_err(|e| fmt(&e))?;
    let mut stmt = conn.prepare("SELECT flds FROM notes ORDER BY id").map_err(|e| fmt(&e))?;
    let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(|e| fmt(&e))?;
    let mut out = Vec::new();
    for r in rows {
        if let Some(c) = anki_note_to_card(&r.map_err(|e| fmt(&e))?) {
            out.push(c);
        }
    }
    Ok(out)
}

/// Paquet Anki sans SQLite natif : lecteur en lecture seule de `crate::sqlite_read` (arbres B
/// de tables). Utilisé sur `wasm32` ; compilé partout pour être comparé à SQLite dans les tests.
pub fn parse_apkg_pure(bytes: &[u8]) -> Result<Vec<ImportedCard>, StudyImportError> {
    let db = apkg_collection(bytes)?;
    let fields = crate::sqlite_read::anki_note_fields(&db).map_err(StudyImportError::Format)?;
    Ok(fields.iter().filter_map(|f| anki_note_to_card(f)).collect())
}

/// Paquet Anki sur `wasm32` (pas de SQLite natif dans le navigateur).
#[cfg(target_arch = "wasm32")]
pub fn parse_apkg(bytes: &[u8]) -> Result<Vec<ImportedCard>, StudyImportError> {
    parse_apkg_pure(bytes)
}

/// Lit un fichier de cartes et vérifie la limite du plan (`None` = illimité).
pub fn read_cards(format: StudyFormat, bytes: &[u8], limit: Option<usize>) -> Result<Vec<ImportedCard>, StudyImportError> {
    let text = || String::from_utf8_lossy(bytes).into_owned();
    let cards = match format {
        StudyFormat::Manual => parse_manual(&text()),
        StudyFormat::Txt => parse_txt(&text()),
        StudyFormat::Csv => parse_csv(&text()),
        StudyFormat::Apkg => parse_apkg(bytes)?,
    };
    if cards.is_empty() {
        return Err(StudyImportError::Empty);
    }
    if let Some(limit) = limit.filter(|l| cards.len() > *l) {
        return Err(StudyImportError::QuotaExceeded { count: cards.len(), limit });
    }
    Ok(cards)
}

/// Crée un paquet et ses cartes dans `note` (une étape d'annulation pour les cartes).
pub fn apply_import(note: &mut Note, deck_name: &str, cards: &[ImportedCard]) -> (EntityId, Vec<EntityId>) {
    let deck = note.create_deck(DeckProps { name: deck_name.to_owned(), ..Default::default() });
    let ids = note.create_cards(cards.iter().map(|c| CardProps {
        deck,
        front: CardFace::plain(c.front.clone()),
        back: CardFace::plain(c.back.clone()),
        origin: CardOrigin::Imported,
        ..Default::default()
    }));
    (deck, ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_and_csv() {
        let m = parse_manual("chat, cat\nchien\tdog;oiseau,bird\n\n");
        assert_eq!(m.len(), 3);
        assert_eq!(m[1], ImportedCard { front: "chien".into(), back: "dog".into() });
        let c = parse_csv("front,back\n\"a, b\",\"dit \"\"oui\"\"\"\n\"multi\nligne\",x\n");
        assert_eq!(c.len(), 2);
        assert_eq!(c[0], ImportedCard { front: "a, b".into(), back: "dit \"oui\"".into() });
        assert_eq!(c[1].front, "multi\nligne");
        assert_eq!(parse_csv("a;b\nc;d").len(), 2);
        let t = parse_txt("#separator:tab\n#html:true\nRecto<br>suite\t&lt;b&gt; &amp; [sound:x.mp3]\n");
        assert_eq!(t, vec![ImportedCard { front: "Recto\nsuite".into(), back: "<b> &".into() }]);
    }

    #[test]
    fn anki_fields_and_cloze() {
        let c = anki_note_to_card("Capitale de la <b>France</b>\x1fParis<img src=\"a.png\">").unwrap();
        assert_eq!(c, ImportedCard { front: "Capitale de la France".into(), back: "Paris".into() });
        let z = anki_note_to_card("{{c1::Paris}} est la capitale de la {{c2::France::pays}}\x1f").unwrap();
        assert_eq!(z.front, "[…] est la capitale de la [pays]");
        assert_eq!(z.back, "Paris est la capitale de la France");
    }

    /// Paquet `.apkg` construit avec SQLite : le lecteur pur Rust (chemin wasm) rend les mêmes
    /// cartes que `rusqlite` (`collection.anki21` et `collection.anki2`).
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn apkg_pure_reader_matches_sqlite() {
        use std::io::Write;
        let mut conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE col (id integer primary key, crt integer not null); CREATE TABLE notes (id integer primary key, guid text not null, mid integer not null, mod integer not null, usn integer not null, tags text not null, flds text not null, sfld integer not null, csum integer not null, flags integer not null, data text not null);").unwrap();
        for i in 0..400i64 {
            let flds = if i % 5 == 0 { format!("{{{{c1::Mot {i}}}}} dans une phrase\x1f") } else { format!("Recto <b>{i}</b> {}\x1fVerso {i}", "é".repeat((i % 9) as usize * 400)) };
            conn.execute("INSERT INTO notes VALUES (?1, ?2, 1, 0, -1, '', ?3, 0, 0, 0, '')", rusqlite::params![1_600_000_000_000 - i * 7, format!("g{i}"), flds]).unwrap();
        }
        let db = conn.serialize("main").unwrap().to_vec();
        for name in ["collection.anki21", "collection.anki2"] {
            let mut buf = std::io::Cursor::new(Vec::new());
            let mut z = zip::ZipWriter::new(&mut buf);
            z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(&db).unwrap();
            z.finish().unwrap();
            let bytes = buf.into_inner();
            let native = parse_apkg(&bytes).unwrap();
            assert_eq!(native.len(), 400);
            assert_eq!(parse_apkg_pure(&bytes).unwrap(), native, "{name}");
        }
        assert!(matches!(parse_apkg_pure(b"PK pas un zip"), Err(StudyImportError::Format(_))));
    }

    #[test]
    fn quota_and_csv_export() {
        let text: String = (0..3001).map(|i| format!("t{i},d{i}\n")).collect();
        assert_eq!(
            read_cards(StudyFormat::Manual, text.as_bytes(), Some(FREE_IMPORT_CARD_LIMIT)),
            Err(StudyImportError::QuotaExceeded { count: 3001, limit: 3000 })
        );
        let cards = read_cards(StudyFormat::Csv, b"term,definition\nx,\"y, z\"\n", Some(3000)).unwrap();
        let mut note = Note::new(Default::default(), nb_model::ids::SiteId(1));
        let (deck, ids) = apply_import(&mut note, "Import", &cards);
        assert_eq!(ids.len(), 1);
        assert_eq!(export_csv(note.state(), deck), "front,back\r\nx,\"y, z\"\r\n");
        assert_eq!(read_cards(StudyFormat::Csv, b"", None), Err(StudyImportError::Empty));
    }
}
