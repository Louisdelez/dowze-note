//! Moteurs de la phase 2 dans la coquille : recherche (`nb-search` : extraits dans la
//! bibliothèque, index tenu à jour à chaque application d'ops, persistance au repos),
//! synchronisation (`nb-sync` : indicateur, réglages, lecture seule ; désactivée par défaut),
//! cartes d'étude (panneau, séance de révision, import / export), formats (Markdown, RTF, texte,
//! images de pages par `nb-render`, images en pages, archive de la bibliothèque).
//!
//! Module enfant de `window.rs` (partage `Win`). La logique est dans `nb-app` (`search`, `sync`,
//! `study`, `formats`) et passe par `EditCommand` comme pour les autres coquilles.

use super::*;
use nb_app::search::SnippetView;
use nb_app::sync::{SyncCommand, SyncService, SyncStatus};

thread_local! {
    /// Synchronisation : une par processus (un seul stockage, plusieurs fenêtres).
    static SYNC: RefCell<Option<SyncService>> = const { RefCell::new(None) };
    /// Dernier passage de la recherche au repos (ms).
    static LAST_IDLE: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
    /// Dernière vérification des assets manquants (ms).
    static LAST_ASSETS: std::cell::Cell<f64> = const { std::cell::Cell::new(0.0) };
}

fn with_sync<R>(store: &Store, f: impl FnOnce(&mut SyncService) -> R) -> R {
    SYNC.with(|s| {
        let mut s = s.borrow_mut();
        let svc = s.get_or_insert_with(|| {
            let mut svc = SyncService::load(store);
            svc.set_transport(Box::new(nb_app::sync::ws::WsTransport::default()));
            svc
        });
        f(svc)
    })
}

/// Réplique attribuée par le serveur pour une note, si la synchronisation la connaît.
pub(super) fn known_replica(store: &Store, note: nb_model::ids::Uuid) -> Option<nb_model::ids::SiteId> {
    with_sync(store, |s| s.known_replica(store, note))
}

// ------------------------------------------------------------------ crochets de `Win`

/// Note ouverte dans un panneau : indexée, abonnée à la synchronisation.
pub(super) fn note_opened(win: &mut Win, pane: usize) {
    let now = nb_app::now_ms();
    let Win { panes, lib, .. } = win;
    let Some(p) = panes[pane].as_mut() else { return };
    lib.search.index_note(p.ed.note_id, p.ed.note.state(), now);
    let _ = p.ed.take_ops_for_index();
    let id = p.ed.note_id;
    p.ed.read_only = with_sync(&lib.store, |s| {
        s.command(&lib.store, SyncCommand::OpenNote(id), now);
        s.is_read_only(id)
    });
}

/// Panneau fermé : dernières ops indexées et poussées, désabonnement.
pub(super) fn note_closing(win: &mut Win, p: &mut Pane) {
    let now = nb_app::now_ms();
    win.lib.search.on_editor(&mut p.ed, now);
    let id = p.ed.note_id;
    let store = &win.lib.store;
    with_sync(store, |s| {
        s.command(store, SyncCommand::Flush, now);
        s.command(store, SyncCommand::CloseNote(id), now);
    });
    if let Some(a) = win.app() {
        let e = a.global::<crate::Eng>();
        e.set_study_open(false);
        e.set_rv_active(false);
    }
}

/// Après une modification : index de recherche (ops locales et distantes), envoi.
pub(super) fn after_edit(win: &mut Win, flushed: usize) {
    let now = nb_app::now_ms();
    let Win { panes, lib, .. } = win;
    for p in panes.iter_mut().flatten() {
        lib.search.on_editor(&mut p.ed, now);
    }
    if flushed > 0 {
        with_sync(&lib.store, |s| s.command(&lib.store, SyncCommand::Flush, now));
    }
}

/// Horloge (150 ms) : synchronisation (événements appliqués aux notes ouvertes), recherche au
/// repos (toutes les secondes), indicateur.
pub(super) fn tick(w: &Rc<RefCell<Win>>) {
    let mut win = w.borrow_mut();
    let now = nb_app::now_ms();
    let events = with_sync(&win.lib.store, |s| s.tick(&win.lib.store, now));
    let mut redraw = false;
    let mut lib_changed = false;
    for ev in &events {
        if matches!(ev, nb_app::sync::NoteEvent::LibraryChanged) {
            lib_changed = true;
        }
        let Win { panes, lib, .. } = &mut *win;
        for p in panes.iter_mut().flatten() {
            redraw |= nb_app::sync::apply_event(&mut p.ed, &lib.store, ev);
        }
    }
    if redraw {
        after_edit(&mut win, 0);
        win.push_editor();
        win.request_redraw();
    }
    let m = mono_ms();
    if m - LAST_IDLE.with(|c| c.get()) > 1000.0 {
        LAST_IDLE.with(|c| c.set(m));
        if win.lib.search_idle(now) && win.lib.query.is_some() {
            lib_changed = true;
        }
    }
    if m - LAST_ASSETS.with(|c| c.get()) > 1000.0 {
        LAST_ASSETS.with(|c| c.set(m));
        check_missing_assets(&mut win);
    }
    if lib_changed {
        let _ = win.lib.reload();
        win.push_library();
    }
    push_sync(&win);
}

/// Dupliquer (même règle que `AppCore`, `Command::Duplicate`) : une note synchronisée est copiée
/// côté serveur (tout l'historique) et la copie arrive par la bibliothèque — rien à ouvrir tout de
/// suite ; les autres sont copiées localement. Renvoie les copies locales.
pub(super) fn duplicate_notes(win: &mut Win, ids: Vec<String>) -> Vec<String> {
    if !super::billing_ui::allow(win, nb_app::billing::Gate::CreateNotes { count: ids.len() as i64, owned: 0 }) {
        return Vec::new();
    }
    let store = &win.lib.store;
    let (server, local): (Vec<String>, Vec<String>) = ids.into_iter().partition(|id| {
        uuid_of(id).is_some_and(|u| with_sync(store, |s| s.enabled() && s.can_duplicate_on_server(store, u)))
    });
    for id in &server {
        if let Some(u) = uuid_of(id) {
            with_sync(store, |s| s.duplicate_on_server(u));
        }
    }
    let copies = if local.is_empty() { Vec::new() } else { win.lib.duplicate(&local).unwrap_or_default() };
    if !server.is_empty() {
        win.toast(&if copies.is_empty() { tr("desktop-engines-copie-arrive") } else { tr("desktop-engines-copies-creees-notes-synchronisees-arrivent") });
    }
    copies
}

/// Assets pas encore téléchargés des notes ouvertes : repères à l'écran, rechargement des images
/// et des fonds PDF quand ils arrivent.
pub(super) fn check_missing_assets(win: &mut Win) {
    let mut changed = false;
    let Win { panes, lib, pdf, .. } = win;
    for p in panes.iter_mut().flatten() {
        let now: Vec<nb_model::values::AssetMeta> = with_sync(&lib.store, |s| s.missing_assets(&lib.store, p.ed.note_id));
        if now == p.missing {
            continue;
        }
        let arrived = p.missing.iter().any(|m| !now.iter().any(|n| n.hash == m.hash));
        p.missing = now;
        changed = true;
        if arrived {
            pdf.load_note_assets(p.ed.note.state(), &lib.store);
            if let Some(c) = p.canvas.as_mut() {
                c.assets_arrived();
            }
        }
    }
    if changed {
        win.push_editor();
        win.request_redraw();
    }
}

/// Repères des assets manquants d'un panneau (coordonnées du panneau) ; vrai si un
/// enregistrement manque.
pub(super) fn missing_items(p: &Pane, pane: usize) -> (Vec<crate::MissingItem>, bool) {
    use nb_model::entities::EntityBody;
    let mut out = Vec::new();
    if p.missing.is_empty() {
        return (out, false);
    }
    let audio = p.missing.iter().any(|m| m.mime_type.starts_with("audio/"));
    let ed = &p.ed;
    let v = &ed.viewport;
    let rect = |min: nb_ink::Vec2, max: nb_ink::Vec2, kind: i32| {
        let (x0, y0) = v.doc_to_screen(min);
        let (x1, y1) = v.doc_to_screen(max);
        crate::MissingItem { pane: pane as i32, kind, x: x0, y: y0, w: (x1 - x0).max(1.0), h: (y1 - y0).max(1.0) }
    };
    // Images : cadre sur chaque bloc dont l'image manque.
    for e in ed.note.state().live_entities() {
        let EntityBody::Block(b) = &e.body else { continue };
        let Some(img) = b.state.image.value.as_ref() else { continue };
        if !p.missing.iter().any(|m| m.hash == img.meta.hash) {
            continue;
        }
        if let Some(q) = nb_app::images::image_quad(ed, e.id) {
            let mut r = nb_ink::Rect::EMPTY;
            for c in q.corners {
                r.include(c);
            }
            out.push(rect(r.min, r.max, 0));
        }
    }
    // Pages PDF dont le document manque.
    for pg in ed.note.state().pages() {
        let Some(src) = &pg.props.background.value.pdf else { continue };
        if !p.missing.iter().any(|m| m.hash == src.meta.hash) {
            continue;
        }
        if let Some(info) = ed.pages.iter().find(|i| i.id == pg.id) {
            out.push(rect(info.rect.min, info.rect.max, 1));
        }
    }
    (out, audio)
}

/// Indicateur et réglages de la synchronisation.
pub(super) fn push_sync(win: &Win) {
    let Some(a) = win.app() else { return };
    let e = a.global::<crate::Eng>();
    let rec = with_sync(&win.lib.store, |s| s.record(&win.lib.store));
    let status = match rec.status {
        SyncStatus::Off => 0,
        SyncStatus::Connecting => 1,
        SyncStatus::Online => 2,
        SyncStatus::Offline => 3,
        SyncStatus::AuthExpired => 4,
        SyncStatus::Outdated => 5,
    };
    if e.get_sync_status() != status {
        e.set_sync_status(status);
    }
    if e.get_sync_label().as_str() != rec.label {
        e.set_sync_label(rec.label.as_str().into());
    }
    e.set_sync_pending(rec.pending_ops as i32);
    if e.get_sync_error().as_str() != rec.last_error.as_deref().unwrap_or("") {
        e.set_sync_error(rec.last_error.unwrap_or_default().into());
    }
    let peers: Vec<SharedString> = rec.peers.iter().map(|p| format!("{}{}", p.name, if p.can_edit { "" } else { " (lecture)" }).into()).collect();
    if e.get_sync_peers().row_count() != peers.len() {
        e.set_sync_peers(ModelRc::new(VecModel::from(peers)));
    }
    let ro = win.pane().is_some_and(|p| p.ed.read_only);
    if e.get_read_only() != ro {
        e.set_read_only(ro);
    }
}

// ------------------------------------------------------------------ recherche

/// Extrait de recherche pour une carte : morceaux surlignés, fenêtre centrée sur le premier terme.
pub(super) fn snippet_parts(snips: &[SnippetView]) -> (ModelRc<crate::SnipPart>, SharedString) {
    let Some(s) = snips.iter().find(|s| s.source != nb_app::search::SnippetSource::Title).or(snips.first()) else {
        return (ModelRc::default(), SharedString::default());
    };
    let chars: Vec<char> = s.text.chars().collect();
    let first = s.highlights.first().map(|h| h.0 as usize).unwrap_or(0);
    let start = first.saturating_sub(18);
    let end = (start + 70).min(chars.len());
    let mut parts = Vec::new();
    let mut at = start;
    let push = |parts: &mut Vec<crate::SnipPart>, a: usize, b: usize, hl: bool| {
        if b > a {
            let mut t: String = chars[a..b].iter().map(|c| if c.is_whitespace() { ' ' } else { *c }).collect();
            if a == start && start > 0 && !hl {
                t = format!("…{}", t.trim_start());
            }
            parts.push(crate::SnipPart { text: t.into(), hl });
        }
    };
    for &(a, b) in &s.highlights {
        let (a, b) = ((a as usize).clamp(start, end), (b as usize).clamp(start, end));
        push(&mut parts, at, a, false);
        push(&mut parts, a, b, true);
        at = b;
    }
    push(&mut parts, at, end, false);
    (ModelRc::new(VecModel::from(parts)), s.source.label().into())
}

/// Note ouverte depuis une recherche : la barre ⌘F reprend la requête (termes surlignés,
/// première occurrence affichée).
pub(super) fn reveal_search_match(w: &Rc<RefCell<Win>>) {
    let q = w.borrow().lib.query.clone().unwrap_or_default();
    if q.trim().is_empty() {
        return;
    }
    if let Some(a) = w.borrow().app() {
        a.global::<Ed>().set_find_query(q.trim().into());
    }
    text_ui::open_find(w);
    // Termes trouvés dans une transcription : lecture placée sur le mot.
    transcribe_ui::reveal_hits(w, &q);
}

// ------------------------------------------------------------------ cartes d'étude

fn study(w: &Rc<RefCell<Win>>, cmd: EditCommand) -> EditReply {
    let r = edit(w, cmd);
    push_study(w, Some(&r));
    r
}

/// Met à jour le panneau d'étude (paquets, cartes du paquet choisi, séance).
pub(super) fn push_study(w: &Rc<RefCell<Win>>, reply: Option<&EditReply>) {
    let win = w.borrow();
    let Some(a) = win.app() else { return };
    let e = a.global::<crate::Eng>();
    let Some(p) = win.pane() else { return };
    let deck = e.get_deck().to_string();
    let deck_id = nb_app::commands::parse_entity_key(&deck);
    let now = nb_app::now_ms();
    let decks = nb_app::study::decks(&p.ed, Some(&win.lib.store), now);
    if deck_id.is_some() && !decks.iter().any(|d| d.id == deck) {
        e.set_deck("".into());
    }
    e.set_decks(ModelRc::new(VecModel::from(
        decks.iter().map(|d| crate::DeckItem { id: d.id.as_str().into(), name: d.name.as_str().into(), cards: d.cards as i32, new: d.new as i32, learning: d.learning as i32, review: d.review as i32 }).collect::<Vec<_>>(),
    )));
    let cards = deck_id.map(|d| nb_app::study::cards(&p.ed, d)).unwrap_or_default();
    e.set_cards(ModelRc::new(VecModel::from(
        cards.iter().map(|c| crate::StudyCard { id: c.id.as_str().into(), front: c.front.as_str().into(), back: c.back.as_str().into(), suspended: c.suspended }).collect::<Vec<_>>(),
    )));
    let review = match reply {
        Some(EditReply::Study(v)) => v.review.clone(),
        _ => nb_app::study::review(&p.ed, now),
    };
    match review {
        Some(r) => {
            e.set_rv_active(true);
            e.set_rv_deck_name(r.deck_name.as_str().into());
            e.set_rv_remaining(r.remaining as i32);
            e.set_rv_done(r.done as i32);
            e.set_rv_revealed(r.revealed);
            e.set_rv_finished(r.card.is_none());
            if let Some(c) = &r.card {
                e.set_rv_front(c.front.as_str().into());
                e.set_rv_back(c.back.as_str().into());
            }
            e.set_rv_previews(ModelRc::new(VecModel::from(r.previews.iter().map(|s| SharedString::from(s.as_str())).collect::<Vec<_>>())));
        }
        None => e.set_rv_active(false),
    }
}

fn study_import(w: &Rc<RefCell<Win>>) {
    let Some(path) = rfd::FileDialog::new().set_title(tr("desktop-engines-importer-cartes")).add_filter(tr("desktop-engines-cartes-txt-csv-anki"), &["txt", "csv", "tsv", "apkg", "colpkg"]).pick_file() else { return };
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("cartes.txt").to_string();
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => return w.borrow_mut().error(&tr("ios-app-import-impossible"), &e.to_string()),
    };
    // Limite du plan gratuit (3 000 cartes), vérifiée avant toute écriture.
    let r = study(w, EditCommand::StudyImport { deck_name: String::new(), file_name: name, bytes, limit: Some(nb_app::formats::FREE_IMPORT_CARD_LIMIT as u32) });
    if let EditReply::Created { id } = r {
        if let Some(a) = w.borrow().app() {
            a.global::<crate::Eng>().set_deck(id.into());
        }
        push_study(w, None);
        w.borrow_mut().toast(&tr("web-study-cartes-importees"));
    }
}

fn save_file(w: &Rc<RefCell<Win>>, title: &str, f: nb_app::formats::ExportFile) {
    let Some(path) = rfd::FileDialog::new().set_title(title).set_file_name(&f.file_name).save_file() else { return };
    let mut win = w.borrow_mut();
    match std::fs::write(&path, &f.bytes) {
        Ok(_) => win.toast(&tr1("desktop-engines-exporte", path.display())),
        Err(e) => win.error(&tr("desktop-engines-ecriture-impossible"), &e.to_string()),
    }
}

// ------------------------------------------------------------------ formats

/// Export Markdown (`md`), RTF (`rtf`) ou texte brut (`txt`) de la note.
pub(super) fn export_text(w: &Rc<RefCell<Win>>, id: Option<String>, fmt: &str) {
    let format = match fmt {
        "md" => nb_app::formats::TextFormat::Markdown,
        "rtf" => nb_app::formats::TextFormat::Rtf,
        _ => nb_app::formats::TextFormat::Plain,
    };
    let file = {
        let mut win = w.borrow_mut();
        let open = win.pane().filter(|p| id.as_deref().is_none_or(|i| nb_app::types::id_of(p.ed.note_id) == i)).map(|p| nb_app::formats::export_text(p.ed.note.state(), format));
        match open {
            Some(f) => f,
            None => {
                let Some(u) = id.as_deref().and_then(uuid_of) else { return };
                match NoteStore::open_note(&win.lib.store, u, nb_model::ids::SiteId(0)) {
                    Ok(n) => nb_app::formats::export_text(n.state(), format),
                    Err(e) => return win.error(&tr("ios-common-export-impossible"), &e.to_string()),
                }
            }
        }
    };
    save_file(w, &tr("desktop-engines-exporter-texte"), file);
}

/// Images de pages rendues par `nb-render` (crochet `PageRenderer` de `nb-ntb`) quand la note
/// est ouverte dans un panneau ; sinon rendu par le PDF exporté. Renvoie faux si la note n'est
/// pas ouverte.
pub(super) fn export_images_rendered(w: &Rc<RefCell<Win>>, id: Option<&str>, fmt: &str) -> bool {
    let files = {
        let mut win = w.borrow_mut();
        let i = (0..2).find(|i| win.panes[*i].as_ref().is_some_and(|p| id.is_none_or(|x| nb_app::types::id_of(p.ed.note_id) == x) && p.canvas.is_some()));
        let Some(i) = i else { return false };
        let p = win.panes[i].as_mut().unwrap();
        let Pane { ed, canvas, .. } = p;
        let opts = nb_app::formats::PageImageOptions { format: if fmt == "jpeg" { nb_app::formats::ImageFormat::Jpeg(90) } else { nb_app::formats::ImageFormat::Png }, scale: 2.0, paper: true };
        match nb_app::formats::export_page_images(canvas.as_mut().unwrap(), ed, None, &opts) {
            Ok(f) => f,
            Err(e) => {
                win.error(&tr("ios-common-export-impossible"), &e);
                return true;
            }
        }
    };
    let Some(dir) = rfd::FileDialog::new().set_title(tr("desktop-engines-exporter-pages-images")).pick_folder() else { return true };
    let n = files.iter().filter(|f| std::fs::write(dir.join(&f.file_name), &f.bytes).is_ok()).count();
    w.borrow_mut().toast(&tr2("desktop-engines-image-s-exportee-s", n, dir.display()));
    let _ = crate::platform::reveal(&dir);
    true
}

/// Images choisies dans « Importer » : une note (une page par image) dans la bibliothèque, ou
/// des pages ajoutées à la note ouverte.
pub(super) fn import_images(w: &Rc<RefCell<Win>>, files: Vec<(String, Vec<u8>)>, into_note: bool) {
    if files.is_empty() {
        return;
    }
    if into_note {
        if let EditReply::Index { value } = edit(w, EditCommand::ImportImagesAsPages { files, after: None }) {
            let mut win = w.borrow_mut();
            if let Some(p) = win.pane_mut() {
                p.ed.go_to_page(value as usize, mono_ms());
            }
            win.toast(&tr("desktop-engines-images-ajoutees-pages"));
            win.push_editor();
        }
    } else {
        let mut win = w.borrow_mut();
        let images: Vec<(Vec<u8>, String)> = files.into_iter().map(|(n, b)| (b, n)).collect();
        match nb_app::images::import_images_as_note(&mut win.lib, &images) {
            Ok(_) => win.toast(&tr("desktop-engines-images-importees-page-image")),
            Err(e) => win.error(&tr("desktop-engines-import-images-impossible"), &e),
        }
        win.push_library();
    }
}

fn library_export(w: &Rc<RefCell<Win>>) {
    let f = {
        let mut win = w.borrow_mut();
        match nb_app::formats::export_library(&win.lib.store, nb_app::now_ms()) {
            Ok(f) => f,
            Err(e) => return win.error(&tr("desktop-engines-export-bibliotheque-impossible"), &e),
        }
    };
    save_file(w, &tr("web-settings-exporter-bibliotheque"), f);
}

fn library_restore(w: &Rc<RefCell<Win>>) {
    let Some(path) = rfd::FileDialog::new().set_title(tr("desktop-engines-restaurer-archive")).add_filter(tr("desktop-engines-archive-encre"), &["zip"]).pick_file() else { return };
    let mut win = w.borrow_mut();
    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => return win.error(&tr("ios-share-lecture-impossible"), &e.to_string()),
    };
    match nb_app::formats::restore_library(&win.lib.store, bytes, false) {
        Ok(r) => {
            let _ = win.lib.reload();
            win.lib.search.library_changed();
            win.thumbs.clear();
            win.push_library();
            win.toast(&(tr1("desktop-engines-note-s-restauree-s", r.restored) + &if r.skipped > 0 { tr1("desktop-engines-ignoree-s", r.skipped) } else { String::new() }));
        }
        Err(e) => win.error(&tr("web-billing-restauration-impossible"), &e),
    }
}

// ------------------------------------------------------------------ actions et branchements

pub(super) fn ui_action(w: &Rc<RefCell<Win>>, name: &str) {
    if let Some(section) = name.strip_prefix("settings:") {
        // « IA et apps d'IA » : section propre à la coquille (portée par `Sync` dans le cœur).
        super::learn_ui::set_ai_settings(section == "ai");
        let shell: Option<&'static str> = match section {
            "audio" => Some("audio"),
            "system" => Some("system"),
            "recognition" => Some("recognition"),
            "subscription" => Some("subscription"),
            _ => None,
        };
        super::SHELL_SECTION.with(|c| c.set(shell));
        if shell == Some("subscription") {
            super::billing_ui::settings_opened(w);
        }
        if shell == Some("system") {
            super::sys_ui::push_settings(&w.borrow());
        }
        if shell == Some("recognition") {
            super::recognize_ui::push(&w.borrow());
        }
        let s = match section {
            "editor" => SettingsSection::NoteEditor,
            "library" => SettingsSection::Library,
            "deleted" => SettingsSection::RecentlyDeleted,
            "about" => SettingsSection::About,
            "sync" | "ai" => SettingsSection::Sync,
            _ => SettingsSection::Appearance,
        };
        let mut win = w.borrow_mut();
        win.ui.open_modal(Modal::Settings(s));
        if section == "sync" {
            if let Some(a) = win.app() {
                let url = with_sync(&win.lib.store, |s| s.url().to_string());
                a.global::<crate::Eng>().set_sync_url(url.into());
            }
        }
        win.push_ui();
        drop(win);
        if section == "ai" {
            super::learn_ui::settings_opened(w);
        }
    }
}

pub(super) fn wire(app: &AppWindow, win: &Rc<RefCell<Win>>) {
    let g = app.global::<crate::Eng>();
    on!(g, on_sync_apply, win, |url, token| {
        let w = win.borrow();
        with_sync(&w.lib.store, |s| s.configure(&w.lib.store, &url, &token));
        super::learn_ui::configure(&w.lib.store, &url, &token);
        push_sync(&w);
    });
    on!(g, on_study_toggle, win, | | {
        let open = {
            let w = win.borrow();
            let Some(a) = w.app() else { return };
            let e = a.global::<crate::Eng>();
            e.set_study_open(!e.get_study_open());
            e.get_study_open()
        };
        if open {
            push_study(&win, None);
        }
    });
    on!(g, on_study_select, win, |id| {
        if let Some(a) = win.borrow().app() {
            a.global::<crate::Eng>().set_deck(id);
        }
        push_study(&win, None);
    });
    on!(g, on_study_new_deck, win, |name| {
        if let EditReply::Created { id } = study(&win, EditCommand::StudyCreateDeck { name: name.to_string() }) {
            if let Some(a) = win.borrow().app() {
                a.global::<crate::Eng>().set_deck(id.into());
            }
            push_study(&win, None);
        }
    });
    on!(g, on_study_delete_deck, win, |id| {
        study(&win, EditCommand::StudyDeleteDeck { deck: id.to_string() });
    });
    on!(g, on_study_add_card, win, |front, back| {
        let deck = win.borrow().app().map(|a| a.global::<crate::Eng>().get_deck().to_string()).unwrap_or_default();
        if let EditReply::Created { .. } = study(&win, EditCommand::StudyAddCard { deck, front: front.to_string(), back: back.to_string() }) {
            if let Some(a) = win.borrow().app() {
                a.global::<crate::Eng>().set_new_front("".into());
                a.global::<crate::Eng>().set_new_back("".into());
            }
        }
    });
    on!(g, on_study_delete_card, win, |id| {
        study(&win, EditCommand::StudyDeleteCard { card: id.to_string() });
    });
    on!(g, on_study_import, win, | | study_import(&win));
    on!(g, on_study_export, win, | | {
        let deck = win.borrow().app().map(|a| a.global::<crate::Eng>().get_deck().to_string()).unwrap_or_default();
        if deck.is_empty() {
            win.borrow_mut().toast(&tr("desktop-engines-choisissez-abord-paquet"));
            return;
        }
        if let EditReply::File(f) = edit(&win, EditCommand::StudyExportCsv { deck }) {
            save_file(&win, &tr("desktop-engines-exporter-cartes"), f);
        }
    });
    on!(g, on_study_start, win, | | {
        let deck = win.borrow().app().map(|a| a.global::<crate::Eng>().get_deck().to_string()).unwrap_or_default();
        study(&win, EditCommand::StudyStart { deck });
    });
    on!(g, on_study_reveal, win, | | {
        study(&win, EditCommand::StudyReveal);
    });
    on!(g, on_study_rate, win, |r| {
        study(&win, EditCommand::StudyRate { rating: r.clamp(0, 3) as u8 });
    });
    on!(g, on_study_end, win, | | {
        study(&win, EditCommand::StudyEnd);
    });
    on!(g, on_library_export, win, | | library_export(&win));
    on!(g, on_library_restore, win, | | library_restore(&win));
}
