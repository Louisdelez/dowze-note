# 第 1 阶段总结 — 2026 年 11 月 13 日

[Français](../BILAN_PHASE1.md) | [English](../en/BILAN_PHASE1.md) | **简体中文**

> 本文是[法语原文](../BILAN_PHASE1.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

参考：`docs/PLAN_PRODUCTION.md` §4，第 1 阶段（“笔记本”）。界面决策：100% Rust（ADR-001）。

## 现有内容

| 组件 | 文件夹 | 状态 | 验证 |
|---|---|---|---|
| CRDT 模型 | `engine/crates/nb-model` | ✔ | 77 项测试，100 万次操作的收敛性，wasm |
| 本地存储 | `engine/crates/nb-store` | ✔ SQLite（原生）、IndexedDB（Web） | 3 个后端共用的测试套件，强制终止测试 |
| `.ntb` 格式 + `.note` 导入 | `engine/crates/nb-ntb` | ✔ | 34 种持久操作类型的往返，逐字节重写 |
| 墨迹 | `engine/crates/nb-ink` | ✔ 笔、精确橡皮擦、形状、连接线、选择、直尺、测量、胶带、激光、缩放视图、iOS 输入 | 57 项测试 |
| GPU 渲染 | `engine/crates/nb-render` | ✔ 瓦片、实时图层、LOD、白板、图像、渐进式 PDF 背景 | 28 张参考图像，瓦片回归测试 |
| 富文本 | `engine/crates/nb-text` | ✔ 排版、编辑、IME、语法高亮代码、表格、数学（Typst） | 45 项测试，53 页上每次按键 1 ms |
| PDF | `engine/crates/nb-pdf` | ✔ pdfium + hayro、瓦片、表单、矢量导出 | 两个引擎上的 37 项测试 |
| 应用核心 | `engine/crates/nb-app` | ✔ 3 个外壳共用的视图模型和命令 | 35 项测试，wasm |
| **Mac / Windows / Linux** | `apps/dowze-note-desktop` | ✔ Mac；Windows 和 Linux 通过 CI | 20 张截图，`dist/DowzeNote.app` |
| **Web / PWA** | `apps/dowze-note-web` | ✔ | 内置浏览器 + 无头 Chromium（离线、更新） |
| **iPad / iPhone** | `apps/dowze-note-ios` | ✔ 已编写，可为 3 个 iOS 目标编译 | 28 项宿主机测试；**从未启动（没有 Xcode）** |
| Android | — | 仅 spike 的 Slint APK | 未启动（没有设备） |

## 测量

| 测量 | 结果 |
|---|---|
| 指针 → 图像延迟，Web（WebGPU） | p50 8.7 ms，p95 16.5 ms |
| 10 000 笔的页面，书写 | 每帧 p50 1.5 ms，p95 2.4 ms |
| Web：启动 | 0.18 s（从缓存 0.15 s） |
| Web：大小 | 6.7 MB gzip（+ 3.1 MB，用于按需加载的 PDF 导出模块） |
| 1 000 页 PDF | 打开 4 ms，首个瓦片 6 ms，导出 0.12 s |

## 与屏幕规格的已知偏差

- 选择：图像没有裁剪手柄；某些编辑命令尚未经过 `nb-app`。
- 文本：桌面上仅在编辑状态之外可见格式；Web 上缺少数学（模块过重）。
- Windows 触控笔输入（`WM_POINTER`）尚未接入；真实压力未测试（没有平板）。
- 所有“iPad 手感”数值仍是暂定的（观察基准被阻塞）。

## 没有你会受阻

Xcode；iPad + Apple Pencil + Notability 账号；Android 设备；GitHub 仓库（用于 Windows/Linux CI）。

## 第 2 和第 3 阶段 — 已并行开始

音频和同步回放、搜索和复习、演示、模板、贴纸、图像 → 墨迹；
同步服务器（`server/`），依据 `docs/specs/api-serveur.md`。
