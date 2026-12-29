# Spike S1 — Slint 界面 + wgpu 画布

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

一次性原型，回答 `docs/PLAN_PRODUCTION.md` §3.2 中的问题：能否在所有目标平台上，用
Slint 编写 Dowze Note 的全部“chrome”，围绕自研的 wgpu 画布来构建？决策记录在
[`docs/adr/ADR-001-interface.md`](../../docs/zh-CN/adr/ADR-001-interface.md)。

独立的 Cargo workspace（排除在根 workspace 之外），不依赖 `engine/`。画布
（`src/canvas.rs`）刻意保持最小：动画“纸张”背景 + 抗锯齿胶囊
笔画（单次实例化绘制，兼容 WebGL2）。它不是 `nb-render`。

## 内容

| 文件 | 作用 |
|---|---|
| `ui/theme.slint` | “Dowze Note”视觉标识（原创）：暖色纸张中性色、青色墨迹强调色、10 px 圆角；图标表 |
| `ui/widgets.slint` | 可获得焦点的图标按钮（Tab、空格/回车、焦点环、AccessKit 角色/标签）、文本按钮、模态对话框（Escape）、颜色圆点 |
| `ui/state.slint` | 与 Rust 共享的结构和全局对象（`Library`、`Editor`、`Dialogs`） |
| `ui/library.slint` | 笔记库：侧边栏（集合、可折叠分隔栏、带颜色/表情符号/计数的主题、拖放区域）、带缩略图的笔记网格/列表、搜索、排序菜单（`PopupWindow`）、上下文菜单（`ContextMenuArea`）、每个笔记上的 `DragArea` |
| `ui/editor.slint` | 编辑器：顶部栏、浮动工具箱（可拖动，可停靠左侧/右侧/底部）、样式托盘、笔的弹出面板（14 × 5 网格、14 档滑块、样式）、页面 = wgpu 图像 + 文本框、分屏视图、自定义列表（拖动重新排序、复制、隐藏） |
| `ui/app.slint` | 主窗口（菜单栏、界面、包括 `AboutSlint` 在内的对话框）和 `NoteWindow`（第二个窗口） |
| `src/lib.rs` | 逻辑（模型、工具、预设、撤销）、wgpu 互操作（`set_rendering_notifier` + `Image::try_from(wgpu::Texture)`）、测量、Web/Android 入口 |
| `src/canvas.rs` | 页面的 wgpu 渲染 |
| `src/metrics.rs` | 统计（帧间隔、CPU、延迟） |
| `src/shots.rs` | `--shots <dossier>`：录制 PNG 截图的脚本化流程（`Window::take_snapshot`） |
| `src/bin/baseline.rs` | 基准：同一个画布放在无 UI 的 winit + wgpu 窗口中 |
| `tests/a11y.rs` | 使用 Slint 测试后端审计无障碍树 |
| `assets/icons/` | 来自 [Lucide](https://lucide.dev) 的图标 1.72.0（ISC 许可，`LICENSE-lucide.txt`） |
| `web/index.html`, `build-web.sh` | Web 目标 |

## 运行

前置条件：Rust ≥ 1.92。Slint 的 Skia 引擎在首次构建时会下载预编译二进制文件
（`skia-bindings`）。

### macOS / Windows / Linux

```sh
cargo run --release                          # 应用程序
cargo run --release -- --editor --split      # 直接进入编辑器，分屏视图
cargo run --release -- --bench 6             # 自动测量（JSON 输出到 stdout）
cargo run --release -- --bench 6 --ui-anim   # 同上，带动画录制指示器
cargo run --release -- --bench 6 --stress 2000
cargo run --release -- --exit-after-first-frame   # 到第一帧的时间
cargo run --release -- --shots /chemin/captures   # 脚本化 PNG 截图
cargo run --release --bin baseline -- 6      # 无 UI 的 winit + wgpu 基准
DOWZE_NOTE_RENDERER=femtovg-wgpu cargo run --release --features femtovg -- --bench 6   # 另一种引擎
SLINT_EMIT_DEBUG_INFO=1 cargo test --test a11y -- --nocapture   # 无障碍审计
```

交互：点击笔记 → 编辑器；把笔记拖到主题上；右键 → 上下文
菜单；主题旁的“+” → 模态对话框；在编辑器中，点击当前工具
（钢笔、铅笔、荧光笔）打开其弹出面板；⋮⋮ 手柄移动工具箱（在
边缘附近释放即停靠）；工具箱的设置图标打开自定义；文本工具 →
在页面中点击创建文本框；“✦”在左下角显示渲染统计。

### Web（wasm）

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130   # 与 Cargo.lock 相同的版本
./build-web.sh                                      # → dist-web/
python3 -m http.server 8092 --bind 127.0.0.1 -d dist-web
# http://127.0.0.1:8092/         有 WebGPU 时
# http://127.0.0.1:8092/?webgl   隐藏 WebGPU → 回退到 WebGL2
```

### Android

```sh
cargo install cargo-apk          # 或 cargo binstall cargo-apk
rustup target add aarch64-linux-android
export ANDROID_HOME=~/Library/Android/sdk
export ANDROID_NDK_ROOT=$ANDROID_HOME/ndk/27.2.12479018
export JAVA_HOME=/usr/local/opt/openjdk@17      # Slint 的 Android 后端需要 javac
export CARGO_APK_RELEASE_KEYSTORE=~/.android/debug.keystore CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
CARGO_TARGET_DIR=target-android cargo apk build --lib --release
# → target-android/release/apk/dowze-note-s1-ui.apk；连接设备后运行 cargo apk run --lib --release
```

### iOS / iPadOS

未构建：spike（技术验证）的机器没有 Xcode。官方路径（Slint “iOS”文档）：
`rustup target add aarch64-apple-ios aarch64-apple-ios-sim`、`cargo build --target aarch64-apple-ios`，
然后是由 XcodeGen 生成的 Xcode 工程（`project.yml`），它在脚本
阶段调用 cargo。支持状态见 ADR。

## 结果

机器：MacBook Pro Intel i9-9880H（16 线程）、AMD Radeon Pro 5500M（Metal）、Retina 屏幕
2560 × 1640 缩放 2、60 Hz、macOS 26.6。与其他同时编译的 agent **共享机器**
（负载均值在 5 到 60 之间）：比较是在相同条件下
交替进行的。

### 画布之外的 UI 开销（`--bench 6`，250 Hz 合成输入，release）

测量项：两帧之间的*间隔*；*每帧 CPU* = 从 `BeforeRendering` 到
`AfterRendering`（画布 + Slint UI，不含垂直同步等待和呈现）；*输入 → 帧* = 从输入事件
（在 winit 过滤器或注入处打时间戳）到显示该事件的帧结束
（提交；合成与显示会再增加 1–2 帧，所有配置相同）。

| 配置 | 帧/秒 | 每帧 CPU p50 / p95 | 画布 p50 | 输入 → 帧 p50 / p95 / p99 |
|---|---|---|---|---|
| winit + wgpu 基准（`baseline`） | 60.0 | 0.61–0.63 / 0.82–0.86 ms | — | 16.5 / 17.0 / 17.3 ms |
| Slint 1.18.1 + **Skia（wgpu）** | 60.0 | 0.87–0.90 / 1.2 ms | 0.30 ms | 15.6 / 17.0 / 17.5 ms |
| Slint + Skia，UI 有动画（`--ui-anim`） | 60.0 | 0.92 / 1.1–1.3 ms | 0.32 ms | 15.6–16.3 / 16.9 / 17.6 ms |
| Slint + FemtoVG（wgpu），负载 ≈ 5 | 60.0 | 13.6 / 14.2 ms | 0.21 ms | 16.5 / 17.2 / 22 ms |
| Slint + FemtoVG（wgpu），负载 ≈ 20–50 | 41–47 | 18–26 / 20–31 ms | 0.4–0.5 ms | 21–29 / 24–37 / 33–55 ms |

winit → Slint `TouchArea` 回调的传递：0.03–0.04 ms（p95 0.06 ms）。

解读：使用 Skia 时，Slint 每帧增加约 0.3 ms 的 CPU 开销，且没有延迟。FemtoVG-wgpu
每帧都会重建其 `RenderPipeline`（`sample` 剖析：`femtovg::renderer::wgpu::
CommandToPipelineAndBindGroupMapper::update_renderpass` → `create_render_pipeline` → naga → MSL），
因此每帧 13–20 ms：应避免；可惜它是 Slint 在 Web 上唯一的 GPU 引擎。

### 启动（`--exit-after-first-frame`，release，热启动）

| | 第一帧（从 `main` 开始） | 完整进程 |
|---|---|---|
| winit + wgpu 基准 | 0.52–0.69 s | — |
| Slint + Skia | 0.90–0.94 s | 0.97–1.01 s |
| Slint + FemtoVG | 0.84–1.03 s | 0.92–1.12 s |

全新二进制文件的首次启动：2–5 s（Metal 缓存和系统检查）。
主要部分是 wgpu/Metal 初始化；Slint 增加约 0.3 s（字体、场景、AccessKit）。

### 体积

| 产物 | 大小 |
|---|---|
| macOS x86_64 release（Skia），未 strip / 已 strip | 27.9 MB / 22.0 MB |
| macOS x86_64 release（FemtoVG） | 23.6 MB |
| `baseline` | 6.3 MB |
| Web `dowze_note_s1_ui_bg.wasm`（`opt-level = "z"`、LTO、strip、不使用 `wasm-opt`） | 6.66 MB，**gzip 后 2.27 MB**；JS 163 KB |
| Android APK arm64（release，Skia） | 11.3 MB（`.so` 未压缩 31 MB） |

### 已验证的功能

macOS（`--shots` 脚本化截图 + 测量）：

- UI 中的 wgpu 画布：`slint::Image::try_from(wgpu::Texture)` 在 `BeforeRendering`
  中使用同一个 `Device`/`Queue` 渲染，纹理在调整大小时按屏幕缩放重建（高 DPI
  清晰）；分屏视图 = 两个纹理；第二个窗口 = 自己的渲染引擎；
- 笔记库、排序、搜索、网格/列表、把笔记拖到主题上（`DragArea`/`DropArea`，
  计数更新）、模态对话框、笔的弹出面板、自定义、浅色/深色；
- 键盘：Tab 遍历按钮（焦点环）、空格/回车激活、方向键调整
  粗细滑块、Escape 关闭面板；在 `LineEdit` 和文本框中输入；
- IME：winit 将预编辑文本传给 Slint 的 `TextInput`（死键和 CJK 由
  winit 后端处理；因缺少交互式会话而未手动测试）；
- 菜单：`MenuBar` 变为 macOS 原生菜单栏；右键使用 `ContextMenuArea`。

Web（应用的浏览器面板，Chromium）：渲染正确，WebGPU（`BrowserWebGpu`）和
WebGL2 回退（`Gl`，ANGLE Metal）均已验证；指针笔画、弹出面板、键盘搜索 ✔。局限：
**没有无障碍节点**（DOM 只包含 `<canvas>`；0 个 ARIA 属性）；IME 是
模拟的（`wasm_input_helper.rs` 将组合输入重放为按键），并且测试中通过
`insertText` 插入文本未成功；没有表情符号（wasm 中没有系统字体）。
测试期间浏览器面板被隐藏（requestAnimationFrame 变慢）：没有 Web
性能测量。

Android：**APK 可以构建**（`cargo apk build --lib --release`，冷构建 8 min 50 s；
基于 wgpu 30 的 Skia、`android-activity` 0.6、通过 `InputConnection` 的 IME、
`aarch64-linux-android` 的 clippy 无警告）。唯一障碍：`cargo apk` 在 release 下需要
签名密钥（变量 `CARGO_APK_RELEASE_KEYSTORE*`，这里使用调试密钥）。**未执行**：没有
连接设备，也没有安装模拟器和 x86_64 系统镜像（需要
`sdkmanager "emulator" "system-images;android-35;google_apis;x86_64"` 以及
`x86_64-linux-android` 构建）。Slint 1.18.1 的 Android 后端**没有 AccessKit 集成**（TalkBack 无声）。

### 无障碍

- Slint 根据 `accessible-*` 属性构建 AccessKit 树。测试
  `tests/a11y.rs` 遍历这棵树（笔记库、编辑器、自定义面板）、统计
  角色、检查没有任何交互元素缺少标签，并通过无障碍默认操作激活
  “新建笔记”（与 VoiceOver 一样）。结果（✔ 通过）：

  | 界面 | 可访问节点 | 角色 |
  |---|---|---|
  | 笔记库 | 111 | 24 个列表项（集合、主题、笔记）、7 个按钮、1 个列表、1 个文本字段、`navigation` 和 `main` 地标、55 段文本、21 个图像 |
  | 编辑器 | 29 | 20 个按钮（工具、顶部栏、托盘）、2 个分组、1 个字段（标题） |
  | 自定义 | 112 | 49 个按钮（复制/隐藏/手柄）、12 个列表项、3 个分组 |

  没有任何交互元素缺少标签；通过无障碍操作激活“新建笔记”确实能打开编辑器。
  在正式产品中需要修正：缩略图和装饰性图标会显示为 21 个没有标签的 `Image`
  节点（需要设置 `accessible-role: none`），并且 `PopupWindow` 的内容
  只有在打开时才会出现在树中。
- 通过 macOS API（`AXUIElement`）控制：此处不可行，终端未获得辅助功能
  授权（`AXIsProcessTrusted() == false`）。要做的话：系统设置 › 隐私 ›
  辅助功能，允许终端，然后使用 Accessibility Inspector（Xcode）或 VoiceOver（⌘F5）。
- 发现的弱点：角色在编译期固定（`accessible-role` 必须是
  常量）；画布中绘制的元素（笔画、选区）将需要暴露自己的
  子树 —— Slint 对图像不允许这样做。

### 触控笔输入

Slint 的 `PointerEvent` 不携带压力、倾斜，也不携带合并或预测的
采样。spike（技术验证）通过 `slint::winit_030::WinitWindowAccessor::
on_winit_window_event` 读取原始事件（延迟打时间戳）：这是桌面端
应采用的方式；画布应从平台而非 Slint 获取输入。

### 许可

Slint 依据 *Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0*
使用（文本位于 `slint` 1.18.1 crate 的 `LICENSES/` 中）。在 spike（技术验证）中已满足条件：
“关于”对话框中的 `AboutSlint` 组件（设置 › 齿轮，或帮助菜单）。分析见 ADR。

## 截图

`captures/`（缩小到 1280 px，由 `--shots` 使用 Skia 生成）：浅色笔记库、
把笔记拖放到“想法笔记本”后（计数 1 → 3）、模态对话框、笔的弹出面板、
已输入文本的文本框、深色分屏视图、工具箱自定义、
深色笔记库、带 `AboutSlint` 的“关于”。

## spike（技术验证）的已知局限

- 每个指针只有一条笔画，无压力；荧光笔绘制在墨迹上方。
- 工具箱在自定义面板中重新排序，而不是直接在工具栏中。
- 第二个窗口的主题是独立的（Slint 的全局对象按窗口划分）。
- 顶部栏布局不适用于窄窗口（< 900 px）。
- 新文本框的自动获取焦点（Slint 计时器）不起作用：必须
  点击该文本框（Slint 无法从外部对重复元素调用 `focus()`）。
- 端口 8092 用于 Web 测试；测试后服务器已停止。
