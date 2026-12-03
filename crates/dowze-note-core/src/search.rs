//! Recherche plein texte : titres, zones de texte, transcriptions, étiquettes.
//! Insensible à la casse et aux accents.

use crate::model::{Element, Library, Note, NoteMeta};

/// Normalise : minuscules + suppression des diacritiques courants.
pub fn normalize(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ý' | 'ÿ' => 'y',
            'œ' => 'o',
            'æ' => 'a',
            c => c,
        })
        .collect()
}

/// Texte brut d'une note (zones de texte puis transcriptions).
pub fn note_plain_text(note: &Note) -> String {
    let mut out = String::new();
    for p in &note.pages {
        for e in &p.elements {
            if let Element::Text(t) = e {
                if !t.text.trim().is_empty() {
                    out.push_str(t.text.trim());
                    out.push('\n');
                }
            }
        }
    }
    for r in &note.recordings {
        let t = r.transcript_text();
        if !t.is_empty() {
            out.push_str(&t);
            out.push('\n');
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub note: String,
    pub page: Option<usize>,
    pub snippet: String,
    pub score: u32,
}

fn snippet(text: &str, q: &str) -> String {
    let n = normalize(text);
    let chars: Vec<char> = text.chars().collect();
    match n.find(q) {
        Some(byte_pos) => {
            let pos = n[..byte_pos].chars().count();
            let start = pos.saturating_sub(40);
            let end = (pos + q.chars().count() + 60).min(chars.len());
            let mut s: String = chars[start..end].iter().collect();
            if start > 0 {
                s.insert(0, '…');
            }
            if end < chars.len() {
                s.push('…');
            }
            s.replace('\n', " ")
        }
        None => chars.iter().take(100).collect(),
    }
}

/// Recherche dans les métadonnées (rapide, sans charger les notes).
pub fn search_meta(lib: &Library, query: &str) -> Vec<NoteMeta> {
    let q = normalize(query.trim());
    if q.is_empty() {
        return Vec::new();
    }
    lib.notes
        .iter()
        .filter(|n| n.trashed.is_none())
        .filter(|n| {
            normalize(&n.title).contains(&q)
                || n.tags.iter().any(|t| normalize(t).contains(&q))
                || (!n.locked && normalize(&n.preview_text).contains(&q))
                || n.folder.as_deref().map(|f| normalize(&lib.folder_path(f)).contains(&q)).unwrap_or(false)
        })
        .cloned()
        .collect()
}

/// Recherche détaillée dans une note chargée.
pub fn search_note(note: &Note, query: &str) -> Vec<Hit> {
    let q = normalize(query.trim());
    let mut hits = Vec::new();
    if q.is_empty() {
        return hits;
    }
    if normalize(&note.title).contains(&q) {
        hits.push(Hit { note: note.id.clone(), page: None, snippet: note.title.clone(), score: 10 });
    }
    for (pi, p) in note.pages.iter().enumerate() {
        for e in &p.elements {
            if let Element::Text(t) = e {
                if normalize(&t.text).contains(&q) {
                    hits.push(Hit { note: note.id.clone(), page: Some(pi), snippet: snippet(&t.text, &q), score: 5 });
                }
            }
        }
    }
    for r in &note.recordings {
        for seg in &r.transcript {
            if normalize(&seg.text).contains(&q) {
                hits.push(Hit { note: note.id.clone(), page: None, snippet: snippet(&seg.text, &q), score: 3 });
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accents() {
        assert_eq!(normalize("Été Élève"), "ete eleve");
        assert_eq!(snippet("La division cellulaire", "cellul"), "La division cellulaire");
    }
}
