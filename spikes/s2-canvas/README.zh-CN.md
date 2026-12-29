# Spike S2 — wgpu 画布 + 触控笔输入（macOS 与 Web）

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

一个使用 winit + wgpu 的小型应用，通过 `nb-ink` 和 `nb-render` 在 Letter 页面上书写。目标（PLAN §4，阶段 0）：验证平滑 → 预测 → 轮廓 → 曲面细分 → GPU 的链路、输入 → 画面延迟，以及每页 10 000 条笔画的持续表现。

独立的 Cargo 工作区（自有 `[workspace]`），通过路径依赖引擎的 crate。始终使用 `CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-ink` 构建。

## 启动

```sh
export CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-ink
cd ~/Desktop/Notability-Rust/spikes/s2-canvas

cargo run --release                       # macOS 窗口（无 vsync 呈现，MSAA ×4）
cargo run --release -- --stress --replay  # 10 000 条笔画 + 合成回放，关闭时输出统计
cargo run --release -- --vsync --direct   # vsync；不使用瓦片缓存（对比）
cargo run --release -- bench              # 无窗口基准，确定性（见下文）
cargo run --release -- bench --replay s2-recording.txt   # 回放一个录制文件
cargo run --release -- golden             # （重新）写入 golden/*.png
cargo test --release                      # 与磁盘上的 golden/*.png 比较 + 录制格式

./build-web.sh                            # wasm + wasm-bindgen → web/pkg
cd web && python3 -m http.server 8091     # http://localhost:8091/  (?webgl, ?stress, ?replay)
```

工具：`cargo install wasm-bindgen-cli --version 0.2.130`（与 `wasm-bindgen` crate 版本相同）。未安装 `wasm-opt`（binaryen）：下表中的大小为未经链接后优化的结果。

## 键盘（无工具栏）

| 按键 | 操作 |
|---|---|
| 1 … 9 | 钢笔 · 圆珠笔 · 铅笔 · 书法笔 · 荧光笔 · 虚线 · 点线 · 胶带 · 激光 |
| E / ⇧E（或 0） | **精确**部分橡皮擦（轮廓相减）/ 整笔橡皮擦（松开前以 30 % 预览，优先级：荧光笔 > 胶带 > 墨迹） |
| L | 套索：圈选以选中，拖动内部以移动（一步撤销） |
| （按住） | 用笔绘制后保持 400 ms：识别为完美形状（K：禁用） |
| U / A | 放置 / 移除直尺（从边缘附近开始的笔画会沿着它）/ 角度对齐到下一个 45° |
| z | 缩放视图：页面上的取景框，底部放大的面板；每笔结束后自动前进 |
| W | 布局：单页 → 三页堆叠 → 无限白板 |
| [ ]（或 − +） | 上一个 / 下一个粗细档位（共 14 档；橡皮擦时为橡皮擦尺寸） |
| C | 下一个颜色（16 色紧凑调色板） |
| S | 稳定 0 → 0,3 → 0,6 → 1,0 |
| P | 预测开/关 |
| G | 纸张：空白 → 横线 → 网格 → 点阵 |
| T | 加载 / 移除 10 000 条笔画的压测页面 |
| R | 开始 / 停止录制（原生：写入 `s2-recording.txt`） |
| Y | 回放上一次录制（或合成录制，涵盖所有笔型） |
| ⌘Z / ⌘⇧Z | 撤销 / 重做（间隔 < 1 s 的笔画合并；一次擦除 = 一步） |
| 滚轮、触控板 | 滚动；⌘/Ctrl + 滚轮或双指捏合：缩放；F：整页 |
| 空格 + 拖动、鼠标中键 | 手动平移 |
| H | HUD（条形：帧时间绿色/橙色/红色，延迟蓝色，16,7 ms 标记） |
| D | 瓦片开/关 · I：打印直方图 · Esc：清空页面 |

## 输入

* **macOS（winit）**：鼠标/触控板，无压力（测试用的 Mac 没有数位板）；时间戳 = 事件接收时刻。
* **Web**：直接读取 `PointerEvent`（web-sys）：`pressure`、`tiltX/tiltY` 或 `altitudeAngle/azimuthAngle`、`twist`、**`getCoalescedEvents()`** 和 **`getPredictedEvents()`**（Web 参考实现忽略它们）、`setPointerCapture`、`touch-action: none`。时间戳 `event.timeStamp`（与 `performance.now()` 同一时钟）。有 WebGPU 则使用 WebGPU，否则使用 WebGL2，其上下文由我们在 wgpu 之前以 **`desynchronized: true`** 创建。
* **iOS**：`src/ios_input.rs`（`cfg(target_os = "ios")`）——`UITouch` → `InputSample` 转换（压力 / `maximumPossibleForce`、高度、方位角、滚转、估计属性）以及视图 `DowzeNoteInkView`（用 objc2 `define_class!` 实现的 `UIView` 子类），负责传递合并与预测的事件。已通过 `cargo check/clippy --target aarch64-apple-ios` 验证；从未链接或运行（没有 Xcode）。
* **回放**：文本录制（`d|m|u|p t x y pression altitude azimut`）；合成录制模拟 240 Hz 的触控笔，每个事件带 2 个预测采样。

## 测量

机器：MacBook Pro Intel i9 + Radeon Pro 5500M，macOS 26，60 Hz 屏幕。**与其他正在编译的代理共享**（平均负载 15 至 170）：绝对数字偏悲观，且每次运行会有波动。

### 原生，无窗口基准（`bench`，Metal，MSAA ×4，2388 × 1668 px = iPad Pro 11 英寸）

在**空闲机器**上重新运行（平均负载 2 至 4）。帧时间 = CPU + 等待 GPU 完成。

| 场景（10 000 条笔画） | p50 | p95 | p99 |
|---|---|---|---|
| 整页，瓦片已缓存 | 1,1 ms | 1,2–1,7 ms | 5 ms |
| 不使用瓦片（全部重绘） | 3,5–4,5 ms | 4,9–6,6 ms | 6–8 ms |
| 200 % 滚动 | 1,5–1,8 ms | 2,1–2,2 ms | 5,4–5,9 ms |
| 连续缩放 ×1→×3→×1 | 1,4–1,6 ms | 3,5–4,1 ms | 6,1–6,6 ms |
| **在上方回放书写（120 Hz）** | **1,5 ms** | **2,4 ms** | 3,0 ms |
| 其中实时笔画网格化（CPU） | 0,04 ms | 0,10 ms | 0,16 ms |
| **输入 → 画面就绪**（含等待下一个 120 Hz 帧） | **5,7 ms** | **9,6 ms** | 9,9 ms |
| 35 % 下重新渲染瓦片：LOD / 完整 | 2,3 / 5,9 ms | — | — |
| 精确橡皮擦，260 pt 划过（≈ 145 条笔画被切开） | 130 ms | 220 ms | — |

* 压测页面加载：1,3–1,8 s（134–185 µs/笔画）；GPU 106 MB；`EncodedCenterPath` 6,5 MB（664 B/笔画）。
* 281 个采样的笔画：轮廓 + 曲面细分 0,21–0,25 ms。
* 压缩：每两条笔画删除一条 → 51 次压缩，92,7 → 46,6 MB，67 ms。
* 之前在高负载机器上的运行（负载 15 至 170）：书写 p50 4,9 / p95 8,4 ms。

### 原生，带窗口

应用能够打开（Metal、`Bgra8Unorm`、`AutoNoVsync` 呈现、帧延迟 1），但从本会话启动时，其窗口一直处于**隐藏**状态（macOS 将其报告为不可见；此时 wgpu 不提供 drawable）：因此输入 → 呈现延迟**无法在窗口内测量**。需在前台重新测试：`cargo run --release -- --stress --replay --quit-after 50` 会在关闭时打印直方图。

### Web（内置面板的 Chromium，同一台 Mac，60 Hz）

延迟 = `PointerEvent.timeStamp` → `requestAnimationFrame` 回调中 `present()` 返回（不包含浏览器合成，≈ +1 帧，也不包含屏幕扫描）。

| 配置 | 延迟 p50 | p95 | p99 | 帧（CPU）p50 / p95 |
|---|---|---|---|---|
| WebGPU，在 10 000 条笔画上回放 | 9,3 ms | 17,0 ms | 505 ms¹ | 0,40 / 0,60 ms |
| WebGL2（ANGLE/Metal，`desynchronized`），回放 | 9,2 ms | 16,7 ms | 17,8 ms | 0,70 / 1,1 ms |

¹ 回放开始时的尖峰，此时浏览器面板处于隐藏状态（rAF 被降频）。

* wasm 中的压测页面：2,7 s，GPU 106 MB。
* 大小：`s2_canvas_bg.wasm` **3,11 MB**，使用 gzip -9 为 **1 067 KB**（含阶段 1（`i_overlay`、`nb-model`））；在 spike S2 时为 2,83 MB / 973 KB（`wasm-release` 配置，opt-level s，LTO，不含 `wasm-opt`）。
* 通过截图进行目视验证：用真实鼠标在正确位置绘制的笔画、10 000 条笔画的页面、在 WebGPU 和 WebGL2 中回放所有笔型（荧光笔位于墨迹下方）。

## 参考图像（`golden/`）

离屏渲染（Metal，MSAA ×4，`Rgba8Unorm`），由 `cargo test` 比较（差异超过 24 个色阶的像素不超过 0,5 %）。共 28 张图像，均已检查。

| 文件 | 内容 |
|---|---|
| `fountain.png`, `detail_fountain.png` | 钢笔：压力、粗细渐变、连笔环（×3、×8） |
| `ballpoint.png`, `detail_check_ballpoint.png` | 圆珠笔（Desktop 速度规律），尖角 |
| `calligraphy.png`, `detail_calligraphy.png` | 30° 平头笔尖；螺旋中心无孔 |
| `pencil.png` | 铅笔：颗粒 0,15–0,5，压力 → 不透明度，斜向排线 |
| `highlighter.png` | 墨迹下方的半透明荧光笔，横线纸 |
| `dash.png`, `dots.png` | 虚线 2w/1w 方形端点，点 2w |
| `eraser.png` | 中心线切割（阶段 0） |
| **`eraser_exact.png`** | 精确橡皮擦：边缘跟随橡皮擦，细橡皮擦在荧光笔上留下的两条细条，被切断的虚线，铅笔 |
| **`shapes.png`** | 带噪声的笔迹（浅蓝色）与识别出的形状：矩形、正方形、三角形、菱形、五/六/八边形、星形、圆形、椭圆（虚线边框）、直线、箭头；填充；直线荧光笔 |
| **`connectors.png`** | 正交、曲线、直线；锚点 `Auto`、分数、自由；端点：实心/空心三角形、箭头、实心/空心菱形、实心/空心椭圆；标签点 |
| **`selection.png`** | 虚线套索、选择框与控制柄、红色对齐参考线、旋转副本（步进 15°）和放大副本 |
| **`tools.png`** | 带角度刻度的倾斜直尺、吸附到边缘的笔画、尺寸 8,11 cm、面积 8,96 cm²、9 种胶带图案（最后一个显露）、激光点 |
| **`layout_paged.png`** | 三页堆叠（其中一页为横向），横线 / 网格 / 点阵纸张，40 % 缩放 |
| **`whiteboard.png`** | 无限白板，自适应点阵网格 |
| **`zoom_view.png`** | 页面上的蓝色取景框和放大 ×6 的面板 |
| **`media.png`** | 提供的页面背景（程序化 PDF）、旋转 / 裁剪 / 镜像的图像块、文本层（字形），下方为荧光笔、上方为墨迹 |
| **`lod.png`**, **`lod_full.png`** | 50 % 下的 10 000 条笔画页面：LOD 与完整网格 |
| **`thumbnail.png`** | 缩略图 API（864 × 1118） |
| `tape_laser.png`, `paper_*.png`, `overview.png` | 胶带、激光、纸张、概览 |

## 待办

* 在 iPad 上测量（Xcode、Apple Pencil）：将 `DowzeNoteInkView` 接入 iOS 外壳，`CAMetalLayer` 设置 `presentsWithTransaction = false` 和 `maximumDrawableCount = 2`，以 240 i/s 摄像机测量（目标 ≤ 20 ms 笔尖 → 像素）。
* Android：历史 `MotionEvent`（`getHistoricalX/Y/Pressure/AxisValue(AXIS_TILT, AXIS_ORIENTATION)`），前缓冲区渲染（`GLFrontBufferedRenderer` / `SurfaceControl`）。
* 将画布接入 `nb_model::Note`（该 spike 保留自己的小型文档；转换和 ops 已准备在 `nb_ink::model` 中）。
* 完整的形状交互（屏幕控制柄、手绘连接线）、交互式测量工具、触摸显露的胶带、激光设置：几何部分已就绪，缺少界面（spike S1 / `nb-app`）。
* 测量出 `[iPad]` 规律后进行盲测（5 名测试者）。
