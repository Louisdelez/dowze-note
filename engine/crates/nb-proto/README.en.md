# nb-proto — synchronization protocol

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

This crate defines the wire types shared by the client (`nb-sync`) and the server. They follow `docs/specs/api-serveur.md` §4.3, §5 and §11. The server must depend on this crate rather than duplicating the types.

## Frames

- **WebSocket.** Each frame is **binary**: a version byte (`PROTOCOL_VERSION = 2`), then an `Envelope { msg_id, reply_to, body: Message }` encoded in postcard. The `encode` and `decode` functions handle this; an unknown version returns `ProtoError::Version`.
- **REST.** Bodies under `application/vnd.dowze-note.ops` (`OpBatch`, `OpResults`, `LogChunk`) follow the same schema, with `encode_value` and `decode_value`.
- **Ops.** They travel already encoded: `WireOp { id, seq, bytes }`, where `bytes` comes from `nb_model::codec::encode_op`. The server checks the sequence number and sizes without decoding the payload, then stores the bytes as-is. It redelivers them as `DeliveredOp { server_seq, server_time_ms, op }`.

- **Catch-up after retention.** When the beginning of the log has been deleted, `LogChunk` carries `snapshot: Some(LogSnapshot { up_to_seq, bytes })` (an `nb-model` snapshot at the sequence number preceding the first retained op) and `from_seq = up_to_seq + 1`.

## Versions

| Version | Change |
|---|---|
| 1 | initial version |
| 2 | `LogChunk::snapshot` field (at the end of the struct); a version 1 body is rejected by the version byte (`ProtoError::Version(1)`) |
| 2 (addition) | `MutationKind::FolderRestore` as the last variant: existing discriminants do not change, no new version |

## Messages

| Domain | Messages |
|---|---|
| Session | `Hello`, `Welcome`, `Goodbye`, `Error`, `Ping`, `Pong` |
| Library | `LibraryWatch`, `LibraryDelta`, `LibraryResync`, `LibraryMutate`, `LibraryMutateResult` (14 mutation types, idempotency key; `folder.restore` added at the end of the enum) |
| Account | `EntitlementsChanged`, `Notify` |
| Note | `NoteOpen` (with `known_seq`, replica), `NoteOpened`, `NoteClose`, `NoteRevoked` |
| Ops | `OpsPush`, `OpsResult` (`Accepted`, `Duplicate`, `Rejected { error, expected_seq }`), `OpsDeliver`, `OpsReceived`, `OpsTransient` |
| Presence | `PresenceSet`, `PresencePeers`, `PresenceLeft` |

## Errors

`ErrorCode` groups the §2 catalog and the synchronization codes. Each code has a default value for `retryable` (`ErrorCode::default_retryable`).

## Limits

| Constant | Value |
|---|---|
| `MAX_OP_BYTES` | 1 MiB |
| `MAX_BATCH_BYTES` | 4 MiB (`split_batches`) |
| `DELIVERY_WINDOW` | 8 unacknowledged deliveries per note |
| `REDELIVERY_MS` | 10 s |
| `HEARTBEAT_MS` | 25 s; close after 3 missed heartbeats |
| `CATCH_UP_VIA_REST_OPS` | 5 000; beyond that, catch-up over REST |
| `MAX_MUTATIONS_PER_BATCH` | 500 |

## Compatibility

postcard is not self-describing, hence two rules:

- a new variant is added **at the end** of the enum;
- any incompatible change increments `PROTOCOL_VERSION`.

The same principle applies to `nb_model::op::Payload`: the `Study` variant, added in phase 2, is in the last position. A server that stores the bytes without decoding them is unaffected.
