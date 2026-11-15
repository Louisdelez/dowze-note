//! Documents indexés : une note = des segments de texte d'origines diverses.

use nb_model::ids::{AssetHash, EntityId, PageId};
use nb_model::state::TextKey;
use nb_model::values::Rect;
use serde::{Deserialize, Serialize};

/// Origine d'un segment (ordre de lecture : titre, texte, commentaires, PDF, écriture,
/// transcriptions).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SegmentKey {
    /// Titre de la note.
    Title,
    /// Champ de texte tapé (corps, bloc, cellule, étiquette).
    Text(TextKey),
    /// Commentaire.
    Comment(EntityId),
    /// Texte d'une page PDF (fourni par `nb-pdf`).
    Pdf {
        /// PDF.
        asset: AssetHash,
        /// Page du PDF (base 0).
        page: u32,
    },
    /// Résultat de reconnaissance d'écriture d'une page.
    Handwriting(PageId),
    /// Segment de transcription d'un enregistrement.
    Transcript {
        /// Enregistrement.
        recording: EntityId,
        /// Début (ms dans l'enregistrement).
        start_ms: u64,
    },
}

/// Segment de texte d'une note.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    /// Origine.
    pub key: SegmentKey,
    /// Texte d'origine (non plié).
    pub text: String,
    /// Boîte de chaque caractère dans sa page, quand elle est connue (PDF, écriture) : sert à
    /// surligner sur le canevas.
    pub boxes: Vec<Rect>,
}

/// Document indexé d'une note.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchDoc {
    /// Note.
    pub note: nb_model::ids::Uuid,
    /// Segments, triés par origine.
    pub segments: Vec<Segment>,
}

impl SearchDoc {
    /// Titre.
    pub fn title(&self) -> &str {
        self.segments.iter().find(|s| s.key == SegmentKey::Title).map_or("", |s| s.text.as_str())
    }

    /// Remplace ou retire des segments ; garde l'ordre des origines.
    pub fn apply(&mut self, changes: Vec<SegmentChange>) {
        for c in changes {
            self.segments.retain(|s| s.key != c.key);
            if let Some(seg) = c.segment {
                if !seg.text.is_empty() {
                    self.segments.push(seg);
                }
            }
        }
        self.segments.sort_by_key(|s| s.key);
    }
}

/// Changement d'un segment (`None` : retiré).
#[derive(Clone, Debug, PartialEq)]
pub struct SegmentChange {
    /// Origine.
    pub key: SegmentKey,
    /// Nouveau contenu.
    pub segment: Option<Segment>,
}

/// Texte d'une page PDF, tel que `nb-pdf` l'extrait (un caractère, une boîte).
#[derive(Clone, Debug, PartialEq)]
pub struct PdfPageText {
    /// PDF.
    pub asset: AssetHash,
    /// Page (base 0).
    pub page: u32,
    /// Caractères et boîtes, dans l'ordre de lecture.
    pub chars: Vec<(char, Rect)>,
}

/// Mot reconnu dans l'écriture manuscrite.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecognizedWord {
    /// Texte.
    pub text: String,
    /// Boîte englobante dans la page.
    pub bbox: Rect,
    /// Traits concernés.
    pub strokes: Vec<EntityId>,
    /// Alternatives (rang décroissant de confiance), indexées aussi.
    pub alternatives: Vec<String>,
}

/// Résultat de reconnaissance d'écriture pour une page (entrée du moteur de reconnaissance,
/// PLAN §3.6).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HandwritingResult {
    /// Page.
    pub page: PageId,
    /// Langue (BCP 47).
    pub language: String,
    /// Mots, dans l'ordre de lecture.
    pub words: Vec<RecognizedWord>,
}

/// Segment de transcription.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranscriptPart {
    /// Enregistrement.
    pub recording: EntityId,
    /// Début (ms).
    pub start_ms: u64,
    /// Fin (ms).
    pub end_ms: u64,
    /// Texte.
    pub text: String,
}
