# Dowze Note 架构

[Français](../ARCHITECTURE.md) | [English](../en/ARCHITECTURE.md) | **简体中文**

> 本文是[法语原文](../ARCHITECTURE.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

Dowze Note 遵循一条简单的规则：**所有逻辑都在共享的 Rust 引擎中，每个应用只负责显示和系统访问。**
没有一行 Swift、Kotlin 或 Java 是手写的。

```
                ┌──────────────────────────────────────────────────────────┐
                │                    engine/ (Rust)                        │
                │                                                          │
   输入   ──▶   │  nb-ink ──▶ nb-model (CRDT) ──▶ nb-render (wgpu) ──▶     │ ──▶ 像素
   触控笔       │     │            │   ▲               ▲                   │
   键盘         │  nb-text      nb-store│            nb-pdf                │
   麦克风       │  nb-audio ─▶ nb-transcribe   nb-recognize ─▶ nb-search   │
                │              nb-sync ◀──▶ nb-proto ◀──────────────────┐  │
                │                                                       │  │
                │         nb-app：命令、视图模型、HTTP 队列             │  │
                └──────────────▲────────────────────────────────────────┼──┘
                               │ AppCore::dispatch(Command) → Reply      │ WebSocket + REST
      ┌──────────────┬─────────┴────┬──────────────┬───────────────┐     │
      │ dowze-note-desktop│ dowze-note-web    │ dowze-note-ios    │ dowze-note-android │     ▼
      │ Slint + Skia │ Dioxus (DOM) │ UIKit (objc2)│ Slint + JNI   │   server/
      └──────────────┴──────────────┴──────────────┴───────────────┘   axum + PostgreSQL
```

## 引擎（`engine/crates`）

| Crate | 职责 |
|---|---|
| `nb-model` | CRDT 操作日志：Lamport 标识符（site u16、计数器 u32、`seq` 排名）、RGA 文本、最后写入获胜寄存器、通过逆向操作实现撤销、快照，以及某一时刻和某个音频时间点的状态。 |
| `nb-ink` | 笔、平滑、精确橡皮擦（i_overlay）、形状和连接线、选择、直尺、测量、激光；原始触摸（`touch`）转换和手掌拒绝。 |
| `nb-render` | wgpu GPU 渲染 + lyon 三角剖分，MSAA ×4，512 px 瓦片，单独的“实时”图层，细节级别，渐进式 PDF 背景，图像块和图形块。 |
| `nb-text` | 使用 parley/fontique 的排版、编辑器、IME、代码块（syntect）、表格、数学（Typst）；内置或在运行时加载的字体（Web）。 |
| `nb-pdf` | 在公共 trait 之后的 pdfium 或 hayro 渲染，缓存瓦片，表单，矢量导出（krilla），可选的 Office 转换。 |
| `nb-store` | 本地存储：SQLite（原生，WAL 模式）、IndexedDB（Web），单一写入者。 |
| `nb-ntb` | `.ntb` 格式（手写 FlatBuffers）、`.note` 导入、Markdown / RTF / 文本导出、笔记库归档。 |
| `nb-audio` | 抗崩溃的 Opus 录制、播放、速度（WSOLA）、同步回放、电脑系统声音采集、混音、用于转录的 PCM 采集。 |
| `nb-transcribe` | 使用 whisper.cpp 的事后转录和实时转录，经过校验的模型下载。 |
| `nb-recognize` | 手写识别（Vision、Windows Ink、PP-OCRv5）、OCR、数学 → LaTeX。 |
| `nb-plot` | 表达式分析和绘图器：根、极值、交点、渐近线。 |
| `nb-search` | 全文索引（原生使用 tantivy，wasm 使用自研索引），重音符号折叠。 |
| `nb-sync` / `nb-proto` | 同步客户端以及与服务器共享的协议类型。 |
| `nb-calendar` | 事件、事件时区中的重复规则（RRULE）、ICS、提醒卡片。 |
| `nb-i18n` | Fluent 翻译（23 种语言）、日期和数字格式、在 Web 上运行时加载的目录。 |
| `nb-app` | **应用核心**：`AppCore::dispatch(Command) -> Reply`、可序列化的视图模型、共享的 HTTP 请求队列（`TakeNetRequests` / `NetResponse`）、可选功能（audio、learn、transcribe、recognize、plot、calendar、billing……）。 |

## 应用

| 文件夹 | 平台 | 界面 | 特点 |
|---|---|---|---|
| `apps/dowze-note-desktop` | macOS、Windows、Linux | Slint（Skia 渲染）+ wgpu 画布 | `crates/dowze-note-sys`：菜单栏、登录时启动、通知、Velopack 更新、单实例；打包脚本位于 `packaging/`。 |
| `apps/dowze-note-web` | Web、PWA | Dioxus web（DOM）+ WebGPU/WebGL2 | 按需加载的模块（导出、服务、识别），用于 PDF 和音频的 Web Worker，离线 service worker。 |
| `apps/dowze-note-ios` | iPadOS、iOS | 由 objc2 驱动的 UIKit | iPad 上每篇笔记一个场景，Apple Pencil（双击、压力、悬停），StoreKit，Sign in with Apple。 |
| `apps/dowze-note-android` | Android | Slint + 面向 TalkBack 的 AccessKit 桥接 | Android 需要的 Java 类由 Rust 生成字节码（`crates/dexgen`），无需 Gradle 的构建（`cargo xtask`）。 |

## 服务器（`server/`）

axum + sqlx + PostgreSQL。每篇笔记一个 actor 负责同步，对象存储位于 trait 之后，
账户（电子邮件链接、Apple、Google、Microsoft）、共享、历史、评论、AI（Learn、Chat、MCP）、
日历、权限与订阅（Stripe、App Store、Google Play）、组织与 SSO、GDPR 合规。
它是**可选的**：没有它，每台设备都能独立工作。

## 数据与同步

1. 每次修改都会成为笔记 CRDT 日志中的一个**操作**（`nb-model`）。
2. 操作在显示之前先写入本地（`nb-store`）：发生崩溃时不会丢失任何内容。
3. `nb-sync` 按 `seq` 排名顺序将操作发送到服务器；服务器再将其广播给其他设备。
   无论到达顺序如何，日志都会收敛。
4. 附件（图像、PDF、音频）由指纹标识，并以分块方式发送，断线后可恢复。

## 历史文件夹

- `apps/dowze-note`、`crates/dowze-note-core`、`crates/dowze-note-import`：最初的 Dioxus 原型，已被
  上述架构取代。保留作为记录。
- `spikes/`：第 0 阶段的实验（界面、画布），用于选择技术。
