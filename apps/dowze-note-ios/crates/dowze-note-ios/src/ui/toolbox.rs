//! Boîte à outils flottante (spec 11) : une barre de `UIButton` déplaçable (poignée,
//! `UIPanGestureRecognizer`) qui s'aimante aux bords ou reste flottante
//! (`dowze_note_ios_core::layout::snap_dock`), en bas sur iPhone. Toucher un outil inactif
//! l'active ; toucher l'outil actif ouvre son popover de style. Appui long : position.

use dowze_note_ios_core::l10n::tk;
use std::cell::{Cell, RefCell};

use dowze_note_ios_core::layout::{self, Env};
use dowze_note_ios_core::theme::Token;
use dowze_note_ios_core::{a11y as labels, Point, Rect};
use nb_app::api::EditorRecord;
use nb_app::toolbox::{Dock, ToolKind};
use objc2::Message;
use objc2::rc::{Retained, Weak};
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_ui_kit::{
    UIButton, UIButtonConfiguration, UIGestureRecognizerState, UILayoutConstraintAxis, UIMenuElement, UIPanGestureRecognizer, UIStackView, UIStackViewAlignment, UIStackViewDistribution, UIView,
};

use super::editor::EditorController;
use super::theme;
use super::util::{self, action, checked, menu, ActionTarget};
use crate::app::state;

/// Symbole SF d'un outil.
pub fn symbol_of(kind: ToolKind) -> &'static str {
    match kind {
        ToolKind::Pen => "pencil.tip",
        ToolKind::Pencil => "pencil",
        ToolKind::Highlighter => "highlighter",
        ToolKind::Calligraphy => "paintbrush.pointed",
        ToolKind::Eraser => "eraser",
        ToolKind::Lasso => "lasso",
        ToolKind::Shapes => "square.on.circle",
        ToolKind::Text => "textformat",
        ToolKind::Insert => "photo.on.rectangle",
        ToolKind::Hand => "hand.raised",
        ToolKind::ZoomView => "plus.magnifyingglass",
        ToolKind::Tape => "rectangle.dashed",
        ToolKind::Ruler => "ruler",
        ToolKind::Laser => "wand.and.rays",
        ToolKind::Comment => "text.bubble",
        ToolKind::Record => "mic",
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Slot {
    id: u32,
    kind: ToolKind,
    label: String,
    color: u32,
    active: bool,
}

/// Boîte à outils d'un éditeur.
pub struct Toolbox {
    pub view: Retained<UIView>,
    stack: Retained<UIStackView>,
    buttons: RefCell<Vec<(u32, Retained<UIButton>)>>,
    slots: RefCell<Vec<Slot>>,
    targets: RefCell<Vec<Retained<ActionTarget>>>,
    dock: Cell<Dock>,
    area: Cell<Rect>,
    env: Cell<Env>,
    owner: Weak<EditorController>,
    handle: u64,
}

impl Toolbox {
    pub fn new(mtm: MainThreadMarker, owner: &EditorController, handle: u64) -> Self {
        let view = UIView::new(mtm);
        view.setBackgroundColor(Some(&theme::color(Token::Surface)));
        let layer = view.layer();
        layer.setCornerRadius(14.0);
        layer.setShadowOpacity(0.18);
        layer.setShadowRadius(10.0);
        layer.setShadowOffset(CGSize::new(0.0, 3.0));
        let stack = UIStackView::new(mtm);
        stack.setAlignment(UIStackViewAlignment::Center);
        stack.setDistribution(UIStackViewDistribution::EqualSpacing);
        stack.setSpacing(layout::TOOL_GAP);
        stack.setTranslatesAutoresizingMaskIntoConstraints(false);
        view.addSubview(&stack);
        util::pin_edges(&stack, &view, 6.0);
        util::ax_label(&view, tk("ios-toolbox-boite-outils"));
        util::ax_group(&view);
        let dock = state::with(|a| a.core.editors.get(&handle).map(|e| e.toolbox.dock)).flatten().unwrap_or_default();
        let tb = Toolbox {
            view,
            stack,
            buttons: RefCell::new(Vec::new()),
            slots: RefCell::new(Vec::new()),
            targets: RefCell::new(Vec::new()),
            dock: Cell::new(dock),
            area: Cell::new(Rect::default()),
            env: Cell::new(Env::default()),
            owner: Weak::from_retained(&owner.retain()),
            handle,
        };
        tb.install_drag(mtm);
        tb
    }

    fn install_drag(&self, mtm: MainThreadMarker) {
        let owner = self.owner.clone();
        let target = ActionTarget::new(mtm, move |sender: &AnyObject| {
            let (Some(vc), Some(g)) = (owner.load(), sender.downcast_ref::<UIPanGestureRecognizer>()) else { return };
            vc.with_toolbox(|tb| tb.pan(g));
        });
        let pan = unsafe { UIPanGestureRecognizer::initWithTarget_action(UIPanGestureRecognizer::alloc(mtm), Some(&target), Some(ActionTarget::sel())) };
        // Seuls les doigts déplacent la boîte (le Pencil continue d'écrire autour).
        pan.setMaximumNumberOfTouches(1);
        self.view.addGestureRecognizer(&pan);
        self.targets.borrow_mut().push(target);
    }

    fn pan(&self, g: &UIPanGestureRecognizer) {
        let Some(parent) = self.view.superview() else { return };
        match g.state() {
            UIGestureRecognizerState::Changed => {
                let t = g.translationInView(Some(&parent));
                let c = self.view.center();
                self.view.setCenter(CGPoint::new(c.x + t.x, c.y + t.y));
                g.setTranslation_inView(CGPoint::new(0.0, 0.0), Some(&parent));
            }
            UIGestureRecognizerState::Ended | UIGestureRecognizerState::Cancelled => {
                let c = self.view.center();
                let v = g.velocityInView(Some(&parent));
                let f = self.view.frame();
                let dock = layout::snap_dock(self.area.get(), Point::new(c.x, c.y), Point::new(v.x, v.y), dowze_note_ios_core::Size::new(f.size.width, f.size.height), &self.env.get());
                self.set_dock(dock);
            }
            _ => {}
        }
    }

    /// Nouvel emplacement : appliqué, persisté avec la boîte (préférences de la bibliothèque).
    pub fn set_dock(&self, dock: Dock) {
        self.dock.set(dock);
        let h = self.handle;
        // `SetDock` : 0 haut, 1 bas, 2 gauche, 3 droite, 4 libre ; persistance par nb-app.
        let (code, x, y) = match dock {
            Dock::Top => (0, 0.0, 0.0),
            Dock::Bottom => (1, 0.0, 0.0),
            Dock::Left => (2, 0.0, 0.0),
            Dock::Right => (3, 0.0, 0.0),
            Dock::Floating { x, y } => (4, x, y),
        };
        state::edit(h, nb_app::commands::EditCommand::SetDock { dock: code, x, y });
        // Emplacement retenu pour les prochaines notes (préférences de la bibliothèque).
        state::with(|a| {
            if let Some(json) = a.core.editors.get(&h).map(|e| e.toolbox.to_json()) {
                a.core.lib.prefs.toolbox = Some(json);
                a.core.lib.save_prefs();
            }
        });
        self.relayout();
    }

    /// Place la boîte dans `area` (zone de note, pt de la vue de l'éditeur).
    pub fn layout(&self, area: Rect, env: Env) {
        self.area.set(area);
        self.env.set(env);
        self.relayout();
    }

    fn relayout(&self) {
        let env = self.env.get();
        let dock = layout::effective_dock(self.dock.get(), &env);
        let n = self.buttons.borrow().len();
        let f = layout::toolbox_frame(self.area.get(), dock, n, &env);
        self.stack.setAxis(if layout::toolbox_vertical(dock) { UILayoutConstraintAxis::Vertical } else { UILayoutConstraintAxis::Horizontal });
        self.view.setFrame(CGRect::new(CGPoint::new(f.x, f.y), CGSize::new(f.w, f.h)));
    }

    /// Met la boîte à jour d'après la vue de l'éditeur.
    pub fn update(&self, rec: &EditorRecord) {
        let h = self.handle;
        let kinds = state::with(|a| a.core.editors.get(&h).map(|e| e.toolbox.slots.iter().map(|t| (t.id, t.kind)).collect::<Vec<_>>())).flatten().unwrap_or_default();
        let slots: Vec<Slot> = rec
            .tools
            .iter()
            .filter_map(|t| kinds.iter().find(|(id, _)| *id == t.id).map(|(_, k)| Slot { id: t.id, kind: *k, label: t.label.clone(), color: t.color, active: t.active }))
            .collect();
        let same_set = self.slots.borrow().iter().map(|s| (s.id, s.kind, s.label.clone())).eq(slots.iter().map(|s| (s.id, s.kind, s.label.clone())));
        if !same_set {
            self.rebuild(&slots);
        }
        for (s, (_, b)) in slots.iter().zip(self.buttons.borrow().iter()) {
            self.style(b, s);
        }
        *self.slots.borrow_mut() = slots;
    }

    fn rebuild(&self, slots: &[Slot]) {
        let mtm = MainThreadMarker::from(&*self.view);
        for (_, b) in self.buttons.borrow_mut().drain(..) {
            b.removeFromSuperview();
        }
        let mut v = Vec::new();
        for s in slots {
            let b = self.button(s, mtm);
            self.stack.addArrangedSubview(&b);
            v.push((s.id, b));
        }
        *self.buttons.borrow_mut() = v;
        self.relayout();
    }

    fn button(&self, s: &Slot, mtm: MainThreadMarker) -> Retained<UIButton> {
        let (owner, id) = (self.owner.clone(), s.id);
        let b = util::icon_button(symbol_of(s.kind), &labels::tool_label(s.kind, &s.label), mtm, move || {
            if let Some(vc) = owner.load() {
                vc.tool_tapped(id);
            }
        });
        let size = layout::TOOL_BUTTON;
        util::activate(&[b.widthAnchor().constraintEqualToConstant(size), b.heightAnchor().constraintEqualToConstant(size)]);
        if s.kind == ToolKind::Insert {
            if let Some(vc) = self.owner.load() {
                b.setMenu(Some(&vc.insert_menu()));
                b.setShowsMenuAsPrimaryAction(true);
            }
        } else {
            // Appui long : emplacement de la boîte.
            b.setMenu(Some(&self.position_menu(mtm)));
            b.setShowsMenuAsPrimaryAction(false);
        }
        b
    }

    fn position_menu(&self, mtm: MainThreadMarker) -> Retained<objc2_ui_kit::UIMenu> {
        let current = self.dock.get();
        let items: Vec<Retained<UIMenuElement>> = [(tk("ios-toolbox-haut"), Dock::Top, "rectangle.tophalf.inset.filled"), (tk("ios-toolbox-bas"), Dock::Bottom, "rectangle.bottomhalf.inset.filled"), (tk("ios-toolbox-gauche"), Dock::Left, "rectangle.lefthalf.inset.filled"), (tk("ios-toolbox-droite"), Dock::Right, "rectangle.righthalf.inset.filled")]
            .into_iter()
            .map(|(t, d, sym)| {
                let owner = self.owner.clone();
                Retained::into_super(checked(
                    action(t, Some(sym), mtm, move || {
                        if let Some(vc) = owner.load() {
                            vc.with_toolbox(|tb| tb.set_dock(d));
                        }
                    }),
                    current == d,
                ))
            })
            .collect();
        menu(tk("ios-toolbox-position-boite-outils"), items, mtm)
    }

    fn style(&self, b: &UIButton, s: &Slot) {
        let mtm = MainThreadMarker::from(b);
        let cfg = if s.active { UIButtonConfiguration::tintedButtonConfiguration(mtm) } else { UIButtonConfiguration::plainButtonConfiguration(mtm) };
        cfg.setImage(util::symbol(symbol_of(s.kind)).as_deref());
        b.setConfiguration(Some(&cfg));
        let ink = s.kind.is_ink() && s.color != 0;
        let tint = if ink { util::color_u32(s.color | 0xff) } else { theme::color(Token::Text) };
        unsafe { b.setTintColor(Some(&tint)) };
        b.setSelected(s.active);
        util::ax_hint(b, labels::tool_hint(s.kind, s.active));
        let traits = unsafe { objc2_ui_kit::UIAccessibilityTraitButton | if s.active { objc2_ui_kit::UIAccessibilityTraitSelected } else { 0 } };
        util::ax_traits(b, traits);
    }

    /// Bouton d'un outil (ancre des popovers).
    pub fn button_for(&self, id: u32) -> Option<Retained<UIButton>> {
        self.buttons.borrow().iter().find(|(i, _)| *i == id).map(|(_, b)| b.clone())
    }

    /// Type d'un outil.
    pub fn kind_of(&self, id: u32) -> Option<ToolKind> {
        self.slots.borrow().iter().find(|s| s.id == id).map(|s| s.kind)
    }

    /// Marges de contenu que la boîte masque (navigateur de pages, défilement).
    pub fn insets(&self) -> dowze_note_ios_core::Insets {
        let f = self.view.frame();
        layout::content_insets_for_toolbox(Rect::new(f.origin.x, f.origin.y, f.size.width, f.size.height), self.area.get(), layout::effective_dock(self.dock.get(), &self.env.get()))
    }
}
