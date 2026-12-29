# nb-plot — function plotter

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Screen 37 (`docs/specs/ecrans/37-editeur-graphe.md`): up to two functions of `x`, automatic or imposed bounds, key points, asymptote guard, adaptive sampling, units in π, “curve only” mode. Pure Rust, `serde` as its only dependency: compiles for `wasm32-unknown-unknown`.

```rust
let mut spec = nb_plot::GraphSpec::of(&["f(x) = x^2", "y = 2x + 3"]);
spec.x_range = Some((-5.0, 5.0));          // otherwise automatic
let g = nb_plot::plot(&spec)?;             // polylines + labels + key points
```

## Modules

| Module | Role |
|---|---|
| `expr` | In-house parser: `+ - * / ^ **`, `!`, `|x|`, implicit multiplication (`2x`, `2(x+1)`, `(x+1)(x-1)`, `3sin x`, `xsinx`), Unicode (`× · ÷ − √ π ² ³ ⁻¹`), constants (`pi`, `e`, `tau`, `phi`), 23 functions of one variable and 6 of two (`min`, `max`, `mod`, `root`, `logb`, `atan2`), `sin^2 x`, `sin^-1 x`, forms `expr`, `y = …`, `f(x) = …`. Errors with position. |
| `latex` | LaTeX from recognition → expression: `\frac`, `\sqrt[n]`, `^{}`, `\left( \right)`, `\cdot`, `\sin`, `\log_{b}`, `\operatorname`. |
| `analysis` | Adaptive sampling (subdivision while the midpoint deviates from the chord by more than 0,15 pt, depth 14, budget of 40 000 evaluations), domain edges tightened by bisection (`sqrt`, `ln`), cuts at poles and jumps (`floor`, `mod`); roots (sign changes + bisection, double roots via minimum of |f|, poles excluded), extrema (golden section), intersections (roots of f − g), vertical asymptotes. |
| `lib` | `GraphSpec` (what is **stored** for re-editing, serializable), automatic bounds (x: ±10 or ±2π, widened up to ±100 to show isolated key points; y: 2–98 % percentiles so as not to be flattened by asymptotes, x-axis included if it is close), 1-2-5 or π/k ticks, grid, axes, labels, markers, Liang–Barsky clipping to the plot area. |

## Output

`Graph`: `polylines` (points in pt, origin top-left, y downward, RGBA color, width, role `Grid | Axis | Tick | Curve(i) | Marker`), `labels` (text, anchor, size), `key_points` (roots, minimum/maximum if there is a single function, intersections if there are two), `asymptotes`, effective bounds. `label_box` gives the estimated box of a label; the `model` function converts the model parameters (`GraphState` ↔ `GraphSpec`). The placed graph is a model entity (`EntityBody::Graph`, editable parameters); `nb-render::graph` draws this geometry with `nb-text` labels (letters, π), and `nb-app::graph` inserts and modifies it.

## Tests

`cargo test -p nb-plot`: 23 tests (parser, LaTeX, roots including double roots and on `tan`, extrema, intersections, asymptotes of `1/(x−1)`, `1/x²`, `tan`, asymptote guard without a vertical segment, domain edge of `sqrt`, budget on `sin(1/x)`, `floor` staircase, imposed and invalid bounds, more than two functions rejected, curve-only mode, JSON round-trip, π labels, computation time).

## Limits

- Functions of `x` only (no implicit, parametric or polar curves — absent from the reference).
- Key-point labels: placed without overlap (intersections, then extrema, then roots; eight positions around the point; a label with no free space in the frame is omitted, the marker remains). Estimated width (0,56 em per character), not measured.
- Default bounds, grid and key-point style from the original: undocumented (screen 37 §9), Dowze Note values.
