# ADR-010 — Server: architecture, op ordering, scaling

[Français](../../adr/ADR-010-serveur.md) | **English** | [简体中文](../../zh-CN/adr/ADR-010-serveur.md)

> English translation of the [French original](../../adr/ADR-010-serveur.md). If there is any discrepancy, the French version prevails.

- **Status**: accepted (phase 3, `server/`)
- **Date**: November 13, 2026
- **Scope**: `server/`; constrains `nb-proto`, `nb-sync`, operations
- **Related documents**:
  - `docs/specs/api-serveur.md`;
  - `docs/specs/offres-quotas.md`;
  - `docs/PLAN_PRODUCTION.md` §3.5 and phase 3;
  - `docs/adr/ADR-002-modele-donnees.md`;
  - `server/README.md`.

## Context

The server validates, orders, stores and broadcasts note ops. It does not merge their content, which is a CRDT (ADR-002). It also carries accounts, the library, assets, sharing, history, entitlements and services (AI, transcription, calendar, billing, organizations).

The strong requirements come from §5.5:

- `server_seq` without gaps per note;
- acceptance in the order of each replica's `seq` rank;
- definitive refusal replaced by a neutral op;
- deliveries acknowledged after durable write;
- resume without loss.

## Decision

### Stack

- **HTTP and WebSocket**: axum 0.8 and tokio.
- **Database**: PostgreSQL 17 via sqlx (runtime queries, embedded migrations).
- **Object storage**: behind the `BlobStore` trait, implemented with `object_store` (local disk or S3).
- **Bus**: behind the `Bus` trait, in memory or Redis pub/sub.
- **Traces**: `tracing`, with an OpenTelemetry hook (`otel` feature). Prometheus metrics.
- **Wire**: `nb-proto` types (postcard). Ops travel encoded and are **stored without re-encoding**. The server decodes them only to validate, compact and compute history.

### One actor per note: ordering

A tokio actor per open note (`sync/hub.rs`) is the **sole writer** of the note's log on the node.

1. **Validation**, op by op:
   - device replica;
   - expected rank (`duplicate` / `out_of_order` with `expected_seq`);
   - `nb-model` decoding;
   - increasing Lamport counter;
   - known causal dependencies;
   - write permission, or comment permission for readers if `viewers_can_comment`;
   - comment rules (256 characters, author, counter);
   - assets available (otherwise `asset_pending`);
   - op size of at most 1 MiB.
2. **Definitive refusal**: the rank is consumed by a `Neutralized` op (same identifier, same rank), stored and broadcast. Resending a neutralized op replays the refusal, never a success.
3. **Batched validation**: the actor groups up to 256 pending commands into a single transaction (`insert … select from unnest(…)` for the ops). On failure, the in-memory state is restored and the ops receive `server_busy` (retryable).
4. **After validation**:
   - the recent queue (20,000 ops) is published in shared memory;
   - subscribed connections are notified;
   - they pump their deliveries: window of 8, identical resend after 10 s, database read beyond the in-memory queue, `catch_up_via_rest` beyond 5,000 ops.
5. **Presence**: grouped every 100 ms; peer inactive after 60 s; at most 10 `presence.set` per second.
6. **Session limits**: 50 editors and 200 live readers by default.
7. **Actor shutdown** after 60 s without subscriber or command. The channel is closed, the rest is processed, then the table entry is removed. A new command restarts an actor that reloads the state from the database. There are therefore never two writers on a node.
8. **Database guardrails**: keys `(note_id, server_seq)` and `(note_id, replica_id, seq)`.

### Compaction and history

- **Snapshots**: beyond 10,000 ops or 16 MiB since the last one, a background task materializes the note with `nb-model` (`Note::from_snapshot` + queue) and writes `Note::snapshot_bytes()` to object storage. They serve `GET /snapshot`, history and purge.
- **Purge**: it deletes ops older than retention (90 days) and covered by a retained snapshot.
- **Versions**: `Note::history_sessions` computes them server-side, from the oldest base needed, with caching by `(note, head_seq)`. `version_id` is the `server_seq` of the last op. A version's state depends on the reader's plan: `available`, `locked`, or hidden.

### Library, entitlements, tasks

- **Library**: one sequence per user (`users.library_seq`) and a `library_log` of touched entities. Deltas are recomputed on read: current state or removal if the entity is no longer visible. Mutations are idempotent by `mutation_id`, with LWW arbitration per field (`field_clock`: `issued_at_ms`, then `user_id`).
- **Effective role**: an SQL function `note_role(user, note)` takes the maximum of:
  - owner;
  - member;
  - space role;
  - visited public link, unless an organization check applies.
- **Entitlements**: plans are in a table, reloaded every minute. Counters are incremented atomically across all windows of the key.
- **Tasks** (AI, transcription, export): PostgreSQL queue (`for update skip locked`), retries with increasing delay, events in a table reread by SSE with `Last-Event-ID`.

### Phase 4: AI, MCP, imports

- **Models**
  - The `AiProvider` trait carries requests with **structured outputs** (JSON schema `output_config.format`) and **strict tools**.
  - `claude-sonnet-5-5` is used for quality (summary, quiz, cards, "Finish my notes", chat), `claude-haiku-5-5` for lightweight tasks.
  - There is no server-side fallback: the specification does not require it.
- **Study material in the note**
  - Generated cards are `Payload::Study` ops written on server replica 65535.
  - The hub builds these ops on a primed `nb-model` note (rank and Lamport clock aligned, `ServerOps` command). These ops reference only entities they create, which avoids any ID rewriting.
- **Chat with tools**:
  - the server executes title-reading tools alone;
  - the other tools wait for approval (`tool_result` turn);
  - assistant blocks are kept as is to be sent back to the model;
  - cancellation abandons the generation future.
- **MCP**: official `rmcp` SDK (stateless Streamable HTTP) mounted in the axum router, behind an authorization layer based on connected-app tokens (OAuth 2.1 + PKCE, dynamic registration).
- **Separate processes**
  - Office conversions: LibreOffice in an isolated process, with timeout, limits and `bwrap` / `firejail` prefix.
  - Transcription: `nb-transcribe` (whisper.cpp) in the `transcribe-worker` service, because `rusqlite`, pulled in by `nb-transcribe`, cannot coexist with `sqlx`.

## Scaling plan

1. **One node** (today). The load test, 200 connections × 50 ops/s for 60 s, is measured in `server/README.md` and summarized below.
2. **Multiple nodes without session state.**
   - REST routes are stateless. Access tokens are signed: verification is done without the database, only revocation is checked, with a 10 s cache.
   - The bus switches to Redis (`DOWZE_NOTE_REDIS_URL`): each node publishes user events (library deltas, entitlements, notifications, revocations) and note events, then distributes locally what it receives.
3. **Note ownership by consistent hashing.**
   - An open note is served by a single node, chosen by consistent hashing (rendezvous) of `note_id` over the set of live nodes, published in Redis with 10 s leases.
   - WebSocket distribution is by device. A node that receives `note.open` for a note it does not own relays push, deliveries and presence to the owner node, over an internal channel (gRPC, or a Redis stream per note).
   - Simpler variant: the dispatcher routes `/v1/sync` by device, then the client attaches its notes to the right node.
   - On owner change (lease lost, `draining`), the old node stops its actors, which triggers `goodbye{draining, resume_token}`. The new one reloads from the database. The `(note_id, server_seq)` constraint prevents any double writer, even in case of a partition.
4. **PostgreSQL partitioning.**
   - `note_ops` is already partitioned by **hash of `note_id`** (16 partitions). Indexes stay compact, and `VACUUM` or purge is done partition by partition.
   - Next step: sub-partitioning by `server_time_ms` range to delete data beyond retention with `DROP PARTITION`.
   - Beyond one database: distribute partitions by `note_id` across several servers (Citus, or application routing consistent with note ownership from point 3). Account and library tables stay on a primary with read replicas.
5. **Storage**: snapshots and assets are in S3, and presigned URLs offload transfers. A CDN can serve signed read URLs.

## Measurements

Machine: Intel i9-9880H, 8 cores and 16 threads, macOS, local PostgreSQL 17 with `fsync` and `synchronous_commit` enabled. Server and generator are two separate processes.

Command: `loadtest --sockets 200 --rate 50 --duration 60 --notes 40`.

| Measurement | Value |
|---|---|
| Throughput | 10,022 ops/s accepted; 40,080 ops/s delivered to peers; 0 refusals |
| Acknowledgment latency | p50 8.1 ms; p99 66.2 ms |
| Server CPU | 3.4 cores on average (about 21% of the machine), excluding PostgreSQL |
| Server memory | 136 MiB RSS |

Details are in the Load section of `server/README.md`.

## Consequences

- Per-note ordering does not depend on database locks: it is carried by the actor. The database only sees batched inserts, which allows validating several thousand batches per second on one node.
- The server depends on `nb-model` to decode and materialize. Any format evolution (`FORMAT_VERSION`, new variants at the end of the enum) must be deployed on the server **before** the clients.
- Open points:
  - inter-node relay (point 3) to be implemented;
  - real verification of App Store and Google Play receipts;
  - time zone of monthly counters;
  - "snapshot" field in `LogChunk` (to be proposed to `nb-proto`, added at the end of the struct with `PROTOCOL_VERSION` incremented).
