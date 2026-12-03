//! État partagé de l'application (thread principal seulement).
//!
//! Une seule bibliothèque (`nb_app::api::AppCore` sur SQLite) pour toutes les scènes ; chaque
//! éditeur ouvert est un panneau (`handle`) de cet `AppCore`. Les rappels de `nb-app`
//! (`AppListener`, `Send + Sync`) sont mis en file puis distribués aux observateurs UIKit
//! **après** que l'emprunt de l'état est relâché : un `reloadData` qui rappelle aussitôt la
//! source de données ne peut donc pas provoquer de double emprunt.

use dowze_note_ios_core::l10n::tk;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use dowze_note_ios_core::scenes::NoteWindows;
use dowze_note_ios_core::settings::IosPrefs;
use nb_app::audio::{AudioNotice, AudioRecord};
use nb_app::api::{AppCore, AppListener, Command, EditorRecord, LibraryRecord, Reply};

/// Changement à afficher.
#[derive(Clone, Debug)]
pub enum Change {
    Library(LibraryRecord),
    Editor(EditorRecord),
    /// Préférences iOS modifiées (réglages).
    Prefs,
    /// Vue audio d'un éditeur (à chaque tick pendant une capture ou une lecture).
    Audio { handle: u64, rec: AudioRecord },
    /// Toast audio (clé de la spec + texte français).
    Notice(AudioNotice),
    /// Mode concentration ou présentation changé.
    Ui,
    /// Learn et chat (vue à relire par `AppCore::learn_record`).
    Learn,
    /// Calendrier (vue relue par `CalendarController::view`).
    Calendar,
    /// Abonnement et droits.
    Billing,
    /// Message bref (avis du calendrier, de l'IA, de l'abonnement).
    Toast(String),
    /// Transcriptions de la note du panneau `handle` changées ; `caption` : sous-titre en direct.
    Transcript { handle: u64, caption: Option<String> },
    /// Compte : connexion, déconnexion, profil de confidentialité, accord pour l'IA.
    Account,
}

#[derive(Default)]
struct Queue(Mutex<Vec<Change>>);

impl AppListener for Queue {
    fn library_changed(&self, view: LibraryRecord) {
        if let Ok(mut q) = self.0.lock() {
            q.push(Change::Library(view));
        }
    }
    fn editor_changed(&self, view: EditorRecord) {
        if let Ok(mut q) = self.0.lock() {
            q.push(Change::Editor(view));
        }
    }
}

/// État de l'application.
pub struct App {
    pub core: AppCore,
    pub prefs: IosPrefs,
    /// Note affichée par chaque fenêtre (une fenêtre par note sur iPad).
    pub windows: NoteWindows,
    /// Panneau présenté sur l'écran externe.
    pub presenting: Option<u64>,
    /// Largeur (pt) de la vue du présentateur (échelle du rendu externe).
    pub presenter_width: f64,
    pub stickers: nb_app::stickers::StickerBook,
    /// Compteur de l'horloge (tâches moins fréquentes).
    pub ticks: u64,
    pub pdf: nb_app::pdf::PdfService,
    pub text: Rc<nb_app::text::TextService>,
    queue: Arc<Queue>,
}

type Observer = Rc<dyn Fn(&Change)>;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static OBSERVERS: RefCell<Vec<(u64, Observer)>> = const { RefCell::new(Vec::new()) };
    static NEXT: std::cell::Cell<u64> = const { std::cell::Cell::new(1) };
}

/// Ouvre la bibliothèque (`db` : chemin SQLite ; `None` : en mémoire).
pub fn init(db: Option<&str>, prefs: IosPrefs) -> Result<(), String> {
    let mut core = match db {
        Some(p) => AppCore::with_database(p)?,
        None => AppCore::in_memory()?,
    };
    let queue = Arc::new(Queue::default());
    core.set_listener(queue.clone());
    // Un seul service audio pour l'app (`nb-audio`, capture cpal sur Core Audio), comme le bureau ;
    // les flux interrompus (app tuée pendant une capture) sont récupérés ici.
    match nb_app::audio::AudioController::native(&crate::files::audio_dir()) {
        Ok(a) => core.enable_audio(a),
        Err(e) => log::warn!("dowze-note: audio indisponible : {e}"),
    }
    // Synchronisation : transport WebSocket natif ; inactive tant qu'aucune adresse n'est réglée.
    core.set_sync_transport(Box::new(nb_app::sync::ws::WsTransport::default()));
    let stickers = nb_app::stickers::StickerBook::load(&core.lib.store);
    let app = App { core, prefs, windows: NoteWindows::default(), presenting: None, presenter_width: 1.0, stickers, ticks: 0, pdf: nb_app::pdf::PdfService::new(), text: Rc::new(nb_app::text::TextService::new()), queue };
    APP.with(|a| *a.borrow_mut() = Some(app));
    Ok(())
}

/// Accès à l'état. `None` si l'état n'est pas prêt ou déjà emprunté (rappel réentrant) : dans
/// ce cas l'appelant renonce et l'erreur est journalisée.
pub fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| match a.try_borrow_mut() {
        Ok(mut g) => g.as_mut().map(f),
        Err(_) => {
            log::error!("dowze-note: état déjà emprunté (appel réentrant ignoré)");
            None
        }
    })
}

/// Commande `nb-app` puis distribution des changements.
pub fn dispatch(cmd: Command) -> Reply {
    let r = with(|a| a.core.dispatch(cmd)).unwrap_or(Reply::Error { message: tk("ios-common-application-non-prete").into() });
    flush();
    r
}

/// Distribue les changements en file.
pub fn flush() {
    let changes = with(|a| std::mem::take(&mut *a.queue.0.lock().unwrap_or_else(|e| e.into_inner()))).unwrap_or_default();
    for c in changes {
        broadcast(&c);
    }
}

/// Prévient tous les observateurs.
pub fn broadcast(c: &Change) {
    let obs: Vec<Observer> = OBSERVERS.with(|o| o.borrow().iter().map(|(_, f)| f.clone()).collect());
    for f in obs {
        f(c);
    }
}

/// Vue de l'éditeur recalculée et diffusée (après des appels directs à `EditorController`).
pub fn notify_editor(handle: u64) {
    if let Some(Some(rec)) = with(|a| a.core.editor(handle)) {
        broadcast(&Change::Editor(rec));
    }
}

/// Vue de la bibliothèque recalculée et diffusée.
pub fn notify_library() {
    if let Some(rec) = with(|a| a.core.library()) {
        broadcast(&Change::Library(rec));
    }
}

/// Enregistre un observateur ; renvoie un jeton pour [`unobserve`].
pub fn observe(f: impl Fn(&Change) + 'static) -> u64 {
    let id = NEXT.with(|n| {
        let v = n.get();
        n.set(v + 1);
        v
    });
    OBSERVERS.with(|o| o.borrow_mut().push((id, Rc::new(f))));
    id
}

pub fn unobserve(token: u64) {
    OBSERVERS.with(|o| o.borrow_mut().retain(|(i, _)| *i != token));
}

/// Préférences iOS modifiées : enregistrement et diffusion.
pub fn update_prefs(f: impl FnOnce(&mut IosPrefs)) {
    let json = with(|a| {
        f(&mut a.prefs);
        a.prefs.to_json()
    });
    if let Some(j) = json {
        super::defaults::save_prefs(&j);
        broadcast(&Change::Prefs);
    }
}

/// Préférences iOS courantes.
pub fn prefs() -> IosPrefs {
    with(|a| a.prefs.clone()).unwrap_or_default()
}

/// Écrit les journaux de toutes les notes ouvertes (passage en arrière-plan, fin).
pub fn persist_all() {
    with(|a| {
        let store = &a.core.lib.store;
        for e in a.core.editors.values_mut() {
            e.flush(store);
        }
        a.core.lib.save_prefs();
    });
}

/// Commande d'édition sur un éditeur (`Command::Edit`).
pub fn edit(handle: u64, cmd: nb_app::commands::EditCommand) -> Reply {
    dispatch(Command::Edit { handle, cmd })
}

/// Commande audio (`Command::Audio`).
pub fn audio(handle: Option<u64>, cmd: nb_app::audio::AudioCommand) -> Reply {
    let r = dispatch(Command::Audio { handle, cmd });
    broadcast_audio();
    r
}

/// Vues audio de tous les éditeurs ouverts et toasts en attente.
pub fn broadcast_audio() {
    let (recs, notices) = with(|a| {
        let handles: Vec<u64> = a.core.editors.keys().copied().collect();
        let recs: Vec<(u64, AudioRecord)> = handles.into_iter().map(|h| (h, a.core.audio_record(Some(h)))).collect();
        (recs, a.core.take_audio_notices())
    })
    .unwrap_or_default();
    for (handle, rec) in recs {
        broadcast(&Change::Audio { handle, rec });
    }
    for n in notices {
        broadcast(&Change::Notice(n));
    }
}

thread_local! {
    static CLOCK: RefCell<Option<(objc2::rc::Retained<objc2_foundation::NSTimer>, u32)>> = const { RefCell::new(None) };
}

/// Horloge de l'app (`Command::Tick`) : synchronisation, recherche au repos, audio. 4 fois par
/// seconde au repos, ~60 fois pendant une capture ou une lecture
/// (`dowze_note_ios_core::audio_session::tick_interval_ms`).
pub fn start_clock() {
    schedule_clock(250);
}

fn schedule_clock(ms: u32) {
    if CLOCK.with(|c| c.borrow().as_ref().is_some_and(|(_, m)| *m == ms)) {
        return;
    }
    let block = block2::RcBlock::new(|_t: std::ptr::NonNull<objc2_foundation::NSTimer>| tick());
    // SAFETY : minuterie sur la boucle principale ; le bloc est copié par Foundation.
    let timer = unsafe { objc2_foundation::NSTimer::scheduledTimerWithTimeInterval_repeats_block(ms as f64 / 1000.0, true, &block) };
    CLOCK.with(|c| {
        if let Some((old, _)) = c.borrow_mut().replace((timer, ms)) {
            old.invalidate();
        }
    });
}

/// Un pas d'horloge.
pub fn tick() {
    dispatch(Command::Tick { now_ms: nb_app::now_ms() });
    broadcast_audio();
    crate::services::tick();
    let fast = with(|a| {
        let hs: Vec<u64> = a.core.editors.keys().copied().collect();
        hs.into_iter().map(|h| dowze_note_ios_core::audio_session::tick_interval_ms(&a.core.audio_record(Some(h)))).min().unwrap_or(250)
    })
    .unwrap_or(250);
    schedule_clock(fast);
}

/// Bascule le mode concentration.
pub fn toggle_focus() -> bool {
    let on = with(|a| {
        a.core.ui.toggle_focus_mode();
        a.core.ui.focus_mode
    })
    .unwrap_or(false);
    broadcast(&Change::Ui);
    on
}

/// Présentation sur l'écran externe : `Some(handle)` démarre, `None` arrête.
pub fn set_presenting(handle: Option<u64>) {
    with(|a| {
        a.presenting = handle;
        a.core.ui.set_presenting(handle.map(|_| nb_app::ui_state::PresentMode::Left));
    });
    broadcast(&Change::Ui);
}
