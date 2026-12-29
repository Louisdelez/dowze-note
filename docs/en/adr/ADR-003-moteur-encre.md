# ADR-003 — Ink engine: lyon + wgpu, union by depth, tiles, and live layer

[Français](../../adr/ADR-003-moteur-encre.md) | **English** | [简体中文](../../zh-CN/adr/ADR-003-moteur-encre.md)

> English translation of the [French original](../../adr/ADR-003-moteur-encre.md). If there is any discrepancy, the French version prevails.

- **Status**: proposed (phase 0 spike S2, implemented in `engine/crates/nb-ink`,
  `engine/crates/nb-render`, and `spikes/s2-canvas`); to be confirmed on iPad before phase 1
- **Date**: November 13, 2026
- **Scope**: ink input, construction, storage, and rendering on all platforms
- **Related documents**: `docs/PLAN_PRODUCTION.md` §3.3, §4 (S2), §5; `docs/specs/constantes-rendu.md`
  (R5); `docs/specs/pipeline-traits.md`; `docs/specs/format-ntb.md` §5;
  `engine/crates/nb-ink/README.md`; `engine/crates/nb-render/README.md`;
  `spikes/s2-canvas/README.md` (instructions, measurements, reference images)

## Context

The plan calls for a stroke “indistinguishable in a blind test” from Notability's, ≤ 20 ms pen tip
→ pixel on iPad Pro and 120 fps with 10,000 strokes per page, on iPad, iPhone, Mac, Windows, Linux,
Android, and Web. The Dioxus prototype drew ink as SVG in a webview: visible latency, neither
coalesced nor predicted samples.

The R5 specifications show how the reference (Desktop/Web, PixiJS) proceeds: a Hermite cubic
weighted by time per sample, width multiplier in f16 per element, variable-width outline, libtess
tessellation with the non-zero rule, cached tiles, transient stroke outside the cache. iPad behavior
(pressure, tilt, stabilization, pen, prediction) is not observable in this bundle.

Spike constraints: Intel Mac + Radeon Pro 5500M, no Xcode, no tablet, shared machine (load 15 to
170).

## Decisions

### 1. Rendering: CPU tessellation (lyon + fans) → wgpu; neither vello nor Skia

| Option | For | Against | Verdict |
|---|---|---|---|
| **lyon + wgpu (chosen)** | 100% Rust, wasm; cached meshes (a committed stroke is tessellated once); WebGL2 possible; full control of order (highlighter under ink), grain, depth; same native/web path | We have to write tiles, cache, AA | Chosen |
| vello (GPU compute) | Excellent vector quality, no tessellation | Requires compute shaders: **no WebGL2**; rebuilds the scene every frame (10,000 strokes × 120 fps) without native geometry cache; API still moving | Rejected for the canvas; candidate for export / thumbnails |
| Skia (skia-safe) | Mature, fast, analytic AA | Heavy C++ binary (wasm > 5 MB), painful cross-builds for iOS/Android/wasm, less control over low-latency presentation | Rejected |

Tessellation: **fans** for convex pieces (dots, exact envelopes of two pens in sharp turns) and
**lyon** for each curved piece separately. The **union** of a stroke's pieces is done on the GPU by
**depth test**: one depth per stroke, `Less` test with writes → each sample is written only once per
stroke. Consequences: no double blending for translucent inks (highlighter, pencil), no CPU union
computation (the highlighter on a cursive word went from 190 ms to 1.2 ms), and the live stroke can
be tessellated **piece by piece** (only the tail is rebuilt: 0.18 ms per frame). Coverage is checked
by a test against the exact Minkowski sum (round and elliptical pen).

### 2. Anti-aliasing: MSAA ×4 (×1 fallback), analytic paper

MSAA ×4 wherever the format allows it (native, WebGPU, WebGL2 — verified on all three). The paper
(0.5 lines, radius-1 dots, grids) is computed in the fragment shader with analytic coverage that
preserves the intensity of lines thinner than a pixel. The edges of committed ink are resolved once
in the tiles. Analytic AA for outlines (distance to edge) remains possible later if MSAA costs too
much on entry-level iPads.

### 3. Tiles and cache

**512 px** tiles per zoom level 2^(n/2) (rendered at level ≥ zoom), budget of 6 tiles per frame,
stretched preview of the other levels **under the holes only**, LRU of 160 tiles. A committed ink
stroke is **added** to the existing tile (MSAA render into an intermediate texture then composition)
instead of re-rendering it; a deletion re-renders it (the old image stays displayed meanwhile).
Measurements (2388 × 1668, MSAA ×4, 10,000 strokes): static page 1.6–4 ms; scrolling p95 5.7–9.7 ms;
writing on top p50 4.9 / p95 8.4 ms; full re-render of 20 tiles 39 ms. Level of detail for low zooms
and GPU block compaction remain to be done.

### 4. Storage: reference format, byte for byte

Exact `EncodedCenterPath` (`format-ntb.md` §5): header `version<<3 | précision` + u16, types 0–7,
f16 (or f32 beyond ±256), attributes width multiplier / force / altitude / azimuth. Reference
construction by default (one Hermite cubic per sample, controls at 0.333), compact mode (Schneider,
~10× smaller) available. What is rendered after commit is **decoded from the stored bytes**: we see
exactly what is recorded.

### 5. Constants: a single replaceable table

`nb_ink::InkConstants` (≈ 80 fields) holds the R5 `[O]` values and the `[iPad]` assumptions;
`apply_text` reads a Markdown table or `clé = valeur` lines. The iPad observation bench will
replace the `[iPad]` laws without touching the code.

### 6. Latency: per-platform strategy

Common principles: **coalesced** samples all processed, **predicted** tail drawn then replaced on
each event (internal extrapolation if the platform does not provide it), stroke in progress in a
live layer redrawn every frame, frame rendered **on input** (no waiting for a game loop), a single
frame in flight (`desired_maximum_frame_latency = 1`).

| Platform | Input | Presentation | Status |
|---|---|---|---|
| **iPadOS / iOS** | `DowzeNoteInkView` view (objc2 `define_class!`): `coalescedTouchesForTouch:` + `predictedTouchesForTouch:`, force / `maximumPossibleForce`, altitude, azimuth, roll (Pencil Pro), `touchesEstimatedPropertiesUpdated:` for corrected pressure; hover (`UIHoverGestureRecognizer`) for the pen preview | `CAMetalLayer`: `presentsWithTransaction = false`, `maximumDrawableCount = 2`, `displaySyncEnabled` kept, 120 Hz rate (`CADisplayLink` `preferredFrameRateRange`), rendering triggered in the touch callback | Code checked by `cargo check/clippy --target aarch64-apple-ios`, **never run** (no Xcode) |
| **macOS** | winit (mouse, trackpad, pinch); tablets via `NSEvent` (pressure, tilt) to be added | Metal `AutoNoVsync`/Mailbox, frame latency 1 | Works; windowed latency not measured here (window hidden in the session) |
| **Web** | `PointerEvent` + `getCoalescedEvents()` / `getPredictedEvents()` (web-sys), pressure, tilt, altitude/azimuth, twist | WebGPU; WebGL2 fallback with a `desynchronized: true` context created before wgpu | Measured: p50 9.2 ms / p95 17 ms event → `present()` (excluding compositing) |
| **Android** | `MotionEvent`: `getHistorical*` (coalesced), `AXIS_PRESSURE`, `AXIS_TILT`, `AXIS_ORIENTATION`; `MotionEventPredictor` prediction (androidx.input) via JNI | rendering **into the front buffer** (`GLFrontBufferedRenderer` / `SurfaceControl`, androidx.graphics) for the stroke in progress, back buffer for the rest; Vulkan wgpu | Plan only |
| **Windows / Linux** | `WM_POINTER` (`GetPointerPenInfoHistory`); libinput/Wayland tablet-v2 | DXGI flip model + `SetMaximumFrameLatency(1)`; Wayland presentation | Plan only |

Spike measurements: input → frame ready native without a window p50 9.7 / p95 13.9 ms at 120 Hz
(including waiting for the next frame); live mesh 0.18 ms. The 20 ms tip → pixel budget on iPad
looks achievable; it remains to be measured with a 240 fps camera.

## Consequences

* `nb-ink` (no GPU, wasm) is the single source of geometry: PDF export, thumbnails, and server
  rendering will be able to reuse outlines and codec.
* `nb-render` depends on wgpu 30 (Rust ≥ 1.87) and lyon 1.0.
* Known gaps to close: partial eraser via boolean operations + `EncodedCustomPath` (currently cuts
  the centerline with round ends); rendering of custom paths and fill (even-odd); pencil grain
  anchored in the page (the Web reference does it in screen space); erratum in example A of
  `format-ntb.md` §5.6 (`0x4A00` = 12 and not 13).
* All `[iPad]` laws (pressure → width, tilt, tapering, stabilization, calligraphy, ribbon, laser)
  are provisional: observation bench then blind test.

## Rejected alternatives

* **SVG / Canvas 2D in a webview** (prototype): latency and lack of native samples.
* **CPU union of pieces (lyon on all outlines together)**: exact but cost explodes when a thick
  stroke overlaps (190 ms for a highlighted word).
* **Instanced SDF capsules**: analytic AA for free but double blending at joints of translucent
  inks and no simple elliptical shape for calligraphy.
* **Per-stroke stencil**: correct union but one draw call per stroke (10,000 per tile).

## Addendum — phase 1 (November 13, 2026)

Additional decisions made while delivering the exact eraser, shapes, connectors, selection, tools,
and document rendering (details: READMEs of `nb-ink`, `nb-render`, `spikes/s2-canvas`).

1. **Booleans: `i_overlay`** (pure Rust, wasm-compatible, non-zero / even-odd rules) rather than an
   in-house implementation or `geo` (heavier): the partial eraser subtracts the eraser outline from
   the stroke outline (flattened to 0.015 pt), like the reference, and writes an
   `EncodedCustomPath` rendered with even-odd; dashes = pattern ∩ custom path. Measured cost:
   ~0.9 ms per cut stroke.
2. **Single model**: `nb-ink` depends on `nb-model` and speaks its types (`ShapeGeometry`,
   `Endpoint`, `Cap`, `Bend`, `PlacementProps/Patch`, `InkProps`, `Payload`); the
   `nb_ink::model` module decodes entities into page geometry and builds the ops (eraser batch
   “deletions before creations”, shapes, placements, restyle, group, z, lock, duplication).
3. **Per-object sublayers**: two depth steps per committed object (a shape's outline draws above
   its fill without breaking union by depth); 2²¹ objects per layer.
4. **Level of detail**: second GPU store of simplified meshes (centerline at 0.35 pt, coarse arcs)
   used by tiles below 0.75 px/pt: 3.6 times fewer vertices, re-render 2.5 times faster at 35%.
5. **Compaction** of closed GPU blocks below 50% live vertices: GPU → GPU copy of vertices, indices
   rebuilt from local indices kept in host memory (≈ 32 MB for 10,000 strokes); identical rendering
   verified by a GPU test.
6. **Document**: stacked pages (paginated), single extensible page (no pages), infinite whiteboard
   (unbounded tiles, adaptive dot grid from the reference); paper per page.
7. **Extension points**: `PageBackgroundProvider` (rendered page backgrounds, `nb-pdf`),
   `TextLayerProvider` → `GlyphRun` (text layer between highlighter and ink, `nb-text`),
   `TextLineSource` (line rectangles for the smart highlighter), textured image blocks (rotation,
   cropping, mirrors), `render_view` (Zoom view in a subrectangle), `render_thumbnail` (864 px
   thumbnails).

Open gaps: z order not interleaved between object types (fixed layers); heuristic shape recognition
to be tuned on iPad strokes; 3-point curves and two-stroke arrows not recognized; `[?]` values for
the ruler, ribbon, and Zoom view; complete interface for handles, measurement, and settings (spike
S1 / `nb-app`).
