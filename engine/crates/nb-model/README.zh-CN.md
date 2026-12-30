# nb-model — Dowze Note 数据模型

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

`nb-model` 是 Dowze Note 的数据核心。其中，一条笔记是一个 **CRDT 操作日志**，被物化为渲染引擎所查询的状态。该 crate 没有界面、没有 I/O、没有线程、没有系统时钟、没有随机性：它可以编译到 `wasm32-unknown-unknown`。

它对应第 0 阶段的 spike（技术验证）S3（`docs/PLAN_PRODUCTION.md` §3.4、§4）。其语义与日志规范保持一致：

- `docs/specs/format-ntb.md` 和 `docs/specs/format-ntb.fbs`；
- `docs/specs/persistance.md`；
- `docs/specs/api-serveur.md` §5 和 §9。

名称和代码都是我们自己的。借助逐字段的对应关系（§“`.ntb` 对应关系”），第 1 阶段将能够接入一个 `.ntb` crate。架构决策：`docs/adr/ADR-002-modele-donnees.md`。

```text
src/
  ids.rs        SiteId、OpId（Lamport）、ItemId（= SeqId）、Uuid、AssetHash、确定性哈希
  values.rs     几何、颜色、枚举、页面背景、资源、锚点、端点
  path.rs       路径 codec，与 format-ntb §5 逐字节相同（头部、f16/f32）
  lww.rs        LWW 寄存器 + Props / Patch / State 宏（stamp 紧凑序列化）
  rga.rs        分块 RGA 序列：插入、墓碑、复活、移动
  text.rs       富文本：字符（Unicode 标量）、标记、段落、runs
  entities.rs   放置、元数据、页面、墨迹、形状、块、表格、连接线、
                组、录音、评论
  op.rs         Op、Payload、因果依赖、`.ntb` 类型对应关系
  state.rs      NoteState：操作的全量应用 + 渲染查询
  engine.rs     因果投递：按站点 FIFO、等待依赖、重复项
  undo.rs       保留的逆操作、按站点的撤销栈
  note.rs       Note：时钟、日志、撤销、发送队列、确认、快照、
                历史（版本）、音频回放
  edit.rs       编辑辅助（可见序号 → 并发安全的操作）
  log.rs        因果顺序日志、缺失操作、导入操作的规范化
  sync.rs       版本向量、OpAck / NakError、带重试的发送队列
  presence.rs   临时操作：同伴在线状态、交互预览
  codec.rs      postcard 序列化 + 带版本的封装
```

规模：`src/` 中约 7 000 行（其中约 750 行是单元测试），另有 1 900 行集成测试。共有 76 个测试和一个 doctest。

## 设计

### 标识符与时钟

- `SiteId(u16)`：由服务器分配的站点。`SiteId::SERVER = 65535` 保留给服务器的操作（`AssetPersisted`）。站点 0 是本地笔记的默认创建者。
- `OpId { counter: u32, site }`：Lamport 时钟，具有全序（先计数器，再站点）。它既是重放顺序，也是所有 LWW 寄存器的仲裁者。`.ntb` 中的布局（`site u16`、填充、`timestamp u32`）属于转换 crate。
- `ItemId { op, index }` 对应 `SeqId`：一个操作产生的第 n 个元素（字符串中的一个字符、一个 `CreatePages` 中的一页、一个 `InsertTableAxis` 中的一行）。
- `EntityId = OpId`：实体由其创建操作标识。
- 每个操作还带有一个**按站点稠密的序号**（`seq` = 1、2、3…）。它使版本向量精确、空洞检测（`out_of_order`）变得简单，并让“缺失操作”的计算直接可得。对于导入的操作，该序号通过按计数器对该站点的操作排序得出：`log::normalize_foreign_ops`。
- 时间戳：
  - `client_time`：Unix 毫秒，由宿主提供；
  - `server_time`：在收到确认时设置；
  - `audio_time`：笔记的音频时钟；缺省时等于 `client_time`（`Op::audio_clock`）。

### CRDT 语义

| 对象 | 机制 |
|---|---|
| 实体字段（颜色、宽度、位置…） | 按字段的 LWW 寄存器，以 `OpId` 决胜。基准值 = 创建操作 |
| Z 顺序 | 显式（寄存器），否则使用创建的 `client_time`：较新的实体排在前面；按 (Z, `OpId`) 排序 |
| 删除 | 可复活的 LWW 墓碑：实体、页面、表格轴、字符、标记 |
| 文本 | RGA：在锚点之后插入；同级之间，较大的 id 优先；每个 Unicode 标量一个元素 |
| 页面顺序、表格轴 | 相同的 RGA，无内容 |
| 移动（页面、文本） | 新位置 + LWW“当前位置”寄存器：绝不重复 |
| 字符样式 | 锚定到字符的标记（`Before` / `After` / `StartOfDoc` / `EndOfDoc`）；按属性和按字符的 LWW；除链接外可向右扩展 |
| 段落样式、复选框 | 读取每个段落**之前换行处**的标记（第一个段落没有） |
| 正在绘制的墨迹 | 按操作排序的 `AppendInkPath` 批次，追加在路径最后一次重写之后（忽略开头的 moveto）；临时的 LWW 尾部 |
| 同时创建的表格单元格 | 按坐标（表格、行、列）排列文本：两个实体互为别名；较小者为规范实体 |
| PDF 字段 | 按（PDF，字段名）的 LWW |

**RGA 与 `SeqId` 顺序。** 在 `.ntb` 中，一个 `InsertString` 的 k 个字符都是锚点的子节点，按 `SeqId` 递减排列（同一操作内，序号 0 在最前）。在这里，它们构成一条链。得益于 Lamport 性质，两种形式产生相同的遍历结果：每个元素的计数器都高于其锚点。同一操作内部的比较从不参与集成。交错情形由测试覆盖。

### 乱序投递与收敛

`NoteState::apply` 是一个**全函数**：对不存在或类型不同的对象的引用会被确定性地忽略。`Engine` 保证因果顺序：

1. 按站点、按序号的 FIFO；
2. 显式依赖：一个操作会等待它所引用的所有内容的创建操作。它绝不会被丢弃；
3. 忽略重复。

一旦依赖得到满足，所有写入都可交换。因此，无论以何种顺序投递，即使存在延迟和重复，最终都会收敛到相同的状态。生成的快照甚至逐字节相同。

### 撤销（按站点，协作安全）

在应用本地操作之前，先计算它的**逆操作**：字段的旧值、删除所创建的内容、复活所删除的内容、恢复旧位置、移除样式标记。

每个逆操作都由原操作**保留**。只有当字段仍然持有该操作写入的值时才会被恢复；同伴的修改会被保留。如果一组操作已不再有任何有效内容，就跳过该组。

撤销会发出普通操作；它们的逆操作供重做使用。

### 服务器确认（`api-serveur.md` §5.5）

`Note::on_ack` / `OpQueue` 处理四种情况：

| 状态 | 处理 |
|---|---|
| 已接受 | 操作离开队列；`server_time` 被写入日志；返回 `server_seq` |
| 重复 | 成功，返回原始值 |
| 可重试的拒绝 | 该操作**及其后续操作**重新入队，从而避免空洞（`out_of_order`）。延迟：使用服务器的 `retry_after_ms`，否则按 1 秒到 60 秒指数退避 |
| 永久拒绝 | 该操作在日志中**被中和**（`Payload::Neutralized`，同一 id、同一序号），并在没有它的情况下重建状态。依赖它的操作会失去其引用。序号序列对同伴保持连续 |

### 快照、压缩、历史、回放

- `Note::snapshot_bytes()` 编码状态、版本向量和待处理操作。`Note::from_snapshot(site, bytes, tail)` 重新加载，然后重放队列。
- `Note::compact(before)` 将尽可能长的先前操作前缀并入以编码形式保留的基准。当前状态不变。落后太多的同伴会收到 `NeedSnapshot`。
- **版本**（`api-serveur.md` §9）：`Note::history_sessions(&SessionRules::default())` 切分日志：
  - 10 分钟没有操作后开始新版本；
  - 每个版本最多 30 分钟；
  - 在擦除笔记至少 90% 文本的操作**之前**切分。

  `Note::state_through(last_op)` 给出一个版本的内容，`Note::state_at(t)` 给出某一时刻的状态。
- **音频回放**：`NoteState::entities_on_page_at_audio_time(page, t)` 立即应答，因为每个实体都保存其创建时的音频时间，基于笔记的音频时钟。`Note::state_at_audio_time(t)` 执行一次完整重放。

### 无撤销的操作、临时站点

- `Note::commit_untracked(payload)` 像 `commit` 一样发出本地操作（标识符、序号、时间戳、发送队列），**但没有撤销条目**，也不影响重做栈：用于音频录音到达、系统产生的操作。
- `resite::resite` 将临时站点中从未发送的操作改写为服务器分配的副本：标识符 `(réplica, base + rang)` 位于任何已知计数器之后，载荷中的引用（通过 serde 形式，其中每个 `OpId` 都是对象 `{counter, site}`），`seq` 序号依次递增。`nb-sync` 在首次在线打开时使用它。

### 临时操作

如果一个操作携带 `transient`（交互 + 延迟），或者它是 `Presence` 或 `EndTransient`，那么它就是临时的。它没有序号、不改动状态、从不记入日志，并且会过期。`PresenceTracker` 保存同伴的在线状态以及进行中交互的操作。

### 函数图（Dowze Note 扩展，第 37 屏）

- `EntityBody::Graph(Box<GraphState>)`、`EntityKind::Graph`、操作 `Payload::CreateGraph` 和 `Payload::ModifyGraphs`（放在 `Study` 之后、枚举末尾：postcard 兼容性）、`PayloadKind::{CreateGraph, ModifyGraphs}`。按字段的 LWW 寄存器（`GraphProps`）：框（`size`）、函数（`GraphFunction`：来源 + 颜色）、X/Y 范围（`GraphRange`）、标签、π 单位、仅曲线、网格、显著点、粗细、标签字号。撤销、收敛和快照与其他实体一样（`tests/graph.rs`）；`ntb_kind() = None`：`nb-ntb` 将它们保存在一个扩展条目中。辅助函数 `Note::create_graph` / `Note::modify_graph`。

### 学习：牌组、卡片、间隔重复（`study`）

- **牌组与卡片。** 它们是笔记中的实体，没有放置信息，由 `Payload::Study(StudyOp)` 创建和修改（枚举末尾的扩展变体）。
  - 它们与其他内容一样同步和撤销；通过 `SetDeleted` 删除。
  - 一张卡片带有 `deck`、`front`、`back`、`origin`、`suspended` 和 `order`，每个都是一个 LWW 寄存器。
  - 每个面（`CardFace`）包含文本、样式范围（`CharStyle`），以及可选的墨迹摘录（路径按 `.ntb` 中的方式编码，含页面原点和区域）或一张图像。
  - 视图：`NoteState::decks()`、`cards(deck)`、`card_count()`。编辑辅助：`create_deck`、`create_cards`（一个撤销步骤）、`modify_card`…
- **进度。** 进度属于用户个人，保持在共享日志之外。`Scheduler::replay` 确定性地重放 `Review { card, at_ms, rating }` 日志。
  - 算法属于 SM-2 系列，评级为 Again、Hard、Good 和 Easy。
  - 阶段：新卡片、学习中（1 分钟和 10 分钟步骤）、复习、重新学习（10 分钟）。
  - 初始容易度为 2.5，最小为 1.3。复习时 Again 减去 0.2；Hard 减去 0.15；Easy 加上 0.15，并带有 1.3 的奖励。延迟的复习会计算一部分延迟。
  - `preview` 给出每个按钮对应的到期时间。`queue` 先放入学习中的卡片，再放到期卡片，然后是最多 N 张新卡片。`counts` 给出计数器。
- **复习日志的存储。** 由 `nb-store` 保存（`append_review`、`reviews`、`reset_reviews`）。

## `.ntb` 对应关系

`Payload::ntb_kind()` 给出每个操作的 `.ntb` 判别值，扩展则为 `None`。

| `.ntb` | Dowze Note | 转换器备注 |
|---|---|---|
| 1 `SetMetadata` | `SetMetadata` | 没有值的 `Set*` 封装（“未定义”）→ 创建值，然后默认值 |
| 2 `AssetCloudPersisted` | `AssetPersisted` | 站点 65535 |
| 3 `CreatePage` | `CreatePages` | `Location` ↔ `after`；`PageCount` ↔ `count` |
| 4 `ModifyPage` | `ModifyPages { patch, move_to }` | `MoveTo.ToId` ↔ `MoveTarget::After` |
| 5 / 6 `Create/ModifyRecording` | `CreateRecording` / `ModifyRecording` | |
| 7 / 8 `InsertChar` / `InsertString` | `InsertText` | 1 个标量 → 7，否则 8；`TextField` 缺失 ↔ `BODY_TEXT` |
| 9 / 10 `RemoveChar(s)` | `RemoveText` | 1 个字符 → 9，否则 10 |
| 11 `ReviveChars` | `ReviveText` | |
| 12 `ModifyStyle` | `SetCharStyle` | 无值的 `SetX` ↔ `Some(None)` / `Some(false)` |
| 13 `ModifyParagraphStyle` | `SetParagraphStyle { start, end }` | 换行符（可选的 `SeqId`）；已废弃的 `IsChecked` → `UpdateCheckbox` |
| 14 `ClearStyle` | `ClearStyle` | |
| 15–17 `CreateInk` / `AddPathElements` / `ModifyInk` | `CreateInk` / `AppendInkPath` / `ModifyInks` | 路径**原样**复制（同一 codec）；`StyleMap` = `style_map` |
| 18 / 19 `Create/ModifyShape` | `CreateShape` / `ModifyShapes` | `ArrowHead::Single` ↔ `arrow_head` |
| 20 / 21 `Create/ModifyGroup` | `CreateGroup` / `ModifyGroup` | |
| 22 / 23 `Create/ModifyBlock` | `CreateBlock` / `ModifyBlocks` | `PositionLocked` ↔ `placement.locked` |
| 24 `ModifyPositions` | `ModifyPlacements` | `.ntb` 要求 `Page` 和 `Origin` 同时出现：导出器用当前原点补全 |
| 25 `DeleteEntities` | `SetDeleted { delete, revive }` | 六个列表 ↔ `Entity` / `Page` / `TableAxis` 目标 |
| 26 `TransientInteractionEnded` | `EndTransient` | 始终是临时的 |
| 27 `ModifyPDFField` | `SetPdfField` | |
| 28 `UpdateCheckbox` | `SetCheckbox` | `Location` 缺失 = 第一段 |
| 29 `PeerInteraction` | `Presence` | 始终是临时的 |
| 30 / 31 `Create/ModifyComment` | `CreateComment` / `ModifyComment` | 画布锚点（页面、点）、文本（锚点、焦点）、实体、回复 |
| 32 / 33 `Create/ModifyConnector` | `CreateConnector` / `ModifyConnectors` | 自由端点 = 页面 + 位置 |
| 34–36 表格 | `ModifyTable` / `CreateTableCell` / `InsertTableAxis` | 初始轴：`(op du bloc, i)` |
| — | `MoveText` | 扩展：应导出为删除 + 重新插入 |
| — | 针对 `Mark` 的 `SetDeleted` | 扩展（撤销样式）：应导出为基于状态计算的补偿性 `ModifyStyle` |
| — | `Neutralized` | 从不导出 |

导入：`log::normalize_foreign_ops` 丢弃临时操作，按 `Id` 排序（文件不一定按重放顺序排列），每个 `Id` 保留一份副本（优先携带 `ServerTime` 的那份），并给序号编号。

## 序列化决策：postcard（serde）

操作和内部快照使用 **postcard** 编码。它是紧凑的 serde 格式，整数使用 varint，且不嵌入模式，放在 `ENCR` + type + `FORMAT_VERSION` 封装中。替代方案是通过 `planus` 使用 FlatBuffers，并自带 `.fbs`。

1. **只有一个模式，即 Rust 代码**，第 1 阶段无需维护生成的代码。
2. **紧凑性**：规模测试中平均 80 字节/操作，包含墨迹路径。FlatBuffers 在每张小表上都要付出 vtable、偏移和对齐的开销。
3. **“零拷贝”在这里没有意义**：一个操作只应用一次，而快照无论如何都要重建为内存结构。
4. **可移植性**：`no_std` + `alloc`，兼容 wasm；postcard 1.x 格式已冻结。

代价：不能像 FlatBuffers 那样向后兼容地添加字段。规则：枚举变体加在末尾，任何不兼容的变更都要提升 `FORMAT_VERSION` 并迁移。

`.ntb` 格式（FlatBuffers）由独立的 `nb-ntb` crate 读写（手写 FlatBuffers，见其 README），按照上表进行。墨迹路径已经在 `.ntb` 二进制格式中。

第 1 阶段为实现精确对应所做的调整：

- `PdfPageSource` 描述一个页面**范围**（`page_offset`、`pages_consumed`、每页一个 `crop_boxes`），与 `PDFAsset` 相同。显示的 PDF 页面是 `NoteState::pdf_page_index(page)`，即 `page_offset` + 该页面在设置背景的操作中的序号。
- `Alignment` 只保留 `.ntb` 的值：自然、左、居中、右。
- `Note::translate` 同时写入页面和原点，如同 `ModifyPositions`。
- `Rga::elem_of_slot` 从槽位映射到其元素；用于页面锚点。

## 实测数据

机器：Intel Core i9-9880H 2.3 GHz、16 GB、macOS、`--release`。机器处于负载状态（正在编译其他 crate，平均负载 20 到 40）：时长为数量级，大小为精确值。

```text
CARGO_TARGET_DIR=target-model cargo test --release -p nb-model --test scale -- --ignored --nocapture
```

**1 005 001 个操作的混合。** 由 4 个站点生成，每 2 500 个本地操作同步一次。路径相对于笔画原点，因此使用 f16：

| 操作类型 | 占比 |
|---|---|
| `CreateInk`（6 到 11 个元素） | 25% |
| `AppendInkPath`（每批 5 个元素） | 30% |
| `InsertText`（逐字符输入） | 20% |
| `ModifyPlacements` | 8% |
| `ModifyInks` | 5% |
| `SetCharStyle` | 4% |
| `SetDeleted` | 3% |
| `CreatePages` | 2% |
| `RemoveText` | 2% |
| `SetMetadata` | 1% |

**最终状态**：20 171 个页面、251 243 个实体和 181 680 个字符。

| 测量项 | 数值 |
|---|---|
| 应用，因果顺序（新副本） | 空闲时 **≈ 920 000 次操作/秒**；高负载时 150 000 次操作/秒 |
| 应用，站点乱序（最大等待 ≈ 12 000 个操作） | 空闲时 ≈ 690 000 次操作/秒 |
| 本地操作（撤销逆操作 + 发送队列） | 100 000 到 150 000 次操作/秒 |
| 编码后的日志 | 80.5 MB，**80 字节/操作** |
| 快照 | **75.1 MB**；空闲时写入 0.2 到 0.3 秒 |
| 从快照重新加载 | 空闲时 **≈ 0.6 秒** |
| 物化状态内存 | 281 MB，即每个笔画 ≈ 1.1 KB，含路径 |
| t/2 时刻的状态（重放 500 000 个操作） | 空闲时 ≈ 0.25 秒 |
| 一个 `Op` / 一个 `Payload` 的内存大小 | 144 字节 / 72 字节 |

“空闲时”指的是第一组测量，是在与规范对齐之前、在负载较少的机器上进行的。关键代码路径（RGA、LWW、引擎）此后没有改变。

**收敛**：

- 标准 proptest：2 × 96 个用例，3 到 5 个副本，最多 200 个动作；
- 长变体（默认忽略）：992 个场景，1 984 000 个动作，**持久化 1 000 662 个操作，无任何分歧**；
- 故意的代码变异（RGA 跳过规则、LWW 顺序）：在不到一秒内被检测到。

## 测试

```text
CARGO_TARGET_DIR=target-model cargo test -p nb-model                 # 76 个测试 + doctest
CARGO_TARGET_DIR=target-model cargo test --release -p nb-model -- --include-ignored --nocapture
CARGO_TARGET_DIR=target-model cargo clippy -p nb-model --all-targets -- -D warnings
CARGO_TARGET_DIR=target-model cargo build --target wasm32-unknown-unknown -p nb-model
```

| 文件 | 内容 |
|---|---|
| `src/*`（单元测试） | RGA、标记与段落、路径 codec（规范示例 A 和 B，逐字节）、LWW 与紧凑序列化、发送队列、版本向量、乱序投递、在线状态、封装、导入操作规范化 |
| `tests/ops.rs` | 每个操作族一个测试：逆序复制、二进制往返、重新加载。覆盖 36 种 `.ntb` 类型。并发单元格别名。`ModifyPages` 移动 + 可撤销的背景 |
| `tests/text_rga.rs` | 同一位置的并发输入、文档开头、在被删除范围内插入、删除 / 复活、重叠样式、在粗体边缘输入、段落切分、并发移动、粘贴 20 000 个字符 |
| `tests/undo.rs` | 撤销 / 重做；只恢复被撤销的字段；不覆盖较新的远程写入；跳过失效的组；保留同伴的文本；撤销删除与并发修改并存；整个笔画；页面与标记；并发撤销 |
| `tests/history.rs` | 某时刻的状态、压缩、快照 + 队列 + 待处理操作、音频回放、确认、版本（暂停、上限、大规模擦除）、被拒绝的操作中和 |
| `tests/convergence.rs` | proptest：3 到 5 个副本、20 种编辑类型（含笔记正文）+ 撤销 / 重做、带延迟和重复的随机投递；文本变体；100 万操作的长变体 |
| `tests/scale.rs` | 100 万操作的规模测试 |

## 已知限制

- **内存**：每个字段一个 `Reg`，即每个笔画约 1.1 KB。为从未修改过的实体提供冻结形式尚待完成。
- **历史**：从基准重放，没有检查点。墓碑从不回收。
- **RGA**：向前输入不会交错。两个并发的“向后”输入可能交错；Fugue 可以修正这种情况（见 ADR）。
- **组**：成员列表是一个单一的 LWW。
- **校验**最小化（由服务器校验）：引用从未创建对象的操作保持挂起（`pending_len`）。
- **扩展**在 `.ntb` 中没有等价物：`MoveText`、标记删除、`Neutralized`。转换器必须重写它们（见上表）。
- **`Set*`“未定义”封装**：它们被导入为创建值。含义相同，但此类字段的逐字节往返不保证。
- wasm 二进制文件的大小尚待测量：首先需要一个 `cdylib` 门面。

## 需要与其他团队敲定的问题

1. **服务器标识符。** `api-serveur.md` §5.1 提议 `replica_id u32` 和 `counter u64`，而 `.ntb` 要求 `site u16` 和 `timestamp u32`。模型遵循 `.ntb`。服务器必须采用它，否则转换器必须限制取值。
2. **空洞检测。** 使用 Lamport 计数器时，如果没有每个副本的稠密序号，服务器无法发现空洞（§5.5 规则 5）。必须在 `ops.push` 中携带 `seq`（或该副本上一个操作的 id）。
3. **永久拒绝。** 为了不阻塞该副本的后续操作，服务器必须将拒绝的操作记录为已消费，并向同伴投递一个中性标记，等价于 `Payload::Neutralized`。
4. **`format-ntb.md` §5.6 示例 A 中的错误。** 检查 1 被标为 (13, 0)，但字节 `00 4a` 在 f16 中编码的是 12.0（13 写作 `80 4a`）。测试复现了这些字节。

## 第 1 阶段尚未完成的工作

1. 已完成：`nb-ntb`（读写 `.ntb`、导入 `.note`）和 `nb-store`（本地存储）。尚需在观测台生成的真实样本文件上运行往返测试。
2. 在 `nb-store` 中持久化历史数据库。
3. 历史检查点；减少内存（路径 arena、冻结状态）。
4. 按子路径的部分擦除（内部 moveto、按子路径的 `StyleMap`）。
5. 服务器端和导入时的校验（`format-ntb.md` §7）。
6. 模糊测试（`cargo-fuzz`），目标 1 000 万次操作无分歧。wasm-bindgen / UniFFI 门面。
