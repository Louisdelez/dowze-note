# nb-render — GPU rendering for Dowze Note (wgpu 30)

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Rendering of pages and ink on **wgpu 30**: Metal / Vulkan / D3D12 natively, **WebGPU** and
**WebGL2** (fallback) on the web. Decision and alternatives: `docs/adr/ADR-003-moteur-encre.md`.

## What the crate does

| Module | Role |
|---|---|
| `mesh` | Tessellation of `nb-ink` outlines: **fans** for convex pieces, **lyon** for each curved piece. 24 B vertex (position, depth, color, opacity, mode + seed / tape pattern). Meshes: ink decoded from the model (`decoded_ink_mesh`: fill, even-odd custom path, dashes ∩ custom path), **shapes** (`shape_mesh`: fill, solid / dashed / dotted border, arrowhead), **connectors** (route + endpoints), **LOD** (`stroke_mesh_lod`), overlays (selection and handles, lasso, guides, graduated ruler with angle, measurement pills, small font), laser, eraser ring. |
| `renderer` | `Renderer`: paginated **layouts** (`stack_pages`), without pages, **infinite whiteboard** (adaptive dot grid ×4, §11.3); analytic paper per page; committed content in **512 px tiles** per zoom level; **level of detail** below 0.75 px/pt; **image blocks** (rotation, cropping, mirroring); **supplied page backgrounds** (`PageBackgroundProvider`, for `nb-pdf`, cached per page and per scale 0.5–4 px/pt); **text layer** (`TextLayerProvider` → `GlyphRun`, for `nb-text`, between highlighter and ink); live layer; `render_view` into a sub-rectangle (**Zoom view**); MSAA ×4. |
| `store` | Committed content on the GPU in blocks of 65,536 vertices per layer; merging of neighboring strokes into a single `draw_indexed`; automatic **compaction** of a closed block when less than 50% of its vertices are alive (GPU copy of vertices, indices rebuilt from local indices). Two depth passes per object (outline above fill). |
| `paper` | `Page` (rectangle, margins, paper) and `Paper` (`Flair` lines / grid / dots, spacing, colors, thickness 0.5, dot radius 1, `bleeds`, `centered`). Letter 612 × 792 and margins 36 by default. |
| `camera` | Zoom (pixels per point), origin, page framing, zoom around a point, page → clip and screen → clip transformations. |
| `offscreen` | Full offscreen rendering → RGBA → PNG; PNG decoding and comparison; **thumbnails** (`render_thumbnail`: shortest side ≥ 864 px, Letter → 864 × 1118). |
| `graph` (function `graph`, default) | Function graphs: `nb-plot` geometry (curves, axes, ticks, grid, markers) as thickened polylines, **labels** laid out by `nb-text` (`label::LabelShaper`, parley + embedded fonts: letters, digits, π) and filled with the nonzero rule. Reference image `golden/graph.png` (`tests/graph.rs`, `DOWZE_NOTE_UPDATE_GOLDEN=1` to rewrite it). |
| `gpu` | Adapter/device request; windowless context (`headless`, native). |
| `shaders/ink.wgsl` | Ink (premultiplied alpha), “multiply” mode, pencil grain (value noise identical to `nb_ink::noise`), tape hatching, anti-aliased analytic paper, tile compositing. |

### Union of the pieces of a stroke: depth test

Each stroke receives a unique depth (`store::stroke_depth`: layer then identifier; smaller = on
top). All its pieces (curved pieces, hulls of tight turns, dashes, caps) share this depth; with
the `Less` test and depth writes, each MSAA sample is written **only once per stroke**. The exact
union is obtained without computing it on the CPU and without double blending of translucent
inks (highlighter, pencil). Measured effect: the highlighter on a cursive word went from 190 ms
of lyon tessellation (300 overlapping outlines) to 1.2 ms.

### Tiles

* Current level = smallest level whose scale ≥ zoom (sharp rendering, reduction ≤ ×1.41).
* Budget of 6 tiles rendered per frame; as long as tiles are missing, the paper is drawn
  directly and tiles from other levels already cached are stretched **only under the holes**.
* Order within a tile: paper → highlighters → ink → tapes (the highlighter stays under the ink
  regardless of drawing order).
* **Incremental addition**: a committed ink stroke (outside a tape area) does not invalidate the tiles;
  it is rendered with MSAA into an intermediate texture then composited over the existing tile.
  A deletion (eraser, undo) marks the tiles “dirty”: the old content stays displayed
  until the new render (no hole).
* LRU cache of 160 tiles (1 MB each).

### Live layer

`LiveScene`: meshes in page or screen space, normal or “multiply” blending (highlighter being
drawn: the reference draws the transient stroke opaque then applies the opacity;
“multiply” gives the same appearance over dark ink without an extra layer). Depths
< 0.25, above the committed content.

## Redraw and progressive page backgrounds

* `Renderer::pending_tiles(&camera)` counts **every** visible tile to redo: missing (never
  rendered, evicted, other level, changed LOD threshold), “dirty” (deletion, undo, eraser),
  with added strokes not yet composited (redo, new stroke), or whose page background is
  awaited; plus one unit if the text layer must be redone. A shell must
  request another frame as long as the value is nonzero (regression test `tests/pending.rs`:
  undo, redo, LOD change, compaction, budget of one tile per frame).
* `PageBackgroundProvider::request_tile(page, rect, px_per_pt)` → `BackgroundTile::{Ready,
  Pending, None, Unsupported}`: page backgrounds **per tile and non-blocking** (the provider renders
  in a worker and answers `Pending`; the engine requests again on each frame, draws the paper
  meanwhile, and re-renders the tile when it arrives). The mode is learned **per page** from the first
  response: as soon as `request_tile` answers anything other than `Unsupported`, `page_image` is never
  called again for that page (neither in tile mode, nor in direct mode, nor for the fallback
  paper under the tiles). While waiting for the tiles, a **preview** of the whole page at
  0.25 px/pt (requested once per `request_tile`) serves as a landmark. `page_image` (whole page,
  synchronous) is called only for an `Unsupported` provider, at a scale capped by
  `RenderOptions::bg_whole_max_scale` (2 px/pt by default) and ≤ 4096 px per side.

## Usage

```rust
let mut r = Renderer::new(&device, &queue, format, pick_sample_count(&adapter, format), Page::letter(&c, Flair::Lines), &c);
let m = stroke_mesh(&stroke, &c);
r.add_stroke(id, stroke.brush.layer(), m.bounds.unwrap(), &m.mesh);
let stats = r.render(&surface_view, &camera, &live_scene, now_ms);   // submits the work
```

Offscreen: `Offscreen::new(&device, format, size).render(&mut r, &cam, &live, 0.0)` then
`read_rgba` and `encode_png`.

## Measurements (Radeon Pro 5500M, Metal, MSAA ×4, 2388 × 1668 px, 10,000-stroke page)

Run on a quiet machine (load average 2 to 4); time = CPU + waiting for the GPU to finish.

| Scenario | p50 | p95 |
|---|---|---|
| Whole page, tiles cached | 1.1 ms | 1.2 ms |
| Same page without tiles (everything redrawn) | 3.5 ms | 4.9 ms |
| Scrolling at 200% | 1.5–1.8 ms | 2.1–2.2 ms |
| Continuous zoom ×1 → ×3 → ×1 | 1.4–1.6 ms | 3.5–4.1 ms |
| **Writing replayed on top (120 Hz)** | **1.5 ms** | **2.4 ms** |
| Warm re-render of the 20 visible tiles | 13.6 ms | 16.6 ms |
| Re-render of tiles at 35%: **LOD** / full | **2.3 ms** / 5.9 ms | — |
| Exact eraser: 260 pt pass (≈ 145 cut strokes) | 130 ms | 220 ms |

* Memory: 106 MB for 10,000 strokes; LOD meshes 714 k vertices (28.7 MB) versus 2.55 M.
* Compaction: deleting every other stroke (4,836) takes 67 ms, triggers 51 compactions, and brings
  the buffers from 92.7 to 46.6 MB (74% live vertices).
* First cold frame (upload of 106 MB + pipeline compilation): 0.9–1.8 s.

## Tests

`cargo test -p nb-render` (tessellation); in `spikes/s2-canvas` (`cargo test`): comparison
of the 28 reference images and GPU test “compaction does not change the image” (3,000 strokes, two
thirds deleted, difference < 0.1% of pixels with a rendering of the survivors only). `cargo clippy -- -D warnings`
is clean natively and for `wasm32-unknown-unknown`.

## Limitations and follow-ups

* The z-order between object types is not interleaved: paper < backgrounds < images < highlighters <
  text < ink/shapes/connectors < tapes (the model's `ZIndex` is honored only within
  a layer, by identifier).
* The text of connector labels and measurements uses the small stroke font; real
  glyphs will come from `nb-text` via `TextLayerProvider`.
* 512 px tiles (requirement); the Web reference uses 1024 px.
* `Depth32Float` depth: 2²¹ objects per layer before identifier recycling.
