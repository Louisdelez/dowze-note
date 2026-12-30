# nb-store — local storage

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

`nb-store` is Dowze Note's local persistence. It follows `docs/specs/persistance.md`, without copying the original code: library, per-note op log, snapshots, assets, thumbnails, audio, mutation queue, settings, and recent searches. The architecture decision is in `docs/adr/ADR-004-stockage.md`.

| Module | Target | Role |
|---|---|---|
| `store` | all | `Store` trait: per-backend primitives, composed operations written once (opening, compaction, trash, favorites, recents, ready audio streams) |
| `sqlite` | native | `SqliteStore`: embedded SQLite (rusqlite), WAL, migrations via `user_version` |
| `memory` | all | `MemStore`: same semantics in memory, with a log of modified rows and full export / import |
| `idb` | `wasm32` | `IdbStore`: `MemStore` persisted in IndexedDB, one object store per table, one transaction per `flush` |
| `server` | native | a single writer for all windows, with broadcasts |

Size: about 2,400 lines of code and 470 lines of tests.

## Tables (schema 1)

| Table | Key | Index | Content |
|---|---|---|---|
| `library` | single row | — | default workspaces, sequence cursor, device identifier |
| `workspace` | id | — | workspaces |
| `organizer` | id | workspace, parent, type, lock | folders, subjects (color, emoji, lock), dividers, sibling order |
| `note` | id | workspace, organizer, favorite, recordings, `deleted_at`, last opened | note summaries |
| `op` | `local_seq` (write rank); unique (note, site, counter) | (note, `local_seq`), (note, send state) | log: `seq`, timestamp, `server_seq`, send state, encoded op |
| `snapshot` | (note, `covered`) | — | `nb-model` snapshots; the last *n* are kept |
| `asset` | SHA-512 | send state | content, MIME type, size |
| `thumbnail` | note | send state | PNG, site, logical timestamp |
| `audio_stream`, `audio_segment` | id | (note), (last write), (stream, date) | current recording, segments |
| `mutation` | idempotency key | date | pending library mutations |
| `setting` | key | — | settings |
| `recent_search` | lowercase query | date | at most 20 searches |

## Guarantees

- **Atomicity.** Each write call is a transaction. A batch of ops is written entirely or not at all. The crash test verifies it:
  1. a child process writes batches of 50 ops in a loop;
  2. it is killed with `SIGKILL` after 40 batches;
  3. on reload, `integrity_check` passes, the number of ops is a multiple of 50, every announced batch is present, and the note reopens.
- **WAL and `synchronous = NORMAL`.** No application shutdown loses committed data. A power cut may lose the last transactions, but never corrupt the database.
- **Write-ahead log.** The op is written before any network send (`append_ops`, then `pending_ops` for the queue). Acknowledgments (`mark_uploaded`) copy `server_time` into the stored op.
- **Definitive refusal.** `neutralize_op` replaces the op with a neutralized op, consistent with `nb-model`.
- **Opening a note** (`open_note`): latest snapshot, then ops with a higher local rank. Unconfirmed local ops go back into the send queue.
- **Compaction** (`compact_note`): a new snapshot is written when the queue exceeds 10,000 ops or 16 MiB. It covers the longest prefix of stored ops that the in-memory note contains. `prune_ops` then deletes the confirmed, old ops covered by the snapshot (history retention).
- **Migrations.** `user_version`; each migration runs in a transaction. A database newer than the code is **refused** (`StoreError::TooNew`): never silently erased, unlike the original, which deletes the database.
- **Same semantics everywhere.** A proptest applies the same 1 to 60 random operations to SQLite and to `MemStore`, then compares all results and all queries, as well as `MemStore` reloading.

## Multi-window coordination

The model is the original's (`persistance.md` §1, §9): a single writer per profile.

- **Native.** `server::StoreServer::spawn(store)` starts a thread that owns the database. Each window is a `StoreClient`:
  - `call` executes a request on that thread;
  - `append_ops` writes then broadcasts;
  - `events()` receives broadcasts from other windows (`OpsAppended`, `LibraryChanged`, `ThumbnailUpdated`, `AssetAvailable`).

  Requests are serialized. Two windows on the same note share the same site through the server. On multi-process desktop, the same protocol goes through the host's IPC.
- **Web.** `IdbStore` lives in the SharedWorker (`nb_shared_worker`), which acts as the server. Windows talk to it via `MessagePort`. A Web Locks lock guarantees there is only one server.

## Web: why IndexedDB and not sqlite-wasm

`rusqlite` 0.42 can target `wasm32-unknown-unknown` via `sqlite-wasm-rs`. But then the SQLite C code must be compiled for wasm, with a clang that has the wasm target. That is not the case for Apple's clang or our workstation. We chose `MemStore` + IndexedDB:

- it is pure Rust, which compiles everywhere;
- it is the same storage as the original on the web;
- a note's data is loaded into memory on opening anyway.

OPFS + sqlite-wasm mode remains possible later behind the same trait, if volumes require it. The full in-browser test will come with the web shell: here, the web backend is only compiled (`cargo build --target wasm32-unknown-unknown -p nb-store`).

## Tests

| Test | Content |
|---|---|
| `exercise` suite | library, organizers, filters, sorting, trash, recents, log, sending, neutralization, compaction, pruning, assets, thumbnails, audio, mutations, settings, searches, purge. Run on in-memory SQLite, file SQLite (then reopen and WAL mode check), and `MemStore` |
| reload | `MemStore` reloaded from its rows and from its incremental log |
| migrations | refusal of a future schema |
| proptest | SQLite / memory differential |
| server | two windows, concurrent writes, broadcasts |
| crash | `SIGKILL` during writes |

```text
CARGO_TARGET_DIR=target-model cargo test -p nb-store
CARGO_TARGET_DIR=target-model cargo clippy -p nb-store --all-targets -- -D warnings
CARGO_TARGET_DIR=target-model cargo build --target wasm32-unknown-unknown -p nb-store
```

## Phase 2 additions

- `settings_with_prefix` and `delete_setting`: search documents (`search/doc/<uuid>`), synchronization cursors (`sync/<note>/known_seq`, `sync/<note>/replica`).
- Per-user study review log: `append_review`, `reviews`, `reset_reviews` (“Reset Progress”). The `study/<note>/<instant>-<carte>` keys are sorted by instant.

- Asset references recorded in ops on each `append_ops` (`asset_refs`, `notes_for_asset`, `asset/ref/…` and `asset/note/…` settings), asset slice `asset_range` (SQLite: `substr` on the BLOB), notes with ops to send (`notes_with_pending_ops`).

## Limitations and next steps

- Assets stored as BLOBs in SQLite, which is enough for a few GiB. Moving to files named by SHA-512, with a state table, is planned if large PDFs require it.
- Full-text search is in `nb-search` (tantivy natively, compact index on the web). Its documents are persisted here.
- The study review log is not yet synchronized between devices. The service's `GET /v1/study/due` route is planned for that.
- The send queue for assets and thumbnails (attempts, delays) belongs to `nb-sync`. Storage only provides the states and the “to send” lists.
- `IdbStore` is not yet tested in a browser.
