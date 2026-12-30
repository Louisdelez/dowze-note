# nb-ntb — `.ntb` 格式

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

`nb-ntb` 读写 Notability Web/Desktop 的交换格式（`.ntb`）。它可以在 `.ntb` 日志和 Dowze Note 的操作日志（`nb-model`）之间无损转换。它还在 `legacy-note` 功能后面将旧的 iOS 笔记（`.note`）导入为操作。

代码只依据我们的规范编写：`docs/specs/format-ntb.md` 和 `docs/specs/format-ntb.fbs`。没有复用任何原始代码、模板或第三方文件：所有测试数据都由我们的测试生成。

| 模块 | 职责 |
|---|---|
| `fb` | 最小化的 FlatBuffers，手写实现（见下文决策） |
| `codec` | 36 张操作表与 `nb_model::Op` 之间的逐字段对应，相同的 `id` 和与 `.fbs` 相同的默认值 |
| `convert` | 写入时重写 Dowze Note 扩展；读取时解析隐式值 |
| `archive` | ZIP 容器 |
| `export` | 以 Markdown、RTF 和纯文本输出文本层；通过 `PageRenderer` 钩子输出页面图像 |
| `images` | 将图像导入为页面（PNG、JPEG、GIF、WebP、BMP） |
| `library` | 笔记库归档（`library.json` + 每条笔记一个 `.ntb`）与恢复 |
| `study` | 学习卡片：导入手工输入 / TXT / CSV / Anki `.apkg`，3 000 张卡片上限，CSV 导出 |
| `legacy` | iOS `.note` 导入（`legacy-note` 功能） |

规模：约 2 850 行代码和 640 行测试。

## 决策：手写 FlatBuffers 而不是 `planus`

1. **结构体联合。** `CommentAnchor` 和 `ConnectorEndpoint` 将结构体放在行外，由联合直接指向（规范 §2.6）。`flatc` 和 `planus` 无法生成这种情况。
2. **超出对象大小的结构体。** 参考写入器会把结构体放在声明的对象大小之外（§2.4）。我们的读取器只检查缓冲区边界：它接受这些文件，并拒绝任何越界访问。
3. **确定性输出。** 相同的操作总是产生相同的字节：
   - 父级先于其子级写入，引用为正偏移；
   - 标量和结构体自然对齐（`Uuid` 和 `AssetHash` 为 8 字节）；
   - 共享 vtable。
4. **代码少且无需代码生成。** 通用读取器和写入器约 400 行。与 `nb-model` 的对应关系无论如何都需要手写。

## 读取

`archive::read` 的流程如下：

1. 校验归档：
   - `version` 为 `1`；
   - `manifest.json` 是有效的 JSON；
   - `noteBundle` 存在；
   - `SchemaVersion` 不超过 21；
   - 每个 asset 的名称是其内容的 SHA-512（忽略扩展名）；
   - 如果缩略图存在则读取；
   - 其他条目原样保留。
2. 解码操作并丢弃临时操作。
3. 将它们传入 `normalize_foreign_ops`：按 `Id` 排序，每个 `Id` 只保留一份副本（优先带有 `ServerTime` 的那份），按站点编号 `seq` 序号。
4. 解析 `.ntb` 中隐含的内容：
   - 没有 `Background` 的 `CreatePage` 使用笔记的默认背景；
   - 锚点页面变为其当前位置；
   - 连接线的页面是自由端点的页面，否则是所挂载实体的页面。

读取器接受 deflate 和 stored 条目。

## 写入

`archive::write` 按以下顺序生成：`version`、`noteBundle`、`manifest.json`、无扩展名的 `assets/<sha512>`、`thumbnail.png`，然后是额外条目。条目使用 deflate 和固定日期，`SchemaVersion` 为 21。

在编码之前，`convert::to_ntb_ops` 使日志能够用 `.ntb` 表达：

| Dowze Note 情形 | 写入 `.ntb` 的方式 |
|---|---|
| 页面锚点（序列槽位） | 页面标识符 |
| 通过恢复移动页面（撤销） | 在前一页面之后执行 `MoveTo` |
| `MoveText` | 在目标位置 `InsertString`，使用与我们槽位相同的标识符，然后对旧字符执行 `RemoveChars`（转换站点 65534）。后续引用会指向新字符 |
| 日志末尾被删除的样式标记（撤销样式） | 省略，标记的删除和复活也同样省略 |
| 被中和的操作、临时操作 | 省略 |
| 放置操作中只有 `Page` 或 `Origin` | 用当前值补全（`.ntb` 要求二者同时出现） |
| 返回隐式 Z 顺序 | 显式 `ZIndex` 等于创建时的 `client_time` |

## 往返覆盖范围

测试 `every_op_kind_roundtrips_to_identical_state`：写入一条笔记，重新读取，然后在一个新副本中重放。

- **物化状态完全相同**，包括 LWW 时间戳。
- **第二次写入逐字节相同**。
- bundle 包含 **34 种持久类型**；类型 26 和 29 按定义是临时的，从不写入。

| `.ntb` 类型 | 覆盖内容 |
|---|---|
| 1 `SetMetadata` | 所有字段，包括 `CoverPageId` 和“未定义”的 `SetString` 封装 |
| 2 `AssetCloudPersisted` | 站点 65535 |
| 3 / 4 页面 | PDF 范围（`PageOffset`、`PagesConsumed`、`CropBoxes`、旋转）；移动；书签 |
| 5 / 6 录音 | asset、分段、`ZIndex` |
| 7–11 文本 | `InsertChar`、`InsertString`（基本平面之外的 emoji）、`RemoveChar`、`RemoveChars`、`ReviveChars`、笔记正文（`TextField` 缺失） |
| 12–14 样式 | 十二个属性；空封装；段落范围；字符和段落的 `ClearStyle` |
| 15–17 墨迹 | 逐字节复制的路径、`StyleMap`、笔、效果、丝带、填充、带临时尾部的实时流式追加 |
| 18 / 19 形状 | 带控制点和箭头的线、多边形、椭圆、尺寸标注、`SmartHighlight`、`Force` |
| 20 / 21 组 | |
| 22 / 23 块 | 文本（纸张、边距、宽度适配）、图像（裁剪、镜像、图注、URL）、数学、表格 |
| 24 位置 | 页面、原点、旋转、缩放、`ZIndex` |
| 25 删除 | 六个列表：实体、页面、表格轴 |
| 27 PDF 字段 | 文本和布尔值 |
| 28 复选框 | 包括第一段（没有 `Location`） |
| 30 / 31 评论 | 四种锚点、解决、图钉移动 |
| 32 / 33 连接线 | 三种端点、折弯、终端、标签 |
| 34–36 表格 | 轴、单元格、尺寸、表头 |

其他测试验证：

| 测试 | 内容 |
|---|---|
| `undo_redo_history_roundtrips` | 15 次撤销和 5 次重做；相同的文本、段落、页面和实体 |
| `extensions_are_rewritten` | `MoveText`（前进、返回、删除已移动的字符）、被撤销的标记、放回原位的页面、被中和的操作：相同的渲染 |
| `reader_accepts_stored_entries_extensions_and_extra_files` | stored 条目、`<sha512>.pdf` asset、保留的 iPad 条目 |
| `reader_rejections` | 读取器的八种拒绝情形 |
| `minimal_file_per_spec_procedure` | §9 流程 |
| `foreign_order_duplicates_and_default_background` | 乱序、重复、隐式背景 |
| `random_notes_roundtrip` | 48 条随机笔记的 proptest：渲染相同且重写稳定 |
| `legacy`（`legacy-note` 功能） | 合成的 `.note`（由测试构建的带键归档）和原型文档，包含 PDF 背景、旋转图像、样式文本、带音频时间的荧光笔、录音 |

## `.note` 导入（`legacy-note` 功能）

该功能依赖原型的 `dowze-note-import` crate，通过路径引入。它解码 `Session.plist` 并生成一个 `dowze_note_core::Note`，再由 `legacy::from_core_note` 转换为操作：

- 元数据；
- 页面（纸张，或**矢量 PDF 背景**：原始 PDF 在包中的 `…/PDFs/<nom>` 下找到，而不是原型栅格化的图像）；
- 笔画：原点加 f16 相对路径，宽度和力度来自压力；
- 带样式的文本；
- 图像，含裁剪和旋转；
- 录音以及元素的音频时间；
- 保留 Z 顺序。

## 其他格式（第 2 阶段）

### 文本层导出（`export`）

- **阅读顺序。** 先输出正文文本。然后逐页，按从上到下、从左到右的顺序取块：文本、图像图注、表格和公式。
- **`to_markdown`。**
  - CommonMark，加上 GFM 表格和复选框。
  - 粗体、斜体和删除线；用 `==…==` 表示高亮；链接；行内代码和带语言标注的代码块；列表和引用块。
  - 公式使用 `$$…$$`。特殊字符会被转义。
- **`to_rtf`。**
  - RTF 1.x，带颜色表（文本和高亮）。
  - 粗体、斜体、下划线、删除线、上标、下标和字号。
  - 列表以文本表示，表格使用 `\trowd`，Unicode 使用 `\uN?`。
- **`to_plain_text`。** 单元格之间用制表符分隔。
- **页面图像。** `export_page_images` 调用 `PageRenderer`，`nb-render` 用其离屏渲染实现该钩子。钩子接收格式（PNG 或带质量的 JPEG）、缩放比例以及“纸张或透明背景”的选择。文件名遵循 `<titre> - page <n>.png` 模式。

### 图像导入（`images`）

- 从头部读取格式和大小，无需解码。
- 每张图像在末尾创建一个页面，使用笔记的默认背景。图像在边距内居中，必要时缩小，绝不放大（1 px = 1 pt）。
- 一次撤销即可移除页面及其图像。
- 字节存入 `nb-store` 的 asset 存储。
- 无法识别的文件（例如 HEIC）会使整个导入失败，不会部分导入。

### 笔记库归档（`library`）

- **归档内容。**
  - `library.json`：工作空间、整理器、笔记摘要（包括回收站）、音频流和学习复习记录。
  - `notes/<uuid>.ntb`：任何 `.ntb` 读取器都能读取的文件，包含引用的 asset 和缩略图。
  - `audio/<uuid>`：原始音频流。
- **`.ntb` 的私有条目。** 它们支持无损恢复：
  - `dowze-note/snapshot`：本地快照，因为日志可能已被压缩；
  - `dowze-note/ops`：快照之后的原生日志，包括学习操作。
- **`restore_library`。**
  - 已存在的笔记会以**副本**形式在新标识符下恢复，或根据 `OnConflict` 跳过。
  - 恢复的操作被标记为“待发送”；服务器会忽略重复项。

### 学习卡片（`study`）

- **读取的格式。**
  - 手工输入：术语和定义用制表符或逗号分隔；卡片用换行符或 `;` 分隔。
  - Anki TXT，带 `#separator` 和 `#html` 头。
  - RFC 4180 CSV：自动检测分隔符，识别并忽略表头。
  - `.apkg`：`collection.anki2`、`anki21` 或经 zstd 压缩的 `anki21b`（`ruzstd`）。数据库使用 `rusqlite` 在内存中读取（`serialize` 功能）。
- **Anki 字段清理。**
  - HTML 被简化为纯文本。
  - 填空文本 `{{c1::…}}` 会被转换。
  - 音频和图像像原始版本中一样被移除。
- **限制。** 在任何写入之前检查 `FREE_IMPORT_CARD_LIMIT = 3000`（`offres-quotas.md`）。`apply_import` 在一个撤销步骤中创建牌组及其卡片。
- **wasm。** 不支持 `.apkg`（没有 SQLite）：该功能返回 `Unsupported`，Web 客户端通过服务处理（`POST /v1/study/imports`）。其他格式在各处都可用。
- **`export_csv`。** 以 CRLF 写入 `front,back`，使用 RFC 4180 转义。

### 真实文件

如果 `DOWZE_NOTE_NTB_SAMPLES` 指向一个目录，`cargo test -p nb-ntb --test formats` 会重新读取其中每个 `.ntb`（包括子目录）。它重写文件、再次读取，然后比较操作、asset 和物化状态。没有文件被复制到仓库中。

## 限制

- **没有 `.ntb` 等价物**（写入时丢失，已有记录）：
  - 笔画和连接线的 `PositionLocked`；
  - 创建后对工具、音频时长、力度或智能荧光笔的修改；
  - 创建时已经解决的评论；
  - 重置为原始值的 PDF 字段（写为空文本）；
  - 连接线的页面、原点、旋转和缩放。
- **`Set*`“未定义”封装**：它被读取为创建值或默认值。渲染相同，但外部文件的字节不同。
- **并发下的页面锚点**：“页面 → 当前槽位”的解析按 `Id` 顺序进行。对于并发的页面移动，位置可能与作者的不同；结果仍然是确定性的。
- **转换标识符**：由 `MoveText` 重写添加的操作使用站点 65534。
- **已压缩的笔记**：`nb-store` 的本地压缩会删除日志开头。`nb-ntb` 必须接收完整日志；它不会从状态重建操作。笔记库归档通过私有条目 `dowze-note/snapshot` 绕过该问题，但被其他软件读取的已压缩笔记的 `.ntb` 只包含日志末尾。
- **函数图**（Dowze Note 扩展 `CreateGraph` / `ModifyGraphs`）：没有等价的 `.ntb` 对象。这些操作以及针对图的通用操作（`SetDeleted`、`ModifyPlacements`）会完整写入 ZIP 条目 **`dowze-note/ext-ops`**（`b"ENX1"` + postcard，模块 `ext`）；bundle 只保留可表达的部分。Dowze Note 在读取时重新注入它们（精确往返，测试 `graphs_survive_roundtrip_in_extension_entry`）；其他读取器忽略该条目，看到的笔记没有函数图。
- **学习操作**（牌组、卡片）：它们没有 `.ntb` 等价物，写入时会被省略，仅针对它们的删除也会被省略。笔记库归档会保留它们。

## 命令

```text
CARGO_TARGET_DIR=target-model cargo test -p nb-ntb [--features legacy-note]
CARGO_TARGET_DIR=target-model cargo clippy -p nb-ntb --all-targets [--features legacy-note] -- -D warnings
CARGO_TARGET_DIR=target-model cargo build --target wasm32-unknown-unknown -p nb-ntb
```
