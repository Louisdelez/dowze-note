# nb-sync — synchronization client

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

This is the client part of `docs/specs/api-serveur.md`: §4.3 (library), §5 (ops), and §11 (presence). The wire types are those of `nb-proto`. Decisions: ADR-009.

## Architecture

- **`client::SyncClient`** is an **I/O-free** state machine, the same on all targets.
  - As input, it receives: received frames, connection and disconnection, current time, application commands.
  - As output, it produces `Output` values: `Send(trame)`, `Close`, or `Event(SyncEvent)`.
  - Tests drive it directly against a fake server that applies the rules of §5.5.
- **`native::run`** (`native-ws` feature, enabled by default) is a tokio-tungstenite loop. It handles the connection, commands (`Command`), timers, and reconnection.
- **`web::WebSocketTransport`** (`wasm32`) wraps the browser's `WebSocket` in binary mode. The host calls `drain()` on each loop iteration and passes the frames to the client.

## Guarantees

- **Send queue = `nb-store`.** The `Pending` ops of each open note are pushed in batches, within the limit of 4 MiB and at most 1 MiB per op. A batch without a response after 30 s is sent again.
- **Results.**
  - An `accepted` or `duplicate` op is marked as sent in storage.
  - A definitive refusal neutralizes the op: it keeps its rank, which does not block the following ops, and `SyncEvent::Acks` forwards it to `Note::on_ack`.
  - A retryable refusal is resent after `retry_after_ms`.
  - On `out_of_order`, the client resends starting from `expected_seq`.
- **Deliveries.** Received ops are durably written (`append_ops` then cursor `sync/<note>/known_seq`) **before** sending `ops.received`. Beyond 5,000 ops of lag, the client emits `CatchUpViaRest` and catch-up is done over REST (`apply_log_chunk`).
- **Reconnection.**
  - Delay from 0.5 s to 30 s, doubled on each failure, with ±20% jitter; it returns to 0.5 s after 60 s of stable connection.
  - After three missed heartbeats (25 s each), the client closes the connection.
  - On reconnection, each note is reopened with `known_seq` and its remembered replica.
- **Library** (`library` module).
  - `library.watch` on each connection with the last known sequence; each `library.delta` is **applied to `nb-store`** (workspaces, folders, subjects, dividers, notes, titles, moves, trash, deletions) before being reported to the application.
  - `library.resync` (or a sequence gap): `library_resync_needed()` becomes true; the host reads `GET /v1/library` and passes the body to `apply_library_snapshot`, which replaces the local state (except local creations still queued) then resumes deltas.
  - On first synchronization, the local private workspace takes the server's identifier (folders, notes, and queued mutations are rewritten); no mutation leaves before that.
  - Uplink: `diff_mutations(avant, après)` derives the §4.3 mutations from a local command, in a safe order (parent folders first, deletions last). A note created locally is reopened on the server side as soon as its `note.create` is applied.
  - `sort_key` ↔ `sibling_order`: 16 hexadecimal digits that preserve the order of floats.
- **Unopened notes.** Every 2 s (`BACKGROUND_SCAN_MS`), the client looks for notes that have pending ops without being open in the application (copy, import, restore, ops written without an editor); it subscribes to them in the background, sends, then unsubscribes once everything is acknowledged. If the replica has just been assigned, all pending ops are rewritten (even those that happen to carry the replica's site: a log copied from several sites, renumbered in Lamport order).
- **Provisional site.** A note edited before the server assigns a replica to the device carries ops under a local provisional site, taken from the reserved range `[SiteId::PROVISIONAL_START, SiteId::PROVISIONAL_END)` (`0xF000…0xFFEF`), where the server never assigns a replica. No remote op is written for a note that still has local ops under a site other than its replica: they are rewritten first, and if the replica has not yet been assigned, the write is deferred (no acknowledgment; the server will redeliver). An op delivered under a provisional site is refused. On `note.opened`, these never-sent ops are rewritten onto the replica (`nb_model::resite`: identifiers, references, ranks) in storage (`rewrite_pending_ops`), then `SyncEvent::Resited` asks the application to reopen the note under the replica.
- **Catch-up from a snapshot.** If `GET /log` returns a snapshot (pruned log), `apply_log_chunk` installs it as the local snapshot when it covers the existing local snapshot, advances `known_seq`, and emits `SyncEvent::SnapshotLoaded`.
- **Presence and transients.** Presence is sent at most every 100 ms. Transient ops are broadcast without being stored.
- **Library mutations.** They are queued in `nb-store` with their idempotency key and sent in batches of at most 500. A definitively refused mutation is removed from the queue; a retryable mutation stays queued.

## HTTP (catch-up)

The client is I/O-free: REST requests go through the application. In `nb-app`, `SyncService::take_requests` produces `GET /v1/library` (after `library.resync`) and `GET /v1/notes/{id}/log?after_seq=` (after `catch_up_via_rest`, page by page); they leave through the shared HTTP queue of `AppCore::take_net_requests` (source `NetSource::Sync`, along with the calendar and subscription) and return through `Command::NetResponse`. Failure (status 0 or error): new attempt after 5 s.

## Assets (in `nb-app`, `SyncService`)

- **References**: `nb-store` records, on every log write (local or remote ops), the assets referenced by the ops (`Payload::assets`: images, PDF backgrounds, recordings, card images): `asset_refs(note)`, `notes_for_asset(hash)`.
- **Upload**: unsent local assets referenced by a note known to the server: `POST /v1/assets/prepare` (`present`: nothing to send), then direct upload, or chunked beyond the chunk size (8 MiB by default): each part read in slices (`asset_range`), received parts remembered (resume after interruption or restart), then `complete`. The server verifies the hash. At the end, ops refused with `asset_pending` are immediately resent.
- **Lazy download**: assets of open notes missing from storage, `GET /v1/assets/{sha}?note_id=&direct=true` in `Range` chunks, hash verified before writing (otherwise retry); `EditorRecord::missing_assets` serves as a placeholder in the view until arrival (`NoteEvent::AssetArrived` redraws).
- **Copy**: a synchronized note is copied on the server (`POST /v1/notes/{id}/duplicate`, after sending its pending ops): server log, snapshots, and asset references, even if the local history has been compacted.

## Integration

```rust
let mut client = SyncClient::new(SyncConfig::new(device_id, "dowze-note-desktop/1.0", token));
// native
nb_sync::native::run("wss://api.example/v1/sync", &mut client, &mut store, rx, |ev| ui.push(ev), now_ms).await?;
// on each local change: store.append_ops(note, &ops, Pending) then tx.send(Command::Flush)
```

What to do for each event:

| Event | Application action |
|---|---|
| `RemoteOps` | `note.receive_all(ops)` |
| `Acks` | `note.on_ack(..)` |
| `Transient` | `note.receive(..)` |
| `Peers` / `PeerLeft` | update the peers' cursors |
| `NoteRevoked` | put the note in read-only mode |
| `AuthExpired` | refresh the token, then `set_access_token` |

## Tests

- `tests/sync.rs`: 16 scenarios (including provisional site, collision of provisional identifiers reproduced then fixed, catch-up from snapshot);
- `tests/library.rs`: deltas (creation, rename, move, trash, deletion), private workspace, full state, ordered mutations; including random sessions that converge with losses, duplicates, and reconnections.
- `tests/ws.rs`: a real WebSocket exchange over loopback.
- Against the real server: `server/nb-sync-it` (`convergence.rs` with `nb-sync` clients, `app_e2e.rs` with two `nb-app` cores).
