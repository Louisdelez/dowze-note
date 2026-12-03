//! Gestionnaire de pages (spec 23) : grille des pages, réorganisation par glisser-déposer,
//! menu contextuel (dupliquer, signet, supprimer), ajout, aller à la page.

use dowze_note_ios_core::l10n::tk;
use std::cell::{OnceCell, RefCell};
use std::ptr::NonNull;

use block2::RcBlock;
use dowze_note_ios_core::layout;
use dowze_note_ios_core::shortcuts::{Action, Context};
use dowze_note_ios_core::Size;
use objc2::Message;
use objc2::rc::{Retained, Weak};
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::CGPoint;
use objc2_ui_kit::NSDirectionalEdgeInsets;
use objc2_foundation::{NSArray, NSIndexPath, NSInteger, NSItemProvider, NSNumber};
use objc2_ui_kit::{
    NSCollectionLayoutDimension, NSCollectionLayoutEnvironment, NSCollectionLayoutGroup, NSCollectionLayoutItem, NSCollectionLayoutSection, NSCollectionLayoutSize, NSCollectionLayoutSpacing, NSIndexPathUIKitAdditions,
    UIBarButtonItem, UIBarButtonSystemItem, UICollectionView, UICollectionViewCell, UICollectionViewCompositionalLayout, UICollectionViewDataSource, UICollectionViewDelegate, UICollectionViewDragDelegate,
    UICollectionViewDropCoordinator, UICollectionViewDropDelegate, UICollectionViewDropIntent, UICollectionViewDropProposal, UICollectionViewDropItem, UICollectionViewListCell, NSCollectionLayoutContainer, UIContextMenuConfiguration, UIDragItem, UIDragSession,
    UIDropOperation, UIDropSession, UIKeyCommand, UIListContentConfiguration, UIMenu, UIMenuElement, UIResponder, UIScrollViewDelegate, UIViewAutoresizing, UIViewController,
};

use super::theme;
use super::util::{self, action, destructive, menu, ns};
use crate::app::state;
use nb_app::commands::EditCommand;

#[derive(Clone, Debug, PartialEq)]
struct PageRow {
    index: usize,
    bookmarked: bool,
}

pub struct SorterIvars {
    handle: u64,
    /// Canevas de l'éditeur : vignettes rendues hors écran (non bloquant).
    canvas: Option<Weak<crate::canvas::view::CanvasView>>,
    cv: OnceCell<Retained<UICollectionView>>,
    pages: RefCell<Vec<PageRow>>,
}

define_class!(
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNotePageSorterController"]
    #[ivars = SorterIvars]
    pub struct PageSorterController;

    impl PageSorterController {
        #[unsafe(method(viewDidLoad))]
        fn view_did_load(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidLoad] };
            self.setup();
        }

        #[unsafe(method_id(keyCommands))]
        fn key_commands(&self) -> Option<Retained<NSArray<UIKeyCommand>>> {
            Some(super::keys::key_commands(Context::PageSorter, self.mtm()))
        }

        #[unsafe(method(dowzeNoteKeyCommand:))]
        fn key_command(&self, cmd: &UIKeyCommand) {
            if super::keys::action_of(cmd) == Some(Action::Escape) {
                self.dismissViewControllerAnimated_completion(true, None);
            }
        }
    }

    unsafe impl NSObjectProtocol for PageSorterController {}

    unsafe impl UICollectionViewDataSource for PageSorterController {
        #[unsafe(method(collectionView:numberOfItemsInSection:))]
        fn items(&self, _cv: &UICollectionView, _s: NSInteger) -> NSInteger {
            self.ivars().pages.borrow().len() as NSInteger
        }

        #[unsafe(method_id(collectionView:cellForItemAtIndexPath:))]
        fn cell(&self, cv: &UICollectionView, path: &NSIndexPath) -> Retained<UICollectionViewCell> {
            let cell = cv.dequeueReusableCellWithReuseIdentifier_forIndexPath(&ns("page"), path);
            if let (Some(p), Some(list)) = (self.ivars().pages.borrow().get(path.item() as usize).cloned(), cell.downcast_ref::<UICollectionViewListCell>()) {
                let cfg = UIListContentConfiguration::cellConfiguration(self.mtm());
                cfg.setText(Some(&ns(&dowze_note_ios_core::l10n::t_args("ios-pages-page", &[("n", (p.index + 1).into())]))));
                let thumb = self.ivars().canvas.as_ref().and_then(|w| w.load()).and_then(|c| c.page_thumbnail(p.index)).and_then(|png| util::image_png(&png));
                match thumb {
                    Some(img) => {
                        cfg.setImage(Some(&img));
                        let ip = cfg.imageProperties();
                        ip.setMaximumSize(objc2_core_foundation::CGSize::new(240.0, 240.0));
                        ip.setCornerRadius(6.0);
                        if p.bookmarked {
                            cfg.setSecondaryText(Some(&ns(tk("ios-pages-signet-2"))));
                        }
                    }
                    None => cfg.setImage(util::symbol(if p.bookmarked { "bookmark.fill" } else { "doc" }).as_deref()),
                }
                list.setContentConfiguration(Some(ProtocolObject::from_ref(&*cfg)));
                util::a11y(list, &format!("{}{}", dowze_note_ios_core::l10n::t_args("ios-pages-page", &[("n", (p.index + 1).into())]), if p.bookmarked { tk("ios-pages-signet") } else { "" }), Some(tk("ios-pages-touchez-deux-fois-y-aller")), None);
            }
            cell
        }
    }

    unsafe impl UIScrollViewDelegate for PageSorterController {}

    unsafe impl UICollectionViewDelegate for PageSorterController {
        #[unsafe(method(collectionView:didSelectItemAtIndexPath:))]
        fn did_select(&self, _cv: &UICollectionView, path: &NSIndexPath) {
            let h = self.ivars().handle;
            let i = path.item() as usize;
            state::edit(h, EditCommand::GoToPage { index: i as u32 });
            self.dismissViewControllerAnimated_completion(true, None);
        }

        #[unsafe(method_id(collectionView:contextMenuConfigurationForItemsAtIndexPaths:point:))]
        fn context_menu(&self, _cv: &UICollectionView, paths: &NSArray<NSIndexPath>, _p: CGPoint) -> Option<Retained<UIContextMenuConfiguration>> {
            let i = paths.firstObject().map(|p| p.item() as usize);
            let weak = Weak::from_retained(&self.retain());
            let mtm = self.mtm();
            i.map(|i| {
                let provider = RcBlock::new(move |_s: NonNull<NSArray<UIMenuElement>>| -> *mut UIMenu { Retained::autorelease_return(page_menu(&weak, i, mtm)) });
                unsafe { UIContextMenuConfiguration::configurationWithIdentifier_previewProvider_actionProvider(None, std::ptr::null_mut(), RcBlock::as_ptr(&provider), mtm) }
            })
        }
    }

    unsafe impl UICollectionViewDragDelegate for PageSorterController {
        #[unsafe(method_id(collectionView:itemsForBeginningDragSession:atIndexPath:))]
        fn drag_items(&self, _cv: &UICollectionView, _s: &ProtocolObject<dyn UIDragSession>, path: &NSIndexPath) -> Retained<NSArray<UIDragItem>> {
            let item = UIDragItem::initWithItemProvider(UIDragItem::alloc(self.mtm()), &NSItemProvider::new());
            let n: Retained<AnyObject> = Retained::into_super(Retained::into_super(Retained::into_super(NSNumber::new_isize(path.item()))));
            unsafe { item.setLocalObject(Some(&n)) };
            NSArray::from_retained_slice(&[item])
        }
    }

    unsafe impl UICollectionViewDropDelegate for PageSorterController {
        #[unsafe(method_id(collectionView:dropSessionDidUpdate:withDestinationIndexPath:))]
        fn drop_update(&self, _cv: &UICollectionView, session: &ProtocolObject<dyn UIDropSession>, _d: Option<&NSIndexPath>) -> Retained<UICollectionViewDropProposal> {
            let op = if session.localDragSession().is_some() { UIDropOperation::Move } else { UIDropOperation::Forbidden };
            UICollectionViewDropProposal::initWithDropOperation_intent(UICollectionViewDropProposal::alloc(self.mtm()), op, UICollectionViewDropIntent::InsertAtDestinationIndexPath)
        }

        #[unsafe(method(collectionView:performDropWithCoordinator:))]
        fn perform_drop(&self, _cv: &UICollectionView, coord: &ProtocolObject<dyn UICollectionViewDropCoordinator>) {
            let Some(to) = coord.destinationIndexPath().map(|d| d.item() as usize) else { return };
            let h = self.ivars().handle;
            for it in coord.items().iter() {
                let from = it.dragItem().localObject().and_then(|o| o.downcast_ref::<NSNumber>().map(|n| n.as_usize()));
                if let Some(from) = from {
                    state::edit(h, EditCommand::MovePage { from: from as u32, to: to as u32 });
                }
            }
            self.reload();
        }
    }
);

fn page_menu(weak: &Weak<PageSorterController>, i: usize, mtm: MainThreadMarker) -> Retained<UIMenu> {
    let Some(vc) = weak.load() else { return menu("", vec![], mtm) };
    let h = vc.ivars().handle;
    let (w1, w2, w3) = (weak.clone(), weak.clone(), weak.clone());
    let after = move |w: &Weak<PageSorterController>| {
        state::notify_editor(h);
        if let Some(v) = w.load() {
            v.reload();
        }
    };
    let (a1, a2, a3) = (after, after, after);
    menu(
        "",
        vec![
            Retained::into_super(action(tk("ios-common-dupliquer"), Some("plus.square.on.square"), mtm, move || {
                state::edit(h, EditCommand::DuplicatePage { index: i as u32 });
                a1(&w1);
            })),
            Retained::into_super(action(tk("ios-pages-signet-2"), Some("bookmark"), mtm, move || {
                state::edit(h, EditCommand::ToggleBookmark { index: i as u32 });
                a2(&w2);
            })),
            Retained::into_super(action(tk("ios-pages-pivoter-droite"), Some("rotate.right"), mtm, {
                let w = weak.clone();
                move || {
                    state::edit(h, EditCommand::RotatePage { index: i as u32, clockwise: true });
                    state::notify_editor(h);
                    if let Some(v) = w.load() {
                        v.reload();
                    }
                }
            })),
            Retained::into_super(action(tk("ios-pages-pivoter-gauche"), Some("rotate.left"), mtm, {
                let w = weak.clone();
                move || {
                    state::edit(h, EditCommand::RotatePage { index: i as u32, clockwise: false });
                    state::notify_editor(h);
                    if let Some(v) = w.load() {
                        v.reload();
                    }
                }
            })),
            Retained::into_super(destructive(action(tk("ios-pages-supprimer-page"), Some("trash"), mtm, move || {
                state::edit(h, EditCommand::DeletePage { index: i as u32 });
                a3(&w3);
            }))),
        ],
        mtm,
    )
}

impl PageSorterController {
    pub fn new(mtm: MainThreadMarker, handle: u64, canvas: Option<Weak<crate::canvas::view::CanvasView>>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(SorterIvars { handle, canvas, cv: OnceCell::new(), pages: RefCell::new(Vec::new()) });
        unsafe { msg_send![super(this), init] }
    }

    fn setup(&self) {
        let mtm = self.mtm();
        self.setTitle(Some(&ns(tk("ios-pages-pages"))));
        let view = self.view().expect("vue");
        view.setBackgroundColor(Some(&theme::color(dowze_note_ios_core::theme::Token::Background)));
        let provider = RcBlock::new(move |_s: NSInteger, envp: NonNull<ProtocolObject<dyn NSCollectionLayoutEnvironment>>| -> *mut NSCollectionLayoutSection {
            let envr = unsafe { envp.as_ref() };
            let w = envr.container().effectiveContentSize().width;
            let env = layout::Env { size: Size::new(w, 800.0), text_scale: theme::text_scale(), ..Default::default() };
            let m = layout::page_sorter_grid(w, &env);
            let item = NSCollectionLayoutItem::itemWithLayoutSize(&NSCollectionLayoutSize::sizeWithWidthDimension_heightDimension(&NSCollectionLayoutDimension::fractionalWidthDimension(1.0 / m.columns as f64, mtm), &NSCollectionLayoutDimension::fractionalHeightDimension(1.0, mtm)));
            let gsize = NSCollectionLayoutSize::sizeWithWidthDimension_heightDimension(&NSCollectionLayoutDimension::fractionalWidthDimension(1.0, mtm), &NSCollectionLayoutDimension::absoluteDimension(m.item.h, mtm));
            let group = NSCollectionLayoutGroup::horizontalGroupWithLayoutSize_repeatingSubitem_count(&gsize, &item, m.columns as NSInteger);
            group.setInterItemSpacing(Some(&NSCollectionLayoutSpacing::fixedSpacing(m.spacing, mtm)));
            let s = NSCollectionLayoutSection::sectionWithGroup(&group);
            s.setInterGroupSpacing(m.spacing);
            s.setContentInsets(NSDirectionalEdgeInsets { top: m.insets.top, leading: m.insets.left, bottom: m.insets.bottom, trailing: m.insets.right });
            Retained::autorelease_return(s)
        });
        let layout = unsafe { UICollectionViewCompositionalLayout::initWithSectionProvider(UICollectionViewCompositionalLayout::alloc(mtm), RcBlock::as_ptr(&provider)) };
        let cv = UICollectionView::initWithFrame_collectionViewLayout(UICollectionView::alloc(mtm), view.bounds(), &layout);
        cv.setAutoresizingMask(UIViewAutoresizing::FlexibleWidth | UIViewAutoresizing::FlexibleHeight);
        unsafe { cv.registerClass_forCellWithReuseIdentifier(Some(UICollectionViewListCell::class()), &ns("page")) };
        cv.setDataSource(Some(ProtocolObject::from_ref(self)));
        unsafe { cv.setDelegate(Some(ProtocolObject::from_ref(self))) };
        cv.setDragDelegate(Some(ProtocolObject::from_ref(self)));
        cv.setDropDelegate(Some(ProtocolObject::from_ref(self)));
        cv.setDragInteractionEnabled(true);
        view.addSubview(&cv);
        let _ = self.ivars().cv.set(cv);

        let h = self.ivars().handle;
        let weak = Weak::from_retained(&self.retain());
        let add = UIBarButtonItem::initWithPrimaryAction(UIBarButtonItem::alloc(mtm), Some(&action(tk("ios-common-ajouter-page"), Some("plus"), mtm, move || {
            state::edit(h, EditCommand::AddPage { after: None });
            if let Some(v) = weak.load() {
                v.reload();
            }
        })));
        add.setImage(util::symbol("plus").as_deref());
        let weak = Weak::from_retained(&self.retain());
        let done = unsafe { UIBarButtonItem::initWithBarButtonSystemItem_target_action(UIBarButtonItem::alloc(mtm), UIBarButtonSystemItem::Done, None, None) };
        done.setPrimaryAction(Some(&action(tk("ios-common-ok"), None, mtm, move || {
            if let Some(v) = weak.load() {
                v.dismissViewControllerAnimated_completion(true, None);
            }
        })));
        let nav = self.navigationItem();
        nav.setRightBarButtonItem(Some(&done));
        nav.setLeftBarButtonItem(Some(&add));
        self.reload();
    }

    fn reload(&self) {
        let h = self.ivars().handle;
        let pages = state::with(|a| a.core.editors.get(&h).map(|e| e.pages.iter().map(|p| PageRow { index: p.index, bookmarked: p.bookmarked }).collect::<Vec<_>>())).flatten().unwrap_or_default();
        *self.ivars().pages.borrow_mut() = pages;
        if let Some(cv) = self.ivars().cv.get() {
            cv.reloadData();
        }
        // Vignettes (re)demandées au canevas ; la grille se recharge quand elles sont prêtes.
        if let Some(c) = self.ivars().canvas.as_ref().and_then(|w| w.load()) {
            let weak = Weak::from_retained(&self.retain());
            c.request_page_thumbnails(move || {
                if let Some(cv) = weak.load().and_then(|v| v.ivars().cv.get().cloned()) {
                    cv.reloadData();
                }
            });
        }
    }
}
