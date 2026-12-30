# nb-sync — 同步客户端

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

它是 `docs/specs/api-serveur.md` 的客户端部分：§4.3（笔记库）、§5（操作）和 §11（在线状态）。线上传输类型来自 `nb-proto`。决策：ADR-009。

## 架构

- **`client::SyncClient`** 是一个**无 I/O** 的状态机，在所有目标上相同。
  - 作为输入，它接收：收到的帧、连接和断开、当前时间、应用命令。
  - 作为输出，它产生 `Output`：`Send(trame)`、`Close` 或 `Event(SyncEvent)`。
  - 测试直接驱动它对接一个应用 §5.5 规则的假服务器。
- **`native::run`**（默认启用的 `native-ws` 功能）是一个 tokio-tungstenite 循环。它处理连接、命令（`Command`）、定时器和重新连接。
- **`web::WebSocketTransport`**（`wasm32`）以二进制模式封装浏览器的 `WebSocket`。宿主在每次循环迭代时调用 `drain()`，并将帧传给客户端。

## 保证

- **发送队列 = `nb-store`。** 每条已打开笔记的 `Pending` 操作按批推送，限制为 4 MiB，且单个操作最多 1 MiB。30 秒内没有响应的批次会重新发送。
- **结果。**
  - `accepted` 或 `duplicate` 的操作在存储中被标记为已发送。
  - 永久拒绝会中和该操作：它保留自己的序号，因此不会阻塞后续操作，`SyncEvent::Acks` 将其传给 `Note::on_ack`。
  - 可重试的拒绝在 `retry_after_ms` 之后重新发送。
  - 遇到 `out_of_order` 时，客户端从 `expected_seq` 开始重新发送。
- **投递。** 收到的操作在发送 `ops.received` **之前**被持久写入（`append_ops`，然后游标 `sync/<note>/known_seq`）。落后超过 5 000 个操作时，客户端发出 `CatchUpViaRest`，并通过 REST 追赶（`apply_log_chunk`）。
- **重新连接。**
  - 延迟从 0.5 秒到 30 秒，每次失败翻倍，带 ±20% 抖动；连接稳定 60 秒后回到 0.5 秒。
  - 连续三次未收到心跳（每次 25 秒）后，客户端关闭连接。
  - 重新连接时，每条笔记使用 `known_seq` 和记忆的副本重新打开。
- **笔记库**（`library` 模块）。
  - 每次连接时，使用最后已知序列执行 `library.watch`；每个 `library.delta` 在向应用报告之前**应用于 `nb-store`**（工作空间、文件夹、主题、分隔符、笔记、标题、移动、回收站、删除）。
  - `library.resync`（或序列空洞）：`library_resync_needed()` 变为真；宿主读取 `GET /v1/library`，将响应体传给 `apply_library_snapshot`，后者替换本地状态（仍在队列中的本地创建除外），然后继续处理增量。
  - 首次同步时，本地私有工作空间采用服务器的标识符（文件夹、笔记和队列中的变更会被重写）；在此之前不会发出任何变更。
  - 上行：`diff_mutations(avant, après)` 从本地命令推导出 §4.3 变更，按安全顺序排列（先父文件夹，最后删除）。本地创建的笔记在其 `note.create` 应用后立即在服务器侧重开。
  - `sort_key` ↔ `sibling_order`：16 个十六进制数字，保持浮点数的顺序。
- **未打开的笔记。** 每 2 秒（`BACKGROUND_SCAN_MS`），客户端查找有待发送操作但未被应用打开的笔记（复制、导入、恢复、无编辑器写入的操作）；它在后台订阅这些笔记，发送，然后在全部确认后取消订阅。如果副本刚刚被分配，所有待处理操作都会被重写（即使其中一些碰巧带有该副本的站点：从多个站点复制的日志，按 Lamport 顺序重新编号）。
- **临时站点。** 在服务器为设备分配副本之前编辑的笔记，其操作带有本地临时站点，取自保留范围 `[SiteId::PROVISIONAL_START, SiteId::PROVISIONAL_END)`（`0xF000…0xFFEF`），服务器从不在其中分配副本。对于仍有本地操作使用非副本站点的笔记，不会写入任何远程操作：这些操作会先被重写；如果副本尚未分配，则延迟写入（没有确认，服务器会重新投递）。以临时站点投递的操作会被拒绝。在 `note.opened` 时，这些从未发送的操作在存储中被重写到副本上（`nb_model::resite`：标识符、引用、序号，通过 `rewrite_pending_ops`），然后 `SyncEvent::Resited` 要求应用在副本下重新打开该笔记。
- **从快照追赶。** 如果 `GET /log` 返回快照（日志已修剪），当它覆盖现有本地快照时，`apply_log_chunk` 将其安装为本地快照，推进 `known_seq`，并发出 `SyncEvent::SnapshotLoaded`。
- **在线状态与临时操作。** 在线状态最多每 100 毫秒发送一次。临时操作只广播、不存储。
- **笔记库变更。** 它们带着幂等键在 `nb-store` 中排队，每批最多发送 500 个。被永久拒绝的变更从队列中移除；可重试的变更保留在队列中。

## HTTP（追赶）

客户端没有 I/O：REST 请求通过应用发出。在 `nb-app` 中，`SyncService::take_requests` 生成 `GET /v1/library`（在 `library.resync` 之后）和 `GET /v1/notes/{id}/log?after_seq=`（在 `catch_up_via_rest` 之后，逐页）；它们通过 `AppCore::take_net_requests` 的共享 HTTP 队列发出（来源 `NetSource::Sync`，与日历和订阅一起），并通过 `Command::NetResponse` 返回。失败（状态 0 或错误）：5 秒后重试。

## Assets（在 `nb-app` 中，`SyncService`）

- **引用**：`nb-store` 在每次写入日志（本地或远程操作）时记录操作引用的 assets（`Payload::assets`：图像、PDF 背景、录音、卡片图像）：`asset_refs(note)`、`notes_for_asset(hash)`。
- **上传**：由服务器已知笔记引用的未发送本地 assets：`POST /v1/assets/prepare`（`present`：无需发送），然后直接发送，或超过分块大小时分块上传（默认 8 MiB）：每部分按切片读取（`asset_range`），已接收的部分会被记住（中断或重启后续传），最后 `complete`。服务器校验哈希。结束后，因 `asset_pending` 被拒绝的操作立即重新发送。
- **延迟下载**：已打开笔记中不在存储里的 assets，通过 `GET /v1/assets/{sha}?note_id=&direct=true` 按 `Range` 分块下载，写入前校验哈希（否则重试）；`EditorRecord::missing_assets` 在视图中作为占位符，直到资源到达（`NoteEvent::AssetArrived` 重绘）。
- **复制**：已同步的笔记在服务器侧复制（`POST /v1/notes/{id}/duplicate`，在其待发送操作发出之后）：服务器日志、快照和 assets 引用，即使本地历史已被压缩。

## 集成

```rust
let mut client = SyncClient::new(SyncConfig::new(device_id, "dowze-note-desktop/1.0", token));
// 原生
nb_sync::native::run("wss://api.example/v1/sync", &mut client, &mut store, rx, |ev| ui.push(ev), now_ms).await?;
// 每次本地修改时：store.append_ops(note, &ops, Pending) 然后 tx.send(Command::Flush)
```

每个事件的处理动作：

| 事件 | 应用动作 |
|---|---|
| `RemoteOps` | `note.receive_all(ops)` |
| `Acks` | `note.on_ack(..)` |
| `Transient` | `note.receive(..)` |
| `Peers` / `PeerLeft` | 更新同伴的光标 |
| `NoteRevoked` | 将笔记设为只读 |
| `AuthExpired` | 刷新令牌，然后 `set_access_token` |

## 测试

- `tests/sync.rs`：16 个场景（包括临时站点、复现并修复临时标识符冲突、从快照追赶）；
- `tests/library.rs`：增量（创建、重命名、移动、回收站、删除）、私有工作空间、完整状态、有序变更；包括在丢失、重复和重新连接情况下仍收敛的随机会话。
- `tests/ws.rs`：在本地回环上进行的真实 WebSocket 交换。
- 针对真实服务器：`server/nb-sync-it`（`convergence.rs` 使用 `nb-sync` 客户端，`app_e2e.rs` 使用两个 `nb-app` 核心）。
