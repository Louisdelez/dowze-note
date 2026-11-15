//! Recherche (`nb-search`) : bibliothèque avec extraits surlignés, et recherche dans une note.
//!
//! * [`SearchService`] tient le moteur de la bibliothèque : chargé au démarrage depuis les
//!   documents persistés (réglages `search/doc/<uuid>`), mis à jour **à chaque application
//!   d'ops** (locales après `flush`, distantes après `receive_remote` : voir
//!   [`SearchService::on_editor`]) et persisté **au repos** ([`SearchService::idle`], 2 s après
//!   la dernière modification). Les notes sans document (créées par un autre appareil, archive
//!   restaurée…) sont indexées au repos, quelques-unes à la fois.
//! * La recherche dans une note (⌘F, `EditCommand::Find`) passe par [`find_in_state`] : le même
//!   pliage (accents, ligatures, casse), préfixe et tolérance aux fautes que la bibliothèque.
//!
//! Index : `MemIndex` (Rust pur, toutes cibles) ; `TantivyIndex` avec la fonction `tantivy`
//! (natif).

use std::collections::BTreeSet;

use nb_model::ids::Uuid;
use nb_model::op::Op;
use nb_model::state::NoteState;
use nb_search::{FindHit, NoteHit, SegmentKey};
use nb_store::store::Store;
use nb_store::{NoteFilter, NoteSort, TrashFilter};

use crate::store::{LibraryStore, NoteStore};

/// Index utilisé.
#[cfg(all(feature = "tantivy", not(target_arch = "wasm32")))]
pub type Index = nb_search::TantivyIndex;
/// Index utilisé.
#[cfg(not(all(feature = "tantivy", not(target_arch = "wasm32"))))]
pub type Index = nb_search::MemIndex;

/// Préfixe des documents persistés (celui de `nb-search`).
pub const DOC_PREFIX: &str = "search/doc/";
/// Délai de repos avant la persistance (ms).
pub const IDLE_PERSIST_MS: i64 = 2_000;
/// Notes indexées par passage au repos.
pub const IDLE_INDEX_BATCH: usize = 8;

/// Origine d'un extrait, pour l'interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnippetSource {
    Title,
    Text,
    Comment,
    Pdf,
    Handwriting,
    Transcript,
}

impl SnippetSource {
    fn of(k: &SegmentKey) -> Self {
        match k {
            SegmentKey::Title => SnippetSource::Title,
            SegmentKey::Text(_) => SnippetSource::Text,
            SegmentKey::Comment(_) => SnippetSource::Comment,
            SegmentKey::Pdf { .. } => SnippetSource::Pdf,
            SegmentKey::Handwriting(_) => SnippetSource::Handwriting,
            SegmentKey::Transcript { .. } => SnippetSource::Transcript,
        }
    }

    /// Libellé court (« PDF », « Écriture »…).
    pub fn label(self) -> &'static str {
        match self {
            SnippetSource::Title => "Titre",
            SnippetSource::Text => "Texte",
            SnippetSource::Comment => "Commentaire",
            SnippetSource::Pdf => "PDF",
            SnippetSource::Handwriting => "Écriture",
            SnippetSource::Transcript => "Transcription",
        }
    }
}

/// Extrait surligné (plages en caractères dans `text`).
#[derive(Clone, Debug, PartialEq)]
pub struct SnippetView {
    pub text: String,
    pub highlights: Vec<(u32, u32)>,
    pub source: SnippetSource,
}

/// Résultat de recherche d'une note.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchHitView {
    /// Identifiant (hexadécimal).
    pub id: String,
    pub title: String,
    pub score: f32,
    pub snippets: Vec<SnippetView>,
}

fn hit_view(h: NoteHit) -> SearchHitView {
    SearchHitView {
        id: crate::types::id_of(h.note),
        title: h.title,
        score: h.score,
        snippets: h
            .snippets
            .into_iter()
            .map(|s| SnippetView { source: SnippetSource::of(&s.key), highlights: s.highlights.iter().map(|r| (r.start as u32, r.end as u32)).collect(), text: s.text })
            .collect(),
    }
}

/// Moteur de recherche de la bibliothèque.
pub struct SearchService {
    engine: nb_search::SearchEngine<Index>,
    /// Notes ayant un document (persisté ou indexé dans la session).
    known: BTreeSet<Uuid>,
    /// Notes purgées dont le document est à effacer.
    removed: BTreeSet<Uuid>,
    /// Dernière modification non persistée (ms).
    dirty_at: Option<i64>,
    /// Plus de notes à indexer au repos.
    backfill_done: bool,
}

impl Default for SearchService {
    fn default() -> Self {
        SearchService { engine: nb_search::SearchEngine::with_index(Index::default()), known: BTreeSet::new(), removed: BTreeSet::new(), dirty_at: None, backfill_done: false }
    }
}

impl SearchService {
    /// Charge les documents persistés et reconstruit l'index.
    pub fn load(store: &dyn LibraryStore) -> Self {
        let rows = store.settings_with_prefix(DOC_PREFIX).unwrap_or_default();
        // `SearchEngine::load` lit un `Store` : les documents passent par un magasin en mémoire.
        let mut mem = nb_store::MemStore::new();
        let mut known = BTreeSet::new();
        for (k, v) in &rows {
            if mem.set_setting(k, v).is_ok() {
                if let Some(u) = k.strip_prefix(DOC_PREFIX).and_then(parse_uuid) {
                    known.insert(u);
                }
            }
        }
        let engine = nb_search::SearchEngine::<Index>::load(&mem).unwrap_or_else(|_| nb_search::SearchEngine::with_index(Index::default()));
        SearchService { engine, known, ..Default::default() }
    }

    /// Indexe une note entière (ouverture, import).
    pub fn index_note(&mut self, note: Uuid, state: &NoteState, now: i64) {
        self.engine.index_note(note, state);
        self.known.insert(note);
        self.removed.remove(&note);
        self.dirty_at.get_or_insert(now);
    }

    /// Ops appliquées à une note (locales ou distantes).
    pub fn on_ops(&mut self, note: Uuid, state: &NoteState, ops: &[Op], now: i64) {
        if ops.is_empty() {
            return;
        }
        if !self.known.contains(&note) {
            return self.index_note(note, state, now);
        }
        self.engine.on_ops(note, state, ops);
        self.dirty_at.get_or_insert(now);
    }

    /// Met l'index à jour pour un éditeur ouvert (ops du journal pas encore vues).
    pub fn on_editor(&mut self, ed: &mut crate::EditorController, now: i64) {
        let ops = ed.take_ops_for_index();
        self.on_ops(ed.note_id, ed.note.state(), &ops, now);
    }

    /// Transcription d'un enregistrement (fonction `transcribe`) : remplace ses segments.
    #[cfg(feature = "transcribe")]
    pub fn set_transcript(&mut self, note: Uuid, recording: nb_model::ids::EntityId, parts: &[nb_search::TranscriptPart], now: i64) {
        self.engine.set_transcript(note, recording, parts);
        self.dirty_at.get_or_insert(now);
    }

    /// Note purgée.
    pub fn remove_note(&mut self, note: Uuid, now: i64) {
        self.engine.remove_note(note);
        self.known.remove(&note);
        self.removed.insert(note);
        self.dirty_at.get_or_insert(now);
    }

    /// Recherche ; `accept` filtre les notes (corbeille, autre espace).
    pub fn search(&mut self, query: &str, limit: usize, accept: impl Fn(Uuid) -> bool) -> Vec<SearchHitView> {
        if query.trim().is_empty() {
            return Vec::new();
        }
        self.engine.search(query, limit, accept).into_iter().map(hit_view).collect()
    }

    /// Document d'une note (extraits, tests).
    pub fn doc(&self, note: Uuid) -> Option<&nb_search::SearchDoc> {
        self.engine.doc(note)
    }

    /// Reconnaissance d'écriture d'une page (`nb-recognize`, indexation en arrière-plan).
    pub fn set_handwriting(&mut self, note: Uuid, r: &nb_search::HandwritingResult, now: i64) {
        self.engine.set_handwriting(note, r);
        self.dirty_at.get_or_insert(now);
    }

    /// Texte d'une page PDF ou d'une image (couche texte de `nb-pdf` ou OCR).
    pub fn set_page_text(&mut self, note: Uuid, page: &nb_search::PdfPageText, now: i64) {
        self.engine.set_pdf_text(note, page);
        self.dirty_at.get_or_insert(now);
    }

    /// Modifications non persistées.
    pub fn is_dirty(&self) -> bool {
        self.dirty_at.is_some()
    }

    /// Écrit les documents modifiés dans le stockage (réglages `search/doc/<uuid>`).
    pub fn persist(&mut self, store: &dyn LibraryStore) -> usize {
        let mut mem = nb_store::MemStore::new();
        let _ = self.engine.persist(&mut mem);
        let mut n = 0;
        for (k, v) in mem.settings_with_prefix(DOC_PREFIX).unwrap_or_default() {
            if store.set_setting(&k, &v).is_ok() {
                n += 1;
            }
        }
        for note in std::mem::take(&mut self.removed) {
            if store.delete_setting(&format!("{DOC_PREFIX}{note}")).is_ok() {
                n += 1;
            }
        }
        self.dirty_at = None;
        n
    }

    /// Travail au repos : persistance 2 s après la dernière modification, puis indexation de
    /// quelques notes sans document. Renvoie vrai s'il reste du travail.
    pub fn idle<S: LibraryStore + NoteStore>(&mut self, store: &S, workspace: Uuid, now: i64) -> bool {
        if !self.backfill_done {
            let notes = store.notes(&NoteFilter { workspace: Some(workspace), trash: TrashFilter::All, ..Default::default() }, NoteSort::default()).unwrap_or_default();
            let missing: Vec<Uuid> = notes.iter().map(|n| n.id).filter(|id| !self.known.contains(id)).take(IDLE_INDEX_BATCH).collect();
            if missing.is_empty() {
                self.backfill_done = true;
            }
            for id in missing {
                match store.open_note(id, nb_model::ids::SiteId(0)) {
                    Ok(note) => self.index_note(id, note.state(), now),
                    Err(_) => {
                        self.known.insert(id);
                    }
                }
            }
        }
        if self.dirty_at.is_some_and(|t| now - t >= IDLE_PERSIST_MS) {
            self.persist(store);
        }
        !self.backfill_done || self.dirty_at.is_some()
    }

    /// Une note est apparue (import, autre fenêtre) : reprendre l'indexation au repos.
    pub fn library_changed(&mut self) {
        self.backfill_done = false;
    }
}

fn parse_uuid(s: &str) -> Option<Uuid> {
    // `Uuid` s'affiche en 32 chiffres hexadécimaux (comme `types::id_of`).
    crate::types::uuid_of(s)
}

/// Correspondance de la recherche dans une note.
#[derive(Clone, Debug, PartialEq)]
pub struct NoteMatch {
    pub key: SegmentKey,
    /// Plage en caractères dans le texte d'origine du segment.
    pub range: std::ops::Range<usize>,
    /// Boîtes de surlignage (pt de page) pour le texte PDF et l'écriture.
    pub boxes: Vec<nb_model::values::Rect>,
}

impl From<FindHit> for NoteMatch {
    fn from(h: FindHit) -> Self {
        NoteMatch { key: h.key, range: h.range, boxes: h.boxes }
    }
}

/// Recherche dans une note (titre exclu) avec le pliage de `nb-search` : correspondances dans
/// l'ordre de lecture.
pub fn find_in_state(note: Uuid, state: &NoteState, query: &str) -> Vec<NoteMatch> {
    if query.trim().is_empty() {
        return Vec::new();
    }
    let doc = nb_search::extract::extract(note, state);
    nb_search::FindCursor::new(&doc, query).hits.into_iter().filter(|h| h.key != SegmentKey::Title).map(NoteMatch::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::NoteStore;

    fn note_with_text(srv: &crate::store::Server, text: &str, title: &str) -> Uuid {
        let c = srv.client();
        let id = crate::types::new_uuid();
        let mut n = nb_model::note::Note::new(nb_model::note::NoteHeader { note_id: id, ..Default::default() }, nb_model::ids::SiteId(4));
        let page = n.add_pages(None, 1, Default::default());
        let b = n.create_text_block(page, nb_model::values::Point::new(10.0, 10.0));
        n.insert_text(b, 0, text);
        n.commit(nb_model::op::Payload::SetMetadata(Box::new(nb_model::entities::MetadataPatch { title: Some(title.into()), ..Default::default() })));
        NoteStore::append_ops(&c, id, n.log().iter().cloned().collect()).unwrap();
        let ws = c.private_workspace().unwrap();
        c.put_note(&nb_store::NoteSummary::new(id, ws, title.to_string(), 0)).unwrap();
        id
    }

    #[test]
    fn library_search_snippets_backfill_and_persist() {
        let srv = crate::store::memory_server();
        let c = srv.client();
        let ws = c.private_workspace().unwrap();
        let a = note_with_text(&srv, "La photosynthèse se déroule dans les chloroplastes.", "Biologie");
        let _b = note_with_text(&srv, "Révolution française de 1789.", "Histoire");
        let mut s = SearchService::load(&c);
        // Indexation au repos des notes sans document.
        assert!(s.idle(&c, ws, 0));
        let hits = s.search("photosynthese", 10, |_| true);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, crate::types::id_of(a));
        let sn = &hits[0].snippets[0];
        let (h0, h1) = sn.highlights[0];
        let word: String = sn.text.chars().skip(h0 as usize).take((h1 - h0) as usize).collect();
        assert_eq!(word, "photosynthèse", "surlignage sur le texte d'origine");
        assert_eq!(sn.source, SnippetSource::Text);
        // Préfixe pendant la frappe, filtre (corbeille…).
        assert_eq!(s.search("chloro", 10, |_| true).len(), 1);
        assert!(s.search("chloro", 10, |_| false).is_empty());
        // Persistance au repos, puis rechargement.
        assert!(s.is_dirty());
        s.idle(&c, ws, IDLE_PERSIST_MS + 1);
        assert!(!s.is_dirty());
        let mut s2 = SearchService::load(&c);
        assert_eq!(s2.search("1789", 10, |_| true).len(), 1);
        // Purge : document effacé.
        s2.remove_note(a, 0);
        s2.persist(&c);
        assert!(SearchService::load(&c).doc(a).is_none());
    }

    #[test]
    fn index_follows_editor_ops() {
        let srv = crate::store::memory_server();
        let c = srv.client();
        let mut ed = crate::EditorController::blank(nb_model::ids::SiteId(3));
        ed.resize(900.0, 700.0);
        let mut s = SearchService::default();
        s.index_note(ed.note_id, ed.note.state(), 0);
        let page = ed.pages[0].id;
        let b = ed.note.create_text_block(page, nb_model::values::Point::new(20.0, 20.0));
        ed.note.insert_text(b, 0, "mitochondrie");
        ed.flush(&c);
        s.on_editor(&mut ed, 1);
        assert_eq!(s.search("mitochondrie", 5, |_| true).len(), 1);
        // Recherche dans la note : pliage et plage d'origine.
        let m = find_in_state(ed.note_id, ed.note.state(), "MITOCHONDRIE");
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].range, 0..12);
    }

    /// ⌘F : accents et casse ignorés, plages en caractères (texte accentué avant la
    /// correspondance), remplacement exact de la plage trouvée.
    #[cfg(feature = "text")]
    #[test]
    fn in_note_find_folds_accents_and_replaces() {
        let mut ed = crate::EditorController::blank(nb_model::ids::SiteId(3));
        ed.resize(900.0, 700.0);
        let page = ed.pages[0].id;
        let b = ed.note.create_text_block(page, nb_model::values::Point::new(20.0, 20.0));
        ed.note.insert_text(b, 0, "Été : l'ÉCOLE et l'école");
        assert_eq!(ed.find_in_note("ecole", false, false), (2, Some(0)));
        assert_eq!(ed.find_in_note("ÉCOLE", true, false).0, 1, "options exactes : nb-text");
        ed.find_in_note("ecole", false, false);
        ed.replace_current("usine");
        assert_eq!(ed.note.state().text(b).unwrap().plain_text(), "Été : l'usine et l'école");
    }
}
