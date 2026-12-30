# nb-proto — 同步协议

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

本 crate 定义客户端（`nb-sync`）与服务器共用的线路类型。它们遵循 `docs/specs/api-serveur.md` §4.3、§5 和 §11。服务器应依赖此 crate，而不是复制这些类型。

## 帧

- **WebSocket。** 每个帧都是**二进制**的：一个版本字节（`PROTOCOL_VERSION = 2`），随后是用 postcard 编码的 `Envelope { msg_id, reply_to, body: Message }`。`encode` 和 `decode` 函数负责处理；未知版本返回 `ProtoError::Version`。
- **REST。** `application/vnd.dowze-note.ops` 的正文（`OpBatch`、`OpResults`、`LogChunk`）遵循同一模式，使用 `encode_value` 和 `decode_value`。
- **Ops。** 它们以已编码的形式传输：`WireOp { id, seq, bytes }`，其中 `bytes` 来自 `nb_model::codec::encode_op`。服务器在不解码负载的情况下校验序号和大小，然后原样存储字节。服务器以 `DeliveredOp { server_seq, server_time_ms, op }` 形式重新投递。

- **保留期后的追赶。** 当日志开头已被删除时，`LogChunk` 携带 `snapshot: Some(LogSnapshot { up_to_seq, bytes })`（位于第一条保留 op 之前的序号处的 `nb-model` 快照）以及 `from_seq = up_to_seq + 1`。

## 版本

| 版本 | 变更 |
|---|---|
| 1 | 初始版本 |
| 2 | `LogChunk::snapshot` 字段（位于结构末尾）；版本 1 的消息体会因版本字节而被拒绝（`ProtoError::Version(1)`） |
| 2（新增） | `MutationKind::FolderRestore` 作为最后一个变体：现有判别值不变，无需新版本 |

## 消息

| 领域 | 消息 |
|---|---|
| 会话 | `Hello`, `Welcome`, `Goodbye`, `Error`, `Ping`, `Pong` |
| 笔记库 | `LibraryWatch`, `LibraryDelta`, `LibraryResync`, `LibraryMutate`, `LibraryMutateResult`（14 种变更类型，幂等键；`folder.restore` 添加在枚举末尾） |
| 账户 | `EntitlementsChanged`, `Notify` |
| 笔记 | `NoteOpen`（带 `known_seq`，副本），`NoteOpened`, `NoteClose`, `NoteRevoked` |
| Ops | `OpsPush`, `OpsResult`（`Accepted`, `Duplicate`, `Rejected { error, expected_seq }`），`OpsDeliver`, `OpsReceived`, `OpsTransient` |
| 在线状态 | `PresenceSet`, `PresencePeers`, `PresenceLeft` |

## 错误

`ErrorCode` 汇集第 2 节的目录和同步代码。每个代码都有 `retryable` 的默认值（`ErrorCode::default_retryable`）。

## 限制

| 常量 | 值 |
|---|---|
| `MAX_OP_BYTES` | 1 MiB |
| `MAX_BATCH_BYTES` | 4 MiB（`split_batches`） |
| `DELIVERY_WINDOW` | 每条笔记 8 次未确认投递 |
| `REDELIVERY_MS` | 10 s |
| `HEARTBEAT_MS` | 25 s；错过 3 次心跳后关闭 |
| `CATCH_UP_VIA_REST_OPS` | 5 000；超过时改用 REST 追赶 |
| `MAX_MUTATIONS_PER_BATCH` | 500 |

## 兼容性

postcard 不是自描述的，因此有两条规则：

- 新变体添加在枚举**末尾**；
- 任何不兼容的变更都会递增 `PROTOCOL_VERSION`。

同一原则适用于 `nb_model::op::Payload`：在阶段 2 新增的 `Study` 变体位于最后。不解码字节、直接存储的服务器不受影响。
