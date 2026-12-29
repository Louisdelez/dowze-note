# nb-render — Dowze Note 的 GPU 渲染（wgpu 30）

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

在 **wgpu 30** 上渲染页面与墨迹：原生平台使用 Metal / Vulkan / D3D12，Web 上使用
**WebGPU** 和 **WebGL2**（回退）。决策与备选方案：`docs/adr/ADR-003-moteur-encre.md`。

## 该 crate 的功能

| 模块 | 职责 |
|---|---|
| `mesh` | 对 `nb-ink` 轮廓进行细分：凸片段用**扇形**，每个曲线片段用 **lyon**。24 B 顶点（位置、深度、颜色、不透明度、模式 + 种子 / 胶带图案）。网格：从模型解码的墨迹（`decoded_ink_mesh`：填充、奇偶规则自定义路径、虚线 ∩ 自定义路径）、**形状**（`shape_mesh`：填充、实线/虚线/点线边框、箭头）、**连接线**（路径 + 端点）、**LOD**（`stroke_mesh_lod`）、叠加层（选区与手柄、套索、参考线、带角度的刻度直尺、测量徽标、小字体）、激光、橡皮擦环。 |
| `renderer` | `Renderer`：分页**布局**（`stack_pages`）、不分页、**无限白板**（自适应点阵 ×4，§11.3）；按页的解析式纸张；已确认内容按缩放级别划分为 **512 px 瓦片**；低于 0.75 px/pt 时使用**细节层次**；**图像块**（旋转、裁剪、镜像）；**外部提供的页面背景**（`PageBackgroundProvider`，供 `nb-pdf` 使用，按页和 0.5–4 px/pt 的缩放缓存）；**文本层**（`TextLayerProvider` → `GlyphRun`，供 `nb-text` 使用，位于荧光笔与墨迹之间）；实时图层；在子矩形中 `render_view`（**缩放视图**）；MSAA ×4。 |
| `store` | GPU 上已确认的内容按层以 65,536 个顶点为块；相邻笔画合并为一次 `draw_indexed`；当闭合块中存活顶点少于 50% 时自动**压缩**（GPU 上复制顶点，根据局部索引重建索引）。每个对象两次深度绘制（轮廓在填充之上）。 |
| `paper` | `Page`（矩形、边距、纸张）与 `Paper`（`Flair` 横线 / 网格 / 点阵、间距、颜色、粗细 0.5、点半径 1、`bleeds`、`centered`）。默认 Letter 612 × 792，边距 36。 |
| `camera` | 缩放（每点像素数）、原点、页面取景、围绕某点缩放、页面 → 裁剪空间与屏幕 → 裁剪空间的变换。 |
| `offscreen` | 完整的离屏渲染 → RGBA → PNG；PNG 解码与比较；**缩略图**（`render_thumbnail`：短边 ≥ 864 px，Letter → 864 × 1118）。 |
| `graph`（函数 `graph`，默认启用） | 函数图：`nb-plot` 几何（曲线、坐标轴、刻度、网格、标记）绘制为加粗折线，**标签**由 `nb-text` 排版（`label::LabelShaper`，parley + 内嵌字体：字母、数字、π），按非零规则填充。参考图像 `golden/graph.png`（`tests/graph.rs`，使用 `DOWZE_NOTE_UPDATE_GOLDEN=1` 重写）。 |
| `gpu` | 适配器/设备请求；无窗口上下文（`headless`，原生）。 |
| `shaders/ink.wgsl` | 墨迹（预乘 alpha）、“multiply”模式、铅笔颗粒（与 `nb_ink::noise` 相同的值噪声）、胶带排线、抗锯齿解析式纸张、瓦片合成。 |

### 笔画各片段的并集：深度测试

每条笔画获得唯一的深度（`store::stroke_depth`：先层级后标识符；越小越靠上）。
它的所有片段（曲线片段、急转弯的包络、虚线、端点）共享这个深度；配合
`Less` 测试和深度写入，每个 MSAA 采样**每条笔画只写入一次**。这样
无需在 CPU 上计算就能得到精确并集，也不会对半透明墨迹（荧光笔、铅笔）
重复混合。实测效果：草写单词上的荧光笔从 190 ms 的 lyon 细分
（300 个重叠轮廓）降到 1.2 ms。

### 瓦片

* 当前级别 = 缩放比例 ≥ zoom 的最小级别（渲染清晰，缩小 ≤ ×1.41）。
* 每帧渲染 6 个瓦片的预算；只要仍有瓦片缺失，就直接绘制纸张，并把
  其他级别已缓存的瓦片拉伸**仅填充空洞处**。
* 瓦片内的顺序：纸张 → 荧光笔 → 墨迹 → 胶带（无论绘制顺序如何，荧光笔
  始终在墨迹下方）。
* **增量添加**：已确认的墨迹笔画（胶带区域之外）不会使瓦片失效；
  它在中间纹理中以 MSAA 渲染，然后合成到现有瓦片之上。
  删除（橡皮擦、撤销）会将瓦片标记为“脏”：旧内容保持显示
  直到重新渲染（没有空洞）。
* 160 个瓦片的 LRU 缓存（每个 1 MB）。

### 实时图层

`LiveScene`：页面或屏幕坐标系中的网格，普通或“multiply”混合（正在绘制的
荧光笔：参考实现先绘制不透明过渡笔画，再应用不透明度；
“multiply”在深色墨迹上得到相同外观，且无需额外图层）。深度
< 0.25，位于已确认内容之上。

## 重绘与渐进式页面背景

* `Renderer::pending_tiles(&camera)` 统计**所有**需要重做的可见瓦片：缺失的（从未
  渲染、被驱逐、其他级别、LOD 阈值变化）、“脏”的（删除、撤销、橡皮擦）、
  已添加但尚未合成的笔画（重做、新笔画），以及正在等待页面背景的；
  如果文本层需要重做，再加一个单位。只要该值非零，外壳就必须
  再次请求一帧（回归测试 `tests/pending.rs`：撤销、重做、LOD 变化、
  压缩、每帧一个瓦片的预算）。
* `PageBackgroundProvider::request_tile(page, rect, px_per_pt)` → `BackgroundTile::{Ready,
  Pending, None, Unsupported}`：页面背景**按瓦片且非阻塞**（提供者在 worker 中渲染
  并回答 `Pending`；引擎每帧再次请求，等待时绘制纸张，
  瓦片到达后重新渲染）。模式在第一次响应时**按页**确定：
  一旦 `request_tile` 返回 `Unsupported` 以外的任何值，就不再为该页
  调用 `page_image`（瓦片模式、直接模式以及瓦片下的备用纸张都不调用）。
  等待瓦片期间，整页的 **0.25 px/pt 预览**（每个 `request_tile` 请求一次）用作
  参照。`page_image`（整页，同步）只在提供者为 `Unsupported` 时调用，
  缩放上限为 `RenderOptions::bg_whole_max_scale`（默认 2 px/pt），且每边
  ≤ 4096 px。

## 用法

```rust
let mut r = Renderer::new(&device, &queue, format, pick_sample_count(&adapter, format), Page::letter(&c, Flair::Lines), &c);
let m = stroke_mesh(&stroke, &c);
r.add_stroke(id, stroke.brush.layer(), m.bounds.unwrap(), &m.mesh);
let stats = r.render(&surface_view, &camera, &live_scene, now_ms);   // 提交工作
```

离屏：`Offscreen::new(&device, format, size).render(&mut r, &cam, &live, 0.0)`，然后
`read_rgba` 和 `encode_png`。

## 实测（Radeon Pro 5500M，Metal，MSAA ×4，2388 × 1668 px，10,000 条笔画的页面）

在安静的机器上运行（负载均值 2 到 4）；时间 = CPU + 等待 GPU 完成。

| 场景 | p50 | p95 |
|---|---|---|
| 整页，瓦片已缓存 | 1.1 ms | 1.2 ms |
| 同一页无瓦片（全部重绘） | 3.5 ms | 4.9 ms |
| 以 200% 滚动 | 1.5–1.8 ms | 2.1–2.2 ms |
| 连续缩放 ×1 → ×3 → ×1 | 1.4–1.6 ms | 3.5–4.1 ms |
| **在上方重放书写（120 Hz）** | **1.5 ms** | **2.4 ms** |
| 20 个可见瓦片的热重渲染 | 13.6 ms | 16.6 ms |
| 以 35% 重渲染瓦片：**LOD** / 完整 | **2.3 ms** / 5.9 ms | — |
| 精确橡皮擦：260 pt 的划动（≈ 145 条被切开的笔画） | 130 ms | 220 ms |

* 内存：10,000 条笔画占用 106 MB；LOD 网格 714 k 个顶点（28.7 MB），对比 2.55 M。
* 压缩：删除每两条中的一条（4,836 条）耗时 67 ms，触发 51 次压缩，将
  缓冲区从 92.7 MB 降至 46.6 MB（74% 顶点存活）。
* 首次冷帧（上传 106 MB + 编译管线）：0.9–1.8 s。

## 测试

`cargo test -p nb-render`（细分）；在 `spikes/s2-canvas` 中（`cargo test`）：比较
28 张参考图像，以及 GPU 测试“压缩不改变图像”（3,000 条笔画，删除
三分之二，与仅渲染存活笔画的图像相比像素差异 < 0.1%）。`cargo clippy -- -D warnings`
在原生平台和 `wasm32-unknown-unknown` 上均无警告。

## 局限与后续

* 不同对象类型之间的 z 顺序不交错：纸张 < 背景 < 图像 < 荧光笔 <
  文本 < 墨迹/形状/连接线 < 胶带（模型的 `ZIndex` 只在某一层内部
  按标识符遵守）。
* 连接线标签和测量中的文本使用小型笔画字体；真实
  字形将通过 `TextLayerProvider` 来自 `nb-text`。
* 瓦片 512 px（要求）；Web 参考实现使用 1024 px。
* `Depth32Float` 深度：每层 2²¹ 个对象后回收标识符。
