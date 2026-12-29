# ADR-002 — Data model: a CRDT operation log written by us

[Français](../../adr/ADR-002-modele-donnees.md) | **English** | [简体中文](../../zh-CN/adr/ADR-002-modele-donnees.md)

> English translation of the [French original](../../adr/ADR-002-modele-donnees.md). If there is any discrepancy, the French version prevails.

- **Status**: accepted (phase 0 spike S3, implemented in `engine/crates/nb-model`)
- **Date**: November 13, 2026
- **Scope**: `nb-model`; constrains `nb-store`, `nb-sync`, `nb-ntb`, `nb-render`, and the server
- **Related documents**:
  - `docs/PLAN_PRODUCTION.md` §3.4, §4 (S3), and §5;
  - `docs/ANALYSE_REA.md` §4;
  - `docs/specs/format-ntb.md` and `docs/specs/format-ntb.fbs`;
  - `docs/specs/persistance.md`;
  - `docs/specs/api-serveur.md` §5 and §9;
  - `engine/crates/nb-model/README.md`.

## Context

The prototype stores a note as a “flat” JSON document. It allows neither synchronization, nor
collaboration, nor version history, nor reliable audio playback. The analysis of the original
application (`ANALYSE_REA.md` §4) shows that a note there is a CRDT operation log:

- Lamport identifiers `Id{site:u16, timestamp:u32}`;
- `AudioTime` carried by each op;
- text in RGA (`SeqId`, `Boundary`);
- 36 payload types;
- server acknowledgments `OpAck` with `NakError`, `Duplicate`, and `Retryable`.

This model carries core product features: stroke ↔ audio synchronization, versions over 90 days,
live collaboration, per-op undo. `.ntb` interoperability additionally requires a one-to-one mapping
with these ops.

Spike S3 requirements:

| Requirement | Detail |
|---|---|
| Convergence | Offline, out-of-order delivery, and duplicates tolerated; proven by proptest over 1 M ops |
| Target | wasm compilation |
| Undo | Per site, collaboration-safe |
| Snapshots | With compaction |
| History | State at a given instant, and state at a given audio time |
| Performance | Apply ≥ 100,000 ops/s; reloading a large note in under one second |

## Options considered

| Option | For | Against |
|---|---|---|
| **Automerge 2/3** (Rust, wasm) | General JSON model, rich text (Peritext-style marks), very compact columnar storage, proven sync protocol, built-in full history | 16-byte actor IDs and grouped changes: no 1:1 mapping with `.ntb` ops (`site u16`, 36 types). No undo manager. No per-op “audio time” field (only per-change metadata). Higher memory and latency on very large documents. The ink model (f16 paths streamed live) would be a workaround using lists or opaque bytes. |
| **Yrs** (Rust port of Yjs) | Very fast, compact encoding, `UndoManager` with tracked origins, presence protocol (“awareness”), large ecosystem | `Y.Map` conflicts broken by client ID, not by per-field Lamport LWW. No native movement in arrays (experimental). Deletion garbage collection is incompatible with history unless disabled. Random `u64` client ID. Semantics and IDs far from `.ntb`: the conversion layer would become a rewrite. |
| **Loro** (Rust) | Fugue text (minimizes interleaving), Peritext-style rich text, lists and trees with move, time travel (`checkout`), “shallow” snapshots, undo manager, excellent performance | Young project (1.0 at the end of 2024), API and format still moving. `u64` peer IDs. Same mapping problem with the 36 observed ops and per-op `audio_time`. Heavy dependency for wasm. We would tie Dowze Note's storage format to a third party's. |
| **diamond-types** | Very fast text | Text only: the entire canvas would be missing. |
| **In-house CRDT, aligned with the observed model** | 1:1 mapping with `.ntb` ops (`OpId` ↔ `Id`). Semantics chosen field by field: Lamport LWW, RGA, marks, moves. Native `audio_time`, `server_time`, `OpAck`, and transient ops. Controlled format and memory cost, few dependencies (serde, postcard, half). | Correctness is on us: we need a battery of property tests and fuzzing. Fewer optimizations: no columnar storage, higher per-field memory. The fine cases (backward interleaving, text block moves) are ours to handle. |

## Decision

We write our own CRDT in `nb-model`. Its semantics are aligned with the observed model: Lamport
`OpId{counter, site}`, per-field LWW, revivable tombstones, RGA for text, pages, and table axes,
move by slot + LWW register, style marks anchored to characters. The 36 op types carry our own
names.

The model follows the `format-ntb` specification wherever it settles a question:

- paragraphs are identified by the newline that precedes them;
- one text element corresponds to one Unicode scalar;
- an absent `TextField` denotes the note body;
- the implicit Z order equals the creation `ClientTime`;
- audio time equals `AudioTime`, otherwise `ClientTime`;
- concurrent table cells are aliases (text is stored by coordinates);
- ink paths use the same codec, byte for byte;
- the `AddPathElements` queue ignores leading movetos of added batches.

Each Dowze Note op has a `.ntb` type (`Payload::ntb_kind`), except for three extensions: `MoveText`,
mark deletion, and `Neutralized`.

Additions compared with the observed model:

1. A **dense per-site rank** (`seq`) in each op. It makes version vectors exact, deduplication
   trivial, and the “missing ops since a vector” computation direct. It also gives the server a way
   to detect a gap (`out_of_order`). For an imported op, it is derived from the counters.
2. A **neutralized** op (`Payload::Neutralized`) replaces in the log an op permanently rejected by
   the server. State is rebuilt without it, and the rank sequence remains continuous for peers.

Internal serialization uses **postcard** (serde) in a versioned envelope. FlatBuffers (`planus`) is
reserved for the `nb-ntb` interoperability crate. The crate README details the reasons.

The libraries studied remain design references:

- Peritext (Automerge, Loro) for extensible marks;
- Yjs's `UndoManager` for undo by origin;
- Fugue (Loro) for interleaving.

If the “backward” concurrent typing tests reveal an ergonomics problem, we will replace the RGA
integration rule with Fugue. This stays local to `rga.rs` and does not change the op format.

## Consequences

### Positive (measured on the spike)

- **Convergence**: 1,000,662 ops persisted across 992 random scenarios, with 3 to 5 replicas,
  shuffled delivery, delays, and duplicates. No divergence, and byte-for-byte identical snapshots.
  Two deliberate code mutations (LWW, RGA integration) are detected in under a second.

- **Measurements on 1 M ops** (i9-9880H, release):

  | Measurement | Value |
  |---|---|
  | Apply, causal order | ≈ 920,000 ops/s |
  | Apply, shuffled order | ≈ 690,000 ops/s |
  | Encoded log | 80 B/op |
  | Snapshot | 75.1 MB |
  | Reload | 0.56 s |
  | State at t/2 | 0.23 s |

- **Collaboration-safe undo**: each inverse is kept by the originating op.
- **wasm**: `cargo build --target wasm32-unknown-unknown -p nb-model` passes (no threads, files,
  clock, or randomness).
- **`.ntb` interoperability**: the conversion remains mechanical (table of the 36 ops in the
  README).

### Negative and risks

- Correctness depends on our tests. Fuzzing (`cargo-fuzz`) and objective §5 (10 M ops without
  divergence) are scheduled for phase 1.
- State memory is about 1.1 KB per stroke, because of one register per field. A frozen form or an
  arena is planned for phase 1.
- History replays from the compacted base, without checkpoints: to be added in `nb-store`.
- Postcard does not describe its own content. Any incompatible type evolution requires a bump of
  `FORMAT_VERSION` and a migration; enum variants are only added at the end.
- The server must validate ops (causality, dense rank, page background constraints, title length),
  otherwise a malformed op may remain pending on clients.

### Open points with the server

`api-serveur.md` §5.1 proposes `u32` / `u64` identifiers, whereas `.ntb` imposes `u16` / `u32`. It
must also carry the `seq` rank and provide a neutral marker for rejected ops. Details are in the
crate README.

### Follow-up

To be reassessed at the end of phase 1, on the real reference files (`tests/golden/`), against
three criteria:

1. memory on the largest notes in the benchmark;
2. ergonomics of concurrent typing;
3. cost of `.ntb` conversion.

If any one of them clearly fails, the fallback is Loro for text only, behind the same `RichText`
interface.
