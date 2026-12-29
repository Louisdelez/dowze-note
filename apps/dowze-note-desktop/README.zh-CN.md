# Dowze Note 桌面版（macOS、Windows、Linux）

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

**Slint 1.18** 外壳（**wgpu 上的 Skia** 引擎），位于 `engine/crates/nb-app` 之上，按照
`docs/adr/ADR-001-interface.md`。画布是 `nb-render`（瓦片、实时图层、
叠加层、布局、缩略图），绘制在与 Slint 共享的 wgpu 纹理中
（`slint::Image::try_from(wgpu::Texture)`）。原创“Dowze Note”设计（暖色纸张中性色、
青绿色强调色），Lucide 图标（ISC，`assets/icons/LICENSE-lucide.txt`）。

独立的 cargo 工作区；通过路径依赖引擎 crate。

## 运行

```sh
cd ~/Desktop/Notability-Rust/apps/dowze-note-desktop
export CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-app
cargo run --release                         # SQLite 数据库：~/Library/Application Support/Dowze Note/dowze-note.sqlite
cargo run --release -- --memory --demo      # 内存中的演示笔记库
cargo run --release -- --db /tmp/essai.sqlite
cargo run --release -- --shots /tmp/captures   # 脚本化的界面走查，PNG 截图
cargo run --release -- --exit-after-first-frame
DOWZE_NOTE_RENDERER=femtovg-wgpu cargo run       # 另一个 Slint 引擎（对比用）
DOWZE_NOTE_AUDIO_SYNTHETIC=1 cargo run          # 无麦克风音频（合成语音，手动播放器）
```

首次启动：`skia-bindings` 下载预编译的 Skia 二进制文件。

### pdfium

原生 PDF 渲染使用 pdfium（动态库）；没有它时，`nb-pdf` 回退到
hayro（100% Rust）。按以下顺序查找：

1. 环境变量 `PDFIUM_DYNAMIC_LIB_PATH`（文件或文件夹）；
2. `DowzeNote.app/Contents/Frameworks/libpdfium.dylib`（macOS 应用包：将库复制到
   `Contents/Frameworks` 并用应用签名）；Windows 下位于 `dowze-note.exe` 旁边
   （`pdfium.dll`）；Linux 下位于可执行文件旁边的 `lib/libpdfium.so`；
3. 开发环境：`engine/crates/nb-pdf/vendor/pdfium/mac-x64/lib`（若存在，
   `main.rs` 会自动设置）。

其他平台通过 `engine/crates/nb-pdf/scripts/fetch-pdfium.sh` 获取 pdfium
（CI 任务 `dowze-note-desktop`）。

## P0 界面

| 界面（规范） | 已实现 | 差异 |
|---|---|---|
| 04 笔记库 | 侧边栏（集合、分隔符、主题、嵌套文件夹、计数、展开状态持久化、新建文件夹立即进入重命名、双击 = 重命名）、网格 / 列表、排序（名称、修改时间、创建时间、顺序）、搜索（先文件夹后笔记、5 条最近搜索）、收藏、最近（10）、未分类、最近删除（剩余天数、恢复、彻底清除、清空）、将笔记（或所选内容）拖到文件夹上、将文件夹拖到另一个文件夹之前 / 之中 / 之后、多选（复制、收藏、移动、导出、删除、全选）、“新建”（右键：笔记、白板、从模板新建笔记、导入）、**悬停菜单**（400 ms 后出现“⋯”按钮；右键仍可用）、拖放到窗口上的**文件**会被导入（PDF、`.ntb`；图片组成一条笔记，每张图片一页） | 不支持共享笔记库（阶段 3）；没有聊天标签页 |
| 05 笔记菜单 | 打开、新建窗口、重命名、复制、收藏、移动到…、导出（PDF、.ntb）、删除 / 永久删除 | 没有封面或版本历史（阶段 2–3） |
| 06 文件夹菜单 | 重命名、编辑（14 × 5 调色板或 emoji，二者互相替换）、插入文件夹 / 主题（≤ 6 层）、带递归计数的删除 | 没有锁定（iCloud），不能对文件夹排序 |
| 08 新建笔记 | ⌘N、按钮、白板；来自设置的纸张和默认格式；可选的带日期标题 | 空笔记底部没有纸张栏 |
| 10 编辑器 | 返回、可编辑标题（200 字符）、撤销 / 重做、页面管理器、两条笔记的共享视图、⋯ 选项、渲染统计、页面导航器（2.5 秒）、缩放栏（档位、菜单、⌘+ ⌘− ⌘0、⌘ + 滚轮）、滚动（滚轮、方向键 50 px、Page↑/↓）、分页 / 无页 / 白板布局及确认和 toast、“超出页面”横幅、画布上下文菜单（粘贴、撤销、重做、缩放、全选、删除页面） | 在笔记内搜索、打印、专注模式、计时器：未实现 |
| 11 工具箱 | 可移动（手柄）并可停靠在顶部 / 底部 / 左侧 / 右侧、iPad 规范中的工具、常用样式托盘、自定义（拖动重新排序、复制、隐藏 / 重新显示、确定 / 取消）、快捷键 ⌘1…⌘9 和字母、直尺 / 放大镜切换、工具栏放不下时的**“其他工具”箭头**（窄窗口、侧边停靠），专注模式下隐藏 | — |
| 12 钢笔 / 荧光笔弹出面板 | 样式（压感、固定、虚线、点线）、7 种最近颜色、16 色紧凑调色板、14 × 5 网格、HEX、14 档粗细、稳定化（4 级）、预览、“添加到托盘”；规则“仅当笔处于激活状态时使用钢笔，否则使用荧光笔”；**色轮**（色相 / 饱和度 + 亮度，Dowze Note 自绘）和**吸管**（在页面中点击：在 GPU 上读回像素） | — |
| 13 橡皮擦 | 整条笔画（浅色预览）或精确部分擦除，12 种尺寸 | 没有“橡皮擦：自动返回” |
| 14 选择 | 自由套索或矩形套索（墨迹、形状、图片、文本、图表）、移动（一步）、操作栏：剪切、复制、副本、删除、分组 / 取消分组、置于顶层 / 置于底层、锁定（在页面上右键：解锁）、重新着色；**转换**：转为文本、转为 LaTeX（按需下载 Pix2Text 模型，120 MB，带进度对话框）、转为图表（预填充编辑器） | 没有缩放手柄 / 自由旋转（图片和图表仅支持四分之一圈旋转） |
| 37 图表编辑器 | 插入 ▸ 图表… 或转换为图表：两个函数、自动或指定边界、π 刻度、网格、特殊点、仅曲线、坐标轴标签、实时预览（`nb-plot` 绘制）、“放置”；选中的图表：编辑、旋转 | 没有数值表 |
| 15 形状 | 直线、矩形、椭圆、三角形、星形、菱形、5–8 边形、箭头（不记忆）、填充、绘制后按住 → 完美形状 | 没有连接线 |
| 16 文本 | 文本工具 → 文本框；**编辑时富文本**：文本、光标、选区和 IME 组合由 `nb-text` 在画布中绘制（放在光标处的不可见 Slint 字段仅作为键盘 / IME 输入源）；双击 / 三击 → 词 / 段落；格式栏（粗体、斜体、下划线、删除线、链接、列表、复选框、字号、颜色、选区状态）；Markdown（`#`、`-`、`1.`、`[]`…）；光标处的“/”菜单（方向键、回车）；链接（⌘K 或 🔗，⌘ + 点击打开——仅 http、https、mailto）；系统剪贴板文本 + HTML；笔记内**查找 / 替换**（⌘F：高亮匹配项、下一个 / 上一个、替换、全部替换、区分大小写、全词匹配）；**表格**（插入 ▸ 表格…，Tab 切换单元格，通过工具栏增删行 / 列 / 表头）；**公式**（插入 ▸ 公式…，LaTeX 源码并在页面上实时预览，Typst）；无页布局中的**笔记正文**（全宽，位于栏顶部） | 没有文本框和列的缩放手柄；光标不闪烁；分页布局中正文不可编辑；emoji：内置小表 |
| 19 笔记选项 | 纸张和格式（当前页或全部）、布局、导出、设置 | 没有笔记信息或分享 |
| 04 搜索（笔记库） | **由 `nb-search` 提供的全文搜索**（标题、键入文本、正文、表格；忽略重音和大小写、前缀、拼写错误）、按相关度排序的笔记、每条笔记下方的**高亮摘录**（来源“文本”、“PDF”…）、打开找到的笔记时在 ⌘F 中复用查询（高亮词语、显示首次出现位置）；索引在每次修改时保持更新（本地或其他窗口），空闲时持久化，未索引的笔记在空闲时处理 | PDF 文本、手写和转录尚未提取 |
| 51 学习卡片 | 工具栏中的“卡片”按钮：卡组面板（新卡 / 学习中 / 待复习）、卡组中的卡片（添加、删除）、**复习会话**（正面、“显示答案”、重来 / 困难 / 良好 / 简单及每个按钮对应的到期时间、进度）、**导入** TXT / CSV / Anki `.apkg`（上限 3,000 张卡片）、**导出 CSV** | 不能在线编辑卡片，也没有手写卡片 |
| 22 / 54 同步 | 工具栏中的**指示器**（没有服务器时为“本地”；在线、离线、待同步的修改）、设置 ▸ **同步**（服务器地址、令牌、状态、待处理的 ops、在线设备、最后错误；**默认禁用**）、当笔记访问权限被移除时的**只读横幅** | 服务器尚未推出（阶段 3），仅支持 `ws://` |
| 21 导出、打印 | PDF（krilla、矢量 PDF 页面、真实文本、图片）、`.ntb`、**Markdown、RTF、纯文本**（文本层，`nb-ntb`）、由 `nb-render` 渲染的**页面 PNG / JPEG 图像**（钩子 `PageRenderer`，已打开的笔记；否则渲染导出的 PDF）、**导入为页面的图片**（导入… 或插入：每张图片一页）、**笔记库归档**（文件或设置 ▸ 笔记库：导出 / 恢复）、**打印** ⌘P（macOS：原生 PDFKit 打印面板；Windows：“print”谓词；Linux：查看器） | 不支持 Dowze Note 专用的打印设置（页面、注释） |
| 09 模板 | 12 个**由 Dowze Note 绘制**的模板目录（周、日、任务、月、Cornell、时间线、五线谱、六线谱、方格纸、点阵、六边形、分镜），纵向 / 横向，已渲染的预览；从模板新建笔记、从模板插入页面（插入） | 不支持用户导入模板 |
| 17 插入 | 插入：PDF、空白页、图片、**转为墨迹的图片**（照片或扫描件矢量化成笔画）、**从模板插入页面**、**贴纸**；选中图片 → “转换为墨迹”；选中内容 → “保存为贴纸”（渲染缩略图、持久化笔记本） | — |
| 26 音频 | 窗口共享**单一音频服务**（由 nb-app 使用 nb-audio）；顶部栏：播放 / 暂停、**时间轴**（每条录音一个片段，“录音 N”气泡、拖动、无障碍值“当前位置 / 总时长”）、**录音** / 停止及计时器和音量表（4 条）、暂停 / 继续；“录音”面板：−10 秒 / +10 秒、0.7× 到 2× 速度、人声放大、5 段均衡器、麦克风、列表（播放、双击重命名、上移 / 下移、裁剪开头 / 结尾、在当前位置分割、删除、合并、导出 OGG / WAV / M4A）；3-2-1 倒计时幕布；“正在‘标题’中录音”胶囊及返回笔记；画布上的**同步回放**（未来的墨迹变淡或隐藏，正在写入的笔画显现）；手形工具：触摸墨迹 → 在书写时刻播放；⌘R、空格、⌘⇧← / ⌘⇧→；带录音的新建笔记（⌘N、笔记库按钮）、麦克风工具；异常 toast（规范中的键）；录音期间关闭最后一个窗口 → 确认，正在写入 → 拒绝；删除正在录音的笔记被拒绝；启动时恢复中断的流；macOS：首次录音前**异步请求麦克风权限** | 回放不影响图片和文本；Windows / Linux：此处未验证 cpal 采集 |
| 26 会议音频 | **来源**麦克风 / 电脑声音 / 两者（录音按钮旁边的按钮、面板、设置 ▸ 音频和转录；会被记住）；采集期间在工具栏和面板中的**两个音量表**（麦克风、电脑）；混音：麦克风 / 电脑增益、“我使用耳机”（不衰减麦克风；否则进行防回声衰减）；**系统声音权限**（已授予、已拒绝、从未请求、无法验证、不可用）及“允许”和“打开系统设置”（直达 macOS 对应设置项）；选择系统来源时提示；toast `errorRecordingNoSystemAudioTitle`（继续用麦克风采集） | 实际权限和 Core Audio 采集未在此验证（无屏幕无声音的会话） |
| 27 转录 | **设备端 whisper.cpp**（nb-app 的 `transcribe` 函数）；音频面板的转录标签页：每条录音一个区块（转录 / 取消 / 重试、状态和进度、检测到的语言）、**回放时跟随的时间戳片段**（当前片段高亮）、点击 → 从该处播放、在转录中搜索（点击 → 找到的词）、全部复制；录音期间在画布上的**实时字幕**（音频 PCM 取样，≈ 13 ms；Ogg 文件作为后备），文本先关联到新录音，事后由转录替换；**模型对话框**（大小、快速 / 均衡 / 精确、带进度的下载、继续、删除）——模型在首次使用时下载到 `<cache>/Dowze Note/whisper`，**绝不放入安装包**；**语言**（默认自动检测，100 种语言）；从搜索结果打开笔记且搜索词在转录中 → 播放定位到该词 | 当前片段不会自动在列表中居中；不区分说话人 |
| 39 多笔记 | 已打开笔记的**标签页**（关闭、切换，最多 12 个）、**笔记选择器** ⌘K（最近、筛选、在此处打开 / 在右侧打开）、共享视图（互换、分隔条）、多个同步的窗口 | 不能用鼠标重新排列标签页；不支持上下方向 |
| 47 演示 | 演示窗口（如果有第二台显示器则全屏，否则为可移动窗口）：无工具栏的页面、实时墨迹和**激光笔**；镜像左侧笔记（另一条保持私密）或右侧笔记；Esc 停止 | 未实现“一次一页”视图 |
| 专注模式 | ⌘. 或按钮：隐藏工具栏、标签页和工具箱；Esc 或胶囊退出 | — |
| 32 图片 | 插入 → 图片…（PNG、JPEG、GIF、WebP）：视图中央的图片块；仅选中图片时：**裁剪**（整张图片变淡、八个手柄、完成 / 重置 / 取消、触摸区域外 = 应用）、旋转四分之一圈、水平 / 垂直镜像 | 不支持拖放图片文件 |
| 23 页面管理器 | 旋转页面（内容跟随）、**由内容渲染**的缩略图（墨迹、形状、文本、图片、PDF 背景；笔记变化时最多每 800 ms 重新生成）、跳转到页面、添加、复制、删除、上移 / 下移、书签 | 不支持拖放页面 |
| 41 设置 | 外观（主题）、编辑器（形状、预测、鼠标、稳定化、纸张、格式、带日期标题）、笔记库（视图、排序）、最近删除、关于（`AboutSlint`、许可证条件） | 账户、套餐、连接：阶段 3 和 6 |
| 46 桌面外壳 | 原生菜单栏（文件：带录音的新建笔记 ⌘N、新建笔记、新建窗口 ⇧⌘N、导入 ⌘O、导出 ⌘E、打印 ⌘P、设置 ⌘,、关闭 ⌘W；编辑；显示；帮助）、由存储服务器同步的多个窗口；显示：切换笔记 ⌘K、专注模式 ⌘.、演示；Windows：**Ctrl+Y** 重做（除 Ctrl+Shift+Z 外） | Windows：设置和退出在“文件”中；菜单栏、更新：阶段 5 |
| 49 日历 | “即将到来”区块（日期、分页、徽章、铃铛、加入、开始 / 打开 / 录音）、空状态、Google / Microsoft 连接（浏览器 + `dowze-note://calendar-connected`）、ICS 链接（由服务器或客户端读取）、“我没有日历”、手动添加事件、“更新事件”、课程和考试、提醒卡片（前台窗口 + 通知、会议录音）、图标菜单中的今日会议 | nb-sync 尚未中继 `notify calendar_changed`（每 10 分钟轮询） |
| 43 订阅 | 设置 ▸ 订阅（套餐、到期时间、用量条、Stripe 门户、兑换码、试用、刷新）、各限制处的推荐面板（笔记、回收站、讨论、Learn、YouTube、实时）、浏览器中的 Stripe 支付 + `dowze-note://billing/success`、激活、“欢迎使用 …” | 没有完整的套餐对比（网站 Pricing 页面）；仅在登录账户时应用限制；卡片导入在读取文件前未验证（导入时已应用限制） |
| 50 课程大纲导入 | PDF / 文本文件、服务器分析、失败处理（重试、作为笔记导入）、可编辑复核（名称、课次、要包含的日期）、“添加课程”（课程文件夹） | 没有“报告问题” |
| 54 错误 | 错误模态框（导入、导出、打开）、toast | 网络横幅：阶段 3 |

## AI：学习、讨论、AI 应用（界面 24、25、28、53）

逻辑在 `nb-app`（`learn`），界面在 `ui/learn.slint` 和 `src/learn_ui.rs`。

| 界面 | 已实现 | 差异 |
|---|---|---|
| 24 学习 | 工具栏中的 ✦“学习（AI）”按钮（以及显示 ▸ 学习）：摘要（短 / 中 / 长、流式输出、要点、待办、一步插入且可撤销、复制为 Markdown）、测验（创建、会话、正确 / 错误、“给我解释”、分数、重新开始）、生成的记忆卡片（由服务器写入笔记的卡组，通过同步到达；“打开学习卡片”）、用量徽章、错误（无服务器、离线、内容太短、上下文不足、配额、套餐） | 没有全屏模式、配对或判断题；没有大型 PDF 的提纲 |
| 25 讨论 | 笔记面板（“这条笔记” / “整个笔记库”）和笔记库面板：线程（列表、继续、删除）、流式回复、在笔记中搜索、引用来源、工具授权卡片（打开笔记、开始录音、打开学习——由应用执行；服务器读取 / 创建笔记）、4 张附加图片、停止、重新发送、配额拦截 | 不能重命名线程，也不能将图片拖放到输入框；没有点赞 / 点踩 |
| 28 补全我的笔记 | 学习面板卡片和选项 ▸ “补全我的笔记（AI）”：没有转录时明确报错，笔记已更改时拒绝插入（“仍然插入”） | 没有发现卡片，也没有带“取消”的“已应用”toast（⌘Z 撤销） |
| 53 MCP 授权 | 链接 `dowze-note://mcp-consent?request_id=…`（启动参数或设置 ▸ AI 和 AI 应用）：窗口“将 … 连接到 Dowze Note”、固定权限、可选写入权限、打开返回地址；设置中显示已连接应用并可撤销 | 应用名称来自链接（`client=`），否则为“一个 AI 应用” |
| 导入 | 文件 ▸ “导入 YouTube 视频…”（如果套餐允许）和“转换 Office 文档（服务器）…”（如果 `GET /v1/conversions/capabilities` 支持）；转换后的 PDF 插入当前打开的笔记 | — |

只要设置 ▸ 同步没有显示服务器，AI 功能就会保持灰色或给出说明。

## 编辑命令

编辑器操作（工具、样式、选择、页面、纸张、布局、图片、缩放、
撤销）通过 `nb-app` 的 `EditorController::apply(EditCommand)` 执行——与
Web 和 iPad 外壳（`src/window.rs` 中的 `edit()` 和 `style()`）的
`AppCore::dispatch(Command::Edit { .. })` 路径相同；文本（`src/text_ui.rs`）通过
`Text*`、`Find*`、`InsertTable`、`TableOp`、`InsertMath`、`SetMathLatex` 命令。`assets/icons/dowze-note-*.svg` 图标（锁定、裁剪、旋转、镜像、
分组、顺序）是 Dowze Note 原创绘制；其他来自 Lucide（ISC）。

## 输入

* 位置通过页面的 `TouchArea`（Slint）传入；**压力、倾斜和
  指针类型**来自在 winit 之前安装的 `NSEvent` 监视器（objc2）
  （`src/input.rs`），因为 Slint 的 `PointerEvent` 不携带这些信息。
* Windows：`WM_POINTER`（对 winit 窗口进行子类化，`src/input.rs`）提供压力、
  倾斜和橡皮擦按钮；仅通过编译验证（此处没有 Windows 机器）。
  Linux：仅鼠标。
* 触控笔的**橡皮擦按钮**（或笔身按钮）：在一条笔画期间临时擦除，之后工具恢复。
* **触控板捏合**（macOS，`NSEventTypeMagnify`）：在指针所在的悬浮面板中以其为中心缩放；⌘ + 滚轮也可缩放。
* 笔记库日期使用本地时间（启动时读取时区偏移）。

## 截图

`cargo run -- --shots <dossier>` 会填充演示笔记库并记录 54 个界面。本阶段的参考截图位于
`captures/`：

| 文件 | 界面 |
|---|---|
| `01-bibliotheque.png` | 笔记库、网格、侧边栏（分隔符、主题、嵌套文件夹） |
| `02-liste-selection.png` | 列表视图、多选和操作栏 |
| `03-modifier-dossier.png` | 编辑文件夹（14 × 5 调色板 / emoji） |
| `04-supprimees.png` | 最近删除（剩余天数、恢复、清空） |
| `05-reglages.png` | 设置 |
| `06-editeur.png` | 编辑器、墨迹、墨迹下方的荧光笔、图片块、工具箱 |
| `06b-rognage.png` | 图片裁剪：整张图片变淡、手柄、操作栏 |
| `07-popover-stylo.png` | 钢笔弹出面板（样式、最近颜色、调色板、HEX、粗细、稳定化） |
| `08-popover-gomme.png` | 橡皮擦弹出面板 |
| `09-formes.png` | 形状（椭圆、星形）和托盘 |
| `10-selection.png` | 套索、手柄、选择栏（分组、顺序、锁定、颜色） |
| `11-gestionnaire-pages.png` | 页面管理器：由内容渲染的缩略图、书签、方格 A4 |
| `12-papier.png` | 纸张选择 |
| `13-personnaliser.png` | 工具箱自定义 |
| `14-zoom.png` | 200% 缩放和档位菜单 |
| `15-texte.png` | **正在编辑**的文本框：富文本（20 pt、蓝色粗体、链接）、画布绘制的选区、格式栏（粗体状态） |
| `15a-texte-menu.png` | 光标处打开的“/”菜单、当前活动行 |
| `15b-texte-riche.png` | 同一文本框退出编辑后的样子 |
| `16-vue-partagee-sombre.png` | 两条笔记的共享视图，深色主题 |
| `17-tableau-blanc.png` | 白板布局 |
| `18-a-propos.png` | 关于（`AboutSlint`） |
| `19-bibliotheque-vignettes.png` | 走查期间打开过的笔记的已渲染缩略图 |
| `20-menu-survol.png` | 卡片悬停 400 ms 后的“⋯”按钮 |
| `21-onglets-selecteur.png` | 已打开笔记的标签页和筛选后的笔记选择器（⌘K） |
| `22-concentration.png` | 专注模式（隐藏工具栏和工具箱） |
| `23-roue-chromatique.png` | 钢笔弹出面板：色轮、亮度、吸管 |
| `24-autres-outils.png` | 停靠在左侧的工具箱，“其他工具”箭头已展开 |
| `25-modeles.png` | 页面模板目录（已渲染预览） |
| `26-page-modele.png` | 从模板添加的 Cornell 页面 |
| `27-autocollants.png` | 从选区保存的贴纸、贴纸选择器 |
| `28-image-en-encre.png` | 矢量化成墨迹笔画的图片 |
| `29-presentation-presentateur.png` | 演示者：激光笔正在使用，“演示”按钮处于激活状态 |
| `30-presentation-ecran.png` | 演示窗口（外接屏幕）：页面和激光笔 |
| `31-recherche.png` | 查找 / 替换：两处区域中高亮的匹配项，当前项为橙色 |
| `32-tableau.png` | 正在编辑的 3 × 3 表格（表头、Tab）、带表格操作的工具栏 |
| `33-formule.png` | LaTeX 公式（Typst）及其带实时预览的编辑弹出面板 |
| `34-corps-sans-pages.png` | 无页布局中的笔记正文：Markdown 标题、段落、项目符号、光标 |
| `35-recherche-extraits.png` | 全文搜索（`nb-search`）：通过正文找到的笔记，摘录中高亮搜索词 |
| `36-reglages-synchro.png` | 设置 ▸ 同步：默认禁用、地址、令牌、待处理的 ops |
| `37-cartes-paquet.png` | 学习卡片面板：卡组、计数、卡片、添加 |
| `38-revision.png` | 复习会话：正面 / 背面、各按钮及其到期时间 |
| `39-export-formats.png` | 导出：PDF、`.ntb`、图片，以及 Markdown / RTF / 纯文本 |
| `40-export-page-nb-render.png` | 由 `nb-render` 导出为 PNG 的页面（`nb-ntb` 的 `PageRenderer` 钩子） |
| `41-audio-enregistrement.png` | 正在进行的会议录音（合成麦克风 + 电脑声音）：计时器、两个音量表、实时字幕；采集期间书写的墨迹 |
| `41b-audio-sources-vumetres.png` | 采集期间的面板：来源、系统声音权限、麦克风 / 电脑音量表、增益、耳机 |
| `42-audio-panneau-relecture.png` | 在录音中间回放：时间轴、“录音”面板（跳转、速度、人声、均衡器、麦克风、列表）；较晚书写的墨迹变淡 |
| `43-audio-relecture-masquee.png` | “隐藏未来墨迹”回放：只显示回放时刻之前已书写的墨迹 |
| `44-audio-transcription.png` | 转录标签页：语言、模型、字幕、搜索、带时间戳的片段，当前播放片段高亮（截图用演示引擎） |
| `44b-modeles-transcription.png` | 模型对话框：大小、状态、一个正在进行的下载（截图中进度为模拟） |
| `44c-reglages-audio.png` | 设置 ▸ 音频和转录：来源、权限、混音、语言、模型 |
| `45-selection-conversions.png` | 选择菜单：“转换为文本”、“转换为 LaTeX”、“转换为图表”（`recognize` 功能已启用；未启用时变灰并显示帮助提示） |
| `46-ia-etude.png` | 学习（AI）面板：摘要（长度、要点、待办、插入、复制）、已就绪的测验、服务器添加的卡片（同步）、“补全我的笔记”、用量徽章——本地假服务器 |
| `47-ia-quiz.png` | 测验：错误答案被标记、正确答案被勾选、解释和“给我解释” |
| `48-ia-discussion.png` | 关于该笔记的讨论：带引用来源的流式回复、等待批准的 `open_note` 工具（拒绝 / 允许） |
| `49-ia-consentement-mcp.png` | AI 应用授权（链接 `dowze-note://mcp-consent`）：固定权限、“未验证”警告、可选写入权限 |
| `50-ia-quota-epuise.png` | AI 配额耗尽：红色徽章和“已达到 AI 使用上限”错误卡片 |
| `51-ia-youtube.png` | 导入 YouTube 视频：由服务器创建、通过同步到达的笔记 |
| `52-partagees-avec-moi.png` | 笔记库：“与我共享”集合（通过同步收到的其他账户的笔记） |
| `53-asset-manquant.png` | 图片尚未下载的图片块：虚线框“正在下载图片…” |
| `54-reglages-systeme.png` | 设置 ▸ 系统：登录时启动、菜单栏图标、保持唤醒、更新通道和检查更新 |
| `55-a-venir.png` | 笔记库：日历“即将到来”区块（显示日期、当前会议、课程、截止时间、铃铛、操作） |
| `56-carte-rappel.png` | 会议前提醒卡片（小型始终置顶窗口）：录音、加入、不再提醒 |
| `57-cours-examens.png` | 课程和考试：课程课次、考试、课程文件夹、新课程、课程大纲导入 |
| `58-mettre-a-jour-evenements.png` | “更新事件”：按节分组的事件系列、开关、铃铛、手动添加的事件 |
| `59-syllabus-relecture.png` | 课程大纲导入：在“添加课程”前可编辑复核（课程名称、课次、要包含的日期） |
| `60-connecter-calendrier.png` | 连接日历：Google、Microsoft（通过服务器）、ICS 链接、“我没有日历” |
| `61-incitation-limite-notes.png` | 笔记数量限制推荐面板：月付 / 年付、三个套餐、目录价格 |
| `62-abonnement-gratuit.png` | 设置 ▸ 订阅，免费套餐：达到笔记上限、AI 用量、“升级到更高套餐”卡片 |
| `63-activation-paiement.png` | Stripe Checkout 返回：订阅激活 |
| `64-bienvenue-abonnement.png` | 带续订日期的“欢迎使用学习”确认 |
| `65-abonnement-actif.png` | 设置 ▸ 订阅，付费套餐：续订、AI 用量、“管理订阅” |
| `66-convertir-texte.png` | 手写转换为文本框（演示引擎） |
| `67-telechargement-modele-latex.png` | 没有模型时转换为 LaTeX：Pix2Text MFR 下载对话框（大小、脚本模拟的进度） |
| `68-convertir-latex.png` | 公式转换为 LaTeX 块（演示数学引擎） |
| `69-editeur-graphe.png` | 图表编辑器：sin x 和 x/2、π 刻度、预览、特殊点 |
| `70-graphe-pivote.png` | 已放置、旋转四分之一圈并选中的图表（编辑、旋转） |
| `71-reglages-reconnaissance.png` | 设置 ▸ 手写和识别：全局和笔记语言、数学、索引、模型 |

截图使用 FemtoVG：使用 Skia 时，`Window::take_snapshot` 不会呈现导入的 wgpu
纹理（页面输出为空白），而屏幕显示使用同一纹理。从未打开过的演示笔记还没有缩略图：缩略图会在笔记关闭时及编辑期间每写入 40 个 op 时在 GPU 上生成。

## 系统服务（`crates/dowze-note-sys`、`src/sys_ui.rs`）

* **启动顺序**（`main.rs`）：Velopack 钩子最先 → 单实例（第二次启动会转发其参数——`dowze-note://note/…` 笔记、链接、`.ntb` / `.pdf` 文件——然后退出）→ `BackendSelector::select()` → 存储 → `sys_ui::install`（单一 `EventSink`，通过 `slint::invoke_from_event_loop` 中继到 `sys_ui::on_sys_event`；macOS 下的 Finder 打开处理器；通知；更新）→ 窗口（除非带图标在登录时启动）→ 命令行请求的内容。
* **图标**（菜单栏 / 通知区域），在循环启动后创建：打开、新建笔记、开始 / 停止录音（音频的真实状态）、新建窗口、今日会议（`sys_ui::set_meetings`，由日历提供）、设置、更新、退出（关闭窗口，应用继续运行）/ 完全退出。有图标时，关闭最后一个窗口不会退出应用。
* **保持唤醒**：录音运行时持有 `KeepAwake` 守卫（设置项）。
* **通知**：“转录完成”（“打开笔记”按钮），事后转录结束时；“会议即将开始”（录音、打开笔记）及日历提醒卡片。
* **`dowze-note://` 链接**：单一分发器 `sys_ui::open_link`——`calendar-connected`、`billing/success` 和 `billing/cancel`（Stripe Checkout 返回 → `StripeReturned`）、`mcp-consent`（AI 应用）。`scripts/bundle-macos.sh` 声明该协议（`CFBundleURLTypes`）。
* **设置 ▸ 系统**：登录时启动（若 macOS 要求批准则跳转到系统设置）、图标、保持唤醒、更新通道（stable / beta）、“检查更新”、“重启以更新”（录音期间拒绝）。更新源：`DOWZE_NOTE_UPDATE_FEED` 或设置 `dowzeNote.sys.update_feed`。
* 对 `--shots`、`--memory`、`--db`、`--exit-after-first-frame` 以及设置 `DOWZE_NOTE_NO_SYSTEM_SERVICES=1` 时**禁用**（测试期间没有单实例和图标）。

## 识别与图表（`src/recognize_ui.rs`、`ui/recognize.slint`；界面 14、37）

* **引擎**：macOS 上的 Vision（手写和 OCR，此目标上的 `recognize-vision` 功能）；其他地方在下载包后使用 PP-OCRv5；数学使用 Pix2Text MFR（120 MB，转换公式时**按需**下载）。模型位于 `<cache>/Dowze Note/models`，**绝不**放在 `DowzeNote.app` 中；`DOWZE_NOTE_MODELS_SRC=<engine/models>` 会复制 `fetch-models.sh` 的模型而不是下载；`DOWZE_NOTE_MODELS_BASE` 指定 PP-OCRv5 制品的托管位置（由所有者提供）。TrOCR 未启用。
* **后台**：识别线程（一次一个任务，空闲时）：当前显示笔记的手写内容被索引以供搜索（词 + 笔画），PDF 页面（文本层，否则 OCR）和插入的图片被读取并建立索引。
* **设置 ▸ 手写和识别**：全局语言、当前打开笔记的语言（也可通过笔记选项 ▸ 手写语言…）、数学转换、索引、索引状态、模型包（下载、取消、删除）。
* 截图：演示引擎（`DemoHand`、`DemoMath`），无模型、无网络。

## 日历和会议（`src/calendar_ui.rs`、`ui/calendar.slint`；界面 49、50、46 §4.4）

nb-app 的 `calendar` 函数（`CalendarController`，无 I/O）。外壳：

* 在带 `ureq`（rustls）的线程上**执行控制器的请求**（`take_requests`）：相对于同步地址的路径并带上 `Authorization: Bearer <jeton>`，或客户端读取的 ICS 流的绝对 URL（`external`：无令牌、5 次重定向、20 秒、5 MB）；响应通过 `HttpResponse` 返回（状态 0 = 网络失败）。没有服务器地址时，日历保持在本地（手动添加的事件、课程、已导入的课程大纲）；
* “所有笔记”顶部的**“即将到来”区块**：显示的日期（‹ 今天 ›，14 天）、“进行中” / “即将开始”徽章、每个系列的铃铛、“加入”、主要操作（“开始一条笔记”、“打开笔记”、会议场景为“录音”）、空状态（连接、没有日历、没有事件、重新连接、失败）、⋯ 菜单（同步、更新事件、课程和考试、添加事件、导入课程大纲、连接）；
* **连接**：Google / Microsoft 在浏览器中打开授权地址；返回的 `dowze-note://calendar-connected…`（协议由 `scripts/bundle-macos.sh` 声明，dowze-note-sys 的单实例）以 `OAuthReturned` 到达；ICS 链接、“我没有日历”；
* **课程和考试**、**“更新事件”**（开关一次性保存、铃铛）、**课程大纲导入**（PDF / 文本 → 服务器分析 → 可编辑复核：名称、课次、要包含的日期 → “添加课程”；失败时提供重试或“将文档作为笔记导入”）；
* **提醒卡片**：右上角的小型 `always-on-top` 窗口，同时作为系统通知发送（`sys_ui::notify_meeting`）；“录音”打开或创建该事件的笔记并开始会议录音（麦克风 + 电脑声音）；今日会议进入图标菜单（`sys_ui::set_meetings`），点击可打开其笔记；
* **唤醒**：在 `next_wake_ms` 触发 `ReminderTick`，配置服务器时每 10 分钟轮询，视图每分钟刷新。

限制：nb-sync 仍忽略服务器的 `notify` 消息（`client.rs`、`Message::Notify`）；`calendar_ui::server_notify` 已为 `calendar_changed` 准备好，目前由定期轮询替代。

## 订阅（`src/billing_ui.rs`、`ui/billing.slint`；界面 43）

nb-app 的 `billing` 函数（`BillingController`，无 I/O；`Stripe` 商店）。外壳：

* 在带 `ureq` 的线程上**执行控制器的请求**（HTTP 地址由同步地址推导——`wss://…/v1/sync` → `https://…`——并带上其令牌），并读取 `GET /v1/billing/plans` 目录来显示价格（否则显示“价格在付款时显示”）；
* 在以下操作前设置**套餐门槛**（`billing_ui::allow`，`BillingController::check` 决策）：新建笔记、导入（文件、拖放）、复制、从回收站恢复、发送讨论消息、生成 Learn（摘要 → `ai_summaries`，测验 / 卡片 / 填空文本 → `ai_study` + `ai_actions`，“补全我的笔记” → `ai_realtime_notes`）、导入 YouTube、实时转录（每条录音一次）。服务器拒绝（`quota_exceeded`、`capability_required`、`note_limit_reached`）会打开同一面板（`from_error`）；AI 错误卡片带有“查看套餐”按钮。**未登录账户**（无服务器）时不应用任何门槛：Dowze Note 在设备上保持无限制；
* **推荐面板**（Dowze Note 自绘）：标题和文本随触发原因变化（笔记上限、恢复受限、功能不可用、月度或终身配额、历史记录、卡片），月付 / 年付切换，三张卡片（笔记、学习——推荐——、学习 Max）及“选择 …” → `BeginPurchase`；组织场景下，以“联系管理员”代替购买；
* **支付**：Checkout URL（`OpenUrl`）在浏览器中打开；返回的 `dowze-note://billing/success…`（或 `…/cancel`）经 `sys_ui::open_link` → `StripeReturned`；“正在激活您的订阅…”模态框每隔 3 秒重新检查权限（20 秒后显示“仍在进行中”，刷新 / 关闭），然后是“欢迎使用 …”（按套餐的文本、续订日期、“开始使用”）；失败以通知形式呈现（键 `purchase-error-*`）；
* **设置 ▸ 订阅**：当前套餐（名称、描述、到期时间或试用、支付失败以红色显示）、“笔记上限”和“AI 使用量”用量条（续订）、“管理订阅”（通过 `Manage` → `OpenUrl` 打开 Stripe 门户）或“由 Apple / Google / 您的组织管理”、“升级到更高套餐”卡片、礼品码（`RedeemCode`）、“免费试用”（`StartTrial`）、“刷新我的权限”（`Refresh`，在桌面端代替“恢复”）、常见问题；
* **文本**：核心的 `billing-*`、`paywall-*`、`purchase-*` 键，以及外壳目录的 `desktop-billing-*`（`nb-i18n/locales/shell/{fr,en}.ftl`）。

## 同步：外壳显示的内容

* **复制**一条已同步的笔记：由服务器完成复制（副本通过笔记库到达，toast“副本正在到达…”）；其他笔记在本地复制。
* **尚未下载的资源**（同步服务的 `missing_assets`，每秒检查）：图片块上的虚线框“正在下载图片…”、PDF 页面上的遮罩“正在加载页面…”、音频面板中的“正在下载录音…”；到达后重新加载 PDF 背景和图片（`CanvasView::assets_arrived`）。
* 一旦出现另一个账户的笔记，侧边栏中就会出现**“与我共享”**。

## 控件主题

控件使用 Dowze Note 自己的（`ui/widgets.slint`），而不是 Slint 的标准控件：
`Slider` 滑块（中性轨道、青绿色填充和滑块、焦点环、箭头、
Page↑/↓、Home/End、无障碍角色“slider”）、`CheckBox` 开关、`LineEdit` 输入框
（中性边框、聚焦时青绿色环）、`SectionTitle` 章节标题（高度足以容纳带重音的大写字母：“声音设置”、“隐藏的工具”）、`IconButton` 的 `tooltip` 帮助气泡（在灰色按钮上也会显示）。只有 `ScrollView` 和 `AboutSlint` 仍是 Slint 的。

## 界面语言（nb-i18n）

* **Slint**：全局 `Tr`（`ui/theme.slint`）；文本写作 `Tr.t("desktop-…")`。Rust 为每个窗口将
  `Tr.lookup` 连接到 `nb_app::i18n::t`（`window::install_tr`：主窗口、
  演示、提醒卡片）。`t` 读取 `Tr.rev`：切换语言会使 `rev` 递增，从而
  重新求值所有绑定，然后重建 Rust 生成的视图（`push_all`）。
* **设置 › 外观 › 语言**：Français（默认）或 English；`dowzeNote.locale`
  设置在启动时应用，对所有窗口生效。
* **带值的文本**：`Tr.t1(clé, a)`、`Tr.t2(clé, a, b)`、`Tr.t3(clé, a, b, c)` → Fluent
  消息 `{ $a }`、`{ $b }`、`{ $c }`（`Tr.lookup-args`，连接到 `nb_app::i18n::t_args`）；Rust
  侧为 `window::tr`、`tr1`、`tr2`。整数以数值传递（Fluent 复数），其余以
  文本传递（版本、路径、标题）。
* **键**：nb-i18n 的“shell”目录（`engine/crates/nb-i18n/locales/shell/fr.ftl` 和
  `en.ftl`），前缀 `desktop-<fichier>-…`；与现有键（核心或
  外壳）相同的文本会复用该键。**整个界面已迁移**：`ui/*.slint` 文件以及
  `src/*.rs` 生成的文本（toast、错误、文件对话框、通知、
  更新状态）。仍保留为字面量的有：品牌和专有名称（Dowze Note、Google、
  Microsoft、PP-OCRv5…）、纸张格式（Letter、Legal）、LaTeX 示例、截图演示
  数据（`src/shots.rs`、演示事件和引擎）。“shell”目录的其他 21 种语言
  通过 nb-i18n 的翻译工具获得这些键（目前回退到英语）：nb-i18n
  的覆盖测试会报告它们。
* **隐藏输入框**（键盘、IME、听写）：输入框不再在每个字符后清空；
  Rust 保存镜像（文本、光标），只重放由
  `nb_app::ime::ime_diff`（`EditCommand::TextImeEdit`）计算出的差异。当笔记
  光标以其他方式移动（点击、方向键、其他区域）或在 400 个字符之后的
  词边界处时，输入框会重新清空。避免在会返回整个输入框的 IME（日语、中文、重音菜单、听写）中出现“BonjourOnjour”。
* 截图 `72-anglais-bibliotheque.png` 和 `73-anglais-editeur-etude.png`：英文界面。

## 检查

```sh
cargo clippy -- -D warnings                    # 干净（CI 任务使用 --release 运行）
cargo check --target x86_64-pc-windows-msvc    # 参见 ADR-001：skia-bindings 需要 MSVC 工具
```

`.github/workflows/build.yml` 中的 `dowze-note-desktop` 任务会构建 macOS、Windows 和 Linux。
