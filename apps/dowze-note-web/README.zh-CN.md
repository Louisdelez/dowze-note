# Dowze Note Web — 围绕 wasm 画布的 Rust DOM 外壳

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

Dowze Note 的 Web 和 PWA 应用，符合 `docs/adr/ADR-001-interface.md`（“B-Web”方案）：界面（笔记库、
编辑器、菜单、设置）是**用 Rust 和 Dioxus web 编写的无障碍 DOM**；页面是由 **nb-render** 绘制的
`<canvas>`（WebGPU，回退 WebGL2）；所有屏幕逻辑都来自 **nb-app**。没有 Slint，没有 SVG 墨迹。设计沿用
桌面应用（`apps/dowze-note-desktop`，截图来自 `spikes/s1-ui/captures/`）：暖色纸张、蓝绿色
`#1d8582`、Lucide 图标。

```text
apps/dowze-note-web/
  Cargo.toml              独立工作区（既不是根工作区，也不是 engine/）
  build.sh                cargo + wasm-bindgen（若已安装则加 wasm-opt）→ dist/
  crates/dowze-note-export     按需加载的 PDF 导出模块（pkg-export/：krilla 及其
                          字体位于主模块之外）
  crates/dowze-note-pdf-worker PDF Web Worker 模块（pkg-pdf/：仅 nb-pdf）：瓦片、待导入
                          页面的几何信息、模板预览
  crates/dowze-note-audio-worker 音频编码 Web Worker 模块（pkg-audio/：nb-audio 会话）
  crates/dowze-note-recognize-worker 识别 Web Worker 模块（pkg-recognize/：rten、
                          PP-OCRv5、可选的 Pix2Text MFR），按需加载
  crates/dowze-note-services   按需加载的服务模块（pkg-services/：日历
                          nb-calendar + chrono-tz 时区、Learn / 聊天 nb_app::learn）
  crates/dowze-note-views      Learn 视图和命令，以 JSON 与 pkg-services 交换
  patches/two-face        精简版 two-face：语法高亮语法在启动后加载
  src/
    lib.rs      启动：存储、控制器、键盘、拖放、Dioxus
    core.rs     标签页状态（LibraryController、EditorController、UiState、PDF）和操作
    persist.rs  IndexedDB（nb-store IdbStore）→ nb_app::store::Server（LocalServer）、延迟
                写入（take_changes）、持久存储、多标签页
    canvas.rs   nb-app 的 CanvasView，位于 <canvas id="ink"> 上：合并/预测的 PointerEvent（+ 滚转）、
                图像块（set_asset_source）、非阻塞缩略图（begin_thumbnail +
                Readback::try_take）、测量、重放
    pdfworker.rs PDF 背景：nb-render 提供者，其瓦片在 Web Worker 中渲染
                （web/pdf-worker.mjs）；在帧结束时取消过期请求
    text.rs     IME 桥（隐藏的 textarea）到 nb-app 文本会话（EditCommand::Text*）；
                文本、光标、选区由画布绘制（CanvasView.text）
    engines.rs  搜索（由 ops 维护的 nb-search 索引）和同步（nb-sync，
                浏览器 WebSocket），150 ms 时钟
    audio.rs    通过 AudioController 使用 nb-audio：WebAudio 播放、同步回放；音频栏
    capture.rs  主线程之外的采集：上下文和 worklet 在编辑器打开时
                准备，PCM 从 worklet 传到编码 Web Worker，录音每秒写入
                IndexedDB 并在启动时恢复
    account.rs  账户：通过电子邮件链接登录（PKCE）、设备、同步
    net.rs      服务共用的 HTTP 执行器（同步、日历、订阅）
    services.rs 加载 pkg-services、提供给模块的页面存储（postcard）
    transcribe.rs 服务器转录（§14）、转录面板和搜索
    live.rs     实时转录（§14.2，WebSocket）：每 3 s 一个 Ogg 块、字幕
    locale.rs   语言（浏览器或设置）以及运行时加载的 Fluent 目录
    fonts.rs    运行时加载的字体包（启动时加载 latin，其余按需加载）
    recognize.rs 识别（rten worker、行缓存、OCR、服务器 LaTeX）、函数图
    learn.rs    Learn / 聊天面板（pkg-services 视图、插入笔记）
    calendar.rs “即将到来”、日历、提醒卡片（pkg-services 视图）
    billing.rs  订阅：权益、门控、提示、Stripe Checkout 和门户
    pdfimport.rs 主模块中不依赖渲染引擎的 PDF 和模板导入
    present.rs  演示（Window Management API，否则 window.open；画布 captureStream）
    hooks.rs    测试钩子 window.dowzeNote.*（状态、学习、归档、同步）
    io.rs       导入（PDF、图像、.ntb、.note）、导出 PDF / PNG / JPEG（按需模块）、
                .ntb、Markdown / RTF / TXT、笔记库归档、打印、更新
    keys.rs     键盘快捷键
    ui/         Dioxus 组件：笔记库、编辑器（标签页、共享视图、专注模式）、
                工具箱、弹出框、页面、模态框、设置、笔记内搜索和
                链接（find.rs）、选择器、模板、贴纸（extras.rs）、学习（study.rs）
  web/          index.html、boot.mjs、sw.mjs、manifest.webmanifest、style.css、icons/、
                recognize-worker.mjs、billing/{success,cancel}/（Stripe Checkout 返回）
  captures/     验证截图
```

## 构建与运行

前置条件：带 `wasm32-unknown-unknown` 目标的稳定版 Rust、`wasm-bindgen-cli` **0.2.130**（与
`wasm-bindgen` crate 版本相同），以及可选的 `wasm-opt`（binaryen）。不需要任何 JavaScript 工具：
不用 esbuild，不用 npm（见 `docs/BUILD.md` 的 macOS 备注）。

```sh
cd apps/dowze-note-web
./build.sh                       # wasm-release 配置（LTO、opt-level s）→ dist/（+ pkg-export、
                                 # pkg-pdf、pkg-audio、syntaxes.bin）
PROFILE=dev ./build.sh           # 开发用快速构建
cd dist && python3 -m http.server 8093   # http://localhost:8093/
```

`CARGO_TARGET_DIR` 默认为 `apps/dowze-note-web/target`。构建会把版本（`date-empreinte du wasm`）写入
`index.html`、`boot.mjs` 和 `sw.mjs`，并写入 Service Worker 缓存的文件列表。

URL 参数：`?webgl` 强制回退到 WebGL2（`desynchronized` 上下文）。

## 已完成内容（按屏幕，`docs/specs/ecrans/`）

| 屏幕 | 状态 |
|---|---|
| 01 登录 / 引导 | 首次启动的欢迎屏幕，无需账户的本地模式；通过电子邮件链接登录（设置 › 账户）：带 PKCE 的 `POST /v1/auth/magic-link`，链接返回应用（`?code&state`），兑换代码，注册设备，启用同步，账户笔记添加到笔记库，退出登录 |
| 04 笔记库 | 侧边栏（全部、最近、收藏、未分类、最近删除），可折叠的文件夹 / 主题 / 分隔符树，按标题搜索并保留最近搜索（5 条），网格或列表，排序（创建时间、修改时间、名称），多选和选择栏，将笔记拖到文件夹或“未分类”上，拖动文件夹（之前 / 内部 / 之后），真实的笔记缩略图，空状态 |
| 05 笔记菜单 | 打开、重命名、创建副本、收藏、移动…、导出 PDF / .ntb、删除（移至回收站 + 提示条中的“撤销”）；右键单击或 ⋯ |
| 06 文件夹菜单 | 新建子文件夹（最多 6 层）、在此新建笔记、就地重命名、编辑（颜色、表情符号）、在此导入、删除（笔记 → 回收站） |
| 08 新建笔记 | 笔记、白板、可选择纸张的笔记（空白、横线、方格、点阵；Letter、A4、Legal、A5） |
| 10 编辑器 | 栏（返回、旁边显示笔记库、可编辑标题、分页 / 无页布局并带确认、页面、插入、搜索 ⌘F、共享视图、专注模式、演示、同步状态、选项）、nb-render 画布、页面导航器、缩放栏（10–500% 档位）、“页面之外”横幅、只读 |
| 39 多笔记 | 已打开笔记的标签页、⌘K 选择器（⏎ 打开、⌥⏎ 在右侧打开）、共享视图（单个 `<canvas>` 中的两个 nb-app 画布：右侧面板先离屏渲染再复制）、“交换”按钮、触摸激活面板；专注模式（隐藏栏、Escape）；在另一屏幕演示（Window Management API，否则 `window.open` 窗口）、通过 `captureStream` 复制画布 |
| 09 模板 | nb-app 模板目录（预览由 nb-pdf 渲染，纵向 / 横向）、新建模板页或新建笔记 |
| 11 工具箱 | nb-app 工具（钢笔、铅笔、荧光笔、橡皮擦、文本、选择、形状、插入、麦克风、手形、放大镜、胶带、直尺、激光、羽毛笔）、撤销/重做、字母快捷键和 ⌘1…⌘9、自定义（顺序、副本、隐藏、顶部 / 底部位置） |
| 12 钢笔 / 荧光笔 | 最近颜色（7）、紧凑调色板（16）和扩展调色板（14 × 5）、HEX、吸管（浏览器 EyeDropper API，否则在下一次按下时取画布像素）、粗细 14 档、样式（压感、固定、虚线、点线）、稳定化、样式面板（8） |
| 13 橡皮擦 | 整笔 / 局部擦除，12 种尺寸 |
| 14 选择 | 套索或矩形，移动；`EditCommand` 栏：剪切、复制、粘贴、创建副本、删除、组合 / 取消组合、层级（置顶、上移、下移、置底）、锁定（在页面上右键单击：解锁）、粗细、颜色、保存为贴纸；仅图像：裁剪（画布上的 8 个手柄，完成 / 重置 / 取消）、旋转、镜像、转换为墨迹（nb-app 矢量化） |
| 15 形状 | 8 种形状、填充；完美形状“画出后保持不动” |
| 16 文本 | nb-app 文本会话：区域、表格单元格、无页笔记正文；IME（组合输入）、剪贴板（HTML）、Markdown、“/”和“:”菜单；栏：粗体、斜体、下划线、删除线、列表、复选框、字号、颜色、链接（⌘K：地址 / 文本弹出框，⌘ + 单击打开）、表格操作；笔记内查找和替换（⌘F、大小写、全词、高亮匹配）；表格（插入菜单） |
| 17 贴纸 | 将选择内容保存为贴纸（缩略图离屏渲染），从插入菜单插入 |
| 19 选项 | 导出 PDF / .ntb / Markdown / RTF / TXT / 页面为 PNG 或 JPEG、打印、纸张、模板页、学习卡片、自定义、创建副本、删除、设置 |
| 24 / 25 / 28 Learn 与聊天 | Learn 面板（摘要、测验、记忆卡片、聊天标签页）：流式任务、单步撤销的插入、测验环节、通过同步到达的记忆卡片、针对笔记或整个笔记库的带线程聊天、需同意的工具、取消、重试；AI 使用徽章 |
| 27 转录 | 每个录音的“转录”按钮、服务器转录、带时间戳的片段（播放时高亮当前片段）、语言、复制、在转录中搜索 → 立即播放到该位置；转录已编入笔记库搜索索引 |
| 37 函数图 | 插入 → 函数图…（一个或两个函数、边界、网格、关键点、π）、“编辑函数图”、转换 → 函数图 |
| 转换（墨迹选择） | 文本（worker 中的 PP-OCRv5）、LaTeX 公式（服务器，或可选的本地 Pix2Text）、函数图；模型只下载一次（设置 › 手写与绘图）；扫描 PDF 页面和导入图像的 OCR |
| 43 / 52 订阅 | “订阅”卡片（套餐、到期日、用量条、优惠、代码、门户）、各限制入口的提示（笔记数量限制、聊天、Learn、服务器拒绝）、Stripe Checkout 及返回应用 |
| 49 / 50 日历 | 笔记库顶部的“即将到来”、逐日日历、来源（Google、Outlook、ICS）、手动事件、教学大纲导入、课程（导出 ICS）、“记笔记” / “录音” / “加入”、提醒卡片和系统通知 |
| 21 导出 | PDF 和页面图像（按需模块：nb-pdf / krilla、nb-text 文本）、`.ntb`（nb-ntb）、Markdown / RTF / TXT 文本（`EditCommand::ExportText`）；整个笔记库的归档（zip）和恢复（设置 › 账户）；通过 `Blob` 下载 |
| 23 页面 | 带真实缩略图的页面列表（`ThumbnailArea::Page`）、跳转、书签、旋转、在其后插入、创建副本、删除、重新排序（拖动或 Alt + 方向键）、纸张——全部通过 `EditCommand` |
| 26 音频 | 通过 `AudioController` 使用 nb-audio：录音（⌘R；麦克风 `getUserMedia` → AudioWorklet → Opus Ogg 编码 Web Worker，主线程中无处理）、暂停、停止、音量表；录音每秒写入 IndexedDB，若标签页被关闭则在启动时恢复；WebAudio 播放（空格、±10 秒、进度条、播放速度、列表：播放、重命名、导出 Ogg / WAV、删除）；同步回放：当前位置之后书写的墨迹会变淡或隐藏 |
| 28 搜索 | 由 ops 维护的 nb-search 索引，空闲时搜索；笔记库卡片上高亮的摘录（文本、手写、PDF…）；从搜索结果打开笔记时，⌘F 会带出该查询 |
| 33 学习 | 学习卡片面板：牌组、卡片（添加、暂停、删除）、复习环节（显示答案、4 个带到期时间的评分）、导入 TXT / CSV / Anki `.apkg`（免费套餐限制）、导出 CSV |
| 41 设置 | 账户（本地模式、存储、笔记库归档）、外观、编辑器、书写、笔记库、**同步**（服务器地址、令牌、状态、待处理 ops、对等端；默认禁用）、最近删除、关于 |
| 54 错误 | 错误模态框、书写不可用横幅并带“重试”、画布不可用（无 GPU）、标签页只读、离线、有可用更新 |

无障碍：ARIA 角色（`tree`、`toolbar`、`menu`、`dialog`、`radiogroup`、`switch`…）、所有图标按钮的标签、
键盘导航（工具箱、菜单和页面管理器中的方向键；Escape；焦点限制在模态框内并在关闭时归还）、画布以应用
程序角色宣告。

## 无障碍（WCAG 2.2 AA）

- **结构**：地标（`nav` 笔记库、`main` 列表或编辑器、`search`、`nav` 中的已打开笔记标签页）、顶部
  “跳到内容”链接、关联的对话框标题（`aria-labelledby`）、带方向键的工具栏（`roving_keys`）、
  `aria-pressed` / `aria-checked` / `aria-current` / `aria-selected` 状态、有效的列表和树（不再有
  嵌套的交互元素或孤立角色）。
- **窗口**（`a11y.rs`）：全部限制 Tab / ⇧Tab 并可用 Escape 关闭（设置、笔记库对话框、日历、提示、
  函数图、快捷键）；`a11y::track_layer` 记住窗口或菜单打开时获得焦点的元素，并在关闭时归还给它
  （否则回到画布或列表）。
- **播报**：`index.html` 中的 `#sr-polite` / `#sr-assertive` 区域；提示条和进行中的操作
  （`role=status`）、同步状态和错误、录音开始 / 暂停 / 结束、实时转录字幕（`role=log`）、转录和
  识别状态。
- **画布**：带摘要的 `role=application`（`aria-describedby`）；**笔记大纲**紧随其后位于 Tab 顺序中，
  当其元素均无焦点时隐藏，随后以面板显示：按阅读顺序（逐页、自上而下）的正文和块内文本，笔画数量
  以及（存在识别索引时）识别出的手写内容，可通过键盘选择的有名称对象（文本块、图像、形状、公式、
  表格、录音）（之后是选择栏）、对文本块“编辑”、在页面上“添加文本块”（指针之外的替代方式）。
  书写期间大纲最多每秒重新计算一次。
- **键盘**：处处可见的焦点环（2 px + 光晕，画布上 3 px）、与屏幕一致的 Tab 顺序、**键盘快捷键**
  窗口（`?`、`⌘/`、侧边栏的键盘按钮）；单字母快捷键（工具）仅在画布有焦点时响应（2.1.4）；
  IME 桥不在 Tab 顺序中；折叠的侧边栏（窄屏）从 Tab 顺序中移除。
- **对比度**：修订后的令牌（浅色主题蓝绿色 `#136966`，深色主题 `#4fc2ba`；次要文本、危险、
  `--border-strong` 用于字段 ≥ 3:1）；两种主题下所有文本 / 背景组合 ≥ 4.5:1（axe、
  `color-contrast`）。`prefers-contrast: more` 增强边框和次要文本；`forced-colors`（Windows
  高对比度）：图标使用 `CanvasText` / `ButtonText`，状态通过 `Highlight` 轮廓，边框可见；
  `prefers-reduced-motion` 关闭动画、过渡和滚动动画。
- **文本大小**：`html { font-size: 87.5% }`，尺寸使用 `rem`（跟随浏览器和系统字体大小）；控件使用
  `min-height`；窗口、笔记网格和设置导航以 `rem` 定尺寸；已在 200% 缩放（640 px CSS）和默认字体
  加倍的条件下验证，无水平滚动且无文本截断（`a11y-zoom.mjs`）。图标保持像素尺寸（跟随缩放，而非
  字体大小）。
- **未验证**：真实 VoiceOver（见 docs/BUILD.md）、NVDA / JAWS、读取未识别的手写内容（大纲仅给出
  笔画数量）、键盘绘制（2.1.1 例外：轨迹取决于路径）。

## 持久化与标签页

- **nb-store**：`IdbStore::open` 将 IndexedDB 数据库 `dowze-note` 加载到 `MemStore`；每次写入标记
  行，随后在**每批一个 IndexedDB 事务**中写入（ops 的预写日志，类似 `IdbStore::flush`）；标签页
  隐藏时也会写入。启动时请求 `navigator.storage.persist()`。
- **单一写入者**：Web Locks 锁 `dowze-note-writer`。第一个标签页写入；后续标签页为只读（横幅、
  禁编辑），并在写入者宣布写入时重新读取 IndexedDB（BroadcastChannel `dowze-note`）。“在此使用”：
  写入者写完剩余内容、释放锁并转为只读。未采用承载存储的 SharedWorker：`Store`（nb-store）和
  nb-app 的 trait 是同步的，SharedWorker 只能通过消息回复。

## PWA

`manifest.webmanifest`（可安装、192/512 图标 + 可遮罩、处理 .pdf/.ntb/.note 文件），`sw.mjs`：
按构建版本化的缓存、资源缓存优先、导航网络优先并回退到缓存、新版本等待直到点击“更新”
（`SKIP_WAITING` 消息、重新加载）。所有 URL 均为相对路径：站点可在子路径下运行（GitHub Pages）。

## 语言（nb-i18n，运行时目录）

外壳的所有字符串都是 nb-i18n `shell` 目录中的 `web-<module>-…` 键（`engine/crates/nb-i18n/locales/shell/{fr,en}.ftl`，
“Web 外壳”块），通过 `util::t(clé)` / `util::tf(clé, args)` 读取；技术名称保持硬编码（wgpu
标签、设备名称、基准测试和 `window.dowzeNote` 的消息）。nb-app 启用了 `i18n-runtime` 功能：wasm
中没有目录。`locale.rs`：`set_locale(langue)`，然后对 `needed_catalogs` 中的每个 `(langue, espace)`
请求 `i18n/<espace>/<langue>.ftl?v=<empreinte>`（哈希来自 `i18n/manifest.json`，由 `build.sh` 中的
`engine/crates/nb-i18n/tools/export-catalogs.sh` 写入）→ `add_catalog`；界面随后挂载（此前显示启动
屏幕）。语言：浏览器语言，或设置 外观 → 语言（`localStorage["dowzeNote.locale"]`，页面会重新加载）。
`<html lang dir>` 随之变化（阿拉伯语和希伯来语为 `rtl`）。Service Worker 预缓存 fr 和 en；页面向其
发送当前语言的文件（`CACHE_LOCALE`），它保留这些文件并在安装下一版本时沿用：以用户的语言离线启动。
其余 21 种语言的 `web-` 键在翻译完成前回退到英语。按需模块（`pkg-services`、`pkg-export`）也有
`i18n-runtime`：页面通过 `svc_add_catalog` 然后 `svc_set_locale` 把已加载的目录交给它们
（`loaded_catalogs` / `catalog_text`，无需二次下载），并在首次导出前调用 `add_catalog` /
`set_locale`。带计数的消息传入一个数字（`util::tn`、`Arg::from(n)`），其目录带有选择器
`{ $n -> [one] … *[other] … }`（“1 条笔记”、“2 条笔记”）。侧边栏的集合标题来自 `Collection::title()`
（nb-app）。基准测试：`bench/i18n.mjs`。

## 字体（不带 `embedded-fonts` 的 nb-text）

该模块只包含 nb-text 的最小回退字体（实例化的 Inter，ASCII + Latin-1，16 KB gzip，与 Inter 相同的
度量）。`fonts.rs`：`latin` 包（2 个文件，244 KB gzip，预缓存）在启动时加载且不延迟挂载；打开笔记时
以及此后只要其日志发生变化就每 2 秒检查一次，`missing_packs_for_note`（`mono`、`extended`、
`hebrew`、`arabic`、`math`）；每次 `register_pack` 之后都会请求一张图像（`CanvasView::sync` 重绘
文本、标签和瓦片）。文件由 `build.sh` 复制到 `dist/fonts/`（路径来自 `nb_app::fonts::manifest()`
清单），首次使用时由 Service Worker 缓存。**CJK 和表情符号：不随附任何字体**
（`external_scripts_for_note` 仅记录日志）；这些字符保持不可见。导出（`pkg-export`）保留
`embedded-fonts`：按需模块、包含字体、`fonts_ready()` 始终为真。基准测试使用
`dowzeNote.fontsState()`。

## 测试钩子（`window.dowzeNote`）

| 钩子 | 作用 |
|---|---|
| `dowzeNote.replay(n, stylet)` | 在与真实 `PointerEvent` 相同的队列中重放 `n` 个连笔单词（模拟 240 Hz 触控笔、预测采样） |
| `dowzeNote.stats()` / `dowzeNote.resetStats()` | 输入 → 呈现延迟、队列等待、每帧 CPU、帧间隔 |
| `dowzeNote.importBytes(nom, Uint8Array[, "note"])` | 无需文件选择器的导入 |
| `dowzeNote.exportTest("pdf" \| "ntb" \| "md" \| "rtf" \| "txt" \| "png" \| "jpeg")` | 不下载的导出（大小、时长） |
| `dowzeNote.textDebug()`, `dowzeNote.textInsert(t)`, `dowzeNote.textKey(k, ⌘)` | 文本状态和命令 |
| `dowzeNote.state()` | 编辑器状态（页面、选择、裁剪及手柄、标签页、共享视图、模式） |
| `dowzeNote.studyImport(nom, octets)` | 无需选择器的学习卡片导入 |
| `dowzeNote.libraryExport()` / `dowzeNote.libraryRestore(octets)` | 笔记库归档 |
| `dowzeNote.configureSync(url, jeton)` / `dowzeNote.syncState()` | 同步（收敛性基准测试） |
| `dowzeNote.audio("record" \| "stop" \| "play" \| "hide" \| "dim" \| "seek0")`, `dowzeNote.audioState()` | 音频 |
| `dowzeNote.openNote(id)`, `dowzeNote.setting(clé)`, `dowzeNote.armPick()` | 按标识符打开笔记、读取设置、不使用 EyeDropper API 的吸管 |
| `dowzeNote.wasmMemory()` | wasm 线性内存 |
| `dowzeNote.fontsState()` | 已注册的字体包、无字体的手写内容 |
| `dowzeNote.a11yOpen(nom)`, `dowzeNote.a11yHelp()` | 按名称打开窗口或面板（无障碍基准测试：`settings-<section>`、`rename`、`move`、`delete`、`empty-trash`、`customise`、`paper`、`error`、`switcher`、`templates`、`find`、`study`、`learn`、`calendar`、`graph`、`help`、`pages`、`open-first`、`theme-dark` / `theme-light`、`close`） |

基准测试（`bench/`，Node ≥ 22，无头 Chromium 以 `--remote-debugging-port=9333`、
`--enable-unsafe-webgpu` 启动，音频测试还使用 `--use-fake-device-for-media-stream
--use-fake-ui-for-media-stream --autoplay-policy=no-user-gesture-required`）：`bench.mjs`（达到
可交互的时间、200 页 PDF、延迟、离线、更新）、`lat.mjs` / `lat2.mjs`（延迟，也包括录音期间和共享
视图下）、`tti.mjs`、`p2.mjs`（第 2 阶段功能）、`p3.mjs`（开始录音、恢复中断的录音、创建文本区域
后的最初笔画、`.apkg`、吸管；配合 `ONLY_LOGIN=1 SLOG=<journal du serveur>`：通过电子邮件链接登录
以及在两个浏览器之间同步，第二个 Chromium 使用端口 9334）、`sync.mjs`、`i18n.mjs`（语言、离线）、
`a11y.mjs`（在所有屏幕上运行 axe-core，浅色和深色；键盘、焦点、无障碍树、笔记大纲；
`AXE=<axe.min.js>` 或 `npm install --prefix bench axe-core@4.10.3`）、`a11y-zoom.mjs`（200% 缩放、
系统字体 ×2、强制颜色、增强对比度、减少动态效果；文本截断、水平滚动、截图保存在 `SHOTS`）。数据：
`bench/gen/`（`mkpdf.py`、`mkapkg.py`）。

## 测量

参见 `docs/BUILD.md` 的“测量”一节（wasm 大小、达到可交互的时间、延迟、200 页 PDF 时的内存）。

## 对 nb-app 的依赖

外壳直接依赖 `nb-app`，启用 `canvas`、`pdf`、**`text`**（不含 Typst 数学的 nb-text）、
`transcribe`（wasm 上无引擎：视图、持久化、搜索）、`recognize`（核心：分割、行渲染、索引；引擎在
worker 中）、`plot`、`billing`、`learn`（插入笔记；服务运行在 `pkg-services` 中）和 **`audio`**
（外壳的 `audio` 功能，默认启用）功能。`pkg-services` 依赖 nb-app 的 `calendar` 和 `learn` 功能。所有
编辑都经过 `EditorController::apply_with(EditCommand, …)`；外壳只保留 DOM、平台输入和浏览器服务
（WebSocket、fetch、getUserMedia、WebAudio、窗口、Notification）。存储：`nb_app::store::Server` /
`Client`（wasm 上为 `LocalServer`）。语言：启动时调用 `nb_app::i18n::set_locale`（在外壳文本全部成为
“shell”目录的键之前默认为法语；`localStorage["dowzeNote.locale"] = "auto"` 跟随浏览器）；账户、登录、
下载中的 assets 和服务器端副本已经使用 `auth-*`、`account-*`、`editor-*`、`library-*` 键。

## 共享视图、演示

- 单个 `<canvas>`：左侧面板直接渲染到表面（带视口的 `Renderer::render_view`），右侧面板由自己的
  `CanvasView` 渲染到离屏纹理，再复制到表面（仅在共享视图中多一次绘制通道）。活动面板的 `Session` =
  `core.session`，另一个 = `core.other`；触摸另一面板会将其激活；“交换”也会交换两个画布。
- 演示：`window.getScreenDetails()`（“窗口管理”权限）选择 Dowze Note 所在屏幕之外的一块屏幕并把窗口
  放在那里；没有该 API 时使用普通的 `window.open` 窗口。窗口显示裁剪到所演示面板的
  `canvas.captureStream()`；按 Escape 或关闭窗口即停止。

## 同步

默认禁用（`dowzeNote.sync.url` 为空）。登录账户（电子邮件链接，见 `src/account.rs`）会自动启用它：
设备被注册（`POST /v1/devices`）并成为同步设备，访问令牌过期时会刷新。服务
（`nb_app::sync::SyncService`）仅在写入者标签页中运行；传输 `nb_sync::web::WebSocketTransport`；在
新标签页中打开的登录链接会使其成为写入者标签页。

- **笔记库**由 nb-app 同步：完整重读（`GET /v1/library`）和增量，本地私有空间重命名为服务器上的私有
  空间，“与我共享”空间（视图模型的 `shared` 集合，包含笔记时显示）。本地更改（创建、重命名、文件夹、
  回收站……）变为变更：每次时钟滴答（150 ms）时，如果界面发生变化，就将笔记库与之前的参照比较
  （`library_changed_locally`，类似 `AppCore` 围绕笔记库命令的做法），然后在每次应用服务器更改后重新
  采用该参照。
- **同步 HTTP 队列**（`SyncService::take_requests`：笔记库、日志追赶、可续传的分块 asset 上传、
  `Range` 下载）由共享执行器 `net::execute` 执行（日历和订阅也使用），响应通过 `http_response` 返回。
- **缺失的 assets**（`missing_assets`）：在页面上对应位置留占位符（图像、PDF 页面）和“附件下载中”
  徽标；到达时（`NoteEvent::AssetArrived`）重建背景和纹理。
- **创建副本**：若笔记为服务器所知，则在服务器端复制（`duplicate_on_server`），副本通过笔记库到达；
  否则本地复制。
- 会话站点：若已知则使用分配的副本，否则使用临时站点（`nb-sync`）。

设置 › 同步：手动填写地址和令牌（高级）、状态、待处理 ops、对等端。

## 服务器服务（转录、识别、Learn、日历、订阅）

| 功能 | 位置 | 说明 |
|---|---|---|
| 转录 | 主模块（`transcribe.rs`、`TranscribeController::without_engine`） | 服务器 §14：音频 asset（`/v1/assets/prepare` + `PUT`）、`POST /v1/transcriptions`、跟踪；`insert_transcript`（持久化、搜索）；音频面板：片段、高亮当前片段、搜索 → 立即播放到该位置（`SeekTo`） |
| 实时转录 | 主模块（`live.rs`） | §14.2 WebSocket `/v1/live-transcription`（门控 `LiveTranscription`）：录音栏的“实时”按钮（`localStorage["dowzeNote.live"]`）；`start` 消息（令牌、笔记、录音、`ogg-opus`、语言），随后每 3 秒一个二进制帧 `[index u32][début ms i64][en-têtes Ogg + pages depuis le dernier envoi]`，从当前录音中读取；`partial`（斜体）和 `final` 显示在栏上方的字幕中；停止时发送最后一块 + `finish`，`finished` 转录会关联到该录音（`attach_latest`） |
| 识别 | 页面 + **按需 worker**（`pkg-recognize`，rten + PP-OCRv5） | `latin` 识别器，或仅在手写语言为西里尔字母（俄语、乌克兰语……；设置或 `dowzeNote.recognizeLanguage`）时加载 `eslav`；手写 → 文本（行在页面中渲染，在 worker 中读取，缓存后由 nb-app 一步撤销地转换）、空闲时搜索手写内容、无文本 PDF 页面和图像的 OCR → 搜索；模型（≈ 21 MB）存放在 Cache API |
| LaTeX | 服务器 `POST /v1/handwriting/recognize`（`mode: "math"`，§15）；可选的本地 Pix2Text MFR（≈ 120 MB），位于同一 worker 中 | |
| 函数图 | 主模块（`nb-plot`，画布渲染） | 插入 → 函数图…、“编辑函数图”（选择）、转换 → 函数图 |
| Learn 与聊天 | **按需模块** `pkg-services` | 摘要 / 要点 / 行动项 / “补全我的笔记”（在页面上以一步撤销插入）、测验、记忆卡片、带需同意工具的 SSE 流式聊天 |
| 日历 | **按需模块** `pkg-services`（nb-calendar、chrono-tz 时区） | “即将到来”、逐日、通过 OAuth 重定向的 Google / Outlook（`return_to` = `<app>?calendar=connected`）、ICS、手动事件、教学大纲、提醒卡片 + 系统通知；页面的笔记库通过同步代理存储提供给模块（`services.rs`） |
| 订阅 | 主模块（`billing.rs`） | 权益、门控（创建笔记、聊天、Learn）、提示、Stripe Checkout、返回 `<app>/billing/success`、门户 |

**Stripe 返回**：服务器重定向到 `DOWZE_NOTE_BILLING_RETURN_URL` + `/success?session_id=…`（或
`/cancel`）；设置 `DOWZE_NOTE_BILLING_RETURN_URL=https://<app>/billing`。`dist/` 的静态页面
`billing/success/`、`billing/cancel/` 和 `billing/` 会以 `?billing=success|cancel|portal` 重定向回
应用（托管方无需重写规则）。**日历 OAuth 返回**：将应用来源加入
`DOWZE_NOTE_OAUTH_REDIRECT_PREFIXES`。

**识别模型**：`MODELS=<engine/models> ./build.sh` 会将其复制到 `dist/models/`（不在 Service Worker
预缓存中）；否则将设置 `dowzeNote.web.models.url` 指向 CDN。worker 读取一次后保留在 Cache API 中
（`models-dowze-note-v1`，名称不在 Service Worker 清理的 `dowze-note-` 前缀内）。

基准测试：`bench/p4.mjs`（全部内容，包括实时转录、西里尔字母 OCR 和字体，针对本地服务器和
`bench/mock/providers.py`：模拟的 Stripe 和 Google 日历）、`bench/sync4.mjs`（两个浏览器：图像、
PDF 页面、录音）。
合成手写：`bench/gen/inkgen`（系统手写字体，nb-recognize `synth`）。

## Web Worker 中的 PDF 背景

`CanvasView.pdf` 保持为空：外壳设置自己的提供者（`src/pdfworker.rs`）。

- 模块 worker（`web/pdf-worker.mjs` + `pkg-pdf/`，仅 nb-pdf/hayro）渲染 512 px 的瓦片；每个 PDF 的
  字节**只**传输给它一次（ArrayBuffer），像素以传输的缓冲区返回（直通 RGBA）。
- nb-render 先请求 0.25 px/pt 的预览，再请求屏幕级别的瓦片；缺失的请求会发送给 worker（优先级：先
  预览，再最新的）且响应在到达前为 `Pending`；区域合成后设为 `Ready`。
- 在帧结束时，不再需要的请求（快速滚动时离开的页面）会从 worker 队列中移除（`retain`），每次渲染
  一个瓦片，使取消能在两个瓦片之间生效。
- **worker 内**有 48 MB 缓存（nb-pdf 的 `TileCache`）；页面侧仅保留已接收、等待合成的瓦片（最多
  16 MB）。worker 及其 wasm 由 Service Worker 预缓存。

## wasm 大小

分析：在保留函数名的构建上使用 `twiggy`。自第 1 阶段以来增长的部分以及移出主模块的部分：

- **PDF 渲染引擎**（hayro / vello_cpu / fearless_simd、JBIG2 和 JPEG 2000 解码器，≈ 3 MB 原始大小）：
  它此前由 `PdfService::new()`（导入、模板）以及旧 iOS 笔记的解码器链接进来。PDF 导入和模板现在
  通过 PDF Web Worker 处理，它读取页面几何信息（`page_infos`）并渲染预览；主线程像 nb-app 一样，
  用“仅几何”文档调用相同的 nb-pdf 函数（`src/pdfimport.rs`）。`.note` 导入（原型解码器）位于按需
  模块中。
- **语法高亮语法**（two-face，已压缩 0.96 MB）：`patches/two-face` 仅为该应用替换该 crate；
  `syntaxes.bin` 在启动后加载（由 Service Worker 预缓存），实际上会在任何代码排版之前交给
  two-face（在语法到达之前排版的代码块会保持无色，直到重新加载）。
- **采集的 Opus 编码器**：位于音频 Web Worker（`pkg-audio`，0.2 MB gzip）。
- **nb-text 字体**（3.4 MB 原始大小，≈ 1.9 MB gzip）：运行时加载（见“字体”）；仅保留 16 KB gzip
  的回退字体。
- 留在主模块中的：wgpu + naga（WebGPU 和 WebGL2 回退）、文本排版（parley、skrifa、harfrust）、
  symphonia（音频播放，由 nb-audio 服务构建）、serde_json、Dioxus。学习导入、模板、贴纸、
  图像 → 墨迹和表格是经由 nb-app 的 `EditorController::apply_with` 分发器到达的小段代码：移出它们
  将意味着不再经过该分发器；要达到 7 MB gzip 以下并不需要这样做。
- **导出模块**（`pkg-export/`，按需加载）：PDF、页面图像、`.note` 导入。
- **第 3 阶段**（服务）：日历（nb-calendar + **chrono-tz 时区数据 ≈ 0.9 MB 原始大小**）和 Learn /
  聊天（`LearnService`，其 SSE 传输）位于 `pkg-services/`（1.1 MB gzip，空闲或首次使用时加载）：
  主模块减少 0.5 MB gzip。识别引擎（rten、PP-OCRv5、Pix2Text）位于 `pkg-recognize/`（0.65 MB gzip，
  worker）。留在主模块中的：转录（视图、持久化、搜索）、识别核心（分割、行渲染、索引）、函数图
  （`nb-plot`，由画布渲染）、订阅（同步门控）以及面板组件。
- **nb-i18n 目录**（23 种语言 × 核心 + 外壳，每个模块 ≈ 0.41 MB gzip）：在主模块和按需模块中运行时
  加载（`i18n-runtime`，见“语言”）：服务 1.14 → **0.70 MB gzip**，导出 5.89 → **5.46 MB gzip**。
- 结果（2026 年 11 月 14 日，不含 `wasm-opt`）：**15.7 MB 原始大小 · 5.42 MB gzip -9 · 4.27 MB
  brotli**（运行时目录和字体之前：7.55 MB gzip）。

## 已知限制

- 音频：录音过程中不提供切换麦克风；中断的录音最多丢失最后一秒。实时转录：WebSocket 断开后不恢复
  会话（字幕显示已停止；事后转录仍然可行）。
- 识别：`latin` 和 `eslav`（西里尔字母）识别器；不提供其他字母表；LaTeX 转换经由服务器，其演示引擎
  不返回任何内容（`NullRecognizer`）；可选的本地 Pix2Text（≈ 120 MB）。
- 日历：提醒卡片遵循 nb-calendar 的调度器；系统通知仅在页面打开时显示（没有推送通知
  Service Worker）。
- 语言：`web-` 键仅有法语和英语（其他地方回退到英语）；nb-app 视图模型中的少量文本仍为法语
  （重命名时的“Note sans titre”、后缀“(copie)”）。
- 演示：从画布复制的图像（滞后一帧、面板分辨率），不在外接屏幕的分辨率下进行二次渲染。
- 不随附 CJK 和表情符号字体（既未嵌入也未加载）：字符不可见。
- LaTeX 数学：`nb-text` 不含 `math` 功能（Typst 会增加 ≈ 26 MB wasm）。
- 0.25 px/pt 的预览不使用页面缩略图：缩略图包含墨迹，会在内容下方被绘制两次。
- PDF 导入（打开、大纲、按范围拆分）：仍在主线程上进行。
- 这台机器未安装 `wasm-opt`（CI 上已安装）。
