//! Exclusivités de l'interface (`docs/specs/etats-ui.md` §0.2, §1.2, §3.4, §7.1) :
//!
//! * une seule fenêtre modale à la fois (en ouvrir une autre la remplace) ;
//! * un seul popover de premier niveau, plus au plus un enfant si le parent l'accepte ;
//!   rouvrir le même popover le ferme (bascule) ; changer d'outil ferme tout popover ;
//!   la saisie de texte ferme les popovers sauf le menu « / » et le menu émoji ;
//! * un seul panneau latéral à la fois ; rappeler le même le ferme ; largeur 480, bornée 400–640.

use serde::{Deserialize, Serialize};

/// Section des réglages (`modals.recentSetting`, rouverte à la prochaine ouverture).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SettingsSection {
    #[default]
    Account,
    Appearance,
    NoteEditor,
    Handwriting,
    Library,
    RecentlyDeleted,
    About,
    /// Synchronisation (serveur, statut, ops en attente).
    Sync,
}

/// Fenêtres modales.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Modal {
    Settings(SettingsSection),
    About,
    /// Nouveau dossier / sujet / séparateur.
    NewFolder { parent: Option<String>, kind: nb_store::OrganizerKind },
    /// Modifier le dossier (couleur ou émoji).
    EditFolder { id: String },
    RenameNote { id: String },
    /// Modifier les étiquettes d'une note.
    EditTags { id: String },
    /// Confirmation de mise à la corbeille de notes.
    DeleteNotes { ids: Vec<String> },
    /// Confirmation de suppression d'un dossier.
    DeleteFolder { id: String },
    /// Déplacer des notes vers un dossier.
    MoveNotes { ids: Vec<String> },
    /// Vider la corbeille (définitif).
    EmptyTrash,
    /// Choix du papier (nouvelle note ou page courante).
    PaperPicker,
    /// Confirmation de changement de disposition (`confirmLayoutSwitch`).
    LayoutSwitch { to: crate::types::Layout },
    /// Écran de personnalisation de la boîte à outils.
    CustomiseToolbox,
    Export { id: String },
    /// Message d'erreur bloquant (`54-erreurs-etats-globaux.md`).
    Error { title: String, message: String },
    /// Sélecteur de notes (onglets, vue partagée ; `39-multi-notes.md`).
    NoteSwitcher,
    /// Catalogue des modèles de page (`09-modeles.md`).
    Templates { new_note: bool },
}

/// Popovers (`popovers.popover`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Popover {
    /// Plateau de style d'un outil de la boîte (identifiant d'instance).
    ToolStyle { tool: u32 },
    /// Sélecteur de couleur personnalisée (enfant de `ToolStyle`).
    ColorPicker,
    /// Barre de la sélection (menu de sélection lasso).
    Selection,
    /// Menu du bouton « Nouveau » de la bibliothèque.
    NewMenu,
    /// Menu de tri de la bibliothèque.
    Sort,
    /// Menu d'une note (`05-menu-note.md`).
    NoteMenu { id: String },
    /// Menu d'un dossier (`06-menu-dossier.md`).
    FolderMenu { id: String },
    /// Menu du pourcentage de zoom.
    Zoom,
    /// Menu Options ⋯ de la note (`19-options-note.md`).
    NoteOptions,
    /// Menu « / » du texte.
    SlashCommand,
    /// Outils qui ne tiennent pas dans la boîte à outils (chevron).
    MoreTools,
    /// Autocollants personnels (insertion).
    Stickers,
    /// Menu émoji « : ».
    Emoji,
}

impl Popover {
    /// Le popover accepte-t-il cet enfant ?
    fn accepts_child(&self, child: &Popover) -> bool {
        matches!((self, child), (Popover::ToolStyle { .. }, Popover::ColorPicker))
    }
}

/// Panneaux latéraux (`layout.sideTrayMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SidePanel {
    Learn,
    Comments,
    VersionHistory,
    Chat,
    Transcript,
}

/// Présentation (`47-presentation.md`) : l'écran externe recopie la note de **gauche** (principale ;
/// la seconde note de la vue partagée reste privée) ou celle de **droite**.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PresentMode {
    #[default]
    Left,
    Right,
}

pub const SIDE_WIDTH_DEFAULT: f32 = 480.0;
pub const SIDE_WIDTH_MIN: f32 = 400.0;
pub const SIDE_WIDTH_MAX: f32 = 640.0;

/// État des surfaces exclusives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UiState {
    pub modal: Option<Modal>,
    pub popover: Option<Popover>,
    pub child_popover: Option<Popover>,
    pub side_panel: Option<SidePanel>,
    pub side_width: f32,
    /// Gestionnaire de pages (bascule `pageManagerIsOpen`).
    pub page_manager_open: bool,
    /// Dernière section de réglages consultée.
    pub recent_setting: SettingsSection,
    /// Mode concentration : barres et boîte à outils masquées.
    #[serde(default)]
    pub focus_mode: bool,
    /// Présentation en cours (écran externe).
    #[serde(default)]
    pub presenting: Option<PresentMode>,
    /// Révision : incrémentée à chaque changement (les coquilles ne redessinent que si elle bouge).
    pub revision: u64,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            modal: None,
            popover: None,
            child_popover: None,
            side_panel: None,
            side_width: SIDE_WIDTH_DEFAULT,
            page_manager_open: false,
            recent_setting: SettingsSection::Account,
            focus_mode: false,
            presenting: None,
            revision: 0,
        }
    }
}

impl UiState {
    fn bump(&mut self) {
        self.revision += 1;
    }

    /// Ouvre une modale (remplace celle qui est ouverte) ; ferme les popovers.
    pub fn open_modal(&mut self, m: Modal) {
        if let Modal::Settings(s) = &m {
            self.recent_setting = *s;
        }
        self.popover = None;
        self.child_popover = None;
        self.modal = Some(m);
        self.bump();
    }

    /// Ouvre les réglages sur la dernière section consultée.
    pub fn open_settings(&mut self) {
        let s = self.recent_setting;
        self.open_modal(Modal::Settings(s));
    }

    pub fn close_modal(&mut self) {
        if self.modal.take().is_some() {
            self.bump();
        }
    }

    /// Bascule un popover de premier niveau : rouvrir le même le ferme.
    pub fn toggle_popover(&mut self, p: Popover) {
        if self.popover.as_ref() == Some(&p) {
            self.popover = None;
        } else {
            self.popover = Some(p);
        }
        self.child_popover = None;
        self.bump();
    }

    /// Ferme `p` s'il est ouvert ; fermer un autre type ne fait rien.
    pub fn close_popover(&mut self, p: &Popover) {
        if self.popover.as_ref() == Some(p) {
            self.popover = None;
            self.child_popover = None;
            self.bump();
        }
    }

    /// Ouvre un enfant si le parent l'accepte. Renvoie vrai si ouvert.
    pub fn open_child_popover(&mut self, child: Popover) -> bool {
        match &self.popover {
            Some(parent) if parent.accepts_child(&child) => {
                self.child_popover = if self.child_popover.as_ref() == Some(&child) { None } else { Some(child) };
                self.bump();
                true
            }
            _ => false,
        }
    }

    pub fn close_popovers(&mut self) {
        if self.popover.is_some() || self.child_popover.is_some() {
            self.popover = None;
            self.child_popover = None;
            self.bump();
        }
    }

    /// Changement d'outil : tout popover se ferme.
    pub fn on_tool_changed(&mut self) {
        self.close_popovers();
    }

    /// Saisie de texte : ferme tout popover sauf « / » et émoji.
    pub fn on_text_typing(&mut self) {
        if !matches!(self.popover, Some(Popover::SlashCommand) | Some(Popover::Emoji)) {
            self.close_popovers();
        }
    }

    /// Bascule un panneau latéral (un seul à la fois).
    pub fn toggle_side_panel(&mut self, p: SidePanel) {
        self.side_panel = if self.side_panel == Some(p) { None } else { Some(p) };
        self.bump();
    }

    pub fn set_side_width(&mut self, w: f32) {
        self.side_width = w.clamp(SIDE_WIDTH_MIN, SIDE_WIDTH_MAX);
        self.bump();
    }

    pub fn toggle_page_manager(&mut self) {
        self.page_manager_open = !self.page_manager_open;
        self.bump();
    }

    /// Bascule le mode concentration (ferme les popovers).
    pub fn toggle_focus_mode(&mut self) {
        self.focus_mode = !self.focus_mode;
        self.popover = None;
        self.child_popover = None;
        self.bump();
    }

    /// Démarre, change ou arrête (`None`) la présentation.
    pub fn set_presenting(&mut self, mode: Option<PresentMode>) {
        if self.presenting != mode {
            self.presenting = mode;
            self.bump();
        }
    }

    /// Échap : ferme la surface la plus haute (enfant, popover, modale), puis quitte le mode
    /// concentration, puis la présentation. Renvoie vrai si quelque chose a été fermé.
    pub fn escape(&mut self) -> bool {
        let closed = self.child_popover.take().is_some()
            || self.popover.take().is_some()
            || self.modal.take().is_some()
            || std::mem::take(&mut self.focus_mode)
            || self.presenting.take().is_some();
        if !closed {
            return false;
        }
        self.bump();
        true
    }

    /// Une surface bloque-t-elle le canevas (modale ouverte) ?
    pub fn is_modal_open(&self) -> bool {
        self.modal.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_modal_one_popover_toggles() {
        let mut ui = UiState::default();
        ui.toggle_popover(Popover::Sort);
        assert_eq!(ui.popover, Some(Popover::Sort));
        ui.toggle_popover(Popover::Sort);
        assert_eq!(ui.popover, None, "rouvrir le même popover le ferme");
        ui.toggle_popover(Popover::ToolStyle { tool: 1 });
        assert!(ui.open_child_popover(Popover::ColorPicker));
        ui.toggle_popover(Popover::Sort);
        assert_eq!(ui.child_popover, None, "remplacer le parent ferme l'enfant");
        assert!(!ui.open_child_popover(Popover::ColorPicker), "le tri n'accepte pas d'enfant");
        ui.close_popover(&Popover::NewMenu);
        assert_eq!(ui.popover, Some(Popover::Sort), "fermer un autre type ne fait rien");
        ui.open_modal(Modal::About);
        assert_eq!(ui.popover, None);
        ui.open_modal(Modal::EmptyTrash);
        assert_eq!(ui.modal, Some(Modal::EmptyTrash), "une seule modale");
    }

    #[test]
    fn side_panel_and_settings_memory() {
        let mut ui = UiState::default();
        ui.toggle_side_panel(SidePanel::Learn);
        ui.toggle_side_panel(SidePanel::Comments);
        assert_eq!(ui.side_panel, Some(SidePanel::Comments));
        ui.toggle_side_panel(SidePanel::Comments);
        assert_eq!(ui.side_panel, None);
        ui.set_side_width(900.0);
        assert_eq!(ui.side_width, 640.0);
        ui.open_modal(Modal::Settings(SettingsSection::Appearance));
        ui.close_modal();
        ui.open_settings();
        assert_eq!(ui.modal, Some(Modal::Settings(SettingsSection::Appearance)));
    }

    #[test]
    fn typing_and_tool_change_close_popovers() {
        let mut ui = UiState::default();
        ui.toggle_popover(Popover::SlashCommand);
        ui.on_text_typing();
        assert_eq!(ui.popover, Some(Popover::SlashCommand));
        ui.toggle_popover(Popover::ToolStyle { tool: 2 });
        ui.on_text_typing();
        assert_eq!(ui.popover, None);
        ui.toggle_popover(Popover::ToolStyle { tool: 2 });
        ui.on_tool_changed();
        assert_eq!(ui.popover, None);
        ui.open_modal(Modal::About);
        assert!(ui.escape());
        assert!(!ui.escape());
    }

    #[test]
    fn focus_and_presentation_close_last_on_escape() {
        let mut ui = UiState::default();
        ui.toggle_focus_mode();
        ui.set_presenting(Some(PresentMode::Right));
        ui.toggle_popover(Popover::MoreTools);
        assert!(ui.focus_mode, "un popover n'arrête pas la concentration");
        assert!(ui.escape());
        assert_eq!(ui.popover, None);
        assert!(ui.focus_mode);
        assert!(ui.escape());
        assert!(!ui.focus_mode);
        assert_eq!(ui.presenting, Some(PresentMode::Right));
        assert!(ui.escape());
        assert_eq!(ui.presenting, None);
        assert!(!ui.escape());
        ui.toggle_popover(Popover::Stickers);
        ui.toggle_focus_mode();
        assert_eq!(ui.popover, None, "entrer en concentration ferme les popovers");
    }
}
