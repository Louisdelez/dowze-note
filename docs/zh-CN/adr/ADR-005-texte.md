# ADR-005 — 富文本：parley + fontique，基于 nb-model 的 CRDT 编辑，使用 Typst 排版数学公式

[Français](../../adr/ADR-005-texte.md) | [English](../../en/adr/ADR-005-texte.md) | **简体中文**

> 本文是[法语原文](../../adr/ADR-005-texte.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

- **状态**：提议（阶段 1，已在 `engine/crates/nb-text` 中实现）；iPad 上的数值待测量
- **日期**：2026 年 11 月 13 日
- **范围**：输入文本的排版与编辑（笔记正文、文本框、表格单元格）、代码块、公式、"纯文本"视图
- **相关文档**：`docs/PLAN_PRODUCTION.md` §3.1（`nb-text`）、§4（阶段 1）、§7（第 13 项）；
  `docs/INVENTAIRE_FONCTIONS.md` §5、§6；`docs/specs/ecrans/16-texte.md`；
  `docs/specs/etats-ui.md` §1.3、§1.8–1.10；`docs/specs/constantes-rendu.md` §12、§14；
  `docs/ANALYSE_REA.md` §3.2、§5；`docs/adr/ADR-002-modele-donnees.md`；
  `engine/crates/nb-text/README.md`

## 背景

Notability 的文本图层混合了富文本编辑器（样式、列表、复选框、引用、26 种语言的着色代码、链接、"/"菜单、Markdown 快捷键）、页面排版（文本分页、对齐纸张线、图片环绕）、从右到左书写、emoji 与 CJK、表格、LaTeX 公式以及"纯文本"视图。数据模型已经存在（`nb-model`，ADR-002）：字符 RGA、锚定到字符标识符的样式标记、在上一换行处读取的段落样式、复选框（`UpdateCheckbox`）、表格。所有内容都必须在 iPad、Mac、Windows、Linux、Android 和 Web（wasm32）上运行，并绘制在 `nb-render` 的 wgpu 画布中。

## 决策

### 1. 排版：parley + fontique（而非 cosmic-text）

| 方案 | 优点 | 缺点 | 结论 |
|---|---|---|---|
| **parley 0.13 + fontique（采用）** | 原生富文本（按范围设置样式、通过 `VerticalAlign` 实现上标/下标）、bidi、HarfRust 塑形；**可逐行控制**断行（`BreakLines`：x、宽度、回退）——正是图片环绕和分页所需的；bidi 光标与选区（`Cursor`、`Selection`）；fontique：按文种回退，3 个桌面操作系统使用系统字体，wasm 上不包含字体 | API 仍较新（0.x） | 采用 |
| cosmic-text | 成熟、内置编辑器、swash 光栅化 | "attrs" 样式不够丰富（不支持垂直对齐），每个缓冲区的行宽单一（不重写断行就无法逐行环绕），系统 `fontdb` 管理独立于本项目的需求 | 未采用 |
| 基于 rustybuzz 自研排版 | 完全可控 | bidi、UAX #14 断行、光标：需要数月 | 未采用 |

**每个段落**一个 `parley::Layout`：每个段落有自己的对齐、方向和缩进；发生变化时只重新塑形该段落（按内容和样式的哈希缓存）。Parley 负责水平放置字形（含对齐）；**nb-text 自行设定每一行的纵坐标**，从而一举实现：

- **分页**（页面无缝堆叠，与模型一致；超出文本区域的行移到下一页顶部）；
- **对齐纸张线**（基线落在网格上，字体过大时步进两格——"双倍行距"）；
- **环绕**：对每一行，把障碍物之间最宽的空闲区间传给 `BreakLines`（x、宽度）；若得到的行比预期高并与其他障碍物相交，则回退（`revert`）并重新截断；空间不足时，该行移到障碍物下方。

### 2. 编辑：直接在 CRDT 上，不引入中间模型

`TextEditor` 保存编辑状态（以可见秩表示的选择 + 锚定到字符标识符的稳定锚点，用于跟随远程编辑；目标列、输入样式、IME、菜单）并发出 `nb-model` 的操作（`insert_text`、`delete_text`、`set_char_style`、`set_paragraph_style`、`set_checkbox`、`ClearStyle`）。每条命令后重新读取快照（`RichText::paragraphs`）。影响：

- 单一模型，收敛性由 `nb-model` 保证；编辑器在远程操作（`sync_remote`）后重新对齐；
- 标记向右扩展：输入的文字继承前一个字符的样式；当期望样式不同时（段落开头、空选区上按 ⌘B、链接末尾），在同一撤销步骤中放置修正标记；
- **分组撤销**：间隔少于 **2 s** 的连续击键（或删除）组成一组（`UndoManager::begin_group/end_group`）；其他任何命令都会关闭当前组；Markdown 快捷键是独立的一步（撤销会恢复"#"）；
- "已勾选"状态只通过 `SetCheckbox`（仅针对单个段落的标记）传递，使新行不会继承它。

对 `nb-model` 的修正（仅新增）：`undo::retain_owned_by` 和 `Note::restorers` 集合。没有它时，"输入 a、删除、撤销、撤销"会留下"a"：撤销发出的复活改变了字符的缓冲区，使插入的逆操作不再认为自己是所有者。现在由该站点的撤销和重做发出的操作在字符层面视为该站点自身的操作。由属性测试发现。

### 3. 与渲染引擎无关的输出

`DisplayList`：字形串（字体 = 字节 + 索引、字号、可变轴坐标、颜色、合成粗体/斜体）与装饰（实心或圆角矩形、线段、波浪线、圆点、路径），按绘制顺序（背景、字形、线条）排列。`nb-render` 通过 `TextPainter` trait 接收它们；`glyph_outline` 给出字形轮廓，用于 lyon 细分（或图集）。CPU 光栅化器（tiny-skia + swash，含 COLR/sbix/CBDT 彩色 emoji）生成参考图像。

### 4. 语法高亮：syntect + two-face，纯 Rust 正则

syntect 搭配 `fancy-regex`（Oniguruma 为 C 实现，会让 wasm 复杂化）；two-face 的语法补足 syntect 的语法（TypeScript、Kotlin、Swift、Racket……）：参考实现中的 **26 种语言 + 纯文本**均已覆盖（有测试）。浅色主题在代码中定义（作用域 → 调色板）。结果按代码块缓存。tree-sitter-highlight 被排除：C 语法、wasm32-unknown-unknown 编译麻烦、需要引入 26 套语法。

### 5. 数学公式：Typst 引擎，Libertinus Math 字体

| 方案 | 结论 |
|---|---|
| **Typst（typst 0.15，采用）** | 纯 Rust，基于 OpenType MATH 表的 TeX 级排版质量（分数、根式、可伸缩定界符、矩阵、极限），由 typst.app 编译为 wasm。代价：约 150 个 crate、编译时间、二进制更大（`math` 功能可关闭） |
| ReX | 自 2019 年起不再维护，自有字体，矩阵不可靠 |
| 自研排版 | 需要数月才能接近 TeX |
| KaTeX/MathJax | JavaScript：除 Web 外无法使用 |

LaTeX → Typst：本项目编写的转换器（`math::latex_to_typst`），覆盖常用子集（分数、根式、上下标、大型运算符、矩阵、`cases`、`\left…\right`、重音符号、字母表 `\mathbb`……、`\text`、间距）。字体：Libertinus Math 7.051（OFL，带 MATH 表的上游版本；Google Fonts 版本没有该表）。输出：字形和路径写进同一个 `DisplayList`。**回退**（未启用 `math` 功能或编译失败时）：返回 `MathError`，界面以等宽字体显示 LaTeX 源码。

### 6. 字体

仅随附自由字体（`fonts/`，含许可证）：Inter 4.1（以"Inter"注册，默认 14 pt）、JetBrains Mono（代码，禁用连字）、Noto Sans Arabic 和 Hebrew（无系统支持时的 RTL）、Libertinus Math。专有桌面字体来自系统或度量兼容替代字体。系统回退（CJK、emoji）通过 fontique；呈 emoji 形式的字素（U+FE0F、ZWJ、旗帜）优先匹配彩色 emoji 字体。Web 上由外壳注册其回退字体。

## 性能

由 `examples/perf.rs` 生成的 50 页 Letter 笔记（560 个段落，含标题、列表、着色的 Rust 代码块、粗体），`--release`，Intel Core i9-9880H，**机器负载很高**（平均负载 25 到 35：同时运行其他智能体）——数量级如下：

| 指标 | 结果 |
|---|---|
| 笔记 | 158,571 个字符，560 个段落，2,169 行，**53 页** Letter |
| 内嵌字体库 | 0.2 ms |
| 完整字段快照（`RichText::paragraphs`） | 26 ms（高负载下 35 ms） |
| 冷排版（塑形所有段落） | **113 ms**（高负载下 140 到 170 ms） |
| 热排版（全部命中缓存） | 1.2 ms |
| 击键：操作 + 本地维护的快照 | 0.02 ms |
| 击键：整篇笔记重新排版 | p50 **0.95 ms**，p95 1.07 ms |
| **击键：合计** | p50 **0.97 ms**，p95 **1.09 ms** |

需要两项优化（首次测量：每次击键 67 ms）：

1. 本地输入或删除后不再重新读取快照：编辑器自行维护（`FieldSnapshot::apply_insert` / `apply_delete`）。继承的样式来自前一个字符，除非某个标记恰好在它之后结束（链接末尾、清除样式末尾）或处于段落开头：此时重新读取字段。属性测试在每条命令后验证快照与模型一致；
2. 每行的显示元素按每个已塑形段落计算一次并共享（`DisplayItem::Group`，按行位置偏移）：53 页笔记的显示列表重建耗时 0.2 ms。`nb-render` 可以按指针缓存每个分组的几何信息。

击键后的重新排版只重新塑形一个段落；其余是 2,169 行的垂直重排（0.7 ms）。打开笔记需支付冷排版成本（53 页为 113 ms）：未来可以先只塑形可见页面。

### wasm 模块大小

极简 `cdylib` 封装，`wasm32-unknown-unknown`，`--release`，`opt-level = "s"`，LTO：

| 功能 | `.wasm` | gzip -9 |
|---|---|---|
| 内嵌字体 + 高亮（不含 `math`） | 7.3 MB | 3.7 MB |
| 默认（含 `math`：Typst） | 33.2 MB | 12.1 MB |

仅内嵌字体就有 3.4 MB；Typst 增加约 26 MB（标准库、ICU 数据、两份 syntect 语法）。**在 Web 上，`math` 必须作为按需加载的第二个模块**（或由服务端渲染公式），字体也应单独提供而不内嵌。两种变体都能编译；在浏览器中运行 Typst 尚未在本机验证（没有 wasm 基准测试）。

### 运行时加载字体（2026 年 11 月 14 日补充）

Web 主模块因内嵌字体（原始 3.4 MB，gzip 约 1.9 MB）超出 7 MB 预算。决定：

- `embedded-fonts` 功能（默认，原生）；Web 版本关闭它（nb-text、nb-render、nb-pdf 和 nb-app 各自都有一个可向下传递的 `embedded-fonts` 功能）；
- 关闭后仅包含**最小回退集**：实例化的 Inter（wght 400、opsz 14）、ASCII、Latin-1、π 和少量符号，gzip 15.7 KB——与 Inter 字宽一致，因此真实字体到达时不会发生排版跳动；
- **全局字体注册表**（`nb_text::fonts`）：外壳注册**包**（`latin` 必需，随后是 `mono`、`extended`、`arabic`、`hebrew`、`math`），由 `hb-subset` 生成（`fonts/web/build.sh`），或按文种注册回退字体（CJK、emoji）。每个引擎（文本、标签、公式、导出）在下次使用时重新同步并清空缓存；
- **失效**：每次注册时 `fonts_generation()` 变化；`nb-app` 在 `CanvasView::sync` 中比较代数并重建文本图层、图和瓦片；
- **导出**：`fonts_ready()`（另有 `nb_pdf::export::fonts_ready()`）；`PdfService::export` 在缺少 `latin` 包时拒绝导出。

`latin` 包 gzip 后 244 KB（正体 + 斜体，保留 `wght` 轴，`opsz` 实例化为 14：−30%）；其余按需加载（`missing_packs`、`external_scripts`）。子集是由 OFL 字体派生的，未更改内部家族名：注册家族名（"Inter"、"Inter Extended"）由代码指定。

## 影响

- 所有平台以及纯文本视图、搜索、字数统计、导出共用一个文本引擎。
- `nb-render` 只需绘制字形和装饰的列表。
- `math` 功能会增加编译负担；它仍可拆分出去。

## 后续工作

1. 打开笔记时只排版可见页面（其余延迟塑形）；回车、粘贴和远程编辑也使用增量快照。
2. 在 iPad 上测量：基线对齐纸张线、项目符号与复选框尺寸、代码块边距、Shift+Enter 的确切行为以及环绕（单侧或双侧）。
3. 拼写检查器：NSSpellChecker / ISpellChecker / Hunspell / 浏览器实现。
4. 按图片轮廓环绕（不仅是矩形）；断词连字符。
5. `.ntb` 标记转换（`nb-ntb`）：段落属性映射。
