# nb-store — 本地存储

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

`nb-store` 是 Dowze Note 的本地持久化层。它遵循 `docs/specs/persistance.md`，没有复制原始代码：笔记库、每条笔记的操作日志、快照、assets、缩略图、音频、变更队列、设置和最近搜索。架构决策在 `docs/adr/ADR-004-stockage.md` 中。

| 模块 | 目标 | 职责 |
|---|---|---|
| `store` | 全部 | `Store` trait：各后端的原语，只写一次的复合操作（打开、压缩、回收站、收藏、最近、已就绪的音频流） |
| `sqlite` | 原生 | `SqliteStore`：嵌入式 SQLite（rusqlite）、WAL、通过 `user_version` 迁移 |
| `memory` | 全部 | `MemStore`：内存中的相同语义，带修改行日志以及完整导出 / 导入 |
| `idb` | `wasm32` | `IdbStore`：持久化到 IndexedDB 的 `MemStore`，每张表一个 object store，每次 `flush` 一个事务 |
| `server` | 原生 | 所有窗口共享一个写入者，带广播 |

规模：约 2 400 行代码和 470 行测试。

## 表（模式 1）

| 表 | 键 | 索引 | 内容 |
|---|---|---|---|
| `library` | 单行 | — | 默认工作空间、序列游标、设备标识符 |
| `workspace` | id | — | 工作空间 |
| `organizer` | id | 工作空间、父级、类型、锁定 | 文件夹、主题（颜色、emoji、锁定）、分隔符、兄弟顺序 |
| `note` | id | 工作空间、整理器、收藏、录音、`deleted_at`、最后打开 | 笔记摘要 |
| `op` | `local_seq`（写入序号）；唯一（笔记，站点，计数器） | （笔记，`local_seq`）、（笔记，发送） | 日志：`seq`、时间戳、`server_seq`、发送状态、编码后的操作 |
| `snapshot` | (note, `covered`) | — | `nb-model` 快照；保留最后 *n* 个 |
| `asset` | SHA-512 | 发送状态 | 内容、MIME 类型、大小 |
| `thumbnail` | 笔记 | 发送状态 | PNG、站点、逻辑时间戳 |
| `audio_stream`, `audio_segment` | id | （笔记）、（最后写入）、（流，日期） | 正在进行的录音、分段 |
| `mutation` | 幂等键 | 日期 | 待处理的笔记库变更 |
| `setting` | 键 | — | 设置 |
| `recent_search` | 小写查询 | 日期 | 最多 20 条搜索 |

## 保证

- **原子性。** 每次写调用都是一个事务。一批操作要么全部写入，要么完全不写。崩溃测试验证了这一点：
  1. 子进程循环写入每批 50 个操作；
  2. 写入 40 批后被 `SIGKILL` 终止；
  3. 重新加载时 `integrity_check` 通过，操作数量是 50 的倍数，所有已宣布的批次都存在，笔记可以重新打开。
- **WAL 与 `synchronous = NORMAL`。** 应用退出不会丢失已提交的数据。断电可能丢失最后的事务，但绝不会损坏数据库。
- **预写日志。** 操作在任何网络发送之前写入（`append_ops`，然后队列使用 `pending_ops`）。确认（`mark_uploaded`）把 `server_time` 写入存储的操作。
- **永久拒绝。** `neutralize_op` 用被中和的操作替换原操作，与 `nb-model` 保持一致。
- **打开笔记**（`open_note`）：最新快照，然后是本地序号更高的操作。未确认的本地操作重新进入发送队列。
- **压缩**（`compact_note`）：当队列超过 10 000 个操作或 16 MiB 时写入新快照。它覆盖内存中笔记所包含的尽可能长的已存储操作前缀。`prune_ops` 随后删除快照覆盖的已确认旧操作（历史保留）。
- **迁移。** 使用 `user_version`；每次迁移都在事务中执行。比代码更新的数据库会被**拒绝**（`StoreError::TooNew`）：绝不静默清除，而原始版本会删除数据库。
- **各处语义相同。** 一个 proptest 将相同的 1 到 60 个随机操作应用于 SQLite 和 `MemStore`，然后比较所有结果和所有查询，以及 `MemStore` 的重新加载。

## 多窗口协调

模型沿用原始版本（`persistance.md` §1、§9）：每个用户配置只有一个写入者。

- **原生。** `server::StoreServer::spawn(store)` 启动一个拥有数据库的线程。每个窗口是一个 `StoreClient`：
  - `call` 在该线程上执行请求；
  - `append_ops` 写入然后广播；
  - `events()` 接收其他窗口的广播（`OpsAppended`、`LibraryChanged`、`ThumbnailUpdated`、`AssetAvailable`）。

  请求被串行化。同一笔记上的两个窗口通过服务器共享同一站点。在多进程桌面环境中，相同协议通过宿主的 IPC 传递。
- **Web。** `IdbStore` 位于 SharedWorker（`nb_shared_worker`）中，由它充当服务器。窗口通过 `MessagePort` 与它通信。Web Locks 锁保证只有一个服务器。

## Web：为什么用 IndexedDB 而不用 sqlite-wasm

`rusqlite` 0.42 可以通过 `sqlite-wasm-rs` 以 `wasm32-unknown-unknown` 为目标。但那样就必须为 wasm 编译 SQLite 的 C 代码，并使用带有 wasm 目标的 clang。Apple 的 clang 和我们的工作站都不具备这一点。我们选择了 `MemStore` + IndexedDB：

- 它是纯 Rust，可以在任何地方编译；
- 它与原始版本在 Web 上使用相同的存储；
- 笔记数据在打开时本来就会加载到内存中。

如果数据量需要，以后仍可以在同一 trait 后面使用 OPFS + sqlite-wasm 模式。完整的浏览器内测试将随 Web 外壳一起到来：这里 Web 后端只编译（`cargo build --target wasm32-unknown-unknown -p nb-store`）。

## 测试

| 测试 | 内容 |
|---|---|
| `exercise` 测试套件 | 笔记库、整理器、过滤、排序、回收站、最近、日志、发送、中和、压缩、修剪、assets、缩略图、音频、变更、设置、搜索、清除。在内存 SQLite、文件 SQLite（然后重新打开并检查 WAL 模式）和 `MemStore` 上运行 |
| 重新加载 | 从行和增量日志重新加载 `MemStore` |
| 迁移 | 拒绝未来的模式 |
| proptest | SQLite / 内存差异测试 |
| 服务器 | 两个窗口、并发写入、广播 |
| 崩溃 | 写入期间 `SIGKILL` |

```text
CARGO_TARGET_DIR=target-model cargo test -p nb-store
CARGO_TARGET_DIR=target-model cargo clippy -p nb-store --all-targets -- -D warnings
CARGO_TARGET_DIR=target-model cargo build --target wasm32-unknown-unknown -p nb-store
```

## 第 2 阶段的增补

- `settings_with_prefix` 和 `delete_setting`：搜索文档（`search/doc/<uuid>`）、同步游标（`sync/<note>/known_seq`、`sync/<note>/replica`）。
- 用户特有的学习复习日志：`append_review`、`reviews`、`reset_reviews`（“Reset Progress”）。键 `study/<note>/<instant>-<carte>` 按时刻排序。

- 每次 `append_ops` 时从操作中记录 assets 引用（`asset_refs`、`notes_for_asset`、设置 `asset/ref/…` 和 `asset/note/…`），asset 切片 `asset_range`（SQLite：对 BLOB 使用 `substr`），有待发送操作的笔记（`notes_with_pending_ops`）。

## 限制与后续

- assets 以 BLOB 形式存储在 SQLite 中，对几个 GiB 来说足够。如果大型 PDF 有需要，计划改为以 SHA-512 命名的文件，并增加状态表。
- 全文搜索在 `nb-search` 中（原生使用 tantivy，Web 使用紧凑索引）。它的文档持久化在这里。
- 学习复习日志尚未在设备之间同步。为此计划提供服务路由 `GET /v1/study/due`。
- assets 和缩略图的发送队列（尝试、延迟）属于 `nb-sync`。存储只提供状态和“待发送”列表。
- `IdbStore` 尚未在浏览器中测试。
