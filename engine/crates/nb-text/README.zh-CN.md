# nb-text — Dowze Note 的富文本：排版与编辑

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

`nb-text` 负责笔记中输入文字的排版与编辑：笔记正文（分页或不分页）、文本框、
表格单元格、LaTeX 公式以及“纯文本”视图。它对应计划中的 `nb-text` 一行
（`docs/PLAN_PRODUCTION.md` §3.1）以及第 1 阶段的“完整文本
层”（§4，困难功能第 13 项）。决策：`docs/adr/ADR-005-texte.md`。

文本**存于 `nb-model`**（字符 RGA、锚定到字符的样式标记、
在上一行换行处读取的段落样式、复选框、表格与单元格）。本 crate 不
复制该模型：它读取其快照，并借助 `Note` 的编辑辅助方法发出 op。

```text
src/
  style.rs      默认值（Inter 14、#171a20、链接 #4278ff）、预设样式、
                字号 8…72 与边界 4–144、Desktop 字体、文本框 240×120（3,10,5,5）、主题
  fonts.rs      内嵌字体（OFL）+ 系统字体（fontique）、字体族栈、回退
  snapshot.rs   字段快照：带样式的段落、序号 ↔ UTF-8 字节
  layout.rs     parley 排版：样式、列表与编号、复选框、引用、代码
                块、bidi、纸张横线、环绕、分页、按段落缓存
  display.rs    与渲染引擎无关的输出（已定位字形、装饰）、
                TextPainter trait（nb-render 的接入点）、字形轮廓
  geometry.rs   触摸 → 位置、光标、选区矩形、箭头（bidi、列）
  editor.rs     TextEditor：选区、输入、IME、分组撤销（2 s）、Markdown
                快捷方式、“/”和“:”菜单、格式、链接、键盘、粘贴
  highlight.rs  语法高亮（27 个条目：26 种语言 + 纯文本）
  clipboard.rs  富文本片段（Dowze Note JSON）、纯文本、HTML、Markdown
  html.rs       HTML 导出、宽容的 HTML 导入（浏览器、Word、Google Docs）
  markdown.rs   Markdown 导入（pulldown-cmark）与导出
  slash.rs      “/”菜单（9 个命令，模糊筛选）与“:”（表情符号）
  find.rs       搜索（大小写、重音符号、整词）与替换
  spell.rs      平台拼写检查器接入点、按段落缓存
  table.rs      表格：读取、单元格排版、轴线、尺寸、表头
  math.rs       LaTeX → Typst 数学语法 → 字形与轮廓（Libertinus Math）
  textbox.rs    文本框：固定大小、自动高度、宽度随文本调整
  textonly.rs   纯文本视图、阅读顺序、字数、适用性
  raster.rs     参考 CPU 渲染（tiny-skia + swash），用于测试图像
fonts/          Inter、JetBrains Mono、Noto Sans Arabic/Hebrew、Libertinus Math + OFL 许可
golden/         参考图像（肉眼检查）
```

## 用法

```rust
use nb_model::op::BODY_TEXT;
use nb_model::prelude::*;
use nb_text::{layout::Flow, style::LETTER, TextEditor, TextEngine};

let mut note = Note::new(NoteHeader::default(), SiteId(1));
note.append_page();
let mut engine = TextEngine::default();          // 内嵌字体 + 系统字体
let mut ed = TextEditor::new(&note, BODY_TEXT);
ed.insert_text(&mut note, "# ", 0);              // Markdown 快捷方式 → 标题 1
ed.insert_text(&mut note, "Chapitre 1", 50);
let flow = Flow::paged(LETTER, 36.0);            // 612 × 792，边距 36
let layout = engine.layout(ed.snapshot(), &flow, &ed.overlay());
let caret = layout.caret_rect(ed.selection.caret_pos(), 1.5);
// nb-render：layout.display.paint(&mut mon_peintre)；测试：raster::render_png(...)
```

外壳的循环：事件 → `TextEditor`（键盘 `handle_key`、指针
`pointer_down/drag/up`、IME `set_preedit/commit_preedit`、剪贴板 `copy/paste`）→
`engine.layout(snapshot, flow, overlay)` → `display` + 光标几何。远程 op
之后会调用 `sync_remote`（选区跟随字符）。时间戳（`now`，单位
ms）由宿主提供：该 crate 既无时钟也无线程。

## 覆盖范围

| 领域 | 细节 |
|---|---|
| 字符样式 | 粗体、斜体、下划线、删除线、高亮、颜色、字体、字号、上标、下标（字号 × 0.7）、行内代码（等宽 + 背景）、链接（`#4278ff` 带下划线） |
| 段落 | 对齐（自然、左、中、右）、行距、缩进（8 级，24 pt）、方向（自然、LTR、RTL） |
| 列表 | 项目符号（按层级使用 ●、○、■）、编号（按层级使用 1.、a.、i.；未编号的段落或同层级的另一个列表会将计数器清零）、复选框（勾选：蓝底白色对勾，文本变淡）；RTL 下标记在右侧 |
| 块 | 引用（竖线）、代码块（圆角背景、等宽、无连字、语法高亮，以及供语言选择器和“复制”按钮使用的信息） |
| 文字系统 | 完整 bidi（parley）、内嵌阿拉伯语和希伯来语、通过系统字体支持 CJK 与彩色表情符号、光标与删除尊重字素 |
| 流 | 宽度、分页（页面无间隙堆叠、边距）、不分页、纸张横线（基线落在网格上，字体过大时跨两格）、围绕矩形的环绕（最宽段或从下方穿过） |
| 文本框 | 默认 240 × 120，边距（3、10、5、5），自动高度，宽度随文本调整，固定大小下溢出 |
| 编辑 | 光标与选区（字符、词、行、段落；Shift；目标列）、触摸手柄、IME、按 2 s 分组的撤销、Markdown（`#`、`##`、`###`、`-`、`*`、`1.`、`[]`、`[x]`、`>`、```` ``` ````、```` ```langage ```` + 回车）、列表中的回车/退格、引用中的 Shift+回车、Tab/Shift+Tab、“/”菜单、“:”菜单、快捷键 ⌘B/I/U、⌘⇧X、⌘.、⌘,、⌘K、⌘⇧C、⌘E、⌘A/Z/⇧Z/C/X/V/⇧V/F |
| 剪贴板 | Dowze Note 富文本格式（`application/x-dowze-note-rich-text+json`）、HTML、Markdown、纯文本；“粘贴并适配样式” |
| 搜索 | 在字段内或整篇笔记中查找、大小写/重音/整词、下一个/上一个、全部替换（一步撤销） |
| 表格 | 行、列、宽度、高度（随内容增大）、表头、插入/删除行列、可编辑单元格、触摸、调整大小的边框 |
| 数学 | LaTeX → Typst（分数、根式、上下标、求和、积分、矩阵、分段、`\left…\right`、重音符号、字母表、`\text`） |
| 纯文本 | 按阅读顺序排列的节（正文，然后自上而下的块）、640 pt 栏宽、字数、适用性 |

## 字体

| 文件 | 作用 | 许可 |
|---|---|---|
| `InterVariable.ttf`, `InterVariable-Italic.ttf` (4.1) | 默认文本（以“Inter”注册） | SIL OFL 1.1 (`Inter-OFL.txt`) |
| `JetBrainsMono.ttf`, `JetBrainsMono-Italic.ttf` (2.304) | 代码 | SIL OFL 1.1 |
| `NotoSansArabic.ttf`, `NotoSansHebrew.ttf` | 无系统字体时的从右到左（Web、测试） | SIL OFL 1.1 |
| `LibertinusMath-Regular.otf` (7.051) | 公式（OpenType MATH 表） | SIL OFL 1.1 |
| `web/*.ttf` | 上述字体的 HarfBuzz 子集（Web 包、最小回退） | SIL OFL 1.1（Inter 和 JetBrains Mono 未声明保留字体名：允许以相同名称使用子集） |

其余十种 Desktop 字体（Arial、Times New Roman、Courier New、Verdana、Tahoma、Trebuchet
MS、Georgia、Comic Sans MS、Helvetica、Calibri）是专有字体：系统有则取自系统，
否则使用已安装的度量兼容替代字体（Liberation、Arimo、Tinos、
Cousine、Carlito），再否则使用 Inter。在 Web 上，外壳按需提供 CJK 与
表情符号回退字体，并用 `FontSystem::register_font` /
`add_script_fallback` 注册它们。

## 运行时加载的字体（Web）

在没有 `embedded-fonts` 功能（默认：启用）的情况下，二进制文件只包含
回退字体 `fonts/web/DowzeNoteFallback.ttf`（Inter 以 wght 400 实例化，ASCII + Latin-1 + π 及
少量符号，**gzip 后 15.7 KB**）。外壳加载各包并注册它们；
注册对整个模块全局生效，因此所有引擎都能看到（文本、图的标签、PDF 导出）：

```rust
use nb_text::fonts::{self, FontPack};
fonts::register_pack_font(FontPack::Latin, bytes);          // 每个包文件一次
fonts::register_fallback_font(cjk_bytes, &["Hani", "Hira", "Kana"]);
fonts::fonts_generation();   // 每次注册都会变化 → 需要重绘
fonts::fonts_ready();        // latin 包已存在（PDF 导出前）
fonts::missing_packs(text, has_code); fonts::external_scripts(text);
fonts::web_pack_manifest();  // JSON：包、文件、书写系统
```

每个 `TextEngine` 在 `layout` 开始时重新同步，并在有字体到达时
清空缓存；`LabelShaper` 和 `MathRenderer` 也是如此。由于回退字体与 Inter 具有
相同的字宽，`latin` 包到达时拉丁文本不会重新排版。

包（`fonts/web/`，由 `fonts/web/build.sh` 使用 `hb-subset` 重新生成）：

| 包 | 文件 | 原始 | gzip -9 | brotli 11 |
|---|---|---|---|---|
| 回退（内置） | `DowzeNoteFallback.ttf` | 32 KB | 16 KB | 14 KB |
| `latin`（必需） | `Inter-Latin.ttf` + `-Italic`（基本拉丁、Latin-1、扩展 A/B、标点、`opsz` 已实例化） | 516 KB | 244 KB | 209 KB |
| `mono` | `JetBrainsMono-Latin.ttf` + `-Italic` | 293 KB | 145 KB | 130 KB |
| `extended` | `Inter-Extended.ttf` + `-Italic`（希腊语、西里尔、越南语、符号） | 927 KB | 494 KB | 410 KB |
| `hebrew` | `NotoSansHebrew.ttf` | 113 KB | 71 KB | 62 KB |
| `arabic` | `NotoSansArabic.ttf` | 845 KB | 454 KB | 370 KB |
| `math` | `LibertinusMath-Regular.otf` | 589 KB | 452 KB | 383 KB |

首次显示拉丁笔记：内置回退（16 KB）+ `latin`（gzip 后 244 KB），而不是
内嵌的 gzip 1.9 MB。CJK 与表情符号不随包提供（体积原因）：外壳提供其
字体（例如按书写系统选择 Noto Sans CJK、Noto Color Emoji），并用
`register_fallback_font` 注册。

## 测试

```text
CARGO_TARGET_DIR=target-text cargo test -p nb-text                     # 单元测试 + 集成测试
UPDATE_GOLDEN=1 CARGO_TARGET_DIR=target-text cargo test -p nb-text --test golden --test blocks
CARGO_TARGET_DIR=target-text cargo clippy -p nb-text --all-targets -- -D warnings
CARGO_TARGET_DIR=target-text cargo build -p nb-text --target wasm32-unknown-unknown
CARGO_TARGET_DIR=target-text cargo run --release -p nb-text --example perf
```

| 文件 | 内容 |
|---|---|
| `src/*`（单元测试） | 样式与边界、字体、快照、编号、高亮（存在 27 个语法）、HTML 与 Markdown（往返）、菜单、搜索、拼写检查器、LaTeX 转换 |
| `tests/golden.rs` | 样式、列表/引用/代码、bidi、纸张横线 + 环绕、IME + 拼写错误 |
| `tests/blocks.rs` | 表格、公式、文本框、纯文本视图、分页、缓存；CJK + 表情符号（macOS） |
| `tests/editor.rs` | 分组撤销、空选区上的 ⌘B、Markdown、列表、菜单、剪贴板、IME、字素、链接、搜索、几何（触摸 ↔ 光标往返、上/下）、复选框、远程编辑、RTL、拼写检查器 |
| `examples/perf.rs` | 测量（53 页笔记、输入） |
| `tests/props.rs` | proptest：256 组、每组 1 到 80 条命令（输入、回车、删除、移动、选区、样式、列表、粘贴、IME、按键、点击、撤销/重做）；每一步之后，快照 = 模型、选区有效、排版覆盖整个字段、光标有限；最后全部撤销直到字段为空 |

参考图像（`golden/`，比例 2）：`styles`、`lists_quotes_code`、`bidi`、
`paper_lines_wrap`、`preedit_spelling`、`table`、`math`、`text_only`（比较精度为像素的 0.2%，
每通道容差 24）；`system_cjk_emoji` 每次在 macOS 上运行时都会被重写
（系统字体），用于检查。

## 实测数据

`examples/perf.rs`，`--release`，Intel Core i9-9880H，与其他 agent 共享的机器
（数量级；详情见 `docs/adr/ADR-005-texte.md`）：

| 测量项 | 结果 |
|---|---|
| 测试笔记 | 158,571 个字符、560 个段落（标题、列表、高亮 Rust 代码、粗体）、2,169 行、53 页 Letter |
| 冷排版 | 113 ms |
| 热排版 | 1.2 ms |
| 在笔记中间输入（op + 快照 + 完整重新排版） | p50 0.97 ms，p95 1.09 ms |
| 字段完整快照（仅在回车、粘贴、远程 op 后重新读取） | 26 ms |

## 对 `nb-model` 的改动

`undo::retain_owned_by`（新函数，`retain_owned` 不变）以及私有的
`Note::restorers` 集合：某个站点在撤销和重做时发出的 op 在
字符墓碑的意义上算作它自己的 op。修复了“输入 a、删除、撤销、撤销”后“a”残留的问题
（由 `tests/props.rs` 发现）。

## 已知局限

- 环绕：每行只有一个段（最宽的那个），居中对象两侧不能同时有
  文本。仅支持矩形（不支持抠图轮廓）。
- 纸张横线：基线位于横线上方 `baseline_offset` 处；iPad
  上的数值待测量。
- 空段落：仅当它持有光标时，其高度才跟随输入样式。
- 搜索：不支持跨两个段落的匹配；重音回退仅限于常见拉丁字母。
- 数学：`cases` 和 `aligned` 中的 `&` 对齐仍是近似的；未知 LaTeX
  命令按文本渲染（由 `latex_to_typst` 返回警告）。
- Web 上没有系统字体：外壳必须提供 CJK 和表情符号。
- wasm 体积（release，LTO）：不含 `math` 时 7.3 MB（gzip 后 3.7 MB），带 Typst 时 33 MB（gzip 后 12 MB）：
  在 Web 上把数学加载到第二个模块。wasm 执行未测试
  （仅编译）。
- 无断词；无两端对齐（参考实现中也没有）。
