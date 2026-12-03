//! Fichiers : sélecteur et glisser-déposer (import PDF, images, `.ntb`, `.note`), export PDF
//! et `.ntb`, impression, mise à jour de l'application (service worker).

use nb_app::store::{LibraryStore, NoteStore};
use nb_app::types::{id_of, new_uuid, uuid_of, Id};
use nb_model::ids::SiteId;
use nb_model::note::{Note, NoteHeader};
use nb_store::NoteSummary;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::core::{self, with};
use crate::util::{document, window};

/// Destination d'un import.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// Nouvelle note dans la collection courante.
    Library,
    /// Nouvelle note dans un dossier.
    Folder(Id),
    /// Dans la note ouverte (pages PDF ajoutées, image posée sur la page).
    Note,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    Pdf,
    Ntb,
    Markdown,
    Rtf,
    Txt,
    Png,
    Jpeg,
}

const ACCEPT: &str = ".pdf,.ntb,.note,image/*,application/pdf";

fn ext_of(name: &str) -> String {
    name.rsplit('.').next().unwrap_or("").to_ascii_lowercase()
}

fn mime_of(name: &str, given: &str) -> String {
    if !given.is_empty() {
        return given.to_string();
    }
    match ext_of(name).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "heic" => "image/heic",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
    .into()
}

/// Ouvre le sélecteur de fichiers.
pub fn pick_files(target: Target) {
    let Ok(el) = document().create_element("input") else { return };
    let input: web_sys::HtmlInputElement = el.unchecked_into();
    input.set_type("file");
    input.set_multiple(target != Target::Note);
    input.set_accept(ACCEPT);
    let _ = input.style().set_property("display", "none");
    let i2 = input.clone();
    let cb = Closure::once_into_js(move || {
        let files = i2.files().map(|l| (0..l.length()).filter_map(|i| l.get(i)).collect::<Vec<_>>()).unwrap_or_default();
        i2.remove();
        wasm_bindgen_futures::spawn_local(import_files(files, target));
    });
    input.set_onchange(Some(cb.unchecked_ref()));
    let _ = document().body().map(|b| b.append_child(&input));
    input.click();
}

/// Importe des fichiers (un toast par lot, erreurs regroupées).
pub async fn import_files(files: Vec<web_sys::File>, target: Target) {
    if files.is_empty() {
        return;
    }
    if with(|c| c.read_only()) {
        core::toast(crate::util::t("web-core-encre-ouverte-ecriture-autre"));
        return;
    }
    let n = files.len();
    let mut done: Vec<String> = Vec::new();
    let mut errors: Vec<String> = Vec::new();
    for (i, f) in files.iter().enumerate() {
        let name = f.name();
        with(|c| c.busy = Some(if n > 1 { crate::util::tf("web-io-import", &[("name", name.to_string()), ("v1", format!("{}", i + 1)), ("n", n.to_string())]) } else { crate::util::tf("web-io-import-2", &[("name", name.to_string())]) }));
        core::refresh();
        // Laisse le navigateur afficher l'indicateur avant le travail synchrone.
        sleep(30).await;
        let t0 = crate::util::perf_now();
        let r = match crate::util::read_file(f).await {
            Ok(bytes) => import_bytes(bytes, &name, &mime_of(&name, &f.type_()), target.clone()).await,
            Err(e) => Err(e),
        };
        log::info!("import de {name} : {:.0} ms", crate::util::perf_now() - t0);
        match r {
            Ok(t) => done.push(t),
            Err(e) => errors.push(format!("{name} : {e}")),
        }
    }
    with(|c| c.busy = None);
    if !errors.is_empty() {
        core::error(&{crate::util::t("web-io-import-incomplet")}, errors.join("\n"));
    } else if done.len() == 1 {
        core::toast(crate::util::tf("web-io-importe", &[("v0", format!("{}", done[0]))]));
    } else {
        core::toast(crate::util::tn("web-io-fichiers-importes", &[("len", crate::util::Arg::from(done.len()))]));
    }
    core::after_edit();
}

/// Importe des octets (aussi exposé pour les tests : `dowzeNote.importBytes(nom, octets)`).
pub async fn import_bytes(bytes: Vec<u8>, name: &str, mime: &str, target: Target) -> Result<String, String> {
    let ext = ext_of(name);
    if let Target::Folder(f) = &target {
        let f = f.clone();
        with(|c| c.lib.select_collection(nb_app::library::Collection::Folder(f)));
    }
    let into_note = target == Target::Note && with(|c| c.session.is_some());
    match ext.as_str() {
        "pdf" => {
            if into_note {
                let wb = with(|c| c.session.as_ref().map(|s| s.ed.layout == nb_app::types::Layout::Whiteboard).unwrap_or(false));
                if wb {
                    return Err({crate::util::t("web-io-documents-ne-peuvent-encore")}.into());
                }
                let n = crate::pdfimport::insert_into_open_note(bytes, name).await?;
                crate::canvas::attach_note();
                crate::util::set_timeout(500, crate::recognize::ocr_open_note);
                Ok(crate::util::tn("web-io-pages-ajoutees", &[("name", crate::util::Arg::from(name.to_string())), ("n", crate::util::Arg::from(n))]))
            } else {
                let id = crate::pdfimport::import_as_note(bytes, name).await?;
                Ok(title_of(&id))
            }
        }
        "ntb" => {
            let imp = nb_app::ntb::read_ntb(&bytes, name)?;
            let id = with(|c| nb_app::ntb::store_imported(&mut c.lib, imp))?;
            Ok(title_of(&id))
        }
        "note" => {
            // Décodeur des notes iOS dans le module chargé à la demande (`pkg-export`).
            prepare_exporter().await;
            let v = legacy_note_module(&bytes, name, nb_app::now_ms() as f64).await.map_err(|e| e.as_string().unwrap_or_else(|| format!("{e:?}")))?;
            let raw = js_sys::Uint8Array::new(&v).to_vec();
            let (ops, assets, legacy, created): (Vec<nb_model::op::Op>, Vec<Vec<u8>>, Option<nb_model::ids::Uuid>, i64) = postcard::from_bytes(&raw).map_err(|e| {crate::util::tf("web-io-note-ios-illisible", &[("e", e.to_string())])})?;
            let id = new_uuid();
            let mut n = Note::new(NoteHeader { note_id: id, created_at: created, ..Default::default() }, SiteId(0));
            n.receive_all(ops.iter().cloned());
            let st = n.state();
            let title = st.metadata.title.value.trim().to_string();
            let mut summary = NoteSummary::new(id, nb_model::ids::Uuid(0), if title.is_empty() { name.trim_end_matches(".note").to_string() } else { title }, created.max(1));
            summary.updated_at = ops.iter().map(|o| o.client_time).max().unwrap_or_else(nb_app::now_ms);
            summary.page_count = st.page_count() as u32;
            summary.legacy_note_id = legacy;
            for a in &assets {
                let mime = if a.starts_with(b"%PDF") { "application/pdf" } else { nb_app::images::sniff_mime(a).unwrap_or("application/octet-stream") };
                let _ = with(|c| c.lib.store.put_asset(a, mime));
            }
            let imp = nb_app::ntb::Imported { summary, ops, thumbnail: None, assets };
            let id = with(|c| nb_app::ntb::store_imported(&mut c.lib, imp))?;
            Ok(title_of(&id))
        }
        _ if mime.starts_with("image/") || matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "heic") => {
            let (w, h) = nb_app::images::dimensions(&bytes).ok_or(crate::util::t("web-io-image-illisible-png-jpeg"))?;
            let hash = with(|c| c.lib.store.put_asset(&bytes, mime)).map_err(|e| e.to_string())?;
            let img = nb_model::values::ImageAsset {
                meta: nb_model::values::AssetMeta { hash, file_name: name.to_string(), mime_type: mime.to_string(), file_size: bytes.len() as u64 },
                pixel_size: nb_model::values::Size::new(w as f32, h as f32),
            };
            if into_note {
                with(|c| {
                    let s = c.session.as_mut().ok_or(crate::util::t("web-io-aucune-note-ouverte"))?;
                    nb_app::images::insert_image(&mut s.ed, &c.lib.store, &bytes, name)?;
                    s.ed.flush(&c.lib.store);
                    Ok::<(), String>(())
                })?;
                crate::util::set_timeout(500, crate::recognize::ocr_open_note);
                Ok(name.to_string())
            } else {
                let id = with(|c| -> Result<Id, String> {
                    let uid = new_uuid();
                    let now = nb_app::now_ms();
                    let mut note = Note::new(NoteHeader { note_id: uid, created_at: now, ..Default::default() }, SiteId(0));
                    note.set_time(now);
                    let title = name.rsplit_once('.').map(|(a, _)| a).unwrap_or(name).to_string();
                    note.commit(nb_model::op::Payload::SetMetadata(Box::new(nb_model::entities::MetadataPatch { title: Some(title.clone()), ..Default::default() })));
                    nb_pdf::import::images_to_pages(&mut note, None, &[img], &nb_pdf::import::ImagePagesOptions::default());
                    let ops: Vec<_> = note.log().iter().cloned().collect();
                    c.lib.store.append_ops(uid, ops).map_err(|e| e.to_string())?;
                    let mut s = NoteSummary::new(uid, c.lib.workspace, title, now);
                    s.page_count = note.state().page_count() as u32;
                    c.lib.add_imported(s).map_err(|e| e.to_string())
                })?;
                Ok(title_of(&id))
            }
        }
        _ => Err({crate::util::t("web-io-format-non-pris-charge")}.into()),
    }
}

fn title_of(id: &str) -> String {
    with(|c| c.lib.view().notes.into_iter().find(|n| n.id == id).map(|n| n.title).unwrap_or_else(|| "note".into()))
}

async fn sleep(ms: i32) {
    let p = js_sys::Promise::new(&mut |res, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&res, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(p).await;
}

/// Glisser-déposer de fichiers du système sur la fenêtre (superposition « déposer pour importer »).
pub fn install_drop() {
    let has_files = |e: &web_sys::DragEvent| e.data_transfer().map(|d| d.types().iter().any(|t| t.as_string().as_deref() == Some(&{crate::util::t("web-io-files")}))).unwrap_or(false);
    let over = Closure::<dyn FnMut(web_sys::DragEvent)>::new(move |e: web_sys::DragEvent| {
        if !has_files(&e) {
            return;
        }
        e.prevent_default();
        if let Some(d) = e.data_transfer() {
            d.set_drop_effect("copy");
        }
        if !with(|c| c.drop_overlay) {
            with(|c| c.drop_overlay = true);
            core::refresh();
        }
    });
    let w = window();
    let _ = w.add_event_listener_with_callback("dragover", over.as_ref().unchecked_ref());
    over.forget();
    let leave = Closure::<dyn FnMut(web_sys::DragEvent)>::new(move |e: web_sys::DragEvent| {
        // Sortie de la fenêtre seulement (relatedTarget nul).
        if e.related_target().is_none() {
            with(|c| c.drop_overlay = false);
            core::refresh();
        }
    });
    let _ = w.add_event_listener_with_callback("dragleave", leave.as_ref().unchecked_ref());
    leave.forget();
    let drop = Closure::<dyn FnMut(web_sys::DragEvent)>::new(move |e: web_sys::DragEvent| {
        with(|c| c.drop_overlay = false);
        let Some(dt) = e.data_transfer() else { return };
        let Some(list) = dt.files() else { return };
        if list.length() == 0 {
            core::refresh();
            return;
        }
        e.prevent_default();
        let files: Vec<web_sys::File> = (0..list.length()).filter_map(|i| list.get(i)).collect();
        let target = if with(|c| c.screen == core::Screen::Editor) { Target::Note } else { Target::Library };
        wasm_bindgen_futures::spawn_local(import_files(files, target));
    });
    let _ = w.add_event_listener_with_callback("drop", drop.as_ref().unchecked_ref());
    drop.forget();
    // Crochet de test : dowzeNote.importBytes(nom, Uint8Array[, "note"]).
    let hook = Closure::<dyn Fn(String, js_sys::Uint8Array, JsValue) -> js_sys::Promise>::new(|name: String, data: js_sys::Uint8Array, into: JsValue| {
        let bytes = data.to_vec();
        let target = if into.as_string().as_deref() == Some("note") { Target::Note } else { Target::Library };
        wasm_bindgen_futures::future_to_promise(async move {
            let t0 = crate::util::perf_now();
            let mime = mime_of(&name, "");
            let r = import_bytes(bytes, &name, &mime, target).await;
            core::after_edit();
            match r {
                Ok(t) => Ok(JsValue::from_str(&format!("{t} ({:.0} ms)", crate::util::perf_now() - t0))),
                Err(e) => Err(JsValue::from_str(&e)),
            }
        })
    });
    crate::util::expose("importBytes", hook.as_ref());
    hook.forget();
    // Crochet de test : dowzeNote.exportTest("pdf" | "ntb" | "md" | "rtf" | "txt" | "png" | "jpeg")
    // → taille et durée, sans téléchargement.
    let ex = Closure::<dyn Fn(String) -> js_sys::Promise>::new(|k: String| {
        let kind = match k.as_str() {
            "ntb" => ExportKind::Ntb,
            "md" => ExportKind::Markdown,
            "rtf" => ExportKind::Rtf,
            "txt" => ExportKind::Txt,
            "png" => ExportKind::Png,
            "jpeg" => ExportKind::Jpeg,
            _ => ExportKind::Pdf,
        };
        wasm_bindgen_futures::future_to_promise(async move {
            let t0 = crate::util::perf_now();
            let r = match current_note() {
                Ok(n) => export_files(&n, kind).await,
                Err(e) => Err(e),
            };
            Ok(JsValue::from_str(&match r {
                Ok(files) => files
                    .iter()
                    .map(|(b, name, _)| format!("{name} : {} octets en {:.0} ms ; début {:?}", b.len(), crate::util::perf_now() - t0, String::from_utf8_lossy(&b[..b.len().min(if matches!(kind, ExportKind::Markdown | ExportKind::Txt | ExportKind::Rtf) { 60 } else { 5 })])))
                    .collect::<Vec<_>>()
                    .join(" | "),
                Err(e) => format!("erreur : {e}"),
            }))
        })
    });
    crate::util::expose("exportTest", ex.as_ref());
    ex.forget();
}

fn safe_name(t: &str) -> String {
    let s: String = t.chars().map(|c| if "/\\:*?\"<>|".contains(c) { '-' } else { c }).collect();
    if s.trim().is_empty() {
        {crate::util::t("web-io-note")}.into()
    } else {
        s.trim().to_string()
    }
}

#[wasm_bindgen(inline_js = r#"
let exporter = null;
async function load() {
  if (!exporter) {
    const base = document.baseURI;
    const m = await import(new URL("pkg-export/dowze_note_export.js", base).href);
    await m.default({ module_or_path: new URL("pkg-export/dowze_note_export_bg.wasm", base) });
    exporter = m;
  }
  return exporter;
}
// Catalogues de la page transmis une fois au module (nb-app `i18n-runtime`), puis la langue.
let exporterLocale = null;
export function export_locale_pending(locale) {
  return exporterLocale !== locale;
}
export async function export_locale_module(locale, catalogs) {
  const m = await load();
  for (const [l, ns, text] of catalogs) {
    try { m.add_catalog(l, ns, text); } catch (e) { console.warn("export : catalogue", ns, l, e); }
  }
  m.set_locale(locale);
  exporterLocale = locale;
}
export async function export_pdf_module(snapshot, assets) {
  return (await load()).export_pdf(snapshot, assets);
}
export async function export_images_module(snapshot, assets, jpeg) {
  return (await load()).export_images(snapshot, assets, jpeg);
}
export async function legacy_note_module(bytes, name, now) {
  return (await load()).import_legacy_note(bytes, name, now);
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn export_pdf_module(snapshot: &[u8], assets: js_sys::Array) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn export_images_module(snapshot: &[u8], assets: js_sys::Array, jpeg: bool) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch)]
    async fn legacy_note_module(bytes: &[u8], name: &str, now: f64) -> Result<JsValue, JsValue>;
    fn export_locale_pending(locale: &str) -> bool;
    #[wasm_bindgen(catch)]
    async fn export_locale_module(locale: &str, catalogs: js_sys::Array) -> Result<JsValue, JsValue>;
}

/// Avant un appel au module d'export : ses catalogues et sa langue (ceux de la page).
async fn prepare_exporter() {
    let locale = nb_app::i18n::locale();
    if !export_locale_pending(locale) {
        return;
    }
    let list = js_sys::Array::new();
    for (l, ns) in nb_app::i18n::loaded_catalogs() {
        if let Some(text) = nb_app::i18n::catalog_text(l, ns) {
            list.push(&js_sys::Array::of3(&JsValue::from_str(l), &JsValue::from_str(ns), &JsValue::from_str(text)));
        }
    }
    if let Err(e) = export_locale_module(locale, list).await {
        log::warn!("module d'export : langue non transmise ({e:?})");
    }
}

/// Assets cités par une note (PDF des fonds de page, images des blocs).
fn note_assets(note: &Note) -> js_sys::Array {
    let st = note.state();
    let mut hashes = std::collections::BTreeSet::new();
    for p in st.pages() {
        if let Some(src) = &p.props.background.value.pdf {
            hashes.insert(src.meta.hash);
        }
    }
    for e in st.live_entities() {
        if let nb_model::entities::EntityBody::Block(b) = &e.body {
            if let Some(img) = &b.state.image.value {
                hashes.insert(img.meta.hash);
            }
        }
    }
    let arr = js_sys::Array::new();
    for h in hashes {
        if let Some(bytes) = with(|c| c.lib.store.asset(&h).ok().flatten()) {
            arr.push(&js_sys::Uint8Array::from(bytes.as_slice()));
        }
    }
    arr
}

/// Export d'une note en fichiers (un seul, sauf les images : une par page). PDF et images
/// passent par le module `pkg-export` chargé à la première demande.
async fn export_files(note: &Note, kind: ExportKind) -> Result<Vec<(Vec<u8>, String, String)>, String> {
    match kind {
        ExportKind::Png | ExportKind::Jpeg => {
            let snap = note.snapshot_bytes();
            prepare_exporter().await;
            let v = export_images_module(&snap, note_assets(note), kind == ExportKind::Jpeg).await.map_err(|e| e.as_string().unwrap_or_else(|| format!("{e:?}")))?;
            let mime = if kind == ExportKind::Jpeg { "image/jpeg" } else { "image/png" };
            Ok(js_sys::Array::from(&v)
                .iter()
                .map(|pair| {
                    let pair = js_sys::Array::from(&pair);
                    (js_sys::Uint8Array::new(&pair.get(1)).to_vec(), pair.get(0).as_string().unwrap_or_default(), mime.to_string())
                })
                .collect())
        }
        ExportKind::Markdown | ExportKind::Rtf | ExportKind::Txt => {
            let fmt = match kind {
                ExportKind::Markdown => nb_app::formats::TextFormat::Markdown,
                ExportKind::Rtf => nb_app::formats::TextFormat::Rtf,
                _ => nb_app::formats::TextFormat::Plain,
            };
            let f = nb_app::formats::export_text(note.state(), fmt);
            Ok(vec![(f.bytes, f.file_name, f.mime)])
        }
        _ => export_note(note, kind).await.map(|(b, n, m)| vec![(b, n, m.to_string())]),
    }
}

/// Export d'une note. Le PDF passe par le module `pkg-export` chargé à la première demande.
async fn export_note(note: &Note, kind: ExportKind) -> Result<(Vec<u8>, String, &'static str), String> {
    let title = safe_name(&note.state().metadata.title.value);
    match kind {
        ExportKind::Pdf => {
            let snap = note.snapshot_bytes();
            prepare_exporter().await;
            let v = export_pdf_module(&snap, note_assets(note)).await.map_err(|e| e.as_string().unwrap_or_else(|| format!("{e:?}")))?;
            let bytes = js_sys::Uint8Array::new(&v).to_vec();
            Ok((bytes, format!("{title}.pdf"), "application/pdf"))
        }
        ExportKind::Ntb => {
            let thumb = uuid_of(&id_of(note.header().note_id)).and_then(|u| with(|c| c.lib.store.thumbnail(u).ok().flatten()));
            let bytes = nb_app::ntb::write_ntb(note, thumb)?;
            Ok((bytes, format!("{title}.ntb"), "application/octet-stream"))
        }
        _ => Err({crate::util::t("web-io-format-non-pris-charge-2")}.into()),
    }
}

fn current_note() -> Result<Note, String> {
    with(|c| c.session.as_ref().map(|s| s.ed.note.clone())).ok_or_else(|| {crate::util::t("web-io-aucune-note-ouverte")}.to_string())
}

/// Exporte la note ouverte.
pub fn export_current(kind: ExportKind) {
    with(|c| c.busy = Some({crate::util::t("web-io-export")}.into()));
    core::refresh();
    wasm_bindgen_futures::spawn_local(async move {
        let t0 = crate::util::perf_now();
        let r = match current_note() {
            Ok(n) => export_files(&n, kind).await,
            Err(e) => Err(e),
        };
        with(|c| c.busy = None);
        match r {
            Ok(files) => {
                let n = files.len();
                for (b, name, mime) in &files {
                    log::info!("export {name} : {} octets en {:.0} ms", b.len(), crate::util::perf_now() - t0);
                    crate::util::download(b, name, mime);
                }
                core::toast(if n == 1 { crate::util::tf("web-io-exporte", &[("v0", format!("{}", files[0].1))]) } else { crate::util::tn("web-io-fichiers-exportes", &[("n", crate::util::Arg::from(n))]) });
            }
            Err(e) => core::error(&{crate::util::t("web-io-export-impossible")}, e),
        }
    });
}

/// Exporte des notes de la bibliothèque (un fichier par note).
pub fn export_notes(ids: Vec<Id>, kind: ExportKind) {
    with(|c| c.busy = Some({crate::util::t("web-io-export")}.into()));
    core::refresh();
    wasm_bindgen_futures::spawn_local(async move {
        let mut errs = Vec::new();
        for id in &ids {
            let note = with(|c| {
                let u = uuid_of(id).ok_or(crate::util::t("web-core-identifiant-invalide"))?;
                let site = NoteStore::allocate_site(&c.lib.store);
                NoteStore::open_note(&c.lib.store, u, site).map_err(|e| e.to_string())
            });
            let r = match note {
                Ok(n) => export_files(&n, kind).await,
                Err(e) => Err(e),
            };
            match r {
                Ok(files) => {
                    for (b, name, mime) in files {
                        crate::util::download(&b, &name, &mime);
                    }
                }
                Err(e) => errs.push(e),
            }
        }
        with(|c| c.busy = None);
        if errs.is_empty() {
            core::toast(if ids.len() == 1 { {crate::util::t("web-io-note-exportee")}.to_string() } else { crate::util::tn("web-io-notes-exportees", &[("len", crate::util::Arg::from(ids.len()))]) });
        } else {
            core::error(&{crate::util::t("web-io-export-incomplet")}, errs.join("\n"));
        }
    });
}

/// Imprime la note ouverte (PDF dans un cadre caché, puis impression du navigateur).
pub fn print_current() {
    wasm_bindgen_futures::spawn_local(async move {
        let r = match current_note() {
            Ok(n) => export_note(&n, ExportKind::Pdf).await,
            Err(e) => Err(e),
        };
        match r {
            Ok((b, _, mime)) => {
                let Some(url) = crate::util::object_url(&b, mime) else { return };
                let Ok(f) = document().create_element("iframe") else { return };
                let _ = f.set_attribute("style", "position:fixed;right:0;bottom:0;width:1px;height:1px;border:0;opacity:0");
                let _ = f.set_attribute("src", &url);
                let f2 = f.clone();
                let onload = Closure::once_into_js(move || {
                    if let Ok(fr) = f2.dyn_into::<web_sys::HtmlIFrameElement>() {
                        if let Some(w) = fr.content_window() {
                            let _ = w.print();
                        }
                    }
                });
                let _ = js_sys::Reflect::set(&f, &"onload".into(), &onload);
                let _ = document().body().map(|b| b.append_child(&f));
                crate::util::set_timeout(120_000, move || {
                    f.remove();
                    let _ = web_sys::Url::revoke_object_url(&url);
                });
            }
            Err(e) => core::error(&{crate::util::t("web-io-impression-impossible")}, e),
        }
    });
}

/// Service worker : nouvelle version prête (événement émis par `boot.mjs`).
pub fn install_update_listener() {
    let cb = Closure::<dyn FnMut()>::new(|| {
        with(|c| c.update_ready = true);
        core::refresh();
    });
    let _ = window().add_event_listener_with_callback("dowze-note-update", cb.as_ref().unchecked_ref());
    cb.forget();
    if js_sys::Reflect::get(&window(), &"__dowzeNoteUpdateReady".into()).map(|v| v.is_truthy()).unwrap_or(false) {
        with(|c| c.update_ready = true);
    }
    // Hors ligne / en ligne : la ligne d'état de la barre latérale change.
    for ev in ["online", "offline"] {
        let cb = Closure::<dyn FnMut()>::new(core::refresh);
        let _ = window().add_event_listener_with_callback(ev, cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

/// Active la nouvelle version (le service worker en attente prend la main, puis rechargement).
pub fn apply_update() {
    core::before_hide();
    if let Some(p) = crate::persist::get() {
        p.flush_now();
    }
    if let Ok(f) = js_sys::Reflect::get(&window(), &"__dowzeNoteApplyUpdate".into()) {
        if let Some(f) = f.dyn_ref::<js_sys::Function>() {
            let _ = f.call0(&JsValue::NULL);
        }
    }
}

/// Archive de toute la bibliothèque (zip : notes `.ntb`, dossiers, réglages).
pub fn export_library() {
    with(|c| c.busy = Some({crate::util::t("web-io-archive-bibliotheque")}.into()));
    core::refresh();
    crate::util::set_timeout(30, || {
        let r = with(|c| nb_app::formats::export_library(&c.lib.store, nb_app::now_ms()));
        with(|c| c.busy = None);
        match r {
            Ok(f) => {
                crate::util::download(&f.bytes, &f.file_name, &f.mime);
                core::toast(crate::util::tf("web-io-archive-exportee-ko", &[("v0", format!("{}", f.bytes.len() / 1024))]));
            }
            Err(e) => core::error(&{crate::util::t("web-io-archive-impossible")}, e),
        }
    });
}

/// Restaure une archive de bibliothèque (les notes déjà présentes sont gardées).
pub fn restore_library() {
    crate::util::pick_one(".zip,application/zip", |_, bytes| {
        with(|c| c.busy = Some({crate::util::t("web-io-restauration")}.into()));
        core::refresh();
        crate::util::set_timeout(30, move || {
            let r = with(|c| nb_app::formats::restore_library(&c.lib.store, bytes, true));
            with(|c| {
                c.busy = None;
                c.lib.search.library_changed();
                let _ = c.lib.reload();
            });
            match r {
                Ok(s) => core::toast(crate::util::tn("web-io-bibliotheque-restauree-note-deja", &[("restored", crate::util::Arg::from(s.restored)), ("skipped", crate::util::Arg::from(s.skipped))])),
                Err(e) => core::error(&{crate::util::t("web-billing-restauration-impossible")}, e),
            }
        });
    });
}
