use super::*;
use i_slint_backend_testing::ElementHandle;
use slint::platform::{Key, PointerEventButton, WindowEvent};

fn element(app: &AppWindow, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(app, label).next().unwrap_or_else(|| panic!("Élément absent : {label}"))
}

fn press(app: &AppWindow, text: impl Into<SharedString>) {
    let text = text.into();
    app.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    app.window().dispatch_event(WindowEvent::KeyReleased { text });
    slint::platform::update_timers_and_animations();
}

#[test]
fn sidebar_folder_interactions() {
    use PointerEventButton::{Left, Right};
    i_slint_backend_testing::init_no_event_loop();
    set_server(nb_app::store::memory_server());
    let (app, win) = build_window(&Options::default()).unwrap();
    let (parent, child) = {
        let lib = &mut win.borrow_mut().lib;
        let p = lib.create_named_folder(None, OrganizerKind::Folder, "Parent").unwrap().unwrap();
        let c = lib.create_named_folder(Some(&p), OrganizerKind::Folder, "Enfant").unwrap().unwrap();
        (p, c)
    };
    win.borrow_mut().push_all();
    app.window().set_size(slint::LogicalSize::new(1200., 800.));
    app.show().unwrap();
    let row = |name| element(&app, &tr2("desktop-library-dossier-notes", name, 0));
    let button = |key| element(&app, &format!("{} · Parent", tr(key)));
    let has_child = || app.global::<Lib>().get_rows().iter().any(|r| r.id == child);
    let check_icon = |name| {
        let folder = row(name);
        let icon = folder.query_descendants().match_id("SideRowView::folder-icon").find_first().unwrap();
        let center_y = |e: &ElementHandle| e.absolute_position().y + e.size().height / 2.;
        assert!((center_y(&icon) - center_y(&folder)).abs() < 0.5, "Icône décalée : {name}");
    };

    check_icon("Enfant");
    button("web-library-replier").mock_single_click(Left);
    assert!(!has_child());
    check_icon("Parent");
    assert_eq!(win.borrow().lib.collection, Collection::All);
    row("Parent").mock_single_click(Left);
    assert!(has_child());
    row("Parent").mock_single_click(Left);
    assert!(!has_child());
    assert_eq!(win.borrow().lib.collection, Collection::Folder(parent.clone()));
    row("Parent").mock_single_click(Left);
    assert!(has_child());
    check_icon("Parent");
    assert_eq!(win.borrow().lib.collection, Collection::Folder(parent.clone()));
    assert!(win.borrow().lib.renaming.is_none());

    press(&app, Key::Return);
    assert_eq!(win.borrow().lib.renaming.as_ref(), Some(&parent));
    element(&app, &tr("web-library-nom-dossier"));
    press(&app, "X");
    press(&app, Key::Escape);
    assert!(win.borrow().lib.renaming.is_none());
    assert_eq!(win.borrow().lib.organizer(&parent).unwrap().title, "Parent");

    row("Enfant").mock_single_click(Left);
    press(&app, Key::F2);
    element(&app, &tr("web-library-nom-dossier"));
    press(&app, "X");
    element(&app, &tr("library-all-notes")).mock_single_click(Left);
    slint::platform::update_timers_and_animations();
    assert_eq!(win.borrow().lib.collection, Collection::All);
    assert_eq!(win.borrow().lib.renaming, None);
    assert_eq!(win.borrow().lib.organizer(&child).unwrap().title, "X");

    button("web-library-replier").mock_single_click(Left);
    assert!(!has_child());
    let search = tr("web-library-rechercher-notes-dossiers");
    element(&app, &search).mock_single_click(Left);
    press(&app, "X");
    assert_eq!(app.global::<Lib>().get_folder_results().row_count(), 1);
    row("X").mock_single_click(Left);
    assert!(has_child());
    assert_eq!(win.borrow().lib.collection, Collection::Folder(child.clone()));
    assert!(!app.global::<Lib>().get_searching());
    assert_eq!(element(&app, &search).accessible_value().unwrap_or_default(), "");

    row("X").mock_single_click(Right);
    element(&app, &tr("web-library-nouveau-sous-dossier")).mock_single_click(Left);
    assert_eq!(app.global::<Ui>().get_modal(), "new-folder");
    assert_eq!(app.global::<Ui>().get_d_target(), "X");
    press(&app, Key::Escape);
    assert!(win.borrow().ui.modal.is_none());
    assert_eq!(win.borrow().lib.store.organizers().unwrap().len(), 2);

    // Le survol fait apparaître le bouton même si un autre dossier est sélectionné.
    let pos = row("Parent").absolute_position();
    app.window().dispatch_event(WindowEvent::PointerMoved { position: slint::LogicalPosition::new(pos.x + 50., pos.y + 10.) });
    button("web-editor-plus-options").mock_single_click(Left);
    element(&app, &tr("ios-library-supprimer")).mock_single_click(Left);
    assert_eq!(win.borrow().ui.modal, Some(Modal::DeleteFolder { id: parent.clone() }));
    assert_eq!(win.borrow().lib.collection, Collection::Folder(child.clone()));
    press(&app, Key::Escape);
    row("Parent").mock_single_click(Right);
    element(&app, &tr("web-library-nouveau-sous-dossier")).mock_single_click(Left);
    assert_eq!(app.global::<Ui>().get_modal(), "new-folder");
    element(&app, &tr("web-library-nouveau-sous-dossier"));
    press(&app, "A");
    assert_eq!(app.global::<Ui>().get_d_text(), "A");
    press(&app, Key::Return);
    assert_eq!(win.borrow().ui.modal, None);
    let mut w = win.borrow_mut();
    let view = w.lib.view();
    let new_child = view.rows.iter().find(|r| r.title == "A").unwrap();
    assert!(new_child.selected);
    assert_eq!(w.lib.organizer(&new_child.id).unwrap().parent, uuid_of(&parent));
    drop(w);

    app.global::<Lib>().set_touch_menus(true);
    row("Parent").mock_single_click(Left);
    assert!(!has_child());
    assert_eq!(win.borrow().lib.collection, Collection::Folder(parent));
    button("web-editor-plus-options").mock_single_click(Left);
    element(&app, &tr("ios-common-renommer")).mock_single_click(Left);
    element(&app, &tr("web-library-nom-dossier"));
    press(&app, "Z");
    press(&app, Key::Return);
    assert_eq!(app.global::<Lib>().get_title(), "Z");
    app.hide().unwrap();
    shutdown();
}
