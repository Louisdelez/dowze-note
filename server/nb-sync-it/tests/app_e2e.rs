//! Bout en bout avec **deux cœurs applicatifs `nb-app`** (`AppCore`, synchronisation activée,
//! transport WebSocket natif) contre le vrai serveur : traits, texte, ajout et suppression de
//! pages, annulation, coupure et reconnexion d'un client au milieu. À la fin, les deux documents
//! sont identiques, égaux à l'état que le serveur reconstruit, et leurs exports `.ntb`
//! (normalisés) sont identiques octet pour octet.
//!
//! Prérequis : PostgreSQL de test (voir `src/lib.rs`) et `cargo build --bin dowze-note-server` dans
//! `server/`. Lancement : `./run-app-e2e.sh` (construit le serveur puis lance ce test).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use dowze_note_nb_sync_it::*;
use nb_app::api::{AppCore, Command, Reply};
use nb_app::commands::EditCommand;
use nb_app::sync::{SyncTransport, TransportEvent};
use nb_model::prelude::*;
use nb_store::NoteSummary;

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64
}

/// Transport WebSocket réel qu'on peut couper (simule une perte de réseau).
struct Switch {
    inner: nb_app::sync::ws::WsTransport,
    cut: Arc<AtomicBool>,
    was_cut: bool,
    queued: Vec<TransportEvent>,
    connects: Arc<std::sync::atomic::AtomicUsize>,
}

impl SyncTransport for Switch {
    fn connect(&mut self, url: &str) {
        self.connects.fetch_add(1, Ordering::SeqCst);
        if self.cut.load(Ordering::SeqCst) {
            self.queued.push(TransportEvent::Closed(Some("réseau coupé".into())));
        } else {
            self.inner.connect(url);
        }
    }
    fn send(&mut self, frame: Vec<u8>) {
        if !self.cut.load(Ordering::SeqCst) {
            self.inner.send(frame);
        }
    }
    fn close(&mut self) {
        self.inner.close();
    }
    fn poll(&mut self) -> Vec<TransportEvent> {
        let cut = self.cut.load(Ordering::SeqCst);
        if cut && !self.was_cut {
            // Coupure franche : la connexion en cours tombe.
            self.inner.close();
        }
        self.was_cut = cut;
        let mut v = std::mem::take(&mut self.queued);
        let evs = self.inner.poll();
        if cut {
            v.extend(evs.into_iter().filter(|e| matches!(e, TransportEvent::Closed(_))));
        } else {
            v.extend(evs);
        }
        v
    }
}

struct Client {
    app: AppCore,
    handle: u64,
    cut: Arc<AtomicBool>,
    connects: Arc<std::sync::atomic::AtomicUsize>,
    name: &'static str,
    /// Compte (jeton, appareil) : exécuteur HTTP de la coquille.
    user: User,
    /// Requêtes HTTP exécutées pour le cœur (`take_net_requests`).
    http_done: Vec<String>,
    /// Pannes simulées : n prochaines requêtes dont le chemin contient le motif → statut 0.
    fail: Vec<(String, usize)>,
    /// Corrompt une fois le corps d'une réponse dont le chemin contient le motif.
    corrupt: Option<String>,
}

impl Client {
    async fn new(name: &'static str, srv: &Server, user: &User) -> Client {
        let mut app = AppCore::in_memory().unwrap();
        // Appareil enregistré sur le serveur (vérifié au `hello`).
        let device = nb(user.device_id);
        nb_app::store::StoreAccess::call_store(&app.lib.store, move |s: &mut dyn nb_store::Store| {
            let mut st = s.library_state().unwrap();
            st.device_id = Some(device);
            s.set_library_state(&st).unwrap();
        });
        let cut = Arc::new(AtomicBool::new(false));
        let connects = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        app.set_sync_transport(Box::new(Switch { inner: Default::default(), cut: cut.clone(), was_cut: false, queued: Vec::new(), connects: connects.clone() }));
        let r = app.dispatch(Command::SyncConfigure { url: format!("ws://{}/v1/sync", srv.addr), token: user.access.clone() });
        assert!(matches!(r, Reply::Sync(_)), "{r:?}");
        app.sync.set_transfer_chunk(256 << 10);
        Client { app, handle: 0, cut, connects, name, user: user.clone(), http_done: Vec::new(), fail: Vec::new(), corrupt: None }
    }

    /// Ouvre la note (connue par la synchronisation de la bibliothèque).
    fn open(&mut self, note: uuid::Uuid) {
        let Reply::Opened { handle } = self.app.dispatch(Command::OpenNote { id: nb_app::types::id_of(nb(note)) }) else { panic!("ouverture") };
        self.app.dispatch(Command::Resize { handle, width: 900.0, height: 1200.0 });
        self.handle = handle;
    }

    /// Note de la bibliothèque locale.
    fn summary(&self, id: uuid::Uuid) -> Option<NoteSummary> {
        nb_app::store::LibraryStore::note(&self.app.lib.store, nb(id)).ok().flatten()
    }

    fn folder(&self, id: nb_model::ids::Uuid) -> Option<nb_store::Organizer> {
        nb_app::store::LibraryStore::organizers(&self.app.lib.store).ok()?.into_iter().find(|o| o.id == id)
    }

    /// Titres des notes de la vue de bibliothèque (ce que montrent les coquilles).
    fn library_titles(&mut self) -> Vec<String> {
        self.app.library().notes.into_iter().map(|n| n.title).collect()
    }

    fn library_mutations_pending(&self) -> usize {
        nb_app::store::StoreAccess::call_store(&self.app.lib.store, |s: &mut dyn nb_store::Store| s.pending_mutations().map(|v| v.len()).unwrap_or(0))
    }

    /// Horloge de la coquille, puis exécuteur HTTP générique (même file que le calendrier et
    /// l'abonnement) : chaque requête du cœur part avec le jeton et l'appareil.
    async fn tick(&mut self) {
        self.app.dispatch(Command::Tick { now_ms: now_ms() });
        if self.cut.load(Ordering::SeqCst) {
            return;
        }
        for r in self.app.take_net_requests() {
            if let Some(f) = self.fail.iter_mut().find(|(p, n)| *n > 0 && r.path.contains(p.as_str())) {
                f.1 -= 1;
                self.http_done.push(format!("{} {} → panne simulée", r.method, r.path));
                self.app.dispatch(Command::NetResponse { id: r.id, status: 0, body: Vec::new(), content_type: None });
                continue;
            }
            let method = reqwest::Method::from_bytes(r.method.as_bytes()).unwrap();
            let mut q = self.user.req(method, &r.path);
            for (k, v) in &r.headers {
                q = q.header(k.as_str(), v.as_str());
            }
            if let Some(b) = r.body {
                q = q.header("content-type", r.content_type.unwrap_or_else(|| "application/json".into())).body(b);
            }
            let (status, ct, mut body) = match q.send().await {
                Ok(resp) => {
                    let st = resp.status().as_u16();
                    let ct = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).map(String::from);
                    (st, ct, resp.bytes().await.map(|b| b.to_vec()).unwrap_or_default())
                }
                Err(_) => (0, None, Vec::new()),
            };
            if self.corrupt.as_deref().is_some_and(|p| r.path.contains(p)) && !body.is_empty() {
                self.corrupt = None;
                body[0] ^= 0xff;
                self.http_done.push(format!("{} {} → corrompue", r.method, r.path));
            }
            self.http_done.push(format!("{} {} → {status}", r.method, r.path));
            self.app.dispatch(Command::NetResponse { id: r.id, status, body, content_type: ct });
        }
    }

    fn note(&self) -> &Note {
        &self.app.editors[&self.handle].note
    }

    fn edit(&mut self, cmd: EditCommand) -> Reply {
        let r = self.app.dispatch(Command::Edit { handle: self.handle, cmd });
        assert!(!matches!(r, Reply::Error { .. }), "{} : {r:?}", self.name);
        r
    }

    /// Trait au stylet (coordonnées de la vue).
    fn stroke(&mut self, x: f32, y: f32) {
        let h = self.handle;
        let t0 = now_ms() as f64;
        for (i, phase) in [0u8, 1, 1, 1, 2].into_iter().enumerate() {
            let k = i as f32;
            self.app.dispatch(Command::Pointer { handle: h, phase, x: x + 12.0 * k, y: y + 5.0 * k, t: t0 + 8.0 * k as f64, pressure: 0.6, pen: true });
        }
    }

    fn body(&mut self, text: &str) {
        self.edit(EditCommand::SetText { id: "0:0".into(), text: text.into() });
    }

    fn body_text(&self) -> String {
        self.note().state().text(nb_model::op::BODY_TEXT).map(|t| t.plain_text()).unwrap_or_default()
    }

    fn undo(&mut self) {
        self.app.dispatch(Command::Undo { handle: self.handle });
    }

    fn brief(&self) -> String {
        let doc = self.app.editors.get(&self.handle).map(|e| {
            let st = e.note.state();
            let inks = st.live_entities().filter(|x| matches!(x.body, EntityBody::Ink(_))).count();
            let text = st.text(nb_model::op::BODY_TEXT).map(|t| t.plain_text()).unwrap_or_default();
            format!("pages {}, traits {inks}, texte {text:?}", st.page_count())
        });
        format!("{:?} ; mutations en file {} ; {doc:?}", self.sync(), self.library_mutations_pending())
    }

    fn on_replica(&self) -> bool {
        self.sync().status == nb_app::sync::SyncStatus::Online
            && self.app.sync.known_replica(&self.app.lib.store, self.note().header().note_id) == Some(self.note().site())
    }

    fn sync(&self) -> nb_app::sync::SyncRecord {
        self.app.sync.record(&self.app.lib.store)
    }

    fn inks(&self) -> usize {
        self.note().state().live_entities().filter(|e| matches!(e.body, EntityBody::Ink(_))).count()
    }
}

/// Fait tourner les deux clients jusqu'à `done` (ou échec au bout de `secs`).
async fn run_until(a: &mut Client, b: &mut Client, secs: u64, what: &str, done: impl Fn(&Client, &Client) -> bool) {
    let t = Instant::now();
    loop {
        a.tick().await;
        b.tick().await;
        if done(a, b) {
            return;
        }
        if t.elapsed() > Duration::from_secs(secs) {
            panic!("{what} : délai dépassé\n A : {}\n B : {}", a.brief(), b.brief());
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn settled(a: &Client, b: &Client) -> bool {
    let (sa, sb) = (a.sync(), b.sync());
    sa.pending_ops == 0 && sb.pending_ops == 0 && a.note().state() == b.note().state()
}

/// `.ntb` normalisé : seuls le site de l'éditeur (propre à chaque appareil) et l'ordre
/// d'application du journal (propre à chaque réplique) sont neutralisés ; tout le reste, dont
/// les horodatages serveur, doit être identique.
/// PNG synthétique (dégradé).
fn image_png(w: u32, h: u32) -> Vec<u8> {
    let img = image::RgbaImage::from_fn(w, h, |x, y| image::Rgba([(x * 4) as u8, (y * 5) as u8, 128, 255]));
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

fn folder_id_str(id: nb_model::ids::Uuid) -> String {
    uuid::Uuid::from_u128(id.0).to_string()
}

fn canonical_ntb(n: &Note, note_id: nb_model::ids::Uuid) -> Vec<u8> {
    let bytes = nb_app::ntb::write_ntb(n, None).unwrap();
    let mut f = nb_ntb::read(&bytes).unwrap();
    f.header.editor_site = 0;
    f.header.note_id = note_id;
    f.ops.sort_by_key(|o| o.id);
    nb_ntb::write(&f).unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn two_app_cores_converge_through_the_server() {
    // Parties de 256 Kio : l'enregistrement de test passe par l'envoi en plusieurs parties.
    let srv = Server::start(&[("DOWZE_NOTE_UPLOAD_PART_BYTES", "262144")]).await;
    // Deux appareils du même compte : bibliothèque et notes synchronisées.
    let alice = srv.user("alice-e2e@example.com").await;
    let mut alice2 = alice.clone();
    let d = alice.post("/v1/devices", serde_json::json!({ "name": "it-2", "platform": "it", "app_version": "1.0.0" })).await;
    alice2.device_id = d["device_id"].as_str().unwrap().parse().unwrap();
    let note = alice.create_note("E2E").await;

    let mut a = Client::new("A", &srv, &alice).await;
    let mut b = Client::new("B", &srv, &alice2).await;
    // La note créée sur le serveur arrive dans les deux bibliothèques (delta de bibliothèque).
    run_until(&mut a, &mut b, 20, "bibliothèque initiale", |a, b| a.summary(note).is_some() && b.summary(note).is_some()).await;
    a.open(note);
    b.open(note);
    // Connexion, puis passage du site provisoire au réplica attribué par le serveur (la première
    // page, créée à l'ouverture d'une note vide, a été écrite sous le site provisoire).
    run_until(&mut a, &mut b, 20, "connexion et réplicas", |a, b| a.on_replica() && b.on_replica() && settled(a, b)).await;
    eprintln!("réplicas : A {} / B {}, pages {}", a.note().site().0, b.note().site().0, a.note().state().page_count());

    // 1. Premier trait et texte chez A.
    a.stroke(120.0, 150.0);
    a.body("Bonjour");
    run_until(&mut a, &mut b, 20, "premier échange", |a, b| settled(a, b) && b.inks() == 1).await;
    assert_eq!(b.body_text(), "Bonjour");

    // 2. Éditions concurrentes : texte des deux côtés, traits, page ajoutée par B.
    b.body("Bonjour le monde");
    a.stroke(200.0, 300.0);
    b.stroke(300.0, 400.0);
    b.edit(EditCommand::AddPage { after: Some(0) });
    run_until(&mut a, &mut b, 20, "éditions concurrentes", |a, b| settled(a, b) && a.inks() == 3).await;
    assert_eq!(a.body_text(), "Bonjour le monde");
    assert_eq!(a.note().state().page_count(), b.note().state().page_count());
    let pages_before = a.note().state().page_count();

    // 3. Annulation chez A (son dernier trait) : propagée.
    a.undo();
    run_until(&mut a, &mut b, 20, "annulation", |a, b| settled(a, b) && b.inks() == 2).await;

    // 4. B est coupé ; chacun édite de son côté.
    b.cut.store(true, Ordering::SeqCst);
    run_until(&mut a, &mut b, 20, "coupure de B", |_, b| b.sync().status != nb_app::sync::SyncStatus::Online).await;
    let connects_before = b.connects.load(Ordering::SeqCst);
    b.body("Bonjour le monde !");
    b.stroke(50.0, 600.0);
    b.edit(EditCommand::AddPage { after: None });
    let last = b.note().state().page_count() as u32 - 1;
    b.edit(EditCommand::DeletePage { index: last }); // ajout puis suppression hors ligne
    b.undo(); // … puis annulation de la suppression
    a.body("Salut le monde");
    a.stroke(400.0, 700.0);
    a.edit(EditCommand::DeletePage { index: 1 });
    // Pendant la coupure, B tente de se reconnecter (délai croissant) sans y parvenir.
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(2) {
        a.tick().await;
        b.tick().await;
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(b.sync().pending_ops > 0, "B garde ses ops en attente");
    assert!(b.connects.load(Ordering::SeqCst) > connects_before, "B a retenté");
    assert_ne!(a.note().state(), b.note().state());

    // 5. Reconnexion : tout converge.
    b.cut.store(false, Ordering::SeqCst);
    run_until(&mut a, &mut b, 60, "reconnexion", settled).await;
    assert_eq!(a.note().state().page_count(), pages_before - 1 + 1, "page supprimée par A, page ajoutée (rétablie) par B");
    assert_eq!(a.inks(), 4);
    let text = a.body_text();
    assert!(text.contains("Salut") && text.contains('!'), "fusion du texte : {text:?}");

    // 6. Annulation après reconnexion chez B : son ajout de page hors ligne (la suppression de
    //    cette page ayant déjà été annulée) disparaît, propagé ; le trait hors ligne reste.
    let inks_before = b.inks();
    b.undo();
    assert_eq!(b.note().state().page_count(), pages_before - 1, "la page ajoutée hors ligne disparaît");
    assert_eq!(b.inks(), inks_before, "le trait n'est pas annulé à la place de la page");
    run_until(&mut a, &mut b, 20, "annulation après reconnexion", |a, b| settled(a, b) && a.note().state().page_count() == pages_before - 1).await;

    // 7. Documents identiques, égaux à l'état du serveur, exports `.ntb` identiques.
    assert_eq!(a.note().state(), b.note().state());
    let sa = a.note().state().clone();
    let r = alice.req(reqwest::Method::GET, &format!("/v1/notes/{note}/log?after_seq=0")).send().await.unwrap();
    let chunk: nb_proto::LogChunk = nb_proto::decode_value(&r.bytes().await.unwrap()).unwrap();
    assert!(chunk.snapshot.is_none());
    let mut server = Note::new(NoteHeader::default(), SiteId(60000));
    server.receive_all(chunk.ops.iter().map(|d| d.to_op().unwrap()));
    assert_eq!(server.pending_len(), 0);
    assert_eq!(server.state(), a.note().state(), "état reconstruit par le serveur");
    let (na, nb_) = (canonical_ntb(a.note(), nb(note)), canonical_ntb(b.note(), nb(note)));
    if na != nb_ {
        let (fa, fb) = (nb_ntb::read(&na).unwrap(), nb_ntb::read(&nb_).unwrap());
        assert_eq!(fa.header, fb.header);
        for (x, y) in fa.ops.iter().zip(&fb.ops) {
            assert_eq!(x, y, "première op différente dans les .ntb");
        }
        assert_eq!(fa.ops.len(), fb.ops.len());
    }
    assert_eq!(na, nb_, ".ntb normalisés identiques");
    // Et chaque export brut se relit dans le même état.
    for c in [&a, &b] {
        let f = nb_ntb::read(&nb_app::ntb::write_ntb(c.note(), None).unwrap()).unwrap();
        let mut n = Note::new(NoteHeader::default(), SiteId(60001));
        n.receive_all(f.ops);
        assert_eq!(n.state(), &sa, "relecture du .ntb de {}", c.name);
    }
    // 7 bis. Assets : A insère une image, un fond de page PDF et un court enregistrement ; B les
    //        télécharge (paresseusement, note ouverte) et obtient les mêmes octets. Une partie du
    //        téléversement et un morceau du téléchargement échouent, un corps arrive corrompu :
    //        reprise et vérification d'empreinte.
    let png = image_png(64, 48);
    let pdf = b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 612 792]>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n".to_vec();
    let audio: Vec<u8> = {
        let mut v = b"\0\0\0\x18ftypM4A \0\0\0\0".to_vec();
        let mut x: u32 = 12345;
        v.extend((0..700_000).map(|_| {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (x >> 16) as u8
        }));
        v
    };
    a.fail.push(("/parts/2".into(), 1));
    b.fail.push(("direct=true".into(), 1));
    b.corrupt = Some("direct=true".into());
    a.edit(EditCommand::InsertImage { bytes: png.clone(), name: "photo.png".into(), at: Some((200.0, 300.0)) });
    let put = |c: &Client, bytes: &[u8], mime: &str| nb_app::store::LibraryStore::put_asset(&c.app.lib.store, bytes, mime).unwrap();
    let pdf_hash = put(&a, &pdf, "application/pdf");
    let audio_hash = put(&a, &audio, "audio/mp4");
    {
        let ed = a.app.editors.get_mut(&a.handle).unwrap();
        let page = ed.note.state().page_at(0).unwrap();
        let meta = |h, name: &str, mime: &str, size: usize| AssetMeta { hash: h, file_name: name.into(), mime_type: mime.into(), file_size: size as u64 };
        let mut bg = ed.note.state().pages().next().unwrap().props.background.value.clone();
        bg.pdf = Some(PdfPageSource { meta: meta(pdf_hash, "cours.pdf", "application/pdf", pdf.len()), total_pages: 1, pages_consumed: 1, ..Default::default() });
        ed.note.commit(Payload::ModifyPages { pages: vec![page], patch: PagePatch { background: Some(bg), ..Default::default() }.into(), move_to: None });
        ed.note.commit(Payload::CreateRecording(Box::new(RecordingProps { asset: meta(audio_hash, "cours.m4a", "audio/mp4", audio.len()), name: "Cours".into(), start_time: 1, end_time: 2_001, ..Default::default() })));
    }
    a.tick().await; // écrit les ops (fin de commande) puis lance les transferts
    let image_hash = a.note().state().live_entities().find_map(|e| match &e.body {
        EntityBody::Block(bl) => bl.state.image.value.as_ref().map(|i| i.meta.hash),
        _ => None,
    }).expect("image insérée");
    let mut saw_placeholder = false;
    let t = Instant::now();
    loop {
        a.tick().await;
        b.tick().await;
        let missing = b.app.editor(b.handle).map(|r| r.missing_assets.len()).unwrap_or(0);
        saw_placeholder |= missing > 0;
        let have = |h: &AssetHash| nb_app::store::LibraryStore::asset(&b.app.lib.store, h).ok().flatten();
        if settled(&a, &b) && missing == 0 && [image_hash, pdf_hash, audio_hash].iter().all(|h| have(h).is_some()) {
            break;
        }
        assert!(t.elapsed() < Duration::from_secs(60), "assets : délai dépassé\n A : {}\n B : {}\n HTTP A : {:?}\n HTTP B : {:?}", a.brief(), b.brief(), a.http_done, b.http_done);
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(saw_placeholder, "espaces réservés dans la vue de B avant l'arrivée des assets");
    for (h, bytes) in [(image_hash, &png), (pdf_hash, &pdf), (audio_hash, &audio)] {
        assert_eq!(&nb_app::store::LibraryStore::asset(&b.app.lib.store, &h).unwrap().unwrap(), bytes, "octets identiques chez B");
    }
    // B « rend » l'image (décodage), voit le fond PDF de la page et l'enregistrement à lire.
    assert!(image::load_from_memory(&png).is_ok());
    let sb = b.note().state();
    assert_eq!(sb.pages().next().unwrap().props.background.value.pdf.as_ref().unwrap().meta.hash, pdf_hash);
    assert!(sb.live_entities().any(|e| matches!(&e.body, EntityBody::Recording(r) if r.asset.value.hash == audio_hash)));
    assert!(a.http_done.iter().any(|r| r.contains("/parts/2") && r.contains("panne")), "{:?}", a.http_done);
    assert!(a.http_done.iter().any(|r| r.contains("/complete") && r.ends_with("200")), "{:?}", a.http_done);
    assert!(b.http_done.iter().any(|r| r.contains("corrompue")), "{:?}", b.http_done);

    // 8. Bibliothèque : dossier et note créés chez A, puis renommés, déplacés, supprimés ; B suit.
    let Reply::Created { id: folder } = a.app.dispatch(Command::CreateFolder { parent: None }) else { panic!("dossier") };
    let folder_id = nb_app::types::uuid_of(&folder).unwrap();
    let Reply::Created { id: fresh } = a.app.dispatch(Command::CreateNote) else { panic!("note") };
    let fresh_id = uuid::Uuid::from_u128(nb_app::types::uuid_of(&fresh).unwrap().0);
    a.app.dispatch(Command::MoveNote { id: fresh.clone(), folder: Some(folder.clone()) });
    run_until(&mut a, &mut b, 20, "dossier et note créés", |a, b| {
        a.library_mutations_pending() == 0 && b.folder(folder_id).is_some() && b.summary(fresh_id).is_some_and(|n| n.organizer == Some(folder_id))
    })
    .await;
    assert_eq!(b.folder(folder_id).unwrap().title, a.folder(folder_id).unwrap().title);
    a.app.dispatch(Command::RenameNote { id: fresh.clone(), title: "Synchronisée".into() });
    a.app.dispatch(Command::RenameFolder { id: folder.clone(), title: "Classeur".into() });
    run_until(&mut a, &mut b, 20, "renommages", |a, b| {
        a.library_mutations_pending() == 0 && b.summary(fresh_id).is_some_and(|n| n.title == "Synchronisée") && b.folder(folder_id).is_some_and(|f| f.title == "Classeur")
    })
    .await;
    assert!(b.library_titles().contains(&"Synchronisée".to_string()), "vue de bibliothèque de B : {:?}", b.library_titles());
    a.app.dispatch(Command::MoveNote { id: fresh.clone(), folder: None });
    run_until(&mut a, &mut b, 20, "déplacement", |a, b| a.library_mutations_pending() == 0 && b.summary(fresh_id).is_some_and(|n| n.organizer.is_none())).await;
    a.app.dispatch(Command::TrashNote { id: fresh.clone() });
    a.app.dispatch(Command::DeleteFolder { id: folder.clone() });
    run_until(&mut a, &mut b, 20, "suppressions", |a, b| {
        a.library_mutations_pending() == 0 && b.folder(folder_id).is_none() && b.summary(fresh_id).is_some_and(|n| n.deleted_at.is_some())
    })
    .await;
    assert!(!b.library_titles().contains(&"Synchronisée".to_string()), "note à la corbeille, hors de « Toutes les notes »");
    // Le serveur a bien la même bibliothèque.
    let lib = alice.get("/v1/library").await;
    let entry = lib["notes"].as_array().unwrap().iter().find(|n| n["note_id"] == fresh_id.to_string()).unwrap().clone();
    assert_eq!(entry["title"], "Synchronisée");
    assert!(entry["trashed_at_ms"].as_i64().is_some());
    assert!(
        lib["folders"].as_array().unwrap().iter().all(|f| f["folder_id"] != folder_id_str(folder_id) || f["trashed_at_ms"].as_i64().is_some()),
        "dossier supprimé (corbeille) côté serveur"
    );

    // 9. Copie serveur d'une note synchronisée dont l'historique local a été compacté : la copie
    //    reprend le journal et l'instantané du serveur, rien n'est perdu.
    let source = (a.body_text(), a.inks(), a.note().state().page_count());
    let snap = a.note().snapshot_bytes();
    let src_id = nb(note);
    nb_app::store::StoreAccess::call_store(&a.app.lib.store, move |s: &mut dyn nb_store::Store| {
        let n = Note::from_snapshot(SiteId(0), &snap, []).unwrap();
        s.compact_note(src_id, &n, i64::MAX / 2, nb_store::CompactionPolicy { max_tail_ops: 1, max_tail_bytes: 1, keep_snapshots: 1 }).unwrap();
        s.prune_ops(src_id, u64::MAX, i64::MAX).unwrap();
        assert!(s.ops_after(src_id, 0).unwrap().len() < 5, "début du journal local supprimé");
    });
    assert!(matches!(a.app.dispatch(Command::Duplicate { ids: vec![nb_app::types::id_of(nb(note))] }), Reply::Ok), "copie côté serveur");
    let find_copy = |c: &Client| {
        nb_app::store::LibraryStore::notes(&c.app.lib.store, &nb_store::NoteFilter::default(), nb_store::NoteSort::default())
            .unwrap()
            .into_iter()
            .find(|n| n.title.ends_with("(copie)"))
            .map(|n| n.id)
    };
    run_until(&mut a, &mut b, 30, "copie serveur dans les deux bibliothèques", |a, b| find_copy(a).is_some() && find_copy(b).is_some()).await;
    assert!(a.http_done.iter().any(|r| r.contains("/duplicate") && r.ends_with("200")), "{:?}", a.http_done);
    let copy_id = find_copy(&a).unwrap();
    let copy = uuid::Uuid::from_u128(copy_id.0);
    let Reply::Opened { handle: hb } = b.app.dispatch(Command::OpenNote { id: nb_app::types::id_of(copy_id) }) else { panic!("ouverture de la copie") };
    let doc = |c: &Client, h: u64| {
        let st = c.app.editors[&h].note.state();
        let inks = st.live_entities().filter(|x| matches!(x.body, EntityBody::Ink(_))).count();
        (st.text(nb_model::op::BODY_TEXT).map(|t| t.plain_text()).unwrap_or_default(), inks, st.page_count())
    };
    let want = source.clone();
    run_until(&mut a, &mut b, 30, "copie reçue par B", move |_, b| doc(b, hb) == want).await;
    b.app.dispatch(Command::CloseNote { handle: hb });

    // 10. Dossier mis à la corbeille chez A, restauré chez B, revu chez A.
    let Reply::Created { id: f2 } = a.app.dispatch(Command::CreateFolder { parent: None }) else { panic!("dossier") };
    let f2_id = nb_app::types::uuid_of(&f2).unwrap();
    run_until(&mut a, &mut b, 20, "dossier à restaurer créé", |a, b| a.library_mutations_pending() == 0 && b.folder(f2_id).is_some()).await;
    a.app.dispatch(Command::DeleteFolder { id: f2.clone() });
    run_until(&mut a, &mut b, 20, "dossier à la corbeille", |a, b| a.library_mutations_pending() == 0 && b.folder(f2_id).is_none()).await;
    assert!(matches!(b.app.dispatch(Command::RestoreFolder { id: f2.clone() }), Reply::Ok));
    run_until(&mut a, &mut b, 20, "dossier restauré", |a, b| b.library_mutations_pending() == 0 && a.folder(f2_id).is_some() && b.folder(f2_id).is_some()).await;

    // 11. Bibliothèque trop ancienne : B, coupé, manque un renommage puis le journal de
    //     bibliothèque est purgé ; à la reconnexion, relecture complète par HTTP.
    b.cut.store(true, Ordering::SeqCst);
    run_until(&mut a, &mut b, 20, "coupure de B (bibliothèque)", |_, b| b.sync().status != nb_app::sync::SyncStatus::Online).await;
    a.app.dispatch(Command::RenameNote { id: nb_app::types::id_of(copy_id), title: "Copie renommée".into() });
    run_until(&mut a, &mut b, 20, "renommage envoyé", |a, _| a.library_mutations_pending() == 0).await;
    srv.db.execute("delete from library_log", &[]).await.unwrap();
    b.cut.store(false, Ordering::SeqCst);
    run_until(&mut a, &mut b, 40, "relecture de la bibliothèque", |_, b| b.summary(copy).is_some_and(|n| n.title == "Copie renommée")).await;
    assert!(b.http_done.iter().any(|r| r.starts_with("GET /v1/library → 200")), "{:?}", b.http_done);

    // Aucune erreur restée affichée après rétablissement (créations, pannes simulées, coupures).
    run_until(&mut a, &mut b, 10, "erreurs effacées", |a, b| a.sync().last_error.is_none() && b.sync().last_error.is_none()).await;

    eprintln!(
        "E2E : {} ops serveur, {} pages, {} traits, texte {:?}, {} reconnexions de B",
        chunk.ops.len(),
        sa.page_count(),
        a.inks(),
        a.body_text(),
        b.connects.load(Ordering::SeqCst) - connects_before
    );
}

/// Événement créé dans l'app sur un appareil (`CalendarCommand::AddManualEvent` : envoi par la
/// file HTTP du cœur, `POST /v1/calendar/manual-events`) : le serveur envoie
/// `notify calendar_changed` aux autres appareils du compte, et le calendrier de l'autre cœur
/// relit ses événements sans action de sa coquille. Chez A, l'événement ne s'affiche qu'une fois
/// (copie locale et occurrence rendue par le serveur réconciliées). La suppression suit le même
/// chemin.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn manual_event_on_one_device_refreshes_the_other_calendar() {
    use nb_app::calendar::CalendarCommand;
    let srv = Server::start(&[]).await;
    let alice = srv.user("cal-e2e@example.com").await;
    let mut alice2 = alice.clone();
    let d = alice.post("/v1/devices", serde_json::json!({ "name": "it-cal", "platform": "it", "app_version": "1.0.0" })).await;
    alice2.device_id = d["device_id"].as_str().unwrap().parse().unwrap();
    let mut a = Client::new("A", &srv, &alice).await;
    let mut b = Client::new("B", &srv, &alice2).await;
    let online = |c: &Client| c.sync().status == nb_app::sync::SyncStatus::Online;
    run_until(&mut a, &mut b, 20, "connexion", |a, b| online(a) && online(b)).await;
    // Calendriers : premier chargement par la file HTTP de chaque cœur.
    a.app.dispatch(Command::Calendar(CalendarCommand::Refresh));
    b.app.dispatch(Command::Calendar(CalendarCommand::Refresh));
    let loads = |c: &Client| c.http_done.iter().filter(|h| h.starts_with("GET /v1/calendar/events") && h.ends_with("200")).count();
    run_until(&mut a, &mut b, 20, "calendriers chargés", |a, b| loads(a) >= 1 && loads(b) >= 1).await;
    let before = loads(&b);

    // A crée un événement par la commande de son cœur.
    let title = "Réunion de bout en bout";
    let form = nb_calendar::agenda::ManualEventForm {
        name: title.into(),
        date: Some(nb_calendar::time::local_date(now_ms() + 86_400_000, nb_calendar::Tz::UTC)),
        time: nb_calendar::time::parse_hhmm("10:00"),
        ..Default::default()
    };
    let r = a.app.dispatch(Command::Calendar(CalendarCommand::AddManualEvent { form }));
    let Reply::Calendar(nb_app::calendar::CalendarReply::Created { id: uid }) = r else { panic!("{r:?}") };
    let count = |c: &Client| c.app.calendar.as_ref().map_or(0, |cal| cal.occurrences(now_ms()).iter().filter(|o| o.title == title).count());
    run_until(&mut a, &mut b, 20, "envoi par A, notify → relecture chez B", |a, b| count(b) == 1 && a.http_done.iter().any(|h| h.starts_with("POST /v1/calendar/manual-events") && h.ends_with("201")))
        .await;
    assert!(loads(&b) > before, "relecture déclenchée par la notification : {:?}", b.http_done);
    // A relit aussi (sa propre notification) : toujours une seule occurrence.
    let a_loads = loads(&a);
    run_until(&mut a, &mut b, 20, "relecture chez A", |a, _| loads(a) > a_loads || a_loads >= 2).await;
    assert_eq!(count(&a), 1, "jamais deux fois chez A");

    // Suppression chez A : DELETE au serveur, B relit et l'événement disparaît.
    a.app.dispatch(Command::Calendar(CalendarCommand::RemoveEvent { uid }));
    run_until(&mut a, &mut b, 20, "suppression propagée", |a, b| count(b) == 0 && count(a) == 0).await;
    drop(srv);
}
