//! Raccourcis clavier (clavier matériel sur iPad, `UIKeyCommand`), inventaire §25.
//!
//! La coquille transforme chaque entrée en `UIKeyCommand` (titre affiché dans le panneau
//! « maintenir ⌘ » et dans la barre des menus d'iPadOS) ; l'action est renvoyée à la coquille
//! par son identifiant ([`Action::id`]) dans `propertyList`.

/// Modificateurs, mêmes bits que `UIKeyModifierFlags`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Mods(pub u32);

impl Mods {
    pub const NONE: Mods = Mods(0);
    pub const SHIFT: Mods = Mods(1 << 17);
    pub const CONTROL: Mods = Mods(1 << 18);
    pub const ALT: Mods = Mods(1 << 19);
    pub const CMD: Mods = Mods(1 << 20);
    pub const fn or(self, o: Mods) -> Mods {
        Mods(self.0 | o.0)
    }
}

/// Touches spéciales (constantes `UIKeyInput*` côté UIKit).
pub mod keys {
    pub const UP: &str = "{up}";
    pub const DOWN: &str = "{down}";
    pub const LEFT: &str = "{left}";
    pub const RIGHT: &str = "{right}";
    pub const ESCAPE: &str = "{escape}";
    pub const DELETE: &str = "{delete}";
    pub const SPACE: &str = " ";
    pub const TAB: &str = "\t";
}

/// Contexte où le raccourci est actif.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Context {
    /// Partout (bibliothèque et éditeur).
    Global,
    Library,
    /// Éditeur, hors saisie de texte.
    Editor,
    /// Saisie dans une zone de texte.
    Text,
    /// Gestionnaire de pages.
    PageSorter,
}

/// Action.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    NewNote,
    NewNoteFromTemplate,
    NewWindow,
    Duplicate,
    Settings,
    ToggleLibrary,
    Help,
    Find,
    FindNext,
    FindPrevious,
    Undo,
    Redo,
    Print,
    Share,
    PageSorter,
    NoteSwitcher,
    Focus,
    NightMode,
    ZoomReset,
    ZoomIn,
    ZoomOut,
    PreviousPage,
    NextPage,
    NextView,
    PreviousView,
    InsertTextBox,
    InsertPhoto,
    InsertMath,
    InsertGraph,
    AudioBack,
    AudioForward,
    Record,
    /// ⌘1…⌘9 : n-ième outil sélectionnable de la boîte.
    Tool(u8),
    Bold,
    Italic,
    Underline,
    Indent,
    Outdent,
    Escape,
    Copy,
    Cut,
    Paste,
    Delete,
    SelectAll,
}

impl Action {
    /// Identifiant stable (clé de `propertyList`).
    pub fn id(self) -> u32 {
        match self {
            Action::Tool(n) => 1000 + n as u32,
            a => ALL_SIMPLE.iter().position(|x| *x == a).map(|i| i as u32 + 1).unwrap_or(0),
        }
    }
    pub fn from_id(id: u32) -> Option<Action> {
        if (1001..=1009).contains(&id) {
            return Some(Action::Tool((id - 1000) as u8));
        }
        ALL_SIMPLE.get((id as usize).checked_sub(1)?).copied()
    }
}

const ALL_SIMPLE: [Action; 43] = [
    Action::NewNote,
    Action::NewNoteFromTemplate,
    Action::NewWindow,
    Action::Duplicate,
    Action::Settings,
    Action::ToggleLibrary,
    Action::Help,
    Action::Find,
    Action::FindNext,
    Action::FindPrevious,
    Action::Undo,
    Action::Redo,
    Action::Print,
    Action::Share,
    Action::PageSorter,
    Action::NoteSwitcher,
    Action::Focus,
    Action::NightMode,
    Action::ZoomReset,
    Action::ZoomIn,
    Action::ZoomOut,
    Action::PreviousPage,
    Action::NextPage,
    Action::NextView,
    Action::PreviousView,
    Action::InsertTextBox,
    Action::InsertPhoto,
    Action::InsertMath,
    Action::InsertGraph,
    Action::AudioBack,
    Action::AudioForward,
    Action::Record,
    Action::Bold,
    Action::Italic,
    Action::Underline,
    Action::Indent,
    Action::Outdent,
    Action::Escape,
    Action::Copy,
    Action::Cut,
    Action::Paste,
    Action::Delete,
    Action::SelectAll,
];

/// Un raccourci.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shortcut {
    pub input: &'static str,
    pub mods: Mods,
    pub action: Action,
    /// Titre (français) affiché par iPadOS.
    pub title: &'static str,
    pub context: Context,
    /// Le système l'affiche dans le panneau des raccourcis (`discoverabilityTitle`).
    pub discoverable: bool,
}

const fn sc(input: &'static str, mods: Mods, action: Action, title: &'static str, context: Context) -> Shortcut {
    Shortcut { input, mods, action, title, context, discoverable: true }
}

/// Table complète.
pub fn table() -> Vec<Shortcut> {
    use Action as A;
    use Context as C;
    let cmd = Mods::CMD;
    let sh = Mods::SHIFT;
    let alt = Mods::ALT;
    let ctl = Mods::CONTROL;
    let mut v = vec![
        sc("n", cmd, A::NewNote, crate::l10n::tk("ios-shortcut-nouvelle-note"), C::Global),
        sc("n", cmd.or(alt), A::NewNoteFromTemplate, crate::l10n::tk("ios-shortcut-nouvelle-note-depuis-modele"), C::Global),
        sc("n", cmd.or(sh), A::NewWindow, crate::l10n::tk("ios-shortcut-nouvelle-fenetre"), C::Global),
        sc(",", cmd, A::Settings, crate::l10n::tk("ios-shortcut-reglages"), C::Global),
        sc("l", cmd.or(alt), A::ToggleLibrary, crate::l10n::tk("ios-shortcut-afficher-masquer-bibliotheque"), C::Global),
        sc("/", cmd, A::Help, crate::l10n::tk("ios-shortcut-aide"), C::Global),
        sc("f", cmd, A::Find, crate::l10n::tk("ios-shortcut-rechercher"), C::Global),
        sc("g", cmd, A::FindNext, crate::l10n::tk("ios-shortcut-resultat-suivant"), C::Global),
        sc("g", cmd.or(sh), A::FindPrevious, crate::l10n::tk("ios-shortcut-resultat-precedent"), C::Global),
        sc("d", cmd, A::Duplicate, crate::l10n::tk("ios-shortcut-dupliquer"), C::Library),
        sc(keys::DELETE, cmd, A::Delete, crate::l10n::tk("ios-shortcut-mettre-corbeille"), C::Library),
        sc("z", cmd, A::Undo, crate::l10n::tk("ios-shortcut-annuler"), C::Editor),
        sc("z", cmd.or(sh), A::Redo, crate::l10n::tk("ios-shortcut-retablir"), C::Editor),
        sc("p", cmd, A::Print, crate::l10n::tk("ios-shortcut-imprimer"), C::Editor),
        sc("e", cmd.or(alt), A::Share, crate::l10n::tk("ios-shortcut-partager"), C::Editor),
        sc("p", cmd.or(alt), A::PageSorter, crate::l10n::tk("ios-shortcut-gestionnaire-pages"), C::Editor),
        sc("s", cmd.or(sh), A::NoteSwitcher, crate::l10n::tk("ios-shortcut-selecteur-notes"), C::Editor),
        sc("f", cmd.or(sh), A::Focus, crate::l10n::tk("ios-shortcut-mode-concentration"), C::Editor),
        sc("i", cmd, A::NightMode, crate::l10n::tk("ios-shortcut-mode-nuit"), C::Editor),
        sc("0", ctl, A::ZoomReset, crate::l10n::tk("ios-shortcut-zoom-100"), C::Editor),
        sc("+", cmd, A::ZoomIn, crate::l10n::tk("ios-shortcut-zoom-avant"), C::Editor),
        sc("-", cmd, A::ZoomOut, crate::l10n::tk("ios-shortcut-zoom-arriere"), C::Editor),
        sc(keys::UP, cmd, A::PreviousPage, crate::l10n::tk("ios-shortcut-page-precedente"), C::Editor),
        sc(keys::DOWN, cmd, A::NextPage, crate::l10n::tk("ios-shortcut-page-suivante"), C::Editor),
        sc(keys::SPACE, Mods::NONE, A::NextView, crate::l10n::tk("ios-shortcut-vue-suivante"), C::Editor),
        sc(keys::SPACE, sh, A::PreviousView, crate::l10n::tk("ios-shortcut-vue-precedente"), C::Editor),
        sc("t", cmd.or(sh), A::InsertTextBox, crate::l10n::tk("ios-shortcut-zone-texte"), C::Editor),
        sc("i", cmd.or(sh), A::InsertPhoto, crate::l10n::tk("ios-shortcut-photo"), C::Editor),
        sc("m", cmd.or(sh), A::InsertMath, crate::l10n::tk("ios-shortcut-maths"), C::Editor),
        sc("m", cmd.or(sh).or(alt), A::InsertGraph, crate::l10n::tk("ios-shortcut-graphe"), C::Editor),
        sc(keys::LEFT, ctl.or(sh), A::AudioBack, crate::l10n::tk("ios-shortcut-audio-10-s"), C::Editor),
        sc(keys::RIGHT, ctl.or(sh), A::AudioForward, crate::l10n::tk("ios-shortcut-audio-10-s-2"), C::Editor),
        sc("r", cmd.or(alt), A::Record, crate::l10n::tk("ios-shortcut-enregistrer"), C::Editor),
        sc(keys::ESCAPE, Mods::NONE, A::Escape, crate::l10n::tk("ios-shortcut-fermer"), C::Editor),
        sc("c", cmd, A::Copy, crate::l10n::tk("ios-shortcut-copier"), C::Editor),
        sc("x", cmd, A::Cut, crate::l10n::tk("ios-shortcut-couper"), C::Editor),
        sc("v", cmd, A::Paste, crate::l10n::tk("ios-shortcut-coller"), C::Editor),
        sc("a", cmd, A::SelectAll, crate::l10n::tk("ios-shortcut-tout-selectionner"), C::Editor),
        sc(keys::DELETE, Mods::NONE, A::Delete, crate::l10n::tk("ios-shortcut-supprimer-selection"), C::Editor),
        sc("b", cmd, A::Bold, crate::l10n::tk("ios-shortcut-gras"), C::Text),
        sc("i", cmd, A::Italic, crate::l10n::tk("ios-shortcut-italique"), C::Text),
        sc("u", cmd, A::Underline, crate::l10n::tk("ios-shortcut-souligne"), C::Text),
        sc(keys::TAB, Mods::NONE, A::Indent, crate::l10n::tk("ios-shortcut-augmenter-retrait"), C::Text),
        sc(keys::TAB, sh, A::Outdent, crate::l10n::tk("ios-shortcut-diminuer-retrait"), C::Text),
        sc(keys::ESCAPE, Mods::NONE, A::Escape, crate::l10n::tk("ios-shortcut-terminer-saisie"), C::Text),
        sc("c", cmd, A::Copy, crate::l10n::tk("ios-shortcut-copier"), C::PageSorter),
        sc("x", cmd, A::Cut, crate::l10n::tk("ios-shortcut-couper"), C::PageSorter),
        sc("v", cmd, A::Paste, crate::l10n::tk("ios-shortcut-coller"), C::PageSorter),
        sc(keys::DELETE, Mods::NONE, A::Delete, crate::l10n::tk("ios-shortcut-supprimer"), C::PageSorter),
        sc(keys::ESCAPE, Mods::NONE, A::Escape, crate::l10n::tk("ios-shortcut-fermer"), C::PageSorter),
    ];
    const DIGITS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
    const TITLES: [&str; 9] = ["ios-shortcut-outil-1", "ios-shortcut-outil-2", "ios-shortcut-outil-3", "ios-shortcut-outil-4", "ios-shortcut-outil-5", "ios-shortcut-outil-6", "ios-shortcut-outil-7", "ios-shortcut-outil-8", "ios-shortcut-outil-9"];
    for i in 0..9 {
        v.push(sc(DIGITS[i], cmd, A::Tool(i as u8 + 1), crate::l10n::tk(TITLES[i]), C::Editor));
    }
    v
}

/// Raccourcis actifs dans un contexte (le global s'ajoute partout ; en saisie de texte, les
/// raccourcis de l'éditeur qui entrent en conflit — ⌘I, Espace, Suppr — sont retirés).
pub fn for_context(ctx: Context) -> Vec<Shortcut> {
    let all = table();
    let text: Vec<(&str, Mods)> = all.iter().filter(|s| s.context == Context::Text).map(|s| (s.input, s.mods)).collect();
    all.iter()
        .filter(|s| match ctx {
            Context::Text => s.context == Context::Text || s.context == Context::Global || (s.context == Context::Editor && !text.contains(&(s.input, s.mods)) && s.mods.0 & Mods::CMD.0 != 0 && !matches!(s.action, Action::Copy | Action::Cut | Action::Paste | Action::SelectAll)),
            c => s.context == c || s.context == Context::Global,
        })
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn no_conflicts_inside_a_context() {
        for ctx in [Context::Library, Context::Editor, Context::Text, Context::PageSorter] {
            let mut seen = HashSet::new();
            for s in for_context(ctx) {
                assert!(seen.insert((s.input, s.mods)), "conflit {ctx:?} : {} {:?}", s.input, s.mods);
            }
        }
    }

    #[test]
    fn ids_round_trip_and_text_overrides() {
        for s in table() {
            assert_eq!(Action::from_id(s.action.id()), Some(s.action), "{:?}", s.action);
        }
        let t = for_context(Context::Text);
        let cmd_i: Vec<_> = t.iter().filter(|s| s.input == "i" && s.mods == Mods::CMD).collect();
        assert_eq!(cmd_i.len(), 1);
        assert_eq!(cmd_i[0].action, Action::Italic);
        assert!(!t.iter().any(|s| s.input == keys::SPACE));
        assert!(t.iter().any(|s| s.action == Action::Undo));
        assert_eq!(for_context(Context::Editor).iter().filter(|s| matches!(s.action, Action::Tool(_))).count(), 9);
    }
}
