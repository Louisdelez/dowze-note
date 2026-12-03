//! Présentation (`39-multi-notes.md` §présenter) : la note (ou le panneau choisi de la vue
//! partagée) est recopiée dans une seconde fenêtre, plein écran sur un autre écran quand c'est
//! possible.
//!
//! * **Window Management API** (`window.getScreenDetails()`, Chromium) : la fenêtre s'ouvre sur
//!   un écran autre que celui de Dowze Note, à sa taille ; le bouton « Plein écran » de la fenêtre
//!   demande le plein écran sur cet écran.
//! * Sinon : `window.open` d'une fenêtre ordinaire que l'utilisateur déplace.
//!
//! L'image vient du canevas lui-même (`HTMLCanvasElement.captureStream()` → `<video>`) : aucun
//! second rendu, l'encre en direct et le laser apparaissent avec une image de retard ; la
//! fenêtre recadre le panneau présenté et l'agrandit à sa taille.

use std::cell::RefCell;

use nb_app::ui_state::PresentMode;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::core::{self, with};
use crate::util::{by_id, window};

thread_local! {
    static WIN: RefCell<Option<web_sys::Window>> = const { RefCell::new(None) };
}

#[wasm_bindgen(inline_js = r#"
export async function other_screen() {
  if (!('getScreenDetails' in window)) return null;
  try {
    const d = await window.getScreenDetails();
    const cur = d.currentScreen;
    const s = d.screens.find(x => x !== cur && (x.left !== cur.left || x.top !== cur.top)) || null;
    if (!s) return { api: true, screens: d.screens.length };
    return { api: true, screens: d.screens.length, left: s.availLeft, top: s.availTop, width: s.availWidth, height: s.availHeight };
  } catch (e) { return { api: true, denied: String(e) }; }
}
"#)]
extern "C" {
    async fn other_screen() -> JsValue;
}

fn num(v: &JsValue, k: &str) -> Option<f64> {
    js_sys::Reflect::get(v, &k.into()).ok().and_then(|x| x.as_f64())
}

pub fn presenting() -> bool {
    with(|c| c.ui.presenting.is_some())
}

/// Bouton Présenter : démarre (panneau actif) ou arrête.
pub fn toggle() {
    if presenting() {
        stop();
    } else {
        let mode = if with(|c| c.right_focused) { PresentMode::Right } else { PresentMode::Left };
        start(mode);
    }
}

pub fn stop() {
    if let Some(w) = WIN.with(|w| w.borrow_mut().take()) {
        let _ = w.close();
    }
    with(|c| c.ui.set_presenting(None));
    core::refresh();
}

pub fn start(mode: PresentMode) {
    // Fenêtre ouverte tout de suite (geste de l'utilisateur), placée ensuite.
    let Ok(Some(w)) = window().open_with_url_and_target_and_features("", "dowze-note-presentation", "popup,width=960,height=640") else {
        core::error(&{crate::util::t("web-present-presentation-impossible")}, crate::util::t("web-present-navigateur-bloque-fenetre-presentation"));
        return;
    };
    with(|c| c.ui.set_presenting(Some(mode)));
    WIN.with(|x| *x.borrow_mut() = Some(w.clone()));
    if let Err(e) = build(&w) {
        log::warn!("présentation : {e:?}");
    }
    core::refresh();
    crate::canvas::request_redraw();
    // Écran externe : Window Management API.
    wasm_bindgen_futures::spawn_local(async move {
        let info = other_screen().await;
        if info.is_null() {
            core::toast(crate::util::t("web-present-presentation-deplacez-fenetre-autre"));
            return;
        }
        match (num(&info, "left"), num(&info, "top"), num(&info, "width"), num(&info, "height")) {
            (Some(l), Some(t), Some(wd), Some(h)) => {
                let _ = w.move_to(l as i32, t as i32);
                let _ = w.resize_to(wd as i32, h as i32);
                core::toast(crate::util::t("web-present-presentation-autre-ecran-echap"));
            }
            _ => core::toast(crate::util::t("web-present-presentation-seul-ecran-detecte")),
        }
    });
    tick();
}

/// Contenu de la fenêtre : `<video>` du flux du canevas, recadré sur le panneau présenté.
fn build(w: &web_sys::Window) -> Result<(), JsValue> {
    let doc = w.document().ok_or(crate::util::t("web-present-document"))?;
    doc.set_title(&{crate::util::t("web-present-encre-presentation")});
    let body = doc.body().ok_or(crate::util::t("web-present-body"))?;
    body.set_inner_html(
        "<style>html,body{margin:0;height:100%;background:#16181c;overflow:hidden;font:14px system-ui}\
         #stage{position:absolute;inset:0;overflow:hidden}#v{position:absolute;transform-origin:0 0}\
         #fs{position:fixed;right:12px;bottom:12px;opacity:.25;padding:6px 10px;border-radius:8px;border:0;background:#2a2e35;color:#fff}\
         #fs:hover,#fs:focus{opacity:1}</style>\
         <div id=stage><video id=v autoplay muted playsinline></video></div>\
         <button id=fs>Plein écran</button>",
    );
    let canvas: web_sys::HtmlCanvasElement = by_id("ink").ok_or("pas de canevas")?.unchecked_into();
    let stream = canvas.capture_stream()?;
    let v: web_sys::HtmlVideoElement = doc.get_element_by_id("v").ok_or("pas de vidéo")?.unchecked_into();
    v.set_src_object(Some(&stream));
    let _ = v.play();
    let d2 = doc.clone();
    let fs = Closure::<dyn FnMut()>::new(move || {
        if let Some(e) = d2.document_element() {
            let _ = e.request_fullscreen();
        }
    });
    if let Some(b) = doc.get_element_by_id("fs") {
        let _ = b.add_event_listener_with_callback("click", fs.as_ref().unchecked_ref());
    }
    fs.forget();
    let key = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |e: web_sys::KeyboardEvent| {
        if e.key() == "Escape" {
            stop();
        }
    });
    let _ = w.add_event_listener_with_callback("keydown", key.as_ref().unchecked_ref());
    key.forget();
    Ok(())
}

/// Recadrage (toutes les 250 ms) ; fenêtre fermée par l'utilisateur → fin de la présentation.
fn tick() {
    let Some(w) = WIN.with(|w| w.borrow().clone()) else { return };
    if w.closed().unwrap_or(true) || !presenting() {
        WIN.with(|x| x.borrow_mut().take());
        let _ = w.close();
        if presenting() {
            with(|c| c.ui.set_presenting(None));
            core::refresh();
        }
        return;
    }
    let right = with(|c| c.ui.presenting == Some(PresentMode::Right) && c.other.is_some());
    if let (Some(doc), Some((x, pw, cw, ch))) = (w.document(), crate::canvas::pane_geometry(right)) {
        if let Some(v) = doc.get_element_by_id("v") {
            let vw = w.inner_width().ok().and_then(|x| x.as_f64()).unwrap_or(960.0) as f32;
            let vh = w.inner_height().ok().and_then(|x| x.as_f64()).unwrap_or(640.0) as f32;
            let s = (vw / pw.max(1.0)).min(vh / ch.max(1.0));
            let left = -x * s + (vw - pw * s) * 0.5;
            let top = (vh - ch * s) * 0.5;
            let _ = v.set_attribute("style", &format!("left:{left}px;top:{top}px;width:{}px;height:{}px;clip-path:inset(0 {}px 0 {}px)", cw * s, ch * s, (cw - x - pw).max(0.0) * s, x * s));
        }
    }
    crate::util::set_timeout(250, tick);
}
