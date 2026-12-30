# 面向 iPad 和 iPhone 的 Dowze Note — 由 Rust 驱动的 UIKit

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

Dowze Note 的 iPadOS / iOS 应用**100% 用 Rust 编写**：没有一行 Swift、Objective-C 或 SwiftUI（所有者
决定，`docs/adr/ADR-001-interface.md` 最后一节）。控件是由 Rust 使用 `objc2` / `objc2-ui-kit` 创建并
驱动的真正 UIKit 对象（因此 VoiceOver、Dynamic Type、深色模式、Stage Manager、系统菜单和弹出框“免费”
获得）；画布是一个 Rust `UIView`，依托 `CAMetalLayer`，由 `nb-render`（wgpu / Metal）在其中绘制。

> **状态（2026 年 11 月 13 日）**：全部代码**通过编译检查**（`cargo check` 和
> `cargo clippy -D warnings`，针对 `aarch64-apple-ios`、`aarch64-apple-ios-sim`、`x86_64-apple-ios`），
> 无 UIKit 的逻辑**在宿主机上测试**（35 个测试）。尚未进行任何**链接、签名或运行**：开发机上未安装
> Xcode。见 § 6。

## 1. 架构

```text
apps/dowze-note-ios/                     独立 cargo 工作区（CARGO_TARGET_DIR=apps/dowze-note-ios/target）
├── crates/dowze-note-ios-core/          无 UIKit 的逻辑，在宿主机上测试
│   ├── geometry.rs                 点、尺寸、矩形、边距（UIKit pt）
│   ├── layout.rs                   split view 列、笔记网格/列表（Dynamic Type）、
│   │                               工具箱（位置、吸附、iPhone 置于底部）、
│   │                               弹出框尺寸、页面排序器、编辑器栏
│   ├── gestures.rs                 触摸仲裁器：Pencil / 手指 / 手掌、“用手指绘制”、
│   │                               双指捏合拖动、双指轻点 = 撤销、三指 = 重做
│   ├── pencil.rs                   双击和挤压（Pencil Pro），取决于系统/Dowze Note 偏好、
│   │                               按住临时工具、悬停预览
│   ├── input.rs                    重新导出 nb_ink::touch（RawTouch、EstimationTracker、PalmRejection）；
│   │                               nb-app PointerEvent（滚转、估算提示）、UpdateEstimated
│   ├── text_input.rs               UITextInput 模型：UTF-16 位置 ↔ 秩、标记文本（IME）
│   ├── shortcuts.rs                按上下文来自清单 §25 的键盘快捷键
│   ├── frame.rs                    CADisplayLink 节奏（绘制时 120 Hz，静止时暂停）
│   ├── audio_session.rs            AVAudioSession → AudioCommand::Interruption、录音栏、节奏
│   ├── edit_menu.rs                选区编辑菜单 → EditCommand（颜色、组合、层级、锁定、图像）
│   ├── scenes.rs                   每个笔记一个窗口（iPad）、选择器（iPhone）、演示几何
│   ├── formats.rs                  导出格式（PDF、.ntb、Markdown、RTF、文本、PNG、JPEG）和导入格式
│   ├── sync_ui.rs, study_ui.rs     同步设置、复习按钮
│   ├── store_kit.rs, managed.rs    原生 StoreKit → BillingCommand（产品、交易结果、
│   │                               按标识符验证、恢复）；受管配置
│   ├── paywall.rs, links.rs        提示表单（Decision）；dowze-note:// 链接
│   ├── reminders.rs                提醒的本地通知（延迟、文本、标识符）
│   ├── transcript_ui.rs            转录标签、模型、实时字幕
│   ├── graph_form.rs               函数图边界和函数的输入
│   ├── settings.rs                 iOS 偏好（NSUserDefaults、JSON）
│   └── theme.rs, a11y.rs           Dowze Note 颜色（浅色/深色）、VoiceOver 标签
├── crates/dowze-note-ios/               应用（cfg(target_os = "ios") 下的 iOS 代码）
│   ├── main.rs                     UIApplicationMain（宿主机上的说明性占位实现）
│   ├── app/                        应用委托（菜单栏）、场景委托
│   │                               （多窗口、在新窗口中打开、URL、恢复）、
│   │                               共享状态（SQLite 上的 nb-app AppCore）、NSUserDefaults
│   ├── ui/library.rs               UISplitViewController：侧边栏（集合、主题、文件夹、
│   │                               分隔符）、网格/列表中的笔记（组合式布局）、
│   │                               UISearchController、上下文菜单、轻扫、拖放
│   ├── ui/editor.rs                编辑器：画布、导航栏（可重命名标题、撤销、
│   │                               重做、麦克风、页面、分享、⋯）、选择菜单、快捷键
│   ├── ui/toolbox.rs               浮动、可移动且可吸附的工具箱、位置菜单
│   ├── ui/popovers.rs              钢笔/铅笔/荧光笔/羽毛笔弹出框、橡皮擦、选择、形状、
│   │                               文本、Pencil 调色板（UIColorWell、分档滑块）
│   ├── ui/page_sorter.rs           页面管理器（重新排序、创建副本、书签、删除）
│   ├── ui/paper.rs                 纸张和格式（当前页或全部页面）
│   ├── ui/photos.rs                PHPickerViewController（照片）、放到落点的图像、
│   │                               通过 nb_app::images 插入
│   ├── ui/share.rs                 UIActivityViewController、UIDocumentPicker（文件导入/导出）、
│   │                               与其他应用之间拖放文件
│   ├── ui/settings.rs              设置（Pencil、手势、书写、外观、默认纸张）
│   ├── ui/keys.rs                  UIKeyCommand、iPadOS 菜单栏（UIMenuBuilder）
│   ├── canvas/view.rs              DowzeNoteCanvasView：+layerClass = CAMetalLayer、合并/预测触摸、
│   │                               力度、高度、方位角、滚转、估算属性、UIHoverGestureRecognizer、
│   │                               UIPencilInteraction（tap、squeeze）、UIIndirectScribbleInteraction
│   ├── canvas/gpu.rs               CAMetalLayer 上的 wgpu + nb_app::canvas::CanvasView
│   ├── canvas/display_link.rs      CADisplayLink（preferredFrameRateRange 80–120 Hz）
│   ├── canvas/text_input.rs        遵循 UITextInput 的 UIView（+ Rust UITextPosition/UITextRange）
│   │                               驱动 nb-text 的 TextEditor
│   ├── audio.rs                    AVAudioSession（playAndRecord、spokenAudio）、中断、路由、授权
│   ├── ui/audio_ui.rs              录音栏、音频面板（通过 Command::Audio 使用 nb-audio）
│   ├── ui/presentation.rs          外接屏幕场景（ExternalDisplayNonInteractive 角色）
│   ├── ui/switcher.rs              笔记选择器；ui/study.rs 记忆卡片；ui/features.rs 模板、
│   │                               贴纸、搜索；ui/list_panel.rs 可重建面板
│   ├── services.rs                 Vision、whisper、日历、订阅、Learn：无时钟、请求、
│   │                               StoreKit（观察者）、UNUserNotificationCenter、ASWebAuthenticationSession
│   ├── net.rs                      NSURLSession（Dowze Note 服务器 + 令牌，响应在主线程）
│   ├── ui/transcript_ui.rs, ui/learn_ui.rs, ui/calendar_ui.rs, ui/billing_ui.rs, ui/graph_ui.rs
│   │                               转录、Learn 与聊天、日历、订阅、函数图和书写
│   └── files.rs                    文件夹、导入（PDF、.ntb）、导出（PDF、.ntb）、安全作用域 URL
├── resources/                      Info.plist（模板）、授权、Assets.xcassets（图标、颜色）、PNG 图标
└── scripts/                        check-ios.sh（无需 Xcode）、build-ios.sh（使用 Xcode）
```

### 原则

* **单一语言。** 所需的 Objective-C 类（委托、控制器、视图、动作目标、文本位置）用 Rust 通过
  `objc2::define_class!` 定义，并在启动时注册到运行时；`UIApplicationMain` 接收 Rust 委托类的名称。
* **无 storyboard。** 通过 `UILaunchScreen`（目录颜色）设置启动屏幕，通过
  `UIApplicationSceneManifest` → `DowzeNoteSceneDelegate` 设置场景。
* **共享核心。** 所有屏幕状态都来自 `nb-app`（`AppCore`、`LibraryController`、`EditorController`、
  `CanvasView`）；外壳只负责呈现和转发。只要有命令，任何修改都通过 `AppCore::dispatch(Command)`
  进行（笔记库：收藏、创建副本、恢复、清除、清空回收站、提交搜索、主题 / 文件夹 / 分隔符、重命名、
  删除、移动、展开、排序、演示；编辑器：`PointerEvent`、`UpdateEstimated`、`SetInsets`、工具、颜色、
  粗细、撤销、缩放、页面）。没有命令的地方仍直接调用 `EditorController`：剪切 / 复制 / 粘贴 / 创建
  副本 / 删除选区、页面管理器操作、纸张、布局、工具箱样式（弹出框）、工具箱位置、图像插入
  （`nb_app::images`）、缩略图（`CanvasView::begin_thumbnail`）。`nb-app` 的回调先排队，然后在状态
  借用*之后*分发（当 UIKit 在 `reloadData` 期间回调数据源时不会发生双重借用）。
* **画布掌控自己的触摸。** UIKit 手势识别器会取消触摸并延迟笔画：画布接收所有 `UITouch`，由
  `dowze-note-ios-core` 的仲裁器决定（Pencil → 笔画；手指 → 导航、撤销、重做；手掌 → 忽略）。只有
  悬停和工具箱移动使用识别器。
* **延迟。** `coalescedTouches` + `predictedTouches` 传入 `StrokeBuilder`（通过 `Command::PointerEvent`）；
  最终的力度 / 角度（`touchesEstimatedPropertiesUpdated:`）通过 `Command::UpdateEstimated`；
  `CAMetalLayer.presentsWithTransaction = NO`、3 个 drawable、绘制期间 `CADisplayLink` 为 120 Hz、
  静止时暂停。
* **无障碍。** 每个按钮、单元格、滑块和开关都有标签、提示和特征；画布 `allowsDirectInteraction`
  （VoiceOver 放行 Pencil），值为“第 n 页，共 m 页，缩放 z%”；`preferredFontForTextStyle` 字体 +
  Dynamic Type（网格重新计算）、栏按钮上的大内容查看器。
* **iPhone。** 紧凑尺寸类：折叠的 split view、“文件夹”菜单、底部工具箱、以表单形式显示的弹出框
  （中等和大尺寸停靠点）、精简的编辑器栏。

## 2. 已完成内容（按需求）

| 需求 | 位置 | 状态 |
|---|---|---|
| `UIApplicationMain`、Rust 应用和场景委托、多窗口 / Stage Manager | `app/` | 编译通过 |
| Info.plist：麦克风、语音识别、照片（读取、添加）、相机；.ntb/.note/.pdf 类型；导出的 UTI `ch.dowzenote.ntb`、导入的 `ch.dowzenote.legacy-note`；原地打开；文件；后台音频；iPhone 120 Hz | `resources/Info.plist` | `plutil -lint` OK |
| 启动屏幕、图标（来自 `apps/dowze-note/assets/icon.svg`，铺满） | `resources/` | PNG 已生成 |
| 笔记库：split view、侧边栏、组合式网格/列表、搜索、上下文菜单、轻扫、拖放（文件夹、新窗口、其他应用） | `ui/library.rs`, `ui/share.rs` | 编译通过 |
| 编辑器：栏（重命名、撤销/重做、麦克风、页面、分享、⋯）、浮动工具箱、弹出框、页面排序器、纸张、分享、文档选择器、文件 | `ui/` | 编译通过 |
| 设置、VoiceOver、Dynamic Type、深色模式、`UIKeyCommand`、紧凑 iPhone | `ui/` + `dowze-note-ios-core` | 编译 / 测试 |
| Metal + wgpu 画布、合并/预测触摸、力度、高度、方位角、估算属性、Pencil/手指过滤、手掌拒绝、“用手指绘制” | `canvas/` + `gestures.rs`, `input.rs` | 编译 / 测试 |
| 悬停（`zOffset`）、`UIPencilInteraction`（tap、squeeze）、滚转（iOS 17.5+，通过 `respondsToSelector:` 检查） | `canvas/view.rs`, `pencil.rs` | 编译 / 测试 |
| 捏合、双指拖动、双指轻点 = 撤销、三指 = 重做 | `gestures.rs` | 测试 |
| `CADisplayLink` 120 Hz（`preferredFrameRateRange`） | `canvas/display_link.rs`, `frame.rs` | 编译 / 测试 |
| Scribble（`UIIndirectScribbleInteraction`）和 `UITextInput` → nb-text `TextEditor`（IME、标记文本） | `canvas/text_input.rs`, `text_input.rs` | 编译 / 测试 |
| 音频：单一 `nb-audio` 服务（`AudioController::native`，cpal / Core Audio），通过 `Command::Audio`、`playAndRecord` + `spokenAudio` 会话、中断和路由 → `AudioCommand::Interruption`、录音栏、音频面板、画布上的回放 | `audio.rs`, `ui/audio_ui.rs`, `audio_session.rs` | 编译 / 测试 |

| 缩略图：笔记（每 N 个 op 及关闭时保存，显示在网格中）和页面（管理器），**非阻塞**离屏渲染（`begin_thumbnail` + `Readback::try_take`，每帧一个） | `canvas/view.rs`, `ui/library.rs`, `ui/page_sorter.rs` | 编译通过 |
| 图像：`PHPickerViewController`、图像文件、拖放到落点（`nb_app::images`） | `ui/photos.rs`, `ui/share.rs` | 编译通过 |
| `UITextInput` / Scribble：光标、选择矩形（Rust `UITextSelectionRect`）、框、通过 `AppCore::editing_text_geometry` 处理触摸 | `canvas/text_input.rs` | 编译通过 |

已知限制：键盘引起的光标垂直移动、音频回放和转录（第 2/4 阶段）、`PointerEvent` 的效果（创建的
文本块、选择菜单）只能从状态中读回，因为命令未将其返回。

### 第 2 阶段（`nb-app` 命令）

| 功能 | 位置 | 状态 |
|---|---|---|
| 凡有命令之处均使用 `Command::Edit` / `EditCommand`（指针 → `Effect`、选择、图像、页面、纸张、布局、工具、工具箱、文本、搜索、卡片、格式） | `canvas/`, `ui/` | 编译通过 |
| 选区编辑菜单（`UIEditMenuInteraction`）：剪切、复制、粘贴、创建副本、删除、颜色、组合 / 取消组合、层级（4）、锁定、解锁页面；仅图像：裁剪（应用、取消、整图）、旋转、镜像；保存为贴纸 | `ui/editor.rs`, `edit_menu.rs` | 编译 / 测试 |
| 页面管理器：跳转、移动、创建副本、书签、旋转、删除、添加；纸张和格式（当前页或全部）；布局 | `ui/page_sorter.rs`, `ui/paper.rs` | 编译通过 |
| 多笔记：iPad 上每个笔记一个窗口（若已打开则重新激活，系统 Split View / Stage Manager）、笔记选择器（⌘⇧S、⋯ 菜单；iPhone 上的唯一方式） | `scenes.rs`, `ui/switcher.rs`, `app/scene.rs` | 编译 / 测试 |
| 外接屏幕演示：`UIWindowSceneSessionRoleExternalDisplayNonInteractive` 场景、按屏幕比例复制画布 | `ui/presentation.rs`, `canvas/view.rs` | 编译 / 测试 |
| 专注模式（隐藏栏、工具箱和笔记库、退出按钮、Escape） | `ui/editor.rs` | 编译通过 |
| 模板（预览、新页面或背景）、贴纸（保存、插入、重命名、删除）、图像 → 墨迹（照片或文件）、照片转为页面 | `ui/features.rs`, `ui/photos.rs` | 编译通过 |
| 搜索：笔记列表中的摘录；笔记内 ⌘F、⌘G、⇧⌘G | `ui/library.rs`, `ui/features.rs` | 编译通过 |
| 学习卡片：牌组、卡片、导入 TXT / CSV / `.apkg`、导出 CSV、复习（4 个带到期时间的评分） | `ui/study.rs`, `study_ui.rs` | 编译 / 测试 |
| 通过分享表单导出：PDF、`.ntb`、Markdown、RTF、文本、页面 PNG / JPEG、笔记库归档；导入（选择器、拖放、“在……中打开”）：`.ntb`、PDF、图像、`.apkg` / CSV / TXT、归档 | `ui/share.rs`, `files.rs`, `formats.rs` | 编译 / 测试 |
| 同步：状态、服务器和令牌、“立即同步”；默认禁用（地址为空）、原生 WebSocket 传输、`Command::Tick` 时钟 | `ui/settings.rs`, `app/state.rs`, `sync_ui.rs` | 编译 / 测试 |
| Pencil：双击和挤压 → 根据偏好切换橡皮擦 / 上一个工具；悬停光标（笔尖圆盘） | `canvas/view.rs`, `pencil.rs` | 编译 / 测试 |
| 公式（`nb-app` 的 `math` 功能） | `Cargo.toml` | 编译通过 |

### 第 3 阶段（转录、识别、Learn、日历、订阅）

| 功能 | 位置 | 状态 |
|---|---|---|
| 本地转录（通过 `nb-transcribe` 使用 whisper.cpp，CPU）：音频面板中的“转录”面板——按录音分节、状态和进度、开始 / 取消、片段（触摸 → `SeekTo` → `AudioCommand::Seek`）、说话人、语言、模型（带进度下载、停止、使用、删除）、全部复制；实时字幕（`SetLiveCaptions`、门控 `LiveTranscription`）和编辑器中的字幕横幅 | `ui/transcript_ui.rs`, `ui/editor.rs`, `services.rs`, `transcript_ui.rs` | 编译 / 测试 |
| 启动时安装 Apple Vision 识别（`VisionRecognizer` 行 + `default_ocr` OCR）；选区菜单“转换” → 文本 / 公式（LaTeX）/ 函数图（`ConvertSelection`）；空闲时索引手写内容（每个时钟滴答一页）以供搜索；设置（语言、公式、索引） | `services.rs`, `ui/graph_ui.rs`, `edit_menu.rs` | 编译 / 测试 |
| 函数图（`nb-plot`）：插入 › 函数图…、在仅选中一个函数图时“编辑函数图…”（`GraphCommand::Insert` / `Update`）——1 或 2 个函数、x / y 边界（接受 π）、网格、关键点、π 刻度、仅曲线 | `ui/graph_ui.rs`, `graph_form.rs` | 编译 / 测试 |
| Learn 与聊天（`Command::Learn`）：笔记任务（摘要、要点、行动项、测验、记忆卡片、填空、补全我的笔记）及状态、取消和插入；测验环节；笔记聊天（⋯ 菜单）或整个笔记库聊天（笔记库 + 按钮），含工具同意、停止、重试、之前的线程；外壳动作（`open_note`、`start_recording`、`open_learn` → `ChatToolResult`、导入转换后的 PDF、链接）；配额 | `ui/learn_ui.rs`, `services.rs` | 编译通过 |
| 日历（`CalendarController`，由外壳驱动）：通过 `NSURLSession` 发起 HTTP 请求（服务器基址 + 令牌，或绝对 ICS）、通过 `ASWebAuthenticationSession` 登录 Google / Microsoft（返回 `dowze-note://calendar-connected` → `OAuthReturned`）、ICS 链接、同步、逐日的“即将到来”（打开 / 启动笔记 / 录音）、面板中的提醒卡片**以及** `UNUserNotificationCenter` 本地通知（带“录音”和“加入”的类别，按 `next_wake_ms` 排程）、教学大纲导入（文档选择器 → `SyllabusStart` → 重读 → “添加课程”） | `ui/calendar_ui.rs`, `services.rs`, `net.rs`, `reminders.rs`, `links.rs` | 编译 / 测试 |
| 订阅（`BillingController`）使用**原生 StoreKit**（`SKProductsRequest`、`SKPaymentQueue`、Rust 观察者）：本地化价格、使用 `applicationUsername` = `appAccountToken`（UUID）的 `SKMutablePayment` 购买、通过**交易标识符**验证（`POST /v1/billing/apple/transactions`）后推送权益（`EntitlementsPushed`）、仅在服务器批准后完成交易；已取消 / 等待中 / 失败 → `StoreResult`；恢复（`restoreCompletedTransactions`，逐个验证标识符）；管理订阅；优惠代码；门控提示（创建笔记、实时转录、聊天、Learn）；受管配置 `com.apple.configuration.managed`（`ManagedConfigSource`，每次更改时重读） | `ui/billing_ui.rs`, `services.rs`, `store_kit.rs`, `managed.rs`, `paywall.rs` | 编译 / 测试 |
| `dowze-note://` 链接（场景）：日历、Stripe（`StripeReturned`）、`dowze-note://note/<id>` | `app/scene.rs`, `links.rs` | 编译 / 测试 |
| Info.plist：`CFBundleURLTypes`（`dowze-note`）、`NSAppTransportSecurity` / `NSAllowsLocalNetworking`（本地网络上的服务器）、`NSLocalNetworkUsageDescription`、权限说明文本（麦克风、语音识别、照片、相机、通知） | `resources/` | `plutil` |

**为何使用原生 StoreKit。** StoreKit 2（`Product.purchase`、`jwsRepresentation`、`appAccountToken`）
只存在于 Swift 中；Swift 桥接被排除（100% Rust 规则）。原生 Objective-C API 不提供签名交易
（JWS），而是交易标识符，服务器通过 App Store Server API 解析它。包含 UUID 的 `applicationUsername`
会被 Apple 复制到 `appAccountToken`。

**服务器端（`server/src/rights`），阅读代码所得：** `POST /v1/billing/apple/transactions
{transaction_id}` 存在，并通过 `GET /inApps/v1/transactions/{id}` 解析标识符。缺少：
1. 当生产环境返回 404 时的 **Sandbox** 回退（TestFlight 和测试账户）——目前只查询生产 URL；
2. `/v1/billing/restore` 只接受 JWS 列表：还应接受 `{"apple_transaction_ids":
   [...]}`（外壳目前逐个验证每个标识符）；
3. 解析需要 `DOWZE_NOTE_APPLE_IAP_KEY_ID`、`DOWZE_NOTE_APPLE_IAP_ISSUER_ID` 和
   `DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY`（App Store Connect 的 In-App Purchase 密钥）：需要为托管方
   文档化。

这些请求已被 `nb-app` 采纳，并在第 4 阶段采用（见下文）。

### 第 4 阶段（App Store 审核阻塞项、`nb-app` 新 API）

| 功能 | 位置 | 状态 |
|---|---|---|
| **Sign in with Apple**（`ASAuthorizationAppleIDProvider` / `ASAuthorizationController`，Rust 委托和锚点）：随机 nonce（`SecRandomCopyBytes`）、Apple 请求中的 SHA-256、将原始值与身份令牌和授权码一起发送到服务器；官方 `ASAuthorizationAppleIDButton` 按钮（类从运行时获取）；授权 `com.apple.developer.applesignin` | `account.rs`, `ui/account_ui.rs`, `auth.rs`, `resources/*entitlements` | 编译 / 测试 |
| **登录屏幕**：服务器地址、“通过 Apple 继续”、电子邮件链接（`POST /v1/auth/magic-link`，返回 `dowze-note://auth/magic?token=` → `/verify`）；令牌存放在**钥匙串**（`kSecAttrAccessibleAfterFirstUnlockThisDeviceOnly`），访问令牌传给 `SyncConfigure`，在过期前及 401 时刷新（请求重放一次），退出登录 | `account.rs`, `ui/account_ui.rs`, `net.rs`, `links.rs` | 编译 / 测试 |
| **应用内删除账户**：设置 › 账户 › 删除账户、确认、`DELETE /v1/me`、显示清除日期（30 天宽限期）、关闭所有会话；取消 = 在日期前重新登录（服务器在登录时取消）、按钮“取消删除（重新登录）…”；指向取消 App Store 订阅的链接 | `ui/account_ui.rs`, `account.rs` | 编译 / 测试 |
| **AI 同意**：在首次使用 Learn、聊天和教学大纲分析之前，内容会发送给 Anthropic 处理；同意记录（文本版本、日期），可在 设置 › 账户 中撤回；未成年人：AI 默认禁用（资料 `GET /v1/me/privacy`），提供启用选项（`PATCH /v1/me {ai_enabled}`），对 13 岁以下及学校拒绝启用 | `consent.rs`, `account.rs`, `ui/account_ui.rs`, `ui/learn_ui.rs`, `ui/calendar_ui.rs` | 编译 / 测试 |
| **举报 AI 回答**（按 `turn_index` 的聊天轮次、Learn 结果；`LearnCommand::ReportAnswer`，按钮下方显示 `ReportState` 状态）：原因（API 的 8 种：不准确、危险、冒犯、色情、自残、隐私、版权、其他）、评论（≤ 1,000 字符）；离线、429 或服务器错误 → 在设备上排队并由核心处理，每分钟重发；最终拒绝 → 放弃 | `report.rs`, `account.rs`, `ui/account_ui.rs` | 编译 / 测试 |
| **`PrivacyInfo.xcprivacy`**：无跟踪、数据类型来自 `docs/conformite/app-store-confidentialite.md`、API 原因（`C617.1`、`35F9.1`、`CA92.1` + `AC6B.1`、`E174.1`——在下载转录模型前检查可用空间）；由 `build-ios.sh` 和 `project.yml` 复制进包；由主机测试对照标签进行检查 | `resources/`, `privacy_manifest.rs` | `plutil` / 测试 |
| **`nb-app` 的单一网络队列**：`Command::Calendar` / `Command::Billing`（核心控制器，外壳中不再有副本）、`TakeNetRequests` → 通用 `NSURLSession` 执行器（队列头、`Range`、multipart、超时、ICS 限制为 5 MB 且仅 https）→ `NetResponse`；也服务于笔记库重读、日志追赶和同步 assets | `net.rs`, `net_plan.rs`, `services.rs` | 编译 / 测试 |
| **StoreKit 1**：购买 → `StoreResult::AppStoreTransaction { transaction_id }`（核心验证，“验证中…”）；恢复 → `BillingCommand::RestoreAppleTransactions`；移除外壳侧验证；核心作出决定（成功或最终拒绝）后完成交易 | `services.rs` | 编译通过 |
| 侧边栏和 iPhone“文件夹”菜单中的“与我共享”（`Collection::Shared`），位于回收站之前，前提是核心提供该行；核心视图的集合行与文件夹分离（“移动到”菜单） | `ui/library.rs` | 编译通过 |
| `owned_note_count()`（门控和用量条）、对已同步笔记的 `Command::Duplicate` → `Reply::Ok`（“副本通过同步到达”）；缺失 assets 的占位符：根据 `EditorRecord::missing_assets` 显示横幅“N 个项目正在下载…” | `ui/library.rs`, `ui/billing_ui.rs`, `ui/editor.rs` | 编译通过 |
| **本地化**：语言从 `NSLocale.preferredLanguages` 中选择（`l10n::preferred_locale` → `set_locale`，核心和外壳）、`CFBundleLocalizations`（23 种语言）；外壳文本以**键**形式存在（676 条消息、CLDR 复数），位于 `nb-i18n/locales/shell/`（23 种语言）；已应用 `nb-app` 的迁移表（`label_text`、`name_text`、`category_text`） | `l10n.rs`, `locales/`, 整个外壳 | 测试 |

**目录。** 外壳的 676 个键位于 `nb-i18n`（`locales/shell/`，23 种语言，与核心同一包）；`l10n::SOURCES`
为空，所有查找都通过 `nb_app::i18n`。主机测试检查代码引用的每个键（`t(…)`、`t_args(…)`、`tk(…)`）
在 23 种语言中都存在。仍为法语的：默认文件名、少量日志和内部错误消息。

**服务器（端点已就位）：**
* `POST /v1/auth/apple/native {identity_token, authorization_code, nonce (brut), given_name?,
  family_name?, client_id?, device_id?}` → `{user, tokens, apple: {private_email}}`：名字和姓氏在
  **首次**授权时发送（Apple 不会再提供），`client_id` = 包标识符。
* `POST /v1/ai/reports` `{target: "chat", thread_id, turn_index, reason, comment?}` 或 `{target:
  "job", job_id, reason, comment?}`：201 和 200 `already_reported` = 已发送，429 = 排队，400 / 404 =
  放弃；评论限制为 1,000 字符。
* 交易解析的 Sandbox 回退（TestFlight）：已完成。仍需要托管方提供 In-App Purchase 密钥。

**举报：** 核心发送（`LearnCommand::ReportAnswer`、`LearnRecord::report`），带服务器的 `turn_index`
（`ChatMessageRecord::turn_index`；为 `None` 时“举报”不可用）；由于核心在离线时不保留任何内容，外壳
在其周围维护持久化队列（暂时失败 → 每分钟重发，最终拒绝 → 放弃）。

## 3. 无需 Xcode 验证（当前）

```bash
cd apps/dowze-note-ios
./scripts/check-ios.sh          # 主机测试 + 3 个 iOS 目标的 check + clippy -D warnings + plist
./scripts/check-ios.sh quick    # 仅设备
```

没有 iOS SDK 时，两个依赖的 C 构建脚本（`nb-store` 的 sqlite、typst 的 `psm`）找不到头文件：脚本通过
`SDKROOT` 借给它们 macOS SDK——足以进行检查（不进行链接）。whisper.cpp（转录，由 cmake 构建）此时在
无 BLAS 下编译（`GGML_BLAS=OFF`、`GGML_NATIVE=OFF`）：对于 `CMAKE_SYSTEM_NAME=iOS`，CMake 在 macOS SDK
中找不到 Accelerate。使用 Xcode 时会自动使用真正的 iOS SDK（包括 Accelerate）。没有 cmake 时，
`cargo check --no-default-features` 会移除转录。

## 4. 安装 Xcode 后构建和运行

### 4.1 准备机器（一次）

1. 安装 **Xcode**（App Store），打开一次（接受许可、附加组件），然后添加 iOS 平台
   （Xcode › Settings › Components › iOS）以使用模拟器。
2. ```bash
   sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
   sudo xcodebuild -license accept
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
   ```
3. 检查：`xcrun --sdk iphoneos --show-sdk-path` 输出一个路径。

### 4.2 模拟器

```bash
cd apps/dowze-note-ios
./scripts/build-ios.sh sim                          # 构建、DowzeNote.app、临时签名、安装、启动
DOWZE_NOTE_SIM="iPad Pro 13-inch (M4)" ./scripts/build-ios.sh sim
```

脚本根据 Mac 选择目标：Intel 上为 `x86_64-apple-ios`，Apple silicon 上为 `aarch64-apple-ios-sim`。应用
日志显示在终端中（`simctl launch --console-pty`）。模拟器没有 Pencil：可用指针（类型
`indirectPointer`，按无压感的触控笔处理）或“用手指绘制”（设置）来测试笔画。

### 4.3 Apple Developer 账户、团队、描述文件配置

1. **账户**：一个 Apple ID 就足以在自己的设备上签名（“Personal Team”团队，描述文件有效期 7 天）；
   TestFlight 和 App Store 需要 **Apple Developer Program**（99 美元/年）。在 Xcode › Settings ›
   Accounts 中添加账户。
2. **团队标识符**（`DOWZE_NOTE_TEAM_ID`）：developer.apple.com › Account › Membership details
   （10 个字符，例如 `ABCDE12345`），或 `security find-identity -v -p codesigning`（括号内）。
3. **证书**：Xcode › Settings › Accounts › Manage Certificates › “+” › *Apple Development*
   （TestFlight 需要 *Apple Distribution*）。
4. **应用标识符**：developer.apple.com › Certificates, IDs & Profiles › Identifiers › “+” ›
   App IDs › `ch.dowzenote.DowzeNote`（或你的 `DOWZE_NOTE_BUNDLE_ID`）。能力：目前不需要任何能力
   （iCloud、Sign in with Apple 将在第 3 阶段到来）。
5. **设备**：连接 iPad，*信任此电脑*，然后启用 设置 › 隐私与安全性 › **开发者模式**（重启）。在
   Devices 中注册（打开 Window › Devices and Simulators 时 Xcode 会完成）。
6. **描述文件**：Profiles › “+” › *iOS App Development* › App ID › 证书 › 设备 › 下载
   `.mobileprovision`（双击安装）——或让脚本在 `~/Library/Developer/Xcode/UserData/Provisioning Profiles`
   和 `~/Library/MobileDevice/Provisioning Profiles` 中查找。分发用：*App Store Connect* 描述文件。

### 4.4 设备

```bash
export DOWZE_NOTE_TEAM_ID=ABCDE12345
./scripts/build-ios.sh device                       # arm64 构建、描述文件、签名、安装（devicectl）、启动
DOWZE_NOTE_PROFILE=~/Downloads/DowzeNote_Dev.mobileprovision DOWZE_NOTE_DEVICE=<UDID> ./scripts/build-ios.sh device --release
```

通过 `xcrun devicectl` 安装（Xcode 15+），否则使用 `ios-deploy`（`brew install ios-deploy`）。首次启动
“Personal Team”签名时：设置 › 通用 › VPN 与设备管理 › 信任开发者。

### 4.5 TestFlight / App Store

1. App Store Connect › Apps › “+”：名称 *Dowze Note*、标识符 `ch.dowzenote.DowzeNote`、SKU。
2. API 密钥：App Store Connect › Users and Access › Integrations › App Store Connect API › “+”
   （*App Manager* 角色）；将 `AuthKey_<KEYID>.p8` 放到 `~/.appstoreconnect/private_keys/`。
3. ```bash
   export DOWZE_NOTE_TEAM_ID=ABCDE12345 ASC_KEY_ID=<KEYID> ASC_ISSUER_ID=<ISSUER-UUID>
   DOWZE_NOTE_BUILD=42 ./scripts/build-ios.sh ipa          # release、“Apple Distribution”、DowzeNote.ipa、上传
   ```
   没有 API 密钥时，使用 **Transporter** 应用上传 `build/ipa/DowzeNote.ipa`。
4. 在 App Store Connect › TestFlight 中：填写加密合规信息（Info.plist 声明
   `ITSAppUsesNonExemptEncryption = NO`），添加内部/外部测试员。每次上传递增
   `DOWZE_NOTE_BUILD`。

### 4.6 Xcode 项目（可选，XcodeGen）

`build-ios.sh` 脚本就足够了。若要在 Xcode 中调试（Instruments、LLDB 断点）：

```bash
brew install xcodegen
DOWZE_NOTE_TEAM_ID=ABCDE12345 ./scripts/gen-xcode.sh   # resources/xcode/Info.plist + DowzeNote.xcodeproj
open DowzeNote.xcodeproj                               # ▶︎ 在模拟器或 iPad 上
xcodebuild -project DowzeNote.xcodeproj -scheme Dowze Note -destination 'platform=iOS Simulator,name=iPad Pro 13-inch (M4)' build
```

`project.yml` 描述一个没有任何 Swift / Objective-C 源码的应用：脚本阶段（`scripts/xcode-cargo.sh`）针对
Xcode 的平台和架构运行 `cargo build`，并在签名前将可执行文件放入包中；Xcode 编译资源目录并签名。
Xcode 的 Info.plist 派生自模板（麦克风、语音识别、照片、相机、后台音频、文档类型、外接屏幕场景）。
**未验证**：特别是 Xcode 是否接受没有任何编译源码的应用目标（否则回退到 `build-ios.sh`）。

### 4.7 图标

`resources/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png`（由 `actool` 编译的资源目录）和
`resources/icons/AppIcon-*.png`（回退）由 `resources/AppIcon.svg` 生成——我们的原始图标
（`apps/dowze-note/assets/icon.svg`）铺满，iOS 自行圆角。重新生成：`./scripts/build-ios.sh icons`
（Quick Look + `sips`，无透明度）。

### 4.8 PDF

默认情况下，`nb-pdf` 尝试 pdfium（动态库，在 iOS 上离开 framework 不可行），然后回退到 **hayro**
（纯 Rust）。若静态链接 pdfium：提供一个 iOS 的 `libpdfium.a` 以及
`PDFIUM_STATIC_LIB_PATH=… DOWZE_NOTE_FEATURES=pdfium-static ./scripts/build-ios.sh device`。

## 5. 评估过的工具（未采用）

| 工具 | 带来的能力 | 为何不用（或尚未使用） |
|---|---|---|
| `cargo-bundle` | 从 `Cargo.toml` 生成 `.app` | Info.plist 可配置性差（场景、UTI、文档类型）、没有 `actool`、无签名和安装 |
| `cargo-mobile2`（Tauri） | 生成 Xcode 项目（XcodeGen）并运行 | 增加一个需要维护的 Xcode 项目以及为 WebView/winit 设计的模板；我们的脚本用 220 行可读代码实现同等功能 |
| `xbuild`（rust-mobile） | 无需 Xcode 的构建 + 签名（通过 `apple-codesign`） | 实验性、维护少；链接时仍需 iOS SDK |
| `apple-codesign`（`rcodesign`） | 纯 Rust 的签名和公证，适用于 Linux CI | 对 CI 有意义：可替代 `codesign`；待有 iOS CI 时评估 |
| `ios-deploy` | 设备上安装/调试 | 当缺少 `devicectl`（Xcode 15+）时的回退 |

基于文档和经验的评估，**未在此处执行**（没有 Xcode）。

## 6. 已验证 / 未验证的内容

此处已验证（Intel Mac、macOS 26、Rust 1.98、仅有 Command Line Tools）：

* `cargo test -p dowze-note-ios-core`：**55 个测试**（布局、手势仲裁器、Pencil 和悬停、触摸转换与
  估算修正 → `UpdateEstimated`、带日语 IME 的 UITextInput 模型、无冲突快捷键、显示节奏、音频中断和
  路由 → `nb-audio` 命令、录音栏、选区编辑菜单、每个笔记一个窗口、演示几何、导入 / 导出格式、同步
  地址和状态、复习、偏好、主题；StoreKit 产品和交易结果、受管配置、门控提示表单、`dowze-note://`
  链接、通知提醒、转录标签、函数图输入、“转换”菜单；登录、令牌和账户删除、AI 同意、举报、网络队列
  请求计划、目录和语言、隐私清单）；
* `cargo check` 和 `cargo clippy --all-targets -- -D warnings`，针对 `aarch64-apple-ios`、
  `aarch64-apple-ios-sim` 和 `x86_64-apple-ios`（向 C 脚本借出 macOS SDK），**包括 whisper.cpp**
  （`whisper-rs` 在此模式下为 iOS、CPU、无 BLAS 编译）；
* Info.plist 和授权有效（`plutil -lint`）、JSON 目录有效。

**未验证**（需要 Xcode 和一台设备）：链接（framework、为 iOS 编译的 sqlite 和 pdfium）、签名、启动；
UIKit 的真实行为（Rust 类注册、场景生命周期、布局、弹出框、菜单、拖放、VoiceOver、Dynamic Type）；
`CAMetalLayer` 上的 wgpu 表面；缩略图和 GPU 回放；照片选择器（类从运行时获取）；延迟和 120 Hz；
Pencil（压感、倾斜、悬停、tap、squeeze、滚转）；Scribble 和 IME；音频采集和播放（Core Audio 上的
cpal、会话、中断、后台）；外接屏幕（场景、复制）；多窗口和会话重新激活；同步 WebSocket 传输（此处
没有服务器）；模板、贴纸和图像 → 屏幕上的墨迹；Xcode 项目（此处未安装 XcodeGen）；控制器的
`UIKeyCommand` 与菜单栏的命令之间可能的冲突。第 3 阶段：whisper.cpp 和 Vision 的链接、设备上的
转录速度、模型下载；真实的 Vision 识别（转换、索引）；任何服务器请求（Learn、聊天、日历、订阅——
此处没有服务器）；`ASWebAuthenticationSession` 和 `dowze-note://` 返回；本地通知及其操作；StoreKit
（产品、购买、恢复、沙盒）——需要 App Store Connect；由 MDM 管理的配置。未完成：门控
`FlashcardImport`（卡片数量只有在 `nb-app` 解析文件后才知晓）。第 4 阶段：真实的 Sign in with Apple
（应用标识符、授权、服务器端点）、钥匙串、端到端魔法链接、针对真实服务器的账户删除和令牌刷新、针对
真实服务器的举报、针对服务器的网络队列和同步 assets、翻译文本的渲染（长度、阿拉伯语和希伯来语
镜像）、App Store Connect 对隐私清单的接受；“与我共享”屏幕显示真实的共享笔记。

## 7. 对其他 crate 的期望依赖

* **nb-app**（消费使用，不修改）——使用了：`Command::Edit` / `EditCommand`（包括指针的 `Effect`）、
  笔记库、搜索、归档、同步命令、`Tick`、`Command::Audio` 和 `AudioController::native`、
  `editing_text_geometry` 和文本会话（`text_session`、`Text*` 命令）、缩略图、`images`、`vectorize`、
  `templates`、`stickers`、`tabs::switcher_entries`、`image_export`、`ui_state`（专注模式、演示）、
  功能 `math`。仍有直接调用（无命令）：笔记标题（`set_title`）、模板、贴纸、图像 → 墨迹、页面图像
  导出、缩略图；只读访问状态（工具、页面、文本会话、音频视图）。期望：为这些操作提供命令；也为
  `Command::TapTool`（面板打开）提供 `EffectRecord`；更新 nb-app 的 README。
* **nb-ink** ——使用了：`nb_ink::touch`（`RawTouch`、`TouchKind`、`EstimationTracker`、
  `PalmRejection`）、`InputSample.major_radius`。手势仲裁器保留自己的手掌阈值（它在 Pencil 和多指
  手势之后添加延迟）。
