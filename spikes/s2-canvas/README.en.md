# Spike S2 — wgpu canvas + stylus input (macOS and web)

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Small winit + wgpu application that writes on a Letter page with `nb-ink` and `nb-render`. Goal (PLAN §4, phase 0): verify the smoothing → prediction → outline → tessellation → GPU chain, input → frame latency, and sustained 10 000 strokes per page.

Standalone Cargo workspace (its own `[workspace]`), depends on the engine crates by path. Always build with `CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-ink`.

## Running

```sh
export CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-ink
cd ~/Desktop/Notability-Rust/spikes/s2-canvas

cargo run --release                       # macOS window (presentation without vsync, MSAA ×4)
cargo run --release -- --stress --replay  # 10 000 strokes + synthetic replay, stats on close
cargo run --release -- --vsync --direct   # vsync; no tile cache (comparison)
cargo run --release -- bench              # windowless benchmark, deterministic (see below)
cargo run --release -- bench --replay s2-recording.txt   # replays a recording
cargo run --release -- golden             # (re)writes golden/*.png
cargo test --release                      # compares against golden/*.png on disk + recording format

./build-web.sh                            # wasm + wasm-bindgen → web/pkg
cd web && python3 -m http.server 8091     # http://localhost:8091/  (?webgl, ?stress, ?replay)
```

Tools: `cargo install wasm-bindgen-cli --version 0.2.130` (same version as the `wasm-bindgen` crate). No `wasm-opt` installed (binaryen): sizes below are without post-link optimization.

## Keyboard (no toolbar)

| Key | Action |
|---|---|
| 1 … 9 | fountain pen · ballpoint · pencil · calligraphy · highlighter · dashes · dots · tape · laser |
| E / ⇧E (or 0) | **exact** partial eraser (contour subtraction) / whole-stroke eraser (preview at 30 % until pen-up, priority highlighter > tape > ink) |
| L | lasso: circle to select, drag inside to move (one undo step) |
| (hold) | draw then hold 400 ms with a pen: perfect shape recognized (K: disable) |
| U / A | place / remove the ruler (a stroke started near an edge follows it) / snap angle to the next 45° |
| z | Zoom view: frame on the page, magnified panel at the bottom; automatic advance after each stroke |
| W | layout: one page → three stacked pages → infinite whiteboard |
| [ ] (or − +) | previous / next width step (14 steps; eraser sizes for the eraser) |
| C | next color (compact palette of 16) |
| S | stabilization 0 → 0,3 → 0,6 → 1,0 |
| P | prediction on/off |
| G | paper: blank → lines → grid → dots |
| T | load / remove the 10 000-stroke stress page |
| R | start / stop recording (native: writes `s2-recording.txt`) |
| Y | replay the last recording (or a synthetic recording, all pens) |
| ⌘Z / ⌘⇧Z | undo / redo (strokes less than 1 s apart are grouped; one eraser pass = one step) |
| wheel, trackpad | scroll; ⌘/Ctrl + wheel or pinch: zoom; F: whole page |
| space + drag, middle button | pan by hand |
| H | HUD (bars: frame time green/orange/red, latencies in blue, 16,7 ms marker) |
| D | tiles on/off · I: print histograms · Esc: clear the page |

## Input

* **macOS (winit)**: mouse/trackpad, no pressure (the test Mac has no tablet); timestamp = event reception.
* **Web**: `PointerEvent` read directly (web-sys): `pressure`, `tiltX/tiltY` or `altitudeAngle/azimuthAngle`, `twist`, **`getCoalescedEvents()`** and **`getPredictedEvents()`** (the Web reference ignores them), `setPointerCapture`, `touch-action: none`. Timestamp `event.timeStamp` (same clock as `performance.now()`). WebGPU if available, otherwise WebGL2 whose context we create ourselves with **`desynchronized: true`** before wgpu.
* **iOS**: `src/ios_input.rs` (`cfg(target_os = "ios")`) — conversion `UITouch` → `InputSample` (pressure / `maximumPossibleForce`, altitude, azimuth, roll, estimated properties) and view `DowzeNoteInkView` (a `UIView` subclass in objc2 `define_class!`) that forwards coalesced + predicted events. Verified with `cargo check/clippy --target aarch64-apple-ios`; never linked or run (no Xcode).
* **Replay**: text recordings (`d|m|u|p t x y pression altitude azimut`); the synthetic recording simulates a stylus at 240 Hz with 2 predicted samples per event.

## Measurements

Machine: MacBook Pro Intel i9 + Radeon Pro 5500M, macOS 26, 60 Hz display. **Shared with other agents compiling** (average load 15 to 170): absolute figures are pessimistic and vary from one run to the next.

### Native, windowless benchmark (`bench`, Metal, MSAA ×4, 2388 × 1668 px = iPad Pro 11-inch)

Run repeated on a **quiet machine** (average load 2 to 4). Frame time = CPU + wait for GPU completion.

| Scenario (10 000 strokes) | p50 | p95 | p99 |
|---|---|---|---|
| Whole page, cached tiles | 1,1 ms | 1,2–1,7 ms | 5 ms |
| Without tiles (everything redrawn) | 3,5–4,5 ms | 4,9–6,6 ms | 6–8 ms |
| Scroll 200 % | 1,5–1,8 ms | 2,1–2,2 ms | 5,4–5,9 ms |
| Continuous zoom ×1→×3→×1 | 1,4–1,6 ms | 3,5–4,1 ms | 6,1–6,6 ms |
| **Replayed writing (120 Hz) on top** | **1,5 ms** | **2,4 ms** | 3,0 ms |
| of which live stroke meshing (CPU) | 0,04 ms | 0,10 ms | 0,16 ms |
| **Input → frame ready** (including wait for the next 120 Hz frame) | **5,7 ms** | **9,6 ms** | 9,9 ms |
| Tile re-render at 35 %: LOD / full | 2,3 / 5,9 ms | — | — |
| Exact eraser, 260 pt pass (≈ 145 strokes split) | 130 ms | 220 ms | — |

* Stress page load: 1,3–1,8 s (134–185 µs/stroke); 106 MB GPU; `EncodedCenterPath` 6,5 MB (664 B/stroke).
* 281-sample stroke: outline + tessellation 0,21–0,25 ms.
* Compaction: every other stroke removed → 51 compactions, 92,7 → 46,6 MB, 67 ms.
* Earlier runs on a loaded machine (load 15 to 170): writing p50 4,9 / p95 8,4 ms.

### Native, windowed

The application opens (Metal, `Bgra8Unorm`, `AutoNoVsync` presentation, frame latency 1) but, launched from this session, its window remained **hidden** (macOS reports it as not visible; wgpu then provides no drawable): input → presentation latency **in the window could not be measured here**. To redo in the foreground: `cargo run --release -- --stress --replay --quit-after 50` prints the histogram on close.

### Web (integrated panel's Chromium, same Mac, 60 Hz)

Latency = `PointerEvent.timeStamp` → return from `present()` in the `requestAnimationFrame` callback (does not include browser compositing, ≈ +1 frame, or screen scanout).

| Configuration | Latency p50 | p95 | p99 | Frame (CPU) p50 / p95 |
|---|---|---|---|---|
| WebGPU, replay over 10 000 strokes | 9,3 ms | 17,0 ms | 505 ms¹ | 0,40 / 0,60 ms |
| WebGL2 (ANGLE/Metal, `desynchronized`), replay | 9,2 ms | 16,7 ms | 17,8 ms | 0,70 / 1,1 ms |

¹ spikes at the start of replay while the browser panel was hidden (rAF throttled).

* Stress page in wasm: 2,7 s, 106 MB GPU.
* Size: `s2_canvas_bg.wasm` **3,11 MB**, **1 067 KB** with gzip -9 including phase 1 (`i_overlay`, `nb-model`); 2,83 MB / 973 KB at spike S2 (`wasm-release` profile, opt-level s, LTO, without `wasm-opt`).
* Visual verification by screenshots: stroke drawn with a real mouse in the right place, 10 000-stroke page, replay of all pens (highlighter under the ink) in WebGPU and WebGL2.

## Reference images (`golden/`)

Offscreen rendering (Metal, MSAA ×4, `Rgba8Unorm`), compared by `cargo test` (≤ 0,5 % of pixels more than 24 levels apart). 28 images, all inspected.

| File | Content |
|---|---|
| `fountain.png`, `detail_fountain.png` | fountain pen: pressure, tapered ends, cursive loops (×3, ×8) |
| `ballpoint.png`, `detail_check_ballpoint.png` | ballpoint (Desktop velocity law), sharp corner |
| `calligraphy.png`, `detail_calligraphy.png` | 30° flat nib; spiral center without a hole |
| `pencil.png` | pencil: grain 0,15–0,5, pressure → opacity, slanted hatching |
| `highlighter.png` | translucent highlighter under the ink, lined paper |
| `dash.png`, `dots.png` | dashes 2w/1w with square caps, dots 2w |
| `eraser.png` | centerline cut (phase 0) |
| **`eraser_exact.png`** | exact eraser: edges that follow the eraser, two slivers left by a fine eraser on a highlighter, split dashes, pencil |
| **`shapes.png`** | noisy strokes (light blue) and recognized shapes: rectangle, square, triangle, diamond, penta/hexa/octagon, star, circle, ellipse (dashed outline), line, arrow; fills; straight-line highlighter |
| **`connectors.png`** | orthogonal, curved, straight; anchor `Auto`, fractional, free; endpoints filled/hollow triangle, arrow, filled/hollow diamond, filled/hollow oval; label point |
| **`selection.png`** | dashed lasso, selection box and handles, red alignment guide, rotated copy (15° steps) and enlarged copy |
| **`tools.png`** | graduated and tilted ruler with angle, stroke snapped to the edge, 8,11 cm dimension, 8,96 cm² area, 9 tape patterns (last one revealed), laser point |
| **`layout_paged.png`** | three stacked pages (one landscape), lines / grid / dots paper, at 40 % |
| **`whiteboard.png`** | infinite whiteboard, adaptive dot grid |
| **`zoom_view.png`** | blue frame on the page and magnified panel ×6 |
| **`media.png`** | provided page background (procedural PDF), rotated / cropped / mirrored image blocks, text layer (glyphs) with highlighter below and ink above |
| **`lod.png`**, **`lod_full.png`** | 10 000-stroke page at 50 %: LOD and full meshes |
| **`thumbnail.png`** | thumbnail API (864 × 1118) |
| `tape_laser.png`, `paper_*.png`, `overview.png` | tape, laser, papers, overview |

## Remaining work

* Measure on iPad (Xcode, Apple Pencil): wire `DowzeNoteInkView` into the iOS shell, `CAMetalLayer` with `presentsWithTransaction = false` and `maximumDrawableCount = 2`, camera measurement at 240 fps (goal ≤ 20 ms tip → pixel).
* Android: historic `MotionEvent` (`getHistoricalX/Y/Pressure/AxisValue(AXIS_TILT, AXIS_ORIENTATION)`), front-buffer rendering (`GLFrontBufferedRenderer` / `SurfaceControl`).
* Wire the canvas to `nb_model::Note` (the spike keeps its small document; conversions and ops are ready in `nb_ink::model`).
* Full shape interaction (on-screen handles, hand-drawn connectors), interactive measuring tool, tape revealed by touch, laser settings: the geometry is ready, the interface is missing (spike S1 / `nb-app`).
* Blind test (5 testers) once the `[iPad]` laws are measured.
