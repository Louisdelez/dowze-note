//! État de l'**indexation en arrière-plan** de l'écriture (inventaire §11 : « l'écriture n'est
//! traitée que lorsque l'app est ouverte ; les notes non indexées apparaissent en tête des
//! résultats »).
//!
//! File de pages à reconnaître, empreinte par page (identifiants + boîtes des traits) et
//! langue : une page n'est reconnue à nouveau que si son encre ou sa langue a changé. L'état
//! est sérialisable (persisté par l'application) ; la reconnaissance elle-même est faite par
//! l'appelant, une page à la fois, quand l'app est au repos.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use nb_model::ids::{PageId, Uuid};
use serde::{Deserialize, Serialize};

/// État d'une page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum PageStatus {
    /// À reconnaître.
    Pending,
    /// Reconnue (nombre de mots).
    Indexed { words: u32 },
    /// Échec (message) ; retentée au prochain changement.
    Failed(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Entry {
    signature: u64,
    language: String,
    status: PageStatus,
}

/// Compteurs pour l'interface (réglages, bandeau « indexation… »).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexStats {
    pub pending: usize,
    pub indexed: usize,
    pub failed: usize,
    pub words: usize,
}

/// Index de l'écriture (état, pas les mots : ceux-ci vont dans `nb-search`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct HandwritingIndex {
    #[serde(with = "pairs")]
    pages: BTreeMap<(Uuid, PageId), Entry>,
    queue: VecDeque<(Uuid, PageId)>,
    /// Pause (mode sécurisé, économie d'énergie, réglage).
    pub paused: bool,
}

/// Table à clés composées ↔ liste de paires (JSON n'accepte que des clés texte).
mod pairs {
    use super::*;
    use serde::{Deserializer, Serializer};

    pub fn serialize<S: Serializer>(m: &BTreeMap<(Uuid, PageId), Entry>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(m.iter())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<(Uuid, PageId), Entry>, D::Error> {
        let v: Vec<((Uuid, PageId), Entry)> = Vec::deserialize(d)?;
        Ok(v.into_iter().collect())
    }
}

impl HandwritingIndex {
    pub fn new() -> Self {
        Self::default()
    }

    /// Pages actuelles d'une note avec leur empreinte : met en file celles qui ont changé (ou
    /// dont la langue a changé), oublie les pages disparues. Renvoie les pages retirées (leur
    /// segment de recherche est à effacer).
    pub fn note_pages(&mut self, note: Uuid, pages: &[(PageId, u64)], language: &str) -> Vec<PageId> {
        let current: BTreeSet<PageId> = pages.iter().map(|p| p.0).collect();
        let gone: Vec<PageId> = self.pages.range((note, PageId::default())..).take_while(|((n, _), _)| *n == note).map(|((_, p), _)| *p).filter(|p| !current.contains(p)).collect();
        for p in &gone {
            self.pages.remove(&(note, *p));
        }
        self.queue.retain(|(n, p)| *n != note || current.contains(p));
        for &(page, signature) in pages {
            let key = (note, page);
            let changed = match self.pages.get(&key) {
                Some(e) => e.signature != signature || e.language != language || matches!(e.status, PageStatus::Pending),
                None => true,
            };
            if changed {
                self.pages.insert(key, Entry { signature, language: language.to_owned(), status: PageStatus::Pending });
                if !self.queue.contains(&key) {
                    self.queue.push_back(key);
                }
            }
        }
        gone
    }

    /// Note supprimée.
    pub fn remove_note(&mut self, note: Uuid) {
        self.pages.retain(|(n, _), _| *n != note);
        self.queue.retain(|(n, _)| *n != note);
    }

    /// La note ouverte passe en tête de file.
    pub fn prioritize(&mut self, note: Uuid) {
        let (mut front, back): (VecDeque<_>, VecDeque<_>) = self.queue.drain(..).partition(|(n, _)| *n == note);
        front.extend(back);
        self.queue = front;
    }

    /// Prochaine page à reconnaître (`None` : rien à faire ou en pause).
    pub fn next_job(&self) -> Option<(Uuid, PageId, u64)> {
        if self.paused {
            return None;
        }
        let key = *self.queue.front()?;
        self.pages.get(&key).map(|e| (key.0, key.1, e.signature))
    }

    /// Résultat d'une page. Ignoré si l'empreinte a changé entre-temps (la page reste en file).
    pub fn complete(&mut self, note: Uuid, page: PageId, signature: u64, result: Result<usize, String>) {
        let key = (note, page);
        let Some(e) = self.pages.get_mut(&key) else {
            self.queue.retain(|k| *k != key);
            return;
        };
        if e.signature != signature {
            return;
        }
        e.status = match result {
            Ok(n) => PageStatus::Indexed { words: n as u32 },
            Err(m) => PageStatus::Failed(m),
        };
        self.queue.retain(|k| *k != key);
    }

    /// État d'une page.
    pub fn status(&self, note: Uuid, page: PageId) -> Option<&PageStatus> {
        self.pages.get(&(note, page)).map(|e| &e.status)
    }

    /// Notes qui ont encore des pages à reconnaître (placées en tête des résultats).
    pub fn pending_notes(&self) -> BTreeSet<Uuid> {
        self.queue.iter().map(|(n, _)| *n).collect()
    }

    pub fn stats(&self) -> IndexStats {
        let mut s = IndexStats::default();
        for e in self.pages.values() {
            match e.status {
                PageStatus::Pending => s.pending += 1,
                PageStatus::Indexed { words } => {
                    s.indexed += 1;
                    s.words += words as usize;
                }
                PageStatus::Failed(_) => s.failed += 1,
            }
        }
        s
    }

    /// Tout reconnaître à nouveau (changement de moteur ou de langue globale).
    pub fn invalidate_all(&mut self) {
        for (k, e) in self.pages.iter_mut() {
            e.status = PageStatus::Pending;
            if !self.queue.contains(k) {
                self.queue.push_back(*k);
            }
        }
    }

    /// Sérialisation (réglage persistant de l'application).
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Option<Self> {
        serde_json::from_str(s).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::sid;

    fn page(i: u32) -> PageId {
        PageId::new(sid(100), i)
    }

    #[test]
    fn queue_lifecycle() {
        let mut ix = HandwritingIndex::new();
        let n = Uuid(7);
        ix.note_pages(n, &[(page(0), 1), (page(1), 2)], "fr");
        assert_eq!(ix.stats().pending, 2);
        let (nn, p, sig) = ix.next_job().unwrap();
        assert_eq!((nn, p, sig), (n, page(0), 1));
        ix.complete(n, p, sig, Ok(12));
        assert_eq!(ix.stats(), IndexStats { pending: 1, indexed: 1, failed: 0, words: 12 });
        // Même empreinte : rien à refaire ; empreinte changée : en file.
        ix.note_pages(n, &[(page(0), 1), (page(1), 2)], "fr");
        assert_eq!(ix.stats().pending, 1);
        ix.note_pages(n, &[(page(0), 9), (page(1), 2)], "fr");
        assert_eq!(ix.stats().pending, 2);
        // Résultat obsolète ignoré.
        ix.complete(n, page(0), 1, Ok(3));
        assert_eq!(ix.status(n, page(0)), Some(&PageStatus::Pending));
        // Page retirée.
        let gone = ix.note_pages(n, &[(page(1), 2)], "fr");
        assert_eq!(gone, vec![page(0)]);
        // Changement de langue.
        ix.complete(n, page(1), 2, Ok(1));
        ix.note_pages(n, &[(page(1), 2)], "de");
        assert_eq!(ix.pending_notes().len(), 1);
        let back = HandwritingIndex::from_json(&ix.to_json()).unwrap();
        assert_eq!(back, ix);
        ix.paused = true;
        assert!(ix.next_job().is_none());
    }

    #[test]
    fn prioritize_open_note() {
        let mut ix = HandwritingIndex::new();
        ix.note_pages(Uuid(1), &[(page(0), 1)], "en");
        ix.note_pages(Uuid(2), &[(page(1), 1)], "en");
        ix.prioritize(Uuid(2));
        assert_eq!(ix.next_job().unwrap().0, Uuid(2));
    }
}
