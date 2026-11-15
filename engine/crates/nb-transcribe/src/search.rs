//! Recherche : indexation des transcriptions dans `nb-search` et position audio d'un résultat.
//!
//! `nb-search` a déjà la clé `SegmentKey::Transcript { recording, start_ms }` et
//! `SearchEngine::set_transcript`. Ce module convertit une transcription en `TranscriptPart`
//! (un par segment conservé par la `Segmentation`) et retrouve, pour une correspondance (clé +
//! plage de caractères), l'instant **du mot** trouvé : l'interface y fait sauter la lecture.

use nb_model::ids::EntityId;
use nb_model::values::RecordingSegment;
use nb_search::TranscriptPart;

use crate::transcript::Transcript;

/// Segments d'un enregistrement à indexer : ceux qui recoupent les parties conservées
/// (`kept` vide = tout le fichier).
pub fn parts(recording: EntityId, t: &Transcript, kept: &[RecordingSegment]) -> Vec<TranscriptPart> {
    t.segments
        .iter()
        .filter(|s| kept.is_empty() || kept.iter().any(|k| s.start_ms < k.end_ms && s.end_ms > k.start_ms))
        .map(|s| TranscriptPart { recording, start_ms: s.start_ms, end_ms: s.end_ms, text: s.text.clone() })
        .collect()
}

/// Instant (ms du fichier) du mot qui contient le caractère `char_start` du segment commençant
/// à `start_ms` ; à défaut, le début du segment.
pub fn seek_for_hit(t: &Transcript, start_ms: u64, char_start: usize) -> Option<u64> {
    let seg = t.segments.iter().find(|s| s.start_ms == start_ms)?;
    if seg.words.is_empty() {
        return Some(seg.start_ms);
    }
    // Repérer chaque mot dans le texte du segment, dans l'ordre.
    let text: Vec<char> = seg.text.chars().collect();
    let mut pos = 0usize;
    let mut best = seg.start_ms;
    for w in &seg.words {
        let wc: Vec<char> = w.text.chars().collect();
        let found = (pos..=text.len().saturating_sub(wc.len())).find(|&i| text[i..].starts_with(&wc));
        let Some(i) = found else { continue };
        if i > char_start {
            break;
        }
        best = w.start_ms;
        pos = i + wc.len();
    }
    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcript::{Producer, Segment, Word};

    #[test]
    fn hit_maps_to_word_time() {
        let mut t = Transcript::new("ab", Producer { engine: "t".into(), model: "m".into() }, 0);
        let w = |s: &str, a| Word { text: s.into(), start_ms: a, end_ms: a + 200, p: 1.0 };
        t.segments.push(Segment::from_words(vec![w("La", 1000), w("photosynthèse", 1300), w("produit", 2000), w("du", 2300), w("glucose.", 2500)], true).unwrap());
        t.segments.push(Segment::from_words(vec![w("Ensuite", 9000)], true).unwrap());
        assert_eq!(seek_for_hit(&t, 1000, 3), Some(1300));
        assert_eq!(seek_for_hit(&t, 1000, 28), Some(2500));
        assert_eq!(seek_for_hit(&t, 1000, 0), Some(1000));
        let rec = EntityId::default();
        assert_eq!(parts(rec, &t, &[]).len(), 2);
        let kept = [RecordingSegment { start_ms: 8000, end_ms: 10000 }];
        let p = parts(rec, &t, &kept);
        assert_eq!(p.len(), 1);
        assert_eq!(p[0].start_ms, 9000);
    }
}
