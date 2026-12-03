//! Éditeur (spec 10) : canevas Metal plein écran, boîte à outils flottante, barre de
//! navigation (retour, titre renommable, annuler/rétablir, micro, gestionnaire de pages,
//! partage, menu « ⋯ »), barre d'enregistrement, menu d'édition de la sélection
//! (`EditCommand`), mode concentration, présentation sur écran externe, sélecteur de notes,
//! modèles, autocollants, image → encre, cartes d'étude, recherche, exports, raccourcis clavier,
//! saisie de texte.

use dowze_note_ios_core::l10n::tk;
use std::cell::{Cell, OnceCell, RefCell};

use dowze_note_ios_core::layout::{self, NavItem, PopoverKind};
use dowze_note_ios_core::shortcuts::{Action, Context};
use dowze_note_ios_core::Rect;
use dowze_note_ios_core::edit_menu::{selection_menu as menu_model, EditAction, MenuItem, SelectionState};
use dowze_note_ios_core::formats::ExportKind;
use nb_app::api::{Command, EditorRecord, Reply};
use nb_app::audio::AudioCommand;
use nb_app::commands::{EditCommand, EffectRecord};
use nb_app::toolbox::ToolKind;
use nb_app::types::Layout;
use objc2::Message;
use objc2::rc::{Retained, Weak};
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::CGPoint;
use objc2_foundation::{NSArray, NSString};
use objc2_ui_kit::{UIDragDropSession, UIDropInteraction, UIDropInteractionDelegate, UIDropOperation, UIDropProposal, UIDropSession};
use objc2_ui_kit::{
    UIBarButtonItem, UIEditMenuConfiguration, UIEditMenuInteraction, UIEditMenuInteractionDelegate, UIKeyCommand, UIMenu, UIMenuElement, UINavigationItem, UINavigationItemRenameDelegate, UIResponder,
    UIViewController,
};

use super::audio_ui::{self, RecordBarView};
use super::photos::ImageUse;
use super::popovers::{self, Anchor};
use super::theme;
use super::toolbox::Toolbox;
use super::util::{self, action, checked, destructive, inline_menu, menu, ns};
use crate::app::state::{self, Change};
use crate::canvas::text_input::TextInputView;
use crate::canvas::view::{CanvasEvent, CanvasView};
use crate::files::ExportFormat;

#[derive(Default)]
struct Items {
    undo: Option<Retained<UIBarButtonItem>>,
    redo: Option<Retained<UIBarButtonItem>>,
    record: Option<Retained<UIBarButtonItem>>,
    share: Option<Retained<UIBarButtonItem>>,
}

pub struct EditorIvars {
    handle: u64,
    note_id: String,
    canvas: OnceCell<Retained<CanvasView>>,
    text: OnceCell<Retained<TextInputView>>,
    toolbox: RefCell<Option<Toolbox>>,
    edit_menu: OnceCell<Retained<UIEditMenuInteraction>>,
    record: RefCell<Option<EditorRecord>>,
    items: RefCell<Items>,
    observer: Cell<u64>,
    closed: Cell<bool>,
    /// Dernières marges envoyées (`Command::SetInsets`) : évite de les renvoyer à chaque mise en page.
    insets: Cell<[f32; 4]>,
    drop: OnceCell<Retained<UIDropInteraction>>,
    /// Dernier effet de pointeur ou de sélection (menu d'édition : image seule, rognage).
    effect: RefCell<EffectRecord>,
    bar: OnceCell<RecordBarView>,
    /// Bouton « Quitter la concentration » (visible en mode concentration).
    focus_exit: OnceCell<Retained<objc2_ui_kit::UIButton>>,
    /// Session de scène liée (une fenêtre par note).
    session: RefCell<Option<String>>,
    /// Sous-titres en direct (transcription pendant l'enregistrement).
    caption: OnceCell<Retained<objc2_ui_kit::UILabel>>,
    /// Bandeau « éléments en cours de téléchargement » (`EditorRecord::missing_assets`).
    assets: OnceCell<Retained<objc2_ui_kit::UILabel>>,
}

define_class!(
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteEditorController"]
    #[ivars = EditorIvars]
    pub struct EditorController;

    impl EditorController {
        #[unsafe(method(viewDidLoad))]
        fn view_did_load(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidLoad] };
            self.setup();
        }

        #[unsafe(method(viewDidLayoutSubviews))]
        fn view_did_layout(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidLayoutSubviews] };
            self.layout_toolbox();
        }

        #[unsafe(method(viewDidAppear:))]
        fn view_did_appear(&self, animated: bool) {
            let _: () = unsafe { msg_send![super(self), viewDidAppear: animated] };
            // Premier répondeur : reçoit les raccourcis clavier.
            self.becomeFirstResponder();
            self.bind_window();
        }

        #[unsafe(method(viewWillDisappear:))]
        fn view_will_disappear(&self, animated: bool) {
            let _: () = unsafe { msg_send![super(self), viewWillDisappear: animated] };
            if self.isMovingFromParentViewController() {
                self.close_note();
            }
        }

        #[unsafe(method(canBecomeFirstResponder))]
        fn can_become_first_responder(&self) -> bool {
            true
        }

        #[unsafe(method_id(keyCommands))]
        fn key_commands(&self) -> Option<Retained<NSArray<UIKeyCommand>>> {
            let editing = self.ivars().text.get().and_then(|t| t.editing()).is_some();
            Some(super::keys::key_commands(if editing { Context::Text } else { Context::Editor }, self.mtm()))
        }

        #[unsafe(method(dowzeNoteKeyCommand:))]
        fn key_command(&self, cmd: &UIKeyCommand) {
            if let Some(a) = super::keys::action_of(cmd) {
                self.perform(a);
            }
        }
    }

    unsafe impl NSObjectProtocol for EditorController {}

    unsafe impl UINavigationItemRenameDelegate for EditorController {
        #[unsafe(method(navigationItem:didEndRenamingWithTitle:))]
        fn did_rename(&self, _item: &UINavigationItem, title: &NSString) {
            let t = title.to_string();
            let h = self.ivars().handle;
            // Titre dans la note (op `nb-model`) et dans la bibliothèque.
            state::with(|a| {
                if let Some(e) = a.core.editors.get_mut(&h) {
                    e.set_title(&t);
                }
            });
            state::dispatch(Command::RenameNote { id: self.ivars().note_id.clone(), title: t });
            state::notify_editor(h);
        }
    }

    unsafe impl UIDropInteractionDelegate for EditorController {
        #[unsafe(method(dropInteraction:canHandleSession:))]
        fn can_drop(&self, _i: &UIDropInteraction, session: &ProtocolObject<dyn UIDropSession>) -> bool {
            session.hasItemsConformingToTypeIdentifiers(&NSArray::from_retained_slice(&[ns(super::photos::IMAGE_TYPE)]))
        }

        #[unsafe(method_id(dropInteraction:sessionDidUpdate:))]
        fn drop_update(&self, _i: &UIDropInteraction, _s: &ProtocolObject<dyn UIDropSession>) -> Retained<UIDropProposal> {
            UIDropProposal::initWithDropOperation(UIDropProposal::alloc(self.mtm()), UIDropOperation::Copy)
        }

        #[unsafe(method(dropInteraction:performDrop:))]
        fn perform_drop(&self, _i: &UIDropInteraction, session: &ProtocolObject<dyn UIDropSession>) {
            let Some(c) = self.ivars().canvas.get() else { return };
            let p = session.locationInView(c);
            let h = self.ivars().handle;
            for item in session.items().iter() {
                super::photos::load_into(&item.itemProvider(), h, Some((p.x as f32, p.y as f32)), ImageUse::Insert);
            }
        }
    }

    unsafe impl UIEditMenuInteractionDelegate for EditorController {
        #[unsafe(method_id(editMenuInteraction:menuForConfiguration:suggestedActions:))]
        fn edit_menu(&self, _i: &UIEditMenuInteraction, _c: &UIEditMenuConfiguration, _s: &NSArray<UIMenuElement>) -> Option<Retained<UIMenu>> {
            Some(self.selection_menu())
        }
    }
);

impl EditorController {
    pub fn new(mtm: MainThreadMarker, handle: u64, note_id: &str) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(EditorIvars {
            handle,
            note_id: note_id.to_owned(),
            canvas: OnceCell::new(),
            text: OnceCell::new(),
            toolbox: RefCell::new(None),
            edit_menu: OnceCell::new(),
            record: RefCell::new(None),
            items: RefCell::new(Items::default()),
            observer: Cell::new(0),
            closed: Cell::new(false),
            insets: Cell::new([-1.0; 4]),
            drop: OnceCell::new(),
            effect: RefCell::new(EffectRecord::default()),
            bar: OnceCell::new(),
            focus_exit: OnceCell::new(),
            session: RefCell::new(None),
            caption: OnceCell::new(),
            assets: OnceCell::new(),
        });
        unsafe { msg_send![super(this), init] }
    }

    pub fn note_id(&self) -> String {
        self.ivars().note_id.clone()
    }

    pub fn handle(&self) -> u64 {
        self.ivars().handle
    }

    /// Accès à la boîte à outils.
    pub fn with_toolbox<R>(&self, f: impl FnOnce(&Toolbox) -> R) -> Option<R> {
        self.ivars().toolbox.borrow().as_ref().map(f)
    }

    fn setup(&self) {
        let mtm = self.mtm();
        let h = self.ivars().handle;
        let view = self.view().expect("vue");
        view.setBackgroundColor(Some(&theme::color(dowze_note_ios_core::theme::Token::Background)));

        // Canevas.
        let canvas = CanvasView::new(mtm, h);
        view.addSubview(&canvas);
        util::pin_edges(&canvas, &view, 0.0);
        let weak = Weak::from_retained(&self.retain());
        canvas.set_events(move |e| {
            if let Some(vc) = weak.load() {
                vc.canvas_event(e);
            }
        });

        // Saisie de texte (invisible, mêmes coordonnées que le canevas).
        let text = TextInputView::new(mtm);
        view.addSubview(&text);
        util::pin_edges(&text, &view, 0.0);
        canvas.set_text_input(&text);
        let wc = Weak::from_retained(&canvas);
        text.set_on_change(move || {
            if let Some(c) = wc.load() {
                c.request_frame();
            }
            state::notify_editor(h);
        });

        // Menu de la sélection.
        let em = UIEditMenuInteraction::initWithDelegate(UIEditMenuInteraction::alloc(mtm), Some(ProtocolObject::from_ref(self)));
        canvas.addInteraction(ProtocolObject::from_ref(&*em));
        let _ = self.ivars().edit_menu.set(em);
        // Images déposées depuis d'autres apps : insérées au point de dépôt.
        let di = UIDropInteraction::initWithDelegate(UIDropInteraction::alloc(mtm), ProtocolObject::from_ref(self));
        canvas.addInteraction(ProtocolObject::from_ref(&*di));
        let _ = self.ivars().drop.set(di);
        let _ = self.ivars().canvas.set(canvas);
        let _ = self.ivars().text.set(text);

        // Boîte à outils.
        let tb = Toolbox::new(mtm, self, h);
        view.addSubview(&tb.view);
        *self.ivars().toolbox.borrow_mut() = Some(tb);

        // Barre d'enregistrement (sous la barre de navigation).
        let bar = RecordBarView::new(mtm, h);
        bar.view.setTranslatesAutoresizingMaskIntoConstraints(false);
        view.addSubview(&bar.view);
        let g = view.safeAreaLayoutGuide();
        util::activate(&[bar.view.topAnchor().constraintEqualToAnchor_constant(&g.topAnchor(), 8.0), bar.view.centerXAnchor().constraintEqualToAnchor(&g.centerXAnchor())]);
        let _ = self.ivars().bar.set(bar);

        // Sortie du mode concentration.
        let w = Weak::from_retained(&self.retain());
        let exit = util::icon_button("arrow.down.right.and.arrow.up.left", tk("ios-editor-quitter-mode-concentration"), mtm, move || {
            if w.load().is_some() {
                state::toggle_focus();
            }
        });
        exit.setHidden(true);
        view.addSubview(&exit);
        util::activate(&[exit.topAnchor().constraintEqualToAnchor_constant(&g.topAnchor(), 8.0), exit.trailingAnchor().constraintEqualToAnchor_constant(&g.trailingAnchor(), -12.0)]);
        let _ = self.ivars().focus_exit.set(exit);

        // Sous-titres en direct, en bas de la note.
        let cap = util::label("", unsafe { objc2_ui_kit::UIFontTextStyleCallout }, mtm);
        cap.setNumberOfLines(2);
        cap.setTextAlignment(objc2_ui_kit::NSTextAlignment::Center);
        unsafe { cap.setTextColor(Some(&objc2_ui_kit::UIColor::whiteColor())) };
        cap.setBackgroundColor(Some(&objc2_ui_kit::UIColor::blackColor().colorWithAlphaComponent(0.72)));
        cap.layer().setCornerRadius(10.0);
        cap.setClipsToBounds(true);
        cap.setHidden(true);
        cap.setTranslatesAutoresizingMaskIntoConstraints(false);
        util::ax_traits(&cap, unsafe { objc2_ui_kit::UIAccessibilityTraitUpdatesFrequently });
        view.addSubview(&cap);
        util::activate(&[
            cap.bottomAnchor().constraintEqualToAnchor_constant(&g.bottomAnchor(), -88.0),
            cap.centerXAnchor().constraintEqualToAnchor(&g.centerXAnchor()),
            cap.widthAnchor().constraintLessThanOrEqualToAnchor_multiplier(&g.widthAnchor(), 0.8),
        ]);
        let _ = self.ivars().caption.set(cap);

        let assets = util::label("", unsafe { objc2_ui_kit::UIFontTextStyleFootnote }, mtm);
        assets.setBackgroundColor(Some(&theme::color(dowze_note_ios_core::theme::Token::Surface)));
        assets.layer().setCornerRadius(8.0);
        assets.setClipsToBounds(true);
        assets.setHidden(true);
        assets.setTranslatesAutoresizingMaskIntoConstraints(false);
        view.addSubview(&assets);
        util::activate(&[assets.topAnchor().constraintEqualToAnchor_constant(&g.topAnchor(), 52.0), assets.centerXAnchor().constraintEqualToAnchor(&g.centerXAnchor())]);
        let _ = self.ivars().assets.set(assets);

        // Barre de navigation : titre renommable (style « éditeur » d'iPadOS 16+).
        let nav = self.navigationItem();
        nav.setStyle(objc2_ui_kit::UINavigationItemStyle::Editor);
        nav.setRenameDelegate(Some(ProtocolObject::from_ref(self)));
        nav.setLeftItemsSupplementBackButton(true);
        self.build_nav_items();

        // Changements de la vue de l'éditeur et des préférences.
        let weak = Weak::from_retained(&self.retain());
        let token = state::observe(move |c| {
            let Some(vc) = weak.load() else { return };
            match c {
                Change::Editor(r) if r.handle == vc.ivars().handle => vc.update(r),
                Change::Prefs => {
                    if let Some(c) = vc.ivars().canvas.get() {
                        c.reload_prefs();
                    }
                }
                Change::Audio { handle, rec } if *handle == vc.ivars().handle => vc.update_audio(rec),
                Change::Notice(n) => {
                    if vc.view().and_then(|v| v.window()).is_some() {
                        audio_ui::show_notice(&vc, n);
                    }
                }
                Change::Ui => vc.apply_ui(),
                Change::Transcript { handle, caption } if *handle == vc.ivars().handle => vc.show_caption(caption.as_deref()),
                _ => {}
            }
        });
        self.ivars().observer.set(token);
        state::notify_editor(h);
    }

    fn build_nav_items(&self) {
        let mtm = self.mtm();
        let h = self.ivars().handle;
        let env = self.view().map(|v| theme::env_of(&v)).unwrap_or_default();
        let (left, right) = layout::editor_nav_items(&env);
        let weak = Weak::from_retained(&self.retain());
        let mut items = Items::default();
        let mk = |sym: &str, a11y: &str, f: Box<dyn Fn()>| -> Retained<UIBarButtonItem> {
            let b = UIBarButtonItem::initWithPrimaryAction(UIBarButtonItem::alloc(mtm), Some(&action(a11y, Some(sym), mtm, f)));
            b.setImage(util::symbol(sym).as_deref());
            util::ax_label(&b, a11y);
            b
        };
        let build = |item: NavItem, items: &mut Items| -> Retained<UIBarButtonItem> {
            let w = weak.clone();
            match item {
                NavItem::Undo => {
                    let b = mk("arrow.uturn.backward", tk("ios-common-annuler"), Box::new(move || {
                        state::dispatch(Command::Undo { handle: h });
                        if let Some(v) = w.load() {
                            v.redraw();
                        }
                    }));
                    // Appui long : Rétablir (comme la référence, pour l'iPhone).
                    let w2 = weak.clone();
                    b.setMenu(Some(&menu("", vec![Retained::into_super(action(tk("ios-editor-retablir"), Some("arrow.uturn.forward"), mtm, move || {
                        state::dispatch(Command::Redo { handle: h });
                        if let Some(v) = w2.load() {
                            v.redraw();
                        }
                    }))], mtm)));
                    items.undo = Some(b.clone());
                    b
                }
                NavItem::Redo => {
                    let b = mk("arrow.uturn.forward", tk("ios-editor-retablir"), Box::new(move || {
                        state::dispatch(Command::Redo { handle: h });
                        if let Some(v) = w.load() {
                            v.redraw();
                        }
                    }));
                    items.redo = Some(b.clone());
                    b
                }
                NavItem::Record => {
                    let b = mk("mic", "Enregistrer", Box::new(move || {
                        if let Some(v) = w.load() {
                            v.toggle_recording();
                        }
                    }));
                    // Appui long : panneau audio (lecture, enregistrements).
                    let w3 = weak.clone();
                    b.setMenu(Some(&menu("", vec![Retained::into_super(action(tk("ios-editor-audio-note"), Some("waveform"), mtm, move || {
                        if let Some(v) = w3.load() {
                            v.present_audio_panel();
                        }
                    }))], mtm)));
                    items.record = Some(b.clone());
                    b
                }
                NavItem::PageSorter => mk("square.grid.2x2", tk("ios-editor-gestionnaire-pages"), Box::new(move || {
                    if let Some(v) = w.load() {
                        v.perform(Action::PageSorter);
                    }
                })),
                NavItem::Share => {
                    let b = UIBarButtonItem::initWithImage_menu(UIBarButtonItem::alloc(mtm), util::symbol("square.and.arrow.up").as_deref(), Some(&self.share_menu()));
                    util::ax_label(&b, tk("ios-editor-partager-exporter"));
                    items.share = Some(b.clone());
                    b
                }
                NavItem::More => {
                    let b = UIBarButtonItem::initWithImage_menu(UIBarButtonItem::alloc(mtm), util::symbol("ellipsis.circle").as_deref(), Some(&self.more_menu()));
                    util::ax_label(&b, tk("ios-editor-options-note"));
                    b
                }
            }
        };
        let l: Vec<Retained<UIBarButtonItem>> = left.into_iter().map(|i| build(i, &mut items)).collect();
        let r: Vec<Retained<UIBarButtonItem>> = right.into_iter().map(|i| build(i, &mut items)).collect();
        let nav = self.navigationItem();
        nav.setLeftBarButtonItems(Some(&NSArray::from_retained_slice(&l)));
        nav.setRightBarButtonItems(Some(&NSArray::from_retained_slice(&r)));
        *self.ivars().items.borrow_mut() = items;
    }

    fn share_menu(&self) -> Retained<UIMenu> {
        let mtm = self.mtm();
        let h = self.ivars().handle;
        let mut v: Vec<Retained<UIMenuElement>> = Vec::new();
        for kind in ExportKind::ALL {
            let w = Weak::from_retained(&self.retain());
            v.push(Retained::into_super(action(kind.label(), Some(kind.symbol()), mtm, move || {
                if let Some(vc) = w.load() {
                    let item = vc.ivars().items.borrow().share.clone();
                    super::share::export_kind(&vc, h, &vc.note_id(), kind, item.as_deref());
                }
            })));
        }
        let mut files: Vec<Retained<UIMenuElement>> = Vec::new();
        for (label, fmt) in [(tk("ios-editor-pdf-fichiers"), ExportFormat::Pdf), (tk("ios-editor-ntb-fichiers"), ExportFormat::Ntb)] {
            let w = Weak::from_retained(&self.retain());
            files.push(Retained::into_super(action(label, Some("folder"), mtm, move || {
                if let Some(vc) = w.load() {
                    super::share::export_to_files(&vc, &vc.note_id(), fmt);
                }
            })));
        }
        menu("", vec![Retained::into_super(inline_menu(v, mtm)), Retained::into_super(menu(tk("ios-editor-enregistrer-fichiers"), files, mtm))], mtm)
    }

    fn more_menu(&self) -> Retained<UIMenu> {
        let mtm = self.mtm();
        let h = self.ivars().handle;
        let w = || Weak::from_retained(&self.retain());
        let layout_now = state::with(|a| a.core.editors.get(&h).map(|e| e.layout)).flatten().unwrap_or_default();
        let layouts: Vec<Retained<UIMenuElement>> = [("Paginée", Layout::Paged), ("Sans pages", Layout::Pageless), ("Tableau blanc", Layout::Whiteboard)]
            .into_iter()
            .map(|(t, l)| {
                let wv = w();
                Retained::into_super(checked(
                    action(t, None, mtm, move || {
                        let code = match l {
                            Layout::Paged => 0,
                            Layout::Pageless => 1,
                            Layout::Whiteboard => 2,
                        };
                        state::edit(h, EditCommand::SetLayout { layout: code });
                        if let Some(v) = wv.load() {
                            v.redraw();
                        }
                    }),
                    layout_now == l,
                ))
            })
            .collect();
        let (w1, w2, w3, w4) = (w(), w(), w(), w());
        let pages = vec![
            Retained::into_super(action(tk("ios-common-ajouter-page"), Some("plus.rectangle.on.rectangle"), mtm, move || {
                state::edit(h, EditCommand::AddPage { after: None });
                if let Some(v) = w1.load() {
                    v.redraw();
                }
            })),
            Retained::into_super(action(tk("ios-editor-papier-format"), Some("doc.plaintext"), mtm, move || {
                if let Some(v) = w2.load() {
                    v.present_paper();
                }
            })),
            Retained::into_super(menu(tk("ios-editor-disposition"), layouts, mtm)),
        ];
        let id = self.note_id();
        let tools: Vec<Retained<UIMenuElement>> = [
            (tk("ios-editor-mode-concentration"), "arrow.up.left.and.arrow.down.right", Action::Focus),
            (tk("ios-editor-changer-note"), "rectangle.stack", Action::NoteSwitcher),
            (tk("ios-editor-rechercher-note"), "magnifyingglass", Action::Find),
        ]
        .into_iter()
        .map(|(t, sym, a)| {
            let wv = w();
            Retained::into_super(action(t, Some(sym), mtm, move || {
                if let Some(v) = wv.load() {
                    v.perform(a);
                }
            }))
        })
        .collect();
        let (w5, w6, w7, w8) = (w(), w(), w(), w());
        let presenting = state::with(|a| a.presenting == Some(h)).unwrap_or(false);
        let extras = vec![
            Retained::into_super(action(if presenting { tk("ios-editor-arreter-presentation") } else { tk("ios-editor-presenter-ecran-externe") }, Some("tv"), mtm, move || {
                if let Some(v) = w5.load() {
                    v.toggle_presentation();
                }
            })),
            Retained::into_super(action(tk("ios-editor-cartes-etude"), Some("rectangle.on.rectangle.angled"), mtm, move || {
                if let Some(v) = w6.load() {
                    super::study::present(&v, h);
                }
            })),
            Retained::into_super(action(tk("ios-editor-modeles-page"), Some("doc.text.image"), mtm, move || {
                if let Some(v) = w7.load() {
                    super::features::present_sheet(&v, &super::features::templates_controller(h, v.mtm()));
                }
            })),
            Retained::into_super(action(tk("ios-editor-learn-chat"), Some("sparkles"), mtm, move || {
                if let Some(v) = w8.load() {
                    super::learn_ui::open_learn(&v, Some(h));
                }
            })),
        ];
        let window = vec![
            Retained::into_super(action(tk("ios-common-ouvrir-nouvelle-fenetre"), Some("macwindow.badge.plus"), mtm, move || crate::app::scene::open_in_new_window(&id, mtm))),
            Retained::into_super(action(tk("ios-editor-gestionnaire-pages"), Some("square.grid.2x2"), mtm, move || {
                if let Some(v) = w3.load() {
                    v.perform(Action::PageSorter);
                }
            })),
            Retained::into_super(action(tk("ios-common-reglages"), Some("gearshape"), mtm, move || {
                if let Some(v) = w4.load() {
                    v.perform(Action::Settings);
                }
            })),
        ];
        menu("", vec![Retained::into_super(inline_menu(pages, mtm)), Retained::into_super(inline_menu(tools, mtm)), Retained::into_super(inline_menu(extras, mtm)), Retained::into_super(inline_menu(window, mtm))], mtm)
    }

    /// Menu « Insérer » (outil Insérer) : texte, tableau, formule, page, modèle, photos, images,
    /// images en pages, image → encre, autocollants.
    pub fn insert_menu(&self) -> Retained<UIMenu> {
        let mtm = self.mtm();
        let h = self.ivars().handle;
        let w = || Weak::from_retained(&self.retain());
        let item = |title: &str, sym: &str, f: Box<dyn Fn(&EditorController)>| -> Retained<UIMenuElement> {
            let wv = w();
            Retained::into_super(action(title, Some(sym), mtm, move || {
                if let Some(v) = wv.load() {
                    f(&v);
                }
            }))
        };
        let text = vec![
            item(tk("ios-editor-zone-texte"), "textformat", Box::new(|v| v.perform(Action::InsertTextBox))),
            item(tk("ios-editor-tableau"), "tablecells", Box::new(move |v| {
                state::edit(h, EditCommand::InsertTable { rows: 3, cols: 3, at: None });
                v.redraw();
            })),
            item(tk("ios-editor-formule"), "function", Box::new(|v| v.perform(Action::InsertMath))),
            item(tk("ios-editor-graphique"), "chart.xyaxis.line", Box::new(move |v| {
                let w = Weak::from_retained(&v.retain());
                super::graph_ui::present_graph_editor(v, h, None, move || {
                    if let Some(v) = w.load() {
                        v.redraw();
                    }
                });
            })),
        ];
        let pages = vec![
            item(tk("ios-editor-page-vierge"), "doc.badge.plus", Box::new(move |v| {
                state::edit(h, EditCommand::AddPage { after: None });
                v.redraw();
            })),
            item(tk("ios-editor-modele"), "doc.text.image", Box::new(move |v| super::features::present_sheet(v, &super::features::templates_controller(h, v.mtm())))),
        ];
        let images = vec![
            item(tk("ios-editor-photo"), "photo.on.rectangle", Box::new(move |v| super::photos::present_photo_picker(v, h, ImageUse::Insert))),
            item(tk("ios-editor-image-depuis-fichiers"), "folder", Box::new(move |v| super::share::present_image_file_picker(v, h, ImageUse::Insert))),
            item(tk("ios-editor-photos-pages"), "doc.richtext", Box::new(move |v| super::photos::present_photo_picker(v, h, ImageUse::Pages))),
            item(tk("ios-editor-photo-encre"), "scribble.variable", Box::new(move |v| super::photos::present_photo_picker(v, h, ImageUse::Ink))),
            item(tk("ios-editor-image-encre-depuis-fichiers"), "scribble", Box::new(move |v| super::share::present_image_file_picker(v, h, ImageUse::Ink))),
        ];
        let stickers = vec![item(tk("ios-editor-autocollants"), "seal", Box::new(move |v| super::features::present_sheet(v, &super::features::stickers_controller(h, v.mtm()))))];
        menu(tk("ios-common-inserer"), vec![Retained::into_super(inline_menu(text, mtm)), Retained::into_super(inline_menu(pages, mtm)), Retained::into_super(inline_menu(images, mtm)), Retained::into_super(inline_menu(stickers, mtm))], mtm)
    }

    /// Menu d'édition de la sélection (modèle : `dowze_note_ios_core::edit_menu`).
    fn selection_menu(&self) -> Retained<UIMenu> {
        let h = self.ivars().handle;
        let fx = self.ivars().effect.borrow().clone();
        let can_paste = state::with(|a| a.core.editors.get(&h).is_some_and(|e| e.can_paste())).unwrap_or(false);
        let st = SelectionState { count: fx.selection.len(), single_image: fx.single_image, cropping: fx.cropping, can_paste, can_convert: super::graph_ui::can_convert(h), single_graph: super::graph_ui::selected_graph(h).is_some() };
        let items = menu_model(&st).iter().map(|i| self.menu_element(i)).collect();
        menu("", items, self.mtm())
    }

    fn menu_element(&self, item: &MenuItem) -> Retained<UIMenuElement> {
        let mtm = self.mtm();
        match item {
            MenuItem::Action { action: act, title, symbol, destructive: d } => {
                let w = Weak::from_retained(&self.retain());
                let a = *act;
                let label = match a {
                    EditAction::Recolor(c) => dowze_note_ios_core::a11y::swatch(c >> 8),
                    _ => title.to_string(),
                };
                let ui = action(&label, Some(symbol), mtm, move || {
                    if let Some(v) = w.load() {
                        v.apply_edit_action(a);
                    }
                });
                if let EditAction::Recolor(c) = a {
                    if let Some(img) = util::symbol("circle.fill") {
                        let tinted = img.imageWithTintColor_renderingMode(&util::color_u32(c), objc2_ui_kit::UIImageRenderingMode::AlwaysOriginal);
                        ui.setImage(Some(&tinted));
                    }
                }
                Retained::into_super(if *d { destructive(ui) } else { ui })
            }
            MenuItem::Submenu { title, symbol, items } => {
                let children: Vec<Retained<UIMenuElement>> = items.iter().map(|i| self.menu_element(i)).collect();
                let m = UIMenu::menuWithTitle_image_identifier_options_children(&ns(title), util::symbol(symbol).as_deref(), None, objc2_ui_kit::UIMenuOptions::empty(), &NSArray::from_retained_slice(&children), mtm);
                Retained::into_super(m)
            }
            MenuItem::Inline(items) => Retained::into_super(inline_menu(items.iter().map(|i| self.menu_element(i)).collect(), mtm)),
        }
    }

    fn apply_edit_action(&self, a: EditAction) {
        let h = self.ivars().handle;
        match a.command() {
            Some(cmd) => {
                match state::edit(h, cmd) {
                    Reply::Effect(fx) => *self.ivars().effect.borrow_mut() = fx,
                    Reply::Error { message } if matches!(a, EditAction::Convert(_)) => util::alert(self, tk("ios-editor-conversion-impossible"), &message),
                    _ => {}
                }
                // Après un rognage commencé, le menu suivant propose Appliquer / Annuler.
                if a == EditAction::Crop {
                    self.ivars().effect.borrow_mut().cropping = true;
                    self.show_selection_menu();
                } else if matches!(a, EditAction::CommitCrop | EditAction::CancelCrop) {
                    self.ivars().effect.borrow_mut().cropping = false;
                }
            }
            None if a == EditAction::SaveSticker => super::features::save_sticker(self, h),
            None if a == EditAction::EditGraph => {
                let w = Weak::from_retained(&self.retain());
                super::graph_ui::present_graph_editor(self, h, super::graph_ui::selected_graph(h), move || {
                    if let Some(v) = w.load() {
                        v.redraw();
                    }
                });
            }
            None => {}
        }
        self.redraw();
    }

    fn show_selection_menu(&self) {
        let fx = self.ivars().effect.borrow().clone();
        let p = match fx.selection_bounds {
            Some(r) => CGPoint::new((r.x + r.w * 0.5) as f64, r.y as f64),
            None => self.ivars().canvas.get().map(|c| {
                let b = c.bounds();
                CGPoint::new(b.size.width / 2.0, b.size.height / 3.0)
            }).unwrap_or(CGPoint::new(0.0, 0.0)),
        };
        if let Some(em) = self.ivars().edit_menu.get() {
            let cfg = unsafe { UIEditMenuConfiguration::configurationWithIdentifier_sourcePoint(None, p, self.mtm()) };
            em.presentEditMenuWithConfiguration(&cfg);
        }
    }

    fn layout_toolbox(&self) {
        let Some(view) = self.view() else { return };
        let env = theme::env_of(&view);
        let area = env.safe_rect();
        let mut ins = env.safe;
        if let Some(tb) = self.ivars().toolbox.borrow().as_ref() {
            tb.layout(Rect::new(area.x, area.y, area.w, area.h), env);
            view.bringSubviewToFront(&tb.view);
            let t = tb.insets();
            ins.top += t.top;
            ins.left += t.left;
            ins.bottom += t.bottom;
            ins.right += t.right;
        }
        // Marges de contenu (zone sûre + boîte à outils) : ajustement en largeur, navigateur.
        let v = [ins.top as f32, ins.right as f32, ins.bottom as f32, ins.left as f32];
        if self.ivars().insets.get() != v {
            self.ivars().insets.set(v);
            state::dispatch(Command::SetInsets { handle: self.ivars().handle, top: v[0], right: v[1], bottom: v[2], left: v[3] });
        }
    }

    fn redraw(&self) {
        if let Some(c) = self.ivars().canvas.get() {
            c.request_frame();
        }
        state::notify_editor(self.ivars().handle);
    }

    fn update(&self, r: &EditorRecord) {
        let items = self.ivars().items.borrow();
        if let Some(u) = &items.undo {
            u.setEnabled(r.can_undo);
        }
        if let Some(rd) = &items.redo {
            rd.setEnabled(r.can_redo);
        }
        drop(items);
        let title = if r.title.trim().is_empty() { tk("ios-common-note-sans-titre").to_owned() } else { r.title.clone() };
        self.setTitle(Some(&ns(&title)));
        if let Some(tb) = self.ivars().toolbox.borrow().as_ref() {
            tb.update(r);
        }
        self.layout_toolbox();
        *self.ivars().record.borrow_mut() = Some(r.clone());
        // Assets pas encore téléchargés (le canevas dessine leur emplacement) : bandeau discret.
        self.show_missing_assets(r.missing_assets.len());
        if let Some(c) = self.ivars().canvas.get() {
            c.request_frame();
        }
    }

    /// Toucher d'un outil de la boîte.
    pub fn tool_tapped(&self, tool: u32) {
        let h = self.ivars().handle;
        let kind = self.with_toolbox(|tb| tb.kind_of(tool)).flatten();
        if kind == Some(ToolKind::Record) {
            self.toggle_recording();
            return;
        }
        // Changer d'outil termine la saisie de texte.
        if let Some(t) = self.ivars().text.get() {
            if t.editing().is_some() && kind != Some(ToolKind::Text) {
                t.end();
            }
        }
        let tapped = state::with(|a| a.core.editors.get(&h).map(|e| e.toolbox.active == tool)).flatten().unwrap_or(false);
        state::dispatch(Command::TapTool { handle: h, tool });
        let tray = state::with(|a| a.core.editor(h).map(|r| r.tray_for)).flatten().unwrap_or(0);
        if tapped && tray == tool {
            self.present_tool_popover(tool, None);
        } else if tray != tool && self.presentedViewController().is_some() {
            self.dismissViewControllerAnimated_completion(true, None);
        }
        self.redraw();
    }

    fn present_tool_popover(&self, tool: u32, at: Option<CGPoint>) {
        let h = self.ivars().handle;
        let Some((panel, kind)) = popovers::tool_popover(h, tool, self.mtm()) else { return };
        let button = self.with_toolbox(|tb| tb.button_for(tool)).flatten();
        let canvas = self.ivars().canvas.get().cloned();
        match (at, button, canvas) {
            (Some(p), _, Some(c)) => popovers::present(self, &panel, Anchor::Point(&c, p), kind),
            (None, Some(b), _) => popovers::present(self, &panel, Anchor::View(&b), kind),
            (_, _, Some(c)) => popovers::present(self, &panel, Anchor::View(&c), kind),
            _ => {}
        }
    }

    fn canvas_event(&self, e: CanvasEvent) {
        let h = self.ivars().handle;
        match e {
            CanvasEvent::Changed => state::notify_editor(h),
            CanvasEvent::ShowPalette(at) => {
                let panel = popovers::pencil_palette(h, self.mtm());
                if let Some(c) = self.ivars().canvas.get() {
                    let p = at.unwrap_or_else(|| {
                        let b = c.bounds();
                        CGPoint::new(b.size.width / 2.0, 80.0)
                    });
                    popovers::present(self, &panel, Anchor::Point(c, p), PopoverKind::PencilPalette);
                }
            }
            CanvasEvent::ShowInkAttributes(at) => {
                let active = state::with(|a| a.core.editors.get(&h).map(|e| e.toolbox.active)).flatten();
                if let Some(t) = active {
                    self.present_tool_popover(t, at);
                }
            }
            CanvasEvent::EditText(key) => {
                if let Some(t) = self.ivars().text.get() {
                    if t.editing().map(|(_, k)| k) != Some(key.clone()) {
                        t.begin(h, &key);
                    }
                }
            }
            CanvasEvent::Effect(fx) => self.apply_effect(fx),
        }
    }

    /// Effet d'un événement de pointeur : source clavier, menu de sélection, lien.
    fn apply_effect(&self, fx: EffectRecord) {
        let h = self.ivars().handle;
        if let Some(t) = self.ivars().text.get() {
            if fx.text_editing {
                let key = state::with(|a| a.core.editors.get(&h).and_then(|e| e.text_session.as_ref()).map(|s| s.target.key())).flatten();
                if let Some(k) = key.filter(|k| t.editing().map(|(_, e)| e) != Some(k.clone())) {
                    t.begin(h, &k);
                }
            } else if t.editing().is_some() {
                t.release();
            }
        }
        if let Some(url) = fx.open_link.as_deref() {
            if let Some(u) = objc2_foundation::NSURL::URLWithString(&ns(url)) {
                let app = objc2_ui_kit::UIApplication::sharedApplication(self.mtm());
                unsafe { app.openURL_options_completionHandler(&u, &objc2_foundation::NSDictionary::new(), None) };
            }
        }
        let show = fx.selection_menu;
        *self.ivars().effect.borrow_mut() = fx;
        if show {
            self.show_selection_menu();
        }
    }

    /// Micro : enregistrer ou arrêter (`nb-audio`) ; autorisation demandée au premier usage.
    pub fn toggle_recording(&self) {
        let h = self.ivars().handle;
        let rec = state::with(|a| a.core.audio_record(Some(h))).unwrap_or_default();
        let cmd = dowze_note_ios_core::audio_session::mic_command(&rec);
        if cmd == AudioCommand::Stop {
            state::audio(Some(h), AudioCommand::Stop);
            crate::audio::set_active(false);
            return;
        }
        let weak = Weak::from_retained(&self.retain());
        crate::audio::request_permission(move |granted| {
            let Some(vc) = weak.load() else { return };
            if !granted {
                util::alert(&vc, tk("ios-editor-micro-non-autorise"), tk("ios-editor-autorisez-encre-utiliser-micro-reglages"));
                return;
            }
            crate::audio::set_active(true);
            if let Reply::Audio(nb_app::audio::AudioReply::Error { message }) = state::audio(Some(h), AudioCommand::Record) {
                util::alert(&vc, tk("ios-editor-enregistrement-impossible"), &message);
            }
        });
    }

    fn update_audio(&self, rec: &nb_app::audio::AudioRecord) {
        if let Some(bar) = self.ivars().bar.get() {
            bar.update(rec);
        }
        let on = rec.recording_state != 0;
        if let Some(b) = self.ivars().items.borrow().record.as_ref() {
            b.setImage(util::symbol(if on { "stop.circle.fill" } else { "mic" }).as_deref());
            util::ax_label(b, if on { tk("ios-common-arreter-enregistrement") } else { tk("ios-common-enregistrer") });
        }
        if rec.replay_active || rec.recording_state == 2 {
            if let Some(c) = self.ivars().canvas.get() {
                c.request_frame();
            }
        }
    }

    /// « N éléments en cours de téléchargement… » tant que des assets manquent.
    fn show_missing_assets(&self, n: usize) {
        let Some(l) = self.ivars().assets.get() else { return };
        l.setHidden(n == 0);
        if n > 0 {
            l.setText(Some(&ns(&format!("  {}  ", dowze_note_ios_core::l10n::t_args("editor-assets-loading", &[("count", n.into())])))));
        }
    }

    /// Sous-titre en direct (`None` ou vide : masqué).
    fn show_caption(&self, text: Option<&str>) {
        let Some(l) = self.ivars().caption.get() else { return };
        match text.filter(|t| !t.trim().is_empty()) {
            Some(t) => {
                l.setText(Some(&ns(&format!("  {t}  "))));
                l.setHidden(false);
                self.view().inspect(|v| v.bringSubviewToFront(l));
            }
            None => l.setHidden(true),
        }
    }

    fn present_audio_panel(&self) {
        let panel = audio_ui::audio_panel(self.ivars().handle, self.mtm());
        if let Some(v) = self.view() {
            popovers::present(self, &panel, Anchor::Point(&v, CGPoint::new(v.bounds().size.width - 60.0, 0.0)), PopoverKind::Insert);
        }
    }

    /// Mode concentration et présentation (après `Change::Ui`).
    fn apply_ui(&self) {
        let (focus, presenting) = state::with(|a| (a.core.ui.focus_mode, a.presenting == Some(self.ivars().handle))).unwrap_or((false, false));
        if let Some(nav) = self.navigationController() {
            nav.setNavigationBarHidden_animated(focus, true);
        }
        if let Some(tb) = self.ivars().toolbox.borrow().as_ref() {
            tb.view.setHidden(focus);
        }
        if let Some(b) = self.ivars().focus_exit.get() {
            b.setHidden(!focus);
        }
        if focus {
            if let Some(split) = self.splitViewController() {
                split.hideColumn(objc2_ui_kit::UISplitViewControllerColumn::Primary);
            }
        }
        if presenting {
            if let Some(c) = self.ivars().canvas.get() {
                let w = c.bounds().size.width;
                state::with(|a| a.presenter_width = w);
            }
        }
        self.build_nav_items();
    }

    fn toggle_presentation(&self) {
        let h = self.ivars().handle;
        let on = state::with(|a| a.presenting == Some(h)).unwrap_or(false);
        if on {
            state::set_presenting(None);
            return;
        }
        if !super::presentation::external_display_connected(self.mtm()) {
            util::alert(self, tk("ios-editor-aucun-ecran-externe"), tk("ios-editor-branchez-ecran-choisissez-recopie-ecran"));
            return;
        }
        if let Some(c) = self.ivars().canvas.get() {
            let w = c.bounds().size.width;
            state::with(|a| a.presenter_width = w);
        }
        state::set_presenting(Some(h));
    }

    /// Lie cette fenêtre à la note (une fenêtre par note sur iPad).
    fn bind_window(&self) {
        let session = self.view().and_then(|v| v.window()).and_then(|w| w.windowScene()).map(|s| s.session().persistentIdentifier().to_string());
        if let Some(s) = session {
            let note = self.note_id();
            state::with(|a| a.windows.bind(&s, &note));
            *self.ivars().session.borrow_mut() = Some(s);
        }
    }

    /// Sélecteur de notes : la note choisie s'ouvre dans sa fenêtre si elle en a une (iPad),
    /// sinon à la place de celle-ci.
    fn present_switcher(&self) {
        let mtm = self.mtm();
        let w = Weak::from_retained(&self.retain());
        let vc = super::switcher::SwitcherController::new(mtm, move |id| {
            let Some(v) = w.load() else { return };
            let env = v.view().map(|x| super::theme::env_of(&x)).unwrap_or_default();
            let from = v.ivars().session.borrow().clone().unwrap_or_default();
            let plan = state::with(|a| a.windows.plan(env.idiom, &id, &from, false)).unwrap_or(dowze_note_ios_core::scenes::OpenPlan::InPlace);
            match plan {
                dowze_note_ios_core::scenes::OpenPlan::ActivateSession(s) => crate::app::scene::activate_session(&s, mtm),
                dowze_note_ios_core::scenes::OpenPlan::NewWindow => crate::app::scene::open_in_new_window(&id, mtm),
                dowze_note_ios_core::scenes::OpenPlan::InPlace => {
                    if id == v.note_id() {
                        return;
                    }
                    if let Some(nav) = v.navigationController() {
                        nav.popViewControllerAnimated(false);
                        super::library::open_note_in(&nav, &id);
                    }
                }
            }
        });
        super::features::present_sheet(self, &vc);
    }

    fn present_paper(&self) {
        let vc = super::paper::paper_controller(self.ivars().handle, self.mtm());
        let anchor = self.view();
        if let Some(v) = anchor {
            popovers::present(self, &vc, Anchor::Point(&v, CGPoint::new(v.bounds().size.width - 40.0, 0.0)), PopoverKind::Paper);
        }
    }

    /// Raccourci ou commande de menu.
    pub fn perform(&self, a: Action) {
        let h = self.ivars().handle;
        let mtm = self.mtm();
        let ed = |c: EditCommand| state::edit(h, c);
        let editing = self.ivars().text.get().and_then(|t| t.editing()).is_some();
        match a {
            Action::Undo => {
                ed(EditCommand::Undo);
            }
            Action::Redo => {
                ed(EditCommand::Redo);
            }
            Action::ZoomIn => {
                ed(EditCommand::ZoomStep { dir: 1 });
            }
            Action::ZoomOut => {
                ed(EditCommand::ZoomStep { dir: -1 });
            }
            Action::ZoomReset => {
                ed(EditCommand::ZoomReset);
            }
            Action::NextPage | Action::NextView => {
                ed(EditCommand::PageStep { dir: 1 });
            }
            Action::PreviousPage | Action::PreviousView => {
                ed(EditCommand::PageStep { dir: -1 });
            }
            Action::Tool(n) => {
                // n-ième outil sélectionnable de la boîte (⌘1…⌘9).
                let id = state::with(|s| s.core.editors.get(&h).and_then(|e| e.toolbox.slots.iter().filter(|t| t.kind.is_selectable()).nth((n as usize).saturating_sub(1)).map(|t| t.id))).flatten();
                if let Some(id) = id {
                    ed(EditCommand::TapTool { id });
                }
            }
            Action::Copy => {
                ed(EditCommand::Copy);
            }
            Action::Cut => {
                ed(EditCommand::Cut);
            }
            Action::Paste => {
                if let Reply::Effect(fx) = ed(EditCommand::Paste { at: None }) {
                    self.apply_effect(fx);
                }
            }
            Action::SelectAll => {
                if let Reply::Effect(fx) = ed(EditCommand::SelectAll) {
                    self.apply_effect(fx);
                }
            }
            Action::Delete => {
                ed(EditCommand::Delete);
            }
            Action::Escape => {
                if editing {
                    if let Some(t) = self.ivars().text.get() {
                        t.end();
                    }
                } else if state::with(|s| s.core.ui.focus_mode).unwrap_or(false) {
                    state::toggle_focus();
                } else {
                    ed(EditCommand::ClearSelection);
                }
            }
            Action::Bold | Action::Italic | Action::Underline if editing => {
                let k = match a {
                    Action::Bold => "b",
                    Action::Italic => "i",
                    _ => "u",
                };
                ed(EditCommand::TextKey { key: k.into(), shift: false, alt: false, ctrl: false, meta: true });
            }
            Action::Indent | Action::Outdent if editing => {
                if let Some(t) = self.ivars().text.get() {
                    t.key("tab", a == Action::Outdent);
                }
            }
            Action::InsertTextBox => {
                ed(EditCommand::ActivateTool { kind: "text".into() });
            }
            Action::InsertMath => {
                ed(EditCommand::InsertMath { latex: "x^2".into(), at: None });
            }
            Action::Record => self.toggle_recording(),
            Action::AudioBack => {
                state::audio(Some(h), AudioCommand::Skip { delta_ms: -nb_app::audio::SKIP_MS });
            }
            Action::AudioForward => {
                state::audio(Some(h), AudioCommand::Skip { delta_ms: nb_app::audio::SKIP_MS });
            }
            Action::InsertPhoto => super::photos::present_photo_picker(self, h, ImageUse::Insert),
            Action::Focus => {
                state::toggle_focus();
            }
            Action::NoteSwitcher => self.present_switcher(),
            Action::Find => super::features::find(self, h),
            Action::FindNext => {
                ed(EditCommand::FindStep { dir: 1 });
            }
            Action::FindPrevious => {
                ed(EditCommand::FindStep { dir: -1 });
            }
            Action::PageSorter => {
                let vc = super::page_sorter::PageSorterController::new(mtm, h, self.ivars().canvas.get().map(Weak::from_retained));
                let nav = objc2_ui_kit::UINavigationController::initWithRootViewController(objc2_ui_kit::UINavigationController::alloc(mtm), &vc);
                nav.setModalPresentationStyle(objc2_ui_kit::UIModalPresentationStyle::PageSheet);
                self.presentViewController_animated_completion(&nav, true, None);
            }
            Action::Share => {
                let item = self.ivars().items.borrow().share.clone();
                super::share::share_note(self, &self.note_id(), ExportFormat::Pdf, item.as_deref());
            }
            Action::Print => super::share::share_note(self, &self.note_id(), ExportFormat::Pdf, None),
            Action::NewWindow => crate::app::scene::open_in_new_window(&self.note_id(), mtm),
            Action::ToggleLibrary => {
                if let Some(split) = self.splitViewController() {
                    let col = objc2_ui_kit::UISplitViewControllerColumn::Primary;
                    if split.isShowingColumn(col) {
                        split.hideColumn(col);
                    } else {
                        split.showColumn(col);
                    }
                }
            }
            Action::Settings => {
                let s = super::settings::SettingsController::new(mtm);
                let nav = objc2_ui_kit::UINavigationController::initWithRootViewController(objc2_ui_kit::UINavigationController::alloc(mtm), &s);
                nav.setModalPresentationStyle(objc2_ui_kit::UIModalPresentationStyle::FormSheet);
                self.presentViewController_animated_completion(&nav, true, None);
            }
            Action::NewNote => {
                if let (Some(nav), Reply::Created { id }) = (self.navigationController(), state::dispatch(Command::CreateNote)) {
                    nav.popViewControllerAnimated(false);
                    super::library::open_note_in(&nav, &id);
                }
            }
            other => log::debug!("dowze-note: action {other:?} sans effet dans l'éditeur"),
        }
        self.redraw();
    }

    /// Ferme la note (retour à la bibliothèque, fermeture de la scène).
    pub fn close_note(&self) {
        if self.ivars().closed.replace(true) {
            return;
        }
        if let Some(t) = self.ivars().text.get() {
            t.end();
        }
        state::unobserve(self.ivars().observer.get());
        if let Some(sess) = self.ivars().session.borrow_mut().take() {
            state::with(|a| a.windows.unbind(&sess));
        }
        if state::with(|a| a.presenting == Some(self.ivars().handle)).unwrap_or(false) {
            state::set_presenting(None);
        }
        // Vignette de la note pour la bibliothèque (avant de fermer le panneau).
        if let Some(c) = self.ivars().canvas.get() {
            c.save_note_thumbnail();
        }
        state::dispatch(Command::CloseNote { handle: self.ivars().handle });
    }
}
