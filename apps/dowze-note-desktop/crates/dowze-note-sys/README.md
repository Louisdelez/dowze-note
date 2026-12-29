# dowze-note-sys — services système du bureau (phase 5)

**Français** | [English](README.en.md) | [简体中文](README.zh-CN.md)

Crate indépendante de Slint : la coquille `apps/dowze-note-desktop` la branche sur sa boucle
d'événements. Tout ce qui vient de l'OS arrive par **un seul canal** : `EventSink` → `SysEvent`.

| Module | macOS | Windows | Linux |
|---|---|---|---|
| `tray` — icône de barre des menus / zone de notification | `tray-icon` 0.26 (NSStatusItem) | `tray-icon` (Shell_NotifyIcon, GUID stable) | `ksni` (StatusNotifierItem, D-Bus, sans GTK) |
| `autostart` — ouverture de session | SMAppService (app empaquetée, 13+) puis LaunchAgent | clé `Run` de HKCU + `StartupApproved` | `~/.config/autostart/*.desktop` ; portail Background sous Flatpak |
| `keep_awake` — rester éveillé (garde RAII) | IOPMAssertion | SetThreadExecutionState sur un fil dédié | logind `Inhibit(sleep:idle)` + `org.freedesktop.ScreenSaver` |
| `notify` — notifications à boutons | UNUserNotificationCenter (app empaquetée), sinon `osascript` | toasts WinRT | `notify-rust` (D-Bus) |
| `update` — mises à jour | Velopack | Velopack | Velopack |
| `instance` — instance unique | verrou + socket Unix | verrou + tube nommé | verrou + socket Unix |
| `launch` — arguments, `dowze-note://note/<id>`, `.ntb` / `.pdf` | — | — | — |
| `macos` — fichiers / URL ouverts par le Finder | `application:openURLs:` ajouté au délégué winit | — | — |
| `windows` — schéma `dowze-note://` et `.ntb` dans HKCU | — | registre | — |

Licences des dépendances : MIT / Apache-2.0 / Zlib / 0BSD (`interprocess`) / Unlicense
(`ksni`, domaine public). Aucune dépendance GPL/LGPL.

## API

```rust
// Identité partagée (ch.dowzenote.desktop, « Dowze Note », schéma encre, exécutable stable, GUID du tray)
let identity = dowze_note_sys::AppIdentity::dowze_note();

// Destination des événements (appelée depuis n'importe quel fil)
let sink = dowze_note_sys::EventSink::new(|e: SysEvent| …);          // ou EventSink::channel()

enum SysEvent {
    Tray(TrayAction),                  // OpenApp, NewNote, StartRecording, StopRecording, NewWindow,
                                       // OpenMeeting(id), Settings, CheckForUpdates, RestartToUpdate,
                                       // Quit, QuitCompletely, IconActivated
    Notification(NotificationResponse),// { kind: MeetingReminder{meeting_id} | TranscriptionDone{note_id} | Info,
                                       //   action: Record | OpenNote | Default | Dismissed }
    Launch(LaunchRequest),             // { items: [Note{id,rest} | Url | File{path, kind: Ntb|Pdf|Other}],
                                       //   opened_at_login, source: CommandLine|SecondInstance|OsOpen }
    Update(UpdateStatus),              // NotInstalled | Disabled | Idle | Checking | UpToDate
                                       // | Downloading{percent} | Ready{version} | Failed(msg)
}

update::run_startup_hooks() -> StartupInfo                // EN PREMIER dans main
update::run_startup_hooks_with(on_installed, on_uninstall)// + crochets Windows (protocole, associations)
instance::acquire(&identity, &args) -> Instance::{Primary(p), Secondary}
p.listen(sink) -> InstanceGuard                            // à garder vivant
launch::parse_args(args, cwd, "dowze-note", LaunchSource::CommandLine) -> LaunchRequest
macos::install_open_handler(sink, "dowze-note")                 // après BackendSelector::select()
Tray::new(&identity, TrayConfig { icon, icon_is_template, labels }, sink)  // fil principal, boucle lancée
tray.update(&TrayState { recording, meetings: Vec<Meeting>, update: UpdateStatus, show_new_window })
tray.set_icon(img, template) / tray.set_visible(bool)
Autostart::new(&identity).status() / .set(bool) -> AutostartStatus
                                       // Enabled | Disabled | DisabledBySystem | RequiresApproval
autostart::open_system_settings()      // macOS RequiresApproval
KeepAwake::acquire(name, reason, KeepAwakeOptions { display }) -> KeepAwake   // drop = relâcher
Notifier::new(&identity, NotifierLabels::default(), sink)   // macOS : avant la boucle
notifier.request_authorization(|ok| …); notifier.show(&Notification { kind, title, body })
Updater::new(&UpdateConfig::from_env(feed_des_réglages, Channel::Stable)?, sink)
    .check_and_download() / .start_periodic(dur) / .status() / .restart_to_update(&args) / .apply_on_exit()
windows::register_url_scheme(&identity) / register_file_types / unregister   // Windows
```

Pure, testées partout : `tray::{build_menu, tray_title, tooltip}` (règles de la spec 46 §4.3 :
titre tronqué à 13 / 11 caractères, « dans 21 min », « 49 min restantes », « 1 h 5 »),
`launch::parse_url`, `autostart::{launch_agent_plist, autostart_desktop_entry,
windows_command_line, startup_approved_enabled}`, `notify::NotificationKey`,
`update::velopack_channel_for`.

## Câblage dans `main.rs` (pour la coquille)

```rust
use dowze_note_sys::{launch, update, instance, tray, notify, keep_awake, autostart, AppIdentity, EventSink, SysEvent};

fn main() -> Result<(), slint::PlatformError> {
    // 1. Velopack en tout premier (peut appliquer une mise à jour et relancer, ou sortir).
    let _startup = update::run_startup_hooks_with(
        |_v| { #[cfg(windows)] { let id = AppIdentity::dowze_note();
               let _ = dowze_note_sys::windows::register_url_scheme(&id);
               let _ = dowze_note_sys::windows::register_file_types(&id); } },
        |_v| { #[cfg(windows)] { let _ = dowze_note_sys::windows::unregister(&AppIdentity::dowze_note()); } },
    );
    let identity = AppIdentity::dowze_note();
    let args: Vec<String> = std::env::args().skip(1).collect();

    // 2. Instance unique : un second lancement transmet ses arguments puis sort.
    let primary = match instance::acquire(&identity, &args) {
        Ok(instance::Instance::Secondary) => return Ok(()),
        Ok(instance::Instance::Primary(p)) => Some(p),
        Err(e) => { eprintln!("instance unique indisponible : {e}"); None }
    };
    let first = launch::parse_args(&args, std::env::current_dir().ok().as_deref(),
                                   &identity.url_scheme, launch::LaunchSource::CommandLine);

    // 3. Slint (crée l'EventLoop winit et le délégué NSApp).
    slint::BackendSelector::new() /* …réglages actuels… */ .select()?;

    // 4. Un seul relais : tout SysEvent est rejoué sur le fil de l'UI.
    let sink = EventSink::new(|e| { let _ = slint::invoke_from_event_loop(move || app::on_sys_event(e)); });
    let _instance_guard = primary.map(|p| p.listen(sink.clone()));
    #[cfg(target_os = "macos")]
    let _ = dowze_note_sys::macos::install_open_handler(sink.clone(), &identity.url_scheme);
    let notifier = notify::Notifier::new(&identity, Default::default(), sink.clone()).ok();
    let updater = update::UpdateConfig::from_env(None /* flux des réglages */, update::Channel::Stable)
        .map(|cfg| update::Updater::new(&cfg, sink.clone()));
    if let Some(Ok(u)) = &updater { u.start_periodic(std::time::Duration::from_secs(4 * 3600)); }

    // 5. Icône : à créer une fois la boucle lancée (macOS) → première itération.
    let id2 = identity.clone();
    slint::Timer::single_shot(std::time::Duration::ZERO, move || {
        let cfg = tray::TrayConfig { icon: tray::TrayImage::from_png(include_bytes!("../assets/tray.png")).unwrap(),
                                     icon_is_template: cfg!(target_os = "macos"), labels: Default::default() };
        app::set_tray(tray::Tray::new(&id2, cfg, sink.clone()).ok());   // thread_local ; tray.update(&state) toutes les 30 s
    });

    // 6. Ouvrir ce que demandait la ligne de commande ; sans fenêtre si lancé à l'ouverture de session.
    if !first.opened_at_login { window::open_window(None, &opts)?; }
    app::handle_launch(first);
    slint::run_event_loop_until_quit()?;   // continue sans fenêtre tant que l'icône vit
    Ok(())
}
// on_sys_event : Tray(StartRecording) → nouvelle note + enregistrement + KeepAwake::acquire (si
// préférence) ; StopRecording → drop de la garde ; Launch(r) → ouvrir notes/fichiers ou ramener la
// fenêtre ; Notification{Record} → note de la réunion + enregistrement ; Update(s) → tray.update ;
// Quit → fermer les fenêtres (l'icône reste) ; QuitCompletely → slint::quit_event_loop().
// Réglages : Autostart::new(&identity).set(on) ; icône coupée ⇒ set(false) (spec 41).
```

## Intégration avec la boucle Slint / winit

* **Un seul fil d'UI.** Les événements naissent sur d'autres fils (fil D-Bus de `ksni`,
  fil d'écoute de l'instance unique, rappels Objective-C, fil de mise à jour, gestionnaires
  globaux de `muda` / `tray-icon`). L'`EventSink` de l'app les relaie par
  `slint::invoke_from_event_loop`, qui réveille la boucle winit (`EventLoopProxy`) : ni
  scrutation ni minuterie.
* **Création de l'icône.** macOS : sur le fil principal, NSApp **en marche** (sinon problèmes
  avec les apps en plein écran, d'après `tray-icon`) → `slint::Timer::single_shot(0)` ou
  `invoke_from_event_loop` posés avant `run_event_loop_until_quit`. Windows : la fenêtre
  cachée de `tray-icon` vit dans la file de messages du fil principal, celle de winit.
  Linux : `ksni` a son propre fil D-Bus.
* **Barre de menus Slint.** Slint 1.18 (`MenuBar`) utilise `muda` **0.19** et pose
  `MenuEvent::set_event_handler` (un `OnceCell`, posable une seule fois). `dowze-note-sys` utilise
  `muda` **0.21** (via `tray-icon` 0.26) : deux crates distinctes, deux gestionnaires
  distincts, et des classes Objective-C sans collision (`muda` 0.21 laisse objc2 générer leurs
  noms). Vérifié par `examples/tray.rs --self-test` (les deux menus reçoivent chacun leurs
  événements). **Si `tray-icon` et Slint finissent par partager la même version de `muda`**,
  le premier gestionnaire posé recevra tout : il faudra relayer les ids `dowzeNote.tray.*` (voir
  `TrayAction::from_menu_id`) depuis celui de Slint, ou l'inverse. À surveiller lors des
  montées de version (`cargo tree -i muda`).
* **Quitter sans fenêtre.** `slint::run_event_loop_until_quit()` (déjà utilisé) continue
  après la dernière fenêtre ; « Quitter complètement » appelle `slint::quit_event_loop()`.
  macOS : passer en `NSApplicationActivationPolicyAccessory` pour sortir du Dock quand seules
  restent l'icône (spec REA §4) — non fourni ici.
* **Fichiers et URL sous macOS.** Ils n'arrivent pas par `argv` mais par Apple Event au délégué
  de NSApp, celui de winit (`WinitApplicationDelegate`, qui n'implémente pas
  `application:openURLs:`). `install_open_handler` ajoute la méthode à sa classe ; l'appeler
  **après** `BackendSelector::select()` (le délégué existe) et **avant** la boucle (le document
  qui a lancé l'app arrive juste après `applicationDidFinishLaunching`). Vérifié avec
  `open -a TrayTest.app cours.ntb` et `open -a TrayTest.app dowze-note://note/<uuid>/page/2`.
* **Notifications.** Le délégué de `UNUserNotificationCenter` doit exister avant la boucle
  pour recevoir le clic qui a relancé l'app : créer le `Notifier` tôt.
* **Ordre conseillé** : Velopack → instance unique → Slint → `install_open_handler`, `Notifier`,
  `Updater` → (boucle) icône.

## Schéma `dowze-note://` et types de fichiers, par OS

| OS | Déclaration | Réception |
|---|---|---|
| macOS | `Info.plist` : `CFBundleURLTypes` (`dowze-note`), `CFBundleDocumentTypes` (.ntb, PDF), `UTExportedTypeDeclarations` (`ch.dowzenote.ntb`). `bundle-macos.sh` déclare les documents ; `packaging/macos/package.sh` ajoute le schéma et l'UTI. LaunchServices les enregistre quand l'app est copiée dans /Applications. | Apple Events → `macos::install_open_handler` → `SysEvent::Launch(OsOpen)` |
| Windows (Velopack) | `HKCU\Software\Classes\dowze-note` (`URL Protocol`, `shell\open\command` = `"dowze-note.exe" "%1"`), `.ntb` → ProgID `DowzeNote.ntb`, PDF dans « Ouvrir avec » : `windows::register_url_scheme` / `register_file_types` depuis le crochet d'installation (et à chaque démarrage pour suivre un déplacement), `unregister` à la désinstallation. | `argv` ; si Dowze Note tourne déjà, l'instance unique transmet → `SysEvent::Launch(SecondInstance)` |
| Windows (MSIX) | `AppxManifest.xml` : `windows.protocol`, `windows.fileTypeAssociation` ; ne pas écrire dans HKCU. | idem |
| Linux | `.desktop` : `MimeType=application/x-dowze-note-note;application/pdf;x-scheme-handler/dowze-note;`, `Exec=dowze-note %U` ; MIME `*.ntb` dans `share/mime/packages`. `.deb` : `update-desktop-database` / `update-mime-database` ; AppImage : intégration par l'utilisateur (appimaged, Gear Lever) ; Flatpak : automatique. | `argv` puis instance unique |

## Lancement à l'ouverture de session

macOS : SMAppService exige une app empaquetée **signée** (sinon `register` échoue et on écrit
le LaunchAgent). Avec SMAppService, l'utilisateur peut devoir approuver dans Réglages ▸
Général ▸ Ouverture (`RequiresApproval` → `autostart::open_system_settings()`), et aucun argument
n'est transmis : `opened_at_login` reste faux (détection par `keyAELaunchedAsLogInItem` non
faite). Windows : `StartupApproved\Run` désactivé dans le Gestionnaire des tâches →
`DisabledBySystem`, respecté. MSIX : la clé `Run` ne s'applique pas, il faut l'API
`StartupTask` (non câblée ; la tâche est déclarée dans le manifeste).

## Mises à jour (Velopack)

Flux configurable (`DOWZE_NOTE_UPDATE_FEED` ou réglages de l'app ; URL `https://…` ou dossier
local), canaux `stable` → `osx|win|linux`, `beta` → `osx-beta|win-beta|linux-beta`.
Hors installation Velopack (dev, .deb, Flatpak, MSIX) : `UpdateStatus::NotInstalled`,
l'élément de menu disparaît. Une mise à jour téléchargée s'applique au **lancement suivant**
(`run_startup_hooks`), à la fermeture (`apply_on_exit`) ou tout de suite
(`restart_to_update`, « Redémarrer pour mettre à jour »). Avant de redémarrer : arrêter
l'enregistrement (spec 46 §4.5).

Essai local (macOS, fait) :

```sh
dotnet tool install vpk --tool-path …   # vpk 1.2.161 = crate velopack 1.2.161
vpk pack -u DowzeNoteSmoke -v 1.0.0 -p pack -e smoke -o feed --bundleId ch.dowzenote.sys-smoke
# garder feed/DowzeNoteSmoke-osx-Portable.zip (1.0.0), puis
vpk pack -u DowzeNoteSmoke -v 1.0.1 -p pack -e smoke -o feed …
vpk pack -u DowzeNoteSmoke -v 1.1.0-beta.1 … --channel osx-beta
"Dowze Note Smoke.app/Contents/MacOS/smoke" update "$PWD/feed" stable --apply   # 1.0.0 → 1.0.1, relance
```

## Essais

```sh
export CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-sys
cargo test                                         # 22 tests unitaires + 1 d'intégration (instance unique)
cargo run --example tray -- --self-test            # macOS : menus, keep-awake (pmset), muda 0.19 + 0.21
cargo run --example smoke -- autostart status
cargo run --example smoke -- keep-awake 5 --display   # pmset -g assertions
cargo run --example smoke -- notify meeting 10 [--ask]
cargo run --example smoke -- instance nom 10 &  cargo run --example smoke -- instance nom 1 doc.pdf
scripts/cross-check.sh                             # clippy -D warnings macOS + Windows + Linux
```

`scripts/cross-check.sh` passe à `ring` (TLS de `ureq`, tiré par `velopack`) un compilateur et
un archiveur factices qui produisent des fichiers vides : suffisant pour `check` / `clippy`,
jamais pour produire un binaire.
