//! Outils d'étude : cartes de révision avec répétition espacée (algorithme
//! de type SM-2 simplifié) et génération de cartes à partir du texte
//! (« Terme : définition » ou « Question ? Réponse »).

use crate::model::new_id;
use crate::Millis;
use serde::{Deserialize, Serialize};

const DAY: i64 = 86_400_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Flashcard {
    pub id: String,
    pub front: String,
    pub back: String,
    #[serde(default = "ease")]
    pub ease: f32,
    #[serde(default)]
    pub interval_days: f32,
    #[serde(default)]
    pub due: Millis,
    #[serde(default)]
    pub reviews: u32,
}

fn ease() -> f32 {
    2.5
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grade {
    /// Pas su.
    Again,
    /// Difficile.
    Hard,
    /// Bien.
    Good,
    /// Facile.
    Easy,
}

impl Flashcard {
    pub fn new(front: impl Into<String>, back: impl Into<String>) -> Self {
        Self { id: new_id(), front: front.into(), back: back.into(), ease: 2.5, interval_days: 0.0, due: 0, reviews: 0 }
    }

    pub fn is_due(&self, now: Millis) -> bool {
        self.due <= now
    }

    pub fn review(&mut self, grade: Grade, now: Millis) {
        self.reviews += 1;
        match grade {
            Grade::Again => {
                self.ease = (self.ease - 0.2).max(1.3);
                self.interval_days = 0.0;
                self.due = now + 60_000;
                return;
            }
            Grade::Hard => {
                self.ease = (self.ease - 0.15).max(1.3);
                self.interval_days = (self.interval_days * 1.2).max(1.0);
            }
            Grade::Good => {
                self.interval_days = if self.interval_days < 1.0 { 1.0 } else { self.interval_days * self.ease };
            }
            Grade::Easy => {
                self.ease += 0.15;
                self.interval_days = if self.interval_days < 1.0 { 4.0 } else { self.interval_days * self.ease * 1.3 };
            }
        }
        self.due = now + (self.interval_days * DAY as f32) as i64;
    }
}

/// Extrait des cartes du texte : lignes « terme : définition »,
/// « terme - définition » ou « question ? réponse ».
pub fn cards_from_text(text: &str) -> Vec<Flashcard> {
    let mut out = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let line = line.trim_start_matches(['-', '•', '*', ' ']);
        let split = if let Some(i) = line.find('?') {
            Some((&line[..=i], &line[i + 1..]))
        } else if let Some(i) = line.find(" : ").or_else(|| line.find(": ")) {
            Some((&line[..i], line[i..].trim_start_matches([' ', ':'])))
        } else {
            line.find(" - ").map(|i| (&line[..i], &line[i + 3..]))
        };
        if let Some((f, b)) = split {
            let (f, b) = (f.trim(), b.trim());
            if !f.is_empty() && !b.is_empty() {
                out.push(Flashcard::new(f, b));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extract() {
        let c = cards_from_text("Mitose : division cellulaire\nQu'est-ce que l'ADN ? Une molécule\nrien");
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].front, "Mitose");
        assert_eq!(c[1].back, "Une molécule");
    }
    #[test]
    fn schedule() {
        let mut c = Flashcard::new("a", "b");
        c.review(Grade::Good, 0);
        assert_eq!(c.due, DAY);
        c.review(Grade::Good, DAY);
        assert!(c.interval_days > 2.0);
    }
}
