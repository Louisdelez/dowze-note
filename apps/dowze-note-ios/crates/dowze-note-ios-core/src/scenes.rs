//! Plusieurs notes : une scène (`UIWindowScene`) par note sur iPad, sélecteur de notes sur
//! iPhone ; présentation sur un écran externe (scène de rôle
//! `UIWindowSceneSessionRoleExternalDisplayNonInteractive`).

use crate::geometry::{Rect, Size};
use crate::layout::Idiom;

/// Note affichée par chaque session de scène (`UISceneSession.persistentIdentifier`).
#[derive(Clone, Debug, Default)]
pub struct NoteWindows {
    bound: Vec<(String, String)>,
}

/// Que faire pour ouvrir une note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpenPlan {
    /// La note est déjà dans une autre fenêtre : l'activer.
    ActivateSession(String),
    /// Nouvelle fenêtre (iPad).
    NewWindow,
    /// Dans la fenêtre courante (iPhone : une seule scène ; ou déjà la sienne).
    InPlace,
}

impl NoteWindows {
    /// La session `session` affiche désormais `note` (une note par fenêtre).
    pub fn bind(&mut self, session: &str, note: &str) {
        self.bound.retain(|(s, _)| s != session);
        self.bound.push((session.to_owned(), note.to_owned()));
    }
    /// La session n'affiche plus de note (retour à la bibliothèque, fermeture).
    pub fn unbind(&mut self, session: &str) {
        self.bound.retain(|(s, _)| s != session);
    }
    pub fn session_for(&self, note: &str) -> Option<&str> {
        self.bound.iter().find(|(_, n)| n == note).map(|(s, _)| s.as_str())
    }
    pub fn note_in(&self, session: &str) -> Option<&str> {
        self.bound.iter().find(|(s, _)| s == session).map(|(_, n)| n.as_str())
    }
    /// Ouvrir `note` depuis la session `from`, éventuellement dans une nouvelle fenêtre.
    pub fn plan(&self, idiom: Idiom, note: &str, from: &str, new_window: bool) -> OpenPlan {
        match self.session_for(note) {
            Some(s) if s == from => OpenPlan::InPlace,
            Some(s) if idiom != Idiom::Phone => OpenPlan::ActivateSession(s.to_owned()),
            _ if new_window && idiom != Idiom::Phone => OpenPlan::NewWindow,
            _ => OpenPlan::InPlace,
        }
    }
}

/// Échelle du rendu externe : l'écran montre la même zone que la vue du présentateur
/// (largeur en pt), sur `external_px` pixels (comme la fenêtre de présentation du bureau).
pub fn presentation_scale(external_px: u32, presenter_width_pt: f64) -> f32 {
    (external_px as f64 / presenter_width_pt.max(1.0)) as f32
}

/// Rectangle `content` réduit pour tenir dans `into` (proportions gardées, centré).
pub fn fit_rect(content: Size, into: Size) -> Rect {
    if content.w <= 0.0 || content.h <= 0.0 {
        return Rect::of_size(into);
    }
    let s = (into.w / content.w).min(into.h / content.h);
    let (w, h) = (content.w * s, content.h * s);
    Rect::new((into.w - w) / 2.0, (into.h - h) / 2.0, w, h)
}

/// Hauteur du pan de la vue du présentateur recopiée : l'écran externe garde les proportions
/// de l'écran ; renvoie la hauteur (pt) à montrer pour une largeur donnée.
pub fn mirrored_height(presenter_width_pt: f64, external: Size) -> f64 {
    if external.w <= 0.0 {
        return 0.0;
    }
    presenter_width_pt * external.h / external.w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_window_per_note() {
        let mut w = NoteWindows::default();
        w.bind("A", "n1");
        w.bind("B", "n2");
        assert_eq!(w.plan(Idiom::Pad, "n2", "A", false), OpenPlan::ActivateSession("B".into()));
        assert_eq!(w.plan(Idiom::Pad, "n1", "A", true), OpenPlan::InPlace);
        assert_eq!(w.plan(Idiom::Pad, "n3", "A", true), OpenPlan::NewWindow);
        assert_eq!(w.plan(Idiom::Pad, "n3", "A", false), OpenPlan::InPlace);
        assert_eq!(w.plan(Idiom::Phone, "n2", "A", true), OpenPlan::InPlace);
        w.bind("A", "n3");
        assert_eq!(w.session_for("n1"), None);
        w.unbind("B");
        assert_eq!(w.note_in("B"), None);
        assert_eq!(w.note_in("A"), Some("n3"));
    }

    #[test]
    fn presentation_geometry() {
        assert!((presentation_scale(1920, 960.0) - 2.0).abs() < 1e-6);
        let r = fit_rect(Size::new(612.0, 792.0), Size::new(1920.0, 1080.0));
        assert!((r.h - 1080.0).abs() < 1e-9 && r.x > 0.0 && (r.x * 2.0 + r.w - 1920.0).abs() < 1e-9);
        assert!((mirrored_height(960.0, Size::new(1920.0, 1080.0)) - 540.0).abs() < 1e-9);
    }
}
