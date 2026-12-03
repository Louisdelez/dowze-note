//! macOS : détection du paquet `.app` et réception des fichiers / URL ouverts par l'OS.
//!
//! Sous macOS, un double clic sur un `.ntb`, « Ouvrir avec Dowze Note » ou un lien `dowze-note://`
//! n'arrivent **pas** dans `argv` : AppKit les livre par Apple Event (`odoc`, `GURL`) au
//! délégué de `NSApplication`, méthode `application:openURLs:`. Le délégué est celui de winit
//! (`WinitApplicationDelegate`, winit 0.30 utilisé par Slint 1.18), qui ne l'implémente pas ;
//! [`install_open_handler`] l'ajoute à sa classe (runtime Objective-C, `class_addMethod`).
//!
//! Moment : **après** la création de l'`EventLoop` winit (donc après le premier
//! `MainWindow::new()` de Slint, qui pose le délégué) et **avant** `run()`, pour recevoir
//! aussi le document qui a lancé l'app (livré juste après `applicationDidFinishLaunching`).

use std::sync::Mutex;

use objc2::runtime::{AnyClass, AnyObject, Sel};
use objc2::sel;
use objc2_app_kit::NSApplication;
use objc2_foundation::{MainThreadMarker, NSArray, NSBundle, NSURL};

use crate::launch::{parse_url, FileKind, LaunchItem, LaunchRequest, LaunchSource, OpenFile};
use crate::{Error, EventSink, Result, SysEvent};

/// Vrai si le processus tourne depuis un paquet `.app` muni d'un identifiant (condition de
/// `UNUserNotificationCenter`, de `SMAppService` et des Apple Events de documents).
pub fn is_bundled() -> bool {
    let bundle = NSBundle::mainBundle();
    bundle.bundleIdentifier().is_some() && bundle.bundlePath().to_string().ends_with(".app")
}

static OPEN_TARGET: Mutex<Option<(EventSink, String)>> = Mutex::new(None);

/// Ajoute `application:openURLs:` au délégué de `NSApp` ; chaque ouverture devient un
/// [`SysEvent::Launch`] (source [`LaunchSource::OsOpen`]). Rappelable (remplace la
/// destination). Erreur si le délégué n'existe pas encore, ou s'il gère déjà cette méthode
/// lui-même (version future de winit : utiliser alors son API).
pub fn install_open_handler(sink: EventSink, url_scheme: &str) -> Result<()> {
    let mtm = MainThreadMarker::new().ok_or(Error::NotMainThread)?;
    *OPEN_TARGET.lock().map_err(Error::platform)? = Some((sink, url_scheme.to_string()));
    let app = NSApplication::sharedApplication(mtm);
    let delegate = app.delegate().ok_or_else(|| {
        Error::platform("NSApp n'a pas encore de délégué : créer d'abord la fenêtre Slint / l'EventLoop winit")
    })?;
    let obj: &AnyObject = delegate.as_ref();
    let cls: &AnyClass = obj.class();
    let sel = sel!(application:openURLs:);
    if let Some(m) = cls.instance_method(sel) {
        // Déjà posée par nous (second appel) ?
        let ours: objc2::runtime::Imp = open_urls_imp();
        if m.implementation() as usize == ours as usize {
            return Ok(());
        }
        return Err(Error::Unsupported(format!("{} implémente déjà application:openURLs:", cls.name().to_string_lossy())));
    }
    // SAFETY: classe Objective-C valide ; signature `v@:@@` conforme à la fonction ; ajouter une
    // méthode absente à une classe enregistrée est autorisé par le runtime.
    let added = unsafe {
        objc2::ffi::class_addMethod(cls as *const AnyClass as *mut AnyClass, sel, open_urls_imp(), c"v@:@@".as_ptr())
    };
    if added.as_bool() {
        log::info!("dowze-note-sys: application:openURLs: ajouté à {}", cls.name().to_string_lossy());
        Ok(())
    } else {
        Err(Error::platform("class_addMethod a échoué"))
    }
}

fn open_urls_imp() -> objc2::runtime::Imp {
    type OpenUrls = unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject, *mut NSArray<NSURL>);
    let f: OpenUrls = open_urls;
    // SAFETY: le runtime appelle l'IMP avec la signature déclarée (`v@:@@`).
    unsafe { std::mem::transmute::<OpenUrls, objc2::runtime::Imp>(f) }
}

unsafe extern "C-unwind" fn open_urls(_this: *mut AnyObject, _cmd: Sel, _app: *mut AnyObject, urls: *mut NSArray<NSURL>) {
    // SAFETY: AppKit passe un NSArray<NSURL> valide pour la durée de l'appel (ou nil).
    let Some(urls) = (unsafe { urls.as_ref() }) else { return };
    let Some((sink, scheme)) = OPEN_TARGET.lock().ok().and_then(|t| t.clone()) else { return };
    let items = urls_to_items(urls, &scheme);
    if !items.is_empty() {
        sink.emit(SysEvent::Launch(LaunchRequest { items, opened_at_login: false, source: LaunchSource::OsOpen }));
    }
}

fn urls_to_items(urls: &NSArray<NSURL>, scheme: &str) -> Vec<LaunchItem> {
    let mut items = Vec::new();
    for url in urls.iter() {
        if url.isFileURL() {
            if let Some(path) = url.path() {
                let path = std::path::PathBuf::from(path.to_string());
                items.push(LaunchItem::File(OpenFile { kind: FileKind::from_path(&path), path }));
            }
        } else if let Some(s) = url.absoluteString() {
            match parse_url(&s.to_string(), scheme) {
                Some(item) => items.push(item),
                None => log::info!("dowze-note-sys: URL ignorée : {s}"),
            }
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use objc2_foundation::NSString;

    use super::*;

    #[test]
    fn unbundled_test_binary() {
        assert!(!is_bundled());
    }

    #[test]
    fn urls_conversion() {
        let file = NSURL::fileURLWithPath(&NSString::from_str("/tmp/cours de maths.ntb"));
        let link = NSURL::URLWithString(&NSString::from_str("dowze-note://note/0123456789abcdefgh")).unwrap();
        let other = NSURL::URLWithString(&NSString::from_str("https://example.com")).unwrap();
        let arr = NSArray::from_retained_slice(&[file, link, other]);
        let items = urls_to_items(&arr, "dowze-note");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0], LaunchItem::File(OpenFile { path: "/tmp/cours de maths.ntb".into(), kind: FileKind::Ntb }));
        assert!(matches!(&items[1], LaunchItem::Note(n) if n.id == "0123456789abcdefgh"));
    }
}
