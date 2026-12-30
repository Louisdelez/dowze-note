# Phases 2 and 3 report — November 13, 2026

[Français](../BILAN_PHASE2_3.md) | **English** | [简体中文](../zh-CN/BILAN_PHASE2_3.md)

> English translation of the [French original](../BILAN_PHASE2_3.md). If there is any discrepancy, the French version prevails.

Reference: `docs/PLAN_PRODUCTION.md` §4, phases 2 ("audio, search, review") and 3 ("synchronization").

## Phase 2 — what exists

| Component | Folder | Status | Verification |
|---|---|---|---|
| Audio | `engine/crates/nb-audio` | ✔ Opus (ropus), symphonia playback, crash-resistant Ogg writing, cpal capture, WSOLA speed, synchronized playback | engine tests; real capture not tested |
| Search | `engine/crates/nb-search` | ✔ tantivy (native), in-house index (wasm), French accent folding, highlighted excerpts | tests; index updated on every save and every remote op |
| Review | `nb-model` (`Payload::Study`), `nb-app` | ✔ decks, cards, Again / Hard / Good / Easy session, TXT / CSV / `.apkg` import (3,000 cards max), CSV export | screenshots 37, 38 |
| Formats | `engine/crates/nb-ntb` | ✔ Markdown, RTF, text, page image export; library archive | round trip |
| Sync client | `engine/crates/nb-sync`, `nb-proto` | ✔ state, pending ops, peers, read-only; disabled by default | convergence test against the real server |
| Shared commands | `engine/crates/nb-app` | ✔ `EditCommand` layer: selection, pages, paper, layout, tools, images (8-handle cropping, rotation, mirroring) | 76 tests, clean clippy, wasm |
| **Desktop** | `apps/dowze-note-desktop` | ✔ tabs and ⌘K picker, presentation on a second screen, focus mode, printing, PNG/JPEG export, eyedropper and color wheel, links, find/replace, tables, formulas, body without pages, 12 page templates drawn by us, stickers, image → ink, trackpad pinch, recorder and audio panel | 46 screenshots in `apps/dowze-note-desktop/captures/` |

## Phase 3 — synchronization server

`server/`: axum + PostgreSQL 17, protocol types shared with the clients (`nb-proto`).

- Accounts (email link, Apple, Google, Microsoft via OIDC), real-time synchronization (one actor per note),
  sharing, version history, comments, quotas, AI features connected to the Claude API (key read from the environment).
- **Convergence**: three real `nb-sync` clients edit at the same time with disconnections, duplicates, and
  out-of-order messages → documents identical to the server.
- **Load**: 200 connections, 10,022 ops/s, p50 acknowledgment 8.1 ms, no rejections. 14 integration tests.

## Known gaps

- Desktop: images are always drawn beneath the ink; copy-paste carries neither text blocks nor groups;
  tabs cannot be reordered with the mouse; sync over `ws://` only, without REST catch-up; body editable only without pages.
- M4A export: contains Opus, not AAC.
- Comment limit: 256 (offers) vs. 2,000 (API) — to be decided.
- Duplicating or restoring as a copy keeps the original op IDs.
- A plain `.ntb` loses decks and review cards.
- Windows stylus input (`WM_POINTER`) written but never compiled for Windows.

## Not verified here (missing hardware or accounts)

Second screen, real tablet or stylus, real trackpad gestures, real microphone, print dialog, real IME input,
cloud object storage, Stripe, App Store, Google Play, calendars, Claude API (no key), Docker image (no Docker).

## In progress

- Web and iPad/iPhone: adopting `nb-app` additions (audio, search, review, sync, editing).
- `nb-model`: commit without an undo entry (replaces a workaround), snapshot field in `LogChunk`,
  end-to-end test of two applications against the real server.
- **Phase 4 started**: transcription (whisper), handwriting / OCR / math / graphs,
  Learn (summaries, quizzes, cards, Chat, MCP), YouTube import, Office conversion.
