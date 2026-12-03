//! Clavier matériel : `UIKeyCommand` (panneau « maintenir ⌘ », barre des menus d'iPadOS).
//! Table et contextes : `dowze_note_ios_core::shortcuts`. Toutes les commandes envoient
//! `dowzeNoteKeyCommand:` dans la chaîne des répondeurs ; le contrôleur au premier plan
//! (bibliothèque, éditeur, trieur) l'interprète avec [`action_of`].

use dowze_note_ios_core::l10n::tk;
use dowze_note_ios_core::shortcuts::{for_context, keys, Action, Context, Shortcut};
use objc2::Message;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{sel, MainThreadMarker};
use objc2_foundation::{NSArray, NSNumber, NSString};
use objc2_ui_kit::{UIKeyCommand, UIKeyModifierFlags, UIMenu, UIMenuBuilder, UIMenuElement, UIMenuOptions};

use super::util::ns;

fn input_of(s: &Shortcut) -> Retained<NSString> {
    unsafe {
        match s.input {
            keys::UP => objc2_ui_kit::UIKeyInputUpArrow.retain(),
            keys::DOWN => objc2_ui_kit::UIKeyInputDownArrow.retain(),
            keys::LEFT => objc2_ui_kit::UIKeyInputLeftArrow.retain(),
            keys::RIGHT => objc2_ui_kit::UIKeyInputRightArrow.retain(),
            keys::ESCAPE => objc2_ui_kit::UIKeyInputEscape.retain(),
            keys::DELETE => ns("\u{8}"),
            other => ns(other),
        }
    }
}

/// Une commande.
pub fn command(s: &Shortcut, mtm: MainThreadMarker) -> Retained<UIKeyCommand> {
    let id = NSNumber::new_u32(s.action.id());
    let plist: &AnyObject = &id;
    let c = unsafe { UIKeyCommand::commandWithTitle_image_action_input_modifierFlags_propertyList(&ns(s.title), None, sel!(dowzeNoteKeyCommand:), &input_of(s), UIKeyModifierFlags(s.mods.0 as isize), Some(plist), mtm) };
    if s.discoverable {
        c.setDiscoverabilityTitle(Some(&ns(s.title)));
    }
    // Les flèches avec ⌘ servent aussi à la navigation système : priorité à l'éditeur.
    if matches!(s.action, Action::PreviousPage | Action::NextPage) {
        c.setWantsPriorityOverSystemBehavior(true);
    }
    c
}

/// Commandes d'un contexte (`keyCommands` des contrôleurs).
pub fn key_commands(ctx: Context, mtm: MainThreadMarker) -> Retained<NSArray<UIKeyCommand>> {
    let v: Vec<Retained<UIKeyCommand>> = for_context(ctx).iter().map(|s| command(s, mtm)).collect();
    NSArray::from_retained_slice(&v)
}

/// Action d'une commande reçue.
pub fn action_of(cmd: &UIKeyCommand) -> Option<Action> {
    let p = cmd.propertyList()?;
    let n = p.downcast_ref::<NSNumber>()?;
    Action::from_id(n.as_u32())
}

fn submenu(title: &str, actions: &[Action], ctx: Context, mtm: MainThreadMarker) -> Retained<UIMenu> {
    let table = for_context(ctx);
    let children: Vec<Retained<UIMenuElement>> = actions.iter().filter_map(|a| table.iter().find(|s| s.action == *a)).map(|s| Retained::into_super(Retained::into_super(command(s, mtm)))).collect();
    UIMenu::menuWithTitle_image_identifier_options_children(&ns(title), None, None, UIMenuOptions::DisplayInline, &NSArray::from_retained_slice(&children), mtm)
}

/// Barre des menus (iPadOS 26 / Mac « Designed for iPad ») : Fichier, Présentation, Note.
pub fn build_main_menu(builder: &ProtocolObject<dyn UIMenuBuilder>, mtm: MainThreadMarker) {
    let file = submenu("Note", &[Action::NewNote, Action::NewNoteFromTemplate, Action::NewWindow, Action::Share, Action::Print], Context::Editor, mtm);
    let view = submenu(tk("ios-keys-affichage"), &[Action::ToggleLibrary, Action::PageSorter, Action::NoteSwitcher, Action::Focus, Action::ZoomIn, Action::ZoomOut, Action::ZoomReset], Context::Editor, mtm);
    let insert_children: Vec<Retained<UIMenuElement>> = {
        let table = for_context(Context::Editor);
        [Action::InsertTextBox, Action::InsertPhoto, Action::InsertMath, Action::InsertGraph, Action::Record]
            .iter()
            .filter_map(|a| table.iter().find(|s| s.action == *a))
            .map(|s| Retained::into_super(Retained::into_super(command(s, mtm))))
            .collect()
    };
    let insert = UIMenu::menuWithTitle_children(&ns(tk("ios-common-inserer")), &NSArray::from_retained_slice(&insert_children), mtm);
    unsafe {
        builder.insertChildMenu_atStartOfMenuForIdentifier(&file, objc2_ui_kit::UIMenuFile);
        builder.insertChildMenu_atStartOfMenuForIdentifier(&view, objc2_ui_kit::UIMenuView);
        builder.insertSiblingMenu_afterMenuForIdentifier(&insert, objc2_ui_kit::UIMenuView);
    }
}
