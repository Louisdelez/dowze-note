# Dowze Note architecture

[Français](../ARCHITECTURE.md) | **English** | [简体中文](../zh-CN/ARCHITECTURE.md)

> English translation of the [French original](../ARCHITECTURE.md). If there is any discrepancy, the French version prevails.

Dowze Note follows a simple rule: **all logic lives in a shared Rust engine; each app only does the
display and system access.** No line of Swift, Kotlin, or Java is written by hand.

```
                ┌──────────────────────────────────────────────────────────┐
                │                    engine/ (Rust)                        │
                │                                                          │
   input  ──▶   │  nb-ink ──▶ nb-model (CRDT) ──▶ nb-render (wgpu) ──▶     │ ──▶ pixels
   stylus       │     │            │   ▲               ▲                   │
   keyboard     │  nb-text      nb-store│            nb-pdf                │
   mic          │  nb-audio ─▶ nb-transcribe   nb-recognize ─▶ nb-search   │
                │              nb-sync ◀──▶ nb-proto ◀──────────────────┐  │
                │                                                       │  │
                │         nb-app: commands, view models, HTTP queue     │  │
                └──────────────▲────────────────────────────────────────┼──┘
                               │ AppCore::dispatch(Command) → Reply      │ WebSocket + REST
      ┌──────────────┬─────────┴────┬──────────────┬───────────────┐     │
      │ dowze-note-desktop│ dowze-note-web    │ dowze-note-ios    │ dowze-note-android │     ▼
      │ Slint + Skia │ Dioxus (DOM) │ UIKit (objc2)│ Slint + JNI   │   server/
      └──────────────┴──────────────┴──────────────┴───────────────┘   axum + PostgreSQL
```

## The engine (`engine/crates`)

| Crate | Role |
|---|---|
| `nb-model` | CRDT operation log: Lamport identifiers (site u16, counter u32, `seq` rank), RGA text, last-write-wins registers, undo through inverse operations, snapshots, state at a given point in time and at an audio position. |
| `nb-ink` | Pens, smoothing, exact eraser (i_overlay), shapes and connectors, selection, ruler, measurement, laser; conversion of raw touches (`touch`) and palm rejection. |
| `nb-render` | wgpu GPU rendering + lyon tessellation, MSAA ×4, 512 px tiles, separate "live" layer, levels of detail, progressive PDF backgrounds, image and graph blocks. |
| `nb-text` | Layout with parley/fontique, editor, IME, code blocks (syntect), tables, math (Typst); fonts embedded or loaded at runtime (Web). |
| `nb-pdf` | pdfium or hayro rendering behind a common trait, cached tiles, forms, vector export (krilla), optional Office conversion. |
| `nb-store` | Local storage: SQLite in WAL mode (native), IndexedDB (Web), a single writer. |
| `nb-ntb` | `.ntb` format (hand-written FlatBuffers), `.note` import, Markdown / RTF / text export, library archive. |
| `nb-audio` | Crash-resistant Opus recording, playback, speed (WSOLA), synchronized playback, system audio capture, mixing, PCM capture for transcription. |
| `nb-transcribe` | whisper.cpp transcription after the fact and live, verified model downloads. |
| `nb-recognize` | Handwriting recognition (Vision, Windows Ink, PP-OCRv5), OCR, math → LaTeX. |
| `nb-plot` | Expression analysis and plotter: roots, extrema, intersections, asymptotes. |
| `nb-search` | Full-text index (tantivy natively, in-house index in wasm), accent folding. |
| `nb-sync` / `nb-proto` | Synchronization client and protocol types shared with the server. |
| `nb-calendar` | Events, recurrences (RRULE) in the event's time zone, ICS, reminder cards. |
| `nb-i18n` | Fluent translations (23 languages), date and number formats, catalogs loaded at runtime on the Web. |
| `nb-app` | **Application core**: `AppCore::dispatch(Command) -> Reply`, serializable view models, shared HTTP request queue (`TakeNetRequests` / `NetResponse`), optional features (audio, learn, transcribe, recognize, plot, calendar, billing…). |

## The applications

| Folder | Platforms | Interface | Specifics |
|---|---|---|---|
| `apps/dowze-note-desktop` | macOS, Windows, Linux | Slint (Skia rendering) + wgpu canvas | `crates/dowze-note-sys`: menu bar, launch at login, notifications, Velopack updates, single instance; packaging scripts in `packaging/`. |
| `apps/dowze-note-web` | Web, PWA | Dioxus web (DOM) + WebGPU/WebGL2 | Modules loaded on demand (export, services, recognition), Web Workers for PDF and audio, offline service worker. |
| `apps/dowze-note-ios` | iPadOS, iOS | UIKit driven by objc2 | One scene per note on iPad, Apple Pencil (double tap, pressure, hover), StoreKit, Sign in with Apple. |
| `apps/dowze-note-android` | Android | Slint + AccessKit bridge for TalkBack | Java classes required by Android generated as bytecode by Rust (`crates/dexgen`), Gradle-free build (`cargo xtask`). |

## The server (`server/`)

axum + sqlx + PostgreSQL. One actor per note for synchronization, object storage behind a trait,
accounts (email link, Apple, Google, Microsoft), sharing, history, comments, AI (Learn, Chat, MCP),
calendars, entitlements and subscriptions (Stripe, App Store, Google Play), organizations and SSO, GDPR compliance.
It is **optional**: without it, each device works on its own.

## Data and synchronization

1. Every change becomes an **operation** in the note's CRDT log (`nb-model`).
2. The operation is written locally (`nb-store`) before being displayed: nothing is lost if the app crashes.
3. `nb-sync` sends operations to the server in the order of their `seq` rank; the server broadcasts them to the
   other devices. Logs converge regardless of arrival order.
4. Attachments (images, PDF, audio) are identified by their fingerprint and sent in chunks,
   with resumption after a disconnection.

## Historical folders

- `apps/dowze-note`, `crates/dowze-note-core`, `crates/dowze-note-import`: first prototype (Dioxus), replaced by
  the architecture above. Kept for the record.
- `spikes/`: phase 0 experiments (interface, canvas) that were used to choose the technologies.
