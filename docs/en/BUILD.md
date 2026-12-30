# Building Dowze Note for each platform

[Français](../BUILD.md) | **English** | [简体中文](../zh-CN/BUILD.md)

> English translation of the [French original](../BUILD.md). If there is any discrepancy, the French version prevails.

Common prerequisites: Rust stable (1.85 or newer) and the Dioxus CLI **0.7.10**.

```bash
cargo binstall dioxus-cli@0.7.10   # or: cargo install dioxus-cli --version 0.7.10
```

All `dx` commands are run from `apps/dowze-note/`. The resulting packages are written to `target/dx/dowze-note/…`,
or to the folder given by `--out-dir`.

## Desktop

| OS | Dependencies | Command | Result |
|---|---|---|---|
| macOS | Xcode Command Line Tools | `dx bundle --platform macos --release` | `DowzeNote.app`, `.dmg` |
| Windows | WebView2 (already present on Windows 10/11), MSVC | `dx bundle --platform windows --release` | `.msi`, `.exe` (NSIS) |
| Linux | `libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev librsvg2-dev` | `dx bundle --platform linux --release` | `.deb`, `.AppImage` |

During development, `dx serve --platform desktop` reloads the application on every change.
Data is stored in `~/Library/Application Support/ch.DowzeNote.DowzeNote` (macOS), `%APPDATA%\Dowze Note\Dowze Note\data` (Windows),
or `~/.local/share/dowze-note` (Linux). The `DOWZE_NOTE_DATA_DIR` variable makes it possible to choose another folder.
Exports go to the Downloads folder.

Signing: on macOS, configure `[bundle.macos] signing_identity` in `Dioxus.toml`, then notarize with
`xcrun notarytool`. On Windows, configure `[bundle.windows] certificate_thumbprint`.

## Web and PWA — Rust DOM shell (`apps/dowze-note-web`)

New Web app (ADR-001, "B-Web" option): DOM interface written in Rust with **Dioxus web**,
**nb-render** canvas (WebGPU, WebGL2 fallback), **nb-app** logic, **nb-store** storage (IndexedDB).
It replaces the `apps/dowze-note` prototype for the Web and GitHub Pages. Details: `apps/dowze-note-web/README.md`.

Prerequisites: `wasm32-unknown-unknown` target, `wasm-bindgen-cli` **0.2.130** (same version as the crate),
optional `wasm-opt` (binaryen). **No JavaScript tools** (neither `dx`, nor esbuild, nor npm): the
build is only `cargo` + `wasm-bindgen` + hand-written `.mjs` files, which avoids esbuild being
blocked by macOS Desktop protection.

```bash
rustup target add wasm32-unknown-unknown
cargo binstall wasm-bindgen-cli@0.2.130        # or: cargo install wasm-bindgen-cli --version 0.2.130
cd apps/dowze-note-web
./build.sh                                     # wasm-release profile → dist/ (≈ 10 min cold)
PROFILE=dev ./build.sh                         # development (≈ 1–3 min incremental)
cd dist && python3 -m http.server 8093         # http://localhost:8093/  (?webgl: force WebGL2)
```

- `CARGO_TARGET_DIR` defaults to `apps/dowze-note-web/target`; `OUT=…` chooses the output folder.
- `build.sh` also builds the PDF export module (`dist/pkg-export/`, loaded on demand), the PDF tile rendering Web Worker module (`dist/pkg-pdf/` + `pdf-worker.mjs`), the audio worker (`pkg-audio/`), the recognition worker (`pkg-recognize/` + `recognize-worker.mjs`, loaded on demand), the services module (`pkg-services/`: calendar, Learn / chat, loaded on demand); `MODELS=engine/models ./build.sh` copies the PP-OCRv5 models into `dist/models/` (excluded from precache). It writes the version (date + wasm fingerprint) into `index.html`, `boot.mjs`, `sw.mjs`, and the
  list of files cached by the service worker; it prints the sizes (raw, gzip, brotli).
- All URLs are relative: the site works at the root as well as under a subpath (GitHub Pages).
- PWA: installable (manifest, 192/512 icons and maskable icon), offline after the first visit, an "Update" prompt
  when a new version is ready. Data in IndexedDB (`dowze-note`), persistent storage
  requested; a single tab writes at a time (Web Locks), the others are read-only.
- CI: the `dowze-note-web` job in `.github/workflows/build.yml` (build + artifact), deployed by the
  `pages` job from the `main` branch.

### Phase 3: server services (measurements from November 14, 2026)

Local `server/` (PostgreSQL 55432, demo providers: AI, transcription) and
`apps/dowze-note-web/bench/mock/providers.py` (mock Stripe and Google Calendar); headless Chromium.

| Measurement | Value |
|---|---|
| Main wasm | 20.3 MB raw · **7.55 MB gzip -9** · 6.03 MB brotli (target 7 MB); including `nb-i18n` catalogs (23 languages × core + shells, embedded by nb-app since this work) ≈ 0.41 MB gzip on their own; calendar and Learn moved out (−0.5 MB gzip) |
| On-demand modules | services (calendar + time zones, Learn / chat) 1.11 MB gzip; recognition (rten, PP-OCRv5, Pix2Text) 0.65 MB gzip; PP-OCRv5 models 20.7 MB (Cache API) |
| Time to interactive | **0.30 s** cold (21 MB transferred), **0.12–0.13 s** from the service worker cache (machine busy with other builds); the services and recognition modules are not loaded at startup |
| Input latency → `present()` (40-word replay) | blank note: **p50 8.5 · p95 16.3 · p99 17.5–17.6 · max 18.9–20.6 ms** (2 runs); per-frame CPU p95 0.7–0.8 ms |
| Transcription (4 s recording, demo server) | asset uploaded, task completed and segments displayed in ≈ 1 s; search for "démonstration" → playback at 1.1 s |
| Writing → text ("bonjour le monde" written with a handwriting font, lines read by PP-OCRv5 Latin) | "bon'our le monde"; 3.6–3.9 s the first time (loading the worker and the 8 MB model from cache), 14 ms afterwards; search in handwriting: 3 pages indexed at rest |
| OCR of an imported image (3 printed lines) | 21 s the first time (detector + recognizer, 13 MB, machine busy), text found by the library search ("bibliothèque") |
| Graphs | Insert → Graph… / `dowzeNote.insertGraph("sin(x)")`: graph placed and rendered by the canvas; Convert → Graph on "y = x^2 - 1" written with the test font: complete pipeline (reading, parsing), but the "x" in this font is read as "\" and the parser rejects the expression (message displayed) |
| Learn (demo provider) | synthesis in 0.3 s, inserted into the note as one undo step; 5-question quiz, session; chat: first text in 0.16 s (SSE stream read by `fetch`); chat gate (plan without `ai_chat`), then purchase of "Étude Max" |
| Calendar | Google sign-in by OAuth redirect (mock provider) and return to the app; "Upcoming": 4 events; next day; "Take notes" creates and opens the event note |
| Subscription | 6th note on the free plan → prompt "Upgrade to notes · €3.00" → mock Stripe Checkout → return to the app's `/billing/success` → "Notes" offer active; portal and return to `/billing` |
| Two browsers (same account) | A's note with an image, PDF page, recording, and strokes: appears in B's library, opens with its 4 entities and 2 pages; assets received (image, rendered PDF, recording played) in ≈ 2 s after opening on a throttled network (1.5 s latency, 16 KB/s), placeholders and a "3 items downloading" badge in the meantime |

### Catalogs and fonts at runtime, live transcription (measurements from November 14, 2026, continued)

nb-app with `i18n-runtime` (Fluent catalogs served from `dist/i18n/`, written by
`engine/crates/nb-i18n/tools/export-catalogs.sh`) and nb-text without `embedded-fonts` (packages in
`dist/fonts/`); shell strings switched to `web-` keys; benchmarks `bench/i18n.mjs`,
`bench/p4.mjs`, `bench/sync4.mjs`, `bench/tti.mjs`, `bench/lat.mjs` (fresh Chromium profiles).

| Measurement | Value |
|---|---|
| Main wasm | 15.7 MB raw · **5.42 MB gzip -9** · 4.27 MB brotli (before: 7.55 MB gzip; catalogs ≈ −0.41, fonts ≈ −1.9, keys and live ≈ +0.1); binding JS 221 KB |
| On-demand modules (catalogs provided by the page) | services **0.70 MB gzip** (before 1.14); export **5.46 MB gzip** (before 5.89, fonts included) |
| `latin` font package (precached) | 244 KB gzip; loaded in parallel with the catalogs, registered before startup finishes; `extended` + `hebrew` + `arabic` loaded in 1.6 s after typing "Привет — שלום — مرحبا" (CJK: no font, only the `Hani` script reported) |
| Time to interactive (catalogs included) | **0.20–0.22 s** cold (17.3 MB transferred uncompressed), **0.16–0.19 s** from the service worker cache (3 runs) |
| Input latency → `present()` (40-word replay) | **p50 8.4–8.9 · p95 16.3–16.4 · p99 17.5–17.8 · max 18.5–23.4 ms** (4 runs, 2 profiles); per-frame CPU p95 0.7–0.8 ms |
| Language | browser en-US → English, fr-FR → French, de / ru / ar → nb-app labels translated and `web-` keys in English (fallback), `dir="rtl"` for Arabic; no raw keys displayed (library, settings); offline after one visit in German: starts in German from the cache (fr, en precached, de sent to the service worker); "Browser language" setting → reload in English |
| Live transcription (demo server) | first final segment 3.0–3.9 s after capture starts (3 s chunks), subtitle displayed during capture; on stop, transcription of 2 to 4 segments attached to the recording |
| Cyrillic recognizer | writing language `ru` → `rec:eslav` part loaded only at that point (before: `det`, `rec:latin`); OCR of an image printed in Russian in 11.7–12.9 s, note found by "библиотеке" |
| Two browsers | as above; "Up to date" status without error on both sides (the old "NotFound" when creating a note no longer occurs) |

### Accessibility, phase 7 (measurements from November 14, 2026)

WCAG 2.2 AA target. Benchmarks `apps/dowze-note-web/bench/a11y.mjs` (axe-core 4.10.3, rules `wcag2a`,
`wcag2aa`, `wcag21a`, `wcag21aa`, `wcag22aa`, `best-practice`, across 30 screens in light and
dark themes, plus home and empty library: library, menus, windows, 8 settings sections, note picker,
calendar, shortcuts, editor, tool settings, customization, paper, templates, search,
pages, Learn, study, graph, recording, and list) and `a11y-zoom.mjs`.

| Measurement | Value |
|---|---|
| axe before | 771 violating nodes: **235 critical** (`aria-required-children`, `aria-required-parent`, `aria-allowed-attr`), **162 serious** (`color-contrast` 152, `nested-interactive` 8, `aria-dialog-name` 2), 292 moderate (`region`), 82 minor (`aria-allowed-role`); the benchmark at the time stayed in the editor (the "back" button was poorly targeted), so the library list screen was not audited on its own |
| axe after | **0** violations, all severities, across the 62 audits (32 light, 30 dark) |
| Keyboard | 18 Tabs from the top of the library: skip link, sidebar, search, collections, actions, all with a visible ring; shortcuts window: focus inside, 30 Tabs without leaving it, Escape returns focus to the opening button; canvas: Tab leaves it (no trap) |
| Accessibility tree (Chromium) | 0 controls without a name; landmarks: banner (skip), navigation (library, tabs, pages), main (editor), search, complementary (Learn), outline regions; canvas as `application` with its description |
| Note outline | text block added with the keyboard and typed, read in the outline; object selected from the outline (selection 1); writing "bonjour le monde": "Handwriting recognized: bon'our le monde" 14 s after the stroke (index at rest, models cached) |
| Zoom 200% (640 × 410 px CSS) and system font ×2 | library, settings, shortcuts, editor, window: no horizontal scrolling or clipped text (bench detector + screenshots); forced colors, increased contrast, reduced motion: screenshots checked |
| Non-regression | p4 (including live, Cyrillic, fonts, export) and sync4 pass; latency **p50 8.2–8.3 · p95 16.2 · p99 16.6–17.2 ms**; TTI 0.22 s cold, 0.17–0.23 s from cache; main wasm 5.44 MB gzip (+0.01) |
| VoiceOver | **not done**: AppleScript control of VoiceOver is not authorized on this Mac (`SCREnableAppleScript` missing) and enabling it is a system security setting; only the Chromium accessibility tree was checked |

### Measurements (Intel i9-9880H Mac, Radeon Pro 5500M, shared and loaded machine)

Benchmark: `dowzeNote.replay()` and the `window.dowzeNote` hooks (see the app README), driven via CDP in
headless Chromium (disposable profile); the built-in browser panel of the Claude app is used to
check screens but limits its images to ≈ 1 per second when hidden and refuses
service worker registration ("unknown error when fetching the script"): latency measurements
and the offline test were therefore done in that Chromium.

| Measurement | Value |
|---|---|
| Main wasm (`wasm-release` profile, LTO, `opt-level = "s"`, without `wasm-opt`, not installed here) | **17.3 MB** raw · **6.65 MB gzip -9** · **5.37 MB brotli** (before these fixes: 23.1 / 9.1 / 7.5; phase 1: 17.6 / 6.7 / 5.5); binding JS 211 KB. Moved out: PDF rendering engine (import and models via the PDF Web Worker, `.note` import in the on-demand module), syntax highlighting grammars (`syntaxes.bin`, 0.96 MB, loaded after startup), capture Opus encoder (audio worker) |
| …including the remaining audio (playback: symphonia; editing: ropus) | ≈ 0.7 MB gzip, in the main module (nb-audio service) |
| Export module (PDF, page images, `.note` import), loaded on demand | 12.8 MB raw · 5.4 MB gzip |
| PDF Web Worker module (tiles, import geometry, template previews), precached | 3.9 MB raw · 1.7 MB gzip |
| Audio Web Worker module (nb-audio session: resampling, Opus, Ogg), precached | 0.40 MB raw · 0.19 MB gzip |
| Time to interactive (interface mounted), local server | **0.18–0.22 s** cold (18.1 MB transferred, `syntaxes.bin` included, loaded afterwards) · **0.15–0.17 s** from the service worker cache (3 runs, fresh profiles; before: 0.21 / 0.19 s) |
| Input latency → `present()` (240 Hz stylus replay, 40 words, WebGPU, MSAA ×4, 2040 × 1536 px) | blank note: **p50 8.4–8.7 · p95 16.3 · p99 16.8–17.6 ms** (2 runs); PDF page after scrolling through 40 pages: **p50 8.9 · p95 16.6 · p99 18.2 · max 22.9 ms**; shared view and audio playback: see phase 2 (p95 ≤ 16.6 ms) |
| First second of recording (replay in progress, recording started during writing; audio context and worklet prepared when the editor opens, encoding in the worker) | 3 takes: frame gap **p99 17.0 / 17.0 / 18.5 ms**, max 17.2–18.7 ms, no long frame; per-frame CPU **p99 0.4–0.7 ms**; p99 latency 16.5–17.3 ms (before: stalls of 0.5 to 1 s on the first pass) |
| Resuming an interrupted take (tab closed at 6.1 s of recording) | reopened at the next startup: **5.0 s** take validated in its note (Ogg pages written to IndexedDB every 250 ms); takes of 3 s or less are discarded by nb-audio |
| 200-page PDF (generated by us) | import 100 ms (geometry read in the worker); open 2.1 s; wasm memory ≈ 43 MB after scrolling 40 pages and the replay; 48 MB tile cache in the worker, 16 MB on the page side |
| PDF page change (40 pages, one every 250 ms) | main-thread per-frame CPU **p50 1 · p95 3.5 · max 6.5 ms**; frame gap p50 16.7 · p95 18.6 ms; no frame > 50 ms |
| Thumbnails | note (every 40 ops and when leaving the note) and manager pages, via asynchronous GPU readback; 8 PDF page thumbnails displayed in under 1 s; stickers (selection area) |
| Export | 200-page PDF: 0.35 MB in 0.16 s (module loaded); `.ntb`: 29 KB in 7 ms; one page as PNG (scale 2) 0.4–1.5 s, JPEG 0.3–1 s; Markdown / RTF / TXT < 5 ms; library archive (5 notes) 0.3 MB |
| Offline | reload without a network: the application starts and shows the library from IndexedDB |
| Sign-in and synchronization (local `server/`, PostgreSQL 55432, two Chromium instances and two IndexedDBs) | email link sign-in in each browser (link read in the dev server log, opened in a new tab); "Synced" status on both sides; the note created by A appears in B's library; strokes from A received by B in 150 ms, from B received by A in 150–300 ms; same number of entities on both sides |
| `.apkg` import (100 cards, `collection.anki21`) | 100 cards, cloze texts converted, HTML simplified (pure-Rust SQLite reader in nb-ntb, same cards as SQLite in the tests) |
| Update | new service worker version → "Update" banner → reload onto the new version |

The main module contains neither the PDF export, nor the PDF rendering engine, nor the capture encoder,
nor the syntax highlighting grammars (see "Wasm size" in the app README, `twiggy` analysis). What mainly
remains is wgpu (WebGPU + WebGL2/naga), nb-text's embedded fonts and text shaping (parley, skrifa, harfrust),
symphonia (audio playback), serde_json and Dioxus. `wasm-opt -Oz` runs in CI.

Benchmarks: `apps/dowze-note-web/bench/` (Node scripts for headless Chromium, see the app README).
Phase 2 benchmark: CDP script (editing commands, cropping, tabs, shared view, focus mode,
presentation, templates, stickers, image → ink, rich text, search, study, exports, audio
with a fake microphone `--use-fake-device-for-media-stream`); screenshots `apps/dowze-note-web/captures/p2-*.jpg`.

## Web and PWA — old Dioxus prototype (`apps/dowze-note`)

```bash
dx serve --platform web --features web --no-default-features          # development
dx bundle --platform web --release --features web --no-default-features --out-dir dist/web
```

The `public/` folder contains `manifest.webmanifest`, `sw.mjs` (offline service worker, copied as is) and the icons.

> macOS note: if the project is on the Desktop, macOS may prevent tools downloaded by Dioxus
> (esbuild) from reading that folder. The build then stalls. The service worker has the `.mjs` extension so it does not
> go through esbuild. To add other `.js` files, grant Desktop access to Terminal
> (System Settings → Privacy & Security → Files and Folders) or move the project.

On an HTTPS server (or `localhost`), the browser offers to **install** the application. After that, it works
without a network. Notes are stored in IndexedDB (persistent storage requested).
GitHub Pages now publishes the new shell (`apps/dowze-note-web`); the `web` job still builds this prototype as an artifact.

## Android

> The old `dx … --platform android` path (Dioxus prototype) is replaced by the **100%
> Rust** shell `apps/dowze-note-android`: Slint + nb-render canvas, AccessKit TalkBack bridge, Android driven by
> JNI, Java classes required by Android generated as DEX bytecode by Rust (no Java sources), without
> Gradle. Details: `apps/dowze-note-android/README.md`; decision: `docs/adr/ADR-001-interface.md`
> (Android addendum).

1. Prerequisites: JDK 17, SDK (`platforms;android-35`, `build-tools;35.0.0`, `platform-tools`), NDK
   `27.2.12479018`, targets `aarch64-linux-android` and `x86_64-linux-android`, pdfium
   (`engine/crates/nb-pdf/scripts/fetch-pdfium.sh android-arm64` and `android-x64`).
2. ```bash
   cd apps/dowze-note-android
   cargo test -p dexgen -p dowze-note-android-core -p xtask   # host tests
   cargo xtask apk --abi x86_64                          # debugging, emulator
   cargo xtask apk --release                             # arm64-v8a + x86_64
   cargo xtask aab --release                             # Play Store
   cargo xtask install && cargo xtask run
   ```
3. Production signing: `DOWZE_NOTE_ANDROID_KEYSTORE`, `DOWZE_NOTE_ANDROID_KEY_ALIAS`,
   `DOWZE_NOTE_ANDROID_KEYSTORE_PASS` (otherwise the debug key, with a warning).

## iOS / iPadOS

> The old `dx … --platform ios` path (Dioxus prototype) is abandoned: Dowze Note for iPad and iPhone
> is now **UIKit driven from Rust** (`objc2`), with no Swift or Objective-C — see
> `docs/adr/ADR-001-interface.md` (final decision) and `apps/dowze-note-ios/README.md` (architecture,
> details, developer account, provisioning, TestFlight).

**Today, without Xcode** (Command Line Tools only) — compile check and tests:

```bash
cd apps/dowze-note-ios
./scripts/check-ios.sh     # host tests + check + clippy -D warnings (aarch64-apple-ios, -sim, x86_64-apple-ios) + Info.plist
```

**With Xcode**:

1. Install Xcode, then:
   ```bash
   sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
   sudo xcodebuild -license accept
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
   ```
2. Simulator (target chosen according to the Mac, Intel or Apple silicon):
   ```bash
   cd apps/dowze-note-ios && ./scripts/build-ios.sh sim
   ```
3. Device (Apple Developer team, development profile, developer mode on the iPad):
   ```bash
   DOWZE_NOTE_TEAM_ID=ABCDE12345 ./scripts/build-ios.sh device
   ```
4. TestFlight / App Store (App Store profile, "Apple Distribution" certificate, App Store Connect API key):
   ```bash
   DOWZE_NOTE_TEAM_ID=ABCDE12345 ASC_KEY_ID=… ASC_ISSUER_ID=… DOWZE_NOTE_BUILD=42 ./scripts/build-ios.sh ipa
   ```
5. Optional, Xcode project (debugging, Instruments): `brew install xcodegen`, then
   `DOWZE_NOTE_TEAM_ID=ABCDE12345 ./scripts/gen-xcode.sh && open DowzeNote.xcodeproj` (no Swift /
   Objective-C sources: a script phase runs `cargo build` and places the executable in the bundle).

The script assembles `DowzeNote.app` without an Xcode project: Rust executable, `Info.plist` (scenes, microphone /
speech recognition / photos / camera permissions, background audio, external screen scene, `.ntb` `.note` `.pdf` types,
images, study cards, library archive, UTI, open in place),
asset catalog compiled by `actool` (icon, colors), `codesign` signing, installation by
`simctl` or `devicectl` (`ios-deploy` fallback). Targets: iOS / iPadOS 17 or newer.

Local transcription (whisper.cpp, default `transcribe` feature) requires **cmake** and a
C++ compiler (`brew install cmake`). Without the iOS SDK, `check-ios.sh` checks it with
`GGML_BLAS=OFF GGML_NATIVE=OFF`; `--no-default-features` removes it. The Info.plist also declares the
`dowze-note://` scheme (return from calendar and Stripe sign-in), local network access
(self-hosted Dowze Note server) and reminder notifications. In-app purchases: native StoreKit
(no Swift); enable "In-App Purchase" on the app ID, create the products
`ch.dowzenote.{notes,study,study_max}.{monthly,yearly}` in App Store Connect, and give the server the
In-App Purchase key (`DOWZE_NOTE_APPLE_IAP_KEY_ID`, `DOWZE_NOTE_APPLE_IAP_ISSUER_ID`, `DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY`).
Sign in with Apple: enable the capability on the app ID (the
`com.apple.developer.applesignin` entitlement is in `resources/DowzeNote.entitlements` and
`resources/xcode/DowzeNote.entitlements`). The bundle contains `PrivacyInfo.xcprivacy` (privacy
manifest); `check-ios.sh` validates it and a host test compares it with
`docs/conformite/app-store-confidentialite.md`.

## Tests

```bash
cargo test -p dowze-note-core -p dowze-note-import
cargo build -p dowze-note-core -p dowze-note-import --target wasm32-unknown-unknown
```

Tests for importing Notability files from real files only run if `DOWZE_NOTE_NOTABILITY_SAMPLES` points to a
folder containing `.note` / `.ntb` files. Those files are not provided.
