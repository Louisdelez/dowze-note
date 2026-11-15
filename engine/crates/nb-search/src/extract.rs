//! Extraction du texte d'une note et indexation incrémentale à partir du flux d'ops.

use std::collections::{BTreeMap, BTreeSet};

use nb_model::entities::EntityBody;
use nb_model::ids::Uuid;
use nb_model::op::{DeleteTarget, Op, Payload};
use nb_model::state::NoteState;
use nb_model::values::Rect;

use crate::doc::*;

/// Texte courant d'un segment dans l'état, ou `None` s'il n'existe plus.
fn current(state: &NoteState, key: SegmentKey) -> Option<String> {
    match key {
        SegmentKey::Title => Some(state.metadata.title.value.clone()).filter(|t| !t.is_empty()),
        SegmentKey::Text(tk) => {
            let alive = match tk {
                nb_model::state::TextKey::Body => true,
                nb_model::state::TextKey::Entity(e) => state.live_entity(e).is_some(),
                nb_model::state::TextKey::Cell { table, .. } => state.live_entity(table).is_some(),
            };
            alive.then(|| state.texts.get(&tk).map(|t| t.plain_text())).flatten().filter(|t| !t.is_empty())
        }
        SegmentKey::Comment(c) => match &state.live_entity(c)?.body {
            EntityBody::Comment(cs) => Some(cs.text.value.clone()).filter(|t| !t.is_empty()),
            _ => None,
        },
        _ => None,
    }
}

fn all_keys(state: &NoteState) -> BTreeSet<SegmentKey> {
    let mut keys: BTreeSet<SegmentKey> = state.texts.keys().map(|k| SegmentKey::Text(*k)).collect();
    keys.insert(SegmentKey::Title);
    for e in state.entities.values() {
        if matches!(e.body, EntityBody::Comment(_)) {
            keys.insert(SegmentKey::Comment(e.id));
        }
    }
    keys
}

/// Extrait le document complet d'une note (titre, texte, commentaires).
pub fn extract(note: Uuid, state: &NoteState) -> SearchDoc {
    let mut doc = SearchDoc { note, segments: Vec::new() };
    doc.apply(
        all_keys(state)
            .into_iter()
            .map(|key| SegmentChange { key, segment: current(state, key).map(|text| Segment { key, text, boxes: Vec::new() }) })
            .collect(),
    );
    doc
}

/// Segments touchés par une op (à relire dans l'état après application).
fn touched(state: &NoteState, op: &Op, out: &mut BTreeSet<SegmentKey>) {
    let text = |f, out: &mut BTreeSet<SegmentKey>| {
        if let Some(k) = state.text_key(f) {
            out.insert(SegmentKey::Text(k));
        }
    };
    match &op.payload {
        Payload::SetMetadata(m) if m.title.is_some() => {
            out.insert(SegmentKey::Title);
        }
        Payload::InsertText { field, .. }
        | Payload::RemoveText { field, .. }
        | Payload::ReviveText { field, .. }
        | Payload::MoveText { field, .. } => text(*field, out),
        Payload::CreateComment(_) => {
            out.insert(SegmentKey::Comment(op.id));
        }
        Payload::ModifyComment { comment, .. } => {
            out.insert(SegmentKey::Comment(*comment));
        }
        Payload::SetDeleted { delete, revive } => {
            for t in delete.iter().chain(revive) {
                if let DeleteTarget::Entity(e) = t {
                    text(*e, out);
                    out.insert(SegmentKey::Comment(*e));
                    // Bloc tableau : ses cellules.
                    for k in state.texts.keys() {
                        if let nb_model::state::TextKey::Cell { table, .. } = k {
                            if table == e {
                                out.insert(SegmentKey::Text(*k));
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// Indexeur incrémental d'une bibliothèque : garde le dernier document de chaque note et
/// produit les changements de segments à partir des ops appliquées.
#[derive(Clone, Debug, Default)]
pub struct Indexer {
    docs: BTreeMap<Uuid, SearchDoc>,
}

impl Indexer {
    /// Indexeur vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Document courant d'une note.
    pub fn doc(&self, note: Uuid) -> Option<&SearchDoc> {
        self.docs.get(&note)
    }

    /// Reprend un document persisté.
    pub fn restore(&mut self, doc: SearchDoc) {
        self.docs.insert(doc.note, doc);
    }

    /// Indexation complète d'une note (ouverture, import).
    pub fn full(&mut self, note: Uuid, state: &NoteState) -> Vec<SegmentChange> {
        let new = extract(note, state);
        let old = self.docs.get(&note).cloned().unwrap_or(SearchDoc { note, segments: Vec::new() });
        let mut keys: BTreeSet<SegmentKey> = old.segments.iter().map(|s| s.key).filter(|k| is_state_key(*k)).collect();
        keys.extend(new.segments.iter().map(|s| s.key));
        let changes: Vec<SegmentChange> = keys
            .into_iter()
            .filter_map(|k| {
                let a = old.segments.iter().find(|s| s.key == k);
                let b = new.segments.iter().find(|s| s.key == k);
                (a != b).then(|| SegmentChange { key: k, segment: b.cloned() })
            })
            .collect();
        self.commit(note, &changes);
        changes
    }

    /// Ops appliquées à `state` (déjà mis à jour) : changements de segments.
    pub fn on_ops(&mut self, note: Uuid, state: &NoteState, ops: &[Op]) -> Vec<SegmentChange> {
        let mut keys = BTreeSet::new();
        for op in ops {
            touched(state, op, &mut keys);
        }
        let doc = self.docs.entry(note).or_insert_with(|| SearchDoc { note, segments: Vec::new() });
        let changes: Vec<SegmentChange> = keys
            .into_iter()
            .filter_map(|key| {
                let new = current(state, key);
                let old = doc.segments.iter().find(|s| s.key == key).map(|s| &s.text);
                (old != new.as_ref()).then(|| SegmentChange { key, segment: new.map(|text| Segment { key, text, boxes: Vec::new() }) })
            })
            .collect();
        self.commit(note, &changes);
        changes
    }

    /// Texte d'une page PDF (`nb-pdf`).
    pub fn set_pdf_text(&mut self, note: Uuid, page: &PdfPageText) -> Vec<SegmentChange> {
        let key = SegmentKey::Pdf { asset: page.asset, page: page.page };
        let text: String = page.chars.iter().map(|(c, _)| *c).collect();
        let boxes: Vec<Rect> = page.chars.iter().map(|(_, r)| *r).collect();
        let changes = vec![SegmentChange { key, segment: (!text.trim().is_empty()).then_some(Segment { key, text, boxes }) }];
        self.commit(note, &changes);
        changes
    }

    /// Résultat de reconnaissance d'écriture d'une page (mots et alternatives).
    pub fn set_handwriting(&mut self, note: Uuid, r: &HandwritingResult) -> Vec<SegmentChange> {
        let key = SegmentKey::Handwriting(r.page);
        let mut text = String::new();
        let mut boxes = Vec::new();
        for w in &r.words {
            for variant in core::iter::once(&w.text).chain(&w.alternatives) {
                if !text.is_empty() {
                    text.push(' ');
                    boxes.push(w.bbox);
                }
                for _ in variant.chars() {
                    boxes.push(w.bbox);
                }
                text.push_str(variant);
            }
        }
        let changes = vec![SegmentChange { key, segment: (!text.is_empty()).then_some(Segment { key, text, boxes }) }];
        self.commit(note, &changes);
        changes
    }

    /// Transcription d'un enregistrement (remplace l'ancienne).
    pub fn set_transcript(&mut self, note: Uuid, recording: nb_model::ids::EntityId, parts: &[TranscriptPart]) -> Vec<SegmentChange> {
        let mut changes: Vec<SegmentChange> = self
            .docs
            .get(&note)
            .map(|d| {
                d.segments
                    .iter()
                    .filter(|s| matches!(s.key, SegmentKey::Transcript { recording: r, .. } if r == recording))
                    .map(|s| SegmentChange { key: s.key, segment: None })
                    .collect()
            })
            .unwrap_or_default();
        for p in parts.iter().filter(|p| p.recording == recording) {
            let key = SegmentKey::Transcript { recording, start_ms: p.start_ms };
            changes.retain(|c| c.key != key);
            changes.push(SegmentChange { key, segment: Some(Segment { key, text: p.text.clone(), boxes: Vec::new() }) });
        }
        self.commit(note, &changes);
        changes
    }

    /// Oublie une note.
    pub fn remove(&mut self, note: Uuid) {
        self.docs.remove(&note);
    }

    fn commit(&mut self, note: Uuid, changes: &[SegmentChange]) {
        let doc = self.docs.entry(note).or_insert_with(|| SearchDoc { note, segments: Vec::new() });
        doc.apply(changes.to_vec());
    }
}

fn is_state_key(k: SegmentKey) -> bool {
    matches!(k, SegmentKey::Title | SegmentKey::Text(_) | SegmentKey::Comment(_))
}
