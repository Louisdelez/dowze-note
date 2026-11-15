//! Interface des index plein texte et moteur de recherche de la bibliothèque.

use std::collections::BTreeSet;

use nb_model::ids::Uuid;
use nb_model::op::Op;
use nb_model::state::NoteState;
use nb_store::{Store, StoreError};

use crate::doc::*;
use crate::extract::Indexer;
use crate::query::{snippets, FindCursor, Query, Snippet};

/// Index plein texte au niveau de la note : une note correspond si **tous** les mots de la
/// requête s'y trouvent (dans un segment ou un autre).
pub trait SearchIndex {
    /// Ajoute ou remplace le document d'une note.
    fn upsert(&mut self, doc: &SearchDoc);
    /// Retire une note.
    fn remove(&mut self, note: Uuid);
    /// Notes correspondantes, par score décroissant.
    fn search_notes(&mut self, q: &Query, limit: usize) -> Vec<(Uuid, f32)>;
    /// Nombre de notes indexées.
    fn len(&self) -> usize;
    /// Vrai si l'index est vide.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Résultat de recherche dans la bibliothèque, groupé par note.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteHit {
    /// Note.
    pub note: Uuid,
    /// Score.
    pub score: f32,
    /// Titre.
    pub title: String,
    /// Extraits surlignés (3 au plus).
    pub snippets: Vec<Snippet>,
}

const PREFIX: &str = "search/doc/";

/// Moteur de recherche : extraction incrémentale, index, documents, persistance par
/// `nb-store` (un document par note, l'index est reconstruit au chargement).
pub struct SearchEngine<I: SearchIndex> {
    index: I,
    indexer: Indexer,
    dirty: BTreeSet<Uuid>,
    removed: BTreeSet<Uuid>,
}

impl<I: SearchIndex + Default> Default for SearchEngine<I> {
    fn default() -> Self {
        SearchEngine { index: I::default(), indexer: Indexer::new(), dirty: BTreeSet::new(), removed: BTreeSet::new() }
    }
}

impl<I: SearchIndex + Default> SearchEngine<I> {
    /// Moteur vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Recharge les documents persistés dans `store` et reconstruit l'index.
    pub fn load(store: &dyn Store) -> Result<Self, StoreError> {
        let mut e = Self::new();
        for (_, bytes) in store.settings_with_prefix(PREFIX)? {
            let doc: SearchDoc = postcard::from_bytes(&bytes).map_err(|x| StoreError::Corrupt(x.to_string()))?;
            e.index.upsert(&doc);
            e.indexer.restore(doc);
        }
        Ok(e)
    }
}

impl<I: SearchIndex> SearchEngine<I> {
    /// Moteur sur un index donné.
    pub fn with_index(index: I) -> Self {
        SearchEngine { index, indexer: Indexer::new(), dirty: BTreeSet::new(), removed: BTreeSet::new() }
    }

    /// Index.
    pub fn index(&self) -> &I {
        &self.index
    }

    /// Document d'une note.
    pub fn doc(&self, note: Uuid) -> Option<&SearchDoc> {
        self.indexer.doc(note)
    }

    fn refresh(&mut self, note: Uuid, changed: bool) {
        if changed {
            if let Some(doc) = self.indexer.doc(note) {
                self.index.upsert(doc);
            }
            self.dirty.insert(note);
            self.removed.remove(&note);
        }
    }

    /// Indexe une note entière.
    pub fn index_note(&mut self, note: Uuid, state: &NoteState) {
        let c = self.indexer.full(note, state);
        self.refresh(note, !c.is_empty());
    }

    /// Ops appliquées à une note ouverte : mise à jour incrémentale.
    pub fn on_ops(&mut self, note: Uuid, state: &NoteState, ops: &[Op]) {
        let c = self.indexer.on_ops(note, state, ops);
        self.refresh(note, !c.is_empty());
    }

    /// Texte d'une page PDF.
    pub fn set_pdf_text(&mut self, note: Uuid, page: &PdfPageText) {
        let c = self.indexer.set_pdf_text(note, page);
        self.refresh(note, !c.is_empty());
    }

    /// Reconnaissance d'écriture d'une page.
    pub fn set_handwriting(&mut self, note: Uuid, r: &HandwritingResult) {
        let c = self.indexer.set_handwriting(note, r);
        self.refresh(note, !c.is_empty());
    }

    /// Transcription d'un enregistrement.
    pub fn set_transcript(&mut self, note: Uuid, recording: nb_model::ids::EntityId, parts: &[TranscriptPart]) {
        let c = self.indexer.set_transcript(note, recording, parts);
        self.refresh(note, !c.is_empty());
    }

    /// Retire une note (purge).
    pub fn remove_note(&mut self, note: Uuid) {
        self.indexer.remove(note);
        self.index.remove(note);
        self.dirty.remove(&note);
        self.removed.insert(note);
    }

    /// Recherche dans la bibliothèque ; `accept` filtre les notes (corbeille, dossier…).
    pub fn search(&mut self, input: &str, limit: usize, accept: impl Fn(Uuid) -> bool) -> Vec<NoteHit> {
        let q = Query::parse(input);
        let mut out = Vec::new();
        for (note, score) in self.index.search_notes(&q, limit.saturating_mul(4).max(limit)) {
            if out.len() >= limit {
                break;
            }
            if !accept(note) {
                continue;
            }
            let Some(doc) = self.indexer.doc(note) else { continue };
            out.push(NoteHit { note, score, title: doc.title().to_owned(), snippets: snippets(doc, &q, 3, 90) });
        }
        out
    }

    /// Recherche dans une note (⌘F) avec navigation.
    pub fn find_in_note(&self, note: Uuid, input: &str) -> FindCursor {
        self.indexer.doc(note).map(|d| FindCursor::new(d, input)).unwrap_or_default()
    }

    /// Écrit dans `store` les documents modifiés depuis le dernier appel.
    pub fn persist(&mut self, store: &mut dyn Store) -> Result<usize, StoreError> {
        let mut n = 0;
        for note in core::mem::take(&mut self.dirty) {
            if let Some(doc) = self.indexer.doc(note) {
                let bytes = postcard::to_allocvec(doc).map_err(|e| StoreError::Corrupt(e.to_string()))?;
                store.set_setting(&format!("{PREFIX}{note}"), &bytes)?;
                n += 1;
            }
        }
        for note in core::mem::take(&mut self.removed) {
            store.delete_setting(&format!("{PREFIX}{note}"))?;
            n += 1;
        }
        Ok(n)
    }
}
