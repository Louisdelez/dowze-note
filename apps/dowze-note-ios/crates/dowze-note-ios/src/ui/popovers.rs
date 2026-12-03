//! Popovers de l'éditeur (`UIPopoverPresentationController`) : style du stylo / crayon /
//! surligneur / plume (spec 12), gomme (13), sélection (14), formes (15), texte (16), palette
//! du Pencil. Sur iPhone, UIKit les adapte en feuilles (`UISheetPresentationController`,
//! détente moyenne). Un seul popover à la fois (`etats-ui.md` §0.2) : présenter un popover
//! ferme le précédent.

use dowze_note_ios_core::l10n::tk;
use std::cell::RefCell;

use dowze_note_ios_core::layout::{self, PopoverKind};
use dowze_note_ios_core::theme::{Token, INK_SWATCHES};
use dowze_note_ios_core::a11y as labels;
use nb_app::api::Command;
use nb_app::commands::EditCommand;
use nb_app::toolbox::{EraserMode, SelectMode, ShapeKind, StrokeKind, ToolKind};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::NSArray;
use objc2_ui_kit::{
    UIAction, UIButton, UIButtonConfiguration, UIColorWell, UIControlEvents, UILayoutConstraintAxis, UIModalPresentationStyle, UIResponder, UIScrollView, UISegmentedControl, UISheetPresentationControllerDetent,
    UISlider, UIStackView, UIStackViewAlignment, UIStackViewDistribution, UIView, UIViewController,
};

use super::theme;
use super::util::{self, action, ns, ActionTarget};
use crate::app::state;

type Build = Box<dyn FnOnce(&PanelController, &UIStackView)>;

pub struct PanelIvars {
    build: RefCell<Option<Build>>,
    targets: RefCell<Vec<Retained<ActionTarget>>>,
}

define_class!(
    /// Contenu générique d'un popover : une pile verticale défilante remplie par `build`.
    #[unsafe(super(UIViewController, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNotePanelController"]
    #[ivars = PanelIvars]
    pub struct PanelController;

    impl PanelController {
        #[unsafe(method(viewDidLoad))]
        fn view_did_load(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidLoad] };
            let mtm = self.mtm();
            let view = self.view().expect("vue");
            view.setBackgroundColor(Some(&theme::color(Token::Surface)));
            let scroll = UIScrollView::new(mtm);
            view.addSubview(&scroll);
            util::pin_edges(&scroll, &view, 0.0);
            let stack = UIStackView::new(mtm);
            stack.setAxis(UILayoutConstraintAxis::Vertical);
            stack.setSpacing(14.0);
            stack.setTranslatesAutoresizingMaskIntoConstraints(false);
            scroll.addSubview(&stack);
            let g = scroll.contentLayoutGuide();
            let fg = scroll.frameLayoutGuide();
            util::activate(&[
                stack.topAnchor().constraintEqualToAnchor_constant(&g.topAnchor(), 16.0),
                stack.bottomAnchor().constraintEqualToAnchor_constant(&g.bottomAnchor(), -16.0),
                stack.leadingAnchor().constraintEqualToAnchor_constant(&fg.leadingAnchor(), 16.0),
                stack.trailingAnchor().constraintEqualToAnchor_constant(&fg.trailingAnchor(), -16.0),
            ]);
            if let Some(b) = self.ivars().build.borrow_mut().take() {
                b(self, &stack);
            }
        }
    }
);

impl PanelController {
    pub fn new(mtm: MainThreadMarker, title: &str, build: impl FnOnce(&PanelController, &UIStackView) + 'static) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(PanelIvars { build: RefCell::new(Some(Box::new(build))), targets: RefCell::new(Vec::new()) });
        let vc: Retained<Self> = unsafe { msg_send![super(this), init] };
        vc.setTitle(Some(&ns(title)));
        vc
    }

    /// Garde une cible d'action en vie avec le popover.
    pub fn keep(&self, t: Retained<ActionTarget>) {
        self.ivars().targets.borrow_mut().push(t);
    }

    fn on(&self, control: &objc2_ui_kit::UIControl, events: UIControlEvents, f: impl Fn(&AnyObject) + 'static) {
        let t = ActionTarget::new(self.mtm(), f);
        unsafe { control.addTarget_action_forControlEvents(Some(&t), ActionTarget::sel(), events) };
        self.keep(t);
    }
}

/// Ancre d'un popover.
pub enum Anchor<'a> {
    View(&'a UIView),
    Point(&'a UIView, CGPoint),
}

/// Présente `content` en popover depuis `from` (ferme d'abord le popover ouvert).
pub fn present(from: &UIViewController, content: &UIViewController, anchor: Anchor<'_>, kind: PopoverKind) {
    if let Some(p) = from.presentedViewController() {
        p.dismissViewControllerAnimated_completion(false, None);
    }
    let Some(view) = from.view() else { return };
    let env = theme::env_of(&view);
    let size = layout::popover_size(kind, &env);
    content.setModalPresentationStyle(UIModalPresentationStyle::Popover);
    content.setPreferredContentSize(CGSize::new(size.w, size.h));
    if let Some(pc) = content.popoverPresentationController() {
        match anchor {
            Anchor::View(v) => {
                pc.setSourceView(Some(v));
                pc.setSourceRect(v.bounds());
            }
            Anchor::Point(v, p) => {
                pc.setSourceView(Some(v));
                pc.setSourceRect(CGRect::new(CGPoint::new(p.x - 1.0, p.y - 1.0), CGSize::new(2.0, 2.0)));
            }
        }
        // Les touchers du Pencil sur la page ferment le popover sans être perdus ailleurs.
        pc.setPassthroughViews(None);
        if layout::popover_as_sheet(&env) {
            {
                let sheet = pc.adaptiveSheetPresentationController();
                let mtm = MainThreadMarker::from(from);
                sheet.setDetents(&NSArray::from_retained_slice(&[UISheetPresentationControllerDetent::mediumDetent(mtm), UISheetPresentationControllerDetent::largeDetent(mtm)]));
                sheet.setPrefersGrabberVisible(true);
            }
        }
    }
    from.presentViewController_animated_completion(content, true, None);
}

fn section_label(stack: &UIStackView, text: &str) {
    let l = util::label(text, unsafe { objc2_ui_kit::UIFontTextStyleSubheadline }, MainThreadMarker::from(stack));
    unsafe { l.setTextColor(Some(&theme::color(Token::TextDim))) };
    util::ax_traits(&l, unsafe { objc2_ui_kit::UIAccessibilityTraitHeader });
    stack.addArrangedSubview(&l);
}

/// Segment : libellé et action.
type Segment<'a> = (&'a str, Box<dyn Fn()>);

fn segmented(stack: &UIStackView, items: Vec<Segment<'_>>, selected: usize) {
    let mtm = MainThreadMarker::from(stack);
    let actions: Vec<Retained<UIAction>> = items.into_iter().map(|(t, f)| action(t, None, mtm, f)).collect();
    let seg = UISegmentedControl::initWithFrame_actions(UISegmentedControl::alloc(mtm), CGRect::default(), &NSArray::from_retained_slice(&actions));
    seg.setSelectedSegmentIndex(selected as isize);
    stack.addArrangedSubview(&seg);
}

/// Nuancier : boutons ronds (`INK_SWATCHES`) + puits de couleur système (`UIColorWell`).
fn swatches(panel: &PanelController, stack: &UIStackView, handle: u64, current: u32) {
    let mtm = panel.mtm();
    section_label(stack, tk("ios-tools-couleur"));
    let row_views: Vec<Retained<UIStackView>> = INK_SWATCHES
        .chunks(6)
        .map(|chunk| {
            let row = UIStackView::new(mtm);
            row.setAxis(UILayoutConstraintAxis::Horizontal);
            row.setDistribution(UIStackViewDistribution::EqualSpacing);
            row.setAlignment(UIStackViewAlignment::Center);
            for &rgb in chunk {
                let rgba = (rgb << 8) | 0xff;
                let cfg = UIButtonConfiguration::filledButtonConfiguration(mtm);
                cfg.setBaseBackgroundColor(Some(&util::color_u32(rgba)));
                cfg.setCornerStyle(objc2_ui_kit::UIButtonConfigurationCornerStyle::Capsule);
                if current >> 8 == rgb {
                    cfg.setImage(util::symbol("checkmark").as_deref());
                    cfg.setBaseForegroundColor(Some(&theme::color(if rgb == 0xffffff { Token::Text } else { Token::OnAccent })));
                }
                let act = action(&labels::swatch(rgb), None, mtm, move || {
                    state::dispatch(Command::SetColor { handle, rgba });
                });
                let b = UIButton::buttonWithConfiguration_primaryAction(&cfg, Some(&act));
                util::ax_label(&b, &labels::swatch(rgb));
                b.setTranslatesAutoresizingMaskIntoConstraints(false);
                util::activate(&[b.widthAnchor().constraintEqualToConstant(36.0), b.heightAnchor().constraintEqualToConstant(36.0)]);
                row.addArrangedSubview(&b);
            }
            row
        })
        .collect();
    for r in row_views {
        stack.addArrangedSubview(&r);
    }
    let well = UIColorWell::new(mtm);
    well.setTitle(Some(&ns(tk("ios-tools-autre-couleur"))));
    well.setSupportsAlpha(false);
    well.setSelectedColor(Some(&util::color_u32(current | 0xff)));
    panel.on(&well, UIControlEvents::ValueChanged, move |sender| {
        if let Some(c) = sender.downcast_ref::<UIColorWell>().and_then(|w| w.selectedColor()) {
            state::dispatch(Command::SetColor { handle, rgba: util::u32_of_color(&c) | 0xff });
        }
    });
    let row = UIStackView::initWithArrangedSubviews(UIStackView::alloc(mtm), &NSArray::from_retained_slice(&[Retained::into_super(Retained::into_super(well)), Retained::into_super(util::label(tk("ios-tools-autre-couleur-2"), unsafe { objc2_ui_kit::UIFontTextStyleBody }, mtm))]));
    row.setSpacing(10.0);
    stack.addArrangedSubview(&row);
}

/// Curseur à crans (épaisseur : 14 crans de `nb_ink::WIDTH_STEPS` ; gomme : 12 tailles).
fn stepped_slider(panel: &PanelController, stack: &UIStackView, label: &str, steps: usize, current: usize, f: impl Fn(usize) + 'static) {
    let mtm = panel.mtm();
    section_label(stack, label);
    let s = UISlider::new(mtm);
    s.setMinimumValue(0.0);
    s.setMaximumValue((steps - 1) as f32);
    s.setValue(current as f32);
    util::ax_label(&s, label);
    panel.on(&s, UIControlEvents::ValueChanged, move |sender| {
        if let Some(sl) = sender.downcast_ref::<UISlider>() {
            let v = sl.value().round();
            sl.setValue(v);
            f(v as usize);
        }
    });
    stack.addArrangedSubview(&s);
}


/// Commande d'édition puis vue de l'éditeur rediffusée.
fn edit(handle: u64, c: EditCommand) {
    state::edit(handle, c);
    state::notify_editor(handle);
}

/// Nom d'outil de `EditCommand::ActivateTool`.
fn tool_name(k: ToolKind) -> &'static str {
    match k {
        ToolKind::Pen => "pen",
        ToolKind::Pencil => "pencil",
        ToolKind::Highlighter => "highlighter",
        ToolKind::Eraser => "eraser",
        ToolKind::Lasso => "lasso",
        ToolKind::Text => "text",
        _ => "pen",
    }
}

/// Popover de style de l'outil `tool` (d'après son type).
pub fn tool_popover(handle: u64, tool: u32, mtm: MainThreadMarker) -> Option<(Retained<PanelController>, PopoverKind)> {
    let (kind, style, label) = state::with(|a| a.core.editors.get(&handle).and_then(|e| e.toolbox.get(tool).map(|t| (t.kind, t.style, t.label.clone()))))??;
    let p = match kind {
        ToolKind::Pen | ToolKind::Pencil | ToolKind::Highlighter | ToolKind::Calligraphy | ToolKind::Tape | ToolKind::Laser => {
            let panel = PanelController::new(mtm, &label, move |panel, stack| {
                if kind == ToolKind::Pen {
                    section_label(stack, tk("ios-tools-trait"));
                    let kinds = [(tk("ios-tools-plume"), StrokeKind::Variable), (tk("ios-tools-fixe"), StrokeKind::Fixed), (tk("ios-tools-tirets"), StrokeKind::Dash), (tk("ios-tools-points"), StrokeKind::Dots)];
                    let sel = kinds.iter().position(|(_, k)| *k == style.stroke).unwrap_or(1);
                    segmented(stack, kinds.iter().enumerate().map(|(i, (t, _))| (*t, Box::new(move || { edit(handle, EditCommand::SetStroke { kind: i as u8 }); }) as Box<dyn Fn()>)).collect(), sel);
                }
                swatches(panel, stack, handle, style.color.0);
                let steps = nb_ink::WIDTH_STEPS;
                let cur = steps.iter().position(|(w, _)| (*w - style.width).abs() < 0.01).unwrap_or(2);
                stepped_slider(panel, stack, tk("ios-tools-epaisseur"), steps.len(), cur, move |i| {
                    state::dispatch(Command::SetWidthStep { handle, step: i as u32 });
                });
                stepped_slider(panel, stack, tk("ios-tools-stabilisation"), nb_app::toolbox::STABILIZATION.len(), nb_app::toolbox::STABILIZATION.iter().position(|v| (*v - style.stabilization).abs() < 0.01).unwrap_or(1), move |i| {
                    let _ = tool;
                    edit(handle, EditCommand::SetStabilization { level: i as u8 });
                });
            });
            (panel, PopoverKind::InkStyle)
        }
        ToolKind::Eraser => {
            let panel = PanelController::new(mtm, tk("ios-tools-gomme"), move |panel, stack| {
                section_label(stack, tk("ios-tools-mode"));
                let size_i = nb_ink::constants::ERASER_SIZES.iter().position(|s| (*s - style.width).abs() < 0.01).unwrap_or(3) as u8;
                segmented(
                    stack,
                    vec![
                        (tk("ios-tools-trait-entier"), Box::new(move || { edit(handle, EditCommand::SetEraser { mode: 0, size: size_i }); }) as Box<dyn Fn()>),
                        (tk("ios-tools-partielle"), Box::new(move || { edit(handle, EditCommand::SetEraser { mode: 1, size: size_i }); })),
                    ],
                    if style.eraser == EraserMode::Whole { 0 } else { 1 },
                );
                let sizes = nb_ink::constants::ERASER_SIZES;
                let cur = sizes.iter().position(|s| (*s - style.width).abs() < 0.01).unwrap_or(3);
                let mode = if style.eraser == EraserMode::Whole { 0 } else { 1 };
                stepped_slider(panel, stack, tk("ios-tools-taille"), sizes.len(), cur, move |i| {
                    edit(handle, EditCommand::SetEraser { mode, size: i as u8 });
                });
            });
            (panel, PopoverKind::Eraser)
        }
        ToolKind::Lasso => {
            let panel = PanelController::new(mtm, tk("ios-tools-selection"), move |_panel, stack| {
                section_label(stack, tk("ios-tools-forme"));
                segmented(
                    stack,
                    vec![
                        (tk("ios-tools-lasso-libre"), Box::new(move || { edit(handle, EditCommand::SetSelectMode { mode: 0 }); }) as Box<dyn Fn()>),
                        (tk("ios-tools-rectangle"), Box::new(move || { edit(handle, EditCommand::SetSelectMode { mode: 1 }); })),
                    ],
                    if style.select == SelectMode::Freehand { 0 } else { 1 },
                );
            });
            (panel, PopoverKind::Lasso)
        }
        ToolKind::Shapes => {
            let panel = PanelController::new(mtm, tk("ios-tools-formes"), move |panel, stack| {
                section_label(stack, tk("ios-tools-forme"));
                for (ki, k) in ShapeKind::TRAY.into_iter().enumerate() {
                    let cfg = if k == style.shape { UIButtonConfiguration::tintedButtonConfiguration(panel.mtm()) } else { UIButtonConfiguration::plainButtonConfiguration(panel.mtm()) };
                    cfg.setTitle(Some(&ns(&k.label_text())));
                    let act = action(&k.label_text(), None, panel.mtm(), move || {
                        edit(handle, EditCommand::SetShape { kind: ki as u8, sides: style.polygon_sides.clamp(5, 8), fill: style.fill.is_some() });
                    });
                    stack.addArrangedSubview(&UIButton::buttonWithConfiguration_primaryAction(&cfg, Some(&act)));
                }
                swatches(panel, stack, handle, style.color.0);
            });
            (panel, PopoverKind::Shapes)
        }
        ToolKind::Text => {
            let panel = PanelController::new(mtm, tk("ios-tools-texte"), move |panel, stack| {
                let l = util::label(tk("ios-tools-touchez-page-creer-zone-texte"), unsafe { objc2_ui_kit::UIFontTextStyleBody }, panel.mtm());
                l.setNumberOfLines(0);
                stack.addArrangedSubview(&l);
                swatches(panel, stack, handle, style.color.0);
            });
            (panel, PopoverKind::Text)
        }
        _ => return None,
    };
    Some(p)
}

/// Palette du Pencil (double-tap / pression) : outils principaux, couleurs, épaisseur.
pub fn pencil_palette(handle: u64, mtm: MainThreadMarker) -> Retained<PanelController> {
    let color = state::with(|a| a.core.editors.get(&handle).map(|e| e.toolbox.active().style.color.0)).flatten().unwrap_or(0x000000ff);
    PanelController::new(mtm, tk("ios-common-palette"), move |panel, stack| {
        let row = UIStackView::new(panel.mtm());
        row.setAxis(UILayoutConstraintAxis::Horizontal);
        row.setDistribution(UIStackViewDistribution::EqualSpacing);
        for k in [ToolKind::Pen, ToolKind::Pencil, ToolKind::Highlighter, ToolKind::Eraser, ToolKind::Lasso] {
            let b = util::icon_button(super::toolbox::symbol_of(k), &k.label_text(), panel.mtm(), move || {
                edit(handle, EditCommand::ActivateTool { kind: tool_name(k).into() });
            });
            row.addArrangedSubview(&b);
        }
        stack.addArrangedSubview(&row);
        swatches(panel, stack, handle, color);
    })
}
