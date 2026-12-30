# Dowze Note Web — a Rust DOM shell around the wasm canvas

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Dowze Note's Web and PWA application, compliant with `docs/adr/ADR-001-interface.md` (option “B-Web”):
the interface (library, editor, menus, settings) is an **accessible DOM written in Rust with
Dioxus web**; the page is a `<canvas>` drawn by **nb-render** (WebGPU, WebGL2 fallback); all screen
logic comes from **nb-app**. No Slint, no ink in SVG. The design is that of the desktop app
(`apps/dowze-note-desktop`, screenshots from `spikes/s1-ui/captures/`): warm paper, teal `#1d8582`,
Lucide icons.

```text
apps/dowze-note-web/
  Cargo.toml              standalone workspace (neither the root nor engine/)
  build.sh                cargo + wasm-bindgen (+ wasm-opt if installed) → dist/
  crates/dowze-note-export     on-demand PDF export module (pkg-export/: krilla and its
                          font outside the main module)
  crates/dowze-note-pdf-worker PDF Web Worker module (pkg-pdf/: nb-pdf only): tiles, geometry
                          of pages to import, template previews
  crates/dowze-note-audio-worker audio encoding Web Worker module (pkg-audio/: nb-audio session)
  crates/dowze-note-recognize-worker recognition Web Worker module (pkg-recognize/: rten,
                          PP-OCRv5, Pix2Text MFR optional), loaded on demand
  crates/dowze-note-services   on-demand services module (pkg-services/: nb-calendar calendar
                          + chrono-tz time zones, Learn / chat nb_app::learn)
  crates/dowze-note-views      Learn views and commands exchanged as JSON with pkg-services
  patches/two-face        trimmed two-face: syntax highlighting grammars loaded after startup
  src/
    lib.rs      startup: storage, controllers, keyboard, drag and drop, Dioxus
    core.rs     tab state (LibraryController, EditorController, UiState, PDF) and actions
    persist.rs  IndexedDB (nb-store IdbStore) → nb_app::store::Server (LocalServer), deferred
                writes (take_changes), persistent storage, multi-tab
    canvas.rs   nb-app CanvasView on <canvas id="ink">: coalesced/predicted PointerEvents (+ roll),
                image blocks (set_asset_source), non-blocking thumbnails (begin_thumbnail +
                Readback::try_take), measurements, replay
    pdfworker.rs PDF backgrounds: nb-render provider whose tiles are rendered in the Web Worker
                (web/pdf-worker.mjs); cancellation of stale requests at end of frame
    text.rs     IME bridge (hidden textarea) to the nb-app text session (EditCommand::Text*);
                text, caret, selection drawn by the canvas (CanvasView.text)
    engines.rs  search (nb-search index maintained by ops) and synchronization (nb-sync,
                browser WebSocket), 150 ms clock
    audio.rs    nb-audio via AudioController: WebAudio playback, synchronized playback; audio bar
    capture.rs  off-main-thread capture: context and worklet prepared when the editor
                opens, PCM from the worklet to the encoding Web Worker, takes written to
                IndexedDB every second and recovered at startup
    account.rs  account: email-link sign-in (PKCE), device, synchronization
    net.rs      shared HTTP executor for services (synchronization, calendar, billing)
    services.rs loading of pkg-services, page store served to the module (postcard)
    transcribe.rs server transcription (§14), panel and search in transcriptions
    live.rs     live transcription (§14.2, WebSocket): Ogg chunks every 3 s, captions
    locale.rs   language (browser or setting) and Fluent catalogs loaded at runtime
    fonts.rs    font packs loaded at runtime (latin at startup, the rest on demand)
    recognize.rs recognition (rten worker, line cache, OCR, LaTeX by the server), graphs
    learn.rs    Learn / chat panel (pkg-services views, insertion into the note)
    calendar.rs “Upcoming”, calendar, reminder card (pkg-services views)
    billing.rs  billing: entitlements, gates, prompt, Stripe Checkout and portal
    pdfimport.rs PDF and template import without a rendering engine in the main module
    present.rs  presentation (Window Management API, otherwise window.open; canvas captureStream)
    hooks.rs    test hooks window.dowzeNote.* (state, study, archive, synchronization)
    io.rs       import (PDF, images, .ntb, .note), PDF / PNG / JPEG export (on-demand module),
                .ntb, Markdown / RTF / TXT, library archive, print, update
    keys.rs     keyboard shortcuts
    ui/         Dioxus components: library, editor (tabs, shared view, focus mode),
                toolbox, popovers, pages, modals, settings, note search and
                links (find.rs), switcher, templates, stickers (extras.rs), study (study.rs)
  web/          index.html, boot.mjs, sw.mjs, manifest.webmanifest, style.css, icons/,
                recognize-worker.mjs, billing/{success,cancel}/ (Stripe Checkout returns)
  captures/     verification screenshots
```

## Build and run

Prerequisites: Rust stable with the `wasm32-unknown-unknown` target, `wasm-bindgen-cli` **0.2.130**
(same version as the `wasm-bindgen` crate), and optionally `wasm-opt` (binaryen). No JavaScript
tools: no esbuild, no npm (see `docs/BUILD.md`, macOS note).

```sh
cd apps/dowze-note-web
./build.sh                       # wasm-release profile (LTO, opt-level s) → dist/ (+ pkg-export,
                                 # pkg-pdf, pkg-audio, syntaxes.bin)
PROFILE=dev ./build.sh           # quick build for development
cd dist && python3 -m http.server 8093   # http://localhost:8093/
```

`CARGO_TARGET_DIR` defaults to `apps/dowze-note-web/target`. The build writes the version
(`date-empreinte du wasm`) into `index.html`, `boot.mjs` and `sw.mjs`, and the list of files that the
service worker caches.

URL parameters: `?webgl` forces the WebGL2 fallback (`desynchronized` context).

## What is done, by screen (`docs/specs/ecrans/`)

| Screen | Status |
|---|---|
| 01 Sign-in / onboarding | Welcome screen on first launch, local mode without an account; sign-in via email link (Settings › Account): `POST /v1/auth/magic-link` with PKCE, link return to the app (`?code&state`), code exchange, device registered, synchronization enabled, account notes added to the library, sign-out |
| 04 Library | Sidebar (All, Recent, Favorites, Unfiled, Recently deleted), collapsible folder / subject / separator tree, search by title with recent searches (5), grid or list, sort (creation, modification, name), multi-selection and selection bar, drag a note onto a folder or “Unfiled”, drag a folder (before / inside / after), real note thumbnails, empty states |
| 05 Note menu | Open, Rename, Duplicate, Favorite, Move…, Export PDF / .ntb, Delete (trash + “Undo” in the toast); right-click or ⋯ |
| 06 Folder menu | New subfolder (6 levels at most), New note here, Rename in place, Edit (color, emoji), Import here, Delete (notes → trash) |
| 08 New note | Note, whiteboard, note with paper choice (blank, ruled, grid, dotted; Letter, A4, Legal, A5) |
| 10 Editor | Bar (back, library beside it, editable title, Paginated / Unpaged layout with confirmation, pages, insert, search ⌘F, shared view, focus mode, presentation, synchronization status, options), nb-render canvas, page navigator, zoom bar (steps 10–500%), “outside the pages” banner, read-only |
| 39 Multiple notes | Tabs for open notes, ⌘K switcher (⏎ open, ⌥⏎ open to the right), shared view (two nb-app canvases in a single `<canvas>`: right panel rendered off-screen then copied), “Swap” button, active panel on touch; focus mode (bars hidden, Escape); presentation on another screen (Window Management API, otherwise `window.open` window), canvas copied via `captureStream` |
| 09 Templates | nb-app catalog (previews rendered by nb-pdf, portrait / landscape), new template page or new note |
| 11 Toolbox | nb-app tools (pen, pencil, highlighter, eraser, text, selection, shapes, insert, microphone, hand, magnifier, tape, ruler, laser, quill), undo/redo, letter shortcuts and ⌘1…⌘9, customization (order, copies, hide, top / bottom position) |
| 12 Pen / highlighter | Recent colors (7), compact palette (16) and extended palette (14 × 5), HEX, eyedropper (browser EyeDropper API, otherwise canvas pixel on next press), thickness 14 steps, style (pressure, fixed, dashes, dots), stabilization, style tray (8) |
| 13 Eraser | Whole / partial stroke, 12 sizes |
| 14 Selection | Lasso or rectangle, move; `EditCommand` bar: cut, copy, paste, duplicate, delete, group / ungroup, layers (front, forward, backward, back), lock (right-click on the page: unlock), thickness, color, save as sticker; image only: crop (8 handles on the canvas, Done / Reset / Cancel), rotate, flip, convert to ink (nb-app vectorization) |
| 15 Shapes | 8 shapes, fill; perfect shapes by “draw then hold” |
| 16 Text | nb-app text session: zones, table cells, unpaged note body; IME (composition), clipboard (HTML), Markdown, “/” and “:” menus; bar: bold, italic, underline, strikethrough, lists, checkboxes, sizes, colors, link (⌘K: address / text popover, ⌘ + click opens), table operations; find and replace in the note (⌘F, case, whole word, highlighted occurrences); tables (Insert menu) |
| 17 Stickers | Selection saved as a sticker (thumbnail rendered off-screen), insertion from the Insert menu |
| 19 Options | Export PDF / .ntb / Markdown / RTF / TXT / pages as PNG or JPEG, print, paper, template page, study cards, customize, duplicate, delete, settings |
| 24 / 25 / 28 Learn and chat | Learn panel (Summary, Quiz, Flashcards, Chat tabs): streaming tasks, insertion in a single undo step, quiz session, flashcards arriving through synchronization, chat on the note or the whole library with threads, tools requiring consent, cancel, retry; AI usage badge |
| 27 Transcription | “Transcribe” button per recording, transcription by the server, time-stamped segments (current segment highlighted during playback), language, copy, search in transcriptions → playback at that instant; transcriptions indexed in library search |
| 37 Graphs | Insert → Graph… (one or two functions, bounds, grid, notable points, π), “Edit graph”, Convert → Graph |
| Convert (ink selection) | Text (PP-OCRv5 in a worker), LaTeX formula (server, or local Pix2Text as an option), graph; models downloaded once (Settings › Writing and drawing); OCR of scanned PDF pages and imported images |
| 43 / 52 Subscription | “Subscription” card (plan, due date, gauges, offers, code, portal), gate prompts (note limit, chat, Learn, server refusal), Stripe Checkout and return to the app |
| 49 / 50 Calendar | “Upcoming” at the top of the library, day-by-day calendar, sources (Google, Outlook, ICS), manual event, syllabus import, courses (ICS export), “Take notes” / “Record” / “Join”, reminder card and system notification |
| 21 Export | PDF and page images (on-demand module: nb-pdf / krilla, nb-text text), `.ntb` (nb-ntb), Markdown / RTF / TXT text (`EditCommand::ExportText`); archive of the whole library (zip) and restore (Settings › Account); downloads via `Blob` |
| 23 Pages | Page list with real thumbnails (`ThumbnailArea::Page`), go to, bookmark, rotate, insert after, duplicate, delete, reorder (drag or Alt + arrows), paper — all through `EditCommand` |
| 26 Audio | nb-audio through `AudioController`: record (⌘R; microphone `getUserMedia` → AudioWorklet → Opus Ogg encoding Web Worker, nothing on the main thread), pause, stop, VU meter; recording written to IndexedDB every second and recovered at startup if the tab was closed; WebAudio playback (Space, ±10 s, scrubber, speeds, list: play, rename, export Ogg / WAV, delete); synchronized playback: ink written after the position is dimmed or hidden |
| 28 Search | nb-search index kept up to date by ops, search at idle; highlighted excerpts (text, handwriting, PDF…) on library cards; opening a note from search opens ⌘F on the query |
| 33 Study | Study cards panel: decks, cards (add, suspend, delete), review session (show answer, 4 ratings with due dates), TXT / CSV / Anki `.apkg` import (free plan limit), CSV export |
| 41 Settings | Account (local mode, storage, library archive), appearance, editor, writing, library, **synchronization** (server address, token, status, pending ops, peers; disabled by default), recently deleted, about |
| 54 Errors | Error modal, writing-unavailable banner with “Retry”, canvas unavailable (no GPU), read-only tab, offline, update available |

Accessibility: ARIA roles (`tree`, `toolbar`, `menu`, `dialog`, `radiogroup`, `switch`…), labels
on all icon buttons, keyboard navigation (arrows in the toolbox, the menus and the page manager;
Escape; focus trapped in modals and returned on close), canvas announced as an application.

## Accessibility (WCAG 2.2 AA)

- **Structure**: landmarks (`nav` Library, `main` list or editor, `search`, open-note tabs in
  `nav`), “Skip to content” link at the top, linked dialog titles (`aria-labelledby`), arrow-key
  toolbars (`roving_keys`), `aria-pressed` / `aria-checked` / `aria-current` / `aria-selected`
  states, valid lists and trees (no more nested interactive elements or orphaned roles).
- **Windows** (`a11y.rs`): all trap Tab / ⇧Tab and close on Escape (settings, library dialogs,
  calendar, prompt, graph, shortcuts); `a11y::track_layer` remembers the element that had focus when
  a window or menu opened and restores it on close (otherwise canvas or list).
- **Announcements**: `#sr-polite` / `#sr-assertive` regions in `index.html`; toasts and ongoing
  operations (`role=status`), synchronization status and errors, recording start / pause / stop,
  live transcription captions (`role=log`), transcription and recognition states.
- **Canvas**: `role=application` with a summary (`aria-describedby`); **note outline** right after
  in tab order, hidden while none of its elements has focus and then shown as a panel: body and block
  text in reading order (page by page, top to bottom), stroke count and handwriting recognized by
  the recognition index when it exists, named objects (text block, image, shape, formula, table,
  recording) that can be selected with the keyboard (selection bar afterward), “Edit” a text block,
  “Add a text block” on a page (pointer alternative). Outline recomputed at most once per second
  while writing.
- **Keyboard**: visible focus ring everywhere (2 px + halo, 3 px on the canvas), tab order following
  the screen, **Keyboard shortcuts** window (`?`, `⌘/`, keyboard button in the sidebar); single-letter
  shortcuts (tools) respond only when the canvas has focus (2.1.4); the IME bridge is outside the tab
  order; the collapsed sidebar (narrow screen) is removed from the tab order.
- **Contrast**: revised tokens (teal `#136966` in light, `#4fc2ba` in dark; secondary text,
  danger, `--border-strong` for fields ≥ 3:1); all text / background pairs ≥ 4.5:1 in both themes
  (axe, `color-contrast`). `prefers-contrast: more` strengthens borders and secondary text;
  `forced-colors` (Windows high contrast): icons in `CanvasText` / `ButtonText`, states via
  `Highlight` outline, visible borders; `prefers-reduced-motion` disables animations, transitions
  and animated scrolling.
- **Text size**: `html { font-size: 87.5% }` and sizes in `rem` (follow the browser and system font
  size); controls in `min-height`; windows, note grid and settings navigation sized in `rem`;
  verified at 200% zoom (640 px CSS) and with the default font doubled, with no horizontal scrolling
  and no clipped text (`a11y-zoom.mjs`). Icons keep their pixel size (they follow zoom, not font
  size).
- **Not verified**: real VoiceOver (see docs/BUILD.md), NVDA / JAWS, reading of unrecognized
  handwriting (the outline only gives the stroke count), keyboard drawing (2.1.1 exception: the
  trace depends on the path).

## Persistence and tabs

- **nb-store**: `IdbStore::open` loads the IndexedDB database `dowze-note` into a `MemStore`; each
  write marks rows, which are then written in **one IndexedDB transaction per batch** (write-ahead
  log of ops, like `IdbStore::flush`); write also when the tab is hidden.
  `navigator.storage.persist()` is requested at startup.
- **Single writer**: Web Locks lock `dowze-note-writer`. The first tab writes; the following ones are
  read-only (banner, editing disabled) and re-read IndexedDB when the writer announces a write
  (BroadcastChannel `dowze-note`). “Use here”: the writer writes what remains, releases the lock and
  switches to read-only. A SharedWorker hosting storage was not chosen: `Store` (nb-store) and nb-app
  traits are synchronous, a SharedWorker only replies via messages.

## PWA

`manifest.webmanifest` (installable, 192/512 icons + maskable, handling of .pdf/.ntb/.note files),
`sw.mjs`: cache versioned per build, cache-first assets, network-first navigation with cache fallback,
new version pending until clicking “Update” (`SKIP_WAITING` message, reload). All URLs are relative:
the site works under a subpath (GitHub Pages).

## Languages (nb-i18n, runtime catalogs)

All shell strings are keys `web-<module>-…` from the nb-i18n `shell` catalog
(`engine/crates/nb-i18n/locales/shell/{fr,en}.ftl`, “Web shell” block) read through
`util::t(clé)` / `util::tf(clé, args)`; technical names remain hardcoded (wgpu labels, device name,
bench and `window.dowzeNote` messages). nb-app has the `i18n-runtime` feature: no catalog in the
wasm. `locale.rs`: `set_locale(langue)`, then for each `(langue, espace)` of `needed_catalogs`
`i18n/<espace>/<langue>.ftl?v=<empreinte>` (fingerprints from `i18n/manifest.json`, written by
`engine/crates/nb-i18n/tools/export-catalogs.sh` in `build.sh`) → `add_catalog`; the interface is
mounted afterward (startup screen until then). Language: the browser's, or the Appearance → Language
setting (`localStorage["dowzeNote.locale"]`, the page reloads). `<html lang dir>` follows (`rtl`
for Arabic and Hebrew). The service worker precaches fr and en; the page sends it the files of the
current language (`CACHE_LOCALE`), which it keeps and carries over when the next version installs:
offline startup in the user's language. The other 21 languages fall back to English for `web-` keys
until translated. The on-demand modules (`pkg-services`, `pkg-export`) also have `i18n-runtime`: the
page gives them the already-loaded catalogs (`loaded_catalogs` / `catalog_text`, with no second
download) via `svc_add_catalog` then `svc_set_locale`, and `add_catalog` / `set_locale` before the
first export. Messages with a count pass a number (`util::tn`, `Arg::from(n)`) and their catalogs
have a selector `{ $n -> [one] … *[other] … }` (“1 note”, “2 notes”). Sidebar collection titles come
from `Collection::title()` (nb-app). Bench: `bench/i18n.mjs`.

## Fonts (nb-text without `embedded-fonts`)

The module contains only nb-text's minimal fallback (instantiated Inter, ASCII + Latin-1, 16 KB
gzip, same metrics as Inter). `fonts.rs`: package `latin` (2 files, 244 KB gzip, precached) loaded at
startup without delaying the mount; when a note opens and then every 2 s if its log has changed,
`missing_packs_for_note` (`mono`, `extended`, `hebrew`, `arabic`, `math`); an image is requested
after each `register_pack` (`CanvasView::sync` redoes text, labels and tiles). Files copied by
`build.sh` into `dist/fonts/` (paths from the `nb_app::fonts::manifest()` manifest), cached by the
service worker on first use. **CJK and emoji: no font shipped** (`external_scripts_for_note` is only
logged); these characters remain invisible. Export (`pkg-export`) keeps `embedded-fonts`: on-demand
module, fonts included, `fonts_ready()` always true. `dowzeNote.fontsState()` for the benches.

## Test hooks (`window.dowzeNote`)

| Hook | Role |
|---|---|
| `dowzeNote.replay(n, stylet)` | replay of `n` cursive words (simulated 240 Hz stylus, predicted samples) in the same queue as real `PointerEvent`s |
| `dowzeNote.stats()` / `dowzeNote.resetStats()` | input → presentation latency, queue wait, CPU per frame, inter-frame gap |
| `dowzeNote.importBytes(nom, Uint8Array[, "note"])` | import without a file picker |
| `dowzeNote.exportTest("pdf" \| "ntb" \| "md" \| "rtf" \| "txt" \| "png" \| "jpeg")` | export without download (size, duration) |
| `dowzeNote.textDebug()`, `dowzeNote.textInsert(t)`, `dowzeNote.textKey(k, ⌘)` | text state and commands |
| `dowzeNote.state()` | editor state (pages, selection, crop and handles, tabs, shared view, modes) |
| `dowzeNote.studyImport(nom, octets)` | study card import without a picker |
| `dowzeNote.libraryExport()` / `dowzeNote.libraryRestore(octets)` | library archive |
| `dowzeNote.configureSync(url, jeton)` / `dowzeNote.syncState()` | synchronization (convergence bench) |
| `dowzeNote.audio("record" \| "stop" \| "play" \| "hide" \| "dim" \| "seek0")`, `dowzeNote.audioState()` | audio |
| `dowzeNote.openNote(id)`, `dowzeNote.setting(clé)`, `dowzeNote.armPick()` | open a note by identifier, read a setting, eyedropper without the EyeDropper API |
| `dowzeNote.wasmMemory()` | linear wasm memory |
| `dowzeNote.fontsState()` | registered font packs, handwriting without a font |
| `dowzeNote.a11yOpen(nom)`, `dowzeNote.a11yHelp()` | opens a window or panel by name (accessibility bench: `settings-<section>`, `rename`, `move`, `delete`, `empty-trash`, `customise`, `paper`, `error`, `switcher`, `templates`, `find`, `study`, `learn`, `calendar`, `graph`, `help`, `pages`, `open-first`, `theme-dark` / `theme-light`, `close`) |

Benches (`bench/`, Node ≥ 22, headless Chromium launched with `--remote-debugging-port=9333`,
`--enable-unsafe-webgpu` and, for audio, `--use-fake-device-for-media-stream
--use-fake-ui-for-media-stream --autoplay-policy=no-user-gesture-required`): `bench.mjs` (time to
interactivity, 200-page PDF, latency, offline, update), `lat.mjs` / `lat2.mjs` (latency, also during
recording and in shared view), `tti.mjs`, `p2.mjs` (phase 2 features), `p3.mjs` (recording start,
resuming an interrupted take, first strokes after creating a text zone, `.apkg`, eyedropper; with
`ONLY_LOGIN=1 SLOG=<journal du serveur>`: email-link sign-in and synchronization between two
browsers, second Chromium on port 9334), `sync.mjs`, `i18n.mjs` (languages, offline), `a11y.mjs`
(axe-core on all screens, light and dark; keyboard, focus, accessibility tree, note outline;
`AXE=<axe.min.js>` or `npm install --prefix bench axe-core@4.10.3`), `a11y-zoom.mjs` (200% zoom,
system font ×2, forced colors, increased contrast, reduced motion; clipped text, horizontal scrolling,
screenshots in `SHOTS`). Data: `bench/gen/` (`mkpdf.py`, `mkapkg.py`).

## Measurements

See the “Measurements” section of `docs/BUILD.md` (wasm size, time to interactivity, latency, memory
with a 200-page PDF).

## Dependency on nb-app

The shell depends directly on `nb-app` with the `canvas`, `pdf`, **`text`** (nb-text without Typst
math), `transcribe` (no engine on wasm: view, persistence, search), `recognize` (core: segmentation,
line rendering, index; engines in the worker), `plot`, `billing`, `learn` (insertion into the note;
the service runs in `pkg-services`) and **`audio`** (the shell's `audio` feature, on by default)
features. `pkg-services` depends on nb-app with `calendar` and `learn`. All editing goes through
`EditorController::apply_with(EditCommand, …)`; the shell keeps only the DOM, platform inputs and
browser services (WebSocket, fetch, getUserMedia, WebAudio, windows, Notification). Storage:
`nb_app::store::Server` / `Client` (`LocalServer` on wasm). Language: `nb_app::i18n::set_locale` at
startup (French by default until all shell texts are keys of the “shell” catalog;
`localStorage["dowzeNote.locale"] = "auto"` follows the browser); account, sign-in, assets being
downloaded and server copy already use the `auth-*`, `account-*`, `editor-*`, `library-*` keys.

## Shared view, presentation

- A single `<canvas>`: the left panel is rendered directly into the surface (`Renderer::render_view`
  with a viewport), the right one by its own `CanvasView` into an off-screen texture, copied into the
  surface (one extra pass, in shared view only). `Session` of the active panel = `core.session`, the
  other = `core.other`; touching the other panel activates it; “Swap” also swaps the canvases.
- Presentation: `window.getScreenDetails()` (“window management” permission) chooses a screen other
  than Dowze Note's and places the window there; without the API, an ordinary `window.open` window.
  The window shows `canvas.captureStream()` cropped to the presented panel; Escape or closing the
  window stops it.

## Synchronization

Disabled by default (`dowzeNote.sync.url` empty). Signing in to the account (email link, see
`src/account.rs`) enables it by itself: the device is registered (`POST /v1/devices`) and becomes the
synchronization device, the access token is refreshed when it expires. The service
(`nb_app::sync::SyncService`) only runs in the writer tab; transport
`nb_sync::web::WebSocketTransport`; the sign-in link opened in a new tab makes that the writer tab.

- **Library** synchronized by nb-app: full re-read (`GET /v1/library`) and deltas, local private space
  renamed to the server's, “Shared with me” spaces (`shared` collection of the view model, shown when
  it contains notes). Local changes (creation, rename, folders, trash…) become mutations: on each
  clock tick (150 ms), if the interface changed, the library is compared with the previous reference
  (`library_changed_locally`, like `AppCore` around library commands), then the reference is taken up
  again after each application of server changes.
- **Synchronization HTTP queue** (`SyncService::take_requests`: library, log catch-up, chunked asset
  upload with resume, `Range` download) executed by the shared executor `net::execute` (also used by
  the calendar and billing), responses through `http_response`.
- **Missing assets** (`missing_assets`): placeholders in their place on the page (image, PDF page)
  and an “attachments downloading” badge; on arrival (`NoteEvent::AssetArrived`) backgrounds and
  textures are rebuilt.
- **Duplicating** a note known to the server: server-side copy (`duplicate_on_server`), the copy
  arrives through the library; otherwise local copy.
- Session site: assigned replica if known, otherwise provisional site (`nb-sync`).

Settings › Synchronization: manual address and token (advanced), status, pending ops, peers.

## Server services (transcription, recognition, Learn, calendar, billing)

| Feature | Where | Notes |
|---|---|---|
| Transcription | main module (`transcribe.rs`, `TranscribeController::without_engine`) | server §14: audio asset (`/v1/assets/prepare` + `PUT`), `POST /v1/transcriptions`, tracking; `insert_transcript` (persistence, search); Audio panel: segments, current segment highlighted, search → playback at that instant (`SeekTo`) |
| Live transcription | main module (`live.rs`) | §14.2 WebSocket `/v1/live-transcription` (`LiveTranscription` gate): “Live” button in the recording bar (`localStorage["dowzeNote.live"]`); `start` message (token, note, take, `ogg-opus`, language), then every 3 s a binary frame `[index u32][début ms i64][en-têtes Ogg + pages depuis le dernier envoi]` read from the current take; `partial` (italic) and `final` in a caption above the bar; on stop, last chunk + `finish`, and the `finished` transcription is attached to the recording (`attach_latest`) |
| Recognition | page + **on-demand worker** (`pkg-recognize`, rten + PP-OCRv5) | `latin` recognizer, or `eslav` loaded only when the handwriting language is Cyrillic (Russian, Ukrainian…; setting or `dowzeNote.recognizeLanguage`); handwriting → text (lines rendered in the page, read in the worker, cached then converted by nb-app in one undo step), search in handwriting at idle, OCR of textless PDF pages and images → search; models (≈ 21 MB) in the Cache API |
| LaTeX | server `POST /v1/handwriting/recognize` (`mode: "math"`, §15); optional local Pix2Text MFR (≈ 120 MB) in the same worker | |
| Graphs | main module (`nb-plot`, canvas rendering) | Insert → Graph…, “Edit graph” (selection), Convert → Graph |
| Learn and chat | **on-demand module** `pkg-services` | summary / key points / actions / “Complete my notes” (insertion in one undo step on the page), quiz, flashcards, SSE-streamed chat with tools requiring consent |
| Calendar | **on-demand module** `pkg-services` (nb-calendar, chrono-tz time zones) | “Upcoming”, day by day, Google / Outlook via OAuth redirect (`return_to` = `<app>?calendar=connected`), ICS, manual events, syllabus, reminder card + system notification; the page's library is served to the module by a synchronous proxy store (`services.rs`) |
| Billing | main module (`billing.rs`) | entitlements, gates (note creation, chat, Learn), prompt, Stripe Checkout, return to `<app>/billing/success`, portal |

**Stripe return**: the server redirects to `DOWZE_NOTE_BILLING_RETURN_URL` + `/success?session_id=…`
(or `/cancel`); set `DOWZE_NOTE_BILLING_RETURN_URL=https://<app>/billing`. The static pages
`billing/success/`, `billing/cancel/` and `billing/` of `dist/` redirect to the app with
`?billing=success|cancel|portal` (no rewrite rule on the host). **Calendar OAuth return**: add the
app origin to `DOWZE_NOTE_OAUTH_REDIRECT_PREFIXES`.

**Recognition models**: `MODELS=<engine/models> ./build.sh` copies them into `dist/models/`
(outside the service worker precache); otherwise the `dowzeNote.web.models.url` setting points to a
CDN. The worker reads them once and keeps them in the Cache API (`models-dowze-note-v1`, a name
outside the `dowze-note-` prefix that the service worker purges).

Benches: `bench/p4.mjs` (everything, including live transcription, Cyrillic OCR and fonts, against
the local server and `bench/mock/providers.py`: fake Stripe and Google Calendar), `bench/sync4.mjs`
(two browsers: image, PDF page, recording).
Synthetic handwriting: `bench/gen/inkgen` (system handwriting font, nb-recognize `synth`).

## PDF backgrounds in a Web Worker

`CanvasView.pdf` remains empty: the shell installs its own provider (`src/pdfworker.rs`).

- A module worker (`web/pdf-worker.mjs` + `pkg-pdf/`, nb-pdf/hayro only) renders 512 px tiles; each
  PDF's bytes are transferred to it **once** (ArrayBuffer), pixels come back as transferred buffers
  (straight RGBA).
- nb-render requests the 0.25 px/pt preview then screen-level tiles; a missing request goes to the
  worker (priority: preview first, then the most recent) and the response is `Pending` until it
  arrives; regions are composited then set `Ready`.
- At end of frame, requests no longer wanted (pages left by fast scrolling) are removed from the
  worker queue (`retain`), one tile at a time is rendered so that cancellation gets through between
  two tiles.
- 48 MB cache **in the worker** (`TileCache` of nb-pdf); on the page side, only received tiles
  awaiting compositing (16 MB at most). The worker and its wasm are precached by the service worker.

## wasm size

Analysis: `twiggy` on a build with function names. What has grown since phase 1 and what has left the
main module:

- **PDF rendering engine** (hayro / vello_cpu / fearless_simd, JBIG2 and JPEG 2000 decoders, ≈ 3 MB
  raw): it was linked by `PdfService::new()` (import, templates) and by the decoder for old iOS
  notes. PDF import and templates now go through the PDF Web Worker, which reads page geometry
  (`page_infos`) and renders previews; the main thread calls the same nb-pdf functions as nb-app with
  a “geometry only” document (`src/pdfimport.rs`). `.note` import (prototype decoder) is in the
  on-demand module.
- **Syntax highlighting grammars** (two-face, 0.96 MB already compressed): `patches/two-face`
  replaces the crate for the app only; `syntaxes.bin` is loaded after startup (precached by the
  service worker) and given to two-face before any code layout in practice (a code block laid out
  before the grammars arrive stays uncolored until reload).
- **Opus encoder** for capture: in the audio Web Worker (`pkg-audio`, 0.2 MB gzip).
- **nb-text fonts** (3.4 MB raw, ≈ 1.9 MB gzip): loaded at runtime (see “Fonts”); only the 16 KB
  gzip fallback remains.
- Remaining in the main module: wgpu + naga (WebGPU and WebGL2 fallback), text shaping (parley,
  skrifa, harfrust), symphonia (audio playback, built by the nb-audio service), serde_json, Dioxus.
  Study import, templates, stickers, image → ink and tables are small pieces of code reached through
  nb-app's `EditorController::apply_with` dispatcher: moving them out would require no longer going
  through that dispatcher; that was not necessary to get under 7 MB gzip.
- **Export module** (`pkg-export/`, loaded on demand): PDF, page images, `.note` import.
- **Phase 3** (services): the calendar (nb-calendar + **chrono-tz time zone data ≈ 0.9 MB raw**) and
  Learn / chat (`LearnService`, its SSE transport) are in `pkg-services/` (1.1 MB gzip, loaded at
  idle or on first use): −0.5 MB gzip off the main module. The recognition engine (rten, PP-OCRv5,
  Pix2Text) is in `pkg-recognize/` (0.65 MB gzip, worker). Remaining in the main module: transcription
  (view, persistence, search), the recognition core (segmentation, line rendering, index), graphs
  (`nb-plot`, rendered by the canvas), billing (synchronous gates) and the panel components.
- **nb-i18n catalogs** (23 languages × core + shells, ≈ 0.41 MB gzip per module): loaded at runtime
  (`i18n-runtime`, see “Languages”) in the main module and the on-demand modules: services 1.14 →
  **0.70 MB gzip**, export 5.89 → **5.46 MB gzip**.
- Result (November 14, 2026, without `wasm-opt`): **15.7 MB raw · 5.42 MB gzip -9 · 4.27 MB brotli**
  (before runtime catalogs and fonts: 7.55 MB gzip).

## Known limitations

- Audio: switching microphone during a take is not offered; an interrupted take loses at most the
  last second. Live transcription: no session resume after a WebSocket drop (the caption shows the
  stop; post-hoc transcription remains possible).
- Recognition: `latin` and `eslav` (Cyrillic) recognizers; other alphabets are not offered; LaTeX
  conversion goes through the server, whose demo engine returns nothing (`NullRecognizer`); local
  Pix2Text as an option (≈ 120 MB).
- Calendar: the reminder card follows the nb-calendar scheduler; the system notification is shown
  only if the page is open (no push notification service worker).
- Languages: `web-` keys in French and English only (English fallback elsewhere); a few nb-app view
  model texts remain in French (“Note sans titre” on rename, “(copie)” suffix).
- Presentation: image copied from the canvas (one frame behind, panel resolution), no second
  rendering at the external screen's resolution.
- CJK and emoji fonts not shipped (neither embedded nor loaded): invisible characters.
- LaTeX math: `nb-text` without the `math` feature (Typst would add ≈ 26 MB of wasm).
- The 0.25 px/pt preview does not use page thumbnails: they contain the ink, which would be drawn
  twice under the content.
- Importing a PDF (opening, outline, splitting into ranges): still on the main thread.
- `wasm-opt` is not installed on this machine (it is in CI).
