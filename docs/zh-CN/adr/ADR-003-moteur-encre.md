# ADR-003 — 墨迹引擎：lyon + wgpu、按深度求并集、瓦片和实时图层

[Français](../../adr/ADR-003-moteur-encre.md) | [English](../../en/adr/ADR-003-moteur-encre.md) | **简体中文**

> 本文是[法语原文](../../adr/ADR-003-moteur-encre.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

- **状态**：提议中（第 0 阶段 spike S2，实现于 `engine/crates/nb-ink`、
  `engine/crates/nb-render` 和 `spikes/s2-canvas`）；需在第 1 阶段前在 iPad 上确认
- **日期**：2026 年 11 月 13 日
- **范围**：所有平台上的墨迹输入、构建、存储与渲染
- **相关文档**：`docs/PLAN_PRODUCTION.md` §3.3、§4（S2）、§5；`docs/specs/constantes-rendu.md`
  （R5）；`docs/specs/pipeline-traits.md`；`docs/specs/format-ntb.md` §5；
  `engine/crates/nb-ink/README.md`；`engine/crates/nb-render/README.md`；
  `spikes/s2-canvas/README.md`（使用说明、测量、参考图像）

## 背景

规划要求笔迹与 Notability 的笔迹“盲测不可区分”，在 iPad Pro 上满足尖端 → 像素 ≤ 20 ms，并在
iPad、iPhone、Mac、Windows、Linux、Android 和 Web 上实现每页 10,000 条笔画时 120 fps。Dioxus
原型在 webview 中用 SVG 绘制墨迹：延迟肉眼可见，既没有合并采样也没有预测采样。

R5 规范展示了参考实现（Desktop/Web，PixiJS）的做法：每个采样按时间加权的 Hermite 三次曲线、
按元素以 f16 表示的宽度乘数、可变宽度轮廓、libtess 非零规则三角剖分、缓存瓦片、缓存之外的
临时笔画。iPad 上的行为（压力、倾斜、稳定、笔、预测）无法从该 bundle 中观察。

spike 的约束：Intel Mac + Radeon Pro 5500M、无 Xcode、无平板、共享机器（负载 15 至 170）。

## 决策

### 1. 渲染：CPU 三角剖分（lyon + 扇形）→ wgpu；不用 vello 也不用 Skia

| 方案 | 优点 | 缺点 | 结论 |
|---|---|---|---|
| **lyon + wgpu（选用）** | 100% Rust、wasm；网格缓存（已提交的笔画只做一次三角剖分）；可使用 WebGL2；完全控制顺序（荧光笔位于墨迹下方）、颗粒、深度；原生/Web 同一路径 | 需要自行编写瓦片、缓存和 AA | 选用 |
| vello（GPU 计算） | 出色的矢量质量，无需三角剖分 | 需要计算着色器：**不支持 WebGL2**；每帧重建场景（10,000 条笔画 × 120 fps），没有原生几何缓存；API 仍在变动 | 不用于画布；可作为导出/缩略图的候选方案 |
| Skia（skia-safe） | 成熟、快速、解析 AA | C++ 二进制较大（wasm > 5 MB），iOS/Android/wasm 交叉构建困难，对低延迟呈现的控制较少 | 排除 |

三角剖分：凸形块（点、急弯处两支笔的精确包络）使用**扇形**，每个曲线块分别使用 **lyon**。一条
笔画各块的**并集**在 GPU 上通过**深度测试**完成：每条笔画一个深度，使用 `Less` 测试并写入 →
每条笔画的每个采样只写入一次。由此，半透明墨水（荧光笔、铅笔）不会发生重复混合，无需在 CPU
上计算并集（草书单词上的荧光笔从 190 ms 降到 1.2 ms），实时笔画也可以**分块**进行三角剖分（只
重建尾部：每帧 0.18 ms）。覆盖率通过与精确 Minkowski 和（圆形和椭圆形笔）的测试来验证。

### 2. 抗锯齿：MSAA ×4（回退 ×1），解析式纸张

在所有格式允许的地方使用 MSAA ×4（原生、WebGPU、WebGL2——三者均已验证）。纸张（0.5 的线条、
半径 1 的点、网格）在片元着色器中计算，采用解析式覆盖率，保留比一像素更细的线条强度。已提交
墨迹的边缘在瓦片中一次性解析。如果 MSAA 在入门级 iPad 上开销过大，之后仍可采用基于轮廓（到边缘
的距离）的解析 AA。

### 3. 瓦片与缓存

每个缩放级别 2^(n/2) 的 **512 px** 瓦片（在 ≥ 缩放级别的层级渲染），每帧 6 个瓦片的预算，其他
级别拉伸后的预览**仅填补空缺**，160 个瓦片的 LRU。已提交的墨迹笔画**追加**到现有瓦片（先渲染
到中间纹理做 MSAA 再合成），而不是重绘；删除时会重绘（期间保留旧图像显示）。测量（2388 × 1668、
MSAA ×4、10,000 条笔画）：静态页面 1.6–4 ms；滚动 p95 5.7–9.7 ms；在其上书写 p50 4.9 /
p95 8.4 ms；20 个瓦片完整重绘 39 ms。低缩放级别的细节层级（LOD）和 GPU 块压缩仍待完成。

### 4. 存储：参考格式，逐字节一致

精确的 `EncodedCenterPath`（`format-ntb.md` §5）：头部 `version<<3 | précision` + u16、类型 0–7、
f16（超出 ±256 时使用 f32）、属性宽度乘数/力/高度角/方位角。默认使用参考构建方式（每个采样一段
Hermite 三次曲线，控制点在 0.333），紧凑模式（Schneider，约小 10 倍）可用。提交后渲染的内容**从
存储的字节解码**：所见即所存。

### 5. 常量：单一可替换表

`nb_ink::InkConstants`（约 80 个字段）保存 R5 的 `[O]` 值和 `[iPad]` 假设；`apply_text` 读取
Markdown 表格或 `clé = valeur` 行。iPad 观测台将替换 `[iPad]` 规律，而无需改动代码。

### 6. 延迟：按平台的策略

共同原则：所有**合并**采样都被处理，**预测**尾部被绘制并在每个事件时替换（若平台不提供则由内部
外推），进行中的笔画位于实时图层中、每帧重绘，画面**在输入时立即**渲染（不等待游戏循环），同一
时间只有一帧在途（`desired_maximum_frame_latency = 1`）。

| 平台 | 输入 | 呈现 | 状态 |
|---|---|---|---|
| **iPadOS / iOS** | `DowzeNoteInkView` 视图（objc2 `define_class!`）：`coalescedTouchesForTouch:` + `predictedTouchesForTouch:`、force / `maximumPossibleForce`、高度角、方位角、滚转角（Pencil Pro）、用于修正压力的 `touchesEstimatedPropertiesUpdated:`；悬停（`UIHoverGestureRecognizer`）用于笔的预览 | `CAMetalLayer`：`presentsWithTransaction = false`、`maximumDrawableCount = 2`、保留 `displaySyncEnabled`、120 Hz 刷新率（`CADisplayLink` `preferredFrameRateRange`）、在触摸回调中触发渲染 | 代码已通过 `cargo check/clippy --target aarch64-apple-ios` 检查，**从未执行**（无 Xcode） |
| **macOS** | winit（鼠标、触控板、捏合）；数位板通过 `NSEvent`（压力、倾斜）支持，待添加 | Metal `AutoNoVsync`/Mailbox，帧延迟 1 | 可行；此处未测量窗口内延迟（会话中窗口被隐藏） |
| **Web** | `PointerEvent` + `getCoalescedEvents()` / `getPredictedEvents()`（web-sys）、压力、倾斜、高度角/方位角、扭转 | WebGPU；WebGL2 回退，在 wgpu 之前创建 `desynchronized: true` 上下文 | 已测量：事件 → `present()` p50 9.2 ms / p95 17 ms（不含合成） |
| **Android** | `MotionEvent`：`getHistorical*`（合并采样）、`AXIS_PRESSURE`、`AXIS_TILT`、`AXIS_ORIENTATION`；通过 JNI 使用 `MotionEventPredictor`（androidx.input）预测 | 进行中的笔画渲染到**前置缓冲区**（`GLFrontBufferedRenderer` / `SurfaceControl`，androidx.graphics），其余使用后置缓冲区；wgpu Vulkan | 仅规划 |
| **Windows / Linux** | `WM_POINTER`（`GetPointerPenInfoHistory`）；libinput/Wayland tablet-v2 | DXGI flip model + `SetMaximumFrameLatency(1)`；Wayland 呈现 | 仅规划 |

spike 测量：无窗口原生环境下，输入 → 画面就绪 p50 9.7 / p95 13.9 ms（120 Hz，包含等待下一帧）；
实时网格 0.18 ms。iPad 上尖端 → 像素 20 ms 的预算看起来可行；仍需用 240 帧/秒的相机测量。

## 影响

* `nb-ink`（不含 GPU，可编译为 wasm）是几何的唯一来源：PDF 导出、缩略图和服务器渲染都能复用
  轮廓与编解码器。
* `nb-render` 依赖 wgpu 30（Rust ≥ 1.87）和 lyon 1.0。
* 待补的已知差距：通过布尔运算实现的局部橡皮擦 + `EncodedCustomPath`（目前是带圆头的中心线
  切割）；自定义路径与填充（奇偶规则）的渲染；固定在页面上的铅笔颗粒（Web 参考实现在屏幕空间中
  实现）；`format-ntb.md` §5.6 示例 A 的勘误（`0x4A00` = 12，而非 13）。
* 所有 `[iPad]` 规律（压力 → 宽度、倾斜、渐细、稳定、书法、丝带、激光）均为临时值：先做观测台，
  再做盲测。

## 已排除的替代方案

* **webview 中的 SVG / Canvas 2D**（原型）：延迟高且没有原生采样。
* **CPU 合并各块（对所有轮廓整体运行 lyon）**：结果精确，但粗笔画重叠时开销爆炸（一个高亮单词
  耗时 190 ms）。
* **实例化 SDF 胶囊**：解析 AA 免费获得，但半透明墨水的接缝处会出现双重混合，且没有适合书法的
  简单椭圆形状。
* **按笔画使用 stencil**：并集正确，但每条笔画一次绘制调用（每个瓦片 10,000 次）。

## 附录 — 第 1 阶段（2026 年 11 月 13 日）

在交付精确橡皮擦、形状、连接线、选择、工具和文档渲染时作出的补充决策（详情见 `nb-ink`、
`nb-render`、`spikes/s2-canvas` 的 README）。

1. **布尔运算：`i_overlay`**（纯 Rust、兼容 wasm，支持非零/奇偶规则），而非自研实现或更重的
   `geo`：局部橡皮擦从笔画轮廓中减去橡皮擦轮廓（展平至 0.015 pt），与参考实现一致，并写入按
   奇偶规则渲染的 `EncodedCustomPath`；虚线 = 图案 ∩ 自定义路径。实测成本：每条被切割的笔画约
   0.9 ms。
2. **单一模型**：`nb-ink` 依赖 `nb-model` 并使用其类型（`ShapeGeometry`、`Endpoint`、`Cap`、
   `Bend`、`PlacementProps/Patch`、`InkProps`、`Payload`）；`nb_ink::model` 模块将实体解码为
   页面几何并构建 op（橡皮擦批次“先删除后创建”、形状、放置、restyle、编组、z、锁定、复制）。
3. **按对象的子图层**：每个已提交对象占用两个深度步进（形状轮廓绘制在其填充之上，且不破坏深度
   并集）；每层 2²¹ 个对象。
4. **细节层级**：简化的网格的第二个 GPU 存储（中心线为 0.35 pt、粗略圆弧），供 0.75 px/pt
   以下的瓦片使用：顶点数为原来的 1/3.6，在 35% 时重绘快 2.5 倍。
5. **压缩**存活顶点低于 50% 的已关闭 GPU 块：顶点在 GPU → GPU 之间复制，索引由保存在主存中的
   局部索引重建（10,000 条笔画约 32 MB）；通过 GPU 测试验证渲染结果一致。
6. **文档**：堆叠页面（分页）、单一可扩展页面（不分页）、无限白板（无界瓦片、参考实现的自适应
   点阵网格）；每页独立纸张。
7. **扩展点**：`PageBackgroundProvider`（渲染后的页面背景，`nb-pdf`）、`TextLayerProvider` →
   `GlyphRun`（位于荧光笔和墨迹之间的文本层，`nb-text`）、`TextLineSource`（用于智能荧光笔的
   文本行矩形）、带纹理的图像块（旋转、裁剪、镜像）、`render_view`（子矩形内的 Zoom 视图）、
   `render_thumbnail`（864 px 缩略图）。

未解决的差距：不同对象类型之间 z 序不交错（固定图层）；启发式形状识别需根据 iPad 笔迹调校；不
识别三点曲线和两笔箭头；直尺、丝带和 Zoom 视图的 `[?]` 值；完整的控制点、测量和设置界面
（spike S1 / `nb-app`）。
