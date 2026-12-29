# nb-plot — 函数绘图器

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

屏幕 37（`docs/specs/ecrans/37-editeur-graphe.md`）：最多两个 `x` 的函数，自动或指定边界，关键点，渐近线保护，自适应采样，以 π 为单位的刻度，以及“仅曲线”模式。纯 Rust，唯一依赖 `serde`：可编译到 `wasm32-unknown-unknown`。

```rust
let mut spec = nb_plot::GraphSpec::of(&["f(x) = x^2", "y = 2x + 3"]);
spec.x_range = Some((-5.0, 5.0));          // 否则自动
let g = nb_plot::plot(&spec)?;             // 折线 + 标签 + 关键点
```

## 模块

| 模块 | 职责 |
|---|---|
| `expr` | 自研解析器：`+ - * / ^ **`、`!`、`|x|`、隐式乘法（`2x`、`2(x+1)`、`(x+1)(x-1)`、`3sin x`、`xsinx`）、Unicode（`× · ÷ − √ π ² ³ ⁻¹`）、常量（`pi`、`e`、`tau`、`phi`）、23 个一元函数和 6 个二元函数（`min`、`max`、`mod`、`root`、`logb`、`atan2`）、`sin^2 x`、`sin^-1 x`，形式 `expr`、`y = …`、`f(x) = …`。错误带位置。 |
| `latex` | 识别得到的 LaTeX → 表达式：`\frac`、`\sqrt[n]`、`^{}`、`\left( \right)`、`\cdot`、`\sin`、`\log_{b}`、`\operatorname`。 |
| `analysis` | 自适应采样（只要中点偏离弦超过 0,15 pt 就细分，深度 14，求值预算 40 000 次），通过二分法收紧定义域边界（`sqrt`、`ln`），在极点与跳跃处断开（`floor`、`mod`）；根（变号 + 二分，二重根通过 |f| 的极小值求得，排除极点）、极值（黄金分割）、交点（f − g 的根）、垂直渐近线。 |
| `lib` | `GraphSpec`（为重新编辑而**存储**的内容，可序列化）、自动边界（x：±10 或 ±2π，扩大到 ±100 以显示孤立的关键点；y：2–98 % 分位数，避免被渐近线压扁，若 x 轴接近则包含 x 轴）、1-2-5 或 π/k 刻度、网格、坐标轴、标签、标记、到绘图区域的 Liang–Barsky 裁剪。 |

## 输出

`Graph`：`polylines`（以 pt 为单位的点，原点在左上，y 向下，RGBA 颜色，宽度，角色 `Grid | Axis | Tick | Curve(i) | Marker`）、`labels`（文本、锚点、大小）、`key_points`（根；仅一个函数时为最小值/最大值，两个函数时为交点）、`asymptotes`、实际边界。`label_box` 给出标签的估计框；`model` 函数转换模型参数（`GraphState` ↔ `GraphSpec`）。放置的图形是模型实体（`EntityBody::Graph`，参数可编辑）；`nb-render::graph` 用 `nb-text` 标签（字母、π）绘制该几何图形，`nb-app::graph` 负责插入和修改它。

## 测试

`cargo test -p nb-plot`：23 个测试（解析器、LaTeX、根（包括重根以及 `tan` 上的根）、极值、交点、`1/(x−1)`、`1/x²`、`tan` 的渐近线、无垂直段的渐近线保护、`sqrt` 的定义域边界、`sin(1/x)` 上的预算、`floor` 阶梯、指定边界和无效边界、拒绝超过两个函数、仅曲线模式、JSON 往返、π 标签、计算耗时）。

## 限制

- 仅支持 `x` 的函数（不支持隐式曲线、参数曲线或极坐标曲线——参考实现中没有）。
- 关键点标签：无重叠放置（先交点，再极值，再根；点周围八个位置；若框架内没有空位则省略标签，标记保留）。宽度为估算值（每字符 0,56 个字身），未实测。
- 原版的默认边界、网格和关键点样式：未有文档说明（屏幕 37 §9），采用 Dowze Note 的取值。
