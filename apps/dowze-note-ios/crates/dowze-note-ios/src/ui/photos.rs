//! Images dans la note (spec 17) : sélecteur de photos système (`PHPickerViewController`, sans
//! autorisation d'accès à la photothèque), fichiers image (sélecteur de documents) et
//! glisser-déposer d'images depuis d'autres apps (`UIDropInteraction` sur le canevas, insertion
//! au point de dépôt). L'insertion elle-même est `nb_app::images` (asset enregistré, bloc image,
//! une étape d'annulation).
//!
//! `objc2-photos-ui` 0.3 ne lie `PHPickerViewController` que pour AppKit : la classe UIKit est
//! obtenue par le runtime et pilotée par `msg_send!` ; `PhotosUI` est lié par `build.rs`.

use dowze_note_ios_core::l10n::tk;
use std::cell::RefCell;

use block2::RcBlock;
use nb_ink::Vec2;
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_foundation::{NSArray, NSData, NSError, NSItemProvider};
use objc2_photos_ui::{PHPickerConfiguration, PHPickerFilter, PHPickerResult, PHPickerViewControllerDelegate};
use objc2_ui_kit::UIViewController;

use super::util::{self, ns};
use crate::app::state;

/// UTI des images acceptées.
pub const IMAGE_TYPE: &str = "public.image";

/// Usage des images choisies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageUse {
    /// Bloc image (au centre ou au point de dépôt).
    Insert,
    /// Image → encre (`nb_app::vectorize`) : traits d'encre réels.
    Ink,
    /// Une nouvelle page par image (`EditCommand::ImportImagesAsPages`).
    Pages,
}

/// Applique des octets d'image selon l'usage.
pub fn use_image(handle: u64, bytes: Vec<u8>, name: &str, at: Option<(f32, f32)>, how: ImageUse) -> Result<(), String> {
    match how {
        ImageUse::Insert => insert_image(handle, &bytes, name, at),
        ImageUse::Pages => match state::edit(handle, nb_app::commands::EditCommand::ImportImagesAsPages { files: vec![(name.to_owned(), bytes)], after: None }) {
            nb_app::api::Reply::Error { message } => Err(message),
            _ => Ok(()),
        },
        ImageUse::Ink => image_to_ink(handle, &bytes),
    }
}

/// Image → encre : traits vectorisés posés dans la zone visible (une étape d'annulation).
pub fn image_to_ink(handle: u64, bytes: &[u8]) -> Result<(), String> {
    let (strokes, size) = nb_app::vectorize::vectorize_image_bytes(bytes, &nb_app::vectorize::VectorizeOptions::default()).ok_or(tk("ios-photos-image-illisible"))?;
    if strokes.is_empty() {
        return Err(tk("ios-photos-aucun-trait-reconnu-image").into());
    }
    let n = state::with(|a| {
        a.core.editors.get_mut(&handle).map(|e| {
            let v = e.viewport.visible();
            let (w, h) = (v.max.x - v.min.x, v.max.y - v.min.y);
            let target = nb_ink::Rect::new(v.min.x + w * 0.1, v.min.y + h * 0.1, v.max.x - w * 0.1, v.max.y - h * 0.1);
            nb_app::vectorize::insert_vectorized(e, &strokes, size, target, None).len()
        })
    })
    .flatten()
    .unwrap_or(0);
    state::notify_editor(handle);
    if n == 0 {
        Err(tk("ios-photos-aucun-trait-insere").into())
    } else {
        Ok(())
    }
}

/// Insère des octets d'image dans l'éditeur `handle` (au centre de la vue, ou en `at`, pt de
/// vue). Renvoie un message d'erreur lisible.
pub fn insert_image(handle: u64, bytes: &[u8], name: &str, at: Option<(f32, f32)>) -> Result<(), String> {
    let r = state::with(|a| {
        let store = &a.core.lib.store;
        let e = a.core.editors.get_mut(&handle).ok_or(tk("ios-common-note-fermee"))?;
        let doc: Option<Vec2> = at.map(|(x, y)| e.screen_to_doc(x, y));
        // Même chemin que `EditCommand::InsertImage` (asset dans le stockage, une étape).
        nb_app::images::insert_image_at(e, store, bytes, name, doc, nb_app::images::MAX_INSERT_SIDE).map(|_| ())
    })
    .unwrap_or_else(|| Err(tk("ios-common-application-non-prete").into()));
    state::notify_editor(handle);
    r
}

/// Charge la représentation image d'un fournisseur (file quelconque) puis insère sur le thread
/// principal.
pub fn load_into(provider: &NSItemProvider, handle: u64, at: Option<(f32, f32)>, how: ImageUse) {
    if !provider.hasItemConformingToTypeIdentifier(&ns(IMAGE_TYPE)) {
        return;
    }
    let name = provider.suggestedName().map(|s| s.to_string()).unwrap_or_else(|| tk("ios-common-image").into());
    let block = RcBlock::new(move |data: *mut NSData, _e: *mut NSError| {
        let Some(d) = (unsafe { data.as_ref() }) else { return };
        let bytes = d.to_vec();
        let name = name.clone();
        dispatch2::DispatchQueue::main().exec_async(move || {
            if let Err(e) = use_image(handle, bytes, &name, at, how) {
                log::warn!("dowze-note: image non insérée : {e}");
            }
        });
    });
    let _ = unsafe { provider.loadDataRepresentationForTypeIdentifier_completionHandler(&ns(IMAGE_TYPE), &block) };
}

pub struct PickerIvars {
    handle: u64,
    how: ImageUse,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNotePhotoPickerDelegate"]
    #[ivars = PickerIvars]
    pub struct PhotoPickerDelegate;

    unsafe impl NSObjectProtocol for PhotoPickerDelegate {}

    unsafe impl PHPickerViewControllerDelegate for PhotoPickerDelegate {
        #[unsafe(method(picker:didFinishPicking:))]
        fn did_finish(&self, picker: &UIViewController, results: &NSArray<PHPickerResult>) {
            picker.dismissViewControllerAnimated_completion(true, None);
            let (h, how) = (self.ivars().handle, self.ivars().how);
            for r in results.iter() {
                let provider = unsafe { r.itemProvider() };
                load_into(&provider, h, None, how);
            }
            LIVE.with(|l| l.borrow_mut().retain(|d| !std::ptr::eq(&**d, self)));
        }
    }
);

thread_local! {
    /// Le sélecteur ne retient pas son délégué.
    static LIVE: RefCell<Vec<Retained<PhotoPickerDelegate>>> = const { RefCell::new(Vec::new()) };
}

/// « Photo… » : sélecteur de photos (sélection multiple, images seulement).
pub fn present_photo_picker(vc: &UIViewController, handle: u64, how: ImageUse) {
    let mtm = MainThreadMarker::from(vc);
    let Some(cls) = AnyClass::get(c"PHPickerViewController") else {
        util::alert(vc, tk("ios-photos-photos-indisponibles"), tk("ios-photos-selecteur-photos-n-est-pas"));
        return;
    };
    let cfg = unsafe { PHPickerConfiguration::new() };
    unsafe {
        cfg.setFilter(Some(&PHPickerFilter::imagesFilter()));
        cfg.setSelectionLimit(10);
    }
    let this = PhotoPickerDelegate::alloc(mtm).set_ivars(PickerIvars { handle, how });
    let delegate: Retained<PhotoPickerDelegate> = unsafe { msg_send![super(this), init] };
    LIVE.with(|l| l.borrow_mut().push(delegate.clone()));
    // SAFETY : `PHPickerViewController` (UIKit) : `initWithConfiguration:`, `setDelegate:`.
    let picker: Retained<UIViewController> = unsafe {
        let a: Allocated<UIViewController> = msg_send![cls, alloc];
        msg_send![a, initWithConfiguration: &*cfg]
    };
    let d: &ProtocolObject<dyn PHPickerViewControllerDelegate> = ProtocolObject::from_ref(&*delegate);
    let _: () = unsafe { msg_send![&*picker, setDelegate: d] };
    vc.presentViewController_animated_completion(&picker, true, None);
}
