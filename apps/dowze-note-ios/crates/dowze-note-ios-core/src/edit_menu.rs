//! Menu d'édition de la sélection (`UIEditMenuInteraction`) : quelles actions proposer selon
//! l'état de la sélection, et la commande `nb_app::commands::EditCommand` de chacune. Même
//! contenu que le menu de sélection du bureau (spec 14, 18) : couper, copier, coller,
//! dupliquer, supprimer, couleur, grouper, ordre, verrou ; image seule : rogner, pivoter,
//! miroir ; rognage en cours : appliquer, annuler, image entière.

use nb_app::commands::EditCommand;

/// État utile au menu (tiré du dernier `EffectRecord`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SelectionState {
    /// Nombre d'éléments sélectionnés.
    pub count: usize,
    pub single_image: bool,
    pub cropping: bool,
    /// Le presse-papiers interne contient des éléments.
    pub can_paste: bool,
    /// Reconnaissance disponible (`nb_app::features::RECOGNIZE` et un moteur installé).
    pub can_convert: bool,
    /// Un seul graphe sélectionné (« Modifier le graphique »).
    pub single_graph: bool,
}

/// Action du menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EditAction {
    Cut,
    Copy,
    Paste,
    Duplicate,
    Delete,
    Recolor(u32),
    Group,
    Ungroup,
    /// 0 premier plan, 1 avancer, 2 reculer, 3 arrière-plan.
    Order(u8),
    Lock,
    UnlockPage,
    Crop,
    CommitCrop,
    CancelCrop,
    ResetCrop,
    Rotate { clockwise: bool },
    Flip { horizontal: bool },
    /// Enregistrer la sélection comme autocollant (coquille : nom demandé, `StickerBook`).
    SaveSticker,
    /// Convertir l'écriture : 0 texte, 1 LaTeX, 2 graphique.
    Convert(u8),
    /// Ouvrir l'éditeur du graphe sélectionné (coquille).
    EditGraph,
}

impl EditAction {
    /// Commande `nb-app` (`None` : traitée par la coquille).
    pub fn command(self) -> Option<EditCommand> {
        Some(match self {
            EditAction::Cut => EditCommand::Cut,
            EditAction::Copy => EditCommand::Copy,
            EditAction::Paste => EditCommand::Paste { at: None },
            EditAction::Duplicate => EditCommand::Duplicate,
            EditAction::Delete => EditCommand::Delete,
            EditAction::Recolor(rgba) => EditCommand::Recolor { rgba },
            EditAction::Group => EditCommand::Group,
            EditAction::Ungroup => EditCommand::Ungroup,
            EditAction::Order(op) => EditCommand::ZOrder { op },
            EditAction::Lock => EditCommand::Lock,
            EditAction::UnlockPage => EditCommand::UnlockPage,
            EditAction::Crop => EditCommand::BeginCrop,
            EditAction::CommitCrop => EditCommand::CommitCrop,
            EditAction::CancelCrop => EditCommand::CancelCrop,
            EditAction::ResetCrop => EditCommand::ResetCrop,
            EditAction::Rotate { clockwise } => EditCommand::RotateImage { clockwise },
            EditAction::Flip { horizontal } => EditCommand::FlipImage { horizontal },
            EditAction::Convert(t) => EditCommand::ConvertSelection {
                target: match t {
                    0 => nb_app::commands::ConvertTarget::Text,
                    1 => nb_app::commands::ConvertTarget::Latex,
                    _ => nb_app::commands::ConvertTarget::Graph,
                },
            },
            EditAction::SaveSticker | EditAction::EditGraph => return None,
        })
    }
}

/// Entrée du menu.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuItem {
    Action { action: EditAction, title: &'static str, symbol: &'static str, destructive: bool },
    Submenu { title: &'static str, symbol: &'static str, items: Vec<MenuItem> },
    /// Groupe affiché en ligne (séparateurs).
    Inline(Vec<MenuItem>),
}

fn act(action: EditAction, title: &'static str, symbol: &'static str) -> MenuItem {
    MenuItem::Action { action, title, symbol, destructive: false }
}

/// Couleurs du sous-menu « Couleur » (`0xRRGGBBAA`) : celles du nuancier de Dowze Note.
pub fn recolor_swatches() -> Vec<(u32, String)> {
    crate::theme::INK_SWATCHES.iter().map(|rgb| ((rgb << 8) | 0xff, crate::a11y::swatch(*rgb))).collect()
}

/// Contenu du menu pour un état.
pub fn selection_menu(s: &SelectionState) -> Vec<MenuItem> {
    if s.cropping {
        return vec![act(EditAction::CommitCrop, crate::l10n::tk("ios-menu-appliquer-rognage"), "checkmark"), act(EditAction::ResetCrop, crate::l10n::tk("ios-menu-image-entiere"), "arrow.up.left.and.arrow.down.right"), act(EditAction::CancelCrop, crate::l10n::tk("ios-menu-annuler"), "xmark")];
    }
    if s.count == 0 {
        let mut v = Vec::new();
        if s.can_paste {
            v.push(act(EditAction::Paste, crate::l10n::tk("ios-menu-coller"), "doc.on.clipboard"));
        }
        v.push(act(EditAction::UnlockPage, crate::l10n::tk("ios-menu-deverrouiller-page"), "lock.open"));
        return v;
    }
    let mut out = vec![MenuItem::Inline(vec![act(EditAction::Cut, crate::l10n::tk("ios-menu-couper"), "scissors"), act(EditAction::Copy, crate::l10n::tk("ios-menu-copier"), "doc.on.doc"), act(EditAction::Duplicate, crate::l10n::tk("ios-menu-dupliquer"), "plus.square.on.square")])];
    if s.can_paste {
        if let MenuItem::Inline(v) = &mut out[0] {
            v.push(act(EditAction::Paste, crate::l10n::tk("ios-menu-coller"), "doc.on.clipboard"));
        }
    }
    let colors = recolor_swatches().into_iter().map(|(c, _)| act(EditAction::Recolor(c), "", "circle.fill")).collect();
    let mut arrange = vec![MenuItem::Submenu { title: crate::l10n::tk("ios-menu-couleur"), symbol: "paintpalette", items: colors }];
    arrange.push(if s.count > 1 { act(EditAction::Group, crate::l10n::tk("ios-menu-grouper"), "square.on.square") } else { act(EditAction::Ungroup, crate::l10n::tk("ios-menu-degrouper"), "square.on.square.dashed") });
    arrange.push(MenuItem::Submenu {
        title: crate::l10n::tk("ios-menu-ordre"),
        symbol: "square.3.layers.3d",
        items: vec![
            act(EditAction::Order(0), crate::l10n::tk("ios-menu-premier-plan"), "square.3.layers.3d.top.filled"),
            act(EditAction::Order(1), crate::l10n::tk("ios-menu-avancer"), "arrow.up.square"),
            act(EditAction::Order(2), crate::l10n::tk("ios-menu-reculer"), "arrow.down.square"),
            act(EditAction::Order(3), crate::l10n::tk("ios-menu-arriere-plan"), "square.3.layers.3d.bottom.filled"),
        ],
    });
    arrange.push(act(EditAction::Lock, crate::l10n::tk("ios-menu-verrouiller"), "lock"));
    arrange.push(act(EditAction::SaveSticker, crate::l10n::tk("ios-menu-enregistrer-comme-autocollant"), "seal"));
    out.push(MenuItem::Inline(arrange));
    if s.single_graph {
        out.push(act(EditAction::EditGraph, crate::l10n::tk("ios-menu-modifier-graphique"), "chart.xyaxis.line"));
    } else if s.can_convert {
        out.push(MenuItem::Submenu {
            title: crate::l10n::tk("ios-menu-convertir"),
            symbol: "character.textbox",
            items: vec![act(EditAction::Convert(0), crate::l10n::tk("ios-menu-texte"), "textformat"), act(EditAction::Convert(1), crate::l10n::tk("ios-menu-formule-latex"), "function"), act(EditAction::Convert(2), crate::l10n::tk("ios-menu-graphique"), "chart.xyaxis.line")],
        });
    }
    if s.single_image {
        out.push(MenuItem::Submenu {
            title: "Image",
            symbol: "photo",
            items: vec![
                act(EditAction::Crop, crate::l10n::tk("ios-menu-rogner"), "crop"),
                act(EditAction::Rotate { clockwise: false }, crate::l10n::tk("ios-menu-pivoter-gauche"), "rotate.left"),
                act(EditAction::Rotate { clockwise: true }, crate::l10n::tk("ios-menu-pivoter-droite"), "rotate.right"),
                act(EditAction::Flip { horizontal: true }, crate::l10n::tk("ios-menu-miroir-horizontal"), "arrow.left.and.right.righttriangle.left.righttriangle.right"),
                act(EditAction::Flip { horizontal: false }, crate::l10n::tk("ios-menu-miroir-vertical"), "arrow.up.and.down.righttriangle.up.righttriangle.down"),
            ],
        });
    }
    out.push(MenuItem::Action { action: EditAction::Delete, title: crate::l10n::tk("ios-menu-supprimer"), symbol: "trash", destructive: true });
    out
}

/// Toutes les actions d'un menu (aplati) — tests et VoiceOver.
pub fn flatten(items: &[MenuItem]) -> Vec<EditAction> {
    let mut v = Vec::new();
    for i in items {
        match i {
            MenuItem::Action { action, .. } => v.push(*action),
            MenuItem::Submenu { items, .. } | MenuItem::Inline(items) => v.extend(flatten(items)),
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menus_by_state() {
        let none = flatten(&selection_menu(&SelectionState { can_paste: true, ..Default::default() }));
        assert_eq!(none, vec![EditAction::Paste, EditAction::UnlockPage]);
        let one = flatten(&selection_menu(&SelectionState { count: 1, ..Default::default() }));
        assert!(one.contains(&EditAction::Ungroup) && !one.contains(&EditAction::Group));
        assert!(one.contains(&EditAction::Order(3)) && one.contains(&EditAction::Lock));
        assert!(!one.contains(&EditAction::Crop));
        assert_eq!(*one.last().unwrap(), EditAction::Delete);
        let many = flatten(&selection_menu(&SelectionState { count: 3, ..Default::default() }));
        assert!(many.contains(&EditAction::Group));
        let img = flatten(&selection_menu(&SelectionState { count: 1, single_image: true, ..Default::default() }));
        assert!(img.contains(&EditAction::Crop) && img.contains(&EditAction::Flip { horizontal: true }));
        let crop = flatten(&selection_menu(&SelectionState { count: 1, single_image: true, cropping: true, ..Default::default() }));
        assert_eq!(crop, vec![EditAction::CommitCrop, EditAction::ResetCrop, EditAction::CancelCrop]);
        assert_eq!(recolor_swatches().len(), 12);
        let conv = flatten(&selection_menu(&SelectionState { count: 2, can_convert: true, ..Default::default() }));
        assert!(conv.contains(&EditAction::Convert(0)) && conv.contains(&EditAction::Convert(2)));
        assert!(!one.contains(&EditAction::Convert(0)));
        let graph = flatten(&selection_menu(&SelectionState { count: 1, single_graph: true, can_convert: true, ..Default::default() }));
        assert!(graph.contains(&EditAction::EditGraph) && !graph.contains(&EditAction::Convert(0)));
    }

    #[test]
    fn commands() {
        assert_eq!(EditAction::Order(2).command(), Some(EditCommand::ZOrder { op: 2 }));
        assert_eq!(EditAction::Recolor(0xff0000ff).command(), Some(EditCommand::Recolor { rgba: 0xff0000ff }));
        assert_eq!(EditAction::Rotate { clockwise: true }.command(), Some(EditCommand::RotateImage { clockwise: true }));
        assert_eq!(EditAction::SaveSticker.command(), None);
        assert_eq!(EditAction::Convert(1).command(), Some(EditCommand::ConvertSelection { target: nb_app::commands::ConvertTarget::Latex }));
        assert_eq!(EditAction::EditGraph.command(), None);
    }
}
