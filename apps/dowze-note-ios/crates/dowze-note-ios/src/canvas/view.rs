//! `DowzeNoteCanvasView` : `UIView` Rust dont la couche est une `CAMetalLayer` (`+layerClass`).
//!
//! * **Touchers** : `touchesBegan/Moved/Ended/Cancelled` avec `coalescedTouchesForTouch:` et
//!   `predictedTouchesForTouch:`, force normalisée par `maximumPossibleForce`, altitude,
//!   azimut, roulis (iOS 17.5+), rayon majeur ; arbitrage Pencil / doigts / paume par
//!   `dowze_note_ios_core::gestures::TouchArbiter` ; propriétés estimées mises à jour par
//!   `touchesEstimatedPropertiesUpdated:` ;
//! * **survol** : `UIHoverGestureRecognizer` (`zOffset`, altitude, azimut, roulis) → aperçu ;
//! * **Pencil** : `UIPencilInteraction` (double-tap, pression du Pencil Pro) selon les
//!   préférences système et de Dowze Note ;
//! * **Scribble** : `UIIndirectScribbleInteraction` pour écrire au Pencil dans les zones de
//!   texte dessinées par le canevas ;
//! * **rendu** : `CADisplayLink` à 120 Hz quand on trace, en pause au repos.

use dowze_note_ios_core::l10n::tk;
use std::cell::{Cell, OnceCell, RefCell};

use dowze_note_ios_core::frame::{Activity, FramePacer};
use dowze_note_ios_core::gestures::{DrawPhase, NavPhase, Output, Phase, Touch, TouchArbiter};
use dowze_note_ios_core::input::{self, EstimationTracker, RawTouch, TouchKind};
use nb_app::canvas::{Readback, ThumbnailArea};
use std::collections::{BTreeMap, VecDeque};
use dowze_note_ios_core::pencil::{HoldPref, HoverPose, PencilCommand, PencilInteractions, SqueezePhase, SystemAction};
use dowze_note_ios_core::theme::{rgba, Token};
use dowze_note_ios_core::Point;
use nb_app::api::Command;
use nb_app::commands::EditCommand;
use nb_app::toolbox::ToolKind;
use nb_app::types::PointerPhase;
use nb_model::ids::EntityId;
use objc2::Message;
use objc2::rc::{Retained, Weak};
use objc2::runtime::{AnyClass, AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, sel, ClassType, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSSet, NSString};
use objc2_quartz_core::{CADisplayLink, CAMetalLayer};
use objc2_ui_kit::{
    UIEvent, UIGestureRecognizerState, UIHoverGestureRecognizer, UIIndirectScribbleInteraction, UIIndirectScribbleInteractionDelegate, UIKeyModifierFlags, UIPencilInteraction, UIPencilInteractionDelegate,
    UIPencilInteractionPhase, UIPencilInteractionSqueeze, UIPencilInteractionTap, UIResponder, UIScribbleElementIdentifier, UITouch, UITouchType, UIView,
};

use super::display_link;
use super::gpu::Gpu;
use super::text_input::TextInputView;
use crate::app::state;
use crate::ui::util::{self, ActionTarget};

/// Événements du canevas pour le contrôleur de l'éditeur.
#[derive(Clone, Debug, PartialEq)]
pub enum CanvasEvent {
    /// Contenu ou outil modifié (Annuler/Rétablir, titre, boîte à outils à rafraîchir).
    Changed,
    /// Palette du Pencil (point de survol, sinon `None`).
    ShowPalette(Option<CGPoint>),
    /// Popover de style de l'outil courant.
    ShowInkAttributes(Option<CGPoint>),
    /// Champ de texte à éditer (`"site:compteur"`, Scribble).
    EditText(String),
    /// Effet d'un événement de pointeur (`Command::Edit { Pointer }`) : zone de texte,
    /// menu de sélection, image seule, rognage.
    Effect(nb_app::commands::EffectRecord),
}

/// Rappel des événements du canevas.
type EventSink = Box<dyn Fn(CanvasEvent)>;
/// Rappel « vignettes de pages prêtes ».
type ThumbSink = Box<dyn Fn()>;

/// Plus petit côté des vignettes de pages (px).
const PAGE_THUMB_PX: u32 = 240;

pub struct CanvasIvars {
    handle: Cell<u64>,
    gpu: RefCell<Option<Gpu>>,
    arbiter: RefCell<TouchArbiter>,
    pencil: RefCell<PencilInteractions>,
    pacer: RefCell<FramePacer>,
    tracker: RefCell<EstimationTracker>,
    hover: RefCell<Option<HoverPose>>,
    link: RefCell<Option<Retained<CADisplayLink>>>,
    targets: RefCell<Vec<Retained<ActionTarget>>>,
    interactions: RefCell<Vec<Retained<NSObject>>>,
    events: RefCell<Option<EventSink>>,
    text_input: RefCell<Option<Weak<TextInputView>>>,
    /// Identifiants Scribble → blocs de texte.
    scribble_ids: RefCell<Vec<(String, EntityId)>>,
    size_pt: Cell<(f64, f64)>,
    /// Points transmis dans le trait en cours (indice pour `EstimationTracker`).
    sent: Cell<usize>,
    /// Vignettes : demandes en file, relecture GPU en cours (non bloquante), PNG des pages.
    thumb_queue: RefCell<VecDeque<ThumbnailArea>>,
    thumb_pending: RefCell<Option<(ThumbnailArea, Readback)>>,
    page_thumbs: RefCell<BTreeMap<usize, Vec<u8>>>,
    thumb_sink: RefCell<Option<ThumbSink>>,
    /// Écran externe (présentation) : rendu seul, sans entrée ni redimensionnement de l'éditeur.
    display: bool,
    /// Curseur de survol du Pencil (cercle de la taille de la pointe).
    hover_cursor: OnceCell<Retained<UIView>>,
}

thread_local! {
    static CANVASES: RefCell<Vec<Weak<CanvasView>>> = const { RefCell::new(Vec::new()) };
}

/// Avertissement mémoire : caches de tuiles vidés.
pub fn trim_all_caches() {
    CANVASES.with(|c| {
        for w in c.borrow().iter() {
            if let Some(v) = w.load() {
                if let Some(g) = v.ivars().gpu.borrow_mut().as_mut() {
                    g.trim();
                }
            }
        }
    });
}

fn touch_kind(t: &UITouch) -> TouchKind {
    match t.r#type() {
        UITouchType::Pencil => TouchKind::Pencil,
        UITouchType::Direct => TouchKind::Finger,
        UITouchType::IndirectPointer => TouchKind::Pointer,
        _ => TouchKind::Indirect,
    }
}

fn responds(obj: &NSObject, s: objc2::runtime::Sel) -> bool {
    obj.respondsToSelector(s)
}

fn raw(t: &UITouch, view: &UIView, coalesced: bool, predicted: bool) -> RawTouch {
    let p = t.preciseLocationInView(Some(view));
    let kind = touch_kind(t);
    let pen = kind == TouchKind::Pencil;
    RawTouch {
        x: p.x,
        y: p.y,
        timestamp: t.timestamp(),
        force: t.force(),
        max_force: t.maximumPossibleForce(),
        altitude: if pen { t.altitudeAngle() } else { std::f64::consts::FRAC_PI_2 },
        azimuth: if pen { t.azimuthAngleInView(Some(view)) } else { 0.0 },
        roll: if pen && responds(t, sel!(rollAngle)) { t.rollAngle() } else { 0.0 },
        kind,
        major_radius: t.majorRadius(),
        estimated: t.estimatedProperties().0 as u8,
        expecting_update: t.estimatedPropertiesExpectingUpdates().0 as u8,
        update_index: t.estimationUpdateIndex().map(|n| n.as_u64()),
        coalesced,
        predicted,
    }
}

/// Échantillons fusionnés (au moins le toucher) et prédits.
fn samples(t: &UITouch, event: Option<&UIEvent>, view: &UIView) -> (Vec<RawTouch>, Vec<RawTouch>) {
    let Some(e) = event else { return (vec![raw(t, view, false, false)], vec![]) };
    let co: Vec<RawTouch> = e.coalescedTouchesForTouch(t).map(|a| a.iter().map(|c| raw(&c, view, true, false)).collect()).unwrap_or_default();
    let pr: Vec<RawTouch> = e.predictedTouchesForTouch(t).map(|a| a.iter().map(|c| raw(&c, view, false, true)).collect()).unwrap_or_default();
    (if co.is_empty() { vec![raw(t, view, false, false)] } else { co }, pr)
}

define_class!(
    #[unsafe(super(UIView, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteCanvasView"]
    #[ivars = CanvasIvars]
    pub struct CanvasView;

    impl CanvasView {
        /// Couche Metal : wgpu présente directement dans la couche de la vue.
        #[unsafe(method(layerClass))]
        fn layer_class() -> &'static AnyClass {
            CAMetalLayer::class()
        }

        #[unsafe(method(layoutSubviews))]
        fn layout_subviews(&self) {
            let _: () = unsafe { msg_send![super(self), layoutSubviews] };
            self.update_size();
        }

        #[unsafe(method(didMoveToWindow))]
        fn did_move_to_window(&self) {
            let _: () = unsafe { msg_send![super(self), didMoveToWindow] };
            if self.window().is_some() {
                self.start();
            } else {
                self.stop();
            }
        }

        #[unsafe(method(touchesBegan:withEvent:))]
        fn touches_began(&self, touches: &NSSet<UITouch>, event: Option<&UIEvent>) {
            self.touches(touches, event, Phase::Began);
        }

        #[unsafe(method(touchesMoved:withEvent:))]
        fn touches_moved(&self, touches: &NSSet<UITouch>, event: Option<&UIEvent>) {
            self.touches(touches, event, Phase::Moved);
        }

        #[unsafe(method(touchesEnded:withEvent:))]
        fn touches_ended(&self, touches: &NSSet<UITouch>, event: Option<&UIEvent>) {
            self.touches(touches, event, Phase::Ended);
        }

        #[unsafe(method(touchesCancelled:withEvent:))]
        fn touches_cancelled(&self, touches: &NSSet<UITouch>, event: Option<&UIEvent>) {
            self.touches(touches, event, Phase::Cancelled);
        }

        /// Valeurs définitives de force / altitude / azimut (Apple Pencil).
        #[unsafe(method(touchesEstimatedPropertiesUpdated:))]
        fn estimated_updated(&self, touches: &NSSet<UITouch>) {
            let view: &UIView = self;
            for t in touches.iter() {
                let r = raw(&t, view, false, false);
                let up = input::estimated_update(&mut self.ivars().tracker.borrow_mut(), &r);
                if let Some((estimation, u)) = up {
                    let handle = self.handle();
                    state::dispatch(Command::UpdateEstimated { handle, estimation, pressure: u.force, altitude: u.altitude, azimuth: u.azimuth });
                    self.request_frame();
                }
            }
        }
    }

    unsafe impl NSObjectProtocol for CanvasView {}

    unsafe impl UIPencilInteractionDelegate for CanvasView {
        /// iPadOS 17.0–17.4.
        #[unsafe(method(pencilInteractionDidTap:))]
        fn pencil_did_tap(&self, _i: &UIPencilInteraction) {
            self.pencil_tap(None);
        }

        /// iPadOS 17.5+ (pose de survol disponible).
        #[unsafe(method(pencilInteraction:didReceiveTap:))]
        fn pencil_tap_with_pose(&self, _i: &UIPencilInteraction, tap: &UIPencilInteractionTap) {
            let at = tap.hoverPose().map(|p| p.location()).map(|l| Point::new(l.x, l.y));
            self.pencil_tap(at);
        }

        #[unsafe(method(pencilInteraction:didReceiveSqueeze:))]
        fn pencil_squeeze(&self, _i: &UIPencilInteraction, sq: &UIPencilInteractionSqueeze) {
            let phase = match sq.phase() {
                UIPencilInteractionPhase::Began => SqueezePhase::Began,
                UIPencilInteractionPhase::Changed => SqueezePhase::Changed,
                UIPencilInteractionPhase::Ended => SqueezePhase::Ended,
                _ => SqueezePhase::Cancelled,
            };
            let at = sq.hoverPose().map(|p| p.location()).map(|l| Point::new(l.x, l.y));
            let mtm = self.mtm();
            let system = if UIPencilInteraction::class().class_method(sel!(preferredSqueezeAction)).is_some() { SystemAction::from_raw(UIPencilInteraction::preferredSqueezeAction(mtm).0) } else { SystemAction::ShowContextualPalette };
            let navigating = self.active_kind() == Some(ToolKind::Hand);
            let cmd = self.ivars().pencil.borrow_mut().on_squeeze(phase, sq.timestamp() * 1000.0, system, at, navigating);
            self.apply_pencil(cmd);
        }
    }

    unsafe impl UIIndirectScribbleInteractionDelegate for CanvasView {
        #[unsafe(method(indirectScribbleInteraction:requestElementsInRect:completion:))]
        fn scribble_elements(&self, _i: &UIIndirectScribbleInteraction, rect: CGRect, completion: &block2::DynBlock<dyn Fn(std::ptr::NonNull<NSArray<UIScribbleElementIdentifier>>)>) {
            let ids = self.text_elements(Some(rect));
            let arr: Retained<NSArray<UIScribbleElementIdentifier>> = NSArray::from_retained_slice(&ids.iter().map(|(s, _)| Retained::into_super(Retained::into_super(NSString::from_str(s)))).collect::<Vec<Retained<AnyObject>>>());
            completion.call((std::ptr::NonNull::from(&*arr),));
        }

        #[unsafe(method(indirectScribbleInteraction:isElementFocused:))]
        fn scribble_focused(&self, _i: &UIIndirectScribbleInteraction, element: &UIScribbleElementIdentifier) -> bool {
            let id = self.element(element).map(nb_app::commands::entity_key);
            let editing = self.ivars().text_input.borrow().as_ref().and_then(|w| w.load()).and_then(|t| t.editing()).map(|(_, e)| e);
            id.is_some() && id == editing
        }

        #[unsafe(method(indirectScribbleInteraction:frameForElement:))]
        fn scribble_frame(&self, _i: &UIIndirectScribbleInteraction, element: &UIScribbleElementIdentifier) -> CGRect {
            let Some(id) = self.element(element) else { return CGRect::default() };
            // Bloc en cours d'édition : géométrie exacte de nb-app (taille ajustée au texte).
            let ti = self.ivars().text_input.borrow().as_ref().and_then(|w| w.load());
            let key = nb_app::commands::entity_key(id);
            if let Some(f) = ti.filter(|t| t.editing().map(|(_, e)| e) == Some(key.clone())).and_then(|t| t.frame_of_editing()) {
                return f;
            }
            let h = self.ivars().handle.get();
            state::with(|a| a.core.editors.get(&h).and_then(|e| e.text_boxes().into_iter().find(|t| t.id == id)))
                .flatten()
                .map(|t| CGRect::new(CGPoint::new(t.x as f64, t.y as f64), CGSize::new(t.w as f64, t.h as f64)))
                .unwrap_or_default()
        }

        #[unsafe(method(indirectScribbleInteraction:focusElementIfNeeded:referencePoint:completion:))]
        fn scribble_focus(&self, _i: &UIIndirectScribbleInteraction, element: &UIScribbleElementIdentifier, _p: CGPoint, completion: &block2::DynBlock<dyn Fn(*mut UIResponder)>) {
            let Some(id) = self.element(element) else {
                completion.call((std::ptr::null_mut(),));
                return;
            };
            self.emit(CanvasEvent::EditText(nb_app::commands::entity_key(id)));
            let ti = self.ivars().text_input.borrow().as_ref().and_then(|w| w.load());
            match ti {
                Some(t) => completion.call((super::text_input::as_responder(&t),)),
                None => completion.call((std::ptr::null_mut(),)),
            }
        }
    }
);

impl CanvasView {
    pub fn new(mtm: MainThreadMarker, handle: u64) -> Retained<Self> {
        Self::make(mtm, handle, false)
    }

    /// Vue de présentation sur écran externe : recopie le panneau `handle` à l'échelle de
    /// l'écran (même zone que la vue du présentateur, laser et trait en cours compris).
    pub fn new_display(mtm: MainThreadMarker, handle: u64) -> Retained<Self> {
        Self::make(mtm, handle, true)
    }

    fn make(mtm: MainThreadMarker, handle: u64, display: bool) -> Retained<Self> {
        let prefs = state::prefs();
        let this = Self::alloc(mtm).set_ivars(CanvasIvars {
            handle: Cell::new(handle),
            gpu: RefCell::new(None),
            arbiter: RefCell::new(TouchArbiter::new(prefs.arbiter())),
            pencil: RefCell::new(prefs.pencil()),
            pacer: RefCell::new(FramePacer::new()),
            tracker: RefCell::new(EstimationTracker::default()),
            hover: RefCell::new(None),
            link: RefCell::new(None),
            targets: RefCell::new(Vec::new()),
            interactions: RefCell::new(Vec::new()),
            events: RefCell::new(None),
            text_input: RefCell::new(None),
            scribble_ids: RefCell::new(Vec::new()),
            size_pt: Cell::new((0.0, 0.0)),
            sent: Cell::new(0),
            thumb_queue: RefCell::new(VecDeque::new()),
            thumb_pending: RefCell::new(None),
            page_thumbs: RefCell::new(BTreeMap::new()),
            thumb_sink: RefCell::new(None),
            display,
            hover_cursor: OnceCell::new(),
        });
        let v: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: CGRect::default()] };
        v.setMultipleTouchEnabled(true);
        v.setOpaque(true);
        // Accessibilité : zone d'interaction directe (VoiceOver laisse passer le Pencil).
        util::ax_element(&v, true);
        util::a11y(&v, tk("ios-canvas-page-note"), Some(tk("ios-canvas-ecrivez-avec-apple-pencil-pincez")), Some(unsafe { objc2_ui_kit::UIAccessibilityTraitAllowsDirectInteraction }));
        if display {
            v.setUserInteractionEnabled(false);
            util::ax_element(&v, false);
        } else {
            v.install_interactions();
        }
        CANVASES.with(|c| c.borrow_mut().push(Weak::from_retained(&v)));
        v
    }

    /// Rappel vers le contrôleur de l'éditeur.
    pub fn set_events(&self, f: impl Fn(CanvasEvent) + 'static) {
        *self.ivars().events.borrow_mut() = Some(Box::new(f));
    }

    pub fn set_text_input(&self, t: &TextInputView) {
        *self.ivars().text_input.borrow_mut() = Some(Weak::from_retained(&t.retain()));
    }

    /// Préférences modifiées (dessin au doigt, gestes, Pencil).
    pub fn reload_prefs(&self) {
        let p = state::prefs();
        self.ivars().arbiter.borrow_mut().config = p.arbiter();
        *self.ivars().pencil.borrow_mut() = p.pencil();
    }

    fn emit(&self, e: CanvasEvent) {
        if let Some(f) = self.ivars().events.borrow().as_ref() {
            f(e);
        }
    }

    fn handle(&self) -> u64 {
        self.ivars().handle.get()
    }

    fn active_kind(&self) -> Option<ToolKind> {
        let h = self.handle();
        state::with(|a| a.core.editors.get(&h).map(|e| e.toolbox.active_kind())).flatten()
    }

    fn install_interactions(&self) {
        let mtm = self.mtm();
        // Survol du Pencil (iPadOS 16.1+).
        let weak = Weak::from_retained(&self.retain());
        let target = ActionTarget::new(mtm, move |sender| {
            let (Some(v), Some(g)) = (weak.load(), sender.downcast_ref::<UIHoverGestureRecognizer>()) else { return };
            v.hover(g);
        });
        let hover = unsafe { UIHoverGestureRecognizer::initWithTarget_action(UIHoverGestureRecognizer::alloc(mtm), Some(&target), Some(ActionTarget::sel())) };
        self.addGestureRecognizer(&hover);
        self.ivars().targets.borrow_mut().push(target);

        // Double-tap et pression du Pencil.
        let pencil = UIPencilInteraction::initWithDelegate(UIPencilInteraction::alloc(mtm), ProtocolObject::from_ref(self));
        self.addInteraction(ProtocolObject::from_ref(&*pencil));
        self.ivars().interactions.borrow_mut().push(Retained::into_super(pencil));

        // Scribble dans les blocs de texte du canevas.
        let scribble = UIIndirectScribbleInteraction::initWithDelegate(UIIndirectScribbleInteraction::alloc(mtm), ProtocolObject::from_ref(self));
        self.addInteraction(ProtocolObject::from_ref(&*scribble));
        self.ivars().interactions.borrow_mut().push(Retained::into_super(scribble));
    }

    fn start(&self) {
        let mtm = self.mtm();
        if self.ivars().link.borrow().is_none() {
            let weak = Weak::from_retained(&self.retain());
            let (link, target) = display_link::create(mtm, move |ts| {
                if let Some(v) = weak.load() {
                    v.frame(ts);
                }
            });
            *self.ivars().link.borrow_mut() = Some(link);
            self.ivars().targets.borrow_mut().push(target);
        }
        self.update_size();
        self.request_frame();
    }

    fn stop(&self) {
        if let Some(l) = self.ivars().link.borrow_mut().take() {
            l.invalidate();
        }
    }

    fn scale(&self) -> f64 {
        self.window().map(|w| w.screen().scale()).unwrap_or(2.0)
    }

    fn update_size(&self) {
        let b = self.bounds();
        let (w, h) = (b.size.width, b.size.height);
        if w < 2.0 || h < 2.0 {
            return;
        }
        let s = self.scale();
        let layer = self.layer();
        layer.setContentsScale(s);
        let px = ((w * s).round() as u32, (h * s).round() as u32);
        if let Some(ml) = layer.downcast_ref::<CAMetalLayer>() {
            ml.setDrawableSize(CGSize::new(px.0 as f64, px.1 as f64));
            // Trait en cours : présentation hors transaction (latence minimale).
            ml.setPresentsWithTransaction(false);
            ml.setMaximumDrawableCount(3);
            let mut gpu = self.ivars().gpu.borrow_mut();
            match gpu.as_mut() {
                Some(g) => g.resize(px),
                None => {
                    let services = state::with(|a| (a.pdf.clone(), a.text.clone()));
                    if let Some((pdf, text)) = services {
                        match Gpu::new(ml, px, pdf, text) {
                            Ok(g) => *gpu = Some(g),
                            Err(e) => log::error!("dowze-note: wgpu/Metal indisponible : {e}"),
                        }
                    }
                }
            }
        }
        if !self.ivars().display && self.ivars().size_pt.get() != (w, h) {
            self.ivars().size_pt.set((w, h));
            let hd = self.handle();
            state::dispatch(Command::Resize { handle: hd, width: w as f32, height: h as f32 });
        }
        self.request_frame();
    }

    /// Une image est nécessaire : le lien d'affichage reprend.
    pub fn request_frame(&self) {
        self.ivars().pacer.borrow_mut().request();
        if let Some(l) = self.ivars().link.borrow().as_ref() {
            l.setPaused(false);
        }
    }

    fn frame(&self, ts: f64) {
        let now = display_link::media_time() * 1000.0;
        let h = self.handle();
        let (drawing, navigating) = {
            let a = self.ivars().arbiter.borrow();
            (a.is_drawing(), a.is_navigating())
        };
        let mut activity = Activity { drawing, navigating, hovering: self.ivars().hover.borrow().is_some(), ..Default::default() };
        // Écran externe : rendu continu (les modifications viennent de la vue du présentateur).
        if self.ivars().display {
            activity.animating = true;
        }
        let dark = crate::ui::theme::is_dark(self);
        let scale = if self.ivars().display {
            // Même zone que la vue du présentateur, à la définition de l'écran externe.
            let px = self.ivars().gpu.borrow().as_ref().map(|g| g.size_px().0).unwrap_or(1);
            let w = state::with(|a| a.presenter_width).unwrap_or(1.0);
            dowze_note_ios_core::scenes::presentation_scale(px, w)
        } else {
            self.scale() as f32
        };
        let mut rendered = false;
        if self.ivars().pacer.borrow().should_render(&activity) || drawing || navigating {
            let mut gpu = self.ivars().gpu.borrow_mut();
            if let Some(g) = gpu.as_mut() {
                let r = state::with(|a| {
                    let core = &mut a.core;
                    let e = core.editors.get_mut(&h)?;
                    let animating = e.tick(now);
                    // Relecture audio : encre future atténuée ou masquée (`nb-audio`).
                    if let Some(au) = core.audio.as_mut() {
                        au.render_replay(e, &mut g.canvas);
                    }
                    let f = g.render(e, scale, now, rgba(Token::Desk, dark));
                    Some((animating, f))
                })
                .flatten();
                if let Some((animating, f)) = r {
                    activity.animating = animating;
                    activity.tiles_pending = f.pending;
                    rendered = f.rendered;
                }
            }
        }
        if !self.ivars().display && !drawing && !navigating && self.pump_thumbnails() {
            activity.tiles_pending = true;
        }
        let d = self.ivars().pacer.borrow_mut().frame_done(&activity, ts);
        if let Some(l) = self.ivars().link.borrow().as_ref() {
            display_link::set_rate(l, d.range);
            l.setPaused(d.paused);
        }
        let _ = rendered;
    }

    fn touches(&self, touches: &NSSet<UITouch>, event: Option<&UIEvent>, phase: Phase) {
        let view: &UIView = self;
        let mut decisions = Vec::new();
        for t in touches.iter() {
            let p = t.locationInView(Some(view));
            let touch = Touch { id: Retained::as_ptr(&t) as usize as u64, kind: touch_kind(&t), phase, pos: Point::new(p.x, p.y), t: t.timestamp() * 1000.0, major_radius: t.majorRadius() };
            let out = self.ivars().arbiter.borrow_mut().handle(&touch);
            decisions.extend(out.into_iter().map(|o| (o, t.clone())));
        }
        let mods = event.map(|e| e.modifierFlags()).unwrap_or(UIKeyModifierFlags(0));
        for (o, t) in decisions {
            self.apply(o, &t, event, mods);
        }
        self.request_frame();
    }

    fn apply(&self, out: Output, touch: &UITouch, event: Option<&UIEvent>, mods: UIKeyModifierFlags) {
        let h = self.handle();
        let now = display_link::media_time() * 1000.0;
        match out {
            Output::Draw { phase, .. } => {
                let view: &UIView = self;
                let (co, pr) = samples(touch, event, view);
                {
                    let mut tr = self.ivars().tracker.borrow_mut();
                    if phase == DrawPhase::Begin {
                        tr.clear();
                        self.ivars().sent.set(0);
                    }
                    for r in &co {
                        let n = self.ivars().sent.get();
                        tr.register(r, n);
                        self.ivars().sent.set(n + 1);
                    }
                }
                let ph = match phase {
                    DrawPhase::Begin => PointerPhase::Down,
                    DrawPhase::Move => PointerPhase::Move,
                    DrawPhase::End => PointerPhase::Up,
                    DrawPhase::Cancel => PointerPhase::Cancel,
                };
                let shift = mods.contains(UIKeyModifierFlags::Shift);
                let cmd = mods.contains(UIKeyModifierFlags::Command);
                let event = input::pointer_event(ph, &co, &pr, shift, cmd);
                let reply = state::edit(h, EditCommand::Pointer { event });
                if let nb_app::api::Reply::Effect(fx) = reply {
                    if phase != DrawPhase::Move || fx.selection_changed || fx.text_editing {
                        self.emit(CanvasEvent::Effect(fx));
                    }
                }
                if phase != DrawPhase::Move {
                    self.emit(CanvasEvent::Changed);
                }
            }
            Output::Navigate { phase, pan, scale, center } => {
                state::with(|a| {
                    if let Some(e) = a.core.editors.get_mut(&h) {
                        if pan.x != 0.0 || pan.y != 0.0 {
                            e.scroll_by(-pan.x as f32, -pan.y as f32, now);
                        }
                        if (scale - 1.0).abs() > 1e-4 {
                            e.zoom_by(scale as f32, (center.x as f32, center.y as f32));
                        }
                    }
                });
                if phase == NavPhase::End {
                    self.emit(CanvasEvent::Changed);
                    self.update_accessibility();
                }
            }
            Output::Undo => {
                state::dispatch(Command::Undo { handle: h });
                self.emit(CanvasEvent::Changed);
            }
            Output::Redo => {
                state::dispatch(Command::Redo { handle: h });
                self.emit(CanvasEvent::Changed);
            }
        }
    }

    fn update_accessibility(&self) {
        let h = self.handle();
        if let Some(Some(r)) = state::with(|a| a.core.editor(h)) {
            util::ax_value(self, &dowze_note_ios_core::a11y::canvas_value(r.current_page, r.page_count, r.zoom_percent));
        }
    }

    fn hover(&self, g: &UIHoverGestureRecognizer) {
        let h = self.handle();
        let on = state::prefs().hover_preview && UIPencilInteraction::prefersHoverToolPreview(self.mtm());
        match g.state() {
            UIGestureRecognizerState::Began | UIGestureRecognizerState::Changed if on => {
                let view: &UIView = self;
                let l = g.locationInView(Some(view));
                let pose = HoverPose {
                    pos: Point::new(l.x, l.y),
                    z: g.zOffset(),
                    altitude: g.altitudeAngle(),
                    azimuth: g.azimuthAngleInView(Some(view)),
                    roll: if responds(g, sel!(rollAngle)) { g.rollAngle() } else { 0.0 },
                };
                *self.ivars().hover.borrow_mut() = Some(pose);
                let tip = state::with(|a| {
                    a.core.editors.get_mut(&h).map(|e| {
                        e.hover = Some(e.screen_to_doc(l.x as f32, l.y as f32));
                        let t = e.toolbox.active();
                        (t.style.width as f64, e.viewport.zoom as f64, t.style.color.0, t.kind)
                    })
                })
                .flatten();
                if let Some((width, zoom, color, kind)) = tip {
                    self.show_hover_cursor(&pose, width, zoom, color, kind);
                }
            }
            _ => {
                *self.ivars().hover.borrow_mut() = None;
                if let Some(c) = self.ivars().hover_cursor.get() {
                    c.setHidden(true);
                }
                state::with(|a| {
                    if let Some(e) = a.core.editors.get_mut(&h) {
                        e.hover = None;
                    }
                });
            }
        }
        self.request_frame();
    }

    /// Aperçu de la pointe en survol : disque de la largeur du trait (ou de la gomme) au zoom
    /// courant, plus net quand la pointe approche (`dowze_note_ios_core::pencil::hover_preview`).
    fn show_hover_cursor(&self, pose: &HoverPose, width: f64, zoom: f64, color: u32, kind: ToolKind) {
        let cursor = self.ivars().hover_cursor.get_or_init(|| {
            let v = UIView::new(self.mtm());
            v.setUserInteractionEnabled(false);
            v.layer().setBorderWidth(1.0);
            self.addSubview(&v);
            v
        });
        let w = if kind == ToolKind::Eraser { width * 2.0 } else { width };
        let Some(p) = dowze_note_ios_core::pencil::hover_preview(pose, w, zoom) else {
            cursor.setHidden(true);
            return;
        };
        let r = p.radius;
        cursor.setFrame(CGRect::new(CGPoint::new(p.center.x - r, p.center.y - r), CGSize::new(2.0 * r, 2.0 * r)));
        cursor.layer().setCornerRadius(r);
        let fill = if kind.is_ink() { util::color_u32(color) } else { util::rgba([0.5, 0.5, 0.5, 1.0]) };
        cursor.setBackgroundColor(Some(&fill.colorWithAlphaComponent(p.alpha * 0.35)));
        let border = unsafe { util::rgba([0.0, 0.0, 0.0, p.alpha]).CGColor() };
        cursor.layer().setBorderColor(Some(&*border));
        cursor.setHidden(false);
    }

    fn pencil_tap(&self, at: Option<Point>) {
        let mtm = self.mtm();
        let system = SystemAction::from_raw(UIPencilInteraction::preferredTapAction(mtm).0);
        let hover = at.or_else(|| self.ivars().hover.borrow().map(|p| p.pos));
        let navigating = self.active_kind() == Some(ToolKind::Hand);
        let cmd = self.ivars().pencil.borrow().on_tap(system, hover, navigating);
        self.apply_pencil(cmd);
    }

    fn apply_pencil(&self, cmd: PencilCommand) {
        let h = self.handle();
        let toggle_eraser = |e: &mut nb_app::EditorController| {
            if e.toolbox.active_kind() == ToolKind::Eraser {
                e.toolbox.swap_last();
            } else {
                e.toolbox.activate_kind(ToolKind::Eraser);
            }
            e.tool_changed();
        };
        let pt = |p: Option<Point>| p.map(|p| CGPoint::new(p.x, p.y));
        match cmd {
            PencilCommand::None => return,
            PencilCommand::ToggleEraser | PencilCommand::BeginTemporary(HoldPref::Eraser) => {
                state::with(|a| a.core.editors.get_mut(&h).map(toggle_eraser));
            }
            PencilCommand::SwitchPrevious | PencilCommand::BeginTemporary(_) | PencilCommand::EndTemporary => {
                state::with(|a| {
                    if let Some(e) = a.core.editors.get_mut(&h) {
                        e.toolbox.swap_last();
                        e.tool_changed();
                    }
                });
            }
            PencilCommand::ShowPalette { at } => self.emit(CanvasEvent::ShowPalette(pt(at))),
            PencilCommand::ShowInkAttributes { at } => self.emit(CanvasEvent::ShowInkAttributes(pt(at))),
        }
        state::notify_editor(h);
        self.emit(CanvasEvent::Changed);
        self.request_frame();
    }

    fn text_elements(&self, rect: Option<CGRect>) -> Vec<(String, EntityId)> {
        let h = self.handle();
        let boxes = state::with(|a| a.core.editors.get(&h).map(|e| e.text_boxes())).flatten().unwrap_or_default();
        let v: Vec<(String, EntityId)> = boxes
            .into_iter()
            .filter(|t| {
                rect.is_none_or(|r| {
                    let (x0, y0, x1, y1) = (r.origin.x as f32, r.origin.y as f32, (r.origin.x + r.size.width) as f32, (r.origin.y + r.size.height) as f32);
                    t.x < x1 && t.x + t.w > x0 && t.y < y1 && t.y + t.h > y0
                })
            })
            .map(|t| (nb_app::commands::entity_key(t.id), t.id))
            .collect();
        *self.ivars().scribble_ids.borrow_mut() = v.clone();
        v
    }

    fn element(&self, e: &UIScribbleElementIdentifier) -> Option<EntityId> {
        let s = e.downcast_ref::<NSString>()?.to_string();
        self.ivars().scribble_ids.borrow().iter().find(|(k, _)| *k == s).map(|(_, id)| *id)
    }

    /// Vignettes, une par image au plus, sans bloquer : lancement (`begin_thumbnail`) puis
    /// relecture (`Readback::try_take`) aux images suivantes. Vignette de la note enregistrée
    /// toutes les N ops (`thumbnail_due`), vignettes de pages à la demande du trieur. Renvoie
    /// vrai s'il reste du travail (le lien d'affichage continue).
    fn pump_thumbnails(&self) -> bool {
        let h = self.handle();
        let mut gpu = self.ivars().gpu.borrow_mut();
        let Some(g) = gpu.as_mut() else { return false };
        // 1. Relecture en cours.
        let pending = self.ivars().thumb_pending.borrow_mut().take();
        if let Some((area, rb)) = pending {
            match rb.try_take(g.device()) {
                None => {
                    *self.ivars().thumb_pending.borrow_mut() = Some((area, rb));
                    return true;
                }
                Some(rgba) => {
                    let png = rgba.and_then(|px| rb.png(&px));
                    if let Some(png) = png {
                        match area {
                            ThumbnailArea::Note => {
                                state::with(|a| {
                                    let store = &a.core.lib.store;
                                    if let Some(e) = a.core.editors.get_mut(&h) {
                                        let _ = nb_app::store::LibraryStore::put_thumbnail(store, e.note_id, png, e.note.site(), 0);
                                        e.thumbnail_saved();
                                    }
                                });
                                state::notify_library();
                            }
                            ThumbnailArea::Page(i) => {
                                self.ivars().page_thumbs.borrow_mut().insert(i, png);
                                if self.ivars().thumb_queue.borrow().is_empty() {
                                    if let Some(f) = self.ivars().thumb_sink.borrow().as_ref() {
                                        f();
                                    }
                                }
                            }
                            ThumbnailArea::Region(_) => {}
                        }
                    }
                }
            }
        }
        // 2. Prochaine demande (la vignette de la note passe en premier quand elle est due).
        let due = state::with(|a| a.core.editors.get(&h).is_some_and(|e| e.thumbnail_due())).unwrap_or(false);
        let next = if due { Some(ThumbnailArea::Note) } else { self.ivars().thumb_queue.borrow_mut().pop_front() };
        let Some(area) = next else { return false };
        let min = if area == ThumbnailArea::Note { 432 } else { PAGE_THUMB_PX };
        let rb = state::with(|a| a.core.editors.get(&h).and_then(|e| g.canvas.begin_thumbnail(e, area, min, true))).flatten();
        match rb {
            Some(rb) => *self.ivars().thumb_pending.borrow_mut() = Some((area, rb)),
            None if area != ThumbnailArea::Note => self.ivars().thumb_queue.borrow_mut().push_back(area),
            None => {}
        }
        true
    }

    /// Demande les vignettes de toutes les pages (gestionnaire de pages) ; `done` est appelé
    /// quand elles sont prêtes.
    pub fn request_page_thumbnails(&self, done: impl Fn() + 'static) {
        let h = self.handle();
        let n = state::with(|a| a.core.editors.get(&h).map(|e| e.pages.len())).flatten().unwrap_or(0);
        *self.ivars().thumb_sink.borrow_mut() = Some(Box::new(done));
        let mut q = self.ivars().thumb_queue.borrow_mut();
        q.retain(|a| *a == ThumbnailArea::Note);
        q.extend((0..n.min(200)).map(ThumbnailArea::Page));
        drop(q);
        self.request_frame();
    }

    /// PNG de la vignette d'une page, si elle est prête.
    pub fn page_thumbnail(&self, i: usize) -> Option<Vec<u8>> {
        self.ivars().page_thumbs.borrow().get(&i).cloned()
    }

    /// Vignette de la note enregistrée tout de suite (fermeture de la note ; bloquant, ≈ 1 s
    /// au plus si des fonds PDF manquent).
    pub fn save_note_thumbnail(&self) {
        let h = self.handle();
        let mut gpu = self.ivars().gpu.borrow_mut();
        let Some(g) = gpu.as_mut() else { return };
        state::with(|a| {
            let store = &a.core.lib.store;
            if let Some(e) = a.core.editors.get_mut(&h) {
                if let Some(png) = g.canvas.thumbnail_png(e) {
                    let _ = nb_app::store::LibraryStore::put_thumbnail(store, e.note_id, png, e.note.site(), 0);
                    e.thumbnail_saved();
                }
            }
        });
    }

    /// Changement de note dans la même vue (sélecteur de notes).
    pub fn set_handle(&self, handle: u64) {
        for o in self.ivars().arbiter.borrow_mut().reset() {
            let _ = o;
        }
        self.ivars().handle.set(handle);
        self.ivars().size_pt.set((0.0, 0.0));
        self.update_size();
    }
}
