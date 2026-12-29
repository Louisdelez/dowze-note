# 第 0 阶段总结 — 2026 年 11 月 13 日

[Français](../BILAN_PHASE0.md) | [English](../en/BILAN_PHASE0.md) | **简体中文**

> 本文是[法语原文](../BILAN_PHASE0.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

参考：`docs/PLAN_PRODUCTION.md` §4，第 0 阶段。

## 交付物

| 计划中的任务 | 交付物 | 状态 |
|---|---|---|
| 功能清单 | `docs/INVENTAIRE_FONCTIONS.md` — 433 项功能、42 个屏幕、40 处矛盾 | ✔ |
| REA R1（Windows） | `docs/specs/rea-windows.md` — 除 `out/native/` 外与 Mac 相同的外壳，按用户安装的 NSIS 安装程序 | ✔ |
| REA R2（逐屏幕文本） | `docs/specs/chaines-par-ecran.md` — 36 个屏幕中的 4 608 个键，2 018 个已使用 | ✔ |
| REA R3（界面状态） | `docs/specs/etats-ui.md` — 53 个 Redux slice | ✔ |
| REA R4（`.ntb` 格式） | `docs/specs/format-ntb.md` + `format-ntb.fbs` — 22 个模板和一篇 iPad 笔记已被解码，没有未知字段 | ✔ |
| REA R5（渲染常量） | `docs/specs/constantes-rendu.md` | ✔（iPad 数值待测量） |
| REA R6（服务） | `docs/specs/rea-services.md` + **我们的 API** `docs/specs/api-serveur.md` | ✔ |
| REA R7（管线、持久化） | `docs/specs/pipeline-traits.md`、`docs/specs/persistance.md` | ✔ |
| REA R8（方案） | `docs/specs/offres-quotas.md` | ✔ |
| 逐屏幕规格说明 | `docs/specs/ecrans/` — 54 个屏幕（18 个 P0、19 个 P1、17 个 P2）和导航图 | ✔ |
| Spike S1（界面） | `spikes/s1-ui/`、`docs/adr/ADR-001-interface.md` | ✔ Mac、Web；Android APK 已构建，未启动；iOS 在此无法进行 |
| Spike S2（墨迹） | `engine/crates/nb-ink`、`nb-render`、`spikes/s2-canvas`、`docs/adr/ADR-003-moteur-encre.md` | ✔ Mac（离屏）、Web；iOS 仅编译验证 |
| Spike S3（CRDT 模型） | `engine/crates/nb-model`、`docs/adr/ADR-002-modele-donnees.md` | ✔ 77 项测试，wasm |
| 观察基准 | — | ✘ **被阻塞**：需要 iPad + Pencil + Notability 账号 |

## 关键测量

| 测量 | 结果 | 目标 |
|---|---|---|
| 指针 → 图像延迟，Web（WebGPU / WebGL2） | p50 9.3 / 9.2 ms；p95 17 / 16.7 ms（不含浏览器合成） | ≤ 20 ms |
| 指针 → 图像就绪延迟，原生离屏 | p50 9.7 ms，p95 13.9 ms | ≤ 20 ms |
| 10 000 笔的页面，120 Hz 书写 | 每帧 p95 8.4 ms | < 8.3 ms（接近） |
| 画布周围的 Slint 界面开销 | 约 +0.3 ms CPU，未增加延迟 | 可忽略 |
| 模型：应用操作 | 约 920 000 次操作/秒；80 B/操作；重新加载 100 万次操作约 0.6 s | — |
| CRDT 收敛 | 992 个场景中的 1 000 662 次操作，没有分歧 | 0 分歧 |

这些测量是在一台负载很高的机器上进行的（六个 agent 并行）：它们只是数量级参考。

## 决策（ADR）

1. **数据模型（ADR-002）**：由我们编写的 CRDT 操作日志，逐字段与 `.ntb` 对齐
   （site u16、计数器 u32、每个 site 稠密的 `seq` 排名）；内部序列化使用 postcard；`.ntb` 编解码器单独实现。
2. **墨迹引擎（ADR-003）**：lyon 三角剖分 + wgpu（既不是 vello 也不是 Skia），MSAA ×4，512 px 瓦片，
   单独的实时图层，一笔的各段通过深度测试合并，常量集中在一张表中。
3. **界面（ADR-001）**，按平台：

| 平台 | 界面 | 画布与核心 |
|---|---|---|
| macOS、Windows、Linux | Slint（Skia 渲染）— 100% Rust | Rust / wgpu |
| Web、PWA | Rust DOM 外壳（Dioxus web 或 Leptos） | Rust / wasm / wgpu |
| Android | 如果第 1 阶段结束时支持 TalkBack 则用 Slint，否则用 Jetpack Compose | Rust / wgpu |
| iPad、iPhone | **由 Rust 驱动的 UIKit（objc2）** — 所有者的选择：100% Rust | Metal 视图中的 Rust / wgpu |

   屏幕逻辑位于 Rust crate `nb-app` 中；外壳只负责显示。
   **2026 年 11 月 13 日确认的选择：处处 100% Rust**（ADR-001，最后一节）。

## 对规格说明的修正

- 操作 ID：site u16 + 计数器 u32 + `seq` 排名；永久拒绝 = 广播中性操作（`api-serveur.md` §5）。
- `format-ntb.md` §5.6 中的 f16 字节示例已修正；每条 Chat 消息最多 4 张图像。

## 没有你，后续工作会被阻塞

1. **Xcode**（App Store）：没有它，iPad/iPhone 上什么都运行不起来。
2. **iPad + Apple Pencil + 付费 Notability 账号**：压力曲线、稳定化、形状阈值、纸张间距、24 种没有真实示例的操作类型，以及 iPhone 和 Android 的布局。
3. **Android 设备**（或要安装的模拟器）来启动 APK。
4. Terminal 的**辅助功能权限**（VoiceOver 测试）。

## 第 1 阶段 — 已开始

`engine/` 中的新 crate：`nb-store`（SQLite）、`nb-ntb`（`.ntb` 读写）、`nb-text`（富文本）、
`nb-pdf`（导入、渲染、PDF 导出）、`nb-app`（屏幕逻辑）。
