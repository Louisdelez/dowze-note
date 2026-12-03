//! Bibliothèque (spec 04, 05, 06) : `UISplitViewController` à deux colonnes — barre latérale
//! (collections, sujets, dossiers, séparateurs) et notes en grille ou en liste
//! (`UICollectionView` à mise en page compositionnelle), recherche (`UISearchController`),
//! menus contextuels, actions de balayage, glisser-déposer (entre dossiers, vers une nouvelle
//! fenêtre, vers et depuis d'autres apps). Sur iPhone (classe compacte), la colonne compacte
//! montre les notes avec un menu « Dossiers ».

use dowze_note_ios_core::l10n::tk;
use std::cell::{Cell, OnceCell, RefCell};
use std::ptr::NonNull;
use std::rc::Rc;

use block2::RcBlock;
use dowze_note_ios_core::layout::{self, Env, NotesPresentation};
use dowze_note_ios_core::theme::Token;
use dowze_note_ios_core::{a11y as labels, Size};
use nb_app::api::{CardRecord, Command, LibraryRecord, Reply, RowRecord};
use objc2::Message;
use objc2::rc::{Retained, Weak};
use objc2::runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::{CGPoint, CGRect};
use objc2_ui_kit::NSDirectionalEdgeInsets;
use objc2_foundation::{NSArray, NSIndexPath, NSInteger, NSItemProvider, NSItemProviderRepresentationVisibility, NSString};
use objc2_ui_kit::{
    NSCollectionLayoutDimension, NSCollectionLayoutEnvironment, NSCollectionLayoutGroup, NSCollectionLayoutItem, NSCollectionLayoutSection, NSCollectionLayoutSize, NSCollectionLayoutSpacing, NSIndexPathUIKitAdditions,
    UIBarButtonItem, UICollectionLayoutListAppearance, UICollectionLayoutListConfiguration, UICollectionLayoutListHeaderMode, UICollectionView, UICollectionViewCell, UICollectionViewCompositionalLayout,
    UICollectionViewDataSource, UICollectionViewDelegate, UICollectionViewDragDelegate, UICollectionViewDropCoordinator, UICollectionViewDropDelegate, UICollectionViewDropIntent, UICollectionViewDropProposal,
    UICollectionViewListCell, UIContextMenuConfiguration, UIContextualAction, UIContextualActionStyle, UIDragItem, UIDragSession, UIDropOperation, UIDropSession, UIImageView, UIListContentConfiguration, UIMenu,
    UIMenuElement, UINavigationController, UIResponder, UIScrollViewDelegate, UISearchController, UISearchResultsUpdating, UISplitViewController, UISplitViewControllerColumn, UISplitViewControllerDisplayMode,
    UISplitViewControllerStyle, UISwipeActionsConfiguration, UIView, UIViewAutoresizing, UIViewController, UIWindow,
};

use objc2_ui_kit::{NSCollectionLayoutContainer, UICollectionViewDropItem, UIBarPositioningDelegate, UIDragDropSession, UISearchBar, UISearchBarDelegate};
use super::theme;
use super::util::{self, action, checked, confirm, destructive, inline_menu, menu, ns, prompt};
use crate::app::state::{self, Change};

/// Collections fixes de la barre latérale (identifiants de `Command::SelectCollection`, clés
/// des titres dans `nb-i18n`, symboles).
const COLLECTIONS: [(&str, &str, &str); 5] = [
    ("all", "library-all-notes", "doc.on.doc"),
    ("recents", "library-recents", "clock"),
    ("favorites", "library-favorites", "star"),
    ("unfiled", "library-unfiled", "tray"),
    ("trash", "library-trash", "trash"),
];

/// « Partagées avec moi » (`Collection::Shared`) : ligne fournie par le cœur seulement quand des
/// notes sont partagées avec le compte (ou que la collection est ouverte).
const SHARED_ID: &str = "shared";

/// Ligne de dossier ou de sujet (les lignes de collection et l'en-tête « Dossiers » de la vue du
/// cœur sont affichées à part).
fn is_folder_row(r: &RowRecord) -> bool {
    r.id != SHARED_ID && r.id != "folders" && !COLLECTIONS.iter().any(|(id, _, _)| *id == r.id)
}

fn ip(item: usize, section: usize) -> Retained<NSIndexPath> {
    NSIndexPath::indexPathForItem_inSection(item as NSInteger, section as NSInteger)
}

fn ip_parts(p: &NSIndexPath) -> (usize, usize) {
    (p.section().max(0) as usize, p.item().max(0) as usize)
}

/// Bloc « fournisseur d'actions » d'un menu contextuel.
fn context_menu(build: impl Fn() -> Retained<UIMenu> + 'static, mtm: MainThreadMarker) -> Retained<UIContextMenuConfiguration> {
    let provider = RcBlock::new(move |_s: NonNull<NSArray<UIMenuElement>>| -> *mut UIMenu { Retained::autorelease_return(build()) });
    unsafe { UIContextMenuConfiguration::configurationWithIdentifier_previewProvider_actionProvider(None, std::ptr::null_mut(), RcBlock::as_ptr(&provider), mtm) }
}

// ===================================================================== racine

/// Contrôleurs d'une scène.
pub struct Root {
    split: Retained<UISplitViewController>,
    sidebar: Retained<SidebarController>,
    notes: Retained<NotesController>,
    compact: Retained<NotesController>,
    secondary_nav: Retained<UINavigationController>,
    compact_nav: Retained<UINavigationController>,
    observer: u64,
}

impl Root {
    pub fn new(mtm: MainThreadMarker) -> Self {
        let split = UISplitViewController::initWithStyle(UISplitViewController::alloc(mtm), UISplitViewControllerStyle::DoubleColumn);
        let sidebar = SidebarController::new(mtm);
        let notes = NotesController::new(mtm, false);
        let compact = NotesController::new(mtm, true);
        let primary_nav = UINavigationController::initWithRootViewController(UINavigationController::alloc(mtm), &sidebar);
        let secondary_nav = UINavigationController::initWithRootViewController(UINavigationController::alloc(mtm), &notes);
        let compact_nav = UINavigationController::initWithRootViewController(UINavigationController::alloc(mtm), &compact);
        primary_nav.navigationBar().setPrefersLargeTitles(true);
        secondary_nav.navigationBar().setPrefersLargeTitles(true);
        compact_nav.navigationBar().setPrefersLargeTitles(true);
        split.setViewController_forColumn(Some(&primary_nav), UISplitViewControllerColumn::Primary);
        split.setViewController_forColumn(Some(&secondary_nav), UISplitViewControllerColumn::Secondary);
        split.setViewController_forColumn(Some(&compact_nav), UISplitViewControllerColumn::Compact);
        split.setPrimaryBackgroundStyle(objc2_ui_kit::UISplitViewControllerBackgroundStyle::Sidebar);
        let env = Env::default();
        let l = layout::split_layout(&env);
        split.setPreferredPrimaryColumnWidth(l.sidebar_width);
        split.setPreferredDisplayMode(UISplitViewControllerDisplayMode::OneBesideSecondary);
        split.setPreferredSplitBehavior(objc2_ui_kit::UISplitViewControllerSplitBehavior::Tile);

        let (ws, wn, wc) = (Weak::from_retained(&sidebar), Weak::from_retained(&notes), Weak::from_retained(&compact));
        let observer = state::observe(move |c| {
            if let Change::Library(rec) = c {
                if let Some(s) = ws.load() {
                    s.reload(rec);
                }
                if let Some(n) = wn.load() {
                    n.reload(rec);
                }
                if let Some(n) = wc.load() {
                    n.reload(rec);
                }
            }
        });
        let root = Root { split, sidebar, notes, compact, secondary_nav, compact_nav, observer };
        state::notify_library();
        root
    }

    pub fn controller(&self) -> &UIViewController {
        &self.split
    }

    /// Teinte d'accent et apparence (réglage Clair / Sombre / Système).
    pub fn apply_appearance(&self, window: &UIWindow) {
        unsafe { window.setTintColor(Some(&theme::color(Token::Accent))) };
        let style = match state::prefs().appearance {
            dowze_note_ios_core::settings::Appearance::System => objc2_ui_kit::UIUserInterfaceStyle::Unspecified,
            dowze_note_ios_core::settings::Appearance::Light => objc2_ui_kit::UIUserInterfaceStyle::Light,
            dowze_note_ios_core::settings::Appearance::Dark => objc2_ui_kit::UIUserInterfaceStyle::Dark,
        };
        window.setOverrideUserInterfaceStyle(style);
    }

    fn visible_nav(&self) -> &UINavigationController {
        if self.split.isCollapsed() {
            &self.compact_nav
        } else {
            &self.secondary_nav
        }
    }

    /// Ouvre une note (depuis une URL, une activité, la restauration).
    pub fn open_note(&self, id: &str) {
        open_note_in(self.visible_nav(), id);
    }

    /// Ouvre une note puis lance l'enregistrement (carte de rappel, outil du chat).
    pub fn open_note_recording(&self, id: &str) {
        let nav = self.visible_nav();
        let already = nav.topViewController().and_then(|t| t.downcast::<super::editor::EditorController>().ok()).filter(|e| e.note_id() == id);
        let ed = match already {
            Some(e) => Some(e),
            None => {
                open_note_in(nav, id);
                nav.topViewController().and_then(|t| t.downcast::<super::editor::EditorController>().ok())
            }
        };
        if let Some(ed) = ed {
            let recording = state::with(|a| a.core.audio_record(Some(ed.handle())).recording_state != 0).unwrap_or(false);
            if !recording {
                ed.toggle_recording();
            }
        }
    }

    /// Note ouverte au premier plan.
    pub fn open_note_id(&self) -> Option<String> {
        let top = self.visible_nav().topViewController()?;
        top.downcast_ref::<super::editor::EditorController>().map(|e| e.note_id())
    }

    pub fn show_error(&self, title: &str, msg: &str) {
        util::alert(&self.split, title, msg);
    }

    /// Fermeture de la scène : notes fermées, observateur retiré.
    pub fn close(self) {
        for nav in [&self.secondary_nav, &self.compact_nav] {
            for vc in nav.viewControllers().iter() {
                if let Some(e) = vc.downcast_ref::<super::editor::EditorController>() {
                    e.close_note();
                }
            }
        }
        state::unobserve(self.observer);
        let _ = (&self.sidebar, &self.notes, &self.compact);
    }
}

/// Ouvre la note `id` dans un éditeur poussé sur `nav`.
pub fn open_note_in(nav: &UINavigationController, id: &str) {
    match state::dispatch(Command::OpenNote { id: id.to_owned() }) {
        Reply::Opened { handle } => {
            let mtm = MainThreadMarker::from(nav);
            let ed = super::editor::EditorController::new(mtm, handle, id);
            nav.pushViewController_animated(&ed, true);
            // Canevas plein écran : la barre latérale se replie (bouton pour la rouvrir).
            if let Some(split) = nav.splitViewController() {
                if !split.isCollapsed() {
                    split.hideColumn(UISplitViewControllerColumn::Primary);
                }
            }
        }
        Reply::Error { message } => util::alert(nav, tk("ios-library-impossible-ouvrir-note"), &message),
        _ => {}
    }
}

/// Porte « Créer des notes » (limite de l'offre) : feuille d'incitation sinon.
pub fn may_create(vc: &UIViewController, count: i64) -> bool {
    crate::services::gate(vc, nb_app::billing::Gate::CreateNotes { count, owned: super::billing_ui::owned_notes() })
}

/// Crée une note et l'ouvre.
fn create_and_open(nav: &UINavigationController) {
    if !may_create(nav, 1) {
        return;
    }
    if let Reply::Created { id } = state::dispatch(Command::CreateNote) {
        open_note_in(nav, &id);
    }
}

/// Présente les réglages.
fn present_settings(vc: &UIViewController) {
    let mtm = MainThreadMarker::from(vc);
    let s = super::settings::SettingsController::new(mtm);
    let nav = UINavigationController::initWithRootViewController(UINavigationController::alloc(mtm), &s);
    nav.setModalPresentationStyle(objc2_ui_kit::UIModalPresentationStyle::FormSheet);
    vc.presentViewController_animated_completion(&nav, true, None);
}

// ===================================================================== barre latérale

#[derive(Clone, Debug, PartialEq)]
struct SideItem {
    id: String,
    title: String,
    symbol: &'static str,
    count: u32,
    depth: u32,
    header: bool,
    folder: bool,
    emoji: String,
    color: u32,
    expanded: bool,
}

#[derive(Default)]
pub struct SidebarIvars {
    cv: OnceCell<Retained<UICollectionView>>,
    sections: RefCell<Vec<Vec<SideItem>>>,
}

define_class!(
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteSidebarController"]
    #[ivars = SidebarIvars]
    pub struct SidebarController;

    impl SidebarController {
        #[unsafe(method(viewDidLoad))]
        fn view_did_load(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidLoad] };
            self.setup();
        }
    }

    unsafe impl NSObjectProtocol for SidebarController {}

    unsafe impl UICollectionViewDataSource for SidebarController {
        #[unsafe(method(numberOfSectionsInCollectionView:))]
        fn sections(&self, _cv: &UICollectionView) -> NSInteger {
            self.ivars().sections.borrow().len() as NSInteger
        }

        #[unsafe(method(collectionView:numberOfItemsInSection:))]
        fn items(&self, _cv: &UICollectionView, section: NSInteger) -> NSInteger {
            self.ivars().sections.borrow().get(section as usize).map_or(0, |s| s.len()) as NSInteger
        }

        #[unsafe(method_id(collectionView:cellForItemAtIndexPath:))]
        fn cell(&self, cv: &UICollectionView, path: &NSIndexPath) -> Retained<UICollectionViewCell> {
            let cell = cv.dequeueReusableCellWithReuseIdentifier_forIndexPath(&ns("side"), path);
            let (s, i) = ip_parts(path);
            if let (Some(item), Some(list)) = (self.ivars().sections.borrow().get(s).and_then(|v| v.get(i)).cloned(), cell.downcast_ref::<UICollectionViewListCell>()) {
                configure_side_cell(list, &item, self.mtm());
            }
            cell
        }
    }

    unsafe impl UIScrollViewDelegate for SidebarController {}

    unsafe impl UICollectionViewDelegate for SidebarController {
        #[unsafe(method(collectionView:shouldSelectItemAtIndexPath:))]
        fn should_select(&self, _cv: &UICollectionView, path: &NSIndexPath) -> bool {
            self.item(path).is_some_and(|i| !i.header)
        }

        #[unsafe(method(collectionView:didSelectItemAtIndexPath:))]
        fn did_select(&self, _cv: &UICollectionView, path: &NSIndexPath) {
            if let Some(item) = self.item(path) {
                state::dispatch(Command::SelectCollection { id: item.id });
                // En portrait, la barre latérale recouvre le contenu : on la referme.
                if let Some(split) = self.splitViewController() {
                    if split.displayMode() == UISplitViewControllerDisplayMode::OneOverSecondary {
                        split.hideColumn(UISplitViewControllerColumn::Primary);
                    }
                }
            }
        }

        #[unsafe(method_id(collectionView:contextMenuConfigurationForItemsAtIndexPaths:point:))]
        fn context_menu(&self, _cv: &UICollectionView, paths: &NSArray<NSIndexPath>, _point: CGPoint) -> Option<Retained<UIContextMenuConfiguration>> {
            let item = paths.firstObject().and_then(|p| self.item(&p)).filter(|i| i.folder);
            let weak = Weak::from_retained(&self.retain());
            let mtm = self.mtm();
            item.map(|item| context_menu(move || folder_menu(&weak, &item, mtm), mtm))
        }
    }

    unsafe impl UICollectionViewDragDelegate for SidebarController {
        #[unsafe(method_id(collectionView:itemsForBeginningDragSession:atIndexPath:))]
        fn drag_items(&self, _cv: &UICollectionView, _s: &ProtocolObject<dyn UIDragSession>, path: &NSIndexPath) -> Retained<NSArray<UIDragItem>> {
            match self.item(path).filter(|i| i.folder) {
                Some(item) => {
                    let di = UIDragItem::initWithItemProvider(UIDragItem::alloc(self.mtm()), &NSItemProvider::new());
                    let local: Retained<AnyObject> = Retained::into_super(Retained::into_super(ns(&format!("{FOLDER_DRAG}{}", item.id))));
                    unsafe { di.setLocalObject(Some(&local)) };
                    NSArray::from_retained_slice(&[di])
                }
                None => NSArray::new(),
            }
        }
    }

    unsafe impl UICollectionViewDropDelegate for SidebarController {
        #[unsafe(method(collectionView:canHandleDropSession:))]
        fn can_handle(&self, _cv: &UICollectionView, session: &ProtocolObject<dyn UIDropSession>) -> bool {
            session.localDragSession().is_some()
        }

        #[unsafe(method_id(collectionView:dropSessionDidUpdate:withDestinationIndexPath:))]
        fn drop_update(&self, _cv: &UICollectionView, _session: &ProtocolObject<dyn UIDropSession>, dest: Option<&NSIndexPath>) -> Retained<UICollectionViewDropProposal> {
            let ok = dest.and_then(|d| self.item(d)).is_some_and(|i| !i.header && (i.folder || i.id == "unfiled" || i.id == "favorites" || i.id == "trash"));
            let op = if ok { UIDropOperation::Move } else { UIDropOperation::Forbidden };
            UICollectionViewDropProposal::initWithDropOperation_intent(UICollectionViewDropProposal::alloc(self.mtm()), op, UICollectionViewDropIntent::InsertIntoDestinationIndexPath)
        }

        #[unsafe(method(collectionView:performDropWithCoordinator:))]
        fn perform_drop(&self, _cv: &UICollectionView, coord: &ProtocolObject<dyn UICollectionViewDropCoordinator>) {
            let Some(target) = coord.destinationIndexPath().and_then(|d| self.item(&d)) else { return };
            let ids: Vec<String> = coord.items().iter().filter_map(|it| it.dragItem().localObject()).filter_map(|o| o.downcast_ref::<NSString>().map(|s| s.to_string())).collect();
            // Dossiers glissés : rangés dans le dossier cible ; notes : déplacées.
            let (folders, notes): (Vec<String>, Vec<String>) = ids.into_iter().partition(|s| s.starts_with(FOLDER_DRAG));
            for f in folders {
                let id = f.trim_start_matches(FOLDER_DRAG).to_owned();
                if target.folder && id != target.id {
                    state::dispatch(Command::MoveFolder { id, target: target.id.clone(), position: 1 });
                }
            }
            drop_notes_on(&target.id, target.folder, &notes);
        }
    }
);

/// Dépôt de notes sur une entrée de la barre latérale.
fn drop_notes_on(target: &str, folder: bool, ids: &[String]) {
    let ids = ids.to_vec();
    match target {
        "favorites" => {
            state::dispatch(Command::ToggleFavorite { ids });
        }
        "trash" => ids.into_iter().for_each(|id| {
            state::dispatch(Command::TrashNote { id });
        }),
        "unfiled" => ids.into_iter().for_each(|id| {
            state::dispatch(Command::MoveNote { id, folder: None });
        }),
        f if folder => ids.into_iter().for_each(|id| {
            state::dispatch(Command::MoveNote { id, folder: Some(f.to_owned()) });
        }),
        _ => {}
    }
}

/// Préfixe de l'objet local d'un dossier glissé dans la barre latérale.
const FOLDER_DRAG: &str = "folder:";

#[allow(deprecated)] // `sidebarCellConfiguration` : remplacé en iOS 18 ; Dowze Note vise iOS 17.
fn configure_side_cell(cell: &UICollectionViewListCell, item: &SideItem, mtm: MainThreadMarker) {
    let cfg = if item.header { UIListContentConfiguration::sidebarHeaderConfiguration(mtm) } else { UIListContentConfiguration::sidebarCellConfiguration(mtm) };
    let title = if item.emoji.is_empty() { item.title.clone() } else { format!("{} {}", item.emoji, item.title) };
    cfg.setText(Some(&ns(&title)));
    if !item.header {
        cfg.setImage(util::symbol(item.symbol).as_deref());
        if item.color != 0 {
            cfg.imageProperties().setTintColor(Some(&util::color_u32(item.color)));
        }
        if item.count > 0 {
            cfg.setSecondaryText(Some(&ns(&item.count.to_string())));
        }
    }
    cell.setContentConfiguration(Some(ProtocolObject::from_ref(&*cfg)));
    cell.setIndentationLevel(item.depth as NSInteger);
    let label = if item.count > 0 { dowze_note_ios_core::l10n::t_args("ios-library-folder-count", &[("title", title.as_str().into()), ("count", item.count.into())]) } else { title };
    util::a11y(cell, &label, None, None);
}

fn folder_menu(weak: &Weak<SidebarController>, item: &SideItem, mtm: MainThreadMarker) -> Retained<UIMenu> {
    let id = item.id.clone();
    let title = item.title.clone();
    let (w1, w2, w3) = (weak.clone(), weak.clone(), weak.clone());
    let (i1, i2, i3) = (id.clone(), id.clone(), id.clone());
    let new_sub = action(tk("ios-library-nouveau-dossier"), Some("folder.badge.plus"), mtm, move || {
        state::dispatch(Command::CreateOrganizer { parent: Some(i1.clone()), kind: 0 });
        let _ = &w1;
    });
    let rename = action(tk("ios-common-renommer-2"), Some("pencil"), mtm, move || {
        let Some(vc) = w2.load() else { return };
        let id = i2.clone();
        prompt(&vc, tk("ios-library-renommer-dossier"), &title, tk("ios-common-renommer"), move |t| {
            state::dispatch(Command::RenameFolder { id: id.clone(), title: t });
        });
    });
    let delete = destructive(action(tk("ios-library-supprimer"), Some("trash"), mtm, move || {
        let Some(vc) = w3.load() else { return };
        let id = i3.clone();
        let n = state::with(|a| a.core.lib.folder_delete_count(&id)).unwrap_or(0);
        confirm(&vc, tk("ios-library-supprimer-dossier"), &dowze_note_ios_core::l10n::t_args("ios-library-folder-delete-notes", &[("count", n.into())]), tk("ios-common-supprimer"), move || {
            state::dispatch(Command::DeleteFolder { id: id.clone() });
        });
    }));
    let i4 = id.clone();
    let expand = action(if item.expanded { tk("ios-library-replier") } else { tk("ios-library-deplier") }, Some(if item.expanded { "chevron.up" } else { "chevron.down" }), mtm, move || {
        state::dispatch(Command::ToggleExpanded { id: i4.clone() });
    });
    menu("", vec![Retained::into_super(new_sub), Retained::into_super(rename), Retained::into_super(expand), Retained::into_super(delete)], mtm)
}

impl SidebarController {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SidebarIvars::default());
        unsafe { msg_send![super(this), init] }
    }

    fn item(&self, path: &NSIndexPath) -> Option<SideItem> {
        let (s, i) = ip_parts(path);
        self.ivars().sections.borrow().get(s).and_then(|v| v.get(i)).cloned()
    }

    fn setup(&self) {
        let mtm = self.mtm();
        self.setTitle(Some(&ns("Dowze Note")));
        let cfg = UICollectionLayoutListConfiguration::initWithAppearance(UICollectionLayoutListConfiguration::alloc(mtm), UICollectionLayoutListAppearance::Sidebar);
        cfg.setHeaderMode(UICollectionLayoutListHeaderMode::FirstItemInSection);
        // Balayage vers la gauche sur un dossier : supprimer.
        let weak = Weak::from_retained(&self.retain());
        let swipe = RcBlock::new(move |p: NonNull<NSIndexPath>| -> *mut UISwipeActionsConfiguration {
            let Some(vc) = weak.load() else { return std::ptr::null_mut() };
            let Some(item) = vc.item(unsafe { p.as_ref() }) else { return std::ptr::null_mut() };
            if !item.folder {
                return std::ptr::null_mut();
            }
            let id = item.id.clone();
            let handler = RcBlock::new(move |_a: NonNull<UIContextualAction>, _v: NonNull<UIView>, done: NonNull<block2::DynBlock<dyn Fn(Bool)>>| {
                state::dispatch(Command::DeleteFolder { id: id.clone() });
                unsafe { done.as_ref().call((Bool::YES,)) };
            });
            let act = unsafe { UIContextualAction::contextualActionWithStyle_title_handler(UIContextualActionStyle::Destructive, Some(&ns(tk("ios-common-supprimer"))), RcBlock::as_ptr(&handler) as _, vc.mtm()) };
            let arr = NSArray::from_retained_slice(&[act]);
            Retained::autorelease_return(UISwipeActionsConfiguration::configurationWithActions(&arr, vc.mtm()))
        });
        unsafe { cfg.setTrailingSwipeActionsConfigurationProvider(RcBlock::as_ptr(&swipe)) };
        let layout = UICollectionViewCompositionalLayout::layoutWithListConfiguration(&cfg);
        let view = self.view().expect("vue");
        let cv = UICollectionView::initWithFrame_collectionViewLayout(UICollectionView::alloc(mtm), view.bounds(), &layout);
        cv.setAutoresizingMask(UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight);
        unsafe { cv.registerClass_forCellWithReuseIdentifier(Some(UICollectionViewListCell::class()), &ns("side")) };
        cv.setDataSource(Some(ProtocolObject::from_ref(self)));
        unsafe { cv.setDelegate(Some(ProtocolObject::from_ref(self))) };
        cv.setDropDelegate(Some(ProtocolObject::from_ref(self)));
        cv.setDragDelegate(Some(ProtocolObject::from_ref(self)));
        cv.setDragInteractionEnabled(true);
        view.addSubview(&cv);
        let _ = self.ivars().cv.set(cv);

        // Barre : réglages à gauche, « + » (sujet, dossier, séparateur) à droite.
        let w = Weak::from_retained(&self.retain());
        let gear = unsafe { UIBarButtonItem::initWithImage_style_target_action(UIBarButtonItem::alloc(mtm), util::symbol("gearshape").as_deref(), objc2_ui_kit::UIBarButtonItemStyle::Plain, None, None) };
        gear.setPrimaryAction(Some(&action(tk("ios-common-reglages"), Some("gearshape"), mtm, move || {
            if let Some(vc) = w.load() {
                present_settings(&vc);
            }
        })));
        util::ax_label(&gear, tk("ios-common-reglages"));
        let add_menu = menu(
            "",
            vec![
                Retained::into_super(action(tk("ios-library-nouveau-sujet"), Some("folder.badge.plus"), mtm, || {
                    state::dispatch(Command::CreateOrganizer { parent: None, kind: 1 });
                })),
                Retained::into_super(action(tk("ios-library-nouveau-dossier"), Some("folder"), mtm, || {
                    state::dispatch(Command::CreateOrganizer { parent: None, kind: 0 });
                })),
                Retained::into_super(action(tk("ios-library-nouveau-separateur"), Some("line.3.horizontal"), mtm, || {
                    state::dispatch(Command::CreateOrganizer { parent: None, kind: 2 });
                })),
            ],
            mtm,
        );
        let add = UIBarButtonItem::initWithImage_menu(UIBarButtonItem::alloc(mtm), util::symbol("folder.badge.plus").as_deref(), Some(&add_menu));
        util::ax_label(&add, tk("ios-library-nouveau-sujet-separateur"));
        let nav = self.navigationItem();
        nav.setLeftBarButtonItem(Some(&gear));
        nav.setRightBarButtonItem(Some(&add));
    }

    /// Nouvelle vue de la bibliothèque.
    pub fn reload(&self, rec: &LibraryRecord) {
        let mut lib = vec![SideItem { id: String::new(), title: tk("ios-common-bibliotheque").into(), symbol: "", count: 0, depth: 0, header: true, folder: false, emoji: String::new(), color: 0, expanded: false }];
        let count_of = |id: &str| rec.rows.iter().find(|r| r.id == id).map(|r| r.count).unwrap_or(0);
        for (id, title, sym) in COLLECTIONS {
            if id == "trash" {
                // « Partagées avec moi » avant la corbeille, s'il y a des notes partagées.
                if let Some(r) = rec.rows.iter().find(|r| r.id == SHARED_ID) {
                    lib.push(SideItem { id: SHARED_ID.into(), title: r.title.clone(), symbol: "person.2", count: r.count, depth: 0, header: false, folder: false, emoji: String::new(), color: 0, expanded: false });
                }
            }
            lib.push(SideItem { id: id.into(), title: tk(title).into(), symbol: sym, count: count_of(id), depth: 0, header: false, folder: false, emoji: String::new(), color: 0, expanded: false });
        }
        let mut subjects = vec![SideItem { id: String::new(), title: tk("ios-library-sujets").into(), symbol: "", count: 0, depth: 0, header: true, folder: false, emoji: String::new(), color: 0, expanded: false }];
        subjects.extend(rec.rows.iter().filter(|r| is_folder_row(r)).map(side_of_row));
        let new = vec![lib, subjects];
        if *self.ivars().sections.borrow() == new {
            return;
        }
        *self.ivars().sections.borrow_mut() = new;
        if let Some(cv) = self.ivars().cv.get() {
            cv.reloadData();
            // Sélection courante.
            let sel = self.ivars().sections.borrow().iter().enumerate().find_map(|(s, v)| v.iter().position(|i| rec.rows.iter().any(|r| r.selected && r.id == i.id)).map(|i| (s, i)));
            if let Some((s, i)) = sel {
                cv.selectItemAtIndexPath_animated_scrollPosition(Some(&ip(i, s)), false, objc2_ui_kit::UICollectionViewScrollPosition::empty());
            }
        }
    }
}

fn side_of_row(r: &RowRecord) -> SideItem {
    SideItem { id: r.id.clone(), title: r.title.clone(), symbol: "folder", count: r.count, depth: r.depth, header: false, folder: true, emoji: r.emoji.clone(), color: r.color, expanded: r.expanded }
}

// ===================================================================== notes

/// Carte de note (grille) : vignette, titre, sous-titre.
pub struct NoteCellIvars {
    thumb: Retained<UIImageView>,
    title: Retained<objc2_ui_kit::UILabel>,
    subtitle: Retained<objc2_ui_kit::UILabel>,
}

define_class!(
    #[unsafe(super(UICollectionViewCell, UIView, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteNoteCell"]
    #[ivars = NoteCellIvars]
    pub struct NoteCell;

    impl NoteCell {
        #[unsafe(method_id(initWithFrame:))]
        fn init_with_frame(this: objc2::rc::Allocated<Self>, frame: CGRect) -> Retained<Self> {
            let mtm = MainThreadMarker::new().expect("thread principal");
            let thumb = UIImageView::new(mtm);
            let title = util::label("", unsafe { objc2_ui_kit::UIFontTextStyleHeadline }, mtm);
            let subtitle = util::label("", unsafe { objc2_ui_kit::UIFontTextStyleFootnote }, mtm);
            let this = this.set_ivars(NoteCellIvars { thumb, title, subtitle });
            let this: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: frame] };
            this.layout_card();
            this
        }
    }
);

impl NoteCell {
    fn layout_card(&self) {
        let iv = self.ivars();
        let content = self.contentView();
        iv.thumb.setTranslatesAutoresizingMaskIntoConstraints(false);
        iv.thumb.setContentMode(objc2_ui_kit::UIViewContentMode::ScaleAspectFill);
        iv.thumb.setClipsToBounds(true);
        iv.thumb.layer().setCornerRadius(10.0);
        iv.thumb.layer().setBorderWidth(1.0);
        iv.thumb.setBackgroundColor(Some(&theme::color(Token::Surface)));
        unsafe { iv.subtitle.setTextColor(Some(&theme::color(Token::TextDim))) };
        iv.title.setNumberOfLines(2);
        content.addSubview(&iv.thumb);
        content.addSubview(&iv.title);
        content.addSubview(&iv.subtitle);
        util::activate(&[
            iv.thumb.topAnchor().constraintEqualToAnchor(&content.topAnchor()),
            iv.thumb.leadingAnchor().constraintEqualToAnchor(&content.leadingAnchor()),
            iv.thumb.trailingAnchor().constraintEqualToAnchor(&content.trailingAnchor()),
            iv.thumb.heightAnchor().constraintEqualToAnchor_multiplier(&iv.thumb.widthAnchor(), layout::THUMB_ASPECT),
            iv.title.topAnchor().constraintEqualToAnchor_constant(&iv.thumb.bottomAnchor(), 6.0),
            iv.title.leadingAnchor().constraintEqualToAnchor(&content.leadingAnchor()),
            iv.title.trailingAnchor().constraintEqualToAnchor(&content.trailingAnchor()),
            iv.subtitle.topAnchor().constraintEqualToAnchor_constant(&iv.title.bottomAnchor(), 2.0),
            iv.subtitle.leadingAnchor().constraintEqualToAnchor(&content.leadingAnchor()),
            iv.subtitle.trailingAnchor().constraintEqualToAnchor(&content.trailingAnchor()),
        ]);
        util::ax_element(self, true);
    }

    fn configure(&self, card: &CardRecord) {
        let iv = self.ivars();
        let title = if card.title.trim().is_empty() { tk("ios-common-note-sans-titre") } else { &card.title };
        iv.title.setText(Some(&ns(title)));
        iv.subtitle.setText(Some(&ns(&card.subtitle)));
        // Vignette enregistrée par l'éditeur (`put_thumbnail`), sinon icône.
        match note_thumbnail(&card.id) {
            Some(img) => iv.thumb.setImage(Some(&img)),
            None => {
                iv.thumb.setImage(util::symbol("doc.richtext").as_deref());
                unsafe { iv.thumb.setTintColor(Some(&theme::color(Token::Border))) };
            }
        }
        util::a11y(self, &labels::note_card(&card.title, &card.subtitle, card.favorite), Some(tk("ios-library-touchez-deux-fois-ouvrir-actions")), None);
    }
}

/// Vignette PNG d'une note (stockage de la bibliothèque) en `UIImage`.
pub fn note_thumbnail(id: &str) -> Option<Retained<objc2_ui_kit::UIImage>> {
    let u = nb_app::types::uuid_of(id)?;
    let png = state::with(|a| nb_app::store::LibraryStore::thumbnail(&a.core.lib.store, u).ok().flatten()).flatten()?;
    util::image_png(&png)
}

pub struct NotesIvars {
    compact: bool,
    cv: OnceCell<Retained<UICollectionView>>,
    cards: RefCell<Vec<CardRecord>>,
    rows: RefCell<Vec<RowRecord>>,
    grid: Rc<Cell<bool>>,
    title: RefCell<String>,
    search: OnceCell<Retained<UISearchController>>,
    /// Extrait surligné de la recherche par note (`NoteCard::snippets`).
    snippets: RefCell<std::collections::HashMap<String, String>>,
}

define_class!(
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteNotesController"]
    #[ivars = NotesIvars]
    pub struct NotesController;

    impl NotesController {
        #[unsafe(method(viewDidLoad))]
        fn view_did_load(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidLoad] };
            self.setup();
        }

        #[unsafe(method_id(keyCommands))]
        fn key_commands(&self) -> Option<Retained<NSArray<objc2_ui_kit::UIKeyCommand>>> {
            Some(super::keys::key_commands(dowze_note_ios_core::shortcuts::Context::Library, self.mtm()))
        }

        #[unsafe(method(dowzeNoteKeyCommand:))]
        fn key_command(&self, cmd: &objc2_ui_kit::UIKeyCommand) {
            use dowze_note_ios_core::shortcuts::Action;
            match super::keys::action_of(cmd) {
                Some(Action::NewNote) => {
                    if let Some(nav) = self.navigationController() {
                        create_and_open(&nav);
                    }
                }
                Some(Action::Settings) => present_settings(self),
                Some(Action::Find) => {
                    if let Some(sc) = self.ivars().search.get() {
                        sc.searchBar().becomeFirstResponder();
                    }
                }
                Some(Action::NewWindow) => crate::app::scene::open_in_new_window("", self.mtm()),
                Some(a) => log::debug!("dowze-note: raccourci {a:?} sans effet dans la bibliothèque"),
                None => {}
            }
        }
    }

    unsafe impl NSObjectProtocol for NotesController {}

    unsafe impl UICollectionViewDataSource for NotesController {
        #[unsafe(method(collectionView:numberOfItemsInSection:))]
        fn items(&self, _cv: &UICollectionView, _section: NSInteger) -> NSInteger {
            self.ivars().cards.borrow().len() as NSInteger
        }

        #[unsafe(method_id(collectionView:cellForItemAtIndexPath:))]
        fn cell(&self, cv: &UICollectionView, path: &NSIndexPath) -> Retained<UICollectionViewCell> {
            let grid = self.ivars().grid.get();
            let cell = cv.dequeueReusableCellWithReuseIdentifier_forIndexPath(&ns(if grid { "grid" } else { "list" }), path);
            let card = self.card(path);
            if let (Some(card), Some(c)) = (card.as_ref(), cell.downcast_ref::<NoteCell>()) {
                c.configure(card);
            } else if let (Some(card), Some(list)) = (card.as_ref(), cell.downcast_ref::<UICollectionViewListCell>()) {
                let cfg = UIListContentConfiguration::subtitleCellConfiguration(self.mtm());
                cfg.setText(Some(&ns(if card.title.trim().is_empty() { tk("ios-common-note-sans-titre") } else { &card.title })));
                let snippet = self.ivars().snippets.borrow().get(&card.id).cloned();
                cfg.setSecondaryText(Some(&ns(&match snippet {
                    Some(sn) => format!("{} — « {} »", card.subtitle, sn),
                    None => card.subtitle.clone(),
                })));
                cfg.setImage(util::symbol(if card.favorite { "star.fill" } else { "doc.richtext" }).as_deref());
                list.setContentConfiguration(Some(ProtocolObject::from_ref(&*cfg)));
                util::a11y(list, &labels::note_card(&card.title, &card.subtitle, card.favorite), None, None);
            }
            cell
        }
    }

    unsafe impl UIScrollViewDelegate for NotesController {}

    unsafe impl UICollectionViewDelegate for NotesController {
        #[unsafe(method(collectionView:didSelectItemAtIndexPath:))]
        fn did_select(&self, cv: &UICollectionView, path: &NSIndexPath) {
            cv.deselectItemAtIndexPath_animated(path, true);
            if let (Some(card), Some(nav)) = (self.card(path), self.navigationController()) {
                if !self.in_trash() {
                    open_note_in(&nav, &card.id);
                }
            }
        }

        #[unsafe(method_id(collectionView:contextMenuConfigurationForItemsAtIndexPaths:point:))]
        fn context_menu(&self, _cv: &UICollectionView, paths: &NSArray<NSIndexPath>, _p: CGPoint) -> Option<Retained<UIContextMenuConfiguration>> {
            let card = paths.firstObject().and_then(|p| self.card(&p));
            let weak = Weak::from_retained(&self.retain());
            let mtm = self.mtm();
            card.map(|card| context_menu(move || note_menu(&weak, &card, mtm), mtm))
        }
    }

    unsafe impl UICollectionViewDragDelegate for NotesController {
        #[unsafe(method_id(collectionView:itemsForBeginningDragSession:atIndexPath:))]
        fn drag_items(&self, _cv: &UICollectionView, _s: &ProtocolObject<dyn UIDragSession>, path: &NSIndexPath) -> Retained<NSArray<UIDragItem>> {
            match self.card(path) {
                Some(card) => NSArray::from_retained_slice(&[drag_item_for(&card.id, self.mtm())]),
                None => NSArray::new(),
            }
        }
    }

    unsafe impl UICollectionViewDropDelegate for NotesController {
        #[unsafe(method(collectionView:canHandleDropSession:))]
        fn can_handle(&self, _cv: &UICollectionView, session: &ProtocolObject<dyn UIDropSession>) -> bool {
            // Fichiers venus d'autres apps (Fichiers, Mail, Safari) : PDF et .ntb.
            session.localDragSession().is_none() && super::share::IMPORT_TYPES.iter().any(|t| session.hasItemsConformingToTypeIdentifiers(&NSArray::from_retained_slice(&[ns(t)])))
        }

        #[unsafe(method_id(collectionView:dropSessionDidUpdate:withDestinationIndexPath:))]
        fn drop_update(&self, _cv: &UICollectionView, session: &ProtocolObject<dyn UIDropSession>, _d: Option<&NSIndexPath>) -> Retained<UICollectionViewDropProposal> {
            let op = if session.localDragSession().is_none() { UIDropOperation::Copy } else { UIDropOperation::Cancel };
            UICollectionViewDropProposal::initWithDropOperation_intent(UICollectionViewDropProposal::alloc(self.mtm()), op, UICollectionViewDropIntent::Unspecified)
        }

        #[unsafe(method(collectionView:performDropWithCoordinator:))]
        fn perform_drop(&self, _cv: &UICollectionView, coord: &ProtocolObject<dyn UICollectionViewDropCoordinator>) {
            for it in coord.items().iter() {
                super::share::import_from_provider(&it.dragItem().itemProvider());
            }
        }
    }

    unsafe impl UIBarPositioningDelegate for NotesController {}

    unsafe impl UISearchBarDelegate for NotesController {
        /// Retour : la recherche entre dans les recherches récentes.
        #[unsafe(method(searchBarSearchButtonClicked:))]
        fn search_clicked(&self, _bar: &UISearchBar) {
            state::dispatch(Command::CommitSearch);
        }
    }

    unsafe impl UISearchResultsUpdating for NotesController {
        #[unsafe(method(updateSearchResultsForSearchController:))]
        fn update_search(&self, sc: &UISearchController) {
            let q = sc.searchBar().text().map(|t| t.to_string()).filter(|t| !t.trim().is_empty());
            state::dispatch(Command::Search { query: q });
        }
    }
);

/// Élément de glisser d'une note : identifiant local (déplacement vers un dossier), activité
/// (déposer hors de la fenêtre = nouvelle fenêtre sur iPad), fichier `.ntb` (autres apps).
fn drag_item_for(id: &str, mtm: MainThreadMarker) -> Retained<UIDragItem> {
    let provider = NSItemProvider::new();
    let activity = crate::app::scene::open_note_activity(id);
    // `NSUserActivity` est conforme à `NSItemProviderWriting` (UIKit), conformité absente des
    // liaisons objc2 : envoi direct du message.
    let _: () = unsafe { msg_send![&*provider, registerObject: &*activity, visibility: NSItemProviderRepresentationVisibility::All] };
    super::share::register_note_file(&provider, id);
    let item = UIDragItem::initWithItemProvider(UIDragItem::alloc(mtm), &provider);
    let local: Retained<AnyObject> = Retained::into_super(Retained::into_super(ns(id)));
    unsafe { item.setLocalObject(Some(&local)) };
    item
}

fn note_menu(weak: &Weak<NotesController>, card: &CardRecord, mtm: MainThreadMarker) -> Retained<UIMenu> {
    let Some(vc) = weak.load() else { return menu("", vec![], mtm) };
    let id = card.id.clone();
    if vc.in_trash() {
        let (i1, i2, w2) = (id.clone(), id.clone(), weak.clone());
        let restore = action(tk("ios-library-recuperer"), Some("arrow.uturn.backward"), mtm, move || {
            state::dispatch(Command::Restore { ids: vec![i1.clone()] });
        });
        let purge = destructive(action(tk("ios-library-supprimer-definitivement-2"), Some("trash.slash"), mtm, move || {
            let Some(vc) = w2.load() else { return };
            let id = i2.clone();
            confirm(&vc, tk("ios-library-supprimer-definitivement"), tk("ios-library-cette-action-est-irreversible"), tk("ios-common-supprimer"), move || {
                state::dispatch(Command::Purge { ids: vec![id.clone()] });
            });
        }));
        return menu("", vec![Retained::into_super(restore), Retained::into_super(purge)], mtm);
    }
    let mut open_group: Vec<Retained<UIMenuElement>> = Vec::new();
    {
        let (w, i) = (weak.clone(), id.clone());
        open_group.push(Retained::into_super(action(tk("ios-library-ouvrir"), Some("doc.text"), mtm, move || {
            if let Some(nav) = w.load().and_then(|v| v.navigationController()) {
                open_note_in(&nav, &i);
            }
        })));
        let i = id.clone();
        open_group.push(Retained::into_super(action(tk("ios-common-ouvrir-nouvelle-fenetre"), Some("macwindow.badge.plus"), mtm, move || crate::app::scene::open_in_new_window(&i, mtm))));
    }
    let mut edit_group: Vec<Retained<UIMenuElement>> = Vec::new();
    {
        let (w, i, t) = (weak.clone(), id.clone(), card.title.clone());
        edit_group.push(Retained::into_super(action(tk("ios-common-renommer-2"), Some("pencil"), mtm, move || {
            let Some(vc) = w.load() else { return };
            let id = i.clone();
            prompt(&vc, tk("ios-library-renommer-note"), &t, tk("ios-common-renommer"), move |title| {
                state::dispatch(Command::RenameNote { id: id.clone(), title });
            });
        })));
        let i = id.clone();
        let wd = Weak::from_retained(&vc.retain());
        edit_group.push(Retained::into_super(action(tk("ios-common-dupliquer"), Some("plus.square.on.square"), mtm, move || {
            if let Some(v) = wd.load() {
                if !may_create(&v, 1) {
                    return;
                }
            }
            // Note synchronisée : copie faite par le serveur, elle arrive par la bibliothèque.
            match state::dispatch(Command::Duplicate { ids: vec![i.clone()] }) {
                Reply::Ok => state::broadcast(&crate::app::state::Change::Toast(dowze_note_ios_core::l10n::t("library-duplicate-remote"))),
                Reply::Error { message } => state::broadcast(&crate::app::state::Change::Toast(message)),
                _ => {}
            }
            crate::services::pump_net();
        })));
        let i = id.clone();
        edit_group.push(Retained::into_super(checked(
            action(if card.favorite { tk("ios-library-retirer-favorites") } else { tk("ios-library-ajouter-aux-favorites") }, Some(if card.favorite { "star.slash" } else { "star" }), mtm, move || {
                state::dispatch(Command::ToggleFavorite { ids: vec![i.clone()] });
            }),
            false,
        )));
        // Déplacer vers… : sous-menu des dossiers.
        let mut dest: Vec<Retained<UIMenuElement>> = Vec::new();
        let i = id.clone();
        dest.push(Retained::into_super(action(tk("ios-library-non-classees"), Some("tray"), mtm, move || {
            state::dispatch(Command::MoveNote { id: i.clone(), folder: None });
        })));
        for r in vc.ivars().rows.borrow().iter().filter(|r| is_folder_row(r)) {
            let (i, f) = (id.clone(), r.id.clone());
            let title = format!("{}{}", "  ".repeat(r.depth as usize), r.title);
            dest.push(Retained::into_super(action(&title, Some("folder"), mtm, move || {
                state::dispatch(Command::MoveNote { id: i.clone(), folder: Some(f.clone()) });
            })));
        }
        edit_group.push(Retained::into_super(menu(tk("ios-library-deplacer-vers"), dest, mtm)));
    }
    let mut share_group: Vec<Retained<UIMenuElement>> = Vec::new();
    for (label, fmt, sym) in [(tk("ios-library-partager-pdf"), crate::files::ExportFormat::Pdf, "doc.richtext"), (tk("ios-library-partager-ntb"), crate::files::ExportFormat::Ntb, "square.and.arrow.up")] {
        let (w, i) = (weak.clone(), id.clone());
        share_group.push(Retained::into_super(action(label, Some(sym), mtm, move || {
            if let Some(vc) = w.load() {
                super::share::share_note(&vc, &i, fmt, None);
            }
        })));
    }
    let i = id.clone();
    let trash = destructive(action(tk("ios-library-mettre-corbeille"), Some("trash"), mtm, move || {
        state::dispatch(Command::TrashNote { id: i.clone() });
    }));
    menu(
        "",
        vec![Retained::into_super(inline_menu(open_group, mtm)), Retained::into_super(inline_menu(edit_group, mtm)), Retained::into_super(inline_menu(share_group, mtm)), Retained::into_super(trash)],
        mtm,
    )
}

impl NotesController {
    pub fn new(mtm: MainThreadMarker, compact: bool) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(NotesIvars {
            compact,
            cv: OnceCell::new(),
            cards: RefCell::new(Vec::new()),
            rows: RefCell::new(Vec::new()),
            grid: Rc::new(Cell::new(true)),
            title: RefCell::new(String::new()),
            search: OnceCell::new(),
            snippets: RefCell::new(std::collections::HashMap::new()),
        });
        unsafe { msg_send![super(this), init] }
    }

    fn card(&self, path: &NSIndexPath) -> Option<CardRecord> {
        self.ivars().cards.borrow().get(path.item().max(0) as usize).cloned()
    }

    fn in_trash(&self) -> bool {
        state::with(|a| a.core.lib.collection == nb_app::library::Collection::Trash).unwrap_or(false)
    }

    fn make_layout(&self) -> Retained<UICollectionViewCompositionalLayout> {
        let mtm = self.mtm();
        let grid = self.ivars().grid.clone();
        let weak = Weak::from_retained(&self.retain());
        let provider = RcBlock::new(move |_section: NSInteger, envp: NonNull<ProtocolObject<dyn NSCollectionLayoutEnvironment>>| -> *mut NSCollectionLayoutSection {
            let envr = unsafe { envp.as_ref() };
            let width = envr.container().effectiveContentSize().width;
            let traits = envr.traitCollection();
            let compact = unsafe { traits.horizontalSizeClass() } == objc2_ui_kit::UIUserInterfaceSizeClass::Compact;
            let env = Env { size: Size::new(width, 800.0), h_class: if compact { layout::SizeClass::Compact } else { layout::SizeClass::Regular }, text_scale: theme::text_scale(), ..Env::default() };
            if grid.get() {
                let m = layout::notes_grid(width, &env, NotesPresentation::Grid);
                let item_size = NSCollectionLayoutSize::sizeWithWidthDimension_heightDimension(&NSCollectionLayoutDimension::fractionalWidthDimension(1.0 / m.columns as f64, mtm), &NSCollectionLayoutDimension::fractionalHeightDimension(1.0, mtm));
                let item = NSCollectionLayoutItem::itemWithLayoutSize(&item_size);
                let group_size = NSCollectionLayoutSize::sizeWithWidthDimension_heightDimension(&NSCollectionLayoutDimension::fractionalWidthDimension(1.0, mtm), &NSCollectionLayoutDimension::estimatedDimension(m.item.h, mtm));
                let group = NSCollectionLayoutGroup::horizontalGroupWithLayoutSize_repeatingSubitem_count(&group_size, &item, m.columns as NSInteger);
                group.setInterItemSpacing(Some(&NSCollectionLayoutSpacing::fixedSpacing(m.spacing, mtm)));
                let section = NSCollectionLayoutSection::sectionWithGroup(&group);
                section.setInterGroupSpacing(m.spacing + 8.0);
                section.setContentInsets(NSDirectionalEdgeInsets { top: m.insets.top, leading: m.insets.left, bottom: m.insets.bottom, trailing: m.insets.right });
                Retained::autorelease_return(section)
            } else {
                let cfg = UICollectionLayoutListConfiguration::initWithAppearance(UICollectionLayoutListConfiguration::alloc(mtm), UICollectionLayoutListAppearance::InsetGrouped);
                let w1 = weak.clone();
                let trailing = RcBlock::new(move |p: NonNull<NSIndexPath>| -> *mut UISwipeActionsConfiguration { swipe_for(&w1, unsafe { p.as_ref() }, true) });
                let w2 = weak.clone();
                let leading = RcBlock::new(move |p: NonNull<NSIndexPath>| -> *mut UISwipeActionsConfiguration { swipe_for(&w2, unsafe { p.as_ref() }, false) });
                unsafe {
                    cfg.setTrailingSwipeActionsConfigurationProvider(RcBlock::as_ptr(&trailing));
                    cfg.setLeadingSwipeActionsConfigurationProvider(RcBlock::as_ptr(&leading));
                }
                Retained::autorelease_return(NSCollectionLayoutSection::sectionWithListConfiguration_layoutEnvironment(&cfg, envr))
            }
        });
        unsafe { UICollectionViewCompositionalLayout::initWithSectionProvider(UICollectionViewCompositionalLayout::alloc(mtm), RcBlock::as_ptr(&provider)) }
    }

    fn setup(&self) {
        let mtm = self.mtm();
        let view = self.view().expect("vue");
        view.setBackgroundColor(Some(&theme::color(Token::Background)));
        let cv = UICollectionView::initWithFrame_collectionViewLayout(UICollectionView::alloc(mtm), view.bounds(), &self.make_layout());
        cv.setAutoresizingMask(UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight);
        cv.setBackgroundColor(Some(&theme::color(Token::Background)));
        unsafe {
            cv.registerClass_forCellWithReuseIdentifier(Some(NoteCell::class()), &ns("grid"));
            cv.registerClass_forCellWithReuseIdentifier(Some(UICollectionViewListCell::class()), &ns("list"));
        }
        cv.setDataSource(Some(ProtocolObject::from_ref(self)));
        unsafe { cv.setDelegate(Some(ProtocolObject::from_ref(self))) };
        cv.setDragDelegate(Some(ProtocolObject::from_ref(self)));
        cv.setDropDelegate(Some(ProtocolObject::from_ref(self)));
        // Glisser aussi sur iPhone.
        cv.setDragInteractionEnabled(true);
        view.addSubview(&cv);
        let _ = self.ivars().cv.set(cv);

        // Recherche.
        let sc = UISearchController::initWithSearchResultsController(UISearchController::alloc(mtm), None);
        sc.setSearchResultsUpdater(Some(ProtocolObject::from_ref(self)));
        sc.setObscuresBackgroundDuringPresentation(false);
        sc.searchBar().setPlaceholder(Some(&ns(tk("ios-library-rechercher-notes"))));
        sc.searchBar().setDelegate(Some(ProtocolObject::from_ref(self)));
        let nav = self.navigationItem();
        nav.setSearchController(Some(&sc));
        nav.setHidesSearchBarWhenScrolling(false);
        let _ = self.ivars().search.set(sc);
        self.update_bar_items();
    }

    fn update_bar_items(&self) {
        let mtm = self.mtm();
        let weak = Weak::from_retained(&self.retain());
        // « + » : nouvelle note (appui) ; appui long : importer, enregistrer un cours.
        let w = weak.clone();
        let new_note = action(tk("ios-library-nouvelle-note"), Some("square.and.pencil"), mtm, move || {
            if let Some(nav) = w.load().and_then(|v| v.navigationController()) {
                create_and_open(&nav);
            }
        });
        let w = weak.clone();
        let import = action(tk("ios-library-importer"), Some("square.and.arrow.down"), mtm, move || {
            if let Some(vc) = w.load() {
                super::share::present_import_picker(&vc);
            }
        });
        let w = weak.clone();
        let record = action("Enregistrer un cours", Some("mic"), mtm, move || {
            if let Some(nav) = w.load().and_then(|v| v.navigationController()) {
                if !may_create(&nav, 1) {
                    return;
                }
                if let Reply::Created { id } = state::dispatch(Command::CreateNote) {
                    open_note_in(&nav, &id);
                    if let Some(ed) = nav.topViewController().and_then(|t| t.downcast::<super::editor::EditorController>().ok()) {
                        ed.toggle_recording();
                    }
                }
            }
        });
        let w = weak.clone();
        let cal = action(tk("ios-common-calendrier"), Some("calendar"), mtm, move || {
            if let Some(vc) = w.load() {
                super::features::present_sheet(&vc, &super::calendar_ui::calendar_panel(vc.mtm()));
            }
        });
        let w = weak.clone();
        let chat = action(tk("ios-library-discuter-mes-notes"), Some("bubble.left.and.bubble.right"), mtm, move || {
            if let Some(vc) = w.load() {
                super::learn_ui::open_learn(&vc, None);
            }
        });
        let add_menu = menu("", vec![Retained::into_super(import), Retained::into_super(record), Retained::into_super(inline_menu(vec![Retained::into_super(cal), Retained::into_super(chat)], mtm))], mtm);
        let add = UIBarButtonItem::initWithPrimaryAction_menu(UIBarButtonItem::alloc(mtm), Some(&new_note), Some(&add_menu));
        add.setImage(util::symbol("square.and.pencil").as_deref());
        util::ax_label(&add, tk("ios-library-nouvelle-note"));

        // Présentation et tri.
        let grid = self.ivars().grid.get();
        let w = weak.clone();
        let as_grid = checked(
            action(tk("ios-library-grille"), Some("square.grid.2x2"), mtm, move || {
                if let Some(v) = w.load() {
                    v.set_grid(true);
                }
            }),
            grid,
        );
        let w = weak.clone();
        let as_list = checked(
            action(tk("ios-library-liste"), Some("list.bullet"), mtm, move || {
                if let Some(v) = w.load() {
                    v.set_grid(false);
                }
            }),
            !grid,
        );
        let mut sorts: Vec<Retained<UIMenuElement>> = Vec::new();
        let current = state::with(|a| a.core.lib.prefs.sort_by).unwrap_or_default();
        for (label, by) in [(tk("ios-library-date-creation"), nb_app::prefs::SortBy::Created), (tk("ios-library-date-modification"), nb_app::prefs::SortBy::Modified), (tk("ios-library-titre"), nb_app::prefs::SortBy::Name)] {
            let w = weak.clone();
            sorts.push(Retained::into_super(checked(
                action(label, None, mtm, move || {
                    let (code, asc) = match by {
                        nb_app::prefs::SortBy::Name => (0, true),
                        nb_app::prefs::SortBy::Modified => (1, false),
                        nb_app::prefs::SortBy::Created => (2, false),
                    };
                    state::dispatch(Command::SetSort { by: code, ascending: asc });
                    if let Some(v) = w.load() {
                        v.update_bar_items();
                    }
                }),
                current == by,
            )));
        }
        let mut view_items: Vec<Retained<UIMenuElement>> = vec![Retained::into_super(inline_menu(vec![Retained::into_super(as_grid), Retained::into_super(as_list)], mtm)), Retained::into_super(menu(tk("ios-library-trier-par"), sorts, mtm))];
        if self.in_trash() {
            let w = weak.clone();
            view_items.push(Retained::into_super(destructive(action(tk("ios-library-vider-corbeille-2"), Some("trash.slash"), mtm, move || {
                if let Some(v) = w.load() {
                    confirm(&v, tk("ios-library-vider-corbeille"), tk("ios-library-notes-seront-supprimees-definitivement"), tk("ios-library-vider"), || {
                        state::dispatch(Command::EmptyTrash);
                    });
                }
            }))));
        }
        let view_menu = menu("", view_items, mtm);
        let view_item = UIBarButtonItem::initWithImage_menu(UIBarButtonItem::alloc(mtm), util::symbol("ellipsis.circle").as_deref(), Some(&view_menu));
        util::ax_label(&view_item, tk("ios-library-presentation-tri"));
        let nav = self.navigationItem();
        nav.setRightBarButtonItems(Some(&NSArray::from_retained_slice(&[add, view_item])));

        // iPhone : menu « Dossiers » (la barre latérale n'est pas visible).
        if self.ivars().compact {
            let mut items: Vec<Retained<UIMenuElement>> = COLLECTIONS
                .iter()
                .map(|(id, title, sym)| {
                    let id = id.to_string();
                    Retained::into_super(action(tk(title), Some(sym), mtm, move || {
                        state::dispatch(Command::SelectCollection { id: id.clone() });
                    }))
                })
                .collect();
            if let Some(r) = self.ivars().rows.borrow().iter().find(|r| r.id == SHARED_ID) {
                items.insert(items.len().saturating_sub(1), Retained::into_super(action(&r.title, Some("person.2"), mtm, || {
                    state::dispatch(Command::SelectCollection { id: SHARED_ID.into() });
                })));
            }
            for r in self.ivars().rows.borrow().iter().filter(|r| is_folder_row(r)) {
                let id = r.id.clone();
                items.push(Retained::into_super(action(&format!("{}{}", "  ".repeat(r.depth as usize), r.title), Some("folder"), mtm, move || {
                    state::dispatch(Command::SelectCollection { id: id.clone() });
                })));
            }
            let w = weak.clone();
            items.push(Retained::into_super(action(tk("ios-common-reglages"), Some("gearshape"), mtm, move || {
                if let Some(v) = w.load() {
                    present_settings(&v);
                }
            })));
            let folders = UIBarButtonItem::initWithImage_menu(UIBarButtonItem::alloc(mtm), util::symbol("sidebar.left").as_deref(), Some(&menu(tk("ios-library-dossiers"), items, mtm)));
            util::ax_label(&folders, tk("ios-library-dossiers"));
            nav.setLeftBarButtonItem(Some(&folders));
        }
    }

    fn set_grid(&self, grid: bool) {
        self.ivars().grid.set(grid);
        state::dispatch(Command::SetView { grid });
        if let Some(cv) = self.ivars().cv.get() {
            cv.setCollectionViewLayout_animated(&self.make_layout(), false);
            cv.reloadData();
        }
        self.update_bar_items();
    }

    /// Nouvelle vue de la bibliothèque.
    pub fn reload(&self, rec: &LibraryRecord) {
        let rows_changed = *self.ivars().rows.borrow() != rec.rows;
        *self.ivars().rows.borrow_mut() = rec.rows.clone();
        if *self.ivars().title.borrow() != rec.title {
            *self.ivars().title.borrow_mut() = rec.title.clone();
            self.setTitle(Some(&ns(&rec.title)));
        }
        let grid_changed = self.ivars().grid.get() != rec.grid;
        self.ivars().grid.set(rec.grid);
        // Extraits de la recherche (texte, PDF, écriture, transcription) : premier par note.
        let snippets: std::collections::HashMap<String, String> = if rec.notes.is_empty() {
            Default::default()
        } else {
            state::with(|a| a.core.lib.view().notes.iter().filter_map(|n| n.snippets.first().map(|s| (n.id.clone(), s.text.clone()))).collect()).unwrap_or_default()
        };
        let snippets_changed = *self.ivars().snippets.borrow() != snippets;
        *self.ivars().snippets.borrow_mut() = snippets;
        let cards_changed = *self.ivars().cards.borrow() != rec.notes || snippets_changed;
        *self.ivars().cards.borrow_mut() = rec.notes.clone();
        if let Some(cv) = self.ivars().cv.get() {
            if grid_changed {
                cv.setCollectionViewLayout_animated(&self.make_layout(), false);
            }
            if cards_changed || grid_changed {
                cv.reloadData();
            }
            // État vide (spec 04 §6).
            if rec.notes.is_empty() && !rec.empty_message.is_empty() {
                let l = util::label(&rec.empty_message, unsafe { objc2_ui_kit::UIFontTextStyleBody }, self.mtm());
                l.setTextAlignment(objc2_ui_kit::NSTextAlignment::Center);
                l.setNumberOfLines(0);
                unsafe { l.setTextColor(Some(&theme::color(Token::TextDim))) };
                cv.setBackgroundView(Some(&l));
            } else {
                cv.setBackgroundView(None);
            }
        }
        if rows_changed || grid_changed {
            self.update_bar_items();
        }
    }
}

/// Actions de balayage (liste) : corbeille à droite, favori à gauche.
fn swipe_for(weak: &Weak<NotesController>, path: &NSIndexPath, trailing: bool) -> *mut UISwipeActionsConfiguration {
    let Some(vc) = weak.load() else { return std::ptr::null_mut() };
    let Some(card) = vc.card(path) else { return std::ptr::null_mut() };
    let mtm = vc.mtm();
    let id = card.id.clone();
    let act = if trailing {
        let h = RcBlock::new(move |_a: NonNull<UIContextualAction>, _v: NonNull<UIView>, done: NonNull<block2::DynBlock<dyn Fn(Bool)>>| {
            state::dispatch(Command::TrashNote { id: id.clone() });
            unsafe { done.as_ref().call((Bool::YES,)) };
        });
        let a = unsafe { UIContextualAction::contextualActionWithStyle_title_handler(UIContextualActionStyle::Destructive, Some(&ns(tk("ios-library-corbeille"))), RcBlock::as_ptr(&h) as _, mtm) };
        a.setImage(util::symbol("trash").as_deref());
        a
    } else {
        let h = RcBlock::new(move |_a: NonNull<UIContextualAction>, _v: NonNull<UIView>, done: NonNull<block2::DynBlock<dyn Fn(Bool)>>| {
            state::dispatch(Command::ToggleFavorite { ids: vec![id.clone()] });
            unsafe { done.as_ref().call((Bool::YES,)) };
        });
        let a = unsafe { UIContextualAction::contextualActionWithStyle_title_handler(UIContextualActionStyle::Normal, Some(&ns(if card.favorite { tk("ios-common-retirer") } else { tk("ios-library-favorite") })), RcBlock::as_ptr(&h) as _, mtm) };
        a.setImage(util::symbol(if card.favorite { "star.slash" } else { "star" }).as_deref());
        a.setBackgroundColor(Some(&theme::color(Token::Accent)));
        a
    };
    let arr = NSArray::from_retained_slice(&[act]);
    Retained::autorelease_return(UISwipeActionsConfiguration::configurationWithActions(&arr, mtm))
}
