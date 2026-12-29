# nb-ink — the ink engine of Dowze Note

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Crate **without a GPU, compilable to wasm** (`wasm32-unknown-unknown`), which turns stylus
samples into vector strokes that are storable (`EncodedCenterPath`) and drawable (outlines).
Specification: `docs/PLAN_PRODUCTION.md` §3.3, `docs/specs/constantes-rendu.md` (R5),
`docs/specs/pipeline-traits.md`, `docs/specs/format-ntb.md` §5.

```text
InputSample ─▶ StrokeBuilder ─▶ Stroke (attributed centerline)
   │             reference filter (duplicates, < 0.001 ms) · One-Euro (iPad stabilization)
   │             nib model · multiplier smoothing · prediction · hold → line
   ▼
outline::stroke_outline ─▶ Outline (outlines; union by nonzero rule or on the GPU) ─▶ nb-render
fit::EncodedStroke ─▶ EncodedCenterPath bytes (3 B header, f16/f32, 6 B attributes)
eraser::{hit_test, whole_stroke_hits, split_stroke} ─▶ whole and partial erasers
```

## Modules

| Module | Role |
|---|---|
| `constants` | **Single table** `InkConstants` (≈ 80 fields). `apply_text` reads `clé = valeur` or Markdown table rows `| clé | valeur |`: a table measured on iPad replaces the values without touching the code. `[O]` = observed in the Desktop/Web bundle, `[iPad]` = provisional. Table of 14 levels, palettes, eraser sizes. |
| `sample` | `InputSample`: x, y (page pt), t (ms), pressure, altitude, azimuth, roll, pointer type, flags `COALESCED / PREDICTED / ESTIMATED / HOVER`. Conversion `tiltX/tiltY` → altitude/azimuth. |
| `filter` | One-Euro 2D filter (level 0 = no filtering; 0.3 / 0.6 / 1.0 = log interpolation of the bounds), pressure low-pass. |
| `tool` | `Tool` and `StrokeStyle` (model values), resolved `PenKind`, `Brush` (color, width, nib, seed, dash phase, stabilization), `Layer` (highlighter < ink < tape). |
| `stroke` | `StrokeBuilder`: `add` (real), `add_event` (coalesced + predicted), `set_predicted` (tail replaced on each event), internal prediction if the platform does not provide any, `update_hold` (straight line after 400 ms still), `finish` (catch-up of the lift position, final tapering). `width_model` per nib, reference `WidthSmoother`. |
| `outline` | Resampling (time-weighted Hermite, controls at 0.333 — like the reference — or centripetal Catmull-Rom for decoded points), variable-width outline, round caps and joins, elliptical nib (calligraphy), dashes/dots, “tight” segments replaced by the exact convex hull of two nibs. |
| `encoding` | Binary codec `EncodedCenterPath` / `CustomPath` / `FillPath`, byte for byte (`format-ntb.md` §5): header `version<<3 | précision` + u16, types 0–7, f16/f32, attributes (width multiplier f16, force f16, altitude u8, azimuth u8), count and length checks, automatic precision (`bits32` beyond ±256). |
| `fit` | `hermite_elements` (reference: one cubic per sample), `fit_points` (Schneider, compact option ~10×), `flatten` (subpaths separated at moveto), `EncodedStroke` (origin = first point). |
| `eraser` | `hit_test`, `whole_stroke_hits` (priority highlighter > tape > ink), `split_stroke` (cut of the centerline at the `rayon + largeur/2` boundary). |
| `boolean` | **Exact partial eraser** (reference §7): stroke outline − eraser outline (boolean operations `i_overlay`, pure Rust, wasm), pieces grouped by centerline portion, continuous dash phase; encoding of custom / fill paths (unattributed, even-odd); dash pattern ∩ custom path. |
| `shapes` | “Draw then hold” recognition: line, arrow, triangle, rectangle, square, diamond, regular polygons 5–8, star, ellipse, circle; angular snapping (15°); `nb_model::ShapeGeometry` geometry → polyline; handles and editing; area and perimeter; alignment guides (6 anchors, tolerance ≈ 24 px ÷ √zoom). |
| `connector` | Connectors: cardinal endpoints (`Auto` = opposite side), fractional, free; orthogonal routing (`BendPin` bends), curved, straight; recomputed from current boxes (follows moved objects); decorative endpoints (8 model types); label point. |
| `select` | Hit testing on each geometry type (stroke, polygon, exact outline, rotated box), tolerance max(width, 10 px); free lasso (one point / 2 pt) and rectangle (intersects or contains, locked objects excluded); handles (corners, sides, rotation); transformations (proportional, 15° rotation with ⇧ otherwise 1°); application to a model placement; alignments. |
| `tools` | Ruler (edges, stroke snapping, displayed angle, next 45°, +90°, graduations); measure (8 units, calibration, length/area, label 20 × (text + 16), text color according to luminance); Zoom view (frame, magnification, auto-advance and line wrap); tape (9 patterns, 12 sizes [?]); laser settings; **smart highlighter**: `TextLineSource` trait (provided by `nb-text` / `nb-pdf`) and rectangle computation. |
| `glyphs` | Small stroke font (digits, units, `°`, `²`) for canvas labels while waiting for `nb-text`. |
| `model` | Bridge with **`nb-model`**: model inks and placements → strokes in page coordinates (`decode_ink`: subpaths, custom path, fill); ops `CreateInk` (style map: seed, phase), eraser batch (`SetDeleted` before the `CreateInk`), `CreateShape`, `ModifyPlacements` (transformation → origin, rotation, scale), restyle inks/shapes, group/ungroup, z-order, lock, duplication. |
| `simplify` | Douglas-Peucker with width and opacity checks. |
| `laser` | Ephemeral trail that fades (650 ms). |
| `noise` | Pencil grain noise, bit-for-bit identical to the WGSL shader of `nb-render`. |
| `synth` | Deterministic synthetic strokes (simulated stylus at 240 Hz): cursive words, spiral, wave, hatching, stress page. |

## Nib models

| Nib | Width | Opacity | Source |
|---|---|---|---|
| Ballpoint (`FixedWidth`, Desktop pen) | `w × s·(o·l + 1 − l)`: Desktop speed law (o 0.27→0.6, s 1.3→1.0 depending on w, max speed 700 u/ms), smoothed (1 value out of 2, ×0.8…×1.25, average of 4). In practice ≈ `w × s(w)`: a 2 pt stroke is rendered at 2.58 pt. | 1 | [O] §1.2 |
| Fountain pen (`VariableWidth`) | `w × f(pression) × (1 − 0,32·vitesse) × effilements` (start 2.2 w, end 3 w proportional to lift speed), same smoothing | 1 | [iPad] provisional |
| Pencil | `w × inclinaison (×3,5 couché) × (0,8 + 0,4 p)` | pressure → 0.30…0.95, reduced when flat; grain 0.15…0.5 at render time | [O] grain §5.1, rest [iPad] |
| Calligraphy | elliptical nib: major axis `w`, minor axis `w·max(1 − aplatissement, 0,12)`, angle `NibAngle` (+ roll frozen at the start of the stroke) | 1 | [iPad] |
| Highlighter | like the ballpoint, color `#fff600` α 0.42, under the ink | 0.42 | [O] §6 |
| Dashes / dots | uniform width `w`; dashes 2 w / 1 w square caps; dots 0.001 w / 2 w round; phase per subpath | 1 | [O] §4 |
| Tape, laser | fixed width; laser with decreasing opacity | — | [iPad] |

Stored default values: force 1.0 (device without pressure), altitude π/2, azimuth 0 [O].

## Usage

```rust
use nb_ink::*;
let c = InkConstants::default();
let mut b = StrokeBuilder::begin(Brush::fountain(&c), &c, &first_sample);
b.add_event(&coalesced, &predicted);   // on each event
b.update_hold(now_ms);                 // on each frame
let live = b.preview_points();         // stable + predicted → live outline
let stroke = b.finish();
let enc = EncodedStroke::encode(&stroke, &c);  // EncodedCenterPath bytes
let outline = stroke_outline(&stroke.points, &stroke.brush, &c);
```

## Tests (55)

`cargo test -p nb-ink` (with `CARGO_TARGET_DIR=…/engine/target-ink`):

* encoding: examples A and B of `format-ntb.md` §5.6 read back and rewritten **byte for byte**,
  altitude/azimuth quantization, errors (version, type, truncation, element count);
* fitting: Hermite round trip (one cubic per sample, 19 B/element, deviation < 0.05 pt),
  compact round trip (deviation ≤ tolerance, width preserved), subpaths, automatic `bits32`;
* widths: constant ballpoint = `w·s(w)`, pressure and tapers of the fountain pen, thinning
  with speed (mouse), pencil pressure → opacity and tilt → width, reference smoothing;
* outline: capsule area, fine calligraphy along the nib, dashes/dots (period,
  square caps), isolated point, **equality with the exact Minkowski sum** (spiral and zigzag,
  round and elliptical nib, 0.15 pt grid);
* eraser: cut at the right place (radius + half-width), missed stroke / fully erased stroke, trimmed
  end, edge of a thick stroke, highlighter priority;
* exact eraser: cut in two with edge following the eraser (area = capsule − band), thin eraser
  along the center (two slivers), second pass on a custom path, codec round trip,
  dash phase; round trip through an `nb_model::Note` (`CreateInk` → decoding → eraser
  batch → two inks with custom path) and `ModifyPlacements`;
* shapes: recognition of the 12 types on noisy traces, scribble rejected, arrow and
  angular snapping, ellipse handles, guides, area/perimeter;
* connectors: orthogonal routing that follows a moved box (`Auto` sides), forced bend,
  label, endpoints, shortening;
* selection: hit test (stroke, filled shape, rotated box), 10 px tolerance, rectangle and lasso
  (locked excluded), proportional corner handle, 15° rotation, alignment;
* tools: ruler snapping and angles, units and calibration, Zoom view advance, smart highlighter
  on three lines; affine transformations (decomposition, shear rejected);
* filter (level 0 transparent, jitter reduction), replaced prediction, hold →
  line, laser, noise, colors, constants table (text round trip, Markdown table).

`cargo build -p nb-ink --target wasm32-unknown-unknown` passes; `cargo clippy -- -D warnings`
is clean (native and wasm).

## Known deviations from the reference

* **Spec erratum**: in example A of `format-ntb.md` §5.6, `00 4a` equals 12.0 in f16
  (0x4A00), not 13; the test points this out.
* Partial eraser: done like the reference (boolean subtraction, `EncodedCustomPath`) but on
  flattened outlines (0.015 pt tolerance) and not on Béziers; a 260 pt pass over the
  10,000-stroke page costs ~130 ms (≈ 0.9 ms per cut stroke): to parallelize / limit to
  recent segments if needed.
* Shapes: recognition is a heuristic (Douglas-Peucker corners + ellipse fitting);
  thresholds to be tuned on real iPad traces. 3-point curves and two-stroke arrows are not
  recognized. Ellipse origin convention (top-left corner) to be confirmed.
* `[?]` assumptions of `tools`: ruler dimensions, tape sizes and patterns, auto-advance
  margins of the Zoom view.
* Vertex merging at 0.35 and tolerance `min(0,05 w ; 0,25)`: recorded in the table, but we
  facet more finely (0.015 pt) to stay smooth at high zoom.
* Pencil grain: the Web reference computes it in screen space (cell = view width / 300);
  here it is anchored in the page and offset by the seed (iPad assumption to verify).
* All `[iPad]` laws (pressure, tilt, tapering, stabilization, calligraphy, tape,
  laser) are spike assumptions to be replaced by bench measurements.
