//! Polices chargées à l'exécution (`nb_app::fonts`, nb-text sans `embedded-fonts`) : le module
//! ne contient que le repli minimal (Inter instancié, ASCII + Latin-1, mêmes chasses qu'Inter).
//!
//! - au démarrage : paquet `latin` (2 fichiers, ≈ 244 Ko gzip, précaché par le service worker),
//!   sans retarder le montage de l'interface ;
//! - à l'ouverture d'une note, puis toutes les 2 s si son journal d'opérations a changé (texte
//!   tapé, éditions distantes) : `missing_packs_for_note` (`mono`, `extended`, `arabic`,
//!   `hebrew`, `math`) ; les écritures de `external_scripts_for_note` (CJK, émojis…) n'ont pas de
//!   police livrée : elles restent sans glyphes (signalé une fois dans la console) ;
//! - après chaque enregistrement : une image demandée (`CanvasView::sync` voit la nouvelle
//!   génération, refait la couche texte et les étiquettes, invalide les tuiles).
//!
//! Exports (PDF, images) : module `pkg-export`, construit avec `embedded-fonts` (chargé à la
//! demande, polices incluses) ; `fonts_ready()` y vaut toujours vrai.
//!
//! Fichiers : `dist/fonts/<chemin du manifeste>` (copiés depuis `engine/crates/nb-text/fonts/`
//! par `build.sh`) ; le service worker garde en cache les paquets chargés.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use wasm_bindgen::JsCast;

use crate::core;

thread_local! {
    /// Paquets demandés (chargés ou en cours).
    static ASKED: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    /// Écritures sans police déjà signalées.
    static WARNED: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    /// (note, longueur du journal) du dernier examen.
    static SEEN: Cell<(u128, usize)> = const { Cell::new((0, usize::MAX)) };
}

fn files_of(id: &str) -> Vec<String> {
    let m: serde_json::Value = serde_json::from_str(&nb_app::fonts::manifest()).unwrap_or_default();
    m["packs"].as_array().into_iter().flatten().filter(|p| p["id"] == id).flat_map(|p| p["files"].as_array().cloned().unwrap_or_default()).filter_map(|f| f["path"].as_str().map(str::to_string)).collect()
}

async fn fetch_bytes(url: &str) -> Option<Vec<u8>> {
    let p = crate::util::window().fetch_with_str(url);
    let r: web_sys::Response = wasm_bindgen_futures::JsFuture::from(p).await.ok()?.unchecked_into();
    if !r.ok() {
        return None;
    }
    let buf = wasm_bindgen_futures::JsFuture::from(r.array_buffer().ok()?).await.ok()?;
    Some(js_sys::Uint8Array::new(&buf).to_vec())
}

/// Charge et enregistre un paquet (une seule fois).
pub async fn load_pack(id: &str) -> bool {
    if nb_app::fonts::pack_ready(id) {
        return true;
    }
    if !ASKED.with(|a| a.borrow_mut().insert(id.to_string())) {
        return false;
    }
    let t0 = crate::util::perf_now();
    let files = files_of(id);
    let got = futures_util::future::join_all(files.iter().map(|f| async move { fetch_bytes(&format!("fonts/{f}")).await })).await;
    let mut ok = !files.is_empty();
    for (f, bytes) in files.iter().zip(got) {
        match bytes.map(|b| nb_app::fonts::register_pack(id, b)) {
            Some(Ok(_)) => {}
            Some(Err(e)) => {
                ok = false;
                log::warn!("police {f} : {e}");
            }
            None => {
                ok = false;
                log::warn!("police {f} introuvable");
            }
        }
    }
    if !ok {
        // Nouvel essai possible plus tard (hors ligne au premier usage, par exemple).
        ASKED.with(|a| a.borrow_mut().remove(id));
    }
    log::info!("polices : paquet {id} {} en {:.0} ms (génération {})", if ok { "enregistré" } else { "incomplet" }, crate::util::perf_now() - t0, nb_app::fonts::generation());
    crate::canvas::request_redraw();
    core::refresh();
    ok
}

/// Démarrage : paquet `latin`, examen périodique de la note ouverte.
pub fn install() {
    wasm_bindgen_futures::spawn_local(async {
        load_pack("latin").await;
    });
    crate::util::set_interval(2000, || check(false));
}

/// Note ouverte (appelé hors de `core::with`) : paquets qui lui manquent.
pub fn note_opened() {
    crate::util::set_timeout(0, || check(true));
}

fn check(force: bool) {
    let found = core::try_with(|c| {
        let mut packs: Vec<&'static str> = Vec::new();
        let mut scripts: Vec<&'static str> = Vec::new();
        let s = c.session.as_ref()?;
        let key = (s.ed.note_id.0, s.ed.note.log().len() + c.other.as_ref().map_or(0, |o| o.ed.note.log().len()));
        if !force && SEEN.with(|x| x.get()) == key {
            return None;
        }
        SEEN.with(|x| x.set(key));
        for ed in std::iter::once(&s.ed).chain(c.other.as_ref().map(|o| &o.ed)) {
            packs.extend(nb_app::fonts::missing_packs_for_note(ed.note.state()));
            scripts.extend(nb_app::fonts::external_scripts_for_note(ed.note.state()));
        }
        Some((packs, scripts))
    })
    .flatten();
    let Some((packs, scripts)) = found else { return };
    for sc in scripts {
        if WARNED.with(|w| w.borrow_mut().insert(sc.to_string())) {
            log::info!("polices : écriture {sc} sans police livrée (CJK, émojis : pas de repli pour l'instant)");
        }
    }
    for p in packs {
        if !ASKED.with(|a| a.borrow().contains(p)) {
            wasm_bindgen_futures::spawn_local(async move {
                load_pack(p).await;
            });
        }
    }
}

/// État pour les bancs (`dowzeNote.fontsState()`).
pub fn state_json() -> String {
    let packs: Vec<&str> = ["latin", "mono", "extended", "hebrew", "arabic", "math"].into_iter().filter(|p| nb_app::fonts::pack_ready(p)).collect();
    serde_json::json!({ "ready": nb_app::fonts::fonts_ready(), "generation": nb_app::fonts::generation(), "packs": packs, "asked": ASKED.with(|a| a.borrow().iter().cloned().collect::<Vec<_>>()), "missing_scripts": WARNED.with(|w| w.borrow().iter().cloned().collect::<Vec<_>>()) }).to_string()
}
