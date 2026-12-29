# ADR-009 — Synchronization client and shared protocol

[Français](../../adr/ADR-009-sync-client.md) | **English** | [简体中文](../../zh-CN/adr/ADR-009-sync-client.md)

> English translation of the [French original](../../adr/ADR-009-sync-client.md). If there is any discrepancy, the French version prevails.

- **Status**: accepted (phase 2, crates `engine/crates/nb-proto` and `engine/crates/nb-sync`)
- **Date**: November 13, 2026
- **Related documents**: `docs/specs/api-serveur.md` §4.3, §5, §11; ADR-002 (data model);
  ADR-004 (storage)

## Context

The editor produces CRDT ops (ADR-002) that `nb-store` logs with a send state (ADR-004). The client must follow the protocol of §5:

- push and per-op results: accepted, duplicate, refused, retryable, `out_of_order` with `expected_seq`;
- deliveries acknowledged after durable write;
- resume with `known_seq`;
- presence, transient ops, idempotent library mutations.

It must do the same natively (tokio) and on the web (browser `WebSocket`), and remain testable without a network.

## Decisions

1. **A shared protocol crate, `nb-proto`.**
   - Client and server use the same types.
   - WebSocket frames are **binary**: one version byte, then an `Envelope` in postcard. Binary REST bodies (`OpBatch`, `OpResults`, `LogChunk`) are encoded the same way.
   - Why postcard rather than JSON: ops are already in postcard (ADR-002), frames are more compact, and there is no second serialization to maintain.
   - Compatibility: variants are added at the end of the enum; a breaking change increments the version.
2. **Ops travel encoded.** `WireOp` carries the identifier and rank in clear, plus the op bytes. The server validates order (`seq` dense per site) and sizes without decoding the payload, and stores the bytes as is.
   - The model can therefore gain variants (for example `Payload::Study`) without redeploying the server.
   - The server does not need `nb-model` to relay.
3. **A client without I/O.** `SyncClient` is a state machine: it receives frames, time and commands, and produces frames to send, closures and events. The transports are thin layers:
   - `native::run` with tokio-tungstenite;
   - `web::WebSocketTransport` with web-sys.

   Tests drive the state machine against a fake server that applies the rules of §5.5, with losses, duplicates, reordering and reconnections.
4. **`nb-store` is the single source of truth.**
   - The send queue is the set of `Pending` ops. There is no second in-memory queue that could diverge after a hard stop.
   - Delivered ops are written, then the `known_seq` cursor is advanced, **before** `ops.received`. An acknowledged delivery is therefore always on disk.
   - Library mutations are in `nb-store`'s queue table, with their idempotency key.
5. **Handling refusals.**
   - A definitive refusal **neutralizes** the op (ADR-002): it keeps its rank, so subsequent ops from the site remain valid. The note is replayed without it.
   - A retryable refusal waits for `retry_after_ms`.
   - `out_of_order` resends everything from `expected_seq`.
   - A batch with no response after 30 s is resent; the server will reply "duplicate" for what it already had.
6. **Reconnection and connection health.**
   - Exponential backoff from 0.5 s to 30 s, with ±20% jitter; it returns to the minimum after 60 s of stable connection.
   - A heartbeat every 25 s; close after 3 missed heartbeats.
   - Beyond 5,000 ops of lag, catch-up over REST.
   - `AuthExpired` waits for a new token. `ClientOutdated` stops reconnections.

7. **Provisional replica and site** (added after the end-to-end test with `nb-app`).
   The application sometimes edits a note before the server has assigned it a replica (first open, offline): it then uses a local provisional site. The test showed two untreated defects: these ops never left (the client only sends ops of the replica), and the provisional site could coincide with the replica of another device (ID collision). Decision: at `note.opened`, `nb-sync` rewrites never-sent ops from other sites onto the replica (`nb_model::resite`, `rewrite_pending_ops`) before any send, then the application reopens the note under the replica; it opens directly under the replica when it is already known.
8. **Protocol 2: snapshot in `LogChunk`.** After deletion of the beginning of the log (retention), `GET /log` carries the snapshot that replaces it. The client installs it as the local base if it covers the local snapshot; otherwise it reports the error rather than losing local ops.

9. **Library applied to storage.** Deltas and the server's full state are applied to `nb-store` by `nb-sync` (and not left to each shell); the application rereads its view. Local commands produce their mutations by diffing the library before and after the command, which covers all commands without modifying them one by one. The local private space adopts the server's identifier on first synchronization, before any mutation is sent.
10. **Reserved provisional sites.** Provisional sites are taken from `[0xF000, 0xFFF0)`, with a random start per device; the server never assigns a replica there. A client does not write any remote op as long as a local op is waiting for its replica (rewrite first, otherwise postpone without acknowledgment). An unsent local op can therefore never share the identifier of a remote op: the case where a device integrated another's ops before rewriting its own, and lost one of the two edits, is impossible.

11. **Synchronization independent of open notes.** The client subscribes itself, in the background, to notes that have pending ops (copy, import, restore), for as long as it takes to send them. On the first assignment of the replica, the entire pending log is rewritten in Lamport order, so that ranks follow causality even when the copied ops come from several sites, including the replica's site.
12. **`folder.restore`** (extension): added at the end of the enum, without changing the version; the server restores the folder, its subfolders and the notes sent to the trash at the same instant.
13. **A single HTTP queue.** REST catch-ups of synchronization go through the same queue as the calendar and subscription (`take_net_requests` / `NetResponse`): the shells have only one generic HTTP executor.

14. **Assets.** Asset references are collected from the ops by `nb-store` when the log is written (no caller can forget them). Upload and download go through the common HTTP queue, in chunks, with resume (remembered parts, `Range`) and fingerprint verified on both sides; download is lazy (open notes) with placeholders in the view.
15. **Server-side copy.** A note already synchronized is duplicated via `POST /v1/notes/{id}/duplicate` rather than by a local copy: locally compacted history is not lost.

## Consequences

- `nb-proto` is stable and the server can depend on it right now. Any change goes through the "add at the end of the enum" rule.
- The application (`nb-app`) does not have to know the protocol: it writes its ops into `nb-store`, sends `Command::Flush`, and applies the `SyncEvent`s to its open notes.
- Asset and thumbnail synchronization (HTTP upload by content) and synchronization of the study review log are not covered here; they will come later.
- The web transport is not yet tested in a real browser; only its compilation for `wasm32` is verified.
