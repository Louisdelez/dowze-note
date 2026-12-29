# nb-ink — Dowze Note 的墨迹引擎

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

**不依赖 GPU、可编译为 wasm**（`wasm32-unknown-unknown`）的 crate，把触控笔采样
转换为可存储（`EncodedCenterPath`）且可绘制（轮廓）的矢量笔画。
规范：`docs/PLAN_PRODUCTION.md` §3.3、`docs/specs/constantes-rendu.md`（R5）、
`docs/specs/pipeline-traits.md`、`docs/specs/format-ntb.md` §5。

```text
InputSample ─▶ StrokeBuilder ─▶ Stroke（带属性的中心线）
   │             参考滤波（重复项、< 0.001 ms）· One-Euro（iPad 稳定化）
   │             笔尖模型 · 乘数平滑 · 预测 · 按住 → 直线
   ▼
outline::stroke_outline ─▶ Outline（轮廓；按非零规则或 GPU 求并集）─▶ nb-render
fit::EncodedStroke ─▶ EncodedCenterPath 字节（3 B 头部，f16/f32，6 B 属性）
eraser::{hit_test, whole_stroke_hits, split_stroke} ─▶ 整笔与局部橡皮擦
```

## 模块

| 模块 | 职责 |
|---|---|
| `constants` | **单一表格** `InkConstants`（≈ 80 个字段）。`apply_text` 读取 `clé = valeur` 或 Markdown 表格行 `| clé | valeur |`：在 iPad 上测得的表格可以替换这些数值而无需改动代码。`[O]` = 在 Desktop/Web bundle 中观察到，`[iPad]` = 临时值。14 档表、调色板、橡皮擦尺寸。 |
| `sample` | `InputSample`：x、y（页面 pt）、t（ms）、压力、倾角、方位角、翻滚角、指针类型、标志 `COALESCED / PREDICTED / ESTIMATED / HOVER`。`tiltX/tiltY` → 倾角/方位角的转换。 |
| `filter` | One-Euro 2D 滤波器（等级 0 = 不滤波；0.3 / 0.6 / 1.0 = 边界值的对数插值）、压力低通。 |
| `tool` | `Tool` 与 `StrokeStyle`（模型中的值）、解析后的 `PenKind`、`Brush`（颜色、宽度、笔尖、种子、虚线相位、稳定化）、`Layer`（荧光笔 < 墨迹 < 胶带）。 |
| `stroke` | `StrokeBuilder`：`add`（真实点）、`add_event`（合并 + 预测点）、`set_predicted`（每次事件替换尾部）、平台不提供时进行内部预测、`update_hold`（静止 400 ms 后画直线）、`finish`（补上抬起位置、最终收尖）。按笔尖的 `width_model`、参考实现的 `WidthSmoother`。 |
| `outline` | 重采样（时间加权 Hermite，控制点在 0.333 —— 与参考一致 —— 或对解码点使用向心 Catmull-Rom）、可变宽度轮廓、圆形端点和连接、椭圆笔尖（书法）、虚线/点线、“收紧”的段由两个笔尖的精确凸包替代。 |
| `encoding` | 二进制编解码器 `EncodedCenterPath` / `CustomPath` / `FillPath`，逐字节兼容（`format-ntb.md` §5）：头部 `version<<3 | précision` + u16、类型 0–7、f16/f32、属性（宽度乘数 f16、力度 f16、倾角 u8、方位角 u8）、数量与长度检查、自动精度（超出 ±256 时使用 `bits32`）。 |
| `fit` | `hermite_elements`（参考：每个采样一条三次曲线）、`fit_points`（Schneider，紧凑选项约 10×）、`flatten`（在 moveto 处分离子路径）、`EncodedStroke`（原点 = 第一个点）。 |
| `eraser` | `hit_test`、`whole_stroke_hits`（优先级 荧光笔 > 胶带 > 墨迹）、`split_stroke`（在 `rayon + largeur/2` 边界处切开中心线）。 |
| `boolean` | **精确局部橡皮擦**（参考 §7）：笔画轮廓 − 橡皮擦轮廓（布尔运算 `i_overlay`，纯 Rust，wasm）、按中心线片段分组的块、连续虚线相位；自定义路径 / 填充路径编码（无属性，奇偶规则）；虚线图案 ∩ 自定义路径。 |
| `shapes` | “绘制后保持”识别：直线、箭头、三角形、矩形、正方形、菱形、正多边形 5–8、星形、椭圆、圆；角度吸附（15°）；几何 `nb_model::ShapeGeometry` → 折线；手柄与编辑；面积与周长；对齐参考线（6 个锚点，容差 ≈ 24 px ÷ √zoom）。 |
| `connector` | 连接线：基本方向端点（`Auto` = 对侧）、分数端点、自由端点；正交路由（`BendPin` 折弯）、曲线、直线；根据当前边界框重新计算（跟随被移动的对象）；装饰性端点（模型中的 8 种类型）；标签点。 |
| `select` | 对每种几何类型进行命中测试（笔画、多边形、精确轮廓、旋转框），容差 max(宽度, 10 px)；自由套索（每 2 pt 一个点）和矩形（相交或包含，排除锁定对象）；手柄（角、边、旋转）；变换（等比、按住 ⇧ 按 15° 旋转，否则 1°）；应用于模型中的放置；对齐。 |
| `tools` | 直尺（边缘、笔画吸附、显示角度、下一个 45°、+90°、刻度）；测量（8 种单位、校准、长度/面积、标签 20 ×（文本 + 16）、根据亮度决定文本颜色）；缩放视图（框、放大倍数、自动前进与换行）；胶带（9 种图案，12 种尺寸 [?]）；激光设置；**智能荧光笔**：`TextLineSource` trait（由 `nb-text` / `nb-pdf` 提供）以及矩形计算。 |
| `glyphs` | 小型笔画字体（数字、单位、`°`、`²`），用于在 `nb-text` 就绪前绘制画布标签。 |
| `model` | 与 **`nb-model`** 的桥接：模型中的墨迹和放置 → 页面坐标中的笔画（`decode_ink`：子路径、自定义路径、填充）；op `CreateInk`（样式映射：种子、相位）、橡皮擦批次（`SetDeleted` 在 `CreateInk` 之前）、`CreateShape`、`ModifyPlacements`（变换 → 原点、旋转、缩放）、重新设置墨迹/形状样式、编组/取消编组、z 顺序、锁定、复制。 |
| `simplify` | 带宽度和不透明度控制的 Douglas-Peucker。 |
| `laser` | 短暂存在并淡出的拖尾（650 ms）。 |
| `noise` | 铅笔颗粒噪声，与 `nb-render` 的 WGSL 着色器逐位一致。 |
| `synth` | 确定性的合成笔画（模拟触控笔 240 Hz）：草写单词、螺旋、波浪、排线、压力测试页。 |

## 笔尖模型

| 笔尖 | 宽度 | 不透明度 | 来源 |
|---|---|---|---|
| 圆珠笔（`FixedWidth`，Desktop 钢笔） | `w × s·(o·l + 1 − l)`：Desktop 速度规律（o 0.27→0.6，s 1.3→1.0，取决于 w，最大速度 700 u/ms），平滑（每 2 个值取 1 个，×0.8…×1.25，4 值平均）。实际约为 `w × s(w)`：2 pt 的笔画渲染为 2.58 pt。 | 1 | [O] §1.2 |
| 钢笔（`VariableWidth`） | `w × f(pression) × (1 − 0,32·vitesse) × effilements`（起笔 2.2 w，收笔 3 w，与抬起速度成比例），相同的平滑 | 1 | [iPad] 临时 |
| 铅笔 | `w × inclinaison (×3,5 couché) × (0,8 + 0,4 p)` | 压力 → 0.30…0.95，平放时降低；渲染时颗粒 0.15…0.5 | [O] 颗粒 §5.1，其余 [iPad] |
| 书法 | 椭圆笔尖：长轴 `w`、短轴 `w·max(1 − aplatissement, 0,12)`、角度 `NibAngle`（+ 笔画开始时冻结的翻滚角） | 1 | [iPad] |
| 荧光笔 | 同圆珠笔，颜色 `#fff600` α 0.42，位于墨迹下方 | 0.42 | [O] §6 |
| 虚线 / 点 | 均匀宽度 `w`；虚线 2 w / 1 w 方头；点 0.001 w / 2 w 圆头；按子路径设置相位 | 1 | [O] §4 |
| 胶带、激光 | 固定宽度；激光不透明度递减 | — | [iPad] |

存储的默认值：力度 1.0（无压力设备）、倾角 π/2、方位角 0 [O]。

## 用法

```rust
use nb_ink::*;
let c = InkConstants::default();
let mut b = StrokeBuilder::begin(Brush::fountain(&c), &c, &first_sample);
b.add_event(&coalesced, &predicted);   // 每次事件
b.update_hold(now_ms);                 // 每帧
let live = b.preview_points();         // 稳定点 + 预测点 → 实时轮廓
let stroke = b.finish();
let enc = EncodedStroke::encode(&stroke, &c);  // EncodedCenterPath 字节
let outline = stroke_outline(&stroke.points, &stroke.brush, &c);
```

## 测试（55）

`cargo test -p nb-ink`（使用 `CARGO_TARGET_DIR=…/engine/target-ink`）：

* 编码：`format-ntb.md` §5.6 的示例 A 和 B 回读并**逐字节**重写、
  倾角/方位角量化、错误（版本、类型、截断、元素数量）；
* 拟合：Hermite 往返（每个采样一条三次曲线，19 B/元素，偏差 < 0.05 pt）、
  紧凑往返（偏差 ≤ 容差，宽度保持不变）、子路径、自动 `bits32`；
* 宽度：圆珠笔恒定 = `w·s(w)`、钢笔的压力与收尖、随速度变细
  （鼠标）、铅笔压力 → 不透明度与倾斜 → 宽度、参考实现的平滑；
* 轮廓：胶囊面积、沿笔尖的细书法、虚线/点（周期、
  方头）、孤立点、**与精确 Minkowski 和相等**（螺旋与锯齿、
  圆形和椭圆笔尖、0.15 pt 网格）；
* 橡皮擦：在正确位置切开（半径 + 半宽）、未命中 / 完全擦除的笔画、被裁掉的
  端点、粗笔画的边缘、荧光笔优先级；
* 精确橡皮擦：切成两半，边缘跟随橡皮擦（面积 = 胶囊 − 带）、沿中心细擦
  （两条薄片）、在自定义路径上第二次经过、编码往返、
  虚线相位；通过 `nb_model::Note` 的往返（`CreateInk` → 解码 → 橡皮擦
  批次 → 两条带自定义路径的墨迹）以及 `ModifyPlacements`；
* 形状：在带噪描迹上识别 12 种类型、拒绝乱涂、箭头与
  角度吸附、椭圆手柄、参考线、面积/周长；
* 连接线：跟随移动后边界框的正交路由（`Auto` 边）、强制折弯、
  标签、端点、缩短；
* 选择：命中测试（笔画、填充形状、旋转框）、10 px 容差、矩形和套索
  （排除锁定对象）、等比角手柄、按 15° 旋转、对齐；
* 工具：直尺吸附与角度、单位与校准、缩放视图前进、三行上的智能荧光笔；
  仿射变换（分解、拒绝剪切）；
* 滤波器（等级 0 透明、减少抖动）、替换预测、按住 →
  直线、激光、噪声、颜色、常量表（文本往返、Markdown 表格）。

`cargo build -p nb-ink --target wasm32-unknown-unknown` 通过；`cargo clippy -- -D warnings`
无警告（原生和 wasm）。

## 与参考实现的已知差异

* **规范勘误**：在 `format-ntb.md` §5.6 的示例 A 中，`00 4a` 在 f16 中为 12.0
  （0x4A00），而不是 13；测试中已指出。
* 局部橡皮擦：与参考实现相同（布尔减法，`EncodedCustomPath`），但作用于
  扁平化后的轮廓（容差 0.015 pt）而非 Bézier 曲线；在 10,000 条笔画的页面上
  划一道 260 pt 约耗时 130 ms（每条被切开的笔画 ≈ 0.9 ms）：如有需要，可并行化 /
  限制为最近的片段。
* 形状：识别采用启发式方法（Douglas-Peucker 角点 + 椭圆拟合）；
  阈值需在真实 iPad 描迹上调校。3 点曲线和双笔画箭头无法
  识别。椭圆原点约定（左上角）待确认。
* `tools` 的 `[?]` 假设：直尺尺寸、胶带的尺寸与图案、缩放视图自动前进的
  边距。
* 顶点合并阈值 0.35 和容差 `min(0,05 w ; 0,25)`：已记录在表中，但
  为了在高倍缩放下保持平滑，我们更精细地分面（0.015 pt）。
* 铅笔颗粒：Web 参考实现在屏幕空间计算（单元格 = 视图宽度 / 300）；
  这里它锚定在页面中，并由种子偏移（iPad 假设待验证）。
* 所有 `[iPad]` 规律（压力、倾斜、收尖、稳定化、书法、胶带、
  激光）都是 spike（技术验证）中的假设，需由基准测试的测量替换。
