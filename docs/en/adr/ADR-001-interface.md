# ADR-001 — Dowze Note interface: Slint + wgpu canvas (option A) or native shells (option B)

[Français](../../adr/ADR-001-interface.md) | **English** | [简体中文](../../zh-CN/adr/ADR-001-interface.md)

> English translation of the [French original](../../adr/ADR-001-interface.md). If there is any discrepancy, the French version prevails.

- **Status**: proposed (phase 0 spike S1, implemented in `spikes/s1-ui`); to be signed off before
  phase 1
- **Date**: November 13, 2026
- **Scope**: all the “chrome” (library, bars, tool palette, popovers, menus, sheets, settings) on
  iPadOS/iOS, macOS, Windows, Linux, Android, Web/PWA. The writing canvas remains, in every case, a
  Rust engine on wgpu (`nb-render`, spike S2).
- **Related documents**: `docs/PLAN_PRODUCTION.md` §1, §3.1, §3.2, §3.3, §8;
  `docs/INVENTAIRE_FONCTIONS.md` §1, §2, §22, §27; `spikes/s1-ui/README.md` (instructions and raw
  measurements)

## Context

The plan (§3.2) proposes option A — everything in Rust, Slint for the interface and an in-house wgpu
canvas — and provides for a fallback B (Rust core + native interfaces) if A fails, especially on
iPad. Spike S1 was to decide on facts: canvas performance under the interface, IME, accessibility,
popovers, drag and drop, multi-window, hi-DPI, Web/Android/iOS targets, license.

Spike environment constraints: Intel Mac (i9-9880H, 16 cores, Retina 2560×1640 at scale 2, 60 Hz),
macOS 26, Rust 1.98, **no Xcode** (no iOS build possible), Android SDK/NDK present, no Android
device and no iPad. The machine was shared with other agents compiling in parallel (average load 5
to 50): absolute numbers are pessimistic, the **comparisons** were made in alternating runs under
the same conditions.

## Criteria (in order of importance)

| # | Criterion | Why |
|---|---|---|
| 1 | Writing feel: interface overhead around the canvas (input → frame latency, time per frame) | Core of the product (§3.3, target ≤ 20 ms pen tip → pixel) |
| 2 | Access to native stylus input (pressure, tilt, coalesced/predicted samples) | Impossible to match Notability without them |
| 3 | Accessibility (VoiceOver, TalkBack, Narrator, Orca, Web screen readers) | Education market; European Accessibility Act; inventory §22 |
| 4 | Keyboard, IME (accents, CJK, dictation), shortcuts | Rich text, titles, search |
| 5 | “Native” quality of popovers, menus, drag and drop, multi-window, Stage Manager | Inventory §2, §27 |
| 6 | Coverage of the 7 targets with a single codebase | Team cost (§6) |
| 7 | License compatible with a proprietary commercial application | App Store / Play / Web distribution |
| 8 | Startup, binary / wasm size | PWA, mobile |

## Options

**A. Everything in Rust: Slint (chrome) + wgpu canvas.** A single declarative interface (`.slint`),
rendered by Slint on the GPU; the canvas is a wgpu texture produced by our code and displayed as a
Slint image (same `Device`/`Queue`). Accessibility via AccessKit.

**B. Rust core + native shells.** SwiftUI/UIKit (iOS, iPadOS, macOS if desired), Jetpack Compose
(Android), WinUI or Rust (Windows), DOM (Web); `nb-*` core exposed via UniFFI (and `wasm-bindgen`
on the Web); the canvas remains Rust/wgpu, hosted in a native view (`CAMetalLayer`, `SurfaceView`,
`<canvas>`).

Rust alternatives reviewed on paper (not prototyped in this spike):

| Alternative | Finding | Verdict |
|---|---|---|
| Xilem / Masonry (Linebender) | Vello rendering, native AccessKit, sound architecture; still alpha, few widgets, no proven mobile toolchain | One to watch, not for 2027 |
| egui | Immediate mode, AccessKit, trivial wgpu integration, decent IME; “tool-like” look, expensive rich animations and layouts | Good for internal tools (observation bench), not for the product |
| Makepad | Very fast (shaders), iOS/Android/Web; no accessibility, small ecosystem and documentation | Rejected (accessibility) |
| Dioxus native (Blitz) | HTML/CSS rendered in Rust (Stylo + Vello), partial AccessKit; young | One to watch; Dioxus **web** (DOM) remains relevant for the web shell |

## What the spike built

`spikes/s1-ui` (standalone Cargo workspace, no dependency on `engine/`): library (sidebar with
separators, colored subjects with emoji and counter, collections, note grid/list with thumbnails,
sort menu, search, “New note”, saving, dragging a note onto a subject, note and subject context
menus); editor (top bar: back / editable title / undo / redo / shared view / theme / share / animated
save; movable floating tool palette with left/right/bottom anchoring; customization: drag to reorder,
duplicate, hide/show; per-tool favorite styles tray; pen popover with a 14 × 5 grid and 14-notch
slider; text tool creating real editable text areas); page = a wgpu texture rendered by our code on
every frame (animated background + anti-aliased strokes that follow the pointer); shared view of two
notes with a separator; modal sheets; second window; light/dark theme; menu bar. Original design
(“Dowze Note” identity, Lucide icons under the ISC license). A `baseline` binary draws **the same
canvas** directly in a winit + wgpu surface, without any interface, to isolate Slint's overhead.

## Results

### Performance (macOS, Retina 2×, 60 Hz, `--bench 6`, synthetic input at 250 Hz, alternating runs)

| Configuration | Frames/s (median) | CPU per frame p50 / p95 | of which canvas | Input → submitted frame p50 / p95 |
|---|---|---|---|---|
| **Baseline** winit + wgpu, no UI | 60.0 | 0.62 / 0.84 ms | 0.62 ms | 16.5 / 17.0 ms |
| **Slint 1.18 + Skia (wgpu)** | 60.0 | 0.90 / 1.2 ms | 0.31 ms | 15.6 / 17.0 ms |
| Slint + Skia, animated UI (saving) | 60.0 | 0.92 / 1.3 ms | 0.32 ms | 15.6 / 16.9 ms |
| Slint 1.18 + FemtoVG (wgpu), low load | 60.0 | 13.6 / 14.2 ms | 0.21 ms | 16.5 / 17.2 ms |
| Slint + FemtoVG (wgpu), machine under load | 41–47 | 18–21 / 20–22 ms | 0.4 ms | 21–24 / 24–30 ms |

- With the **Skia** renderer, Slint's overhead around the canvas is **≈ 0.3 ms of CPU per frame** and
  **none in latency** (the next frame goes out at vertical sync, as in the baseline). Forwarding the
  winit event to the Slint callback costs 0.03 ms.
- The **FemtoVG-wgpu** renderer recreates its render pipelines (and recompiles the shaders via naga)
  on every frame: `sample` profile in hand, this is ≈ 60% of frame time. Avoid it until this defect
  is fixed upstream; yet it is the only Slint GPU renderer available on the Web.
- These latencies stop at frame submission; compositing (WindowServer) and display typically add 1
  to 2 frames, identical with or without Slint.

### Startup and size

| Measurement | Value |
|---|---|
| First frame (`main` → first frame, warm) | Slint + Skia 0.90–0.94 s; winit + wgpu baseline alone 0.52–0.69 s (Metal/wgpu initialization); first launch of a fresh binary 2–5 s |
| macOS release binary x86_64 (Skia) | 27.9 MB, 22.0 MB stripped (FemtoVG: 23.6 MB) |
| Android arm64 APK (Skia) | 11.3 MB |
| Web: `dowze_note_s1_ui_bg.wasm` (`opt-level=z`, LTO, without `wasm-opt`) | 6.7 MB, **2.3 MB gzip** + 163 KB of JS |

### Features (✔ verified, ◐ partial, ✘ absent)

| Topic | macOS (native) | Web (wasm) | Android | iOS/iPadOS |
|---|---|---|---|---|
| wgpu canvas in the UI (`Image::try_from(wgpu::Texture)`) | ✔ Metal (Radeon Pro 5500M) | ✔ WebGPU, ✔ WebGL2 fallback (ANGLE) | ✔ APK built, not run | not built (no Xcode) |
| Rich stylus input in Slint (pressure, tilt, coalesced/predicted) | ✘ (`PointerEvent` has neither pressure nor tilt); workaround: winit event filter | ✘ (same; listen to `pointer*` on Slint's `<canvas>`) | ✘ | ✘ (winit exposes neither `coalescedTouches` nor `predictedTouches`, nor azimuth) |
| Accessibility | ✔ AccessKit: automatic tree audit (111 nodes in the library, 29 in the editor, 0 interactive elements without a label, default action works); not verified with VoiceOver (accessibility permission missing) | ✘ **no** ARIA nodes: everything is inside a `<canvas>` | ✘ **no AccessKit in the Android 1.18.1 backend** (TalkBack silent) | ◐ `accesskit_ios` 0.1 wired via `accesskit_winit` (very young) |
| Keyboard navigation (Tab, Space/Enter, arrow keys on the slider, Esc on sheets) | ✔ | ✔ | n/a | n/a |
| IME / composition | ✔ winit preedit in `TextInput` | ◐ emulated (composition is replayed as keystrokes + backspaces, as Slint's own code admits); the `insertText` injection did not succeed in the test | ◐ custom `InputConnection` | ◐ virtual keyboard; no Scribble (Pencil writing in fields) |
| Popovers (`PopupWindow`) | ✔ rendered by Slint, closes on outside click; no system arrow/anchoring | ✔ | — | ✘ no `UIPopoverPresentationController` |
| Context menus / menu bar | ✔ `ContextMenuArea`, native `MenuBar` (muda) | ◐ rendered in the canvas | long press | ✘ no `UIMenu`/`UIContextMenuInteraction` |
| Internal drag and drop (`DragArea`/`DropArea`) | ✔ (note → subject) | ◐ not confirmed with the test tool | — | — |
| Multi-window | ✔ second window (`NoteWindow`) with its own canvas | ✘ (single page) | ✘ | ✘ single-scene Slint template (`UIApplicationSupportsMultipleScenes = false`) |
| Hi-DPI | ✔ 2× texture, crisp strokes | ✔ `devicePixelRatio` 2 → 2560×1640 canvas | — | — |
| Light / dark | ✔ | ✔ | — | — |

### Android

`cargo apk build --lib --release` (NDK 27.2, JDK 17, API 35, `aarch64-linux-android`, `android-activity`
0.6 backend, Skia on wgpu 30) **succeeds**: signed APK of 11.3 MB (uncompressed library of 31 MB),
clippy clean for the target. Only friction: a signing key is required for release. **Execution not
verified**: no device, no emulator installed. The Slint 1.18.1 Android backend code shows IME via
`InputConnection` (preedit handled), the long-press context menu, synchronization on `Choreographer`,
but **no AccessKit integration** (TalkBack will see nothing).

### iOS / iPadOS (research, no build possible here)

- Slint's official documentation describes the iOS port (Rust only, winit + Skia backend, Xcode +
  XcodeGen, `aarch64-apple-ios` and `-sim` targets); it appeared as a “tech preview” in Slint 1.12
  (June 2025), was enriched in 1.15 (safe areas, virtual keyboard); 1.17 ships its viewer on the App
  Store. 1.18.1 does contain the iOS code (`ios/`: scene, virtual keyboard, clipboard, dynamic font
  size, appearance).
- The official template is **single-scene**; no mention of Pencil, Scribble, popovers, or system
  menus; VoiceOver relies on `accesskit_ios` 0.1.
- Sources: <https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/ios/>,
  <https://slint.dev/blog/slint-1.12-released>, <https://slint.dev/blog/slint-1.15-released>,
  <https://slint.dev/blog/slint-1.17-released>, code of `i-slint-backend-winit` 1.18.1
  (`ios/`, dependency `accesskit_winit` 0.33 → `accesskit_ios` 0.1.2).
- Conclusion: feasible for a simple app, **not at the level required by a Notability clone on
  iPad** (Pencil Pro, hover, Stage Manager, drag and drop between apps, system menus, Scribble).

### License (Slint Royalty-free Desktop, Mobile and Web Applications License 2.0)

Text read in `LICENSES/LicenseRef-Slint-Royalty-free-2.0.md` from the `slint` 1.18.1 crate:

- §1 grants a worldwide, royalty-free, non-exclusive right to use, modify, and distribute the
  software “as part of a Desktop, Mobile, or Web Application”, with tablets explicitly being a
  “general-purpose mobile computer (mobile phone or tablet)”;
- §2 (condition): display the `AboutSlint` widget on the “About” screen reachable from the main menu
  **or** display the “Made with Slint” badge on a public web page (the spike does so in its “About”
  dialog);
- §3 (limitations): no embedded systems, no distribution of Slint alone, no application that exposes
  Slint's APIs, do not remove license notices.

**Conclusion: a proprietary commercial application on desktop, mobile, and Web is permitted without
royalties**, subject to attribution. Points of attention: a future Dowze Note plug-in API must not
expose Slint types; the license is attached to each version (an unfavorable change would only affect
future versions); the paid commercial license (“Slint Software 3.0”) remains an option if support is
needed.

## Proposed decision, by platform

| Platform | Choice | Justification |
|---|---|---|
| **macOS, Windows, Linux** | **A: Slint + Skia (wgpu) + wgpu canvas** | Measured overhead negligible, AccessKit present, winit IME, native menus (macOS), multi-window. Rich stylus input read directly from platform events (winit filter, `WM_POINTER` on Windows) and passed to the canvas, not to Slint. |
| **iPadOS / iOS** | **B: SwiftUI/UIKit + Rust core (UniFFI) + Rust/wgpu canvas in a Metal `UIView`** | Notability's primary platform; requires `coalescedTouches`/`predictedTouches`, altitude/azimuth, Pencil Pro hover and pressure, Scribble, popovers and system menus, Stage Manager, drag and drop between apps, mature VoiceOver — none of which is provided by Slint 1.18. The fallback planned for in the plan becomes the default choice. |
| **Android** | **A conditionally**, B as fallback | Slint builds for Android and handles IME, but **TalkBack is not supported** by the 1.18.1 Android backend. Checkpoint at the end of phase 1: TalkBack support delivered (or contributed by us to Slint/AccessKit, `accesskit_android` already exists on the winit side); otherwise Jetpack Compose shell + Rust core + canvas in a `SurfaceView`. |
| **Web / PWA** | **B-Web: DOM shell in Rust (Dioxus web or Leptos) + wasm/wgpu canvas** | Slint Web draws everything in a `<canvas>`: no accessibility (0 ARIA nodes), emulated IME, 2.3 MB gzip, and the only available GPU renderer (FemtoVG-wgpu) is the slowest. The DOM provides screen readers, IME, selection, autofill, and links “for free”; the canvas remains our wasm (WebGPU, verified WebGL2 fallback). The criticism of the Dioxus prototype was about ink in SVG, not the DOM shell. |

Implications for the architecture (§3.1): the chrome is no longer “a single UI” but two (Slint for
desktops and Android, SwiftUI for Apple mobile) plus a DOM shell. To limit the cost:

1. all state and screen logic live in the core (`nb-app`: view models, commands, tool palette
   preferences, presets — exactly what the spike keeps on the Rust side in `EditorState`); the
   shells only do presentation;
2. the canvas, its “in-page” popovers (lasso selection, handles), and the floating tool palette can
   be drawn by the canvas itself everywhere, to keep the same ergonomics;
3. a single screen specification (`docs/specs/ecrans/*.md`) feeds the three shells.

## Risks

| Risk | Probability | Mitigation |
|---|---|---|
| Slint's `unstable-wgpu-30` API changes with every major wgpu release | High | Pin Slint (`=1.18.x`) and wgpu; a single interoperability module (`canvas`) |
| Renderer performance regression (cf. FemtoVG) | Medium | `--bench` benchmark + `baseline` in CI; Skia by default |
| No TalkBack on Android | High | Phase 1 checkpoint; upstream contribution; Compose fallback |
| Duplicate UI cost (Slint + SwiftUI + DOM) | Certain | Shared `nb-app` core, single screen specs, simple components |
| Stylus input outside Slint: focus/gesture conflicts between Slint and the canvas | Medium | The canvas receives raw platform events; Slint receives only what falls outside the page |
| wasm size (2.3 MB gzip for the Slint chrome alone) | Medium | Avoided by B-Web; the canvas alone is much smaller |
| License: attribution obligation forgotten | Low | `AboutSlint` in “About” (already in the spike) + badge on the site |

## Fallbacks

- If Skia-wgpu is a problem on a desktop platform: Slint's native Skia OpenGL/Metal (same API,
  without sharing `wgpu::Texture`: copy the page via a shared texture or render the page as an
  underlay with `set_rendering_notifier`).
- If Slint disappoints on desktop (real accessibility under Narrator/Orca, CJK IME): native Windows
  (WinUI via `windows-rs`) and macOS (SwiftUI, already written for iPad via Mac Catalyst/“Designed
  for iPad”) shells, Linux in Slint.
- The Rust/wgpu canvas depends on none of these decisions.

## Actions

1. Validate a B skeleton on a real iPad (as soon as Xcode is installed): SwiftUI view + Metal `UIView`
   hosting the Rust canvas, Pencil (coalesced/predicted), measured latency (spike S2).
2. Test real accessibility on macOS (VoiceOver), Windows (Narrator), and Linux (Orca) with
   accessibility permission granted (`spikes/s1-ui/README.md`, § Accessibility).
3. Run the APK on an Android device (latency, IME, long press → menu) and track Slint's TalkBack
   support.
4. Report upstream (femtovg) the recreation of wgpu pipelines on every frame.
5. Prototype the DOM Web shell (library + tool palette) around the wasm canvas.

## Owner's final decision (November 13, 2026): 100% Rust

The project owner has chosen **100% Rust on all platforms**. SwiftUI and Jetpack Compose are
therefore excluded. What changes:

| Platform | Interface | How we keep it native |
|---|---|---|
| macOS, Windows, Linux | Slint + Skia (unchanged) | — |
| Web, PWA | DOM shell in Rust (unchanged) | — |
| **iPad, iPhone** | **UIKit driven from Rust** via the `objc2` / `objc2-ui-kit` crates (no line of Swift or Objective-C); wgpu canvas in a Metal `UIView` written in Rust | Real UIKit controls (navigation, popovers, menus, `UIPencilInteraction`, hover, Scribble, drag and drop) → VoiceOver, Stage Manager, and native feel without SwiftUI |
| **Android** | Slint; if TalkBack is not supported at the end of phase 1, native Android views driven from Rust via `jni` | Native accessibility |

Consequences: no more interop (FFI) code to write and test, but a single language. The iOS shell can
be written and compile-checked (`cargo check --target aarch64-apple-ios`) right now; linking,
signing, and running wait for Xcode to be installed.

## Phase 1 lessons learned (desktop shell `apps/dowze-note-desktop`, core `nb-app`)

Phase 1 confirms the option chosen for desktop (Slint 1.18 + Skia on wgpu, `nb-render` canvas in a
shared texture). Lessons learned, useful to the other shells:

* **Core / shell separation**: all screen logic (library, editor, tool palette, modal / popover /
  panel exclusivity, relative zoom, bounded recents, grouped undo) lives in
  `engine/crates/nb-app`, tested headless (27 tests). The Slint shell only presents simple structs
  and relays callbacks; the future UIKit shell (`objc2`) and the DOM shell will reuse `nb-app` as is.
  With the “100% Rust” decision, the `api::AppCore` surface serves as a direct Rust API (UniFFI
  becomes unnecessary).
* **Shared wgpu texture**: `slint::Image::try_from(wgpu::Texture)` + render notifier
  (`GraphicsAPI::WGPU30` gives Slint's `Device` / `Queue`) works with Skia and FemtoVG. Limitation:
  with Skia, `Window::take_snapshot` **does not include** imported textures (blank page in the
  capture); scripted captures therefore use FemtoVG (`DOWZE_NOTE_RENDERER`). Screen locked: no frame
  is produced, the shell renders the panels itself before a capture.
* **Stylus**: Slint's `PointerEvent` carries neither pressure, nor tilt, nor pointer type. On macOS a
  local `NSEvent` monitor (`objc2-app-kit`) installed before winit provides them; on Windows the
  window will need to be subclassed for `WM_POINTER` (not done). Positions remain those of the
  `TouchArea` (same coordinates as the page).
* **Text**: input in a Slint `TextInput` (native IME, accents verified) overlaid on the block,
  diff → `nb-model` ops; outside editing the field becomes transparent and the canvas draws the rich
  text laid out by `nb-text` (glyph outlines via `TextLayerProvider`). During editing the field
  therefore shows plain text: rich rendering of text being edited will require a field drawn by
  `nb-text` itself (caret, selection, IME preedit via `winit`).
* **Slint pitfalls**: a `for` duplicated in two panels (shared view) must filter on its panel,
  otherwise the invisible element takes keyboard focus; a `TextInput`'s focus is lost if its model is
  recreated (update the `VecModel` in place); number and symbol menu keys are written as strings
  (`@keys(Control + "0")`); `Control` means ⌘ on macOS and Ctrl elsewhere, so Windows-specific
  shortcuts (Ctrl+Y) cannot yet be distinguished.
* **Multiple windows**: each window is a `StoreClient` of the same `StoreServer` (a single SQLite
  writer); broadcasts (`OpsAppended`, library changed) synchronize windows by polling every 150 ms.
* **Dependencies**: `nb-text` (parley 0.13) and Slint (parley 0.11) pull two versions of
  `icu_segmenter`; `cargo update` in the shell's workspace was enough to find a compatible set. Watch
  this at every Slint version bump.
* **Same core for the three shells**: `nb-app` compiles for `wasm32` (single-threaded storage
  `store::local`, thumbnails via asynchronous replay, PDF backgrounds as non-blocking tiles pumped
  outside the frame); the Web shell no longer needs façades. Storage traits remain synchronous
  (in-memory reads); slow persistence goes through a changes queue that a worker can write.
  `AppCore`'s API also covers the UIKit shell's needs (library commands, roll, estimated-property
  corrections, content insets, text geometry while editing for `UITextInput`).
* **Not verified here**: on-screen display via Skia (session locked during the phase; the spike bench
  showed 60 frames/s), real pressure (no tablet), Asian IME composition, Windows/Linux builds
  (delegated to the `dowze-note-desktop` CI job).

## Android addendum (November 14, 2026): Slint + accessibility bridge in Rust (hybrid)

**Decision**: Android stays on **Slint 1.18** (same `.slint` screens as desktop, in a mobile window),
with a **TalkBack bridge written in Rust**: Slint element tree → AccessKit → `accesskit_android`. No
native Android views. Shell: `apps/dowze-note-android`.

### Established facts

| Question | Finding | Source |
|---|---|---|
| Does Slint support TalkBack? | **No.** `i-slint-backend-android-activity` 1.18.1 (latest published version, September 21, 2026) has no AccessKit dependency or code; neither does the `master` branch (`internal/backends/android-activity/Cargo.toml`: jni, ndk, android-activity only); no open ticket on the subject | crates.io registry, source code, GitHub |
| Is there an AccessKit Android adapter? | **Yes**: `accesskit_android` 0.9.1 (October 25, 2026, MIT/Apache-2.0). `InjectingAdapter` installs an `AccessibilityDelegate` + `AccessibilityNodeProvider` on an existing `View`; the required Java class (`dev.accesskit.android.Delegate`, 70 lines written by the AccessKit project) is provided **precompiled** (`classes.dex`, `embedded-dex` function) and loaded into memory | crate code |
| Can Slint's accessibility tree be read without the winit backend? | **Yes**: the public `ElementHandle` API (`i-slint-backend-testing` 1.18.1) walks the elements of any window (role, label, value, description, checked / expanded / selected / enabled states, bounds, absolute geometry) and triggers their accessible actions (default, increment, decrement, value); requires Slint compiler debug info (`with_debug_info(true)`) | crate code |

### Implementation and verification (API 35 emulator, 1600×2560 tablet)

* `apps/dowze-note-android/crates/dowze-note-android/src/a11y.rs`: every 300 ms, and only if the
  fingerprint changes, walk the Slint tree → `dowze_note_android_core::a11y::build_tree` (flat
  AccessKit tree in reading order, tested on the host) → `InjectingAdapter::update_if_active` on
  `NativeActivity`'s *decor view*. TalkBack actions (activate, increment, value) return to the Slint
  thread (`invoke_from_event_loop`); hover events from touch exploration, which arrive in the native
  input queue rather than in the view, are forwarded back to the view
  (`dispatchGenericMotionEvent`).
* **Verified**: `uiautomator dump` (which reads the same `AccessibilityNodeInfo` as TalkBack) lists
  the Dowze Note tree: 30 nodes on the library (buttons “Settings”, “New”, “Sort by”, field “Search
  notes and folders”, collection list items, etc.) with Android classes (`Button`, `EditText`,
  `ListView`…) and correct bounds. Static texts go through the AccessKit value (AccessKit
  convention, corrected after the first measurement). TalkBack
  (`com.google.android.marvin.talkback`) is present in the `google_apis` image; see
  `apps/dowze-note-android/README.md` for the state of the TalkBack trial itself.
* Hierarchical tree built from geometry (each element under the smallest container — list, list
  item, group, landmark — that contains its center), duplicates removed (text repeating its button's
  label, inner field of an input field), position-independent identities (scrolling does not change
  the nodes). Verified with TalkBack active: touch exploration followed by double tap activates the
  target element. Remaining limitation: no live region announcements. To be replaced by the AccessKit
  integration of the Android backend of Slint when it exists (to be proposed upstream: the bridge is
  small and follows Slint's winit adapter).

### What Android requires and how it is met in 100% Rust

Five Java classes are required by the platform: an activity that receives `onActivityResult` /
`onRequestPermissionsResult` / `onNewIntent` (lost by `NativeActivity`), the recording **foreground
service** (`foregroundServiceType="microphone"`), a `ContentProvider` for the share sheet (replaces
AndroidX `FileProvider`), a `Runnable` to post to the UI thread, and the predictive back callback.
**None is written in Java**: the `dexgen` crate (Rust, ≈ 600 lines) emits DEX bytecode directly from
the `dowze_note_android_core::jclasses` table; all bodies are Rust `native` methods registered in
`JNI_OnLoad`, except three trivial bodies emitted as bytecode (`super.<init>()`,
`System.loadLibrary`, `return true`). Verified: `dexdump` accepts the file, ART loads the classes and
the library from the activity's static initializer. The only Java code in the APK: Slint's file
(`SlintAndroidJavaHelper`, compiled by its `build.rs`, hence JDK 17 at build time) and AccessKit's
`Delegate` — both third-party, under compatible licenses.

### Stylus input

Slint's `PointerEvent` carries neither pressure nor tilt, and on Android 1.18 a `TouchArea` does not
receive moves from a touch in `pointer-event`. Slint's Android backend is therefore shipped with
three small patches (`apps/dowze-note-android/vendor/`): a hook on every raw `MotionEvent` (pressure,
`AXIS_TILT`, orientation, tool type, historical samples, hover, stylus button), mouse wheel
(`todo!()` upstream, crash), and wgpu backend selection. Moves from a gesture started on the canvas
are sent to the editor by the hook.

### System back and software keyboard

* Predictive back (Android 13+): `enableOnBackInvokedCallback` and a fifth generated class,
  `BackCallback implements OnBackInvokedCallback`, registered only when Dowze Note has a surface to
  close or a screen to leave; before Android 13, a hook on the Back key (patched Slint backend).
  Order: sheet, popover, page manager, search, text editing, editor → library; the library lets the
  system close the app.
* Canvas input: the shared editor's hidden field clears on every character, which Android keyboards
  (Gboard) do not follow. The mobile window has its own hidden field, which keeps its text; Rust
  replays the difference (deletions then insertion) — composition, correction, and accents included.
  Eventually, the same logic could serve desktop and iPad.

### Transcription, recognition, and a Slint model pitfall

* Transcription: whisper.cpp on the CPU (CMake + NDK), models downloaded on first use; recognition:
  PP-OCRv5 via rten (pure Rust), models downloaded at runtime — neither ML Kit (proprietary Java)
  nor system APIs (Android has none for handwriting). Verified on the emulator (sentence transcribed,
  handwriting converted to text).
* Pitfall found: replacing a Slint model (`set_*(ModelRc::new(…))`) recreates the repeated elements;
  a press in progress on one of them is lost. The Android shell no longer replaces a model unless
  its content changes. **The desktop shell has the same pattern** (`push_editor` in
  `apps/dowze-note-desktop/src/window.rs`): with a mouse the click is brief and gets through, but a
  touchscreen on Windows or Linux would be exposed to it.

* Graph editor: the mobile sheet reuses the `Rg` global from
  `apps/dowze-note-desktop/ui/recognize.slint` and the nb-app commands (`PreviewGraph`, `InsertGraph`,
  `UpdateGraph`, `GraphFromSelection`, `RotateGraph`); only the layout changes (two-column card on
  tablets, stacked full screen on phones).
* No more paths under `/data/local/tmp` in this version: without `getFilesDir()`, the app shows an
  error instead of writing to a shared folder.

### Consequences

* Android shares the desktop interface (library, editor, tool palette, popovers, pages, study,
  audio); only the phone's compact library, action sheets, and settings are Android-specific
  (`apps/dowze-note-android/ui/mobile.slint`).
* Main risk: dependency on a Slint internal test API (`ElementHandle`) and on a patched backend;
  mitigation: pinned Slint version (`=1.18.1`), patches to be proposed upstream.
