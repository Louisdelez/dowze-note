# ADR-001 — Dowze Note 界面：Slint + wgpu 画布（方案 A）或原生外壳（方案 B）

[Français](../../adr/ADR-001-interface.md) | [English](../../en/adr/ADR-001-interface.md) | **简体中文**

> 本文是[法语原文](../../adr/ADR-001-interface.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

- **状态**：提议中（第 0 阶段 spike S1，实现于 `spikes/s1-ui`）；需在第 1 阶段前签署确认
- **日期**：2026 年 11 月 13 日
- **范围**：iPadOS/iOS、macOS、Windows、Linux、Android、Web/PWA 上的全部“外壳”界面（笔记库、栏、
  工具栏、弹出层、菜单、表单、设置）。书写画布在所有情况下仍是基于 wgpu 的 Rust 引擎
  （`nb-render`，spike S2）。
- **相关文档**：`docs/PLAN_PRODUCTION.md` §1、§3.1、§3.2、§3.3、§8；
  `docs/INVENTAIRE_FONCTIONS.md` §1、§2、§22、§27；`spikes/s1-ui/README.md`（使用说明与原始测量
  数据）

## 背景

规划（§3.2）提出方案 A——全部使用 Rust，界面用 Slint，画布用自研 wgpu——并规定如果 A 失败（尤其
是在 iPad 上），则回退到 B（Rust 核心 + 原生界面）。spike S1 需要依据事实作出裁决：界面之下画布
的性能、IME、无障碍、弹出层、拖放、多窗口、hi-DPI、Web/Android/iOS 目标、许可证。

spike 环境约束：Intel Mac（i9-9880H，16 核，Retina 2560×1640，缩放 2，60 Hz）、macOS 26、
Rust 1.98、**无 Xcode**（无法进行任何 iOS 构建）、Android SDK/NDK 已安装、没有 Android 设备也没有
iPad。机器与其他并行编译的 agent 共享（平均负载 5 至 50）：绝对数字偏悲观，**对比**是在相同条件
下交替进行的。

## 标准（按重要性排序）

| # | 标准 | 原因 |
|---|---|---|
| 1 | 书写手感：画布周围界面的开销（输入 → 画面延迟、每帧时间） | 产品的核心（§3.3，目标笔尖 → 像素 ≤ 20 ms） |
| 2 | 访问原生触控笔输入（压力、倾斜、合并/预测采样） | 没有它们就无法媲美 Notability |
| 3 | 无障碍（VoiceOver、TalkBack、讲述人、Orca、Web 屏幕阅读器） | 教育市场；《欧洲无障碍法案》；清单 §22 |
| 4 | 键盘、IME（重音、CJK、听写）、快捷键 | 富文本、标题、搜索 |
| 5 | 弹出层、菜单、拖放、多窗口、Stage Manager 的“原生”质感 | 清单 §2、§27 |
| 6 | 用一套代码覆盖 7 个目标 | 团队成本（§6） |
| 7 | 许可证兼容专有商业应用 | App Store / Play / Web 分发 |
| 8 | 启动、二进制 / wasm 大小 | PWA、移动端 |

## 方案

**A. 全 Rust：Slint（外壳）+ wgpu 画布。** 单一声明式界面（`.slint`），由 Slint 在 GPU 上渲染；
画布是我们的代码生成的 wgpu 纹理，作为 Slint 图像显示（使用同一个 `Device`/`Queue`）。无障碍
通过 AccessKit 实现。

**B. Rust 核心 + 原生外壳。** SwiftUI/UIKit（iOS、iPadOS，需要时包括 macOS）、Jetpack Compose
（Android）、WinUI 或 Rust（Windows）、DOM（Web）；`nb-*` 核心通过 UniFFI 暴露（Web 上使用
`wasm-bindgen`）；画布仍为 Rust/wgpu，放置于原生视图（`CAMetalLayer`、`SurfaceView`、
`<canvas>`）中。

基于资料评估的 Rust 替代方案（未在本 spike 中制作原型）：

| 替代方案 | 评估 | 结论 |
|---|---|---|
| Xilem / Masonry（Linebender） | Vello 渲染、原生 AccessKit、架构合理；仍处于 alpha，组件少，没有经过考验的移动端工具链 | 值得关注，2027 年前不采用 |
| egui | 立即模式、AccessKit、wgpu 集成简单、IME 尚可；“工具”观感，丰富的动画和布局成本高 | 适合内部工具（观测台），不适合产品 |
| Makepad | 非常快（着色器）、支持 iOS/Android/Web；没有无障碍支持，生态和文档较少 | 已排除（无障碍） |
| Dioxus native（Blitz） | 用 Rust 渲染 HTML/CSS（Stylo + Vello），AccessKit 部分支持；项目年轻 | 值得关注；Dioxus **web**（DOM）仍适合 Web 外壳 |

## spike 构建的内容

`spikes/s1-ui`（独立的 Cargo 工作区，不依赖 `engine/`）：笔记库（带分隔线的侧边栏、带 emoji 和
计数的彩色主题、集合、带缩略图的笔记网格/列表、排序菜单、搜索、“新建笔记”、保存、将笔记拖到
主题上、笔记和主题的上下文菜单）；编辑器（顶栏：返回/可编辑标题/撤销/重做/共享视图/主题/共享/
带动画的保存；可移动的浮动工具栏，支持左/右/底部停靠；自定义：拖动排序、复制、隐藏/重新显示；
按工具区分的常用样式盘；带 14 × 5 网格和 14 档滑块的钢笔弹出层；文本工具可创建真正可编辑的
文本区域）；页面 = 每一帧由我们的代码渲染的 wgpu 纹理（动画背景 + 跟随指针的抗锯齿线条）；带
分隔线的双笔记共享视图；模态表单；第二个窗口；浅色/深色主题；菜单栏。原创设计（“Dowze Note”
品牌形象，Lucide 图标采用 ISC 许可证）。一个 `baseline` 二进制直接在 winit + wgpu 表面上绘制
**同一画布**，不含界面，以隔离 Slint 的开销。

## 结果

### 性能（macOS、Retina 2×、60 Hz、`--bench 6`、250 Hz 合成输入、交替测量）

| 配置 | 帧/秒（中位数） | 每帧 CPU p50 / p95 | 其中画布 | 输入 → 提交画面 p50 / p95 |
|---|---|---|---|---|
| **基准** winit + wgpu，无界面 | 60.0 | 0.62 / 0.84 ms | 0.62 ms | 16.5 / 17.0 ms |
| **Slint 1.18 + Skia（wgpu）** | 60.0 | 0.90 / 1.2 ms | 0.31 ms | 15.6 / 17.0 ms |
| Slint + Skia，动画界面（保存） | 60.0 | 0.92 / 1.3 ms | 0.32 ms | 15.6 / 16.9 ms |
| Slint 1.18 + FemtoVG（wgpu），低负载 | 60.0 | 13.6 / 14.2 ms | 0.21 ms | 16.5 / 17.2 ms |
| Slint + FemtoVG（wgpu），高负载机器 | 41–47 | 18–21 / 20–22 ms | 0.4 ms | 21–24 / 24–30 ms |

- 使用 **Skia** 渲染引擎时，Slint 围绕画布的开销为**每帧约 0.3 ms CPU**，且**延迟增量为零**（下一帧
  在垂直同步时发出，与基准相同）。将 winit 事件传给 Slint 回调的成本为 0.03 ms。
- **FemtoVG-wgpu** 引擎每一帧都会重建渲染管线（并通过 naga 重新编译着色器）：`sample` 性能剖析
  证实，这约占帧时间的 60%。在该缺陷于上游修复之前应避免使用；但它却是 Slint 在 Web 上唯一可用的
  GPU 引擎。
- 这些延迟截至画面提交；合成（WindowServer）和显示通常还会增加 1 到 2 帧，无论是否使用 Slint 都
  相同。

### 启动与大小

| 测量项 | 数值 |
|---|---|
| 首帧（`main` → 首帧，热启动） | Slint + Skia 0.90–0.94 s；仅 winit + wgpu 基准 0.52–0.69 s（Metal/wgpu 初始化）；全新二进制首次启动 2–5 s |
| macOS release 二进制 x86_64（Skia） | 27.9 MB，剥离符号后 22.0 MB（FemtoVG：23.6 MB） |
| Android arm64 APK（Skia） | 11.3 MB |
| Web：`dowze_note_s1_ui_bg.wasm`（`opt-level=z`、LTO、未使用 `wasm-opt`） | 6.7 MB，**gzip 后 2.3 MB** + 163 KB JS |

### 功能（✔ 已验证，◐ 部分支持，✘ 缺失）

| 主题 | macOS（原生） | Web（wasm） | Android | iOS/iPadOS |
|---|---|---|---|---|
| 界面中的 wgpu 画布（`Image::try_from(wgpu::Texture)`） | ✔ Metal（Radeon Pro 5500M） | ✔ WebGPU，✔ WebGL2 回退（ANGLE） | ✔ 已构建 APK，未运行 | 未构建（无 Xcode） |
| Slint 中的丰富触控笔输入（压力、倾斜、合并/预测采样） | ✘（`PointerEvent` 既无压力也无倾斜）；变通方案：winit 事件过滤器 | ✘（同上；`pointer*` 事件需在 Slint 的 `<canvas>` 上监听） | ✘ | ✘（winit 既不暴露 `coalescedTouches` 也不暴露 `predictedTouches`，也不暴露方位角） |
| 无障碍 | ✔ AccessKit：自动审计元素树（笔记库 111 个节点，编辑器 29 个，0 个无标签的交互元素，默认操作可用）；未用 VoiceOver 验证（缺少辅助功能授权） | ✘ **没有任何** ARIA 节点：一切都在 `<canvas>` 中 | ✘ **Android 1.18.1 后端中没有 AccessKit**（TalkBack 无声） | ◐ `accesskit_ios` 0.1 通过 `accesskit_winit` 接入（非常年轻） |
| 键盘导航（Tab、空格/回车、滑块方向键、表单上的 Esc） | ✔ | ✔ | n/a | n/a |
| IME / 组合输入 | ✔ `TextInput` 中的 winit 预编辑 | ◐ 模拟实现（据 Slint 自身代码承认，组合输入被重放为按键 + 退格）；测试中 `insertText` 注入未成功 | ◐ 自研 `InputConnection` | ◐ 虚拟键盘；没有 Scribble（在字段中用 Pencil 书写） |
| 弹出层（`PopupWindow`） | ✔ 由 Slint 渲染，点击外部关闭；没有系统箭头/锚定 | ✔ | — | ✘ 没有 `UIPopoverPresentationController` |
| 上下文菜单 / 菜单栏 | ✔ `ContextMenuArea`、原生 `MenuBar`（muda） | ◐ 在画布内渲染 | 长按 | ✘ 没有 `UIMenu`/`UIContextMenuInteraction` |
| 内部拖放（`DragArea`/`DropArea`） | ✔（笔记 → 主题） | ◐ 未用测试工具确认 | — | — |
| 多窗口 | ✔ 第二个窗口（`NoteWindow`）带自己的画布 | ✘（单页） | ✘ | ✘ Slint 单场景模板（`UIApplicationSupportsMultipleScenes = false`） |
| Hi-DPI | ✔ 2 倍缩放纹理，笔迹锐利 | ✔ `devicePixelRatio` 2 → 画布 2560×1640 | — | — |
| 浅色 / 深色 | ✔ | ✔ | — | — |

### Android

`cargo apk build --lib --release`（NDK 27.2、JDK 17、API 35、`aarch64-linux-android`、
`android-activity` 0.6 后端、wgpu 30 上的 Skia）**构建成功**：已签名的 APK 为 11.3 MB（未压缩库
31 MB），该目标的 clippy 检查无问题。唯一的障碍：release 构建需要签名密钥。**未验证执行**：
没有设备，也未安装模拟器。Slint 1.18.1 的 Android 后端代码显示通过 `InputConnection` 支持 IME
（处理预编辑）、长按弹出上下文菜单、在 `Choreographer` 上同步，但**没有 AccessKit 集成**
（TalkBack 将看不到任何内容）。

### iOS / iPadOS（调研，此处无法构建）

- Slint 官方文档描述了 iOS 移植（仅 Rust、winit + Skia 后端、Xcode + XcodeGen，目标
  `aarch64-apple-ios` 和 `-sim`）；它在 Slint 1.12（2025 年 6 月）中以“tech preview”形式出现，
  在 1.15 中得到增强（安全区域、虚拟键盘）；1.17 已在 App Store 上发布其查看器。1.18.1 确实包含
  iOS 代码（`ios/`：场景、虚拟键盘、剪贴板、动态字体大小、外观）。
- 官方模板是**单场景**的；没有提及 Pencil、Scribble、弹出层或系统菜单；VoiceOver 依赖
  `accesskit_ios` 0.1。
- 来源：<https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/ios/>、
  <https://slint.dev/blog/slint-1.12-released>、<https://slint.dev/blog/slint-1.15-released>、
  <https://slint.dev/blog/slint-1.17-released>，以及 `i-slint-backend-winit` 1.18.1 的代码
  （`ios/`，依赖 `accesskit_winit` 0.33 → `accesskit_ios` 0.1.2）。
- 结论：对于简单的应用可行，但**达不到 iPad 上 Notability 克隆产品的要求**（Pencil Pro、悬停、
  Stage Manager、应用间拖放、系统菜单、Scribble）。

### 许可证（Slint Royalty-free Desktop, Mobile and Web Applications License 2.0）

在 `LICENSES/LicenseRef-Slint-Royalty-free-2.0.md` 中读到的文本（来自 `slint` 1.18.1 crate）：

- §1 授予全球范围、免费且非独占的使用、修改和分发该软件的权利，“as part of a Desktop, Mobile, or
  Web Application”，平板电脑被明确视为“general-purpose mobile computer (mobile phone or
  tablet)”；
- §2（条件）：在主菜单可进入的“关于”界面中显示 `AboutSlint` 组件，**或**在公开网页上显示
  “Made with Slint”徽标（spike 已在其“关于”对话框中这样做了）；
- §3（限制）：不得用于嵌入式系统，不得单独分发 Slint，不得开发暴露 Slint API 的应用，不得移除
  许可证声明。

**结论：允许在桌面、移动和 Web 上分发专有商业应用，无需支付版税**，但须遵守署名要求。注意事项：
未来的 Dowze Note 插件 API 不得暴露 Slint 类型；许可证绑定到每个版本（不利的变更只会影响未来
版本）；如果需要支持，付费商业许可证（“Slint Software 3.0”）仍是可选方案。

## 按平台划分的提议决策

| 平台 | 选择 | 理由 |
|---|---|---|
| **macOS、Windows、Linux** | **A：Slint + Skia（wgpu）+ wgpu 画布** | 实测开销可忽略，具备 AccessKit、winit IME、原生菜单（macOS）、多窗口。丰富的触控笔输入直接从平台事件读取（winit 过滤器、Windows 上的 `WM_POINTER`）并传给画布，而不是 Slint。 |
| **iPadOS / iOS** | **B：SwiftUI/UIKit + Rust 核心（UniFFI）+ 位于 Metal `UIView` 中的 Rust/wgpu 画布** | Notability 的主要平台；需要 `coalescedTouches`/`predictedTouches`、高度角/方位角、Pencil Pro 的悬停和压力、Scribble、弹出层和系统菜单、Stage Manager、应用间拖放、成熟的 VoiceOver——Slint 1.18 均不提供这些能力。规划中预留的回退方案成为默认选择。 |
| **Android** | **有条件地选择 A**，以 B 作为回退 | Slint 可为 Android 构建并处理 IME，但 **1.18.1 的 Android 后端不支持 TalkBack**。第 1 阶段结束时的检查点：交付 TalkBack 支持（或由我们向 Slint/AccessKit 贡献，`accesskit_android` 在 winit 一侧已经存在）；否则使用 Jetpack Compose 外壳 + Rust 核心 + `SurfaceView` 中的画布。 |
| **Web / PWA** | **B-Web：Rust 编写的 DOM 外壳（Dioxus web 或 Leptos）+ wasm/wgpu 画布** | Slint Web 把所有内容绘制在 `<canvas>` 中：没有无障碍支持（0 个 ARIA 节点）、IME 为模拟实现、gzip 后 2.3 MB，且唯一可用的 GPU 引擎（FemtoVG-wgpu）最慢。DOM 能“免费”提供屏幕阅读器、IME、选择、自动填充和链接；画布仍是我们的 wasm（WebGPU，已验证 WebGL2 回退）。对 Dioxus 原型的批评针对的是用 SVG 绘制墨迹，而不是 DOM 外壳。 |

对架构的影响（§3.1）：外壳不再是“单一 UI”，而是两个（Slint 用于桌面和 Android，SwiftUI 用于
Apple 移动端）加一个 DOM 外壳。为限制成本：

1. 所有状态和界面逻辑都位于核心中（`nb-app`：视图模型、命令、工具栏偏好、预设——正是 spike 在
   Rust 侧的 `EditorState` 中保存的内容）；外壳只负责展示；
2. 画布、它的“页面内”弹出层（套索选择、手柄）以及浮动工具栏都可以在所有平台上由画布自行绘制，
   以保持相同的操作体验；
3. 一份唯一的界面规格（`docs/specs/ecrans/*.md`）供给三个外壳。

## 风险

| 风险 | 概率 | 应对措施 |
|---|---|---|
| Slint 的 `unstable-wgpu-30` API 随 wgpu 每个大版本而变更 | 高 | 固定 Slint（`=1.18.x`）和 wgpu 版本；只保留一个互操作模块（`canvas`） |
| 渲染引擎性能回退（参见 FemtoVG） | 中 | CI 中运行 `--bench` 基准 + `baseline`；默认使用 Skia |
| Android 上缺少 TalkBack | 高 | 第 1 阶段检查点；向上游贡献；回退到 Compose |
| 界面开发成本翻倍（Slint + SwiftUI + DOM） | 确定 | 共享 `nb-app` 核心、统一的界面规格、简单的组件 |
| Slint 之外的触控笔输入：Slint 与画布之间的焦点/手势冲突 | 中 | 画布接收平台的原始事件；Slint 只接收页面之外的事件 |
| wasm 体积（仅 Slint 外壳就有 gzip 后 2.3 MB） | 中 | 通过 B-Web 避免；仅画布要小得多 |
| 许可证：遗漏署名义务 | 低 | 在“关于”中加入 `AboutSlint`（spike 中已有）+ 在网站上展示徽标 |

## 回退方案

- 如果 Skia-wgpu 在某个桌面平台上出现问题：改用 Slint 的原生 Skia OpenGL/Metal（相同 API，不共享
  `wgpu::Texture`：通过共享纹理复制页面，或用 `set_rendering_notifier` 将页面渲染为底层）。
- 如果 Slint 在桌面端表现不佳（在讲述人/Orca 下的真实无障碍表现、CJK IME）：Windows 使用原生外壳
  （通过 `windows-rs` 的 WinUI），macOS 使用原生外壳（SwiftUI，已通过 Mac Catalyst/“Designed for
  iPad”为 iPad 编写），Linux 继续使用 Slint。
- Rust/wgpu 画布不依赖上述任何决策。

## 行动

1. 一有 Xcode 就在真实 iPad 上验证 B 骨架：SwiftUI 视图 + 承载 Rust 画布的 Metal `UIView`、
   Pencil（合并/预测）、测量延迟（spike S2）。
2. 在授予辅助功能授权的情况下，在 macOS（VoiceOver）、Windows（讲述人）和 Linux（Orca）上测试
   真实的无障碍表现（`spikes/s1-ui/README.md`，§ 无障碍）。
3. 在 Android 设备上运行 APK（延迟、IME、长按 → 菜单），并跟进 Slint 对 TalkBack 的支持。
4. 向上游（femtovg）报告每帧重建 wgpu 管线的问题。
5. 围绕 wasm 画布为 DOM Web 外壳（笔记库 + 工具栏）制作原型。

## 所有者最终决策（2026 年 11 月 13 日）：100% Rust

项目所有者选择了**所有平台统一使用 100% Rust**。因此 SwiftUI 和 Jetpack Compose 被排除。变化如下：

| 平台 | 界面 | 如何保留原生能力 |
|---|---|---|
| macOS、Windows、Linux | Slint + Skia（不变） | — |
| Web、PWA | Rust 编写的 DOM 外壳（不变） | — |
| **iPad、iPhone** | 通过 `objc2` / `objc2-ui-kit` crate **由 Rust 驱动 UIKit**（没有一行 Swift 或 Objective-C）；wgpu 画布置于用 Rust 编写的 Metal `UIView` 中 | 真正的 UIKit 控件（导航、弹出层、菜单、`UIPencilInteraction`、悬停、Scribble、拖放）→ 无需 SwiftUI 即可获得 VoiceOver、Stage Manager 和原生手感 |
| **Android** | Slint；如果第 1 阶段结束时仍不支持 TalkBack，则通过 `jni` 由 Rust 驱动原生 Android 视图 | 原生无障碍 |

影响：不再需要编写和测试互操作（FFI）代码，但只使用一种语言。iOS 外壳现在就可以编写并通过编译
检查（`cargo check --target aarch64-apple-ios`）；链接、签名和运行则要等待安装 Xcode。

## 第 1 阶段经验反馈（桌面外壳 `apps/dowze-note-desktop`，核心 `nb-app`）

第 1 阶段验证了桌面端选定的方案（Slint 1.18 + wgpu 上的 Skia，`nb-render` 画布置于共享纹理中）。
获得的经验对其他外壳也有用：

* **核心 / 外壳分离**：所有界面逻辑（笔记库、编辑器、工具栏、模态/弹出层/面板互斥、相对缩放、
  有界最近项、成组撤销）都位于 `engine/crates/nb-app` 中，无需窗口即可测试（27 个测试）。Slint
  外壳只负责呈现简单结构和转发回调；未来的 UIKit 外壳（`objc2`）和 DOM 外壳将原样复用
  `nb-app`。随着“100% Rust”决策落地，`api::AppCore` 成为直接的 Rust API（UniFFI 变得不再必要）。
* **共享 wgpu 纹理**：`slint::Image::try_from(wgpu::Texture)` + 渲染通知器
  （`GraphicsAPI::WGPU30` 提供 Slint 的 `Device` / `Queue`）在 Skia 和 FemtoVG 下都能工作。限制：
  在 Skia 下，`Window::take_snapshot` **不包含**导入的纹理（截图中页面为空）；因此脚本截图使用
  FemtoVG（`DOWZE_NOTE_RENDERER`）。屏幕锁定：不产生任何画面，外壳在截图前自行渲染各面板。
* **触控笔**：Slint 的 `PointerEvent` 不携带压力、倾斜或指针类型。在 macOS 上，一个在 winit 之前
  安装的本地 `NSEvent` 监视器（`objc2-app-kit`）提供这些信息；在 Windows 上需要为 `WM_POINTER`
  子类化窗口（尚未完成）。位置仍是 `TouchArea` 的位置（与页面坐标相同）。
* **文本**：在叠加于文本块之上的 Slint `TextInput` 中输入（原生 IME，已验证重音），
  diff → `nb-model` op；非编辑状态下，字段变为透明，画布绘制由 `nb-text` 排版的富文本（通过
  `TextLayerProvider` 获取字形轮廓）。因此编辑期间字段显示的是纯文本：对正在编辑的文本进行
  富文本渲染将需要一个由 `nb-text` 自身绘制的字段（光标、选择、通过 `winit` 的 IME 预编辑）。
* **Slint 陷阱**：在两个面板中复制的 `for`（共享视图）必须按自己的面板过滤，否则不可见元素会
  获取键盘焦点；如果重新创建 `TextInput` 的模型，焦点会丢失（应就地更新 `VecModel`）；数字和
  符号菜单键要写成字符串（`@keys(Control + "0")`）；`Control` 在 macOS 上表示 ⌘，在其他平台上
  表示 Ctrl，因此 Windows 专用快捷键（Ctrl+Y）目前还无法区分。
* **多窗口**：每个窗口都是一个 `StoreClient`，属于同一个 `StoreServer`（唯一的 SQLite 写入者）；广播
  （`OpsAppended`、笔记库变更）通过每 150 ms 轮询来同步各窗口。
* **依赖**：`nb-text`（parley 0.13）和 Slint（parley 0.11）引入两个版本的 `icu_segmenter`；在外壳
  的工作区中运行 `cargo update` 就足以找到兼容组合。每次升级 Slint 版本时都要留意。
* **三个外壳共用同一核心**：`nb-app` 可编译到 `wasm32`（单线程存储 `store::local`、通过异步重放
  生成缩略图、在画面之外泵送的、不阻塞的 PDF 背景瓦片）；Web 外壳不再需要门面层。存储 trait 仍
  是同步的（内存读取）；慢速持久化通过一个变更队列完成，可由 worker 写入。`AppCore` 的 API 也
  覆盖 UIKit 外壳的需求（笔记库命令、滚转角、估算属性的修正、内容边距、编辑时用于 `UITextInput`
  的文本几何信息）。
* **此处未验证**：Skia 的屏幕显示（阶段期间会话锁定；spike 基准显示 60 帧/秒）、真实压力（没有
  数位板）、亚洲语言 IME 组合输入、Windows/Linux 编译（委托给 CI 作业 `dowze-note-desktop`）。

## Android 附录（2026 年 11 月 14 日）：Slint + Rust 无障碍桥接（混合方案）

**决策**：Android 继续使用 **Slint 1.18**（与桌面相同的 `.slint` 界面，放在移动窗口中），并配以
**用 Rust 编写的 TalkBack 桥接**：Slint 元素树 → AccessKit → `accesskit_android`。不使用原生
Android 视图。外壳：`apps/dowze-note-android`。

### 已确认事实

| 问题 | 结论 | 来源 |
|---|---|---|
| Slint 是否支持 TalkBack？ | **不支持。** `i-slint-backend-android-activity` 1.18.1（最新发布版本，2026 年 9 月 21 日）没有任何 AccessKit 依赖或代码；`master` 分支也没有（`internal/backends/android-activity/Cargo.toml`：只有 jni、ndk、android-activity）；该问题上没有未关闭的 issue | crates.io 注册表、源代码、GitHub |
| 是否存在 AccessKit Android 适配器？ | **存在**：`accesskit_android` 0.9.1（2026 年 10 月 25 日，MIT/Apache-2.0）。`InjectingAdapter` 安装 `AccessibilityDelegate` + `AccessibilityNodeProvider`，作用于已有的 `View`；所需的 Java 类（`dev.accesskit.android.Delegate`，由 AccessKit 项目编写的 70 行代码）以**预编译**形式提供（`classes.dex`，`embedded-dex` 功能），并加载到内存中 | crate 代码 |
| 能否在不用 winit 后端的情况下读取 Slint 的无障碍树？ | **可以**：公共 API `ElementHandle`（`i-slint-backend-testing` 1.18.1）遍历任意窗口的元素（角色、标签、值、描述、勾选/展开/选中/启用状态、边界、绝对几何），并触发其无障碍操作（默认、增加、减少、值）；需要 Slint 编译器的调试信息（`with_debug_info(true)`） | crate 代码 |

### 实现与验证（API 35 模拟器，1600×2560 平板）

* `apps/dowze-note-android/crates/dowze-note-android/src/a11y.rs`：每 300 ms，且仅在指纹变化时，
  遍历 Slint 树 → `dowze_note_android_core::a11y::build_tree`（按阅读顺序排列的扁平 AccessKit
  树，已在宿主上测试）→ `InjectingAdapter::update_if_active`（作用于 `NativeActivity` 的
  *decor view*）。TalkBack 的操作（激活、增加、值）回到 Slint 线程
  （`invoke_from_event_loop`）；触摸探索产生的悬停事件到达原生输入队列而不是视图，会被重新转发
  给视图（`dispatchGenericMotionEvent`）。
* **已验证**：`uiautomator dump`（读取与 TalkBack 相同的 `AccessibilityNodeInfo`）列出了 Dowze
  Note 的树：笔记库上有 30 个节点（“设置”、“新建”、“排序方式”按钮，“搜索笔记和文件夹”字段、
  集合列表项等），带有 Android 类（`Button`、`EditText`、`ListView`……）和正确的边界。静态文本
  通过 AccessKit 的 value 传递（AccessKit 的约定，在第一次测量后修正）。TalkBack
  （`com.google.android.marvin.talkback`）存在于 `google_apis` 镜像中；TalkBack 测试本身的状态见
  `apps/dowze-note-android/README.md`。
* 按几何关系构建层级树（每个元素挂在其中心所在的最小容器——列表、列表项、组、地标——之下），
  移除重复项（重复其按钮标签的文本、输入字段的内部字段），身份与位置无关（滚动不会改变节点）。
  在开启 TalkBack 的情况下验证：触摸探索后双击可激活目标元素。仍未解决的限制：没有实时区域播报。
  等 Slint 的 Android 后端具备 AccessKit 集成后应将其替换（将向上游提出：该桥接很小，并遵循
  Slint 的 winit 适配器）。

### Android 的要求及如何在 100% Rust 下满足

平台要求五个 Java 类：一个接收 `onActivityResult` / `onRequestPermissionsResult` /
`onNewIntent` 的 Activity（`NativeActivity` 会丢失这些回调）、录制的**前台服务**
（`foregroundServiceType="microphone"`）、用于共享表单的 `ContentProvider`（替代 AndroidX
`FileProvider`）、用于向 UI 线程投递的 `Runnable`，以及预测性返回回调。**没有一个是用 Java
编写的**：`dexgen` crate（Rust，约 600 行）直接根据 `dowze_note_android_core::jclasses` 表生成
DEX 字节码；所有方法体都是 Rust `native` 方法，在 `JNI_OnLoad` 中注册，只有三个简单方法体以
字节码形式生成（`super.<init>()`、`System.loadLibrary`、`return true`）。已验证：`dexdump`
接受该文件，ART 从 Activity 的静态初始化器中加载类和库。APK 中仅有的 Java 代码：Slint 的文件
（`SlintAndroidJavaHelper`，由其 `build.rs` 编译，因此构建时需要 JDK 17）和 AccessKit 的
`Delegate`——两者均为第三方，采用兼容许可证。

### 触控笔输入

Slint 的 `PointerEvent` 既不携带压力也不携带倾斜，而且在 Android 1.18 上，`TouchArea` 在
`pointer-event` 中接收不到触摸的移动。因此 Slint 的 Android 后端随附三个小补丁
（`apps/dowze-note-android/vendor/`）：对每个原始 `MotionEvent` 的钩子（压力、`AXIS_TILT`、方向、
工具类型、历史采样、悬停、触控笔按钮）、滚轮（上游为 `todo!()`，会崩溃）、wgpu 后端选择。从画布
上开始的手势的移动由该钩子发送给编辑器。

### 系统返回与软件键盘

* 预测性返回（Android 13+）：`enableOnBackInvokedCallback` 和第五个生成的类
  `BackCallback implements OnBackInvokedCallback`，仅在 Dowze Note 有需要关闭的表面或需要离开的
  界面时注册；Android 13 之前，在返回键上安装钩子（修补 Slint 后端）。顺序：表单、弹出层、页面
  管理器、搜索、文本编辑、编辑器 → 笔记库；在笔记库中让系统关闭应用。
* 画布输入：共享编辑器的隐藏字段在每个字符后清空，Android 键盘（Gboard）跟不上。移动窗口有自己
  的隐藏字段，保留其文本；Rust 重放差异（先删除再插入）——包括组合输入、自动更正和重音。将来，
  同样的逻辑也可用于桌面和 iPad。

### 转录、识别与一个 Slint 模型陷阱

* 转录：CPU 上的 whisper.cpp（CMake + NDK），模型在首次使用时下载；识别：通过 rten（纯 Rust）
  运行的 PP-OCRv5，模型在运行时下载——既不用 ML Kit（专有 Java），也不用系统 API（Android 没有
  手写识别 API）。已在模拟器上验证（句子被转录，手写内容转换为文本）。
* 发现的陷阱：替换 Slint 模型（`set_*(ModelRc::new(…))`）会重新创建重复元素；正在其中一个元素上
  进行的按压会丢失。Android 外壳现在只有在模型内容变化时才替换模型。**桌面外壳存在同样的模式**
  （`push_editor`，位于 `apps/dowze-note-desktop/src/window.rs`）：用鼠标时点击很短，能通过，但在
  Windows 或 Linux 的触摸屏上就会暴露于该问题。

* 图形编辑器：移动端表单复用全局 `Rg`（来自
  `apps/dowze-note-desktop/ui/recognize.slint`）以及 nb-app 的命令（`PreviewGraph`、`InsertGraph`、
  `UpdateGraph`、`GraphFromSelection`、
  `RotateGraph`）；只有布局不同（平板上为双列卡片，手机上为堆叠的全屏）。
* 版本中不再有任何 `/data/local/tmp` 下的路径：没有 `getFilesDir()` 时，应用会显示错误，而不是
  写入共享文件夹。

### 影响

* Android 共享桌面的界面（笔记库、编辑器、工具栏、弹出层、页面、学习、音频）；只有手机的紧凑
  笔记库、操作表和设置是 Android 专有的（`apps/dowze-note-android/ui/mobile.slint`）。
* 主要风险：依赖 Slint 的内部测试 API（`ElementHandle`）和打过补丁的后端；应对措施：固定 Slint
  版本（`=1.18.1`），并将补丁提交给上游。
