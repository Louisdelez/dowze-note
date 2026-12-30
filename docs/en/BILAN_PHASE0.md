# Phase 0 report — November 13, 2026

[Français](../BILAN_PHASE0.md) | **English** | [简体中文](../zh-CN/BILAN_PHASE0.md)

> English translation of the [French original](../BILAN_PHASE0.md). If there is any discrepancy, the French version prevails.

Reference: `docs/PLAN_PRODUCTION.md` §4, phase 0.

## Deliverables

| Plan task | Deliverable | Status |
|---|---|---|
| Feature inventory | `docs/INVENTAIRE_FONCTIONS.md` — 433 features, 42 screens, 40 contradictions | ✔ |
| REA R1 (Windows) | `docs/specs/rea-windows.md` — shell identical to the Mac except `out/native/`, per-user NSIS installer | ✔ |
| REA R2 (texts per screen) | `docs/specs/chaines-par-ecran.md` — 4,608 keys across 36 screens, 2,018 used | ✔ |
| REA R3 (UI states) | `docs/specs/etats-ui.md` — 53 Redux slices | ✔ |
| REA R4 (`.ntb` format) | `docs/specs/format-ntb.md` + `format-ntb.fbs` — 22 templates and one iPad note decoded with no unknown field | ✔ |
| REA R5 (rendering constants) | `docs/specs/constantes-rendu.md` | ✔ (iPad values to be measured) |
| REA R6 (services) | `docs/specs/rea-services.md` + **our API** `docs/specs/api-serveur.md` | ✔ |
| REA R7 (pipeline, persistence) | `docs/specs/pipeline-traits.md`, `docs/specs/persistance.md` | ✔ |
| REA R8 (offers) | `docs/specs/offres-quotas.md` | ✔ |
| Screen-by-screen specification | `docs/specs/ecrans/` — 54 screens (18 P0, 19 P1, 17 P2) and a navigation map | ✔ |
| Spike S1 (interface) | `spikes/s1-ui/`, `docs/adr/ADR-001-interface.md` | ✔ Mac, Web; Android APK built, not launched; iOS impossible here |
| Spike S2 (ink) | `engine/crates/nb-ink`, `nb-render`, `spikes/s2-canvas`, `docs/adr/ADR-003-moteur-encre.md` | ✔ Mac (offscreen), Web; iOS compile-checked only |
| Spike S3 (CRDT model) | `engine/crates/nb-model`, `docs/adr/ADR-002-modele-donnees.md` | ✔ 77 tests, wasm |
| Observation benchmark | — | ✘ **blocked**: iPad + Pencil + Notability account required |

## Key measurements

| Measurement | Result | Target |
|---|---|---|
| Pointer → image latency, Web (WebGPU / WebGL2) | p50 9.3 / 9.2 ms; p95 17 / 16.7 ms (excluding browser compositing) | ≤ 20 ms |
| Pointer → image ready latency, native offscreen | p50 9.7 ms, p95 13.9 ms | ≤ 20 ms |
| 10,000-stroke page, writing at 120 Hz | p95 8.4 ms per frame | < 8.3 ms (almost) |
| Slint interface overhead around the canvas | ≈ +0.3 ms CPU, no added latency | negligible |
| Model: applying ops | ≈ 920,000 ops/s; 80 B/op; reloading 1 M ops ≈ 0.6 s | — |
| CRDT convergence | 1,000,662 ops across 992 scenarios, no divergence | 0 divergence |

Measurements were taken on a heavily loaded machine (six agents in parallel): they are orders of magnitude.

## Decisions (ADRs)

1. **Data model (ADR-002)**: CRDT ops log written by us, aligned field by field with `.ntb`
   (site u16, counter u32, `seq` rank dense per site); internal serialization postcard; separate `.ntb` codec.
2. **Ink engine (ADR-003)**: lyon tessellation + wgpu (neither vello nor Skia), MSAA ×4, 512 px tiles,
   separate live layer, union of a stroke's pieces by depth test, constants in a single table.
3. **Interface (ADR-001)**, per platform:

| Platform | Interface | Canvas and core |
|---|---|---|
| macOS, Windows, Linux | Slint (Skia rendering) — 100% Rust | Rust / wgpu |
| Web, PWA | Rust DOM shell (Dioxus web or Leptos) | Rust / wasm / wgpu |
| Android | Slint if TalkBack is supported at the end of phase 1, otherwise Jetpack Compose | Rust / wgpu |
| iPad, iPhone | **UIKit driven from Rust (objc2)** — owner's choice: 100% Rust | Rust / wgpu in a Metal view |

   The screen logic lives in the `nb-app` Rust crate; the shells only do the display.
   **Choice validated on November 13, 2026: 100% Rust everywhere** (ADR-001, last section).

## Corrections made to the specifications

- Op IDs: site u16 + counter u32 + `seq` rank; permanent rejection = neutral op broadcast (`api-serveur.md` §5).
- f16 byte example fixed in `format-ntb.md` §5.6; limit of 4 images per Chat message.

## What blocks the next steps without you

1. **Xcode** (App Store): without it, nothing runs on iPad/iPhone.
2. **iPad + Apple Pencil + paid Notability account**: pressure curves, stabilization, shape thresholds, paper
   spacing, 24 op types with no real example, iPhone and Android layouts.
3. **Android device** (or emulator to install) to launch the APK.
4. **Accessibility permission** for Terminal (VoiceOver tests).

## Phase 1 — started

New crates in `engine/`: `nb-store` (SQLite), `nb-ntb` (`.ntb` read/write), `nb-text` (rich text),
`nb-pdf` (import, rendering, PDF export), `nb-app` (screen logic).
