//! Partage (`UIActivityViewController`), import et export par le sélecteur de documents
//! (`UIDocumentPickerViewController`, app Fichiers), glisser-déposer de fichiers.

use dowze_note_ios_core::l10n::tk;
use std::cell::RefCell;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::Message;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_foundation::{NSArray, NSError, NSItemProvider, NSItemProviderFileOptions, NSItemProviderRepresentationVisibility, NSProgress, NSURL};
use objc2_ui_kit::{UIActivityViewController, UIBarButtonItem, UIDocumentPickerDelegate, UIDocumentPickerViewController, UIViewController};
use objc2_uniform_type_identifiers::UTType;

use super::util::{self, ns};
use crate::files::{self, ExportFormat};

/// Types acceptés à l'import (UTI) : `.ntb`, PDF, images, cartes d'étude (TXT, CSV, `.apkg`),
/// archive de bibliothèque, `.note` (déclarés dans l'Info.plist pour les `ch.dowzenote.*`).
pub const IMPORT_TYPES: [&str; 9] = dowze_note_ios_core::formats::IMPORT_UTIS;

/// Écrit des fichiers produits par `nb-app` dans `tmp/Exports` et ouvre la feuille de partage
/// (Enregistrer dans Fichiers, AirDrop, Mail…).
pub fn share_files(vc: &UIViewController, list: Vec<nb_app::formats::ExportFile>, item: Option<&UIBarButtonItem>) {
    let mut urls: Vec<Retained<AnyObject>> = Vec::new();
    for f in list {
        let _ = std::fs::create_dir_all(files::exports_dir());
        let path = files::exports_dir().join(dowze_note_ios_core::formats::safe_file_name(&f.file_name));
        match std::fs::write(&path, &f.bytes) {
            Ok(()) => urls.push(Retained::into_super(Retained::into_super(files::file_url(&path)))),
            Err(e) => return util::alert(vc, tk("ios-common-export-impossible"), &e.to_string()),
        }
    }
    if urls.is_empty() {
        return util::alert(vc, tk("ios-share-export"), tk("ios-share-rien-exporter"));
    }
    let mtm = MainThreadMarker::from(vc);
    let items: Retained<NSArray> = NSArray::from_retained_slice(&urls);
    let avc = unsafe { UIActivityViewController::initWithActivityItems_applicationActivities(UIActivityViewController::alloc(mtm), &items, None) };
    anchor_popover(&avc, vc, item);
    vc.presentViewController_animated_completion(&avc, true, None);
}

/// Un fichier produit par `nb-app`.
pub fn share_file(vc: &UIViewController, f: nb_app::formats::ExportFile, item: Option<&UIBarButtonItem>) {
    share_files(vc, vec![f], item);
}

/// Export d'une note dans un format (`dowze_note_ios_core::formats::ExportKind`).
pub fn export_kind(vc: &UIViewController, handle: u64, id: &str, kind: dowze_note_ios_core::formats::ExportKind, item: Option<&UIBarButtonItem>) {
    use dowze_note_ios_core::formats::ExportKind as K;
    match kind {
        K::Pdf => share_note(vc, id, ExportFormat::Pdf, item),
        K::Ntb => share_note(vc, id, ExportFormat::Ntb, item),
        K::Markdown | K::Rtf | K::Text => match crate::app::state::edit(handle, nb_app::commands::EditCommand::ExportText { format: kind.text_format().unwrap_or(2) }) {
            nb_app::api::Reply::File(f) => share_file(vc, f, item),
            nb_app::api::Reply::Error { message } => util::alert(vc, tk("ios-common-export-impossible"), &message),
            _ => {}
        },
        K::PngPages | K::JpegPages => {
            let fmt = if kind == K::PngPages { nb_app::image_export::ImageFormat::Png } else { nb_app::image_export::ImageFormat::Jpeg(90) };
            let r = crate::app::state::with(|a| a.core.editors.get(&handle).map(|e| nb_app::image_export::export_page_images(&a.pdf, e.note.state(), fmt, 2.0, None))).flatten();
            match r {
                Some(Ok(pages)) => {
                    let mime = if kind == K::PngPages { "image/png" } else { "image/jpeg" };
                    share_files(vc, pages.into_iter().map(|(file_name, bytes)| nb_app::formats::ExportFile { file_name, mime: mime.into(), bytes }).collect(), item);
                }
                Some(Err(e)) => util::alert(vc, tk("ios-common-export-impossible"), &e),
                None => {}
            }
        }
    }
}

/// UTI d'un format d'export.
pub fn uti(fmt: ExportFormat) -> &'static str {
    match fmt {
        ExportFormat::Pdf => "com.adobe.pdf",
        ExportFormat::Ntb => "ch.dowzenote.ntb",
    }
}

/// Feuille de partage pour une note exportée. Sur iPad, le popover part de `item` ou du centre
/// de la vue.
pub fn share_note(vc: &UIViewController, id: &str, fmt: ExportFormat, item: Option<&UIBarButtonItem>) {
    let path = match files::export_note(id, fmt) {
        Ok(p) => p,
        Err(e) => return util::alert(vc, tk("ios-common-export-impossible"), &e),
    };
    let mtm = MainThreadMarker::from(vc);
    let url = files::file_url(&path);
    let items: Retained<NSArray> = NSArray::from_retained_slice(&[Retained::into_super(Retained::into_super(url)) as Retained<AnyObject>]);
    let avc = unsafe { UIActivityViewController::initWithActivityItems_applicationActivities(UIActivityViewController::alloc(mtm), &items, None) };
    anchor_popover(&avc, vc, item);
    vc.presentViewController_animated_completion(&avc, true, None);
}

fn anchor_popover(presented: &UIViewController, from: &UIViewController, item: Option<&UIBarButtonItem>) {
    if let Some(pc) = presented.popoverPresentationController() {
        match item {
            Some(i) => pc.setSourceItem(Some(ProtocolObject::from_ref(i))),
            None => {
                if let Some(v) = from.view() {
                    let b = v.bounds();
                    pc.setSourceView(Some(&v));
                    pc.setSourceRect(objc2_core_foundation::CGRect::new(objc2_core_foundation::CGPoint::new(b.size.width / 2.0, b.size.height / 2.0), objc2_core_foundation::CGSize::new(1.0, 1.0)));
                }
            }
        }
    }
}

// ------------------------------------------------------------------ sélecteur de documents

type PickHandler = Box<dyn Fn(Vec<Retained<NSURL>>)>;

pub struct PickerIvars {
    on_pick: PickHandler,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DowzeNoteDocumentPickerDelegate"]
    #[ivars = PickerIvars]
    pub struct PickerDelegate;

    unsafe impl NSObjectProtocol for PickerDelegate {}

    unsafe impl UIDocumentPickerDelegate for PickerDelegate {
        #[unsafe(method(documentPicker:didPickDocumentsAtURLs:))]
        fn did_pick(&self, _c: &UIDocumentPickerViewController, urls: &NSArray<NSURL>) {
            (self.ivars().on_pick)(urls.iter().collect());
            release_delegate(self);
        }

        #[unsafe(method(documentPickerWasCancelled:))]
        fn cancelled(&self, _c: &UIDocumentPickerViewController) {
            release_delegate(self);
        }
    }
);

thread_local! {
    /// Le sélecteur ne retient pas son délégué : on le garde jusqu'à la fin.
    static LIVE: RefCell<Vec<Retained<PickerDelegate>>> = const { RefCell::new(Vec::new()) };
}

fn release_delegate(d: &PickerDelegate) {
    LIVE.with(|l| l.borrow_mut().retain(|x| !std::ptr::eq(&**x, d)));
}

fn picker_delegate(mtm: MainThreadMarker, f: impl Fn(Vec<Retained<NSURL>>) + 'static) -> Retained<PickerDelegate> {
    let this = PickerDelegate::alloc(mtm).set_ivars(PickerIvars { on_pick: Box::new(f) });
    let d: Retained<PickerDelegate> = unsafe { msg_send![super(this), init] };
    LIVE.with(|l| l.borrow_mut().push(d.clone()));
    d
}

/// « Importer… » : PDF, `.ntb` (et `.note` déclaré) depuis l'app Fichiers, sélection multiple.
pub fn present_import_picker(vc: &UIViewController) {
    let mtm = MainThreadMarker::from(vc);
    let types: Vec<Retained<UTType>> = IMPORT_TYPES.iter().filter_map(|t| UTType::typeWithIdentifier(&ns(t))).collect();
    let picker = UIDocumentPickerViewController::initForOpeningContentTypes_asCopy(UIDocumentPickerViewController::alloc(mtm), &NSArray::from_retained_slice(&types), true);
    picker.setAllowsMultipleSelection(true);
    let weak = objc2::rc::Weak::from_retained(&vc.retain());
    let d = picker_delegate(mtm, move |urls| {
        let mut errors = Vec::new();
        for u in urls {
            if let Err(e) = files::import_any_url(&u, None) {
                errors.push(e);
            }
        }
        if let (false, Some(vc)) = (errors.is_empty(), weak.load()) {
            util::alert(&vc, tk("ios-share-import-incomplet"), &errors.join("\n"));
        }
    });
    picker.setDelegate(Some(ProtocolObject::from_ref(&*d)));
    vc.presentViewController_animated_completion(&picker, true, None);
}

/// « Image depuis Fichiers… » : images insérées dans la note ouverte `handle`.
pub fn present_image_file_picker(vc: &UIViewController, handle: u64, how: super::photos::ImageUse) {
    let mtm = MainThreadMarker::from(vc);
    let types: Vec<Retained<UTType>> = UTType::typeWithIdentifier(&ns(super::photos::IMAGE_TYPE)).into_iter().collect();
    let picker = UIDocumentPickerViewController::initForOpeningContentTypes_asCopy(UIDocumentPickerViewController::alloc(mtm), &NSArray::from_retained_slice(&types), true);
    picker.setAllowsMultipleSelection(true);
    let weak = objc2::rc::Weak::from_retained(&vc.retain());
    let d = picker_delegate(mtm, move |urls| {
        for u in urls {
            let Some(path) = u.path().map(|p| p.to_string()) else { continue };
            let scoped = unsafe { u.startAccessingSecurityScopedResource() };
            let bytes = std::fs::read(&path);
            if scoped {
                unsafe { u.stopAccessingSecurityScopedResource() };
            }
            let name = std::path::Path::new(&path).file_name().and_then(|n| n.to_str()).unwrap_or(tk("ios-common-image")).to_owned();
            let r = bytes.map_err(|e| e.to_string()).and_then(|b| super::photos::use_image(handle, b, &name, None, how));
            if let (Err(e), Some(vc)) = (r, weak.load()) {
                util::alert(&vc, tk("ios-share-image-non-inseree"), &e);
            }
        }
    });
    picker.setDelegate(Some(ProtocolObject::from_ref(&*d)));
    vc.presentViewController_animated_completion(&picker, true, None);
}

/// « Enregistrer dans Fichiers » : exporte puis propose l'emplacement.
pub fn export_to_files(vc: &UIViewController, id: &str, fmt: ExportFormat) {
    let path = match files::export_note(id, fmt) {
        Ok(p) => p,
        Err(e) => return util::alert(vc, tk("ios-common-export-impossible"), &e),
    };
    let mtm = MainThreadMarker::from(vc);
    let urls = NSArray::from_retained_slice(&[files::file_url(&path)]);
    let picker = UIDocumentPickerViewController::initForExportingURLs_asCopy(UIDocumentPickerViewController::alloc(mtm), &urls, true);
    vc.presentViewController_animated_completion(&picker, true, None);
}

// ------------------------------------------------------------------ glisser-déposer de fichiers

/// Exécute `f` sur le thread principal et attend son résultat (les rappels de `NSItemProvider`
/// arrivent sur une file quelconque ; l'état de Dowze Note vit sur le thread principal).
fn on_main_sync<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> R {
    if MainThreadMarker::new().is_some() {
        return f();
    }
    let out = std::sync::Arc::new(std::sync::Mutex::new(None));
    let o = out.clone();
    dispatch2::DispatchQueue::main().exec_sync(move || {
        *o.lock().unwrap() = Some(f());
    });
    let r = out.lock().unwrap().take().expect("résultat");
    r
}

/// Rappel de fin d'une représentation fichier (`URL`, ouverte sur place, erreur).
type FileDone = block2::DynBlock<dyn Fn(*mut NSURL, Bool, *mut NSError)>;

/// Représentation fichier `.ntb` d'une note glissée vers une autre app.
pub fn register_note_file(provider: &NSItemProvider, id: &str) {
    let id = id.to_owned();
    let handler = RcBlock::new(move |done: NonNull<FileDone>| -> *mut NSProgress {
        let id = id.clone();
        let path = on_main_sync(move || files::export_note(&id, ExportFormat::Ntb).ok());
        let done = unsafe { done.as_ref() };
        match path {
            Some(p) => {
                let url = files::file_url(&p);
                done.call((Retained::as_ptr(&url) as *mut NSURL, Bool::NO, std::ptr::null_mut()));
            }
            None => done.call((std::ptr::null_mut(), Bool::NO, std::ptr::null_mut())),
        }
        std::ptr::null_mut()
    });
    unsafe { provider.registerFileRepresentationForTypeIdentifier_fileOptions_visibility_loadHandler(&ns(uti(ExportFormat::Ntb)), NSItemProviderFileOptions::empty(), NSItemProviderRepresentationVisibility::All, &handler) };
}

/// Fichier déposé depuis une autre app : copie lue dans le rappel (l'URL n'est valable que
/// pendant celui-ci), puis import sur le thread principal.
pub fn import_from_provider(provider: &NSItemProvider) {
    let Some(t) = IMPORT_TYPES.iter().find(|t| provider.hasItemConformingToTypeIdentifier(&ns(t))) else { return };
    let ext = match *t {
        "com.adobe.pdf" => "pdf",
        "ch.dowzenote.ntb" => "ntb",
        "public.image" => "png",
        "public.comma-separated-values-text" => "csv",
        "public.tab-separated-values-text" => "tsv",
        "public.plain-text" => "txt",
        "ch.dowzenote.apkg" => "apkg",
        "public.zip-archive" => "zip",
        _ => "note",
    };
    let suggested = provider.suggestedName().map(|s| s.to_string()).unwrap_or_else(|| "Document".into());
    let block = RcBlock::new(move |url: *mut NSURL, _err: *mut NSError| {
        let Some(url) = (unsafe { url.as_ref() }) else { return };
        let Some(path) = url.path().map(|p| p.to_string()) else { return };
        let Ok(bytes) = std::fs::read(&path) else { return };
        let name = if suggested.to_ascii_lowercase().ends_with(&format!(".{ext}")) { suggested.clone() } else { format!("{suggested}.{ext}") };
        dispatch2::DispatchQueue::main().exec_async(move || {
            if let Err(e) = files::import_any(bytes, &name, None) {
                log::warn!("dowze-note: import déposé : {e}");
            }
        });
    });
    let _ = unsafe { provider.loadFileRepresentationForTypeIdentifier_completionHandler(&ns(t), &block) };
}

/// « Importer des cartes… » : TXT, CSV, `.apkg` dans la note `handle` (le panneau appelant est
/// rechargé s'il s'agit d'une liste).
pub fn present_study_import(vc: &UIViewController, handle: u64) {
    let mtm = MainThreadMarker::from(vc);
    let types: Vec<Retained<UTType>> = ["public.plain-text", "public.comma-separated-values-text", "public.tab-separated-values-text", "ch.dowzenote.apkg"].iter().filter_map(|t| UTType::typeWithIdentifier(&ns(t))).collect();
    let picker = UIDocumentPickerViewController::initForOpeningContentTypes_asCopy(UIDocumentPickerViewController::alloc(mtm), &NSArray::from_retained_slice(&types), true);
    let weak = objc2::rc::Weak::from_retained(&vc.retain());
    let d = picker_delegate(mtm, move |urls| {
        for u in urls {
            let r = files::import_any_url(&u, Some(handle));
            if let Some(vc) = weak.load() {
                if let Err(e) = r {
                    util::alert(&vc, tk("ios-share-import-cartes"), &e);
                }
                if let Some(l) = vc.downcast_ref::<super::list_panel::ListPanel>() {
                    l.reload();
                }
            }
        }
    });
    picker.setDelegate(Some(ProtocolObject::from_ref(&*d)));
    vc.presentViewController_animated_completion(&picker, true, None);
}

/// Choisit un fichier (types UTI `types`) et rend son nom et ses octets.
pub fn pick_file(vc: &UIViewController, types: &[&str], f: impl Fn(String, Vec<u8>) + 'static) {
    let mtm = MainThreadMarker::from(vc);
    let types: Vec<Retained<UTType>> = types.iter().filter_map(|t| UTType::typeWithIdentifier(&ns(t))).collect();
    let picker = UIDocumentPickerViewController::initForOpeningContentTypes_asCopy(UIDocumentPickerViewController::alloc(mtm), &NSArray::from_retained_slice(&types), true);
    let weak = objc2::rc::Weak::from_retained(&vc.retain());
    let d = picker_delegate(mtm, move |urls| {
        let Some(u) = urls.into_iter().next() else { return };
        let Some(path) = u.path().map(|p| p.to_string()) else { return };
        let scoped = unsafe { u.startAccessingSecurityScopedResource() };
        let bytes = std::fs::read(&path);
        if scoped {
            unsafe { u.stopAccessingSecurityScopedResource() };
        }
        let name = std::path::Path::new(&path).file_name().and_then(|n| n.to_str()).unwrap_or("document").to_owned();
        match bytes {
            Ok(b) => f(name, b),
            Err(e) => {
                if let Some(vc) = weak.load() {
                    util::alert(&vc, tk("ios-share-lecture-impossible"), &e.to_string());
                }
            }
        }
    });
    picker.setDelegate(Some(ProtocolObject::from_ref(&*d)));
    vc.presentViewController_animated_completion(&picker, true, None);
}
