# dowze-note-sys — 桌面系统服务（阶段 5）

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

不依赖 Slint 的 crate：外壳 `apps/dowze-note-desktop` 将其接入自身的事件循环。来自操作系统的一切都通过**单一通道**到达：`EventSink` → `SysEvent`。

| 模块 | macOS | Windows | Linux |
|---|---|---|---|
| `tray` — 菜单栏图标 / 通知区域 | `tray-icon` 0.26（NSStatusItem） | `tray-icon`（Shell_NotifyIcon，稳定 GUID） | `ksni`（StatusNotifierItem，D-Bus，无 GTK） |
| `autostart` — 登录时启动 | SMAppService（打包后的应用，13+）然后 LaunchAgent | HKCU 的 `Run` 键 + `StartupApproved` | `~/.config/autostart/*.desktop`；Flatpak 下为 Background 门户 |
| `keep_awake` — 保持唤醒（RAII 守卫） | IOPMAssertion | 在专用线程上调用 SetThreadExecutionState | logind `Inhibit(sleep:idle)` + `org.freedesktop.ScreenSaver` |
| `notify` — 带按钮的通知 | UNUserNotificationCenter（打包后的应用），否则 `osascript` | WinRT toast | `notify-rust`（D-Bus） |
| `update` — 更新 | Velopack | Velopack | Velopack |
| `instance` — 单实例 | 锁 + Unix socket | 锁 + 命名管道 | 锁 + Unix socket |
| `launch` — 参数、`dowze-note://note/<id>`、`.ntb` / `.pdf` | — | — | — |
| `macos` — Finder 打开的文件 / URL | `application:openURLs:` 添加到 winit 委托 | — | — |
| `windows` — HKCU 中的 `dowze-note://` 协议与 `.ntb` | — | 注册表 | — |

依赖许可证：MIT / Apache-2.0 / Zlib / 0BSD（`interprocess`）/ Unlicense（`ksni`，公有领域）。没有 GPL/LGPL 依赖。

## API

```rust
// 共享身份（ch.dowzenote.desktop、“Dowze Note”、ink 协议、稳定可执行文件名、托盘 GUID）
let identity = dowze_note_sys::AppIdentity::dowze_note();

// 事件目的地（可从任意线程调用）
let sink = dowze_note_sys::EventSink::new(|e: SysEvent| …);          // 或 EventSink::channel()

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

update::run_startup_hooks() -> StartupInfo                // 在 main 中最先执行
update::run_startup_hooks_with(on_installed, on_uninstall)// + Windows 钩子（协议、关联）
instance::acquire(&identity, &args) -> Instance::{Primary(p), Secondary}
p.listen(sink) -> InstanceGuard                            // 需保持存活
launch::parse_args(args, cwd, "dowze-note", LaunchSource::CommandLine) -> LaunchRequest
macos::install_open_handler(sink, "dowze-note")                 // 在 BackendSelector::select() 之后
Tray::new(&identity, TrayConfig { icon, icon_is_template, labels }, sink)  // 主线程，循环已启动
tray.update(&TrayState { recording, meetings: Vec<Meeting>, update: UpdateStatus, show_new_window })
tray.set_icon(img, template) / tray.set_visible(bool)
Autostart::new(&identity).status() / .set(bool) -> AutostartStatus
                                       // Enabled | Disabled | DisabledBySystem | RequiresApproval
autostart::open_system_settings()      // macOS RequiresApproval
KeepAwake::acquire(name, reason, KeepAwakeOptions { display }) -> KeepAwake   // drop = 释放
Notifier::new(&identity, NotifierLabels::default(), sink)   // macOS：在循环之前
notifier.request_authorization(|ok| …); notifier.show(&Notification { kind, title, body })
Updater::new(&UpdateConfig::from_env(feed_des_réglages, Channel::Stable)?, sink)
    .check_and_download() / .start_periodic(dur) / .status() / .restart_to_update(&args) / .apply_on_exit()
windows::register_url_scheme(&identity) / register_file_types / unregister   // Windows
```

纯函数，随处测试：`tray::{build_menu, tray_title, tooltip}`（规范 46 §4.3 的规则：
标题截断到 13 / 11 个字符、“21 分钟后”、“剩余 49 分钟”、“1 小时 5 分”）、
`launch::parse_url`、`autostart::{launch_agent_plist, autostart_desktop_entry,
windows_command_line, startup_approved_enabled}`、`notify::NotificationKey`、
`update::velopack_channel_for`。

## `main.rs` 中的接线（供外壳使用）

```rust
use dowze_note_sys::{launch, update, instance, tray, notify, keep_awake, autostart, AppIdentity, EventSink, SysEvent};

fn main() -> Result<(), slint::PlatformError> {
    // 1. Velopack 最先执行（可能应用更新并重启，或退出）。
    let _startup = update::run_startup_hooks_with(
        |_v| { #[cfg(windows)] { let id = AppIdentity::dowze_note();
               let _ = dowze_note_sys::windows::register_url_scheme(&id);
               let _ = dowze_note_sys::windows::register_file_types(&id); } },
        |_v| { #[cfg(windows)] { let _ = dowze_note_sys::windows::unregister(&AppIdentity::dowze_note()); } },
    );
    let identity = AppIdentity::dowze_note();
    let args: Vec<String> = std::env::args().skip(1).collect();

    // 2. 单实例：第二次启动会转发其参数然后退出。
    let primary = match instance::acquire(&identity, &args) {
        Ok(instance::Instance::Secondary) => return Ok(()),
        Ok(instance::Instance::Primary(p)) => Some(p),
        Err(e) => { eprintln!("instance unique indisponible : {e}"); None }
    };
    let first = launch::parse_args(&args, std::env::current_dir().ok().as_deref(),
                                   &identity.url_scheme, launch::LaunchSource::CommandLine);

    // 3. Slint（创建 winit EventLoop 和 NSApp 委托）。
    slint::BackendSelector::new() /* …当前设置… */ .select()?;

    // 4. 单一中继：所有 SysEvent 都在 UI 线程上重放。
    let sink = EventSink::new(|e| { let _ = slint::invoke_from_event_loop(move || app::on_sys_event(e)); });
    let _instance_guard = primary.map(|p| p.listen(sink.clone()));
    #[cfg(target_os = "macos")]
    let _ = dowze_note_sys::macos::install_open_handler(sink.clone(), &identity.url_scheme);
    let notifier = notify::Notifier::new(&identity, Default::default(), sink.clone()).ok();
    let updater = update::UpdateConfig::from_env(None /* 设置中的更新源 */, update::Channel::Stable)
        .map(|cfg| update::Updater::new(&cfg, sink.clone()));
    if let Some(Ok(u)) = &updater { u.start_periodic(std::time::Duration::from_secs(4 * 3600)); }

    // 5. 图标：循环启动后再创建（macOS）→ 第一次迭代。
    let id2 = identity.clone();
    slint::Timer::single_shot(std::time::Duration::ZERO, move || {
        let cfg = tray::TrayConfig { icon: tray::TrayImage::from_png(include_bytes!("../assets/tray.png")).unwrap(),
                                     icon_is_template: cfg!(target_os = "macos"), labels: Default::default() };
        app::set_tray(tray::Tray::new(&id2, cfg, sink.clone()).ok());   // thread_local；每 30 秒 tray.update(&state)
    });

    // 6. 打开命令行请求的内容；若为登录时启动则不打开窗口。
    if !first.opened_at_login { window::open_window(None, &opts)?; }
    app::handle_launch(first);
    slint::run_event_loop_until_quit()?;   // 只要图标还在，就无窗口继续运行
    Ok(())
}
// on_sys_event：Tray(StartRecording) → 新建笔记 + 开始录制 + KeepAwake::acquire（如果
// 设置了偏好）；StopRecording → drop 守卫；Launch(r) → 打开笔记/文件或唤回
// 窗口；Notification{Record} → 会议笔记 + 录制；Update(s) → tray.update；
// Quit → 关闭窗口（图标保留）；QuitCompletely → slint::quit_event_loop()。
// 设置：Autostart::new(&identity).set(on)；图标关闭 ⇒ set(false)（规范 41）。
```

## 与 Slint / winit 循环的集成

* **单一 UI 线程。** 事件产生于其他线程（`ksni` 的 D-Bus 线程、单实例监听线程、Objective-C 回调、更新线程、`muda` / `tray-icon` 的全局处理器）。应用的 `EventSink` 通过 `slint::invoke_from_event_loop` 中继这些事件，后者唤醒 winit 循环（`EventLoopProxy`）：既不需要轮询也不需要定时器。
* **图标的创建。** macOS：在主线程上且 NSApp **已运行**（根据 `tray-icon` 的说明，否则全屏应用会有问题）→ 在 `run_event_loop_until_quit` 之前安排 `slint::Timer::single_shot(0)` 或 `invoke_from_event_loop`。Windows：`tray-icon` 的隐藏窗口位于主线程的消息队列中，即 winit 的那个队列。Linux：`ksni` 有自己的 D-Bus 线程。
* **Slint 菜单栏。** Slint 1.18（`MenuBar`）使用 `muda` **0.19**，并设置 `MenuEvent::set_event_handler`（一个 `OnceCell`，只能设置一次）。`dowze-note-sys` 使用 `muda` **0.21**（通过 `tray-icon` 0.26）：两个不同的 crate、两个不同的处理器，且 Objective-C 类不会冲突（`muda` 0.21 让 objc2 生成它们的名称）。已由 `examples/tray.rs --self-test` 验证（两个菜单各自收到自己的事件）。**如果 `tray-icon` 和 Slint 最终共用同一个 `muda` 版本**，先设置的处理器将收到所有事件：需要从 Slint 的处理器中转发 `dowzeNote.tray.*` 这些 id（参见 `TrayAction::from_menu_id`），或反之。升级版本时需注意（`cargo tree -i muda`）。
* **无窗口退出。** `slint::run_event_loop_until_quit()`（已在用）在最后一个窗口关闭后继续运行；“完全退出”调用 `slint::quit_event_loop()`。macOS：当只剩图标时，切换到 `NSApplicationActivationPolicyAccessory` 以退出 Dock（规范 REA §4）——此处未提供。
* **macOS 下的文件和 URL。** 它们不通过 `argv` 到达，而是通过 Apple Event 发送给 NSApp 的委托，即 winit 的委托（`WinitApplicationDelegate`，它未实现 `application:openURLs:`）。`install_open_handler` 将方法添加到其类上；请在 `BackendSelector::select()` **之后**（委托已存在）且在循环**之前**调用（启动应用的文档恰好在 `applicationDidFinishLaunching` 之后到达）。已用 `open -a TrayTest.app cours.ntb` 和 `open -a TrayTest.app dowze-note://note/<uuid>/page/2` 验证。
* **通知。** `UNUserNotificationCenter` 的委托必须在循环之前存在，才能接收重新启动应用的那次点击：请尽早创建 `Notifier`。
* **建议顺序**：Velopack → 单实例 → Slint → `install_open_handler`、`Notifier`、`Updater` →（循环）图标。

## 各操作系统的 `dowze-note://` 协议与文件类型

| 操作系统 | 声明 | 接收 |
|---|---|---|
| macOS | `Info.plist`：`CFBundleURLTypes`（`dowze-note`）、`CFBundleDocumentTypes`（.ntb、PDF）、`UTExportedTypeDeclarations`（`ch.dowzenote.ntb`）。`bundle-macos.sh` 声明文档；`packaging/macos/package.sh` 添加协议和 UTI。将应用复制到 /Applications 时 LaunchServices 会注册它们。 | Apple Events → `macos::install_open_handler` → `SysEvent::Launch(OsOpen)` |
| Windows（Velopack） | `HKCU\Software\Classes\dowze-note`（`URL Protocol`、`shell\open\command` = `"dowze-note.exe" "%1"`）、`.ntb` → ProgID `DowzeNote.ntb`、PDF 的“打开方式”：安装钩子中调用 `windows::register_url_scheme` / `register_file_types`（并在每次启动时调用以跟踪移动），卸载时调用 `unregister`。 | `argv`；如果 Dowze Note 已在运行，单实例会转发 → `SysEvent::Launch(SecondInstance)` |
| Windows（MSIX） | `AppxManifest.xml`：`windows.protocol`、`windows.fileTypeAssociation`；不要写入 HKCU。 | 同上 |
| Linux | `.desktop`：`MimeType=application/x-dowze-note-note;application/pdf;x-scheme-handler/dowze-note;`、`Exec=dowze-note %U`；MIME 类型 `*.ntb` 位于 `share/mime/packages`。`.deb`：`update-desktop-database` / `update-mime-database`；AppImage：由用户集成（appimaged、Gear Lever）；Flatpak：自动。 | `argv` 然后单实例 |

## 登录时启动

macOS：SMAppService 要求应用是**已签名**的打包应用（否则 `register` 会失败，并写入 LaunchAgent）。使用 SMAppService 时，用户可能需要在系统设置 ▸ 通用 ▸ 登录项中批准（`RequiresApproval` → `autostart::open_system_settings()`），并且不会传递任何参数：`opened_at_login` 保持为 false（未通过 `keyAELaunchedAsLogInItem` 检测）。Windows：在任务管理器中禁用 `StartupApproved\Run` → `DisabledBySystem`，会被遵守。MSIX：`Run` 键不适用，需要 `StartupTask` API（未接线；任务已在清单中声明）。

## 更新（Velopack）

更新源可配置（`DOWZE_NOTE_UPDATE_FEED` 或应用设置；URL `https://…` 或本地文件夹），通道 `stable` → `osx|win|linux`、`beta` → `osx-beta|win-beta|linux-beta`。不在 Velopack 安装中（开发版、.deb、Flatpak、MSIX）：`UpdateStatus::NotInstalled`，菜单项消失。已下载的更新在**下次启动**（`run_startup_hooks`）、关闭时（`apply_on_exit`）或立即（`restart_to_update`，“重启以更新”）应用。重启前：停止录制（规范 46 §4.5）。

本地测试（macOS，已完成）：

```sh
dotnet tool install vpk --tool-path …   # vpk 1.2.161 = crate velopack 1.2.161
vpk pack -u DowzeNoteSmoke -v 1.0.0 -p pack -e smoke -o feed --bundleId ch.dowzenote.sys-smoke
# 保留 feed/DowzeNoteSmoke-osx-Portable.zip (1.0.0)，然后
vpk pack -u DowzeNoteSmoke -v 1.0.1 -p pack -e smoke -o feed …
vpk pack -u DowzeNoteSmoke -v 1.1.0-beta.1 … --channel osx-beta
"Dowze Note Smoke.app/Contents/MacOS/smoke" update "$PWD/feed" stable --apply   # 1.0.0 → 1.0.1，重启
```

## 测试

```sh
export CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-sys
cargo test                                         # 22 个单元测试 + 1 个集成测试（单实例）
cargo run --example tray -- --self-test            # macOS：菜单、keep-awake（pmset）、muda 0.19 + 0.21
cargo run --example smoke -- autostart status
cargo run --example smoke -- keep-awake 5 --display   # pmset -g assertions
cargo run --example smoke -- notify meeting 10 [--ask]
cargo run --example smoke -- instance nom 10 &  cargo run --example smoke -- instance nom 1 doc.pdf
scripts/cross-check.sh                             # clippy -D warnings macOS + Windows + Linux
```

`scripts/cross-check.sh` 给 `ring`（`ureq` 的 TLS，由 `velopack` 引入）传入产生空文件的假编译器和假归档器：足以用于 `check` / `clippy`，绝不能用于生成二进制。
