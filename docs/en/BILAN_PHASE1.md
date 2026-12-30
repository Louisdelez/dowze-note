# Phase 1 report — November 13, 2026

[Français](../BILAN_PHASE1.md) | **English** | [简体中文](../zh-CN/BILAN_PHASE1.md)

> English translation of the [French original](../BILAN_PHASE1.md). If there is any discrepancy, the French version prevails.

Reference: `docs/PLAN_PRODUCTION.md` §4, phase 1 ("the notebook"). Interface decision: 100% Rust (ADR-001).

## What exists

| Component | Folder | Status | Verification |
|---|---|---|---|
| CRDT model | `engine/crates/nb-model` | ✔ | 77 tests, convergence over 1 M ops, wasm |
| Local storage | `engine/crates/nb-store` | ✔ SQLite (native), IndexedDB (web) | shared suite for the 3 backends, hard-kill test |
| `.ntb` format + `.note` import | `engine/crates/nb-ntb` | ✔ | round trip of the 34 durable op types, byte-for-byte rewrite |
| Ink | `engine/crates/nb-ink` | ✔ pens, exact eraser, shapes, connectors, selection, ruler, measurement, tape, laser, zoomed view, iOS inputs | 57 tests |
| GPU rendering | `engine/crates/nb-render` | ✔ tiles, live layer, LOD, whiteboard, images, progressive PDF backgrounds | 28 reference images, tile regression test |
| Rich text | `engine/crates/nb-text` | ✔ layout, editing, IME, syntax-highlighted code, tables, math (Typst) | 45 tests, 1 ms per keystroke over 53 pages |
| PDF | `engine/crates/nb-pdf` | ✔ pdfium + hayro, tiles, forms, vector export | 37 tests on both engines |
| Application core | `engine/crates/nb-app` | ✔ view models and commands shared by the 3 shells | 35 tests, wasm |
| **Mac / Windows / Linux** | `apps/dowze-note-desktop` | ✔ Mac; Windows and Linux via CI | 20 screenshots, `dist/DowzeNote.app` |
| **Web / PWA** | `apps/dowze-note-web` | ✔ | built-in browser + headless Chromium (offline, update) |
| **iPad / iPhone** | `apps/dowze-note-ios` | ✔ written, compiles for the 3 iOS targets | 28 host tests; **never launched (no Xcode)** |
| Android | — | Slint spike APK only | not launched (no device) |

## Measurements

| Measurement | Result |
|---|---|
| Pointer → image latency, Web (WebGPU) | p50 8.7 ms, p95 16.5 ms |
| 10,000-stroke page, writing | p50 1.5 ms, p95 2.4 ms per frame |
| Web: startup | 0.18 s (0.15 s from cache) |
| Web: size | 6.7 MB gzip (+ 3.1 MB for the PDF export module, loaded on demand) |
| 1,000-page PDF | open 4 ms, first tile 6 ms, export 0.12 s |

## Known deviations from the screen specifications

- Selection: no crop handles for images; some editing commands do not yet go through `nb-app`.
- Text: visible formatting only outside editing on desktop; math absent from the Web (module too heavy).
- Windows stylus input (`WM_POINTER`) not connected; real pressure not tested (no tablet).
- All "iPad feel" values remain provisional (observation benchmark blocked).

## Blocked without you

Xcode; iPad + Apple Pencil + Notability account; Android device; GitHub repository (for Windows/Linux CI).

## Phases 2 and 3 — started in parallel

Audio and synchronized playback, search and review, presentation, templates, stickers, image → ink;
synchronization server (`server/`) per `docs/specs/api-serveur.md`.
