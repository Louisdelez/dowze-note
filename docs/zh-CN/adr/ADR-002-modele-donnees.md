# ADR-002 — 数据模型：自行编写的 CRDT 操作日志

[Français](../../adr/ADR-002-modele-donnees.md) | [English](../../en/adr/ADR-002-modele-donnees.md) | **简体中文**

> 本文是[法语原文](../../adr/ADR-002-modele-donnees.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

- **状态**：已接受（第 0 阶段 spike S3，实现于 `engine/crates/nb-model`）
- **日期**：2026 年 11 月 13 日
- **范围**：`nb-model`；约束 `nb-store`、`nb-sync`、`nb-ntb`、`nb-render` 和服务器
- **相关文档**：
  - `docs/PLAN_PRODUCTION.md` §3.4、§4（S3）和 §5；
  - `docs/ANALYSE_REA.md` §4；
  - `docs/specs/format-ntb.md` 和 `docs/specs/format-ntb.fbs`；
  - `docs/specs/persistance.md`；
  - `docs/specs/api-serveur.md` §5 和 §9；
  - `engine/crates/nb-model/README.md`。

## 背景

原型将笔记保存为“扁平”的 JSON 文档。它不支持同步、协作、版本历史，也不支持可靠的音频回放。
对原始应用的分析（`ANALYSE_REA.md` §4）表明，其中的一条笔记是 CRDT 操作日志：

- Lamport 标识符 `Id{site:u16, timestamp:u32}`；
- 每个 op 携带 `AudioTime`；
- 文本使用 RGA（`SeqId`、`Boundary`）；
- 36 种载荷类型；
- 服务器确认 `OpAck`，包含 `NakError`、`Duplicate` 和 `Retryable`。

该模型承载产品的核心功能：笔迹 ↔ 音频同步、90 天版本历史、实时协作、按 op 撤销。`.ntb`
互操作性还要求与这些 op 一一对应。

spike S3 的要求：

| 要求 | 细节 |
|---|---|
| 收敛性 | 支持离线、乱序投递与重复；通过 1 M 个 op 的 proptest 证明 |
| 目标 | 可编译为 wasm |
| 撤销 | 按站点，协作下安全 |
| 快照 | 带压缩 |
| 历史 | 指定时刻的状态，以及指定音频时间点的状态 |
| 性能 | Apply ≥ 100,000 ops/s；大型笔记重载时间小于一秒 |

## 备选方案

| 方案 | 优点 | 缺点 |
|---|---|---|
| **Automerge 2/3**（Rust、wasm） | 通用 JSON 模型、富文本（类似 Peritext 的标记）、非常紧凑的列式存储、经考验的同步协议、内置完整历史 | 16 字节的 actor ID 和成组的变更：无法与 `.ntb` 中的 op（`site u16`，36 种类型）一一对应。没有撤销管理器。没有按 op 的“音频时间”字段（只有按变更的元数据）。在超大文档上内存占用和延迟更高。墨迹模型（实时流式传输的 f16 路径）只能变通地借助列表或不透明字节来表达。 |
| **Yrs**（Yjs 的 Rust 移植） | 非常快、编码紧凑、带来源跟踪的 `UndoManager`、在线状态协议（“awareness”）、生态广泛 | `Y.Map` 冲突按客户端 ID 裁决，而不是按字段的 Lamport LWW。数组中没有原生移动操作（实验性）。删除垃圾回收与历史不兼容，除非将其禁用。客户端 ID 是随机的 `u64`。语义和 ID 都与 `.ntb` 相距较远：转换层会变成一次重写。 |
| **Loro**（Rust） | Fugue 文本（减少交错）、类似 Peritext 的富文本、支持移动的列表和树、时间旅行（`checkout`）、“浅层”快照、撤销管理器、出色的性能 | 项目年轻（1.0 于 2024 年底发布），API 和格式仍在变动。`u64` 节点 ID。与观察到的 36 种 op 及按 op 的 `audio_time` 存在同样的映射问题。对 wasm 而言依赖较重。我们会把 Dowze Note 的存储格式绑定到第三方格式上。 |
| **diamond-types** | 极快的文本 | 仅支持文本：整个画布都无法覆盖。 |
| **自研 CRDT，对齐观察到的模型** | 与 `.ntb` 中的 op 一一对应（`OpId` ↔ `Id`）。逐字段选定语义：Lamport LWW、RGA、标记、移动。原生支持 `audio_time`、`server_time`、`OpAck` 和瞬时 op。格式与内存开销可控，依赖较少（serde、postcard、half）。 | 正确性由我们负责：需要一套属性测试和 fuzzing。优化较少：没有列式存储，按字段的内存占用更高。细节情形（反向交错、文本块移动）需要我们自行处理。 |

## 决策

我们在 `nb-model` 中自行编写 CRDT。其语义对齐观察到的模型：Lamport `OpId{counter, site}`、
逐字段 LWW、可复活的墓碑、用于文本/页面/表格轴的 RGA、通过位置 + LWW 寄存器实现移动、锚定到
字符的样式标记。36 种 op 类型使用我们自己的名称。

模型在 `format-ntb` 规范作出裁决之处均遵循该规范：

- 段落由其前面的换行符标识；
- 一个文本元素对应一个 Unicode 标量；
- `TextField` 缺失表示笔记正文；
- 隐式 Z 序取创建时的 `ClientTime`；
- 音频时间取 `AudioTime`，否则取 `ClientTime`；
- 并发表格单元格是别名（文本按坐标存放）；
- 墨迹路径使用同一编解码器，逐字节一致；
- `AddPathElements` 队列忽略所添加批次开头的 moveto。

每个 Dowze Note op 都有一个 `.ntb` 类型（`Payload::ntb_kind`），但有三项扩展例外：`MoveText`、
标记删除和 `Neutralized`。

相较于观察到的模型新增：

1. 每个 op 中的**按站点密集序号**（`seq`）。它使版本向量精确、去重变得平凡，并让“自某向量
   以来缺失的 op”计算直接可行。它还为服务器提供了检测缺口（`out_of_order`）的手段。对于导入
   的 op，它可由计数器推导。
2. 被**中性化**的 op（`Payload::Neutralized`）在日志中替换被服务器永久拒绝的 op。状态重建时
   会将其排除，而对其他节点来说序号序列保持连续。

内部序列化在带版本的信封中使用 **postcard**（serde）。FlatBuffers（`planus`）仅用于互操作
crate `nb-ntb`。crate 的 README 详述了原因。

研究过的库仍作为设计参考：

- Peritext（Automerge、Loro）用于可扩展标记；
- Yjs 的 `UndoManager` 用于按来源撤销；
- Fugue（Loro）用于交错问题。

如果“反向”并发输入测试暴露出易用性问题，我们将用 Fugue 替换 RGA 集成规则。这仅限于
`rga.rs` 内部，不会改变 op 格式。

## 影响

### 正面影响（在 spike 上实测）

- **收敛性**：在 992 个随机场景（3 至 5 个副本，乱序投递、延迟和重复）中持久化了 1,000,662
  个 op。没有分歧，快照逐字节一致。两次有意引入的代码变异（LWW、RGA 集成）均在一秒内被检测
  到。

- **1 M 个 op 的测量结果**（i9-9880H，release）：

  | 测量项 | 数值 |
  |---|---|
  | 应用，因果顺序 | ≈ 920,000 ops/s |
  | 应用，乱序 | ≈ 690,000 ops/s |
  | 编码后的日志 | 80 B/op |
  | 快照 | 75.1 MB |
  | 重载 | 0.56 s |
  | t/2 时的状态 | 0.23 s |

- **协作下安全的撤销**：每个逆操作由原 op 保存。
- **wasm**：`cargo build --target wasm32-unknown-unknown -p nb-model` 通过（无线程、文件、
  时钟或随机性）。
- **`.ntb` 互操作性**：转换仍是机械性的（README 中有 36 种 op 的对照表）。

### 负面影响与风险

- 正确性取决于我们的测试。fuzzing（`cargo-fuzz`）和 §5 目标（10 M 个 op 无分歧）已列入第 1
  阶段。
- 由于每个字段一个寄存器，状态内存约为每条笔画 1.1 KB。计划在第 1 阶段采用冻结形态或 arena。
- 历史从压缩后的基底重放，没有检查点：需在 `nb-store` 中补充。
- postcard 不描述其内容。类型若有任何不兼容演进，都需要提升 `FORMAT_VERSION` 并做迁移；
  enum 变体只能追加在末尾。
- 服务器必须校验 op（因果关系、密集序号、页面背景约束、标题长度），否则格式错误的 op 可能在
  客户端一直挂起。

### 与服务器之间的待定事项

`api-serveur.md` §5.1 提议使用 `u32` / `u64` 标识符，而 `.ntb` 强制要求 `u16` / `u32`。还需要
在其中传输 `seq` 序号，并为被拒绝的 op 设置中性标记。详见 crate 的 README。

### 后续跟进

将在第 1 阶段结束时，基于真实参考文件（`tests/golden/`），按三项标准重新评估：

1. 基准中最大笔记的内存占用；
2. 并发输入的易用性；
3. `.ntb` 转换的成本。

如果其中任何一项明显不达标，回退方案是仅用 Loro 处理文本，并封装在同一个 `RichText` 接口
之后。
