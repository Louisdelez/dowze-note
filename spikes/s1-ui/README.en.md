# Spike S1 — Slint UI + wgpu canvas

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Disposable prototype that answers the question in `docs/PLAN_PRODUCTION.md` §3.2: can all of
Dowze Note's “chrome” be written in Slint, around an in-house wgpu canvas, on all targets? The
decision is recorded in [`docs/adr/ADR-001-interface.md`](../../docs/en/adr/ADR-001-interface.md).

Standalone Cargo workspace (excluded from the root workspace), with no dependency on `engine/`. The canvas
(`src/canvas.rs`) is deliberately minimal: animated “paper” background + anti-aliased capsule
strokes (a single instanced draw call, WebGL2-compatible). This is not `nb-render`.

## Contents

| File | Role |
|---|---|
| `ui/theme.slint` | “Dowze Note” visual identity (original): warm paper neutrals, teal ink accent, 10 px radii; icon table |
| `ui/widgets.slint` | Focusable icon button (Tab, Space/Enter, focus ring, AccessKit role/label), text button, modal dialog (Escape), color swatch |
| `ui/state.slint` | Structures and globals shared with Rust (`Library`, `Editor`, `Dialogs`) |
| `ui/library.slint` | Library: sidebar (collections, collapsible separators, subjects with color/emoji/counter, drop zones), notes grid/list with thumbnails, search, sort menu (`PopupWindow`), context menus (`ContextMenuArea`), `DragArea` on each note |
| `ui/editor.slint` | Editor: top bar, floating toolbox (draggable, left/right/bottom docking), style tray, pen popover (14 × 5 grid, 14-step slider, styles), page = wgpu image + text boxes, split view, customization list (drag to reorder, duplicate, hide) |
| `ui/app.slint` | Main window (menu bar, screens, dialogs including `AboutSlint`) and `NoteWindow` (second window) |
| `src/lib.rs` | Logic (models, tools, presets, undo), wgpu interop (`set_rendering_notifier` + `Image::try_from(wgpu::Texture)`), measurements, Web/Android entry points |
| `src/canvas.rs` | wgpu rendering of the page |
| `src/metrics.rs` | Statistics (frame interval, CPU, latency) |
| `src/shots.rs` | `--shots <dossier>`: scripted walkthrough that saves PNG captures (`Window::take_snapshot`) |
| `src/bin/baseline.rs` | Baseline: the same canvas in a bare winit + wgpu window, without UI |
| `tests/a11y.rs` | Accessibility tree audit with Slint's testing backend |
| `assets/icons/` | Icons from [Lucide](https://lucide.dev) 1.72.0 (ISC license, `LICENSE-lucide.txt`) |
| `web/index.html`, `build-web.sh` | Web target |

## Running

Prerequisites: Rust ≥ 1.92. Slint's Skia renderer downloads prebuilt binaries
(`skia-bindings`) on first build.

### macOS / Windows / Linux

```sh
cargo run --release                          # application
cargo run --release -- --editor --split      # directly in the editor, split view
cargo run --release -- --bench 6             # automatic benchmark (JSON on stdout)
cargo run --release -- --bench 6 --ui-anim   # same with the animated recording indicator
cargo run --release -- --bench 6 --stress 2000
cargo run --release -- --exit-after-first-frame   # time to first frame
cargo run --release -- --shots /chemin/captures   # scripted PNG captures
cargo run --release --bin baseline -- 6      # winit + wgpu baseline without UI
DOWZE_NOTE_RENDERER=femtovg-wgpu cargo run --release --features femtovg -- --bench 6   # another renderer
SLINT_EMIT_DEBUG_INFO=1 cargo test --test a11y -- --nocapture   # accessibility audit
```

Interactions: clicking a note → editor; dragging a note onto a subject; right-click → context
menu; “+” next to SUBJECTS → modal dialog; in the editor, clicking the active tool
(pen, pencil, highlighter) opens its popover; the ⋮⋮ handle moves the toolbox (dropping
near an edge docks it); the toolbox settings icon opens customization; Text tool →
clicking in the page creates a text box; “✦” shows rendering statistics at the bottom left.

### Web (wasm)

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130   # same version as Cargo.lock
./build-web.sh                                      # → dist-web/
python3 -m http.server 8092 --bind 127.0.0.1 -d dist-web
# http://127.0.0.1:8092/         WebGPU if available
# http://127.0.0.1:8092/?webgl   WebGPU hidden → WebGL2 fallback
```

### Android

```sh
cargo install cargo-apk          # or cargo binstall cargo-apk
rustup target add aarch64-linux-android
export ANDROID_HOME=~/Library/Android/sdk
export ANDROID_NDK_ROOT=$ANDROID_HOME/ndk/27.2.12479018
export JAVA_HOME=/usr/local/opt/openjdk@17      # javac required by Slint's Android backend
export CARGO_APK_RELEASE_KEYSTORE=~/.android/debug.keystore CARGO_APK_RELEASE_KEYSTORE_PASSWORD=android
CARGO_TARGET_DIR=target-android cargo apk build --lib --release
# → target-android/release/apk/dowze-note-s1-ui.apk; cargo apk run --lib --release with a connected device
```

### iOS / iPadOS

Not built: the spike machine has no Xcode. Official path (Slint “iOS” docs):
`rustup target add aarch64-apple-ios aarch64-apple-ios-sim`, `cargo build --target aarch64-apple-ios`,
then an Xcode project generated by XcodeGen (`project.yml`) that calls cargo in a script
phase. See the ADR for the support status.

## Results

Machine: MacBook Pro Intel i9-9880H (16 threads), AMD Radeon Pro 5500M (Metal), Retina display
2560 × 1640 at scale 2, 60 Hz, macOS 26.6. **Shared machine** with other agents that
were compiling at the same time (load average between 5 and 60): comparisons were made in
alternation under the same conditions.

### UI overhead around the canvas (`--bench 6`, synthetic input at 250 Hz, release)

Measurements: *interval* between two frames; *CPU per frame* = from `BeforeRendering` to
`AfterRendering` (canvas + Slint UI, excluding vsync wait and presentation); *input → frame* = from the input event
(timestamped at the winit filter or at injection) to the end of the frame that displays it
(submission; compositing and display add 1–2 frames, identical for all configurations).

| Configuration | fps | CPU/frame p50 / p95 | canvas p50 | input → frame p50 / p95 / p99 |
|---|---|---|---|---|
| winit + wgpu baseline (`baseline`) | 60.0 | 0.61–0.63 / 0.82–0.86 ms | — | 16.5 / 17.0 / 17.3 ms |
| Slint 1.18.1 + **Skia (wgpu)** | 60.0 | 0.87–0.90 / 1.2 ms | 0.30 ms | 15.6 / 17.0 / 17.5 ms |
| Slint + Skia, animated UI (`--ui-anim`) | 60.0 | 0.92 / 1.1–1.3 ms | 0.32 ms | 15.6–16.3 / 16.9 / 17.6 ms |
| Slint + FemtoVG (wgpu), load ≈ 5 | 60.0 | 13.6 / 14.2 ms | 0.21 ms | 16.5 / 17.2 / 22 ms |
| Slint + FemtoVG (wgpu), load ≈ 20–50 | 41–47 | 18–26 / 20–31 ms | 0.4–0.5 ms | 21–29 / 24–37 / 33–55 ms |

Transmission winit → Slint `TouchArea` callback: 0.03–0.04 ms (p95 0.06 ms).

Reading: with Skia, Slint adds ≈ 0.3 ms of CPU per frame and no latency. FemtoVG-wgpu
recreates its `RenderPipeline` on every frame (profile `sample`: `femtovg::renderer::wgpu::
CommandToPipelineAndBindGroupMapper::update_renderpass` → `create_render_pipeline` → naga → MSL),
hence 13–20 ms per frame: to be avoided; unfortunately it is Slint's only GPU renderer on the Web.

### Startup (`--exit-after-first-frame`, release, warm)

| | First frame (from `main`) | Whole process |
|---|---|---|
| winit + wgpu baseline | 0.52–0.69 s | — |
| Slint + Skia | 0.90–0.94 s | 0.97–1.01 s |
| Slint + FemtoVG | 0.84–1.03 s | 0.92–1.12 s |

First launch of a new binary: 2–5 s (Metal caches and system checks).
Most of it is wgpu/Metal initialization; Slint adds ≈ 0.3 s (fonts, scene, AccessKit).

### Sizes

| Artifact | Size |
|---|---|
| macOS x86_64 release (Skia), unstripped / stripped | 27.9 MB / 22.0 MB |
| macOS x86_64 release (FemtoVG) | 23.6 MB |
| `baseline` | 6.3 MB |
| Web `dowze_note_s1_ui_bg.wasm` (`opt-level = "z"`, LTO, strip, without `wasm-opt`) | 6.66 MB, **2.27 MB gzip**; JS 163 KB |
| Android APK arm64 (release, Skia) | 11.3 MB (`.so` 31 MB uncompressed) |

### Verified features

macOS (scripted `--shots` captures + measurements):

- wgpu canvas in the UI: `slint::Image::try_from(wgpu::Texture)` rendered in `BeforeRendering`
  on the same `Device`/`Queue`, texture recreated on resize, at screen scale (sharp hi-DPI);
  split view = two textures; second window = its own renderer;
- library, sorting, search, grid/list, dragging a note onto a subject (`DragArea`/`DropArea`,
  counters updated), modal dialogs, pen popover, customization, light/dark;
- keyboard: Tab cycles through buttons (focus ring), Space/Enter activates, arrows on the
  thickness slider, Escape closes sheets; input in `LineEdit` and in text boxes;
- IME: winit forwards preedit to Slint's `TextInput` (dead keys and CJK handled by
  the winit backend; not tested by hand for lack of an interactive session);
- menus: `MenuBar` becomes the native macOS menu bar; `ContextMenuArea` on right-click.

Web (app's browser pane, Chromium): correct rendering, WebGPU (`BrowserWebGpu`) and
WebGL2 fallback (`Gl`, ANGLE Metal) verified; pointer stroke, popover, keyboard search ✔. Limitations:
**no accessibility node** (the DOM contains only `<canvas>`; 0 ARIA attributes); IME is
emulated (`wasm_input_helper.rs` replays composition as key presses) and text insertion via
`insertText` did not succeed in the test; no emoji (no system font in the wasm). The
browser pane was hidden during the tests (requestAnimationFrame slowed down): no Web
performance measurement.

Android: **the APK builds** (`cargo apk build --lib --release`, 8 min 50 s cold; Skia on
wgpu 30, `android-activity` 0.6, IME via `InputConnection`, clippy clean for
`aarch64-linux-android`). Only snag: `cargo apk` requires a signing key in release
(variables `CARGO_APK_RELEASE_KEYSTORE*`, here the debug key). **Not run**: no
device connected, and neither the emulator nor an x86_64 system image is installed (it would take
`sdkmanager "emulator" "system-images;android-35;google_apis;x86_64"` and an
`x86_64-linux-android` build). Slint 1.18.1's Android backend **has no AccessKit integration** (TalkBack silent).

### Accessibility

- Slint builds an AccessKit tree from the `accessible-*` properties. The test
  `tests/a11y.rs` walks this tree (library, editor, customization sheet), counts
  roles, checks that no interactive element lacks a label, and activates “New note” through
  the accessibility default action (like VoiceOver). Result (✔ passed):

  | Screen | Accessible nodes | Roles |
  |---|---|---|
  | Library | 111 | 24 list items (collections, subjects, notes), 7 buttons, 1 list, 1 text field, `navigation` and `main` landmarks, 55 texts, 21 images |
  | Editor | 29 | 20 buttons (tools, top bar, tray), 2 groups, 1 field (title) |
  | Customization | 112 | 49 buttons (duplicate/hide/handles), 12 list items, 3 groups |

  No interactive element lacks a label; “New note” activated through the accessibility
  action does open the editor. To fix in a real product: thumbnails and decorative icons
  appear as 21 unlabeled `Image` nodes (`accessible-role: none` is needed), and the
  content of a `PopupWindow` is in the tree only when it is open.
- Control through macOS APIs (`AXUIElement`): impossible here, the accessibility
  permission is not granted to the terminal (`AXIsProcessTrusted() == false`). To do it: System
  Settings › Privacy › Accessibility, allow the terminal, then Accessibility Inspector
  (Xcode) or VoiceOver (⌘F5).
- Weak points noted: roles are fixed at compile time (`accessible-role` must be
  constant); elements drawn in the canvas (strokes, selection) will have to expose their own
  subtree — Slint does not allow this for an image.

### Stylus input

Slint's `PointerEvent` carries neither pressure, nor tilt, nor coalesced or predicted
samples. The spike reads raw events through `slint::winit_030::WinitWindowAccessor::
on_winit_window_event` (latency timestamping): this is the way forward on desktop; the
canvas should receive its input from the platform and not from Slint.

### License

Slint is used under the *Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0*
(text in the `slint` 1.18.1 crate, `LICENSES/`). Condition met in the spike: `AboutSlint`
widget in the “About” dialog (Settings › gear, or Help menu). Analysis in the ADR.

## Captures

`captures/` (reduced to 1280 px, produced by `--shots` with Skia): light library, after
drag-and-drop of a note onto “Idea notebook” (counters 1 → 3), modal dialog, pen popover,
text box with input, dark split view, toolbox customization,
dark library, “About” with `AboutSlint`.

## Known limitations of the spike

- One stroke per pointer, no pressure; the highlighter is drawn above the ink.
- The toolbox is reordered in the customization sheet, not directly in the bar.
- The second window's theme is independent (Slint globals per window).
- Top bar layout not suited to narrow windows (< 900 px).
- Automatic focus of a new text box (Slint timer) does not work: the box must be
  clicked (Slint offers no `focus()` on a repeated element from the outside).
- Port 8092 used for the Web tests; server stopped after the tests.
