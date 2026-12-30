# Dowze Note

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

**手写、音频与 PDF 笔记——100% Rust，覆盖所有平台。**

Dowze Note 是一款面向触控笔、键盘和麦克风的笔记应用：可以手写与自由绘制、输入富文本、批注 PDF、录制课程并在回放时与笔记同步重听、在手写内容与转录文本中搜索，还能用记忆卡片复习。同一套用 Rust 编写的引擎为 **macOS、Windows、Linux、Android、iPad/iPhone、Web 和 PWA** 提供原生应用，并附带一个可选的同步服务器。

## 项目状态

第 0 至第 7 阶段的代码已经完成，并通过了自动化测试。详细总结见 [`docs/zh-CN/BILAN_PHASES_4_7.md`](docs/zh-CN/BILAN_PHASES_4_7.md)。

| 平台 | 文件夹 | 状态 |
|---|---|---|
| macOS | [`apps/dowze-note-desktop`](apps/dowze-note-desktop) | ✅ 可用（已在 Intel Mac 上测试） |
| Windows、Linux | [`apps/dowze-note-desktop`](apps/dowze-note-desktop) | 🟡 可编译；尚未在这两个系统上运行过 |
| Android | [`apps/dowze-note-android`](apps/dowze-note-android) | ✅ 可在模拟器中运行；尚未在真机上测试 |
| Web、PWA | [`apps/dowze-note-web`](apps/dowze-note-web) | ✅ 可用（WebGPU、WebGL2 回退、离线） |
| iPad、iPhone | [`apps/dowze-note-ios`](apps/dowze-note-ios) | 🟡 可针对 3 个 iOS 目标编译；尚未运行过（需要 Xcode） |
| 同步服务器 | [`server`](server) | ✅ 已用两个应用完成端到端测试 |

以下内容尚未在真实环境中验证：实体触控笔与真机、AI 提供商、Stripe、App Store、Google Play，以及 Google 和 Microsoft 日历。测试使用的是模拟服务。

## 功能

- **墨迹**：钢笔、铅笔、荧光笔、精确橡皮擦、形状与连接线、套索、直尺、激光笔、缩放视图；基于 GPU（wgpu）的瓦片渲染，Web 端从指针输入到画面呈现的延迟约为 16 ms（p95）。
- **富文本**：标题、列表、链接、表格、语法高亮代码块、数学公式（Typst）。
- **PDF**：导入、批注、表单、矢量导出；1,000 页的 PDF 可在几毫秒内打开。
- **音频**：抗崩溃的 Opus 录音、同步回放（墨迹会随着录音进度逐步重现）、变速播放、用于会议的电脑声音采集。
- **设备端转录**（whisper.cpp），支持事后转录或实时转录，覆盖约 100 种语言。
- **识别**：手写识别（Apple Vision、Windows Ink、PP-OCRv5）、PDF 与图片 OCR、手写数学公式 → LaTeX、函数图像绘制（根、交点、以 π 为间隔的刻度）。
- **搜索**：覆盖文本、手写内容、PDF 和转录文本。
- **复习**：记忆卡片组、间隔重复、TXT / CSV / Anki `.apkg` 导入。
- **Learn 与 Chat**（AI，可选）：生成摘要、测验、记忆卡片，根据转录补全笔记，针对单篇笔记或整个笔记库提问；每项操作执行前都需要批准。
- **日历**：Google、Microsoft、ICS；课程与考试；会前提醒卡片。
- **无冲突的实时同步**（CRDT）、共享、历史记录、评论、离线优先。
- **格式**：`.ntb`（读写）、导入旧版 `.note` 文件、导出 PDF、Markdown、RTF、文本和图片。
- **23 种语言**，无障碍支持（屏幕阅读器、完整键盘操作、AA 级对比度、文本最高可放大到 200%）。

## 架构概览

```
engine/            公共引擎（Rust）：CRDT 模型、墨迹、渲染、文本、PDF、音频、
                   搜索、转录、识别、同步、界面逻辑（nb-app）
apps/dowze-note-desktop macOS · Windows · Linux     — Slint 界面（Skia 渲染）+ wgpu 画布
apps/dowze-note-web     Web · PWA                   — 使用 Rust（Dioxus）编写的 DOM 界面，WebAssembly
apps/dowze-note-ios     iPad · iPhone               — 由 Rust 驱动 UIKit（objc2）
apps/dowze-note-android Android                     — Slint + Rust 中的 TalkBack 桥接，Java 类由 Rust 生成
server/            同步服务器  — axum + PostgreSQL，可自托管
```

所有界面逻辑都位于 `engine/crates/nb-app`；各个应用只负责显示和访问系统功能。详情见 [`docs/zh-CN/ARCHITECTURE.md`](docs/zh-CN/ARCHITECTURE.md)，架构决策见 [`docs/zh-CN/adr/`](docs/zh-CN/adr/)。

## 构建

前置条件：Rust stable 1.85 或更高版本。各平台的完整说明见 [`docs/zh-CN/BUILD.md`](docs/zh-CN/BUILD.md)。

```bash
# 桌面应用（macOS、Windows、Linux）
cd apps/dowze-note-desktop && cargo run --release

# Web / PWA
cd apps/dowze-note-web && ./build.sh && (cd dist && python3 -m http.server 8093)

# Android（APK 和 AAB，不使用 Gradle）
cd apps/dowze-note-android && cargo xtask --help

# 引擎测试
cd engine && cargo test --workspace

# 服务器（需要 PostgreSQL，见 server/README.md）
cd server && cargo run
```

本地 AI 模型（转录、识别）不在仓库中：首次使用时下载，并校验 SHA-256 指纹。

## 人工智能与数据

AI 是**可选的**：不启用 AI 时，所有笔记、转录、识别和搜索功能都在设备端运行。Learn 和 Chat 功能通过服务器端配置的 AI 提供商完成。隐私政策、数据处理说明和分包处理方清单见 [`docs/conformite/`](docs/conformite)（仅法语）。

## 文档

| 文档 | 内容 |
|---|---|
| [`docs/zh-CN/ARCHITECTURE.md`](docs/zh-CN/ARCHITECTURE.md) | 代码、crate 和数据流概览 |
| [`docs/zh-CN/BUILD.md`](docs/zh-CN/BUILD.md) | 构建和打包各平台 |
| [`docs/zh-CN/adr/`](docs/zh-CN/adr/) | 架构决策（界面、模型、墨迹、存储、文本、PDF、音频、搜索、同步、服务器） |
| [`docs/zh-CN/BILAN_PHASES_4_7.md`](docs/zh-CN/BILAN_PHASES_4_7.md) | 已完成、已测量和尚未验证的内容 |
| [`docs/conformite/`](docs/conformite) | GDPR、隐私政策、面向教育机构的 DPA（仅法语） |
| [`docs/publication/`](docs/publication) | 应用商店上架文案与检查清单（仅法语） |
| [`docs/zh-CN/mdm/`](docs/zh-CN/mdm/) | 受管配置（Windows ADMX、Apple、Android） |
| [`CONTRIBUTING.zh-CN.md`](CONTRIBUTING.zh-CN.md) | 为本项目做贡献 |

## 许可证

Dowze Note 的代码以 **MIT 许可证**发布——见 [`LICENSE`](LICENSE)。

随附的第三方代码保留各自许可证：

- `apps/dowze-note-android/vendor/i-slint-backend-android-activity` — Slint，按 *Slint Royalty-free 2.0* 许可证使用（桌面端和 Android 界面**使用 [Slint](https://slint.dev) 构建**）；
- `apps/dowze-note-android/vendor/whisper-rs-sys` — whisper.cpp 和 whisper-rs（MIT / Unlicense）；
- `apps/dowze-note-web/patches/two-face` — MIT OR Apache-2.0；
- `engine/crates/nb-text/fonts` 中的字体 — SIL Open Font License（Inter、JetBrains Mono、Noto、Libertinus）。

## 免责声明

Dowze Note 是一个独立项目，以净室方式开发。它不包含 Ginger Labs 的任何代码、图像、文本或页面模板。*Notability* 是 Ginger Labs, Inc. 的商标；Dowze Note 与 Ginger Labs 没有关联，也未获得其认可。读取 `.note` 文件仅服务于互操作性，以便每个人都能取回自己的笔记。
