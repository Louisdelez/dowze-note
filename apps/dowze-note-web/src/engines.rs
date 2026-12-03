//! Moteurs branchés sur les notes ouvertes : **recherche** (nb-search : index tenu à jour par
//! les ops, extraits surlignés dans la bibliothèque, ⌘F rouvre la requête dans la note) et
//! **synchronisation** (nb-sync, transport `WebSocket` du navigateur ; désactivée tant
//! qu'aucun serveur n'est configuré). Même découpage que `engines_ui.rs` de la coquille de
//! bureau. Horloge : [`tick`] toutes les 150 ms.

use std::cell::{Cell, RefCell};

use nb_app::store::Client as StoreClient;
use nb_app::sync::{NoteEvent, SyncCommand, SyncRecord, SyncService, SyncTransport, TransportEvent};

use crate::core::{self, Core, Session};

thread_local! {
    static SYNC: RefCell<Option<SyncService>> = const { RefCell::new(None) };
    static LAST_IDLE: Cell<f64> = const { Cell::new(0.0) };
    static LAST_SYNC: RefCell<Option<SyncRecord>> = const { RefCell::new(None) };
    /// Bibliothèque locale au dernier passage (les différences deviennent des mutations).
    static LIB_BASE: RefCell<Option<nb_sync::library::LibrarySnapshot>> = const { RefCell::new(None) };
    /// Une action locale a pu changer la bibliothèque depuis le dernier passage.
    static LIB_DIRTY: Cell<bool> = const { Cell::new(true) };
}

/// Appelé à chaque rafraîchissement de l'interface (après une action) : la bibliothèque sera
/// comparée au prochain passage de l'horloge.
pub fn library_touched() {
    LIB_DIRTY.with(|d| d.set(true));
}

/// Changements locaux de la bibliothèque depuis le dernier passage → mutations (comme
/// `AppCore` autour des commandes de bibliothèque), puis nouvelle référence.
fn push_local_library(store: &StoreClient, sy: &mut SyncService, now: i64) {
    if !sy.enabled() {
        LIB_BASE.with(|b| *b.borrow_mut() = None);
        return;
    }
    if !LIB_DIRTY.with(|d| d.replace(false)) && LIB_BASE.with(|b| b.borrow().is_some()) {
        return;
    }
    if let Some(before) = LIB_BASE.with(|b| b.borrow_mut().take()) {
        sy.library_changed_locally(store, &before, now);
    }
    rebase(store, sy);
}

/// Nouvelle référence (après des changements venus du serveur).
fn rebase(store: &StoreClient, sy: &SyncService) {
    let snap = sy.library_before(store);
    LIB_BASE.with(|b| *b.borrow_mut() = snap);
}

/// Site d'une session d'édition : réplica attribué par le serveur s'il est connu, sinon site
/// provisoire (réécrit par nb-sync à la première ouverture en ligne).
pub fn site_for(store: &StoreClient, note: nb_model::ids::Uuid) -> nb_model::ids::SiteId {
    let known = SYNC.with(|s| s.borrow().as_ref().and_then(|sy| sy.known_replica(store, note)));
    known.unwrap_or_else(|| SyncService::provisional_site(store))
}

/// Dupliquer : note connue du serveur → copie côté serveur (elle arrive par la bibliothèque) ;
/// sinon copie locale. Renvoie les copies locales.
pub fn duplicate(c: &mut Core, ids: &[String]) -> Result<Vec<String>, String> {
    let (server, local): (Vec<String>, Vec<String>) = ids.iter().cloned().partition(|id| {
        writer() && nb_app::types::uuid_of(id).is_some_and(|u| SYNC.with(|s| s.borrow().as_ref().is_some_and(|sy| sy.enabled() && sy.can_duplicate_on_server(&c.lib.store, u))))
    });
    for id in &server {
        if let Some(u) = nb_app::types::uuid_of(id) {
            with_sync(&c.lib.store, |sy| sy.duplicate_on_server(u));
        }
    }
    if !server.is_empty() {
        core::toast(nb_app::i18n::t("library-duplicate-remote"));
    }
    if local.is_empty() {
        return Ok(Vec::new());
    }
    c.lib.duplicate(&local).map_err(|e| e.to_string())
}

/// Assets de la note absents de l'appareil (téléchargement en cours) : espaces réservés.
pub fn missing_assets(c: &Core, note: nb_model::ids::Uuid) -> Vec<nb_model::values::AssetMeta> {
    if !writer() {
        return Vec::new();
    }
    SYNC.with(|s| s.borrow().as_ref().map(|sy| sy.missing_assets(&c.lib.store, note)).unwrap_or_default())
}

/// Requêtes HTTP de la synchronisation (bibliothèque, journal, assets) → exécuteur commun.
fn pump_http(store: &StoreClient) {
    let reqs = with_sync(store, |sy| sy.take_requests());
    for r in reqs {
        wasm_bindgen_futures::spawn_local(async move {
            let req = crate::net::NetRequest { method: r.method, path: r.path, body: r.body, content_type: r.content_type, headers: r.headers, external: false };
            let (status, body, _) = crate::net::execute(req).await;
            let _ = core::try_with(|c| {
                let now = nb_app::now_ms();
                with_sync(&c.lib.store, |sy| {
                    push_local_library(&c.lib.store, sy, now);
                    sy.http_response(&c.lib.store, r.id, status, body, now);
                    rebase(&c.lib.store, sy);
                });
            });
            crate::util::set_timeout(0, tick);
        });
    }
}

/// Transport WebSocket du navigateur (`nb_sync::web`) vu par nb-app.
#[derive(Default)]
struct WebTransport {
    ws: Option<nb_sync::web::WebSocketTransport>,
    failed: Vec<TransportEvent>,
}

impl SyncTransport for WebTransport {
    fn connect(&mut self, url: &str) {
        self.close();
        match nb_sync::web::WebSocketTransport::connect(url) {
            Ok(ws) => self.ws = Some(ws),
            Err(e) => self.failed.push(TransportEvent::Closed(Some(format!("connexion : {e:?}")))),
        }
    }
    fn send(&mut self, frame: Vec<u8>) {
        if let Some(ws) = &self.ws {
            let _ = ws.send(&frame);
        }
    }
    fn close(&mut self) {
        if let Some(ws) = self.ws.take() {
            ws.close();
        }
    }
    fn poll(&mut self) -> Vec<TransportEvent> {
        let mut out = std::mem::take(&mut self.failed);
        let mut closed = false;
        if let Some(ws) = &self.ws {
            for e in ws.drain() {
                out.push(match e {
                    nb_sync::web::TransportEvent::Open => TransportEvent::Opened,
                    nb_sync::web::TransportEvent::Frame(b) => TransportEvent::Frame(b),
                    nb_sync::web::TransportEvent::Closed => {
                        closed = true;
                        TransportEvent::Closed(None)
                    }
                });
            }
        }
        if closed {
            self.ws = None;
        }
        out
    }
}

/// La synchronisation ne tourne que dans l'onglet écrivain.
fn writer() -> bool {
    crate::persist::get().map(|p| p.writer.get()).unwrap_or(false)
}

fn with_sync<R>(store: &StoreClient, f: impl FnOnce(&mut SyncService) -> R) -> R {
    SYNC.with(|s| {
        let mut s = s.borrow_mut();
        let svc = s.get_or_insert_with(|| {
            let mut svc = SyncService::load(store);
            svc.set_transport(Box::<WebTransport>::default());
            svc
        });
        f(svc)
    })
}

/// Note ouverte dans un panneau : indexée, abonnée à la synchronisation.
pub fn note_opened(c: &mut Core, s: &mut Session) {
    crate::fonts::note_opened();
    let now = nb_app::now_ms();
    c.lib.search.index_note(s.ed.note_id, s.ed.note.state(), now);
    let _ = s.ed.take_ops_for_index();
    if !writer() {
        return;
    }
    let id = s.ed.note_id;
    let ro = with_sync(&c.lib.store, |sy| {
        // Note créée à l'instant : sa création (`note.create`) part avant l'ouverture, sinon le
        // serveur répond `NotFound` à `note.open`.
        LIB_DIRTY.with(|d| d.set(true));
        push_local_library(&c.lib.store, sy, now);
        sy.command(&c.lib.store, SyncCommand::OpenNote(id), now);
        sy.is_read_only(id)
    });
    if ro {
        s.ed.read_only = true;
        s.read_only = true;
    }
}

/// Panneau fermé : dernières ops indexées et poussées, désabonnement.
pub fn note_closing(c: &mut Core, s: &mut Session) {
    let now = nb_app::now_ms();
    c.lib.search.on_editor(&mut s.ed, now);
    if !writer() {
        return;
    }
    let id = s.ed.note_id;
    let store = &c.lib.store;
    with_sync(store, |sy| {
        sy.command(store, SyncCommand::Flush, now);
        sy.command(store, SyncCommand::CloseNote(id), now);
    });
}

/// Après une modification : index de recherche, envoi des ops.
pub fn after_edit(c: &mut Core) {
    let now = nb_app::now_ms();
    for s in [c.session.as_mut(), c.other.as_mut()].into_iter().flatten() {
        c.lib.search.on_editor(&mut s.ed, now);
    }
    if writer() {
        with_sync(&c.lib.store, |sy| sy.command(&c.lib.store, SyncCommand::Flush, now));
    }
}

/// Démarrage : horloge des moteurs.
pub fn install() {
    crate::util::set_interval(150, tick);
}

/// Horloge : synchronisation (événements appliqués aux notes ouvertes), recherche au repos
/// (toutes les secondes), indicateur.
fn tick() {
    let now = nb_app::now_ms();
    let mut redraw = false;
    let mut refresh = false;
    let mut asset_arrived = false;
    let _ = core::try_with(|c| {
        let mut lib_changed = false;
        if writer() {
            let events = with_sync(&c.lib.store, |sy| {
                push_local_library(&c.lib.store, sy, now);
                let ev = sy.tick(&c.lib.store, now);
                rebase(&c.lib.store, sy);
                ev
            });
            pump_http(&c.lib.store);
            for ev in &events {
                if matches!(ev, NoteEvent::LibraryChanged) {
                    lib_changed = true;
                }
                if let NoteEvent::AssetArrived { note, .. } = ev {
                    if [c.session.as_ref(), c.other.as_ref()].into_iter().flatten().any(|s| s.ed.note_id == *note) {
                        asset_arrived = true;
                    }
                }
                for s in [c.session.as_mut(), c.other.as_mut()].into_iter().flatten() {
                    let was_empty = s.ed.note.state().page_count() == 0;
                    if nb_app::sync::apply_event(&mut s.ed, &c.lib.store, ev) {
                        redraw = true;
                        // Note ouverte avant l'arrivée de son contenu : vue recalée sur la page.
                        if was_empty && s.ed.note.state().page_count() > 0 {
                            s.ed.refresh_pages();
                            s.ed.zoom_reset();
                        }
                        s.read_only = s.ed.read_only || s.read_only;
                    }
                }
            }
            if redraw {
                for s in [c.session.as_mut(), c.other.as_mut()].into_iter().flatten() {
                    s.ed.flush(&c.lib.store);
                    c.lib.search.on_editor(&mut s.ed, now);
                }
            }
            let rec = with_sync(&c.lib.store, |sy| sy.record(&c.lib.store));
            if rec.status == nb_app::sync::SyncStatus::AuthExpired {
                crate::util::set_timeout(0, crate::account::refresh_if_expired);
            }
            let changed = LAST_SYNC.with(|l| l.borrow().as_ref() != Some(&rec));
            if changed {
                LAST_SYNC.with(|l| *l.borrow_mut() = Some(rec));
                refresh = true;
            }
        }
        let m = crate::util::perf_now();
        if m - LAST_IDLE.with(|c| c.get()) > 1000.0 {
            LAST_IDLE.with(|x| x.set(m));
            if c.lib.search_idle(now) && c.lib.query.is_some() {
                lib_changed = true;
            }
        }
        if lib_changed {
            // L'espace privé local a pu prendre l'identifiant de celui du serveur.
            if let Ok(w) = nb_app::store::LibraryStore::private_workspace(&c.lib.store) {
                c.lib.workspace = w;
            }
            let _ = c.lib.reload();
            c.lib.search.library_changed();
            refresh = true;
        }
    });
    if asset_arrived {
        // Image, page PDF ou enregistrement arrivé : fonds et textures reconstruits.
        crate::canvas::attach_note();
        refresh = true;
    }
    if redraw {
        crate::canvas::request_redraw();
        refresh = true;
    }
    if refresh {
        core::refresh();
    }
}

/// Indicateur et réglages de la synchronisation.
pub fn sync_record() -> Option<SyncRecord> {
    if !writer() {
        return None;
    }
    LAST_SYNC.with(|l| l.borrow().clone()).or_else(|| core::try_with(|c| with_sync(&c.lib.store, |sy| sy.record(&c.lib.store))))
}

/// Jeton enregistré (réglages).
pub fn sync_token() -> String {
    core::try_with(|c| nb_app::store::LibraryStore::setting(&c.lib.store, nb_app::sync::TOKEN_KEY).ok().flatten().and_then(|b| String::from_utf8(b).ok())).flatten().unwrap_or_default()
}

/// Change le serveur ; les notes ouvertes sont réabonnées.
pub fn configure_sync(url: &str, token: &str) {
    let now = nb_app::now_ms();
    let _ = core::try_with(|c| {
        let ids: Vec<_> = [c.session.as_ref(), c.other.as_ref()].into_iter().flatten().map(|s| s.ed.note_id).collect();
        with_sync(&c.lib.store, |sy| {
            sy.configure(&c.lib.store, url, token);
            for id in ids {
                sy.command(&c.lib.store, SyncCommand::OpenNote(id), now);
            }
        });
    });
    LAST_SYNC.with(|l| *l.borrow_mut() = None);
    tick();
    crate::learn::configure(url, token);
    crate::billing::install();
    crate::calendar::install();
    core::refresh();
}

/// Note ouverte depuis une recherche : la barre ⌘F reprend la requête (termes surlignés,
/// première occurrence affichée).
pub fn reveal_search_match() {
    let q = core::try_with(|c| c.lib.query.clone()).flatten().unwrap_or_default();
    if q.trim().is_empty() {
        return;
    }
    core::with(|c| c.find = Some(crate::core::FindUi { query: q.trim().to_string(), ..Default::default() }));
    crate::ui::find::run();
}
