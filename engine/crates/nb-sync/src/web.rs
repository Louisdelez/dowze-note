//! Transport web : `WebSocket` du navigateur (fenêtre ou SharedWorker). L'hôte crée la
//! connexion, vide [`WebSocketTransport::drain`] à chaque tour de boucle et passe les
//! événements au [`SyncClient`](crate::SyncClient).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{BinaryType, MessageEvent, WebSocket};

/// Événement de transport.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransportEvent {
    /// Connexion ouverte.
    Open,
    /// Trame binaire reçue.
    Frame(Vec<u8>),
    /// Connexion fermée ou en erreur.
    Closed,
}

/// Connexion WebSocket du navigateur.
pub struct WebSocketTransport {
    ws: WebSocket,
    inbox: Rc<RefCell<VecDeque<TransportEvent>>>,
    _handlers: Vec<Closure<dyn FnMut(JsValue)>>,
}

impl WebSocketTransport {
    /// Ouvre une connexion vers `url`.
    pub fn connect(url: &str) -> Result<Self, JsValue> {
        let ws = WebSocket::new(url)?;
        ws.set_binary_type(BinaryType::Arraybuffer);
        let inbox: Rc<RefCell<VecDeque<TransportEvent>>> = Rc::default();
        let push = |e: TransportEvent, q: &Rc<RefCell<VecDeque<TransportEvent>>>| q.borrow_mut().push_back(e);
        let q1 = inbox.clone();
        let on_open = Closure::<dyn FnMut(JsValue)>::new(move |_| push(TransportEvent::Open, &q1));
        let q2 = inbox.clone();
        let on_msg = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
            if let Ok(m) = e.dyn_into::<MessageEvent>() {
                if let Ok(buf) = m.data().dyn_into::<js_sys::ArrayBuffer>() {
                    push(TransportEvent::Frame(js_sys::Uint8Array::new(&buf).to_vec()), &q2);
                }
            }
        });
        let q3 = inbox.clone();
        let on_close = Closure::<dyn FnMut(JsValue)>::new(move |_| push(TransportEvent::Closed, &q3));
        ws.set_onopen(Some(on_open.as_ref().unchecked_ref()));
        ws.set_onmessage(Some(on_msg.as_ref().unchecked_ref()));
        ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        ws.set_onerror(Some(on_close.as_ref().unchecked_ref()));
        Ok(WebSocketTransport { ws, inbox, _handlers: vec![on_open, on_msg, on_close] })
    }

    /// Envoie une trame binaire.
    pub fn send(&self, bytes: &[u8]) -> Result<(), JsValue> {
        self.ws.send_with_u8_array(bytes)
    }

    /// Événements reçus depuis le dernier appel.
    pub fn drain(&self) -> Vec<TransportEvent> {
        self.inbox.borrow_mut().drain(..).collect()
    }

    /// Ferme la connexion.
    pub fn close(&self) {
        let _ = self.ws.close();
    }
}
