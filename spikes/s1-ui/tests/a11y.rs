//! Accessibility audit of the Slint tree (the tree AccessKit exposes to
//! VoiceOver / Narrator / Orca). Run: `cargo test --test a11y -- --nocapture`.

use dowze_note_s1_ui::{Dialogs, DialogKind, Library};
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::{ComponentHandle, Model};
use std::collections::BTreeMap;

fn audit(app: &dowze_note_s1_ui::AppWindow, title: &str) -> (usize, usize) {
    let mut by_role: BTreeMap<String, usize> = BTreeMap::new();
    let mut unlabeled = Vec::new();
    let all = ElementQuery::from_root(app)
        .match_predicate(|e| e.accessible_role().is_some_and(|r| r != AccessibleRole::None))
        .find_all();
    for e in &all {
        let role = format!("{:?}", e.accessible_role().unwrap());
        *by_role.entry(role.clone()).or_default() += 1;
        let label = e.accessible_label().unwrap_or_default();
        let interactive = matches!(
            e.accessible_role(),
            Some(AccessibleRole::Button | AccessibleRole::Slider | AccessibleRole::RadioButton | AccessibleRole::Checkbox | AccessibleRole::ListItem)
        );
        if interactive && label.is_empty() && e.accessible_value().unwrap_or_default().is_empty() {
            unlabeled.push(format!("{role} ({:?})", e.type_name()));
        }
    }
    println!("== {title}: {} accessible nodes", by_role.values().sum::<usize>());
    for (r, n) in &by_role {
        println!("   {r:<16} {n}");
    }
    if !unlabeled.is_empty() {
        println!("   unlabeled interactive: {unlabeled:?}");
    }
    (by_role.values().sum(), unlabeled.len())
}

#[test]
fn accessibility_tree() {
    i_slint_backend_testing::init_no_event_loop();
    let app = dowze_note_s1_ui::build_main_for_tests().expect("app");
    app.show().unwrap();
    let (n, bad) = audit(&app, "bibliothèque");
    assert!(n > 30);
    assert_eq!(bad, 0, "every interactive element needs a label");

    // Default action through the accessibility API ("press" a button like VoiceOver would).
    let btn = ElementHandle::find_by_accessible_label(&app, "Nouvelle note").next().expect("new-note button");
    assert_eq!(btn.accessible_role(), Some(AccessibleRole::Button));
    let before = app.global::<Library>().get_notes().iter().count();
    btn.invoke_accessible_default_action();
    assert_eq!(app.get_screen(), 1, "new note opens the editor");
    assert!(app.global::<Library>().get_notes().iter().count() > before);

    let (_, bad) = audit(&app, "éditeur");
    assert_eq!(bad, 0);
    // Width slider is exposed as a slider with value range.
    let sliders = ElementQuery::from_root(&app)
        .match_accessible_role(AccessibleRole::Slider)
        .find_all();
    println!("   sliders: {:?}", sliders.iter().map(|s| (s.accessible_label(), s.accessible_value())).collect::<Vec<_>>());

    app.global::<Dialogs>().set_open(DialogKind::Customise);
    let (_, bad) = audit(&app, "personnaliser la boîte à outils");
    assert_eq!(bad, 0);
}
