//! Aides communes aux tests d'intégration.
#![allow(dead_code)]

use std::path::PathBuf;

use nb_model::op::BODY_TEXT;
use nb_model::prelude::*;
use nb_text::raster::{png_diff, Canvas};
use nb_text::{DisplayList, FieldSnapshot, FontOptions, FontSystem, TextEngine};

/// Moteur déterministe (polices embarquées seulement).
pub fn engine() -> TextEngine {
    TextEngine::new(FontSystem::new(FontOptions::deterministic()))
}

/// Construit le corps d'une note paragraphe par paragraphe.
pub struct Doc {
    pub note: Note,
    pub field: EntityId,
    paras: usize,
}

impl Doc {
    pub fn new() -> Self {
        let mut note = Note::new(NoteHeader::default(), SiteId(1));
        note.append_page();
        Doc { note, field: BODY_TEXT, paras: 0 }
    }

    pub fn len(&self) -> usize {
        self.note.state().text(self.field).map_or(0, |t| t.len())
    }

    /// Ajoute un paragraphe ; renvoie le rang de son premier caractère.
    pub fn para(&mut self, text: &str, style: ParagraphStylePatch) -> usize {
        let mut start = self.len();
        if self.paras > 0 {
            self.note.insert_text(self.field, start, "\n");
            start += 1;
        }
        self.paras += 1;
        self.note.insert_text(self.field, start, text);
        // Le texte ajouté en fin hérite des marques extensibles : on repart d'un style neutre.
        if !text.is_empty() {
            self.note.clear_char_style(self.field, start..start + text.chars().count());
        }
        // Un nouveau paragraphe hérite du style du précédent : on pose le style complet.
        let mut full = ParagraphStyle::default();
        full.apply_patch(&style);
        self.note.set_paragraph_style(self.field, start..start + text.chars().count().max(1), full.into());
        start
    }

    pub fn plain(&mut self, text: &str) -> usize {
        self.para(text, ParagraphStylePatch::default())
    }

    /// Applique un style à la sous-chaîne `needle` du paragraphe commençant à `start`.
    pub fn style(&mut self, start: usize, needle: &str, style: CharStylePatch) {
        let text = self.note.state().text(self.field).unwrap().plain_text();
        let chars: Vec<char> = text.chars().collect();
        let n: Vec<char> = needle.chars().collect();
        let pos = (start..chars.len()).find(|&i| chars[i..].starts_with(&n)).expect("sous-chaîne");
        self.note.set_char_style(self.field, pos..pos + n.len(), style);
    }

    pub fn snapshot(&self) -> FieldSnapshot {
        FieldSnapshot::from_rich_text(self.note.state().text(self.field).unwrap())
    }
}

pub fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("golden")
}

/// Rend une liste d'affichage et la compare à `golden/<name>.png` (créée si absente ou si
/// `UPDATE_GOLDEN=1`). Renvoie le chemin de l'image.
pub fn check_golden(name: &str, list: &DisplayList, w: f32, h: f32, extra: impl FnOnce(&mut Canvas)) -> PathBuf {
    let mut c = Canvas::new(w, h, 2.0, Color::WHITE);
    extra(&mut c);
    c.draw(list);
    let png = c.to_png();
    let path = golden_dir().join(format!("{name}.png"));
    let update = std::env::var("UPDATE_GOLDEN").is_ok_and(|v| v == "1");
    if update || !path.exists() {
        std::fs::write(&path, &png).unwrap();
        return path;
    }
    let old = std::fs::read(&path).unwrap();
    let diff = png_diff(&old, &png, 24).unwrap_or(1.0);
    if diff > 0.002 {
        let out = golden_dir().join(format!("{name}.actual.png"));
        std::fs::write(&out, &png).unwrap();
        panic!("{name} : {:.3} % de pixels différents (voir {})", diff * 100.0, out.display());
    }
    path
}
