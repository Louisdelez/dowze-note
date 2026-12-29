# nb-search — 全文搜索

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

Dowze Note 的笔记库搜索与笔记内搜索（⌘F）。决策：ADR-008。

## 索引内容

| 来源 | 分段（`SegmentKey`） | 条目 | 高亮框 |
|---|---|---|---|
| 标题 | `Title` | 笔记状态 | 否 |
| 输入文本（正文、块、单元格） | `Text(TextKey)` | ops / 状态 | 否（由文本引擎放置选区） |
| 批注 | `Comment(id)` | ops / 状态 | 否 |
| PDF 文本 | `Pdf { asset, page }` | `PdfPageText`（来自 `nb-pdf` 的字符与框） | 是，每字符一个 |
| 手写识别 | `Handwriting(page)` | `HandwritingResult`（词、框、笔画、候选项） | 是，词框 |
| 转录 | `Transcript { recording, start_ms }` | `TranscriptPart` | 否（时间位置） |

## 用法

```rust
use nb_search::{SearchEngine, MemIndex};

let mut engine: SearchEngine<MemIndex> = SearchEngine::load(&store)?; // 或在原生下使用 TantivyIndex
engine.index_note(note_id, note.state());          // 打开、导入
engine.on_ops(note_id, note.state(), &applied_ops); // 之后：增量
engine.set_pdf_text(note_id, &page_text);
let hits = engine.search("photosynth", 50, |id| !in_trash(id)); // 按笔记分组，摘要片段
let mut find = engine.find_in_note(note_id, "mitochondrie");     // ⌘F
find.next_hit(); find.prev_hit();                               // ⌘G / ⌘⇧G
engine.persist(&mut store)?;                                     // 设置 `search/doc/<uuid>`
```

## 查询

- **折叠**：小写化，去除重音（NFKD），连字 `œ → oe`、`æ → ae`、`ß → ss`。
  “ÉTÉ”、“ete” 和 “été” 等价。返回的位置对应原始文本（按字符计）。
- **前缀**：输入过程中的最后一个词（末尾没有空格），或任意后跟 `*` 的词。
- **拼写错误**：编辑距离在不超过 4 个字母时为 0，5 至 8 个字母时为 1，更长为 2。
- 当**所有**词都出现时，笔记匹配。BM25 评分（k1 = 1,2，b = 0,75）；标题计双倍权重；
  精确 > 前缀 > 近似。

## 索引

- `MemIndex`：纯 Rust，有序字典（按区间处理前缀），支持所有目标。
- `TantivyIndex`（`tantivy` 功能，默认启用，仅原生）：内存中的 tantivy 0.27，
  使用我们的分词器。tantivy 无法为 `wasm32-unknown-unknown` 编译（依赖
  `getrandom` 没有 Web 后端）。

两个索引都会在启动时根据持久化的文档重建。笔记文档也用于摘要片段和 ⌘F。

## 测量

Release，Apple Silicon，5 000 篇 300 词的人工合成笔记（`cargo test -p nb-search --release -- --ignored`）：

| 索引 | 索引耗时 | 查询（平均） | 持久化 | 重新加载 |
|---|---|---|---|---|
| `MemIndex` | 1,6 s | 3,8 ms | 26 ms（14,3 MB） | 1,5 s |
| `TantivyIndex` | 0,7 s | 2,8 ms | 17 ms | 0,8 s |

在基准测试的查询集上，两个索引返回的结果相同。

## 测试

`cargo test -p nb-search` 覆盖：

- 折叠；
- 在两个索引上运行同一套测试；
- 基于 ops 的增量索引；
- PDF 框和手写框；
- 上一项 / 下一项导航；
- 持久化与重新加载。

基准测试标记为 `#[ignore]`。
