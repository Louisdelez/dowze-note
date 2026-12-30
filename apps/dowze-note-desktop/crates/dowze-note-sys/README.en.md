# dowze-note-sys — desktop system services (phase 5)

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Slint-independent crate: the `apps/dowze-note-desktop` shell wires it into its event loop. Everything
coming from the OS arrives through **a single channel**: `EventSink` → `SysEvent`.

| Module | macOS | Windows | Linux |
|---|---|---|---|
| `tray` — menu bar icon / notification area | `tray-icon` 0.26 (NSStatusItem) | `tray-icon` (Shell_NotifyIcon, stable GUID) | `ksni` (StatusNotifierItem, D-Bus, no GTK) |
| `autostart` — launch at login | SMAppService (packaged app, 13+) then LaunchAgent | HKCU `Run` key + `StartupApproved` | `~/.config/autostart/*.desktop`; Background portal under Flatpak |
| `keep_awake` — stay awake (RAII guard) | IOPMAssertion | SetThreadExecutionState on a dedicated thread | logind `Inhibit(sleep:idle)` + `org.freedesktop.ScreenSaver` |
| `notify` — notifications with buttons | UNUserNotificationCenter (packaged app), otherwise `osascript` | WinRT toasts | `notify-rust` (D-Bus) |
| `update` — updates | Velopack | Velopack | Velopack |
| `instance` — single instance | lock + Unix socket | lock + named pipe | lock + Unix socket |
| `launch` — arguments, `dowze-note://note/<id>`, `.ntb` / `.pdf` | — | — | — |
| `macos` — files / URLs opened by Finder | `application:openURLs:` added to the winit delegate | — | — |
| `windows` — `dowze-note://` scheme and `.ntb` in HKCU | — | registry | — |

Dependency licenses: MIT / Apache-2.0 / Zlib / 0BSD (`interprocess`) / Unlicense
(`ksni`, public domain). No GPL/LGPL dependencies.

## API

```rust
// Shared identity (ch.dowzenote.desktop, "Dowze Note", ink scheme, stable executable, tray GUID)
let identity = dowze_note_sys::AppIdentity::dowze_note();

// Event destination (called from any thread)
let sink = dowze_note_sys::EventSink::new(|e: SysEvent| …);          // or EventSink::channel()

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

update::run_startup_hooks() -> StartupInfo                // FIRST in main
update::run_startup_hooks_with(on_installed, on_uninstall)// + Windows hooks (protocol, associations)
instance::acquire(&identity, &args) -> Instance::{Primary(p), Secondary}
p.listen(sink) -> InstanceGuard                            // keep alive
launch::parse_args(args, cwd, "dowze-note", LaunchSource::CommandLine) -> LaunchRequest
macos::install_open_handler(sink, "dowze-note")                 // after BackendSelector::select()
Tray::new(&identity, TrayConfig { icon, icon_is_template, labels }, sink)  // main thread, loop running
tray.update(&TrayState { recording, meetings: Vec<Meeting>, update: UpdateStatus, show_new_window })
tray.set_icon(img, template) / tray.set_visible(bool)
Autostart::new(&identity).status() / .set(bool) -> AutostartStatus
                                       // Enabled | Disabled | DisabledBySystem | RequiresApproval
autostart::open_system_settings()      // macOS RequiresApproval
KeepAwake::acquire(name, reason, KeepAwakeOptions { display }) -> KeepAwake   // drop = release
Notifier::new(&identity, NotifierLabels::default(), sink)   // macOS: before the loop
notifier.request_authorization(|ok| …); notifier.show(&Notification { kind, title, body })
Updater::new(&UpdateConfig::from_env(feed_des_réglages, Channel::Stable)?, sink)
    .check_and_download() / .start_periodic(dur) / .status() / .restart_to_update(&args) / .apply_on_exit()
windows::register_url_scheme(&identity) / register_file_types / unregister   // Windows
```

Pure and tested everywhere: `tray::{build_menu, tray_title, tooltip}` (rules from spec 46 §4.3:
title truncated to 13 / 11 characters, "in 21 min", "49 min remaining", "1 h 5"),
`launch::parse_url`, `autostart::{launch_agent_plist, autostart_desktop_entry,
windows_command_line, startup_approved_enabled}`, `notify::NotificationKey`,
`update::velopack_channel_for`.

## Wiring in `main.rs` (for the shell)

```rust
use dowze_note_sys::{launch, update, instance, tray, notify, keep_awake, autostart, AppIdentity, EventSink, SysEvent};

fn main() -> Result<(), slint::PlatformError> {
    // 1. Velopack first of all (may apply an update and restart, or exit).
    let _startup = update::run_startup_hooks_with(
        |_v| { #[cfg(windows)] { let id = AppIdentity::dowze_note();
               let _ = dowze_note_sys::windows::register_url_scheme(&id);
               let _ = dowze_note_sys::windows::register_file_types(&id); } },
        |_v| { #[cfg(windows)] { let _ = dowze_note_sys::windows::unregister(&AppIdentity::dowze_note()); } },
    );
    let identity = AppIdentity::dowze_note();
    let args: Vec<String> = std::env::args().skip(1).collect();

    // 2. Single instance: a second launch forwards its arguments then exits.
    let primary = match instance::acquire(&identity, &args) {
        Ok(instance::Instance::Secondary) => return Ok(()),
        Ok(instance::Instance::Primary(p)) => Some(p),
        Err(e) => { eprintln!("instance unique indisponible : {e}"); None }
    };
    let first = launch::parse_args(&args, std::env::current_dir().ok().as_deref(),
                                   &identity.url_scheme, launch::LaunchSource::CommandLine);

    // 3. Slint (creates the winit EventLoop and the NSApp delegate).
    slint::BackendSelector::new() /* …current settings… */ .select()?;

    // 4. A single relay: every SysEvent is replayed on the UI thread.
    let sink = EventSink::new(|e| { let _ = slint::invoke_from_event_loop(move || app::on_sys_event(e)); });
    let _instance_guard = primary.map(|p| p.listen(sink.clone()));
    #[cfg(target_os = "macos")]
    let _ = dowze_note_sys::macos::install_open_handler(sink.clone(), &identity.url_scheme);
    let notifier = notify::Notifier::new(&identity, Default::default(), sink.clone()).ok();
    let updater = update::UpdateConfig::from_env(None /* settings feed */, update::Channel::Stable)
        .map(|cfg| update::Updater::new(&cfg, sink.clone()));
    if let Some(Ok(u)) = &updater { u.start_periodic(std::time::Duration::from_secs(4 * 3600)); }

    // 5. Icon: create once the loop is running (macOS) → first iteration.
    let id2 = identity.clone();
    slint::Timer::single_shot(std::time::Duration::ZERO, move || {
        let cfg = tray::TrayConfig { icon: tray::TrayImage::from_png(include_bytes!("../assets/tray.png")).unwrap(),
                                     icon_is_template: cfg!(target_os = "macos"), labels: Default::default() };
        app::set_tray(tray::Tray::new(&id2, cfg, sink.clone()).ok());   // thread_local; tray.update(&state) every 30 s
    });

    // 6. Open what the command line requested; without a window if launched at login.
    if !first.opened_at_login { window::open_window(None, &opts)?; }
    app::handle_launch(first);
    slint::run_event_loop_until_quit()?;   // continues without a window as long as the icon lives
    Ok(())
}
// on_sys_event: Tray(StartRecording) → new note + recording + KeepAwake::acquire (if
// preferred); StopRecording → drop the guard; Launch(r) → open notes/files or bring back the
// window; Notification{Record} → meeting note + recording; Update(s) → tray.update;
// Quit → close the windows (the icon remains); QuitCompletely → slint::quit_event_loop().
// Settings: Autostart::new(&identity).set(on); icon disabled ⇒ set(false) (spec 41).
```

## Integration with the Slint / winit loop

* **A single UI thread.** Events originate on other threads (`ksni`'s D-Bus thread, the
  single-instance listener thread, Objective-C callbacks, the update thread, `muda` / `tray-icon`
  global handlers). The app's `EventSink` relays them via
  `slint::invoke_from_event_loop`, which wakes the winit loop (`EventLoopProxy`): no
  polling or timer.
* **Icon creation.** macOS: on the main thread, with NSApp **running** (otherwise problems
  with full-screen apps, according to `tray-icon`) → `slint::Timer::single_shot(0)` or
  `invoke_from_event_loop` scheduled before `run_event_loop_until_quit`. Windows:
  `tray-icon`'s hidden window lives in the main thread's message queue, the one of winit.
  Linux: `ksni` has its own D-Bus thread.
* **Slint menu bar.** Slint 1.18 (`MenuBar`) uses `muda` **0.19** and sets
  `MenuEvent::set_event_handler` (a `OnceCell`, settable only once). `dowze-note-sys` uses
  `muda` **0.21** (via `tray-icon` 0.26): two distinct crates, two distinct handlers,
  and Objective-C classes without collisions (`muda` 0.21 lets objc2 generate their
  names). Verified by `examples/tray.rs --self-test` (both menus each receive their
  events). **If `tray-icon` and Slint end up sharing the same version of `muda`**,
  the first handler set will receive everything: the `dowzeNote.tray.*` ids will need to be relayed
  (see `TrayAction::from_menu_id`) from Slint's handler, or vice versa. To watch during
  version upgrades (`cargo tree -i muda`).
* **Quitting without a window.** `slint::run_event_loop_until_quit()` (already used) continues
  after the last window; "Quit completely" calls `slint::quit_event_loop()`.
  macOS: switch to `NSApplicationActivationPolicyAccessory` to leave the Dock when only
  the icon remains (spec REA §4) — not provided here.
* **Files and URLs on macOS.** They do not arrive through `argv` but through an Apple Event to
  NSApp's delegate, winit's (`WinitApplicationDelegate`, which does not implement
  `application:openURLs:`). `install_open_handler` adds the method to its class; call it
  **after** `BackendSelector::select()` (the delegate exists) and **before** the loop (the
  document that launched the app arrives right after `applicationDidFinishLaunching`). Verified with
  `open -a TrayTest.app cours.ntb` and `open -a TrayTest.app dowze-note://note/<uuid>/page/2`.
* **Notifications.** The `UNUserNotificationCenter` delegate must exist before the loop to
  receive the click that relaunched the app: create the `Notifier` early.
* **Recommended order**: Velopack → single instance → Slint → `install_open_handler`, `Notifier`,
  `Updater` → (loop) icon.

## `dowze-note://` scheme and file types, by OS

| OS | Declaration | Reception |
|---|---|---|
| macOS | `Info.plist`: `CFBundleURLTypes` (`dowze-note`), `CFBundleDocumentTypes` (.ntb, PDF), `UTExportedTypeDeclarations` (`ch.dowzenote.ntb`). `bundle-macos.sh` declares the documents; `packaging/macos/package.sh` adds the scheme and the UTI. LaunchServices registers them when the app is copied to /Applications. | Apple Events → `macos::install_open_handler` → `SysEvent::Launch(OsOpen)` |
| Windows (Velopack) | `HKCU\Software\Classes\dowze-note` (`URL Protocol`, `shell\open\command` = `"dowze-note.exe" "%1"`), `.ntb` → ProgID `DowzeNote.ntb`, PDF in "Open with": `windows::register_url_scheme` / `register_file_types` from the install hook (and on every startup to follow a move), `unregister` at uninstall. | `argv`; if Dowze Note is already running, the single instance forwards → `SysEvent::Launch(SecondInstance)` |
| Windows (MSIX) | `AppxManifest.xml`: `windows.protocol`, `windows.fileTypeAssociation`; do not write to HKCU. | same |
| Linux | `.desktop`: `MimeType=application/x-dowze-note-note;application/pdf;x-scheme-handler/dowze-note;`, `Exec=dowze-note %U`; MIME `*.ntb` in `share/mime/packages`. `.deb`: `update-desktop-database` / `update-mime-database`; AppImage: integration by the user (appimaged, Gear Lever); Flatpak: automatic. | `argv` then single instance |

## Launch at login

macOS: SMAppService requires a **signed** packaged app (otherwise `register` fails and the
LaunchAgent is written). With SMAppService, the user may have to approve in System Settings ▸
General ▸ Login Items (`RequiresApproval` → `autostart::open_system_settings()`), and no argument
is passed: `opened_at_login` remains false (detection via `keyAELaunchedAsLogInItem` not
done). Windows: `StartupApproved\Run` disabled in Task Manager →
`DisabledBySystem`, respected. MSIX: the `Run` key does not apply; the `StartupTask` API is
needed (not wired; the task is declared in the manifest).

## Updates (Velopack)

Configurable feed (`DOWZE_NOTE_UPDATE_FEED` or app settings; URL `https://…` or local folder),
channels `stable` → `osx|win|linux`, `beta` → `osx-beta|win-beta|linux-beta`.
Outside a Velopack installation (dev, .deb, Flatpak, MSIX): `UpdateStatus::NotInstalled`,
the menu item disappears. A downloaded update is applied on the **next launch**
(`run_startup_hooks`), on close (`apply_on_exit`) or immediately
(`restart_to_update`, "Restart to update"). Before restarting: stop
recording (spec 46 §4.5).

Local test (macOS, done):

```sh
dotnet tool install vpk --tool-path …   # vpk 1.2.161 = crate velopack 1.2.161
vpk pack -u DowzeNoteSmoke -v 1.0.0 -p pack -e smoke -o feed --bundleId ch.dowzenote.sys-smoke
# keep feed/DowzeNoteSmoke-osx-Portable.zip (1.0.0), then
vpk pack -u DowzeNoteSmoke -v 1.0.1 -p pack -e smoke -o feed …
vpk pack -u DowzeNoteSmoke -v 1.1.0-beta.1 … --channel osx-beta
"Dowze Note Smoke.app/Contents/MacOS/smoke" update "$PWD/feed" stable --apply   # 1.0.0 → 1.0.1, restarts
```

## Tests

```sh
export CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-sys
cargo test                                         # 22 unit tests + 1 integration test (single instance)
cargo run --example tray -- --self-test            # macOS: menus, keep-awake (pmset), muda 0.19 + 0.21
cargo run --example smoke -- autostart status
cargo run --example smoke -- keep-awake 5 --display   # pmset -g assertions
cargo run --example smoke -- notify meeting 10 [--ask]
cargo run --example smoke -- instance nom 10 &  cargo run --example smoke -- instance nom 1 doc.pdf
scripts/cross-check.sh                             # clippy -D warnings macOS + Windows + Linux
```

`scripts/cross-check.sh` gives `ring` (TLS of `ureq`, pulled in by `velopack`) a dummy compiler and
archiver that produce empty files: enough for `check` / `clippy`, never for producing a binary.
