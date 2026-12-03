//! Apple Pencil : double-tap, pression (Pencil Pro), survol.
//!
//! `UIPencilInteraction` donne la préférence système (`preferredTapAction`,
//! `preferredSqueezeAction`) ; Dowze Note peut la suivre ou la remplacer (réglage
//! « Double-tap du Pencil », « Pression du Pencil »). Règles d'inventaire §23 :
//!
//! * double-tap : courant ↔ gomme, courant ↔ dernier outil, palette de couleurs, attributs
//!   d'encre, désactivé ;
//! * pression : **brève** → action choisie (palette par défaut, à l'emplacement du survol) ;
//!   **maintenue** → outil temporaire (gomme par défaut) tant que la pression dure, retour à
//!   l'outil précédent au relâchement ;
//! * sans effet avec l'outil « Naviguer » (main).

use serde::{Deserialize, Serialize};

use crate::geometry::Point;

/// Action préférée par le système (`UIPencilPreferredAction`, valeurs brutes 0…6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SystemAction {
    #[default]
    Ignore,
    SwitchEraser,
    SwitchPrevious,
    ShowColorPalette,
    ShowInkAttributes,
    ShowContextualPalette,
    RunSystemShortcut,
}

impl SystemAction {
    /// Valeur brute de `UIPencilPreferredAction`.
    pub fn from_raw(v: isize) -> Self {
        match v {
            1 => SystemAction::SwitchEraser,
            2 => SystemAction::SwitchPrevious,
            3 => SystemAction::ShowColorPalette,
            4 => SystemAction::ShowInkAttributes,
            5 => SystemAction::ShowContextualPalette,
            6 => SystemAction::RunSystemShortcut,
            _ => SystemAction::Ignore,
        }
    }
}

/// Réglage de Dowze Note pour le double-tap.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TapPref {
    /// Suivre Réglages › Apple Pencil.
    #[default]
    FollowSystem,
    Off,
    ToggleEraser,
    SwitchPrevious,
    ShowPalette,
    ShowInkAttributes,
}

/// Réglage de Dowze Note pour la pression brève (Pencil Pro).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SqueezePref {
    #[default]
    FollowSystem,
    Off,
    ShowPalette,
    SwitchPrevious,
    ToggleEraser,
}

/// Outil temporaire pendant une pression maintenue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum HoldPref {
    #[default]
    Eraser,
    PreviousTool,
    Off,
}

/// Commande pour l'éditeur.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PencilCommand {
    None,
    /// Outil courant ↔ gomme.
    ToggleEraser,
    /// Outil courant ↔ outil précédent (`Toolbox::swap_last`).
    SwitchPrevious,
    /// Palette (couleurs, tailles, outils) au point de survol, sinon près de la boîte.
    ShowPalette { at: Option<Point> },
    /// Popover de style de l'outil courant.
    ShowInkAttributes { at: Option<Point> },
    /// Début / fin d'outil temporaire.
    BeginTemporary(HoldPref),
    EndTemporary,
}

/// Phase de la pression (`UIPencilInteractionPhase`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SqueezePhase {
    Began,
    Changed,
    Ended,
    Cancelled,
}

/// Seuil entre pression brève et maintenue (ms).
pub const SQUEEZE_HOLD_MS: f64 = 350.0;

/// Machine à états des interactions du Pencil.
#[derive(Clone, Debug, Default)]
pub struct PencilInteractions {
    pub tap: TapPref,
    pub squeeze: SqueezePref,
    pub hold: HoldPref,
    squeeze_began: Option<f64>,
    temporary: bool,
}

fn from_system(a: SystemAction, at: Option<Point>) -> PencilCommand {
    match a {
        SystemAction::SwitchEraser => PencilCommand::ToggleEraser,
        SystemAction::SwitchPrevious => PencilCommand::SwitchPrevious,
        SystemAction::ShowColorPalette | SystemAction::ShowContextualPalette => PencilCommand::ShowPalette { at },
        SystemAction::ShowInkAttributes => PencilCommand::ShowInkAttributes { at },
        SystemAction::Ignore | SystemAction::RunSystemShortcut => PencilCommand::None,
    }
}

impl PencilInteractions {
    pub fn new(tap: TapPref, squeeze: SqueezePref, hold: HoldPref) -> Self {
        PencilInteractions { tap, squeeze, hold, squeeze_began: None, temporary: false }
    }

    /// Double-tap. `navigating` : outil « Naviguer » actif (aucun effet).
    pub fn on_tap(&self, system: SystemAction, hover: Option<Point>, navigating: bool) -> PencilCommand {
        if navigating {
            return PencilCommand::None;
        }
        match self.tap {
            TapPref::FollowSystem => from_system(system, hover),
            TapPref::Off => PencilCommand::None,
            TapPref::ToggleEraser => PencilCommand::ToggleEraser,
            TapPref::SwitchPrevious => PencilCommand::SwitchPrevious,
            TapPref::ShowPalette => PencilCommand::ShowPalette { at: hover },
            TapPref::ShowInkAttributes => PencilCommand::ShowInkAttributes { at: hover },
        }
    }

    /// Pression (iOS 17.5+, Pencil Pro).
    pub fn on_squeeze(&mut self, phase: SqueezePhase, t: f64, system: SystemAction, hover: Option<Point>, navigating: bool) -> PencilCommand {
        if navigating && !self.temporary {
            self.squeeze_began = None;
            return PencilCommand::None;
        }
        match phase {
            SqueezePhase::Began => {
                self.squeeze_began = Some(t);
                PencilCommand::None
            }
            SqueezePhase::Changed => {
                let held = self.squeeze_began.is_some_and(|b| t - b >= SQUEEZE_HOLD_MS);
                if held && !self.temporary && self.hold != HoldPref::Off {
                    self.temporary = true;
                    return PencilCommand::BeginTemporary(self.hold);
                }
                PencilCommand::None
            }
            SqueezePhase::Ended | SqueezePhase::Cancelled => {
                let began = self.squeeze_began.take();
                if self.temporary {
                    self.temporary = false;
                    return PencilCommand::EndTemporary;
                }
                // Pression maintenue sans outil temporaire (réglage « Off ») : rien.
                let brief = began.is_some_and(|b| t - b < SQUEEZE_HOLD_MS);
                if phase == SqueezePhase::Cancelled || !brief {
                    return PencilCommand::None;
                }
                match self.squeeze {
                    SqueezePref::FollowSystem => from_system(system, hover),
                    SqueezePref::Off => PencilCommand::None,
                    SqueezePref::ShowPalette => PencilCommand::ShowPalette { at: hover },
                    SqueezePref::SwitchPrevious => PencilCommand::SwitchPrevious,
                    SqueezePref::ToggleEraser => PencilCommand::ToggleEraser,
                }
            }
        }
    }

    /// Un outil temporaire est actif.
    pub fn temporary_active(&self) -> bool {
        self.temporary
    }
}

/// Pose du Pencil en survol (`UIHoverGestureRecognizer`, iPadOS 16.1+).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct HoverPose {
    /// Position dans la vue (pt).
    pub pos: Point,
    /// Hauteur normalisée 0 (contact) … 1 (limite de détection), `zOffset`.
    pub z: f64,
    pub altitude: f64,
    pub azimuth: f64,
    /// Roulis (Pencil Pro, iOS 17.5+).
    pub roll: f64,
}

/// Aperçu de la pointe dessiné par le canevas : rayon (px logiques) et opacité.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoverPreview {
    pub center: Point,
    pub radius: f64,
    pub alpha: f64,
}

/// Aperçu de survol : un disque de la largeur du trait au zoom courant, plus net quand la
/// pointe approche. `None` hors de portée.
pub fn hover_preview(pose: &HoverPose, width_pt: f64, zoom: f64) -> Option<HoverPreview> {
    if !(0.0..=1.0).contains(&pose.z) {
        return None;
    }
    let radius = (width_pt * zoom * 0.5).max(1.5);
    let alpha = 0.25 + 0.6 * (1.0 - pose.z);
    Some(HoverPreview { center: pose.pos, radius, alpha })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tap_follows_system_or_override() {
        let p = PencilInteractions::default();
        assert_eq!(p.on_tap(SystemAction::SwitchEraser, None, false), PencilCommand::ToggleEraser);
        assert_eq!(p.on_tap(SystemAction::from_raw(5), Some(Point::new(1.0, 2.0)), false), PencilCommand::ShowPalette { at: Some(Point::new(1.0, 2.0)) });
        assert_eq!(p.on_tap(SystemAction::SwitchEraser, None, true), PencilCommand::None);
        let o = PencilInteractions::new(TapPref::SwitchPrevious, SqueezePref::FollowSystem, HoldPref::Eraser);
        assert_eq!(o.on_tap(SystemAction::SwitchEraser, None, false), PencilCommand::SwitchPrevious);
        let off = PencilInteractions::new(TapPref::Off, SqueezePref::Off, HoldPref::Off);
        assert_eq!(off.on_tap(SystemAction::SwitchEraser, None, false), PencilCommand::None);
    }

    #[test]
    fn squeeze_brief_and_hold() {
        let mut p = PencilInteractions::default();
        let sys = SystemAction::ShowContextualPalette;
        let at = Some(Point::new(5.0, 5.0));
        assert_eq!(p.on_squeeze(SqueezePhase::Began, 0.0, sys, at, false), PencilCommand::None);
        assert_eq!(p.on_squeeze(SqueezePhase::Ended, 120.0, sys, at, false), PencilCommand::ShowPalette { at });
        // Maintenue : gomme temporaire puis retour.
        p.on_squeeze(SqueezePhase::Began, 1000.0, sys, at, false);
        assert_eq!(p.on_squeeze(SqueezePhase::Changed, 1100.0, sys, at, false), PencilCommand::None);
        assert_eq!(p.on_squeeze(SqueezePhase::Changed, 1400.0, sys, at, false), PencilCommand::BeginTemporary(HoldPref::Eraser));
        assert!(p.temporary_active());
        assert_eq!(p.on_squeeze(SqueezePhase::Changed, 1500.0, sys, at, false), PencilCommand::None);
        assert_eq!(p.on_squeeze(SqueezePhase::Ended, 2000.0, sys, at, false), PencilCommand::EndTemporary);
        // Maintenue avec « Off » : rien au relâchement.
        let mut q = PencilInteractions::new(TapPref::FollowSystem, SqueezePref::ShowPalette, HoldPref::Off);
        q.on_squeeze(SqueezePhase::Began, 0.0, sys, None, false);
        assert_eq!(q.on_squeeze(SqueezePhase::Changed, 500.0, sys, None, false), PencilCommand::None);
        assert_eq!(q.on_squeeze(SqueezePhase::Ended, 600.0, sys, None, false), PencilCommand::None);
        // Annulée : rien.
        q.on_squeeze(SqueezePhase::Began, 0.0, sys, None, false);
        assert_eq!(q.on_squeeze(SqueezePhase::Cancelled, 50.0, sys, None, false), PencilCommand::None);
    }

    #[test]
    fn hover() {
        let pose = HoverPose { pos: Point::new(10.0, 10.0), z: 0.5, ..Default::default() };
        let h = hover_preview(&pose, 4.0, 2.0).unwrap();
        assert_eq!(h.radius, 4.0);
        assert!((h.alpha - 0.55).abs() < 1e-9);
        assert!(hover_preview(&HoverPose { z: 1.2, ..pose }, 4.0, 1.0).is_none());
    }
}
