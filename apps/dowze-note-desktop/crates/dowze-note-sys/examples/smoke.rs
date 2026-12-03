//! Essais réels des services, une commande à la fois.
//!
//! ```sh
//! smoke autostart status|on|off [--app-id ID]   # lancement à l'ouverture de session
//! smoke keep-awake SECS [--display]             # garde ; vérifier avec `pmset -g assertions`
//! smoke notify meeting|transcript|info [SECS]   # notification ; affiche les réponses reçues
//! smoke instance NOM SECS [ARGS…]               # instance unique : principale (écoute SECS s) ou seconde
//! smoke update FEED [stable|beta] [--apply]     # Velopack : vérifier, télécharger, (appliquer)
//! smoke version                                 # version Velopack installée
//! ```

use std::time::Duration;

use dowze_note_sys::autostart::Autostart;
use dowze_note_sys::instance::{self, Instance, InstanceConfig};
use dowze_note_sys::keep_awake::{KeepAwake, KeepAwakeOptions};
use dowze_note_sys::notify::{Notification, NotificationKind, Notifier, NotifierLabels};
use dowze_note_sys::update::{self, Channel, UpdateConfig, Updater};
use dowze_note_sys::{AppIdentity, EventSink};

struct Logger;
impl log::Log for Logger {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.level() <= log::Level::Info
    }
    fn log(&self, r: &log::Record) {
        if self.enabled(r.metadata()) {
            eprintln!("[{}] {}", r.level(), r.args());
        }
    }
    fn flush(&self) {}
}

fn usage() -> ! {
    eprintln!("usage : smoke autostart|keep-awake|notify|instance|update|version …");
    std::process::exit(2)
}

fn main() {
    // Toujours en premier (crochets Velopack ; sans effet hors installation).
    let startup = update::run_startup_hooks();
    let _ = log::set_logger(&Logger).map(|()| log::set_max_level(log::LevelFilter::Info));
    if startup != Default::default() {
        println!("velopack: {startup:?}");
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut identity = AppIdentity::dowze_note().with_app_id("ch.dowzenote.sys-smoke");
    if let Some(i) = args.iter().position(|a| a == "--app-id") {
        identity.app_id = args.get(i + 1).cloned().unwrap_or_else(|| usage());
    }
    match args.first().map(String::as_str) {
        Some("autostart") => {
            let a = Autostart::new(&identity);
            println!("autostart: moyen {:?}, exe {}", a.backend(), identity.exe.display());
            match args.get(1).map(String::as_str) {
                Some("status") | None => println!("autostart: {:?}", a.status()),
                Some("on") => println!("autostart: set(true) → {:?}", a.set(true)),
                Some("off") => println!("autostart: set(false) → {:?}", a.set(false)),
                _ => usage(),
            }
        }
        Some("keep-awake") => {
            let secs: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(5);
            let display = args.iter().any(|a| a == "--display");
            let guard = KeepAwake::acquire("Dowze Note smoke", "essai keep-awake", KeepAwakeOptions { display });
            println!("keep-awake: {guard:?} pendant {secs} s");
            std::thread::sleep(Duration::from_secs(secs));
            drop(guard);
            println!("keep-awake: relâché");
        }
        Some("notify") => {
            let (sink, rx) = EventSink::channel();
            let notifier = Notifier::new(&identity, NotifierLabels::default(), sink).expect("notifier");
            println!("notify: moyen {:?}", notifier.backend());
            if args.iter().any(|a| a == "--ask") {
                notifier.request_authorization(|ok| println!("notify: autorisation = {ok}"));
            }
            let kind = match args.get(1).map(String::as_str) {
                Some("meeting") | None => NotificationKind::MeetingReminder { meeting_id: "evt-42".into() },
                Some("transcript") => NotificationKind::TranscriptionDone { note_id: "note-1".into() },
                Some("info") => NotificationKind::Info,
                _ => usage(),
            };
            let n = Notification { kind, title: "Point produit commence".into(), body: "Enregistrer dans une nouvelle note".into() };
            println!("notify: show → {:?}", notifier.show(&n));
            let secs: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(3);
            // Les rappels Objective-C passent par la file principale : la faire tourner.
            let end = std::time::Instant::now() + Duration::from_secs(secs);
            while std::time::Instant::now() < end {
                #[cfg(target_os = "macos")]
                run_main_loop_briefly();
                #[cfg(not(target_os = "macos"))]
                std::thread::sleep(Duration::from_millis(100));
                while let Ok(e) = rx.try_recv() {
                    println!("notify: réponse {e:?}");
                }
            }
        }
        Some("instance") => {
            let name = args.get(1).cloned().unwrap_or_else(|| usage());
            let secs: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(5);
            let config = InstanceConfig { name, dir: std::env::temp_dir(), url_scheme: identity.url_scheme.clone() };
            match instance::acquire_with(&config, &args[3.min(args.len())..]).expect("instance") {
                Instance::Secondary => println!("instance: seconde, arguments transmis"),
                Instance::Primary(p) => {
                    let (sink, rx) = EventSink::channel();
                    let _guard = p.listen(sink);
                    println!("instance: principale, écoute {secs} s");
                    while let Ok(e) = rx.recv_timeout(Duration::from_secs(secs)) {
                        println!("instance: reçu {e:?}");
                    }
                }
            }
        }
        Some("update") => {
            let feed = args.get(1).cloned().unwrap_or_else(|| usage());
            let channel = args.get(2).and_then(|c| Channel::parse(c)).unwrap_or_default();
            let cfg = UpdateConfig { feed, channel, allow_downgrade: false };
            let (sink, rx) = EventSink::channel();
            let updater = match Updater::new(&cfg, sink) {
                Ok(u) => u,
                Err(status) => {
                    println!("update: {status:?}");
                    return;
                }
            };
            println!("update: installé {} ({}), canal {}, état {:?}", updater.current_version(), updater.app_id(), channel.velopack_name(), updater.status());
            let r = updater.run_cycle();
            let events: Vec<_> = rx.try_iter().collect();
            println!("update: cycle → {r:?}\nupdate: événements {events:?}");
            if args.iter().any(|a| a == "--apply") {
                println!("update: application et relance…");
                println!("update: {:?}", updater.restart_to_update(&["version".into()]));
            }
        }
        Some("version") => {
            let cfg = UpdateConfig { feed: ".".into(), channel: Channel::Stable, allow_downgrade: false };
            match Updater::new(&cfg, EventSink::noop()) {
                Ok(u) => println!("version: {}", u.current_version()),
                Err(s) => println!("version: {s:?}"),
            }
        }
        _ => usage(),
    }
}

#[cfg(target_os = "macos")]
fn run_main_loop_briefly() {
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRunLoopRunInMode(mode: *const std::ffi::c_void, seconds: f64, ret: u8) -> i32;
        static kCFRunLoopDefaultMode: *const std::ffi::c_void;
    }
    // SAFETY: fait tourner la boucle du fil principal 0,1 s.
    unsafe { CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.1, 0) };
}
