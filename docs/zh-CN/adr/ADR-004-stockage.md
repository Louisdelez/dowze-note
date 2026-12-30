# ADR-004 — 本地存储与 `.ntb` 交换格式

[Français](../../adr/ADR-004-stockage.md) | [English](../../en/adr/ADR-004-stockage.md) | **简体中文**

> 本文是[法语原文](../../adr/ADR-004-stockage.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

- **状态**：已接受（第 1 阶段，crate `engine/crates/nb-store` 和 `engine/crates/nb-ntb`）
- **日期**：2026 年 11 月 13 日
- **相关文档**：`docs/specs/persistance.md`；`docs/specs/format-ntb.md` 和 `.fbs`；
  `docs/specs/api-serveur.md` §5；ADR-002（数据模型）

## 背景

原版将所有内容存储在 IndexedDB（数据库 `note`、`metadata`、`media`）中。单个持久化服务器
（位于 SharedWorker 或隐藏窗口中）服务所有窗口。一条笔记的缓存是其完整的 `NoteBundle`，最多
每 5 s 重写一次，外加离线 op。Dowze Note 必须在所有平台上做同样的事：

- 原生：iPad、Mac、Windows、Linux、Android；
- Web。

还必须与原版交换 `.ntb` 文件。

## 决策

### 存储（`nb-store`）

1. **一个 `Store` trait，两个后端。**
   - 原生：通过 `rusqlite`（`bundled`）嵌入 SQLite，使用 WAL 模式并设置
     `synchronous = NORMAL`。规范中的每个 store 对应一张表，键和索引相同。
   - Web：`MemStore`（纯 Rust）持久化到 IndexedDB，每次 `flush` 一个事务。

   复合操作（打开笔记 = 快照 + 队列、压缩、回收站……）只在 trait 中实现一次。差分 proptest
   保证两个后端语义一致。
2. **sqlite-wasm + OPFS 暂时搁置。** 它需要将 SQLite 从 C 编译为 wasm，而我们机器上没有可用的
   clang。IndexedDB 则已经过原版验证。将来可以在同一 trait 之下重新讨论这个问题。
3. **单一写入者。**
   - 原生：`StoreServer`，一个拥有数据库的线程，带有按窗口的客户端和广播。
   - Web：SharedWorker。
4. **相较原版的改进。**
   - 快照与本地压缩（10,000 个 op 或 16 MiB），不改变交换格式。
   - 遇到更新的数据库时拒绝打开，而不是将其清除。
   - 被拒绝的 op 被中性化，而不是删除。

### 交换（`nb-ntb`）

1. **手写 FlatBuffers**（约 400 行），而非 `planus` 或 `flatc`。
   - 结构体联合（unions of structs）无法生成。
   - 必须容忍放置超出对象大小的结构体。
   - 输出必须是确定性的。
2. **显式的转换层。** 它重写 Dowze Note 扩展（`MoveText`、标记删除、中性化的 op），并补全
   `Page` / `Origin`。导入时，它解析隐式值：默认背景、页面锚点、连接线所在页面。
3. **iOS `.note` 导入**：原型解码器（`dowze-note-import`）在 `legacy-note` 函数之后被复用。
   结果被转换为 op，原 PDF 作为矢量背景。

## 影响

- **`.ntb` 无损往返**（针对可表达的 op）：在 34 种持久类型上，状态一致，第二次写入逐字节一致。
  少数没有对应项的 Dowze Note 字段列在 `nb-ntb` 的 README 中。
- **突然终止。** 写入期间收到 `SIGKILL` 会留下完整的数据库，批次保持完整。
- **Web。** 写入在 `flush().await` 之后持久化。宿主必须在任何网络发送之前调用 `flush`，
  以满足预写日志。
- **资源以 SQLite BLOB 存放。** 如果数据量有需要，仍可改为按 SHA-512 分文件存储。
- **已压缩的笔记。** 导出 `.ntb` 需要完整日志；本地压缩只会裁剪已确认且较早的 op。
