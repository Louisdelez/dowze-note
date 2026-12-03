//! Module d'export PDF et images (PNG / JPEG) de Dowze Note Web, **chargé à la demande** (premier
//! export ou impression). Texte mis en page par nb-text (fonction `text` de nb-app), comme le
//! bureau. Aussi : import des anciennes notes iOS `.note`.
//!
//! Le module principal n'appelle jamais `PdfService::export` : l'éditeur de liens retire donc
//! krilla, ses dépendances et la police d'export du wasm principal. Ici, la note arrive sous
//! forme d'instantané `nb-model` (`Note::snapshot_bytes`) avec les octets des assets qu'elle
//! cite (PDF importés, images) ; on reconstruit l'état et on exporte avec `nb-app`.

use nb_model::ids::SiteId;
use nb_model::note::Note;
use wasm_bindgen::prelude::*;

/// Catalogue Fluent transmis par la page (nb-app `i18n-runtime`) : messages d'erreur, nom des
/// images exportées d'une note sans titre.
#[wasm_bindgen]
pub fn add_catalog(l: &str, ns: &str, ftl: &str) -> Result<(), JsValue> {
    nb_app::i18n::add_catalog(l, ns, ftl).map_err(|e| JsValue::from_str(&format!("{e:?}")))
}

/// Langue de l'interface (celle de la page), après `add_catalog`.
#[wasm_bindgen]
pub fn set_locale(tag: &str) {
    nb_app::i18n::set_locale(tag);
}

fn service(snapshot: &[u8], assets: &js_sys::Array) -> Result<(Note, nb_app::pdf::PdfService), JsValue> {
    let note = Note::from_snapshot(SiteId(0), snapshot, []).map_err(|e| JsValue::from_str(&format!("instantané illisible : {e}")))?;
    let svc = nb_app::pdf::PdfService::new();
    for a in assets.iter() {
        svc.assets.insert(js_sys::Uint8Array::new(&a).to_vec());
    }
    Ok((note, svc))
}

/// Exporte les pages en images (`jpeg` : JPEG qualité 90, sinon PNG) à l'échelle 2.
/// Renvoie un tableau de paires `[nom, Uint8Array]`.
#[wasm_bindgen]
pub fn export_images(snapshot: &[u8], assets: js_sys::Array, jpeg: bool) -> Result<js_sys::Array, JsValue> {
    let (note, svc) = service(snapshot, &assets)?;
    let fmt = if jpeg { nb_app::image_export::ImageFormat::Jpeg(90) } else { nb_app::image_export::ImageFormat::Png };
    let files = nb_app::image_export::export_page_images(&svc, note.state(), fmt, 2.0, None).map_err(|e| JsValue::from_str(&e))?;
    let out = js_sys::Array::new();
    for (name, bytes) in files {
        out.push(&js_sys::Array::of2(&JsValue::from_str(&name), &js_sys::Uint8Array::from(bytes.as_slice())));
    }
    Ok(out)
}

/// Exporte une note en PDF. `assets` : tableau de `Uint8Array` (contenu des assets cités).
#[wasm_bindgen]
pub fn export_pdf(snapshot: &[u8], assets: js_sys::Array) -> Result<Vec<u8>, JsValue> {
    let (note, svc) = service(snapshot, &assets)?;
    svc.export(note.state()).map_err(|e| JsValue::from_str(&e))
}

/// Import d'une ancienne note iOS `.note` (décodeur du prototype, qui lie aussi un moteur de
/// rendu PDF : gardé hors du module principal). Renvoie, encodés en postcard : ops, assets,
/// identifiant iOS d'origine, date de création.
#[wasm_bindgen]
pub fn import_legacy_note(bytes: &[u8], file_name: &str, now_ms: f64) -> Result<Vec<u8>, JsValue> {
    let n = nb_ntb::legacy::import_note(file_name, bytes, now_ms as i64).map_err(|e| JsValue::from_str(&format!("Note iOS illisible : {e:?}")))?;
    let assets: Vec<Vec<u8>> = n.assets.into_values().collect();
    postcard::to_allocvec(&(n.ops, assets, n.header.legacy_note_id, n.header.created_at)).map_err(|e| JsValue::from_str(&e.to_string()))
}
