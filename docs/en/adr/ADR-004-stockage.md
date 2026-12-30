# ADR-004 — Local storage and the `.ntb` exchange format

[Français](../../adr/ADR-004-stockage.md) | **English** | [简体中文](../../zh-CN/adr/ADR-004-stockage.md)

> English translation of the [French original](../../adr/ADR-004-stockage.md). If there is any discrepancy, the French version prevails.

- **Status**: accepted (phase 1, crates `engine/crates/nb-store` and `engine/crates/nb-ntb`)
- **Date**: November 13, 2026
- **Related documents**: `docs/specs/persistance.md`; `docs/specs/format-ntb.md` and `.fbs`;
  `docs/specs/api-serveur.md` §5; ADR-002 (data model)

## Context

The original stores everything in IndexedDB (databases `note`, `metadata`, `media`). A single
persistence server, in a SharedWorker or a hidden window, serves all windows. A note's cache is its
full `NoteBundle`, rewritten at most every 5 s, plus offline ops. Dowze Note must do the same on all
its platforms:

- native: iPad, Mac, Windows, Linux, Android;
- web.

It must also exchange `.ntb` files with the original.

## Decisions

### Storage (`nb-store`)

1. **One `Store` trait, two backends.**
   - Native: embedded SQLite via `rusqlite` (`bundled`), in WAL mode with
     `synchronous = NORMAL`. One table per store in the specification, same keys and indexes.
   - Web: `MemStore` (pure Rust) persisted in IndexedDB, with one transaction per `flush`.

   Composite operations (open a note = snapshot + queue, compaction, trash…) are written once in
   the trait. A differential proptest guarantees that both backends have the same semantics.
2. **sqlite-wasm + OPFS set aside for now.** It requires compiling SQLite from C to wasm, with a
   clang that is not available on our machines. IndexedDB, for its part, is proven by the original.
   We can reopen the question behind the same trait.
3. **A single writer.**
   - Native: `StoreServer`, a thread that owns the database, with per-window clients and
     broadcasts.
   - Web: the SharedWorker.
4. **Improvements over the original.**
   - Snapshots and local compaction (10,000 ops or 16 MiB), without changing the exchange format.
   - Refusing a newer database instead of erasing it.
   - A rejected op is neutralized rather than deleted.

### Exchange (`nb-ntb`)

1. **Hand-written FlatBuffers** (about 400 lines), rather than `planus` or `flatc`.
   - Struct unions are not generatable.
   - Structs placed beyond the size of the object must be tolerated.
   - Output must be deterministic.
2. **An explicit conversion layer.** It rewrites the Dowze Note extensions (`MoveText`, mark
   deletions, neutralized ops) and completes `Page` / `Origin`. On import, it resolves implicit
   values: default background, page anchors, connectors' page.
3. **iOS `.note` import**: the prototype decoder (`dowze-note-import`) is reused behind the
   `legacy-note` function. The result is converted to ops, with the original PDF as a vector
   background.

## Consequences

- **Lossless `.ntb` round trip** for expressible ops: identical state and byte-for-byte identical
  second write, across the 34 durable types. The few Dowze Note fields without an equivalent are
  listed in the `nb-ntb` README.
- **Abrupt shutdown.** A `SIGKILL` during writes leaves an intact database, with whole batches.
- **Web.** Writes are durable after `flush().await`. The host must call `flush` before any network
  send to respect the write-ahead log.
- **Assets as SQLite BLOBs.** Moving to per-SHA-512 files remains possible if volumes require it.
- **Compacted notes.** Exporting them as `.ntb` requires the full log; local compaction only prunes
  confirmed and old ops.
