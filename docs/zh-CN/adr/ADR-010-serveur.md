# ADR-010 — 服务端：架构、操作顺序、扩容

[Français](../../adr/ADR-010-serveur.md) | [English](../../en/adr/ADR-010-serveur.md) | **简体中文**

> 本文是[法语原文](../../adr/ADR-010-serveur.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

- **状态**：已接受（阶段 3，`server/`）
- **日期**：2026 年 11 月 13 日
- **范围**：`server/`；约束 `nb-proto`、`nb-sync` 与运维
- **相关文档**：
  - `docs/specs/api-serveur.md`；
  - `docs/specs/offres-quotas.md`；
  - `docs/PLAN_PRODUCTION.md` §3.5 和阶段 3；
  - `docs/adr/ADR-002-modele-donnees.md`；
  - `server/README.md`。

## 背景

服务端负责校验、排序、存储和分发笔记操作。它不合并操作内容，内容是 CRDT（ADR-002）。它还承载账户、笔记库、资产、分享、历史、权益和服务（AI、转录、日历、计费、组织）。

强要求来自 §5.5：

- 每条笔记的 `server_seq` 无空洞；
- 按每个副本的 `seq` 秩顺序接受；
- 永久拒绝由中性操作替代；
- 持久写入后才确认送达；
- 恢复时不丢失。

## 决策

### 技术栈

- **HTTP 与 WebSocket**：axum 0.8 和 tokio。
- **数据库**：PostgreSQL 17，通过 sqlx（运行时查询、内嵌迁移）。
- **对象存储**：位于 `BlobStore` trait 之后，用 `object_store` 实现（本地磁盘或 S3）。
- **总线**：位于 `Bus` trait 之后，内存或 Redis pub/sub。
- **追踪**：`tracing`，带 OpenTelemetry 挂钩（`otel` 功能）。Prometheus 指标。
- **传输格式**：`nb-proto` 类型（postcard）。操作以编码形式传输，并**原样存储、不重新编码**。服务端只在验证、压缩和计算历史时解码。

### 每条笔记一个 actor：顺序

每条打开的笔记一个 tokio actor（`sync/hub.rs`）是节点上该笔记日志的**唯一写入者**。

1. **逐操作校验**：
   - 设备副本；
   - 期望的秩（`duplicate` / `out_of_order`，带 `expected_seq`）；
   - `nb-model` 解码；
   - Lamport 计数器递增；
   - 已知的因果依赖；
   - 写权限，若 `viewers_can_comment` 则读者有评论权限；
   - 评论规则（256 个字符、作者、计数器）；
   - 资产可用（否则 `asset_pending`）；
   - 操作大小至多 1 MiB。
2. **永久拒绝**：该秩由一条 `Neutralized` 操作消费（相同标识符、相同秩），被存储并分发。重发被中和的操作会重放拒绝，绝不会成功。
3. **批量校验**：actor 把最多 256 条待处理命令合入单个事务（操作使用 `insert … select from unnest(…)`）。失败时恢复内存状态，操作收到 `server_busy`（可重试）。
4. **校验之后**：
   - 最近队列（20,000 个操作）发布到共享内存；
   - 通知已订阅的连接；
   - 它们拉取自己的投递：窗口为 8，10 s 后原样重发，超出内存队列时读数据库，超出 5,000 个操作时 `catch_up_via_rest`。
5. **在线状态**：每 100 ms 聚合一次；60 s 无活动的对端视为不活跃；每秒至多 10 次 `presence.set`。
6. **会话限制**：默认 50 个编辑者和 200 个实时读者。
7. **actor 关闭**：60 s 无订阅者也无命令后。通道关闭，处理完剩余内容，然后移除表项。新命令会重启一个 actor，从数据库重新加载状态。因此一个节点上永远不会有两个写入者。
8. **数据库防线**：键 `(note_id, server_seq)` 和 `(note_id, replica_id, seq)`。

### 压缩与历史

- **快照**：距上一个快照超过 10,000 个操作或 16 MiB 时，后台任务用 `nb-model` 物化笔记（`Note::from_snapshot` + 队列），并把 `Note::snapshot_bytes()` 写入对象存储。它们服务于 `GET /snapshot`、历史和清理。
- **清理**：删除早于保留期（90 天）且已被保留快照覆盖的操作。
- **版本**：`Note::history_sessions` 在服务端计算，从所需的最旧基础开始，按 `(note, head_seq)` 缓存。`version_id` 是最后一个操作的 `server_seq`。版本状态取决于读者的套餐：`available`、`locked` 或隐藏。

### 笔记库、权益、任务

- **笔记库**：每个用户一个序列（`users.library_seq`）和记录被触及实体的日志 `library_log`。增量在读取时重新计算：当前状态，或实体不再可见时移除。变更按键的 `mutation_id` 幂等，并按字段进行 LWW 仲裁（`field_clock`：先 `issued_at_ms`，再 `user_id`）。
- **有效角色**：SQL 函数 `note_role(user, note)` 取以下中的最大值：
  - 所有者；
  - 成员；
  - 空间角色；
  - 已访问的公开链接，除非有组织检查。
- **权益**：套餐保存在表中，每分钟重新加载。计数器在键的所有窗口上原子递增。
- **任务**（AI、转录、导出）：PostgreSQL 队列（`for update skip locked`）、递增延迟重试、事件保存在表中由 SSE 配合 `Last-Event-ID` 读取。

### 阶段 4：AI、MCP、导入

- **模型**
  - `AiProvider` trait 承载**结构化输出**（JSON 模式 `output_config.format`）和**严格工具**的请求。
  - `claude-sonnet-5-5` 用于高质量任务（摘要、测验、卡片、"Finish my notes"、聊天），`claude-haiku-5-5` 用于轻量任务。
  - 服务端没有回退：规范不要求。
- **笔记中的学习材料**
  - 生成的卡片是写在服务端副本 65535 上的 `Payload::Study` 操作。
  - hub 在预先初始化的 `nb-model` 笔记上构建这些操作（秩和 Lamport 时钟对齐，使用 `ServerOps` 命令）。这些操作只引用自己创建的实体，从而避免任何标识符重写。
- **带工具的聊天**：
  - 服务端单独执行标题读取类工具；
  - 其他工具等待批准（`tool_result` 回合）；
  - 助手内容块原样保存，以便回传给模型；
  - 取消会放弃生成 future。
- **MCP**：官方 `rmcp` SDK（无状态 Streamable HTTP），挂载在 axum 路由中，位于基于已连接应用令牌的授权层之后（OAuth 2.1 + PKCE、动态注册）。
- **独立进程**
  - Office 转换：LibreOffice 运行在隔离进程中，带超时、限制和 `bwrap` / `firejail` 前缀。
  - 转录：`nb-transcribe`（whisper.cpp）运行在 `transcribe-worker` 服务中，因为 `rusqlite`（由 `nb-transcribe` 引入）无法与 `sqlx` 共存。

## 扩容计划

1. **单节点**（当前）。负载测试为 200 个连接 × 50 ops/s 持续 60 s，结果见 `server/README.md`，并在下文概述。
2. **多个无会话状态的节点。**
   - REST 路由无状态。访问令牌经过签名：验证无需数据库，只检查吊销，缓存 10 s。
   - 总线切换到 Redis（`DOWZE_NOTE_REDIS_URL`）：每个节点发布用户事件（笔记库增量、权益、通知、吊销）和笔记事件，然后在本地分发收到的内容。
3. **按一致性哈希确定笔记归属。**
   - 打开的笔记由单个节点服务，节点通过对存活节点集合上 `note_id` 的一致性哈希（rendezvous）选出，并以 10 s 租约发布到 Redis。
   - WebSocket 按设备分配。收到不属于自己的笔记的 `note.open` 时，节点通过内部通道（gRPC，或每条笔记一个 Redis 流）把推送、投递和在线状态转发给所有者节点。
   - 更简单的变体：调度器按设备路由 `/v1/sync`，然后客户端把笔记挂到正确的节点。
   - 所有者变化时（租约丢失、`draining`），旧节点停止其 actor，触发 `goodbye{draining, resume_token}`。新节点从数据库重新加载。`(note_id, server_seq)` 约束即使发生分区也能防止双写入者。
4. **PostgreSQL 分区。**
   - `note_ops` 已按 **`note_id` 的哈希**分区（16 个分区）。索引保持紧凑，`VACUUM` 或清理按分区进行。
   - 下一步：按 `server_time_ms` 范围子分区，用 `DROP PARTITION` 删除超过保留期的数据。
   - 超出单库时：按 `note_id` 把分区分布到多台服务器（Citus，或与第 3 点笔记归属一致的应用层路由）。账户和笔记库表保留在带只读副本的主库上。
5. **存储**：快照和资产在 S3 中，预签名 URL 分担传输。CDN 可以提供带签名的读取 URL。

## 测量

机器：Intel i9-9880H，8 核 16 线程，macOS，本地 PostgreSQL 17，启用 `fsync` 和 `synchronous_commit`。服务端和压测生成器是两个独立进程。

命令：`loadtest --sockets 200 --rate 50 --duration 60 --notes 40`。

| 指标 | 数值 |
|---|---|
| 吞吐 | 接受 10,022 ops/s；向对端投递 40,080 ops/s；0 次拒绝 |
| 确认延迟 | p50 8.1 ms；p99 66.2 ms |
| 服务端 CPU | 平均 3.4 核（约占机器的 21%），不含 PostgreSQL |
| 服务端内存 | RSS 136 MiB |

详情见 `server/README.md` 的"负载"一节。

## 影响

- 每条笔记的顺序不依赖数据库锁：由 actor 承载。数据库只看到批量插入，因此单节点每秒可校验数千个批次。
- 服务端依赖 `nb-model` 进行解码和物化。格式的任何演进（`FORMAT_VERSION`、enum 末尾的新变体）必须**先于**客户端部署到服务端。
- 待解决：
  - 节点间中继（第 3 点）待实现；
  - App Store 和 Google Play 收据的真实验证；
  - 月度计数器的时区；
  - `LogChunk` 中的"快照"字段（需向 `nb-proto` 提议，在结构末尾添加并递增 `PROTOCOL_VERSION`）。
