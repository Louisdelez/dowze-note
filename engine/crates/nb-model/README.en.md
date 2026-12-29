# nb-model — Dowze Note data model

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

`nb-model` is the data core of Dowze Note. A note there is a **CRDT operation log**, materialized into a state that the rendering engine queries. The crate has no interface, no I/O, no threads, no system clock, and no randomness: it compiles for `wasm32-unknown-unknown`.

It corresponds to phase 0 spike S3 (`docs/PLAN_PRODUCTION.md` §3.4, §4). Its semantics are aligned with the log specification:

- `docs/specs/format-ntb.md` and `docs/specs/format-ntb.fbs`;
- `docs/specs/persistance.md`;
- `docs/specs/api-serveur.md` §5 and §9.

The names and code are ours. An `.ntb` crate will be able to be plugged in during phase 1 thanks to a field-by-field correspondence (§ “`.ntb` correspondence”). Architecture decision: `docs/adr/ADR-002-modele-donnees.md`.

```text
src/
  ids.rs        SiteId, OpId (Lamport), ItemId (= SeqId), Uuid, AssetHash, deterministic hash
  values.rs     geometry, colors, enums, page backgrounds, assets, anchors, endpoints
  path.rs       path codec, byte-for-byte identical to format-ntb §5 (header, f16/f32)
  lww.rs        LWW register + Props / Patch / State macro (compact stamp serialization)
  rga.rs        block RGA sequence: insertion, tombstones, revival, move
  text.rs       rich text: characters (Unicode scalars), marks, paragraphs, runs
  entities.rs   placement, metadata, pages, ink, shapes, blocks, tables, connectors,
                groups, recordings, comments
  op.rs         Op, Payload, causal dependencies, `.ntb` type correspondence
  state.rs      NoteState: total application of ops + queries for rendering
  engine.rs     causal delivery: per-site FIFO, dependency waiting, duplicates
  undo.rs       kept inverses, per-site undo stack
  note.rs       Note: clock, log, undo, send queue, acknowledgments, snapshots,
                history (versions), audio playback
  edit.rs       editing helpers (visible ranks → concurrency-safe ops)
  log.rs        causally ordered log, missing ops, normalization of imported ops
  sync.rs       version vectors, OpAck / NakError, send queue with retry
  presence.rs   transient ops: peer presence, interaction previews
  codec.rs      postcard serialization + versioned envelope
```

Size: about 7,000 lines in `src/` (of which about 750 are unit tests) and 1,900 lines of integration tests. There are 76 tests and one doctest.

## Design

### Identifiers and clocks

- `SiteId(u16)`: site assigned by the server. `SiteId::SERVER = 65535` is reserved for server ops (`AssetPersisted`). Site 0 is the default creator of a local note.
- `OpId { counter: u32, site }`: Lamport clock, with a total order (counter, then site). This is the replay order and the arbiter of all LWW registers. The `.ntb` layout (`site u16`, padding, `timestamp u32`) belongs to the conversion crate.
- `ItemId { op, index }` corresponds to `SeqId`: the n-th element produced by an op (a character in a string, a page in a `CreatePages`, a row in an `InsertTableAxis`).
- `EntityId = OpId`: an entity is identified by its creation op.
- Each op also carries a **dense per-site rank** (`seq` = 1, 2, 3…). This makes version vectors exact, hole detection (`out_of_order`) trivial, and the “missing ops” computation direct. For an imported op, it is derived by sorting the site's ops by counter: `log::normalize_foreign_ops`.
- Timestamps:
  - `client_time`: Unix ms, supplied by the host;
  - `server_time`: set on acknowledgment;
  - `audio_time`: the note's audio clock; if absent, it equals `client_time` (`Op::audio_clock`).

### CRDT semantics

| Object | Mechanism |
|---|---|
| Entity fields (color, width, position…) | Per-field LWW register, tie-broken by `OpId`. Base value = creation op |
| Z order | Explicit (register), otherwise the creation `client_time`: a more recent entity goes in front; sort by (Z, `OpId`) |
| Deletion | Revivable LWW tombstone: entities, pages, table axes, characters, marks |
| Text | RGA: insertion after an anchor; among siblings, the largest id first; one element per Unicode scalar |
| Page order, table axes | Same RGA, without content |
| Move (pages, text) | New location + LWW “current location” register: never a duplicate |
| Character styles | Marks anchored to characters (`Before` / `After` / `StartOfDoc` / `EndOfDoc`); LWW per attribute and per character; right-extendable except links |
| Paragraph styles, checkboxes | Marks read at the **line break that precedes** each paragraph (the first one has none) |
| Ink being drawn | `AppendInkPath` batches sorted by op, appended after the last rewrite of the path (leading movetos ignored); provisional LWW tail |
| Table cells created simultaneously | Text ordered by coordinates (table, row, column): both entities are aliases; the smallest is canonical |
| PDF fields | LWW per (PDF, field name) |

**RGA and `SeqId` order.** In `.ntb`, the k characters of an `InsertString` are all children of the anchor, sorted by decreasing `SeqId` (within a single op, rank 0 comes first). Here they form a chain. Both forms yield the same traversal, thanks to the Lamport property: every element has a counter higher than its anchor's. Comparisons within the same op never take part in integration. Interleaving cases are covered by the tests.

### Out-of-order delivery and convergence

`NoteState::apply` is a **total** function: a reference to an absent object or to an object of another type is ignored deterministically. `Engine` guarantees causal order:

1. FIFO per site, by rank;
2. explicit dependencies: an op waits for the creation ops of everything it references. It is never dropped;
3. duplicates ignored.

All writes commute once their dependencies are satisfied. Any delivery order, with delays and duplicates, therefore converges to the same state. The resulting snapshots are even identical byte for byte.

### Undo (per-site, collaboration-safe)

Before applying a local op, its **inverse** is computed: previous values of fields, deletion of what was created, revival of what was deleted, return to previous locations, removal of the style mark.

Each inverse is **kept** by the original op. A field is restored only if it still holds the value written by that op; a peer's modification is preserved. A group with nothing left effective is skipped.

Undo emits ordinary ops; their inverses feed redo.

### Server acknowledgments (`api-serveur.md` §5.5)

`Note::on_ack` / `OpQueue` handle four cases:

| Status | Handling |
|---|---|
| Accepted | The op leaves the queue; `server_time` is copied into the log; `server_seq` is returned |
| Duplicate | Success, with the original values |
| Retryable refusal | The op **and the following ones** are requeued, which avoids holes (`out_of_order`). Delay: the server's `retry_after_ms`, otherwise exponential from 1 s to 60 s |
| Definitive refusal | The op is **neutralized** in the log (`Payload::Neutralized`, same id, same rank) and the state is rebuilt without it. Ops that depended on it lose their references. The rank sequence remains contiguous for peers |

### Snapshots, compaction, history, playback

- `Note::snapshot_bytes()` encodes the state, the version vector, and pending ops. `Note::from_snapshot(site, bytes, tail)` reloads, then replays the queue.
- `Note::compact(before)` folds into the base, kept encoded, the longest prefix of earlier ops. The current state does not change. A peer that is too far behind receives `NeedSnapshot`.
- **Versions** (`api-serveur.md` §9): `Note::history_sessions(&SessionRules::default())` splits the log:
  - new version after 10 min without an op;
  - at most 30 min per version;
  - cut **before** an op that erases at least 90% of the note's text.

  `Note::state_through(last_op)` gives the content of a version, and `Note::state_at(t)` the state at a given instant.
- **Audio playback**: `NoteState::entities_on_page_at_audio_time(page, t)` answers immediately, because each entity retains the audio time of its creation, on the note's audio clock. `Note::state_at_audio_time(t)` does a full replay.

### Ops without undo, provisional site

- `Note::commit_untracked(payload)` emits a local op like `commit` (identifier, rank, timestamps, send queue) **without an undo entry** and with no effect on the redo stack: arrival of an audio recording, ops produced by the system.
- `resite::resite` rewrites the never-sent ops of a provisional site onto the replica assigned by the server: identifiers `(réplica, base + rang)` beyond any known counter, references in payloads (via the serde form, where every `OpId` is an object `{counter, site}`), `seq` ranks in sequence. Used by `nb-sync` at the first online opening.

### Transient ops

An op is transient if it carries `transient` (interaction + delay), or if it is a `Presence` or an `EndTransient`. It has no rank, does not touch the state, is never logged, and expires. `PresenceTracker` keeps peers' presence and the ops of ongoing interactions.

### Function graphs (Dowze Note extension, screen 37)

- `EntityBody::Graph(Box<GraphState>)`, `EntityKind::Graph`, ops `Payload::CreateGraph` and `Payload::ModifyGraphs` (placed after `Study`, at the end of the enum: postcard compatibility), `PayloadKind::{CreateGraph, ModifyGraphs}`. Per-field LWW register (`GraphProps`): frame (`size`), functions (`GraphFunction`: source + color), X/Y bounds (`GraphRange`), labels, π units, curves only, grid, notable points, thickness, label font size. Undo, convergence, and snapshots like other entities (`tests/graph.rs`); `ntb_kind() = None`: `nb-ntb` keeps them in an extension entry. Helpers `Note::create_graph` / `Note::modify_graph`.

### Study: decks, cards, spaced repetition (`study`)

- **Decks and cards.** They are note entities, without placement, created and modified by `Payload::Study(StudyOp)` (extension variant at the end of the enum).
  - They synchronize and undo like everything else; they are deleted by `SetDeleted`.
  - A card carries `deck`, `front`, `back`, `origin`, `suspended`, and `order`, each in an LWW register.
  - Each face (`CardFace`) contains text, style ranges (`CharStyle`), and optionally an ink excerpt (paths encoded as in `.ntb`, page origin and area) or an image.
  - Views: `NoteState::decks()`, `cards(deck)`, `card_count()`. Editing helpers: `create_deck`, `create_cards` (one undo step), `modify_card`…
- **Progress.** It is specific to the user and stays out of the shared log. `Scheduler::replay` replays a `Review { card, at_ms, rating }` log deterministically.
  - The algorithm is in the SM-2 family, with ratings Again, Hard, Good, and Easy.
  - Phases: new, learning (1 and 10 min steps), review, relearning (10 min).
  - Initial ease 2.5, minimum 1.3. Again in review subtracts 0.2; Hard subtracts 0.15; Easy adds 0.15, with a bonus of 1.3. A late review counts part of the delay.
  - `preview` gives the due date each button would produce. `queue` places learning cards first, then due cards, then at most N new ones. `counts` gives the counters.
- **Storage of the review log.** `nb-store` keeps it (`append_review`, `reviews`, `reset_reviews`).

## `.ntb` correspondence

`Payload::ntb_kind()` gives the `.ntb` discriminant of each op, or `None` for an extension.

| `.ntb` | Dowze Note | Notes for the converter |
|---|---|---|
| 1 `SetMetadata` | `SetMetadata` | `Set*` envelope without a value (“undefined”) → creation value, then default |
| 2 `AssetCloudPersisted` | `AssetPersisted` | site 65535 |
| 3 `CreatePage` | `CreatePages` | `Location` ↔ `after`; `PageCount` ↔ `count` |
| 4 `ModifyPage` | `ModifyPages { patch, move_to }` | `MoveTo.ToId` ↔ `MoveTarget::After` |
| 5 / 6 `Create/ModifyRecording` | `CreateRecording` / `ModifyRecording` | |
| 7 / 8 `InsertChar` / `InsertString` | `InsertText` | 1 scalar → 7, otherwise 8; absent `TextField` ↔ `BODY_TEXT` |
| 9 / 10 `RemoveChar(s)` | `RemoveText` | 1 character → 9, otherwise 10 |
| 11 `ReviveChars` | `ReviveText` | |
| 12 `ModifyStyle` | `SetCharStyle` | `SetX` without a value ↔ `Some(None)` / `Some(false)` |
| 13 `ModifyParagraphStyle` | `SetParagraphStyle { start, end }` | line breaks (optional `SeqId`); deprecated `IsChecked` → `UpdateCheckbox` |
| 14 `ClearStyle` | `ClearStyle` | |
| 15–17 `CreateInk` / `AddPathElements` / `ModifyInk` | `CreateInk` / `AppendInkPath` / `ModifyInks` | paths copied **as-is** (same codec); `StyleMap` = `style_map` |
| 18 / 19 `Create/ModifyShape` | `CreateShape` / `ModifyShapes` | `ArrowHead::Single` ↔ `arrow_head` |
| 20 / 21 `Create/ModifyGroup` | `CreateGroup` / `ModifyGroup` | |
| 22 / 23 `Create/ModifyBlock` | `CreateBlock` / `ModifyBlocks` | `PositionLocked` ↔ `placement.locked` |
| 24 `ModifyPositions` | `ModifyPlacements` | `.ntb` requires `Page` and `Origin` together: the exporter fills in the current origin |
| 25 `DeleteEntities` | `SetDeleted { delete, revive }` | the six lists ↔ `Entity` / `Page` / `TableAxis` targets |
| 26 `TransientInteractionEnded` | `EndTransient` | always transient |
| 27 `ModifyPDFField` | `SetPdfField` | |
| 28 `UpdateCheckbox` | `SetCheckbox` | missing `Location` = first paragraph |
| 29 `PeerInteraction` | `Presence` | always transient |
| 30 / 31 `Create/ModifyComment` | `CreateComment` / `ModifyComment` | canvas anchors (page, point), text (anchor, focus), entities, reply |
| 32 / 33 `Create/ModifyConnector` | `CreateConnector` / `ModifyConnectors` | free endpoint = page + position |
| 34–36 tables | `ModifyTable` / `CreateTableCell` / `InsertTableAxis` | initial axes: `(op du bloc, i)` |
| — | `MoveText` | extension: to be exported as deletion + reinsertion |
| — | `SetDeleted` of a `Mark` | extension (undoing a style): to be exported as compensating `ModifyStyle` computed from the state |
| — | `Neutralized` | never exported |

Import: `log::normalize_foreign_ops` discards transient ops, sorts by `Id` (a file is not in replay order), keeps one copy per `Id` (preferably the one carrying a `ServerTime`), and numbers the ranks.

## Serialization decision: postcard (serde)

Ops and internal snapshots are encoded with **postcard**. It is a compact serde format, with varint integers and no embedded schema, placed in an `ENCR` + type + `FORMAT_VERSION` envelope. The alternative was FlatBuffers via `planus`, with our own `.fbs`.

1. **A single schema, the Rust code**, with no generated code to keep up to date during phase 1.
2. **Compactness**: 80 B/op on average on the scale test, including ink paths. FlatBuffers pays for vtables, offsets, and alignment on every small table.
3. **“Zero copy” brings nothing here**: an op is applied once, and a snapshot is rebuilt into memory structures anyway.
4. **Portability**: `no_std` + `alloc`, wasm-compatible; the postcard 1.x format is frozen.

Trade-off: there is no backward-compatible field addition as with FlatBuffers. Rule: enum variants added at the end, and a bump of `FORMAT_VERSION` with a migration for any incompatible change.

The `.ntb` format (FlatBuffers) is read and written by the separate `nb-ntb` crate (hand-written FlatBuffers, see its README), according to the table above. Ink paths are already in the `.ntb` binary format.

Adjustments made in phase 1 for exact correspondence:

- `PdfPageSource` describes a **range** of pages (`page_offset`, `pages_consumed`, one `crop_boxes` entry per page), like `PDFAsset`. The displayed PDF page is `NoteState::pdf_page_index(page)`, i.e. `page_offset` + the page's rank in the op that set the background.
- `Alignment` keeps only the `.ntb` values: natural, left, center, right.
- `Note::translate` writes the page and origin together, like `ModifyPositions`.
- `Rga::elem_of_slot` goes from a slot to its element; it is used for page anchors.

## Measured figures

Machine: Intel Core i9-9880H 2.3 GHz, 16 GB, macOS, `--release`. The machine was loaded (compiling other crates, average load 20 to 40): durations are orders of magnitude, sizes are exact.

```text
CARGO_TARGET_DIR=target-model cargo test --release -p nb-model --test scale -- --ignored --nocapture
```

**Mix of 1,005,001 ops.** It is produced by 4 sites that synchronize every 2,500 local ops. Paths are relative to the stroke origin, so in f16:

| Op type | Share |
|---|---|
| `CreateInk` (6 to 11 elements) | 25% |
| `AppendInkPath` (batches of 5 elements) | 30% |
| `InsertText` (typing character by character) | 20% |
| `ModifyPlacements` | 8% |
| `ModifyInks` | 5% |
| `SetCharStyle` | 4% |
| `SetDeleted` | 3% |
| `CreatePages` | 2% |
| `RemoveText` | 2% |
| `SetMetadata` | 1% |

**Final state**: 20,171 pages, 251,243 entities, and 181,680 characters.

| Measurement | Value |
|---|---|
| Apply, causal order (fresh replica) | **≈ 920,000 ops/s** when quiet; 150,000 ops/s under heavy load |
| Apply, shuffled sites (max wait ≈ 12,000 ops) | ≈ 690,000 ops/s when quiet |
| Local ops (undo inverse + send queue) | 100,000 to 150,000 ops/s |
| Encoded log | 80.5 MB, **80 B/op** |
| Snapshot | **75.1 MB**; write 0.2 to 0.3 s when quiet |
| Reload from snapshot | **≈ 0.6 s** when quiet |
| Materialized state memory | 281 MB, i.e. ≈ 1.1 KB per stroke, path included |
| State at t/2 (replay of 500,000 ops) | ≈ 0.25 s when quiet |
| In-memory size of an `Op` / a `Payload` | 144 B / 72 B |

“When quiet” refers to the first series of measurements, taken before alignment with the specification, on a less loaded machine. The critical code paths (RGA, LWW, engine) have not changed since.

**Convergence**:

- standard proptest: 2 × 96 cases, 3 to 5 replicas, up to 200 actions;
- long variant (ignored by default): 992 scenarios, 1,984,000 actions, **1,000,662 persisted ops, no divergence**;
- deliberate code mutations (RGA skip rule, LWW order): detected in less than a second.

## Tests

```text
CARGO_TARGET_DIR=target-model cargo test -p nb-model                 # 76 tests + doctest
CARGO_TARGET_DIR=target-model cargo test --release -p nb-model -- --include-ignored --nocapture
CARGO_TARGET_DIR=target-model cargo clippy -p nb-model --all-targets -- -D warnings
CARGO_TARGET_DIR=target-model cargo build --target wasm32-unknown-unknown -p nb-model
```

| File | Content |
|---|---|
| `src/*` (unit tests) | RGA, marks and paragraphs, path codec (specification examples A and B, byte for byte), LWW and compact serialization, send queue, version vectors, out-of-order delivery, presence, envelopes, normalization of imported ops |
| `tests/ops.rs` | one test per op family: replication in reverse order, binary round trip, reload. Coverage of the 36 `.ntb` types. Concurrent cell aliases. `ModifyPages` move + undoable background |
| `tests/text_rga.rs` | concurrent typing at the same place, start of document, insertion into a deleted range, deletion / revival, overlapping styles, typing at the edge of bold text, paragraph splitting, concurrent moves, pasting 20,000 characters |
| `tests/undo.rs` | undo / redo; restoration of only the undone field; no overwriting of a newer remote write; dead group skipped; peer text preserved; undo of a deletion with a concurrent modification; whole stroke; pages and marks; concurrent undos |
| `tests/history.rs` | state at an instant, compaction, snapshot + queue + pending ops, audio playback, acknowledgments, versions (pause, cap, massive erasure), refused op neutralized |
| `tests/convergence.rs` | proptest: 3 to 5 replicas, 20 editing types (including the note body) + undo / redo, random delivery with delays and duplicates; text variant; long variant of 1M ops |
| `tests/scale.rs` | scale test on 1M ops |

## Known limitations

- **Memory**: one `Reg` per field, i.e. about 1.1 KB per stroke. A frozen form for never-modified entities remains to be done.
- **History**: replay from the base, without checkpoints. Tombstones never collected.
- **RGA**: no interleaving for forward typing. Two concurrent “backward” typings can interleave; Fugue would fix this case (see the ADR).
- **Groups**: the member list is a single LWW.
- **Validation** is minimal (the server validates): an op that references an object never created remains pending (`pending_len`).
- **Extensions** without an `.ntb` equivalent: `MoveText`, mark deletion, `Neutralized`. The converter must rewrite them (table above).
- **`Set*` “undefined” envelopes**: they are imported as the creation value. The meaning is identical, but a byte-for-byte round trip of such a field is not guaranteed.
- The wasm binary size remains to be measured: a `cdylib` facade is needed first.

## Points to settle with the other teams

1. **Server identifiers.** `api-serveur.md` §5.1 proposes `replica_id u32` and `counter u64`, whereas `.ntb` imposes `site u16` and `timestamp u32`. The model follows `.ntb`. The server must adopt it, or the converter must bound the values.
2. **Hole detection.** With Lamport counters, the server cannot see a hole (rule 5 of §5.5) without a dense per-replica rank. `seq` (or the id of the replica's previous op) must be carried in `ops.push`.
3. **Definitive refusal.** To avoid blocking the replica's subsequent ops, the server must record the refused op as consumed and deliver a neutral marker to peers, equivalent to `Payload::Neutralized`.
4. **Error in `format-ntb.md` §5.6, example A.** Check 1 is announced at (13, 0), but the bytes `00 4a` encode 12.0 in f16 (13 is written `80 4a`). The test reproduces the bytes.

## What remains for phase 1

1. Done: `nb-ntb` (reading and writing `.ntb`, `.note` import) and `nb-store` (local storage). Still to do: run the round trips on sample files produced by the observation bench.
2. History database persisted in `nb-store`.
3. History checkpoints; memory reduction (path arena, frozen state).
4. Partial erasing by subpaths (internal movetos, per-subpath `StyleMap`).
5. Validation (`format-ntb.md` §7) on the server and at import.
6. Fuzzing (`cargo-fuzz`), goal of 10M ops without divergence. wasm-bindgen / UniFFI facade.
