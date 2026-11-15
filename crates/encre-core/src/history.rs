//! Historique annuler/rétablir par note, par instantanés de pages.
//!
//! Les pages sont petites (vecteurs de points) : un instantané complet est
//! simple, robuste et rapide. Les assets ne sont pas copiés.

use crate::model::Page;

#[derive(Debug, Clone, Default)]
pub struct History {
    undo: Vec<Vec<Page>>,
    redo: Vec<Vec<Page>>,
    limit: usize,
}

impl History {
    pub fn new(limit: usize) -> Self {
        Self { undo: Vec::new(), redo: Vec::new(), limit: limit.max(1) }
    }

    /// À appeler AVANT une modification, avec l'état courant.
    pub fn checkpoint(&mut self, pages: &[Page]) {
        self.undo.push(pages.to_vec());
        if self.undo.len() > self.limit {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self, current: &mut Vec<Page>) -> bool {
        match self.undo.pop() {
            Some(prev) => {
                self.redo.push(std::mem::replace(current, prev));
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self, current: &mut Vec<Page>) -> bool {
        match self.redo.pop() {
            Some(next) => {
                self.undo.push(std::mem::replace(current, next));
                true
            }
            None => false,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paper::Paper;

    #[test]
    fn undo_redo() {
        let mut h = History::new(10);
        let mut pages = vec![Page::new(Paper::default())];
        h.checkpoint(&pages);
        pages.push(Page::new(Paper::default()));
        assert!(h.undo(&mut pages));
        assert_eq!(pages.len(), 1);
        assert!(h.redo(&mut pages));
        assert_eq!(pages.len(), 2);
        assert!(!h.redo(&mut pages));
    }
}
