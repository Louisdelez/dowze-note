//! Saisie de texte dans les zones de texte du canevas : une `UIView` Rust conforme à
//! `UITextInput` (clavier matériel et virtuel, IME et texte marqué, dictée, correction
//! automatique, Scribble). Le modèle UTF-16 ↔ rangs est `dowze_note_ios_core::text_input` ; le moteur
//! est le `TextEditor` de `nb-text`, appliqué à la note de l'éditeur ouvert.
//!
//! Géométrie (curseur, rectangles de sélection, cadre, toucher) : `AppCore::editing_text_geometry`
//! de `nb-app`, dans le repère de la vue.
//!
//! État : compile pour iOS, jamais exécuté. Les déplacements verticaux du curseur au clavier
//! restent à brancher sur `nb-text` (flèches ↑ ↓).

use std::cell::{OnceCell, RefCell};
use std::ops::Range;

use dowze_note_ios_core::text_input::{Direction, TextBackend, TextInputSession};
use nb_app::commands::EditCommand;
use objc2::Message;
use objc2::rc::{Retained, Weak};
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSArray, NSComparisonResult, NSDictionary, NSInteger, NSRange, NSString};
use objc2_ui_kit::NSWritingDirection;
use objc2_ui_kit::{
    UIKeyInput, UIResponder, UITextInput, UITextInputDelegate, UITextInputStringTokenizer, UITextInputTokenizer, UITextInputTraits, UITextLayoutDirection, UITextPosition, UITextRange, UITextSelectionRect,
    UITextStorageDirection, UIView,
};

use crate::app::state;

// ------------------------------------------------------------------ positions et plages

define_class!(
    /// Position UTF-16 dans le document.
    #[unsafe(super(UITextPosition, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteTextPosition"]
    #[ivars = usize]
    pub struct TextPos;
);

define_class!(
    /// Plage UTF-16 [début, fin).
    #[unsafe(super(UITextRange, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteTextRange"]
    #[ivars = (usize, usize)]
    pub struct TextRng;

    impl TextRng {
        #[unsafe(method_id(start))]
        fn start(&self) -> Retained<UITextPosition> {
            Retained::into_super(pos(self.mtm(), self.ivars().0))
        }

        #[unsafe(method_id(end))]
        fn end(&self) -> Retained<UITextPosition> {
            Retained::into_super(pos(self.mtm(), self.ivars().1))
        }

        #[unsafe(method(isEmpty))]
        fn is_empty(&self) -> bool {
            self.ivars().0 == self.ivars().1
        }
    }
);

/// Rectangle de sélection (vue) et bornes.
#[derive(Clone, Copy, Debug, Default)]
pub struct SelRect {
    rect: CGRect,
    start: bool,
    end: bool,
}

define_class!(
    /// `UITextSelectionRect` concret (la classe UIKit est abstraite).
    #[unsafe(super(UITextSelectionRect, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteTextSelectionRect"]
    #[ivars = SelRect]
    pub struct TextSelRect;

    impl TextSelRect {
        #[unsafe(method(rect))]
        fn rect(&self) -> CGRect {
            self.ivars().rect
        }

        #[unsafe(method(writingDirection))]
        fn writing_direction(&self) -> NSWritingDirection {
            NSWritingDirection::Natural
        }

        #[unsafe(method(containsStart))]
        fn contains_start(&self) -> bool {
            self.ivars().start
        }

        #[unsafe(method(containsEnd))]
        fn contains_end(&self) -> bool {
            self.ivars().end
        }

        #[unsafe(method(isVertical))]
        fn is_vertical(&self) -> bool {
            false
        }
    }
);

fn cg(r: nb_app::types::Rect) -> CGRect {
    CGRect::new(CGPoint::new(r.x as f64, r.y as f64), CGSize::new(r.w as f64, r.h as f64))
}

fn pos(mtm: MainThreadMarker, p: usize) -> Retained<TextPos> {
    let this = TextPos::alloc(mtm).set_ivars(p);
    unsafe { msg_send![super(this), init] }
}

fn rng(mtm: MainThreadMarker, r: Range<usize>) -> Retained<TextRng> {
    let this = TextRng::alloc(mtm).set_ivars((r.start.min(r.end), r.start.max(r.end)));
    unsafe { msg_send![super(this), init] }
}

fn off(p: &UITextPosition) -> usize {
    p.downcast_ref::<TextPos>().map(|t| *t.ivars()).unwrap_or(0)
}

fn range_of(r: &UITextRange) -> Range<usize> {
    r.downcast_ref::<TextRng>().map(|t| t.ivars().0..t.ivars().1).unwrap_or(0..0)
}

// ------------------------------------------------------------------ moteur nb-text

/// Session d'édition de `nb-app` (`EditorController::text_session`) : lecture directe du
/// texte et de la sélection, écritures par `Command::Edit` (`TextSetSelection`, `TextInsert`,
/// `TextKey`, `TextPreedit`, `TextCommitPreedit`, `TextCancelPreedit`), comme le champ caché du
/// bureau.
pub struct CmdBackend {
    pub handle: u64,
    /// Champ édité (`"site:compteur"`, `"body"`, `"cell:…"`).
    pub key: String,
}

impl CmdBackend {
    fn cmd(&self, c: EditCommand) {
        state::edit(self.handle, c);
    }

    fn read<R>(&self, f: impl FnOnce(&nb_text::editor::TextEditor) -> R) -> Option<R> {
        let h = self.handle;
        state::with(|a| a.core.editors.get(&h).and_then(|e| e.text_session.as_ref()).map(|s| f(&s.editor))).flatten()
    }
}

impl TextBackend for CmdBackend {
    fn text(&self) -> String {
        self.read(|e| e.text()).unwrap_or_default()
    }
    fn selection(&self) -> Range<usize> {
        self.read(|e| e.selection.range()).unwrap_or(0..0)
    }
    fn set_selection(&mut self, r: Range<usize>) {
        self.cmd(EditCommand::TextSetSelection { anchor: r.start as u32, focus: r.end as u32 });
    }
    fn replace(&mut self, r: Range<usize>, text: &str) {
        if r != self.selection() {
            self.set_selection(r.clone());
        }
        if text.is_empty() {
            if !r.is_empty() {
                self.cmd(EditCommand::TextKey { key: "backspace".into(), shift: false, alt: false, ctrl: false, meta: false });
            }
        } else {
            self.cmd(EditCommand::TextInsert { text: text.to_owned() });
        }
    }
    fn set_preedit(&mut self, text: &str, cursor: Option<Range<usize>>) {
        // Curseur de composition en octets UTF-8 (contrat de `TextPreedit`).
        let byte = |rank: usize| text.char_indices().nth(rank).map(|(i, _)| i).unwrap_or(text.len()) as u32;
        self.cmd(EditCommand::TextPreedit { text: text.to_owned(), cursor: cursor.map(|c| (byte(c.start), byte(c.end))) });
    }
    fn commit_preedit(&mut self, text: &str) {
        self.cmd(EditCommand::TextCommitPreedit { text: text.to_owned() });
    }
    fn cancel_preedit(&mut self) {
        self.cmd(EditCommand::TextCancelPreedit);
    }
}

/// Touche « spéciale » tapée comme texte par UIKit (Retour, Tab).
fn special_key(t: &str) -> Option<&'static str> {
    match t {
        "\n" | "\r" => Some("enter"),
        "\t" => Some("tab"),
        _ => None,
    }
}

// ------------------------------------------------------------------ vue

pub struct TextIvars {
    session: RefCell<Option<TextInputSession<CmdBackend>>>,
    input_delegate: RefCell<Option<Weak<ProtocolObject<dyn UITextInputDelegate>>>>,
    tokenizer: OnceCell<Retained<UITextInputStringTokenizer>>,
    marked_style: RefCell<Option<Retained<NSDictionary<NSString, AnyObject>>>>,
    on_change: RefCell<Option<Box<dyn Fn()>>>,
}

define_class!(
    /// Récepteur invisible de la saisie, superposé au canevas (mêmes coordonnées).
    #[unsafe(super(UIView, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteTextInputView"]
    #[ivars = TextIvars]
    pub struct TextInputView;

    impl TextInputView {
        #[unsafe(method(canBecomeFirstResponder))]
        fn can_become_first_responder(&self) -> bool {
            self.ivars().session.borrow().is_some()
        }
    }

    unsafe impl NSObjectProtocol for TextInputView {}
    unsafe impl UITextInputTraits for TextInputView {}

    unsafe impl UIKeyInput for TextInputView {
        #[unsafe(method(hasText))]
        fn has_text(&self) -> bool {
            self.ivars().session.borrow().as_ref().is_some_and(|s| s.has_text())
        }

        #[unsafe(method(insertText:))]
        fn insert_text(&self, text: &NSString) {
            let t = text.to_string();
            // Retour et Tab : touches de l'éditeur (nouveau paragraphe, cellule suivante…).
            if let Some(k) = special_key(&t) {
                self.key(k, false);
                return;
            }
            self.mutate(|s| s.insert_text(&t));
        }

        #[unsafe(method(deleteBackward))]
        fn delete_backward(&self) {
            self.mutate(|s| s.delete_backward());
        }
    }

    unsafe impl UITextInput for TextInputView {
        #[unsafe(method_id(textInRange:))]
        fn text_in_range(&self, range: &UITextRange) -> Option<Retained<NSString>> {
            let r = range_of(range);
            self.ivars().session.borrow().as_ref().map(|s| NSString::from_str(&s.text_in_range(r)))
        }

        #[unsafe(method(replaceRange:withText:))]
        fn replace_range(&self, range: &UITextRange, text: &NSString) {
            let (r, t) = (range_of(range), text.to_string());
            self.mutate(|s| s.replace_range(r, &t));
        }

        #[unsafe(method_id(selectedTextRange))]
        fn selected_text_range(&self) -> Option<Retained<UITextRange>> {
            self.ivars().session.borrow().as_ref().map(|s| Retained::into_super(rng(self.mtm(), s.selected_range())))
        }

        #[unsafe(method(setSelectedTextRange:))]
        fn set_selected_text_range(&self, range: Option<&UITextRange>) {
            let Some(r) = range.map(range_of) else { return };
            self.with_delegate(|d, me| d.selectionWillChange(Some(me)));
            if let Some(s) = self.ivars().session.borrow_mut().as_mut() {
                s.set_selected_range(r);
            }
            self.with_delegate(|d, me| d.selectionDidChange(Some(me)));
            self.changed();
        }

        #[unsafe(method_id(markedTextRange))]
        fn marked_text_range(&self) -> Option<Retained<UITextRange>> {
            self.ivars().session.borrow().as_ref().and_then(|s| s.marked_range()).map(|r| Retained::into_super(rng(self.mtm(), r)))
        }

        #[unsafe(method_id(markedTextStyle))]
        fn marked_text_style(&self) -> Option<Retained<NSDictionary<NSString, AnyObject>>> {
            self.ivars().marked_style.borrow().clone()
        }

        #[unsafe(method(setMarkedTextStyle:))]
        fn set_marked_text_style(&self, style: Option<&NSDictionary<NSString, AnyObject>>) {
            *self.ivars().marked_style.borrow_mut() = style.map(|s| s.retain());
        }

        #[unsafe(method(setMarkedText:selectedRange:))]
        fn set_marked_text(&self, text: Option<&NSString>, sel: NSRange) {
            let t = text.map(|t| t.to_string()).unwrap_or_default();
            let r = sel.location..sel.location + sel.length;
            self.mutate(|s| s.set_marked_text(&t, r));
        }

        #[unsafe(method(unmarkText))]
        fn unmark_text(&self) {
            self.mutate(|s| s.unmark_text());
        }

        #[unsafe(method_id(beginningOfDocument))]
        fn beginning_of_document(&self) -> Retained<UITextPosition> {
            Retained::into_super(pos(self.mtm(), 0))
        }

        #[unsafe(method_id(endOfDocument))]
        fn end_of_document(&self) -> Retained<UITextPosition> {
            Retained::into_super(pos(self.mtm(), self.len()))
        }

        #[unsafe(method_id(textRangeFromPosition:toPosition:))]
        fn range_from(&self, a: &UITextPosition, b: &UITextPosition) -> Option<Retained<UITextRange>> {
            Some(Retained::into_super(rng(self.mtm(), off(a)..off(b))))
        }

        #[unsafe(method_id(positionFromPosition:offset:))]
        fn position_offset(&self, p: &UITextPosition, offset: NSInteger) -> Option<Retained<UITextPosition>> {
            self.ivars().session.borrow().as_ref().and_then(|s| s.position_from(off(p), offset)).map(|r| Retained::into_super(pos(self.mtm(), r)))
        }

        #[unsafe(method_id(positionFromPosition:inDirection:offset:))]
        fn position_direction(&self, p: &UITextPosition, dir: UITextLayoutDirection, offset: NSInteger) -> Option<Retained<UITextPosition>> {
            let d = match dir {
                UITextLayoutDirection::Left => Direction::Left,
                UITextLayoutDirection::Up => Direction::Up,
                UITextLayoutDirection::Down => Direction::Down,
                _ => Direction::Right,
            };
            let r = self.ivars().session.borrow().as_ref().map(|s| s.position_in_direction(off(p), d, offset.max(0) as usize).unwrap_or(off(p))).unwrap_or(off(p));
            Some(Retained::into_super(pos(self.mtm(), r)))
        }

        #[unsafe(method(comparePosition:toPosition:))]
        fn compare(&self, a: &UITextPosition, b: &UITextPosition) -> NSComparisonResult {
            match off(a).cmp(&off(b)) {
                std::cmp::Ordering::Less => NSComparisonResult::Ascending,
                std::cmp::Ordering::Equal => NSComparisonResult::Same,
                std::cmp::Ordering::Greater => NSComparisonResult::Descending,
            }
        }

        #[unsafe(method(offsetFromPosition:toPosition:))]
        fn offset(&self, a: &UITextPosition, b: &UITextPosition) -> NSInteger {
            off(b) as NSInteger - off(a) as NSInteger
        }

        #[unsafe(method_id(inputDelegate))]
        fn input_delegate(&self) -> Option<Retained<ProtocolObject<dyn UITextInputDelegate>>> {
            self.ivars().input_delegate.borrow().as_ref().and_then(|w| w.load())
        }

        #[unsafe(method(setInputDelegate:))]
        fn set_input_delegate(&self, d: Option<&ProtocolObject<dyn UITextInputDelegate>>) {
            *self.ivars().input_delegate.borrow_mut() = d.map(Weak::new);
        }

        #[unsafe(method_id(tokenizer))]
        fn tokenizer(&self) -> Retained<ProtocolObject<dyn UITextInputTokenizer>> {
            let t = self.ivars().tokenizer.get_or_init(|| unsafe { UITextInputStringTokenizer::initWithTextInput(UITextInputStringTokenizer::alloc(self.mtm()), self) });
            ProtocolObject::from_retained(t.clone())
        }

        #[unsafe(method_id(positionWithinRange:farthestInDirection:))]
        fn farthest(&self, range: &UITextRange, dir: UITextLayoutDirection) -> Option<Retained<UITextPosition>> {
            let r = range_of(range);
            let p = if matches!(dir, UITextLayoutDirection::Left | UITextLayoutDirection::Up) { r.start } else { r.end };
            Some(Retained::into_super(pos(self.mtm(), p)))
        }

        #[unsafe(method_id(characterRangeByExtendingPosition:inDirection:))]
        fn extend(&self, p: &UITextPosition, dir: UITextLayoutDirection) -> Option<Retained<UITextRange>> {
            let o = off(p);
            let r = if matches!(dir, UITextLayoutDirection::Left | UITextLayoutDirection::Up) { o.saturating_sub(1)..o } else { o..(o + 1).min(self.len()) };
            Some(Retained::into_super(rng(self.mtm(), r)))
        }

        #[unsafe(method(baseWritingDirectionForPosition:inDirection:))]
        fn writing_direction(&self, _p: &UITextPosition, _d: UITextStorageDirection) -> NSWritingDirection {
            NSWritingDirection::Natural
        }

        #[unsafe(method(setBaseWritingDirection:forRange:))]
        fn set_writing_direction(&self, _w: NSWritingDirection, _r: &UITextRange) {}

        #[unsafe(method(firstRectForRange:))]
        fn first_rect(&self, range: &UITextRange) -> CGRect {
            self.caret_rect(range_of(range).start)
        }

        #[unsafe(method(caretRectForPosition:))]
        fn caret_rect_for(&self, p: &UITextPosition) -> CGRect {
            self.caret_rect(off(p))
        }

        #[unsafe(method_id(selectionRectsForRange:))]
        fn selection_rects(&self, range: &UITextRange) -> Retained<NSArray<UITextSelectionRect>> {
            let r = range_of(range);
            let (a, b) = (self.rank(r.start), self.rank(r.end));
            let rects = state::with(|s| s.core.editing_text_geometry(self.handle()).map(|g| g.selection_rects(a, b))).flatten().unwrap_or_default();
            let n = rects.len();
            let v: Vec<Retained<UITextSelectionRect>> = rects
                .into_iter()
                .enumerate()
                .map(|(i, rc)| {
                    let this = TextSelRect::alloc(self.mtm()).set_ivars(SelRect { rect: cg(rc), start: i == 0, end: i + 1 == n });
                    let o: Retained<TextSelRect> = unsafe { msg_send![super(this), init] };
                    Retained::into_super(o)
                })
                .collect();
            NSArray::from_retained_slice(&v)
        }

        #[unsafe(method_id(closestPositionToPoint:))]
        fn closest(&self, pt: CGPoint) -> Option<Retained<UITextPosition>> {
            Some(Retained::into_super(pos(self.mtm(), self.hit(pt))))
        }

        #[unsafe(method_id(closestPositionToPoint:withinRange:))]
        fn closest_within(&self, pt: CGPoint, range: &UITextRange) -> Option<Retained<UITextPosition>> {
            let r = range_of(range);
            Some(Retained::into_super(pos(self.mtm(), self.hit(pt).clamp(r.start, r.end))))
        }

        #[unsafe(method_id(characterRangeAtPoint:))]
        fn char_range_at(&self, pt: CGPoint) -> Option<Retained<UITextRange>> {
            let p = self.hit(pt);
            let r = self.ivars().session.borrow().as_ref().map(|s| s.word_range_at(p)).unwrap_or(p..p);
            Some(Retained::into_super(rng(self.mtm(), r)))
        }
    }
);

impl TextInputView {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(TextIvars { session: RefCell::new(None), input_delegate: RefCell::new(None), tokenizer: OnceCell::new(), marked_style: RefCell::new(None), on_change: RefCell::new(None) });
        let v: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(1.0, 1.0))] };
        v.setUserInteractionEnabled(false);
        v.setBackgroundColor(None);
        v
    }

    /// Rappel après chaque modification (le canevas redessine, l'éditeur met à jour Annuler).
    pub fn set_on_change(&self, f: impl Fn() + 'static) {
        *self.ivars().on_change.borrow_mut() = Some(Box::new(f));
    }

    /// Le champ `key` de l'éditeur `handle` est en édition (effet `text_editing`, Scribble) :
    /// ouvre la session si besoin (`TextFocus`) et prend le clavier.
    pub fn begin(&self, handle: u64, key: &str) -> bool {
        let open = state::with(|a| a.core.editors.get(&handle).and_then(|e| e.text_session.as_ref()).map(|s| s.target.key())).flatten();
        if open.as_deref() != Some(key) {
            state::edit(handle, EditCommand::TextFocus { id: key.to_owned() });
        }
        *self.ivars().session.borrow_mut() = Some(TextInputSession::new(CmdBackend { handle, key: key.to_owned() }));
        self.becomeFirstResponder()
    }

    /// Champ en cours d'édition : (panneau, clé du champ).
    pub fn editing(&self) -> Option<(u64, String)> {
        self.ivars().session.borrow().as_ref().map(|s| (s.backend.handle, s.backend.key.clone()))
    }

    /// Fin de l'édition (Échap, toucher hors du champ, changement d'outil).
    pub fn end(&self) {
        let s = self.ivars().session.borrow_mut().take();
        if let Some(mut s) = s {
            s.unmark_text();
            state::edit(s.backend.handle, EditCommand::TextEnd);
        }
        self.resignFirstResponder();
        self.changed();
    }

    /// La session a été fermée par `nb-app` (effet sans `text_editing`) : on lâche le clavier.
    pub fn release(&self) {
        if self.ivars().session.borrow_mut().take().is_some() {
            self.resignFirstResponder();
        }
    }

    /// Touche non textuelle (flèches, effacements, Entrée, Tab, Échap, raccourcis ⌘).
    pub fn key(&self, name: &str, shift: bool) {
        let h = self.handle();
        let r = state::edit(h, EditCommand::TextKey { key: name.to_owned(), shift, alt: false, ctrl: false, meta: false });
        self.after_text_reply(r);
    }

    fn after_text_reply(&self, r: nb_app::api::Reply) {
        if let nb_app::api::Reply::Text(t) = r {
            if let Some(p) = t.clipboard_plain {
                unsafe { objc2_ui_kit::UIPasteboard::generalPasteboard().setString(Some(&NSString::from_str(&p))) };
            }
            if t.ended {
                self.release();
            }
        }
        self.changed();
    }

    fn len(&self) -> usize {
        self.ivars().session.borrow().as_ref().map_or(0, |s| s.len())
    }

    fn with_delegate(&self, f: impl FnOnce(&ProtocolObject<dyn UITextInputDelegate>, &ProtocolObject<dyn UITextInput>)) {
        let d = self.ivars().input_delegate.borrow().as_ref().and_then(|w| w.load());
        if let Some(d) = d {
            f(&d, ProtocolObject::from_ref(self));
        }
    }

    fn mutate(&self, f: impl FnOnce(&mut TextInputSession<CmdBackend>)) {
        self.with_delegate(|d, me| d.textWillChange(Some(me)));
        if let Some(s) = self.ivars().session.borrow_mut().as_mut() {
            f(s);
        }
        self.with_delegate(|d, me| d.textDidChange(Some(me)));
        self.changed();
    }

    fn changed(&self) {
        if let Some(f) = self.ivars().on_change.borrow().as_ref() {
            f();
        }
    }

    fn handle(&self) -> u64 {
        self.editing().map(|(h, _)| h).unwrap_or(0)
    }

    /// Position UTF-16 du document → rang de caractère.
    fn rank(&self, utf16: usize) -> usize {
        let doc = self.ivars().session.borrow().as_ref().map(|s| s.document()).unwrap_or_default();
        dowze_note_ios_core::text_input::rank_of_utf16(&doc, utf16)
    }

    /// Cadre du bloc édité (vue), pour Scribble.
    pub fn frame_of_editing(&self) -> Option<CGRect> {
        state::with(|s| s.core.editing_text_geometry(self.handle()).map(|g| cg(g.frame()))).flatten()
    }

    fn caret_rect(&self, utf16: usize) -> CGRect {
        let rank = self.rank(utf16);
        let h = self.handle();
        state::with(|s| s.core.editing_text_geometry(h).map(|g| cg(g.caret_rect(rank))).or_else(|| s.core.editors.get(&h).and_then(|e| e.text_ui()).map(|u| cg(u.caret))))
            .flatten()
            .unwrap_or_else(|| CGRect::new(CGPoint::new(0.0, 0.0), CGSize::new(2.0, 20.0)))
    }

    fn hit(&self, pt: CGPoint) -> usize {
        let rank = state::with(|s| s.core.editing_text_geometry(self.handle()).map(|g| g.hit(pt.x as f32, pt.y as f32))).flatten().unwrap_or(0);
        let doc = self.ivars().session.borrow().as_ref().map(|s| s.document()).unwrap_or_default();
        dowze_note_ios_core::text_input::utf16_of_rank(&doc, rank)
    }
}

/// Garde la vue en vie dans les rappels.
pub fn as_responder(v: &TextInputView) -> *mut UIResponder {
    let r: &UIResponder = v;
    r as *const UIResponder as *mut UIResponder
}

