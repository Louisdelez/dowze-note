//! Icône de barre des menus dans une boucle winit 0.30 (celle de Slint 1.18), avec instance
//! unique, ouverture de fichiers / URL (macOS) et garde « rester éveillé » pendant
//! l'enregistrement.
//!
//! ```sh
//! cargo run --example tray                 # icône réelle ; « Quitter complètement » pour sortir
//! cargo run --example tray -- --self-test  # macOS : déclenche les menus sans souris, vérifie, sort
//! cargo run --example tray -- note.ntb     # (seconde instance) transmet l'argument à la première
//! ```
//!
//! `--self-test` (macOS) vérifie de bout en bout : élément du menu de l'icône → `muda` 0.21 →
//! `SysEvent::Tray` ; « Démarrer l'enregistrement » → `KeepAwake` visible dans
//! `pmset -g assertions` ; un menu `muda` 0.19 posé comme barre de menus (comme Slint)
//! continue de recevoir ses propres événements.

use std::time::{Duration, Instant};

use dowze_note_sys::instance::{self, Instance};
use dowze_note_sys::keep_awake::{KeepAwake, KeepAwakeOptions};
use dowze_note_sys::launch::{parse_args, LaunchSource};
use dowze_note_sys::tray::{Meeting, Tray, TrayAction, TrayConfig, TrayImage, TrayLabels, TrayState};
use dowze_note_sys::{AppIdentity, EventSink, SysEvent};
use winit::application::ApplicationHandler;
use winit::event::{StartCause, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::WindowId;

#[derive(Debug)]
enum UserEvent {
    Sys(SysEvent),
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    SlintMenu(String),
}

/// Icône 36×36 : anneau noir (image « modèle » macOS) ou pastille rouge (enregistrement).
fn icon(recording: bool) -> TrayImage {
    let n = 36u32;
    let mut rgba = vec![0u8; (n * n * 4) as usize];
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 - 17.5, y as f32 - 17.5);
            let d = (dx * dx + dy * dy).sqrt();
            let inside = if recording { d < 12.0 } else { (9.0..15.0).contains(&d) || d < 4.0 };
            if inside {
                let i = ((y * n + x) * 4) as usize;
                let c = if recording { [220, 40, 40, 255] } else { [0, 0, 0, 255] };
                rgba[i..i + 4].copy_from_slice(&c);
            }
        }
    }
    TrayImage::from_rgba(rgba, n, n).unwrap()
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64
}

struct App {
    identity: AppIdentity,
    sink: EventSink,
    tray: Option<Tray>,
    state: TrayState,
    keep_awake: Option<KeepAwake>,
    self_test: bool,
    log: Vec<String>,
    deadline: Instant,
    _instance: Option<instance::InstanceGuard>,
    #[cfg(target_os = "macos")]
    _slint_menu: Option<muda019::Menu>,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    step: usize,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    proxy: EventLoopProxy<UserEvent>,
}

impl App {
    fn init(&mut self) {
        let config = TrayConfig { icon: icon(false), icon_is_template: true, labels: TrayLabels::default() };
        let mut tray = Tray::new(&self.identity, config, self.sink.clone()).expect("icône");
        let t = now();
        self.state.meetings = vec![
            Meeting { id: "m1".into(), title: "Point hebdomadaire produit".into(), start_unix: t + 21 * 60, end_unix: t + 66 * 60, time_range: "10:00 – 10:45".into() },
            Meeting { id: "m2".into(), title: "Cours d'algèbre".into(), start_unix: t + 3 * 3600, end_unix: t + 4 * 3600, time_range: "13:00 – 14:00".into() },
        ];
        tray.update(&self.state).unwrap();
        println!("tray: créée, titre = {:?}", tray.title());
        self.tray = Some(tray);
        // Barre de menus façon Slint (muda 0.19, gestionnaire global posé), installée après
        // le lancement comme le fait Slint à la création de la fenêtre.
        #[cfg(target_os = "macos")]
        {
            let menu = muda019::Menu::new();
            let item = muda019::MenuItem::with_id("slint.item", "Élément Slint", true, None);
            let sub = muda019::Submenu::with_items("Fichier", true, &[&item]).unwrap();
            menu.append_items(&[&muda019::Submenu::new("App", true), &sub]).unwrap();
            menu.init_for_nsapp();
            let proxy = std::sync::Mutex::new(self.proxy.clone());
            muda019::MenuEvent::set_event_handler(Some(move |e: muda019::MenuEvent| {
                let _ = proxy.lock().unwrap().send_event(UserEvent::SlintMenu(e.id().0.clone()));
            }));
            self._slint_menu = Some(menu);
        }
    }

    #[cfg(target_os = "macos")]
    fn print_frame(&self) {
        let Some(tray) = &self.tray else { return };
        if let Some(item) = tray.native().ns_status_item() {
            let mtm = objc2_foundation::MainThreadMarker::new().unwrap();
            if let Some(button) = item.button(mtm) {
                if let Some(win) = button.window() {
                    let f = win.frame();
                    let screen_h = objc2_app_kit::NSScreen::mainScreen(mtm).map(|s| s.frame().size.height).unwrap_or(0.0);
                    println!(
                        "tray: NSStatusItem visible={} cadre=({:.0},{:.0} {:.0}×{:.0}) (haut-gauche y={:.0})",
                        item.isVisible(),
                        f.origin.x,
                        f.origin.y,
                        f.size.width,
                        f.size.height,
                        screen_h - f.origin.y - f.size.height
                    );
                }
            }
        }
    }

    fn set_recording(&mut self, on: bool) {
        self.state.recording = on;
        self.keep_awake = if on {
            Some(KeepAwake::acquire("Dowze Note (exemple)", "enregistrement en cours", KeepAwakeOptions::default()).expect("keep awake"))
        } else {
            None
        };
        if let Some(t) = &mut self.tray {
            t.update(&self.state).unwrap();
            t.set_icon(icon(on), !on).unwrap();
        }
    }

    #[cfg(target_os = "macos")]
    fn trigger_tray_item(&self, title: &str) -> bool {
        use objc2_app_kit::NSMenu;
        use tray_icon::menu::ContextMenu;
        let Some(tray) = &self.tray else { return false };
        // SAFETY: muda renvoie un NSMenu valide tant que le menu vit.
        let menu: &NSMenu = unsafe { &*(tray.native_menu().ns_menu() as *const NSMenu) };
        for i in 0..menu.numberOfItems() {
            if menu.itemAtIndex(i).is_some_and(|it| it.title().to_string() == title) {
                menu.performActionForItemAtIndex(i);
                return true;
            }
        }
        false
    }

    #[cfg(target_os = "macos")]
    fn trigger_slint_item(&self) -> bool {
        let mtm = objc2_foundation::MainThreadMarker::new().unwrap();
        let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
        let Some(main) = app.mainMenu() else { return false };
        for i in 0..main.numberOfItems() {
            let Some(sub) = main.itemAtIndex(i).and_then(|it| it.submenu()) else { continue };
            for j in 0..sub.numberOfItems() {
                if sub.itemAtIndex(j).is_some_and(|it| it.title().to_string() == "Élément Slint") {
                    sub.performActionForItemAtIndex(j);
                    return true;
                }
            }
        }
        false
    }

    #[cfg(target_os = "macos")]
    fn self_test_step(&mut self, el: &ActiveEventLoop) {
        let ok = match self.step {
            0 => self.trigger_tray_item("Nouvelle note"),
            1 => self.trigger_tray_item("Démarrer l'enregistrement"),
            2 => {
                let out = std::process::Command::new("pmset").args(["-g", "assertions"]).output().unwrap();
                let text = String::from_utf8_lossy(&out.stdout);
                let line = text.lines().find(|l| l.contains("Dowze Note (exemple)")).map(str::trim).map(str::to_string);
                println!("pmset: {}", line.as_deref().unwrap_or("ABSENT"));
                self.log.push(format!("pmset:{}", line.is_some()));
                self.trigger_tray_item("Arrêter l'enregistrement")
            }
            3 => self.trigger_slint_item(),
            4 => self.trigger_tray_item("Point hebdomadaire produit   10:00 – 10:45"),
            _ => {
                self.print_frame();
                let out = std::process::Command::new("pmset").args(["-g", "assertions"]).output().unwrap();
                let released = !String::from_utf8_lossy(&out.stdout).contains("Dowze Note (exemple)");
                self.log.push(format!("pmset-released:{released}"));
                let expected = [
                    "tray:NewNote",
                    "tray:StartRecording",
                    "pmset:true",
                    "tray:StopRecording",
                    "slint:slint.item",
                    "tray:OpenMeeting(\"m1\")",
                    "pmset-released:true",
                ];
                let pass = self.log == expected;
                println!("self-test: {:?}\nself-test: {}", self.log, if pass { "OK" } else { "ÉCHEC" });
                el.exit();
                if !pass {
                    std::process::exit(1);
                }
                return;
            }
        };
        if !ok {
            println!("self-test: étape {} introuvable", self.step);
        }
        self.step += 1;
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn new_events(&mut self, el: &ActiveEventLoop, cause: StartCause) {
        if cause == StartCause::Init {
            // tray-icon (macOS) : à créer une fois la boucle lancée.
            self.init();
        }
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(300)));
        if self.self_test {
            #[cfg(target_os = "macos")]
            if matches!(cause, StartCause::ResumeTimeReached { .. }) {
                self.self_test_step(el);
            }
        }
        if Instant::now() > self.deadline {
            println!("délai dépassé");
            el.exit();
        }
    }

    fn resumed(&mut self, _el: &ActiveEventLoop) {}

    fn window_event(&mut self, _el: &ActiveEventLoop, _id: WindowId, _e: WindowEvent) {}

    fn user_event(&mut self, el: &ActiveEventLoop, ev: UserEvent) {
        println!("événement: {ev:?}");
        match ev {
            UserEvent::SlintMenu(id) => self.log.push(format!("slint:{id}")),
            UserEvent::Sys(SysEvent::Tray(a)) => {
                self.log.push(format!("tray:{a:?}"));
                match a {
                    TrayAction::StartRecording => self.set_recording(true),
                    TrayAction::StopRecording => self.set_recording(false),
                    TrayAction::QuitCompletely => el.exit(),
                    _ => {}
                }
            }
            UserEvent::Sys(other) => self.log.push(format!("{other:?}")),
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let self_test = args.iter().any(|a| a == "--self-test");
    let identity = AppIdentity::dowze_note().with_app_id("ch.dowzenote.sys-example");

    // 1. Instance unique (avant toute fenêtre).
    let primary = match instance::acquire(&identity, &args).expect("instance") {
        Instance::Secondary => {
            println!("instance déjà active : arguments transmis, sortie");
            return;
        }
        Instance::Primary(p) => p,
    };

    // 2. Boucle winit (Slint : créée par le premier composant).
    let mut builder = EventLoop::<UserEvent>::with_user_event();
    #[cfg(target_os = "macos")]
    {
        use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
        builder.with_activation_policy(ActivationPolicy::Accessory); // icône seule, sans Dock
    }
    let event_loop = builder.build().unwrap();
    let proxy: EventLoopProxy<UserEvent> = event_loop.create_proxy();
    let sink = {
        let proxy = std::sync::Mutex::new(proxy.clone());
        EventSink::new(move |e| {
            let _ = proxy.lock().unwrap().send_event(UserEvent::Sys(e));
        })
    };
    let guard = primary.listen(sink.clone());
    let first = parse_args(&args, std::env::current_dir().ok().as_deref(), &identity.url_scheme, LaunchSource::CommandLine);
    println!("lancement: {first:?}");

    // 3. macOS : fichiers / URL ouverts par l'OS (délégué winit présent, boucle pas lancée).
    #[cfg(target_os = "macos")]
    dowze_note_sys::macos::install_open_handler(sink.clone(), &identity.url_scheme).expect("open handler");

    let mut app = App {
        identity,
        sink,
        tray: None,
        state: TrayState::default(),
        keep_awake: None,
        self_test,
        log: Vec::new(),
        deadline: Instant::now() + if self_test { Duration::from_secs(20) } else { Duration::from_secs(3600) },
        _instance: Some(guard),
        #[cfg(target_os = "macos")]
        _slint_menu: None,
        proxy: proxy.clone(),
        step: 0,
    };
    event_loop.run_app(&mut app).unwrap();
}
