//! Entrées web : `PointerEvent` lus directement (pression, inclinaison, altitude/azimut,
//! torsion), échantillons fusionnés `getCoalescedEvents()` et prédits `getPredictedEvents()`.

use crate::record::Phase;
use nb_ink::{sample::tilt_to_altitude_azimuth, InputSample, PointerKind, Vec2};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::PointerEvent;
use winit::platform::web::WindowExtWebSys;
use winit::window::Window;

/// Échantillon brut (pixels CSS relatifs au canevas, ms `performance.now()`).
#[derive(Clone, Debug)]
pub struct RawSample {
    pub x: f32,
    pub y: f32,
    pub t: f64,
    pub pressure: Option<f32>,
    pub altitude: Option<f32>,
    pub azimuth: Option<f32>,
    pub twist: Option<f32>,
    /// Demi-largeur du contact (px CSS) : `PointerEvent.width / 2`.
    pub radius: Option<f32>,
    pub kind: PointerKind,
}

impl RawSample {
    pub fn to_sample(&self, page: Vec2) -> InputSample {
        InputSample {
            x: page.x,
            y: page.y,
            t: self.t,
            pressure: self.pressure,
            altitude: self.altitude,
            azimuth: self.azimuth,
            roll: self.twist,
            major_radius: self.radius,
            kind: self.kind,
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug)]
pub struct WebPointer {
    pub phase: Phase,
    pub button: i16,
    pub down: bool,
    pub samples: Vec<RawSample>,
    pub predicted: Vec<RawSample>,
}

pub type Queue = Rc<RefCell<VecDeque<WebPointer>>>;

fn num(ev: &JsValue, key: &str) -> Option<f64> {
    js_sys::Reflect::get(ev, &JsValue::from_str(key)).ok().and_then(|v| v.as_f64())
}

fn raw(ev: &PointerEvent, rect: &web_sys::DomRect) -> RawSample {
    let kind = match ev.pointer_type().as_str() {
        "pen" => PointerKind::Pen,
        "touch" => PointerKind::Touch,
        _ => PointerKind::Mouse,
    };
    let js: &JsValue = ev.as_ref();
    // Pression : la souris rapporte 0,5 boutons enfoncés → on l'ignore (modèle « vitesse »).
    let pressure = (kind != PointerKind::Mouse).then(|| ev.pressure());
    let (altitude, azimuth) = match (num(js, "altitudeAngle"), num(js, "azimuthAngle")) {
        (Some(alt), Some(az)) if kind == PointerKind::Pen => (Some(alt as f32), Some(az as f32)),
        _ if kind == PointerKind::Pen => {
            let (a, z) = tilt_to_altitude_azimuth(ev.tilt_x() as f32, ev.tilt_y() as f32);
            (Some(a), Some(z))
        }
        _ => (None, None),
    };
    let twist = (kind == PointerKind::Pen && ev.twist() != 0).then(|| (ev.twist() as f32).to_radians());
    RawSample {
        x: ev.client_x() as f32 - rect.left() as f32,
        y: ev.client_y() as f32 - rect.top() as f32,
        t: ev.time_stamp(),
        pressure,
        altitude,
        azimuth,
        twist,
        radius: (ev.width() > 1).then(|| ev.width() as f32 * 0.5),
        kind,
    }
}

fn list(ev: &PointerEvent, method: &str, rect: &web_sys::DomRect) -> Vec<RawSample> {
    let js: &JsValue = ev.as_ref();
    let Ok(f) = js_sys::Reflect::get(js, &JsValue::from_str(method)) else { return vec![] };
    let Some(f) = f.dyn_ref::<js_sys::Function>() else { return vec![] };
    let Ok(arr) = f.call0(js) else { return vec![] };
    js_sys::Array::from(&arr).iter().filter_map(|e| e.dyn_into::<PointerEvent>().ok()).map(|e| raw(&e, rect)).collect()
}

/// Installe les écouteurs sur le canevas de la fenêtre.
pub fn install(window: &Arc<Window>) -> Queue {
    let queue: Queue = Default::default();
    let Some(canvas) = window.canvas() else { return queue };
    let style = canvas.style();
    let _ = style.set_property("touch-action", "none");
    let _ = style.set_property("width", "100%");
    let _ = style.set_property("height", "100%");
    let _ = canvas.set_attribute("tabindex", "0");
    let down = Rc::new(RefCell::new(false));
    for (name, phase) in [("pointerdown", Phase::Down), ("pointermove", Phase::Move), ("pointerup", Phase::Up), ("pointercancel", Phase::Up)] {
        let q = queue.clone();
        let c = canvas.clone();
        let w = window.clone();
        let down = down.clone();
        let cb = Closure::<dyn FnMut(PointerEvent)>::new(move |ev: PointerEvent| {
            ev.prevent_default();
            let rect = c.get_bounding_client_rect();
            let is_down = *down.borrow();
            match phase {
                Phase::Down => {
                    let _ = c.set_pointer_capture(ev.pointer_id());
                    let _ = c.focus();
                    *down.borrow_mut() = true;
                }
                Phase::Up => {
                    if !is_down {
                        return;
                    }
                    *down.borrow_mut() = false;
                }
                Phase::Move => {}
            }
            let mut samples = if phase == Phase::Move && is_down { list(&ev, "getCoalescedEvents", &rect) } else { vec![] };
            if samples.is_empty() {
                samples.push(raw(&ev, &rect));
            }
            let predicted = if phase == Phase::Move && is_down { list(&ev, "getPredictedEvents", &rect) } else { vec![] };
            q.borrow_mut().push_back(WebPointer { phase, button: ev.button(), down: is_down || phase == Phase::Down, samples, predicted });
            w.request_redraw();
        });
        let _ = canvas.add_event_listener_with_callback(name, cb.as_ref().unchecked_ref());
        cb.forget();
    }
    queue
}

/// `navigator.gpu` existe-t-il ?
pub fn has_webgpu() -> bool {
    web_sys::window()
        .map(|w| js_sys::Reflect::get(&w.navigator(), &JsValue::from_str("gpu")).map(|v| !v.is_undefined()).unwrap_or(false))
        .unwrap_or(false)
}

/// Crée le contexte WebGL2 avec `desynchronized: true` avant wgpu (rendu à faible latence).
pub fn prepare_low_latency_webgl(window: &Arc<Window>) {
    let Some(canvas) = window.canvas() else { return };
    let opts = js_sys::Object::new();
    let set = |k: &str, v: JsValue| {
        let _ = js_sys::Reflect::set(&opts, &JsValue::from_str(k), &v);
    };
    set("desynchronized", JsValue::TRUE);
    set("antialias", JsValue::FALSE);
    set("alpha", JsValue::FALSE);
    set("depth", JsValue::FALSE);
    set("stencil", JsValue::FALSE);
    set("powerPreference", JsValue::from_str("high-performance"));
    match canvas.get_context_with_context_options("webgl2", &opts) {
        Ok(Some(_)) => log::info!("WebGL2 : contexte « desynchronized » créé"),
        _ => log::warn!("WebGL2 : contexte desynchronized indisponible"),
    }
}

fn set_text(id: &str, text: &str) {
    if let Some(el) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(id)) {
        el.set_text_content(Some(text));
    }
}

pub fn set_status(text: &str) {
    set_text("status", text);
}

pub fn set_backend(text: &str) {
    set_text("backend", text);
}
