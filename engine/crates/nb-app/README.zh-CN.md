# nb-app — Dowze Note 应用核心

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

`nb-app` 是应用中**所有外壳共用**的部分，全部使用 Rust
（`docs/adr/ADR-001-interface.md`，“100 % Rust”决策）：桌面端使用 Slint
（`apps/dowze-note-desktop`），iPad 和 iPhone 上**由 Rust 通过 `objc2` 驱动 UIKit**
（`apps/dowze-note-ios`；不使用 SwiftUI），Web 上使用 DOM（`apps/dowze-note-web`），通过
`jni` 使用 Slint 或 Android 视图。三个外壳使用同一套 API（`api::AppCore`、控制器、`CanvasView`）。它包含视图模型、
P0/P1 屏幕的命令与状态机（`docs/specs/ecrans/`）、`docs/specs/etats-ui.md` 中的规则、
基于 `nb-store` 的笔记库控制器，以及将输入连接到 `nb-ink`、`nb-model` 的 ops 和 `nb-render` 渲染的编辑器
控制器。

这里没有任何界面：外壳显示生成的视图并转发操作。

## 模块

| 模块 | 职责 | 规范 |
|---|---|---|
| `types` | 共享的简单数据：颜色 `0xRRGGBBAA`、文本标识符、指针采样（压力、高度、方位角、类型）、布局、纸张、格式 | — |
| `ui_state` | **专注模式**与**演示**（左右镜像；Esc 先关闭各表面，再关闭专注，最后关闭演示）；只有一个模态框（打开一个会替换当前模态框）、一个弹出层 + 父级允许的一个子项，重新打开即关闭，切换工具会关闭，键入会关闭（“ / ”和表情除外）；只有一个侧边面板（480 px，400–640）；Esc 关闭最上层表面；记住设置分区 | etats-ui §0.2, §1.2, §3.4, §7.1 |
| `toolbox` | **持久化**的工具箱：实例（类型 + 样式 + 托盘）、副本（钢笔、铅笔、荧光笔、橡皮擦、选择）、隐藏的工具、4 个槽位 + 浮动；触摸未激活项 = 激活，触摸激活项 = 托盘；直尺/放大镜/麦克风 = 开关；墨迹样式 → 若可绘制则激活对应工具，**否则为荧光笔**；“形状”记住最后一种形状（箭头除外）；可被选中的工具支持 ⌘1…⌘9；字母 V H T P ⇧P E C R O D Y A L；托盘 ≤ 8 个预设；通过工作副本进行自定义（确定 / 放弃） | 11, 12, 13, etats-ui §1.1, §9 |
| `zoom` | 相对适应宽度的百分比；10–100 % 对应适应值的 0,2× 至 1×，100–500 % 最高到 5×；步进 25；菜单 10…500；低于 6 % 时吸附到适应值 | 10 §4, §7 |
| `prefs` | JSON 偏好设置（`setting` 表）：主题、**网格**视图、按**创建**排序、**5 条搜索**、**7 种最近颜色**、展开的文件夹、编辑器设置、工具箱 | etats-ui §1.5, §3.2, §7.2 |
| `store` | 窄 trait `LibraryStore` 和 `NoteStore`，针对任意 `StoreAccess` 传输实现一次：原生使用 `nb_store::server::StoreClient`（每个配置文件一个写线程，窗口间广播），Web 和测试使用单线程的 `store::local::LocalServer` / `LocalClient`；目标别名 `store::Server` / `store::Client`；`memory_server`、`sqlite_server`；每个编辑会话使用不同的本地站点 | ADR-004 |
| `library` | 集合（全部、最近 = 最近打开的 10 条、收藏、未分类、已删除），文件夹/主题/分隔符树（6 级、同级顺序、展开），直接计数，创建后立即重命名，编辑（颜色**或**表情），递归删除到回收站，通过拖放到之前/内部/之后移动（不形成循环），笔记：创建、重命名（200 字符）、复制（内容复制）、收藏、回收站 30 天、恢复（若文件夹已不存在则移至“未分类”）、清除，拖放（整个选区）、多选、搜索（先文件夹后笔记）、排序、视图、空状态 | 04, 05, 06 |
| `editor` | 打开的笔记：堆叠页面（分页、无页、白板），打开时适应宽度并在页面下方留 32 px，受限滚动，缩放，页面浏览器（2,5 s），添加 / 删除 / 移动 / 复制 / 书签页面，纸张与格式（当前页或全部），布局；工具：墨迹（`StrokeBuilder`、直尺、按住 → 完美形状）、整笔橡皮擦（先淡化预览，松开时删除）或精确橡皮擦（矢量切割）、自由或矩形套索、移动、剪切/复制/粘贴（偏移）、复制、重新着色、删除、绘制的形状（8 种类型、5–8 边形、填充）、激光、手、书写放大镜、文本（`nb-model` 块，diff → ops）；**分组**撤销（间隔小于 1 s 的笔画、一次橡皮擦划过、一次页面修改）；“超出页面”横幅；预写日志（`flush`）与远程 ops（`receive_remote`） | 08, 10, 11–16, 23, 32, 33, 35 |
| `canvas`（`canvas` 功能） | `CanvasView`：**按 ops** 同步的 `nb_render::Renderer`（自上一帧以来被引用的实体重新细分；页面/布局 → 重建），实时图层（绘制中的笔画分片、橡皮擦、套索、选区、形状、直尺、激光、放大镜框），缩放视图面板，**图像块**（裁剪、镜像、旋转；通过 `set_asset_source` 或 `provide_image` 提供字节），PDF 背景，文本层，笔记或页面的**缩略图**（`begin_thumbnail` → `Readback::try_take`，异步读回，wasm 中同样可用；原生下 `thumbnail_png` 为阻塞式） | 23 |
| `images` | 图像块：签名、尺寸、解码（PNG、JPEG、GIF、WebP；`image` crate，缩小到 2048 px）、块的四边形（角点 + UV）、插入到视图中心或放置点 | 32 |
| `pdf`（`pdf` 功能） | `nb-pdf`：将 PDF 导入为笔记或追加到笔记末尾，用于 `nb-render` 的页面背景**以非阻塞瓦片方式**提供（`request_tile` → `Pending`，随后由 `nb_pdf::tiles` 的瓦片合成区域；原生下为 `TileRenderer` 线程，wasm 中在帧外调用 `PdfService::pump_backgrounds`；整页作为回退），PDF 导出（krilla），Office → PDF（`office` 功能） | 07, 21 |
| `text`（`text` 功能） | `nb-text`：文本框、表格、公式（`math` 功能）以及无页布局正文的排版；画布文本层（`TextLayerProvider`：字形轮廓，背景在文本之后绘制），导出 PDF 的文本（`nb_pdf::export::text::TextLayout`：粗体、斜体、双向文本），通过 `TextEditor` 进行格式设置（粗体、斜体、下划线、删除线、列表、字号、颜色、“ / ”命令），**视图坐标系中编辑块的几何信息**（`TextViewGeometry`：框、插入符、选区、触摸 → 序号；用于 `UITextInput`、Scribble、Web IME） | 16 |
| `text_edit`（`text` 功能） | **画布内编辑**：每个字段一个 `nb_text::TextEditor` 会话（文本框、表格单元格、无页布局下的 `BODY_TEXT` 正文）；文本工具：触摸 → 插入符，双击 / 三击 → 词 / 段落，拖动 → 选区，⌘ + 单击 → 链接；键盘（`text_key`：方向键、删除键、Enter、单元格间 Tab、⌘B/I/U/K/A/C/X/V/Z/F 快捷键、Markdown、“ / ”和“ : ”菜单）、输入、IME 组合、剪贴板（文本 + HTML）；链接；整篇笔记的搜索与替换（高亮、滚动，“全部”为一步撤销）；表格（插入、行 / 列、表头）；公式（插入、LaTeX 源码、适配大小）；供界面使用的状态（`TextUi`：插入符、框、属性、菜单）；实时图层的标记（插入符、选区、匹配项） | 16, 17 |
| `ntb` | 导入 / 导出 `.ntb`（`nb-ntb`）；iOS `.note`（使用 `legacy-note` 功能） | 07, 21 |
| `engines` | 回退 trait（`TextEngine`、`PdfEngine`）及简单实现，在没有 `text` / `pdf` 功能时有用（最小 wasm） | — |
| `commands` | **三个外壳共用的编辑命令层**：`EditCommand`（简单数据）由 `EditorController::apply` / `apply_with` 应用（图像需要存储）→ `EditReply`；`AppCore` 的 `Command::Edit { handle, cmd }` 走同一路径，桌面外壳也是如此。组（`nb-model` 的 `CreateGroup`）、Z 顺序（放置 `z`）、锁定、页面旋转、在指定点粘贴、图像块（旋转、镜像、裁剪） | 11–19, 23 |
| `crop` | 图像块裁剪：局部框 ↔ 文档 ↔ 图像像素（含镜像），八个限制在图像内的控制柄，保留区域留在原位（原点、大小和裁剪在一次 `ModifyBlocks` op 中完成） | 18 |
| `tabs` | 窗口中已打开笔记的标签页（`NoteTabs`：打开时激活或插入到活动标签页之后，关闭时激活相邻标签页，最多 12 个——最少最近使用的会被挤出，可移动），以及**笔记切换器**条目（`switcher_entries`：先按最近打开再按修改时间，按标题 / 摘要片段过滤） | 39 |
| `colors` | TSV 色轮（点 ↔ 颜色、色轮图像）、TSV ↔ RGB 转换，使用**吸管**拾取颜色（取纸张上的像素） | 12 |
| `vectorize` | 图像 → 墨迹：Otsu 阈值、骨架化（Zhang–Suen）、沿中心线描摹、简化、估计线宽；作为真实墨迹笔画插入（一步撤销） | 17 |
| `templates` | **由 Dowze Note 绘制**的 12 种页面模板（生成的矢量 PDF：日程表、Cornell、五线谱、吉他谱、方格纸、点阵、六边形、分镜…）、渲染的预览、作为新页面或页面背景应用 | 09 |
| `stickers` | 个人贴纸：将选区（墨迹、形状）以名称和缩略图保存，持久化的收藏册（`dowzeNote.stickers`），居中插入（一步） | 17 |
| `image_export`（`pdf` 功能） | 页面导出为 PNG / JPEG 图像（PDF 导出的渲染，无需 GPU） | 21 |
| `search` | **搜索**（`nb-search`）：笔记库引擎（`SearchService`，位于 `LibraryController::search`），从持久化文档（`search/doc/<uuid>`）加载，**每次应用 ops 时**更新（`on_editor` 在 `flush` 和 `receive_remote` 之后，`index_note` 在打开时，`remove_note` 在清除时），**在空闲时持久化**（最后一次修改后 2 s），并在空闲时补齐（没有文档的笔记，每轮 8 条）；结果按笔记分组并带**高亮摘要片段**（`SearchHitView`、`SnippetView`：文本、范围、来源 标题 / 文本 / PDF / 手写 / 转录）；笔记库视图按相关度排序并携带摘要片段（`NoteCard::snippets`）；⌘F（`EditCommand::Find`）通过 `find_in_state`：忽略重音、连字和大小写，支持前缀、拼写错误（回退：`nb-text` 子串；大小写 / 全词选项：`nb-text`）；索引为 `MemIndex`（所有目标）或 `TantivyIndex`（`tantivy` 功能，原生） | 04, 10 |
| `sync` | **同步**（`nb-sync` / `nb-proto`），**默认禁用**（`dowzeNote.sync.url` 设置为空）：`SyncService` 包装无 I/O 的客户端，由 `call_store` 针对存储执行；命令 `Flush` / `OpenNote` / `CloseNote` / `Presence` / `Mutation`；视图 `SyncRecord`（状态、待处理的 ops、对等端、只读笔记、最后错误）；`tick`（连接、帧、心跳、延迟递增的重连）返回笔记事件，由 `apply_event` 应用（`RemoteOps` → `receive_all`，`Acks` → `on_ack`，`Transient` → `receive`，`NoteRevoked` → `EditorController::read_only`）；传输由外壳提供（`SyncTransport`）：原生 `sync::ws::WsTransport`（`sync-ws` 功能，一个线程上的 tokio-tungstenite，`ws://`），Web 上为 `nb_sync::web::WebSocketTransport` | 22, 54 |
| `study` | **学习卡片**：笔记的牌组与卡片（`Payload::Study` ops）、新卡 / 学习中 / 待复习计数、学习会话（`StudyStart`、`StudyReveal`、`StudyRate` 的 Again / Hard / Good / Easy 及每个按钮的到期时间、`StudyEnd`），复习记录保存在 `nb-store`（`LibraryStore::append_review`）并由 `nb_model::study::Scheduler` 重放；TXT / CSV / `.apkg` 导入（wasm 中不支持），在写入任何内容前检查 **3 000 张卡片上限**，CSV 导出 | 51 |
| `formats` | **其他格式**（`nb-ntb`）：将文本层导出为 Markdown、RTF、纯文本（`EditCommand::ExportText`）；**通过 `nb-render` 生成页面图像**（`CanvasPageRenderer` 实现 `PageRenderer` 钩子：画布离屏渲染，原生）；**将图像转为页面**（`ImportImagesAsPages`，每张图像一页，每张图像一步，不允许部分导入）；**笔记库归档**（`export_library` / `restore_library`，已存在的笔记以副本恢复或跳过） | 07, 21 |
| `learn`（`learn` 功能，默认启用，无依赖） | **通过服务器的 Learn 与 AI**（`docs/specs/api-serveur.md` §3 和 §13；屏幕 24、25、28、53）：`LearnService`（同步地址与令牌，为空时**禁用**）、`LearnCommand` → `LearnReply` 命令、`LearnRecord` 视图模型、供外壳使用的 `LearnAction` 动作；摘要 / 要点 / 操作 / 测验 / 记忆卡片 / 完形填空 /“补全我的笔记”任务（`POST /v1/ai/jobs` 然后 SSE 事件流，流中断时轮询读回，可取消），摘要与补全的笔记作为**一个文本块在一步撤销内**插入（`insert_markdown`，Markdown → nb-text 样式；若笔记自请求以来已变化则拒绝 `note_changed`），**由服务器写入的记忆卡片**进入笔记的学习牌组（服务器副本的 `Payload::Study` ops，通过同步到达：客户端绝不插入），测验会话（选择、跳过、上一个、“给我讲解”、分数、服务器会话），针对笔记或整个笔记库的讨论（线程、SSE 流、自动搜索、需批准的工具：`read_note` / `create_note` 由服务器执行，`open_note` / `start_recording` / `open_learn` 由外壳执行后返回结果，流恢复、取消、重放回合冲突、最多 4 张图像、20 MB），权益与配额（徽章、阻止），MCP 同意（`POST /v1/mcp/oauth/consent`、已连接应用、撤销），YouTube 导入，服务器端 Office 转换（`/v1/assets` 然后 `/v1/conversions`，PDF 由外壳渲染）；第 21 节目录错误以法语消息显示。`LearnTransport` 传输：原生 `http::HttpThreadTransport`（基于 `std::net` 的 HTTP/1.1 + SSE，仅 `http://`）；`fetch` 实现由 Web 外壳提供。假服务器 `learn::mock::MockLearnServer`（测试、截图） | 24, 25, 28, 53 |
| `audio`（`audio` 功能，默认启用；`audio-native` = cpal） | **音频**（`nb-audio`）：`AudioController` 包装应用**唯一的** `AudioService`（`native`：位于 `<données>/audio-streams` 的 `CpalFactory`、`SystemKeepAwake`、`RealtimePlayer`；Web 使用 `new(service)`；测试与截图使用 `synthetic`）；`AudioCommand` 命令（录制、停止、暂停 / 恢复、跳过倒计时、选择麦克风、播放 / 暂停、播放录音、定位、±10 s、拖动、速度、语音、均衡器、触摸实体 / 字符 / 点 → 定位、重命名、裁剪、拆分、合并、删除、重排、导出、预约、中断）→ `AudioReply`；`AudioRecord` 视图模型（采集、计时器、电平表、麦克风、“正在录制到…”、播放、位置、时间轴、列表、设置、回放）；ops 时间戳（`stamp` → `EditorController::set_audio_time`），笔画：落笔时的音频时间，`audio_duration` = 抬笔 − 落笔；事件：`CommitRecording`（资源进入 `nb-store`，**没有撤销条目**的 op `commit_untracked`，然后 `commit_settled`）、`Commit`（`commit_group`，可撤销）、`StoreAsset`、toast（`AudioNotice`，规范键 + 法语文本）；启动时 `recover`；回放应用于画布（`CanvasView::apply_replay`：未来的墨迹变淡或隐藏，绘制中的笔画逐步显现） | 26 |
| `transcribe`（`transcribe` 功能，**默认关闭**；原生 whisper.cpp，需要 cmake） | **转录**（`nb-transcribe`）：`TranscribeController`（`native(store, cache)`：模型位于 `<cache>/whisper`，续传位于 `<cache>/transcribe-jobs`；Web 上为 `without_engine`）；`TranscribeCommand` 命令（开始 / 取消、语言为 `auto` 或 100 种代码之一、模型、下载 / 取消 / 删除模型、基于音频**PCM 采集**的实时模式（`set_live_tap`，≈ 13 ms），以流的 Ogg 文件为回退，或仅基于文件、复制全部、转到片段 → `Seek { timeline_ms }`）；`tick`（任务事件、下载、实时）；`TranscriptViewRecord` 视图模型（每个录音一个分区：状态、进度、按分段过滤的 `mm:ss` 片段、**回放中的当前片段**；稳定的实时部分 + 临时部分；语言；模型与下载）；持久化 `transcript/<sha512>`；索引 `SearchService::set_transcript`；`transcript_hits`（找到的词的时刻）；`.ntb` 包含 `transcripts/<sha512>.json`（`write_ntb_with_transcripts`、`read_ntb_transcripts`） | 27 |
| `billing`（`billing` 功能） | **订阅与权益**：`BillingController`（最后已知权益保存在 `billing.entitlements` 设置中）；`BillingCommand` → `BillingReply`（外壳的商店与商品、托管配置、读回、购买 → `StoreAction` StoreKit 2 / Play Billing 或 Checkout URL、商店结果、Stripe 返回、恢复、管理、试用、兑换码）；`BillingView`（`PlanView`：方案、到期时间、管理、笔记与 AI 用量条、升级卡片、未激活组织；购买状态；策略）；门控 `check(Gate) → Decision`（允许、隐藏、带购买或“联系管理员”的升级提示）和 `from_error`；`managed`：外壳提供的 `ManagedConfigSource`、`Policies::effective`（MDM ∧ 组织 ∧ AI 设置） | 43, 52, `docs/mdm/` |
| `calendar`（`calendar` 功能） | **日历与会议**（`nb-calendar`）：`CalendarController`（从 `calendar.state` 设置加载）；`CalendarCommand` → `CalendarReply` 命令（Google / Microsoft 连接并给出要打开的授权 URL，返回 `dowze-note://calendar-connected`，断开连接，由服务器或客户端读取 ICS 链接，“同步”，“我没有日历”，手动事件，选择重复系列，铃铛，按天分页，“为此事件新建笔记”（按系列或课程建文件夹、日期笔记、仅一次），课程 / 课时 / 考试，提醒卡片（tick、忽略、保存、加入、不再提醒），教学大纲导入，`notify calendar_changed`）；`CalendarView` 视图（连接状态、首页状态、显示的日期、“即将到来”、分组、课程、卡片、下次唤醒、教学大纲）；通过 `take_requests` / `HttpResponse` 进行 I/O，通过 `take_notices` 发送通知；`nb_app::calendar::nb_calendar` 为外壳重新导出表单类型（`ManualEventForm`、`ClassItem`、`DateItem`） | 49, 46 §4.4, 50 |
| `net` | `AppCore` 中的日历与订阅：统一的 HTTP 请求队列（`TakeNetRequests` / `NetResponse`）、视图、`Tick` 上的提醒卡片 | 下文 |
| `i18n` | 当前语言与文本（`set_locale`、`t`、`t_args`、日期、时间、数字；`nb-i18n` crate，23 种语言） | 下文 |
| `api` | 外壳接口：`AppCore`、`Command`、`Reply`、`AppListener`、`*Record` 记录 | 下文 |

## 外壳接口（`api`）

`api::AppCore` 汇集一个笔记库及其已打开的编辑器。约定：

* **简单数据**：`LibraryRecord`、`RowRecord`、`CardRecord`、`EditorRecord`、`ToolRecord`
  只包含数字、布尔值、字符串、向量；笔记和文件夹标识符为十六进制字符串（UUID）；
  颜色为 `u32` `0xRRGGBBAA`。
* **命令**：`AppCore::dispatch(Command) -> Reply`（简单数据枚举）：
  笔记库（`CreateNote`、`RenameNote`、`TrashNote`、`MoveNote`、`ToggleFavorite`、
  `Duplicate`、`Restore`、`Purge`、`EmptyTrash`、`Search`、`CommitSearch`、`SelectCollection`），
  文件夹（`CreateOrganizer` 文件夹 / 主题 / 分隔符、`RenameFolder`、`EditFolder`
  颜色**或**表情、`DeleteFolder`、`MoveFolder` 之前 / 内部 / 之后、`ToggleExpanded`），
  演示（`SetSort`、`SetView`），编辑器（`OpenNote`、`CloseNote`、`Resize`、`SetInsets`、
  `Pointer` 简单或完整 `PointerEvent`、`UpdateEstimated`、`TapTool`、`SetColor`、
  `SetWidthStep`、`Undo`、`Redo`、`ZoomStep`、`AddPage`）。每条命令都会持久化日志。
* **触控笔输入**：`PointerSample` 携带压力、高度、方位角、**滚转**以及一个
  **估计**标识符（iOS `estimationUpdateIndex`）；`EditorController::update_estimated`
  （或 `Command::UpdateEstimated`）修正已发送采样的力 / 高度 / 方位角：
  笔画在抬笔时用最终值重放（抬笔后到达的修正会被拒绝）。当 `nb-ink` 暴露 `StrokeBuilder::update_sample` 时，实时预览
  也会跟随修正。
* **内容边距**：`Insets`（停靠的工具箱、安全区域）通过 `resize_with_insets` /
  `set_insets` / `Command::SetInsets`：适应宽度、顶部边距下方 32 px 的打开位置以及
  滚动边界都会考虑它们。
* **通知**：`AppListener`（`library_changed`、`editor_changed`），`Send + Sync`。不经过命令的内容
  （详细视图、`CanvasView`）从 `core.lib` /
  `core.editors` 读取；`AppCore::editing_text_geometry(handle)` 给出正在编辑的文本块。
* **画布**：不在此接口内；原生外壳在其 GPU 表面
  （`CAMetalLayer` / `SurfaceView`）上使用它获得的 `wgpu::Device` 创建 `canvas::CanvasView`，并
  在每一帧用面板的 `EditorController` 调用 `render`。丰富的触控笔输入
  （合并、预测、高度、方位角）通过 `EditorController::pointer` 以完整的
  `PointerEvent` 传递。

采用“100 % Rust”决策（ADR-001）后，外壳直接用 Rust 调用 `AppCore`：
不需要 UniFFI 绑定。类型保持为简单数据（`serde`），供
Web 外壳（`wasm-bindgen`）以及可能的 Android `jni` 桥接使用。

## 编辑命令（`commands`）

实体标识符为文本 `"site:compteur"`（`entity_key`、`parse_entity_key`）；坐标为
视图逻辑像素；颜色为 `0xRRGGBBAA`；枚举为 `u8`，并在
每个变体上注释。

| 类别 | 命令 |
|---|---|
| 输入、视图 | `Pointer { event }`（→ `Effect`）、`Resize`、`SetInsets`、`UpdateEstimated`、`ZoomSet`、`ZoomStep`、`ZoomReset`、`ZoomBy`、`Scroll`、`Undo`、`Redo` |
| 选择 | `SelectAll`（→ `Effect`）、`ClearSelection`、`Cut`、`Copy`、`Paste { at }`（→ `Effect`）、`Duplicate`、`Delete`、`Recolor`、`Restyle { width, stroke }`、`Group`、`Ungroup`、`ZOrder { op }`（最前、上移、下移、最后）、`Lock`、`UnlockPage`（→ `Index`） |
| 图像 | `InsertImage { bytes, name, at }`（→ `Created`，需要存储）、`BeginCrop`、`CommitCrop`、`CancelCrop`、`ResetCrop`、`RotateImage`、`FlipImage` |
| 页面 | `GoToPage`、`PageStep`、`AddPage { after }`（→ `Index`）、`DeletePage`、`DuplicatePage`、`MovePage`、`RotatePage`、`ToggleBookmark`、`SetPaper { page, paper, size }`、`SetLayout` |
| 工具 | `TapTool`（→ `Effect`，字段 `tap`：0 已激活，1 托盘，2 切换，3 未知）、`ActivateTool { kind }`、`ToggleRuler`、`ToggleZoomView`、`SetColor`（也会重新着色选区）、`SetWidthStep`、`SetStroke`、`SetStabilization`、`SetEraser`、`SetSelectMode`、`SetShape`、`AddPreset`、`ApplyPreset`、`RemovePreset`、`SetDock`（上、下、左、右、自由）、`CustomiseBegin` / `Move` / `Duplicate` / `Hide` / `Unhide` / `Done` |
| 文本 | `SetText`、`TextFocus { id }`（`"site:compteur"` 或 `"body"`）、`TextDone`、`TextEnd`、`FormatText { id, start, end, op, value, rgba }`（若正在编辑该字段，则作用于会话的选区）、`TextKey { key, shift, alt, ctrl, meta }`、`TextInsert`、`TextPreedit { text, cursor }`、`TextCommitPreedit`、`TextCancelPreedit`、`TextSetSelection`、`TextCopy`、`TextCut`、`TextPaste { plain, html, match_style }`、`TextSetLink`、`TextRemoveLink`、`TextLinkRequest`、`LinkAt { x, y }` |
| 搜索 | `Find { query, case_sensitive, whole_word }`、`FindStep { dir }`、`ReplaceCurrent`、`ReplaceAll`、`FindClose` |
| 表格、公式 | `InsertTable { rows, cols, at }`（→ `Created`，第一个单元格进入编辑）、`TableOp { op }`（下方 / 上方插入行、右侧 / 左侧插入列、删除、表头）、`InsertMath { latex, at }`（→ `Created`）、`SetMathLatex { id, latex }` |
| 笔记 | `SetTitle { title }`（`AppCore` 也会更新笔记库）、`Title`（→ `Title { title }`） |
| 模板 | `InsertTemplate { id, size, landscape, accent, page }`（→ `Index`；`page` 缺省 = 末尾的新页面，否则为该页面的背景；需要 PDF 服务：`apply_services`） |
| 贴纸 | `SaveSticker { name }`（→ `Created { id }`，需要存储）、`InsertSticker { id, at }`（→ `Effect`） |
| 图像 → 墨迹 | `InsertImageAsInk { bytes, at, max_side, color }`（→ `Effect`，选中的笔画）、`ConvertImageToInk`（选中的图像替换为其笔画，→ `Effect`） |
| 页面图像 | `ExportPageImages { format, quality, scale, pages }`（→ `Files`；PNG 或 JPEG；需要 PDF 服务） |
| 缩略图 | `ThumbnailsDue`（→ `Thumbnails { note, pages: [{ index, page, revision }] }`：外壳使用 `CanvasView::begin_thumbnail`——`ThumbnailArea::Note` 或 `Page(i)`——进行渲染，然后通过 `Command::StoreThumbnail` 返回笔记缩略图） |

回复：`Ok`、`Effect(EffectRecord)`（内容已修改、新文本框、选择菜单、
选区已变化、选区在视图中的标识符和框、仅图像被选中、正在进行
裁剪、`TapTool` 的 `tap`）、`Created { id }`、`Index { value }`、
`Title { title }`、`Files(Vec<ExportFile>)`、`Thumbnails(ThumbnailsRecord)`、
`Text(TextRecord)`（已修改、待写入剪贴板——文本和 HTML——、请求粘贴、待打开的
链接、链接弹出层、打开搜索、编辑结束、搜索匹配项）、
`Error { message }`。`AppCore` 的 `Command::Pointer` 和 `Command::PointerEvent` 也返回
`Reply::Effect`（带 `open_link` 和 `text_editing`：外壳聚焦其键盘输入源），
`Command::TapTool` 亦然（字段 `tap`；`Reply::Tap` 已不存在）。

调用：`EditorController::apply`（无存储）、`apply_with`（存储：图像、
贴纸、选中图像 → 墨迹）以及 `apply_services`（存储 + PDF 服务：模板、
页面图像）——`AppCore::dispatch(Command::Edit)` 经过 `apply_services`，桌面外壳
也是如此。

### 为 iOS 和 Web 外壳新增的变体

| `Command`（笔记库） | 回复 |
|---|---|
| `TemplateCatalog` | `Templates(Vec<TemplateRecord { id, name, category }>)` |
| `TemplatePreview { id, size, landscape, accent, width }` | `File`（PNG） |
| `Stickers` | `Stickers(Vec<StickerRecord { id, name, created, width, height, thumb_png }>)` |
| `RenameSticker { id, name }`, `DeleteSticker { id }`, `SetStickerThumbnail { id, png }` | `Ok` / `Error` |
| `NoteThumbnail { id }` | `File`（已保存的 PNG）或 `Error` |
| `StoreThumbnail { handle, png }` | `Ok`（外壳渲染的缩略图；将计数器归零） |
| `TapTool { handle, tool }` | `Effect`（字段 `tap`） |
| `Edit { handle, cmd }`，搭配 `SetTitle`、`Title`、`InsertTemplate`、`SaveSticker`、`InsertSticker`、`InsertImageAsInk`、`ConvertImageToInk`、`ExportPageImages`、`ThumbnailsDue` | 见上表 |

`Reply` 新增 `Files`、`Title`、`Thumbnails`、`Templates`、`Stickers`；`Reply::Tap` 已移除。

文本的外壳循环：文本工具打开会话（`text_editing` 效果）；
外壳在插入符上保留一个不可见的输入字段（`TextUi::caret`）作为
键盘 / IME 输入源，并发送 `TextKey`（非文本按键和快捷键）、`TextInsert`（已确认
字符）和 `TextPreedit`（组合中文本）；文本、插入符、选区和组合文本
由画布绘制。`EditorController::text_keys_apple` 选择约定（⌘ 或
Ctrl）；在 macOS 上，Slint 将 ⌘ 作为“control”传递：外壳会交换它们。

规则：选择（套索、矩形、全选）会选中墨迹、形状、图像块和
文本；选中组内成员会选中整个组；锁定的元素既不可选中也不可擦除
（“解锁页面”会恢复）；Z 顺序变化会重新编号画布深度。裁剪时在保留区域外
将整幅图像变淡显示；触摸区域外则应用裁剪。

## 转录：接入外壳

`AppCore::enable_transcribe(controller, stream_dir)`：原生
`TranscribeController::native(&store, <cache de l'app>)`——whisper 模型**在首次使用时下载**到 `<cache>/whisper`（绝不放进应用包）；Web
`TranscribeController::without_engine(&store)`（服务器引擎，`insert_transcript`）。`stream_dir`
= 正在写入的音频流所在文件夹（`<données>/audio-streams`，实时模式的回退）。
`Command::Tick` 调用 `tick`（任务、下载、实时），并且在字幕启用时，**在采集开始时启动实时模式**（使用音频的 PCM 采集 `subscribe_pcm(
DEFAULT_TAP_CAPACITY)`，若采集不可用则回退到 Ogg 文件），然后在结束时停止，并将其附加到最后一次录音（之后的事后转录会替换它）。
为 iOS 和 Web 添加的变体：

| 命令 | 回复 | 作用 |
|---|---|---|
| `Transcribe { handle, cmd: TranscribeCommand::Start { recording } }` / `Cancel { recording }` | `Transcribe(Ok)` | 对一次录音（`"site:compteur"`）进行事后转录 |
| `Transcribe { cmd: SetLanguage { code } }`（`auto` 或语言代码）/ `SetModel { id }` | `Transcribe(Ok \| Error)` | 语言（默认：自动检测）、模型 |
| `Transcribe { cmd: DownloadModel { id } }` / `CancelDownload { id }` / `DeleteModel { id }` | `Transcribe(Ok)` | 可续传下载，进度在 `models[].progress` |
| `Transcribe { cmd: StartLive { stream_dir } }` / `StopLive { recording }` | `Transcribe(Ok)` | 手动实时（`stream_dir` 为空：使用 `enable_transcribe` 的）；PCM 采集由 `AppCore` 接入 |
| `Transcribe { cmd: CopyAll }` | `Transcribe(Text)` | 笔记所有转录的文本 |
| `Transcribe { cmd: SeekTo { recording, file_ms } }` | `Transcribe(Seek { timeline_ms })` | 转到片段，然后 `Audio(Seek { ms })` |
| `SetLiveCaptions { enabled }` | `Ok` | 采集期间的实时字幕（`dowzeNote.transcribe.live`） |
| `TranscriptHits { handle, query }` | `TranscriptHits(Vec<TranscriptHitRecord>)` | 找到的片段：录音、文件毫秒数、**词在时间轴上的位置**、文本 |

视图：`AppCore::transcript_record(handle)` → `TranscriptViewRecord`（分区、片段、
`current` = 回放中的当前片段、`live` = 稳定文本 + 临时尾部、
语言、带大小和进度的模型）。

## 会议音频（麦克风 + 电脑系统声音）

`AudioCommand::SetSources { sources }`（0 麦克风，1 电脑系统声音，2 两者；会记住）、
`SetMix { mic_gain_db, system_gain_db, headphones }`（使用耳机：不对麦克风衰减，
`duck_db` 0；否则默认衰减以防止回声；会记住）、`SystemAudioStatus` 和
`RequestSystemAudioPermission`（回复 `AudioReply::SystemAudio(SystemAudioRecord)`：引擎、
权限 0 已授予 / 1 已拒绝 / 2 从未请求 / 3 无法验证 / 4 不可用、
要打开的系统设置 `settings_url`）。`AudioRecord` 携带 `sources`、`mic_level`、
`system_level`、`mix`（增益、耳机、对齐、漂移）和 `system_audio`。当电脑系统声音缺失时显示通知
`errorRecordingNoSystemAudioTitle`（采集仅用麦克风继续）。在 Web、iPad 和 iPhone 上，只有麦克风
（`permission` 4）。

## 接入点：转录与识别

cargo 功能 `transcribe`（音频转录，whisper）和 `recognize`（手写、OCR、数学；通过 `plot` 支持图形）不在默认集合中，携带相应代理的模块。外壳从
`nb_app::features`（`TRANSCRIBE`、`RECOGNIZE`、`MATH`、`AUDIO`、`list()`）读取它们的可用性，并将条目置灰。
`EditCommand::ConvertSelection { target: ConvertTarget::{Text, Latex, Graph} }` 已经存在，在 `recognize` 提供其
模块之前回复 `Error { message: "fonction non disponible" }`（测试
`convert_selection_hook_is_disabled_without_recognize`）。

### 识别与图形（`recognize`、`plot`）

模块 `recognize`（`nb-recognize`）和 `graph`（`nb-plot`），增量添加，不在默认集合中：

* `recognize::RecognitionService`：由外壳提供的手写与数学引擎
  （`set_backend`：使用 `recognize-vision` 的 Vision、使用 `recognize-windows` 的 Windows Ink、使用 `recognize-onnx` 的 TrOCR；
  `set_math_backend`：使用 `recognize-onnx` 的 Pix2Text MFR），
  `convert_selection_to_text` / `convert_selection_to_math`（一步撤销，
  删除墨迹，数学保留颜色），全局和按笔记的语言（`RecognizeCommand`，
  `recognize/settings` 设置），后台索引（`on_editor` 然后在空闲时 `pump`：
  一次一页，将词 + 笔画标识符发送到 `SearchService::set_handwriting`，
  状态 `recognize/index`），`ocr_page`（没有文本层的页面 → `SearchService::set_page_text`）。
* `recognize::install(service)` 将服务挂接到
  `EditCommand::ConvertSelection { target }`（块或组的回复 `Created { id }`）。
* `graph`：图形是**模型实体**（`EntityBody::Graph`，ops `CreateGraph` /
  `ModifyGraphs`）：`insert_graph`（“放置”）、`graph_spec` + `update_graph`（“修改”，
  仅修改的字段）、`graph_at`、`GraphCommand` / `apply`；选择、移动、
  复制和撤销与块相同；放置的**旋转**在渲染、命中测试
  （`graph_at`，逆坐标系）和 PDF 导出（`nb-pdf`）中都会保持；由 `nb-render::graph` 使用
  `nb-text` 标签渲染。`graph_from_selection` / `insert_graph_from_selection`：“转换 → 图形”。
  专用模块之外的补充：`EditorController::selectables` 中的
  `EntityBody::Graph` 分支，以及 `CanvasView::entity_mesh` 中的一个分支（`plot` 功能）。
* OCR：`RecognitionService::set_ocr_backend`（`nb_recognize::backends::default_ocr`：Apple 上使用 Vision，
  其他平台使用 PP-OCRv5，ocrs 作为回退）和 `ocr_into_search`。TrOCR 仅在
  `recognize-trocr-research` 下可用（研究用途，绝不出现在发布版本中）。

* **模型**（`recognize_models`）：包 `ppocr`（PP-OCRv5：Apple 之外的默认 OCR 和
  手写回退，30 MB，Apache-2.0）、`mfr`（Pix2Text MFR：转换 → LaTeX，**120 MB，按需**，
  MIT）、`ocrs`（12 MB）；大小与 SHA-256 指纹（`nb-recognize/models.sha256`）、
  `ModelStore`（应用缓存文件夹、状态、删除）、`ModelDownloads`
  （`recognize-download` 功能：每个包一个线程，`.part` 续传、校验、
  取消；`DOWZE_NOTE_MODELS_SRC` 复制本地文件夹，`DOWZE_NOTE_MODELS_BASE` 托管
  Dowze Note 的产物）。**绝不内嵌**在应用中；从不提供 TrOCR。
  `platform_backends`：Apple 上使用 Vision（`recognize-vision`），否则若包已就绪则使用 PP-OCRv5；
  若 `mfr` 已就绪则使用 Pix2Text（`recognize-onnx`）。
* **后台线程**（`recognize_worker`，原生）：引擎**在**线程内构建；
  `RecognitionService::pump_worker` 在空闲时一次交予一个任务（显示笔记的手写，
  然后是队列中的 PDF 页面和图像），结果由 `apply_worker` 送入索引和
  搜索。PDF：**文本层**按原样索引（框换算为笔记页面的 pt），否则对以 2 px/pt 渲染的页面进行 OCR；
  插入的图像：OCR。已读取的页面会被记住（`recognize/ocr-done`）。`queue_note_ocr` 将
  笔记的 PDF 背景和图像排队。
* **`RecognitionRuntime`**（原生）：模型文件夹、下载、后台线程、已安装的服务、
  空闲时持久化（10 s）；`tick(now, éditeur affiché, recherche, stockage)`
  在包到达后立即挂接引擎。`AppCore::enable_recognition(dossier)` 启用它，
  `Command::Tick` 驱动它。
* **命令**（所有外壳，`AppCore::dispatch`）：
  * `Command::Recognize { handle, cmd: RecognizeCommand }`：`ConvertToText`、`ConvertToMath`、
    `SetNoteLanguage(Option<tag>)`（带 `handle`）；`SetDefaultLanguage(tag)`、
    `SetMathConversion(bool)`、`SetIndexing(bool)`（可带或不带 `handle`）→ `Created { id }` /
    `Ok` / `Error`；
  * `Command::RecognitionModel { pack, action }`（`ppocr`、`mfr`、`ocrs`；0 下载，
    1 取消，2 删除）；
  * `Command::RecognitionStatus { handle }` → `Reply::Recognition(RecognitionRecord)`：引擎、
    可用的数学与 OCR、全局与笔记语言、23 种语言（可用于该
    引擎）、设置、已索引 / 待处理 / 失败的页面、待读取的页面、包（大小、状态
    0 不存在 · 1 下载中 · 2 就绪 · 3 失败、进度、错误）；
  * `EditCommand::ConvertSelection { target: Text | Latex | Graph }`（未变）；
  * 图形（`plot` 功能）：`InsertGraph { spec, page, origin }` → `Created { id }`、
    `UpdateGraph { id, spec }`、`GraphOf { id }`（`None`：选中的图形）、
    `PreviewGraph { spec }`（不修改任何内容的预览）、`GraphFromSelection`（从
    手写中读取参数 + 建议位置）、`RotateGraph { clockwise }` → `EditReply::Graph(GraphRecord)` /
    `Reply::Graph`：参数（`nb_plot::GraphSpec`，重新导出为 `nb_app::graph::nb_plot`）、
    表达式错误、预览（SVG 路径 `M … L …` 和颜色 `0xRRGGBBAA`，图形坐标系
    以 pt 计）、标签、关键点（`kind` 0 根 · 1 最小值 · 2 最大值 ·
    3 交点）、建议位置；`EffectRecord::single_graph`。

测试：`cargo test -p nb-app --features recognize,plot,recognize-download`（假引擎，
无模型或网络：转换、从手写得到图形、图形命令、后台线程
——手写被索引，然后图像被读取并被搜索找到，不重复读取——、
目录与指纹、指纹错误时拒绝本地复制、`dispatch`）。

## 每台设备一个副本

* **第一页**：在笔记的**本地创建**时写入
  （`LibraryController::create_note` → `editor::first_page_ops`），绝不在打开时写入。打开
  空笔记（在其他设备创建、共享、尚未收到）不写入任何内容：两台设备
  不再各自添加自己的页面。仍为空的笔记在第一次出现内容时获得页面
  （`EditorController::ensure_page`，无撤销条目）；唯一剩余情况：两台
  设备在彼此交换任何内容之前都写入了同一篇空笔记。
* **笔记的多个视图**（面板、窗口、同一笔记的两个 `OpenNote`）：每篇笔记
  在设备上只有一个站点，即第一个视图的站点（或服务器副本）；
  每个视图保留自己的 `EditorController`（视图、工具、选区、**视图专属
  撤销**），并且每条命令后立即将新的 ops 交给其他视图
  （`take_view_ops` / `receive_from_view`，由 `AppCore::dispatch` 和桌面
  外壳在每次操作后调用），先于任何其他本地 op：站点的序号保持
  连续，每个 op 只写入和发送一次。`AppCore::views_of(id)` 给出
  笔记的句柄。只要另一个视图仍在显示，关闭视图会让笔记保持打开以进行同步；
  副本变更（`Resited`）会在同一站点上重新打开所有视图。

## 共享笔记库与待到达的资源

* `Collection::Shared`（侧边栏的 `shared` 行，`Command::SelectCollection { id:
  "shared" }`）：由同步创建的 `SharedWithMe` 空间中的笔记；只有存在时
  才显示该行。`Collection::from_id` 为所有外壳转换行标识符。
  `LibraryStore::shared_workspaces` 列出这些空间。标题：键
  `library-shared-with-me`（键尚未进入目录时使用法语回退文本）。
* `CanvasView::assets_arrived()`：在缺失资源
  （`EditorRecord::missing_assets`）到达时调用——重新向资源源请求图像，并
  重建页面背景。
* `TranscribeController::take_finished()`：其事中转录刚刚完成的
  笔记（系统通知“转录完成”）。

## 目标与传输

* **wasm32**：`cargo check -p nb-app --target wasm32-unknown-unknown` 通过（默认
  功能）。通过 `store::local::LocalServer` 存储（每个标签页一个 `MemStore`）：外壳
  填充存储（`replace_store`，加载 IndexedDB），在每次写入后接收回调
  （`set_on_write`），并取回修改过的行（`take_changes`，若写入
  失败则 `remark`）；标签页之间的广播通过 `set_on_publish` / `deliver`。每帧通过
  `begin_thumbnail` + `Readback::try_take` 生成缩略图；PDF 背景通过
  `PdfService::pump_backgrounds(n)` 泵送（例如 `requestIdleCallback`）。
* **为什么使用同步存储 trait**（决策）：控制器以微秒级读取内存存储（本地
  SQLite、`MemStore`）；`async` 接口会让所有屏幕变重却没有收益。慢速持久化已经
  不在关键路径上：原生使用写线程，Web 使用变更
  队列（`take_changes`），可原样传给写入 IndexedDB 的 worker。该队列充当
  命令队列；不打算提供 `async` trait。
* **阶段 2 引擎命令**（所有外壳）：
  * `Command::SearchLibrary { query, limit }` → `Reply::Search(Vec<SearchHitView>)`；视图
    搜索（`Search { query }`）也会给出 `NoteCard::snippets`。
  * `Command::ExportLibrary` → `Reply::File`；`Command::RestoreLibrary { bytes, skip_existing }`
    → `Reply::Restored`。
  * `Command::SyncConfigure { url, token }`、`SyncStatus` → `Reply::Sync(SyncRecord)`、
    `SyncFlush`；`Command::Tick { now_ms }`（≈ 每秒 4 次）推进
    同步（将事件应用于打开的笔记）以及空闲时的搜索；
    `AppCore::set_sync_transport` 接入传输。
  * `EditCommand::Study*`（`StudyDecks`、`StudyCards`、`StudyCreateDeck`、`StudyRenameDeck`、
    `StudyDeleteDeck`、`StudyAddCard`、`StudyEditCard`、`StudySuspendCard`、`StudyDeleteCard`、
    `StudyImport`、`StudyExportCsv`、`StudyStart`、`StudyReveal`、`StudyRate`、`StudyEnd`）→
    `EditReply::Study(StudyView)` / `Created` / `File`；`EditCommand::ExportText { format }` →
    `File`；`EditCommand::ImportImagesAsPages { files, after }`（通过 `apply_with`）。
  * **只读**笔记（访问权限被移除）：`EditorController::read_only`；仅允许查看、
    导航、复制、搜索、复习和导出。
  * 打开笔记（`OpenNote`）：建立索引、订阅同步；关闭：
    ops 建立索引并推送；每条命令后：`flush`、索引，若写入了 ops 则
    `Flush`。
* **缩略图**：笔记（关闭时以及每写入 `THUMBNAIL_EVERY_OPS` = 40 个 ops 时：
  `EditorController::thumbnail_due` / `thumbnail_saved`）以及每个页面
  （`ThumbnailArea::Page(i)`，页面管理器）。

## 音频：接入外壳

整个应用只有一个实例：`AppCore::enable_audio(controller)`（或像桌面端那样，各窗口共享一个
`AudioController`）。在采集或回放期间每帧（否则 ≈ 每秒 4 次）：调用
`Command::Tick`（或 `AudioController::tick`）；视图为
`EditorRecord::audio` / `AppCore::audio_record`；画布通过
`AudioController::render_replay(ed, canvas)` 接收回放。命令通过
`Command::Audio { handle, cmd }` 发送。在退出、删除笔记或切换笔记之前：
`AudioCommand::Guard`（`AppCore` 已经会拒绝删除正在录制的笔记以及正在写入音频时
打开笔记）。

* **macOS / 桌面端**：在首次录制前**异步**请求麦克风访问权限
  （`AVCaptureDevice requestAccessForMediaType:`；否则 cpal 会阻塞在系统提示上）；
  在 `Info.plist` 中设置 `NSMicrophoneUsageDescription`。
* **iPad / iPhone（由 Rust 驱动的 UIKit）**：`UIBackgroundModes` = `audio`（采集在后台
  继续）以及 `Info.plist` 中的 `NSMicrophoneUsageDescription`；通过
  `AudioCommand::Interruption`（→ `handle_interruption`）转发 `AVAudioSession`
  通知（`interruptionNotification`、`routeChangeNotification`、麦克风被静音、进入后台）；
  `AudioController::native`（cpal）在 iOS 上同样适用。
* **Web**：使用 `WebFactory`（AudioWorklet 采集，纯 Rust Opus）和
  `ManualPlayer`（由 WebAudio 回调渲染）构建服务，传给 `AudioController::new`；**等待
  `WebMicCapture::open()`**（`getUserMedia` promise），然后 `WebFactory::provide`，再执行
  `AudioCommand::Record`；将流的分片存入 IndexedDB（关闭标签页后
  恢复）；切换麦克风通过新的 `getUserMedia` 进行。

## Learn 与 AI：接入外壳

* **命令**：`Command::Learn { handle, cmd }`（回复 `Reply::Learn(LearnReply)`）；对于
  `StartJob`（文本指纹、词数）和 `InsertResult`，`handle` 给出打开的笔记。
  视图模型：`AppCore::learn_record(handle)`；动作：`take_learn_actions()`；toast：
  `take_learn_notices()`。`Command::Tick` 时钟读取响应；`SyncConfigure` 也会设置
  AI 服务器。
* **`LearnCommand` 变体**：`Refresh`、`StartJob { note_id, kind, length, count,
  difficulty, language }`、`CancelJob`、`LoadStudy`、`InsertResult { kind, force }`、`QuizStart`、
  `QuizAnswer { choice }`、`QuizSkip`、`QuizPrevious`、`QuizNext`、`QuizExplain`、`QuizRestart`、
  `QuizClose`、`ChatOpen { note_id }`（`None` = 笔记库）、`ChatThreads`、`ChatSelect`、
  `ChatDelete`、`ChatAttach { bytes, name }`、`ChatRemoveAttachment`、`ChatSend { text,
  selection }`、`ChatAnswerTool { tool_call_id, approve }`、`ChatToolResult { tool_call_id, ok,
  text }`、`ChatCancel`、`ChatRetry`、`McpOpen { link }`、`McpAnswer { approve, allow_write }`、
  `McpClose`、`ConnectedApps`、`RevokeApp`、`YoutubeImport { url, language }`、`ConvertOffice {
  note_id, bytes, file_name }`、`ReportAnswer { target: ReportTarget::Chat | Job, id, turn_index,
  reason, comment }`。
* **举报回复**（`ReportAnswer`，`POST /v1/ai/reports`）：`reason` ∈
  `REPORT_REASONS`（`inaccurate`、`harmful`、`offensive`、`sexual`、`self_harm`、`privacy`、
  `copyright`、`other`；标签 `report_reason_label`），可选评论（≤ 1 000
  字符）。聊天：`id` = 线程（空：打开的线程），`turn_index` = **`ChatMessageRecord:: turn_index`**，
  即服务器端的回合序号——绝不是消息在列表中的位置（一旦有工具回合就会
  不一致）。任务：`id` = `JobRecord::job_id`。结果在
  `LearnRecord::report` 中（`ReportState`：`Sending`、`Sent` (201)、`AlreadyReported` (200)、
  `Failed`：`rate_limited` (429)“举报过多”、`not_found` (404)、`invalid_request`
  (400)）以及一个 toast。
* **动作**（`LearnAction`）：`RunTool`（外壳执行获准的工具：打开笔记、
  开始录制、打开学习，然后 `ChatToolResult`）、`OpenUrl`（MCP 同意的返回）、
  `PdfReady`（已转换的待插入 PDF）、`NoteCreated`（服务器端创建的笔记，
  通过同步到达）。
* **Web**：用 `fetch` 实现 `LearnTransport`（SSE 使用流式正文；`EventSource`
  不发送 `Authorization` 请求头），并通过 `AppCore::learn.set_transport` 传入。
* **真实服务器**：`scripts/learn-it.sh` 创建一个一次性数据库，启动 `dowze-note-server`（`unlimited`
  方案、演示提供商），创建一个账户和一篇笔记，然后运行被忽略的测试
  `learn::tests::real_server_learn_and_chat`（权益、流式讨论、线程、任务以及
  `input_too_short` / `transcript_missing` 错误）。

## 日历与订阅：接入外壳（`net`）

日历和订阅的无 I/O 控制器位于 `AppCore` 中（`calendar` 和
`billing` 字段，首次使用时创建）；所有外壳以相同方式驱动它们，
不自行调用服务器。

| 新增（增量） | 作用 |
|---|---|
| `Command::Calendar(CalendarCommand)`（`calendar` 功能） | 任何日历命令 → `Reply::Calendar(CalendarReply)` |
| `Command::Billing(BillingCommand)`（`billing` 功能） | 任何订阅命令 → `Reply::Billing(BillingReply)` |
| `Command::TakeNetRequests` | → `Reply::NetRequests(Vec<NetRequestRecord>)`：两个控制器待处理的 HTTP 请求（也有 `AppCore::take_net_requests()`） |
| `Command::NetResponse { id, status, body, content_type }` | 请求的响应（`status = 0`：网络失败）→ 相关控制器的 `Reply::Calendar` 或 `Reply::Billing` |
| `Reply::Calendar(..)`、`Reply::Billing(..)`、`Reply::NetRequests(..)` | 上述回复 |
| `AppCore::calendar_view(now)`、`take_calendar_notices()` | 日历视图与通知 |
| `AppCore::billing_view(now)` | 方案视图，**由核心统计的已拥有笔记数** |
| `AppCore::billing_check(gate)` | 访问决策；`Gate::CreateNotes` / `RestoreNotes` 的 `owned` 由核心填充 |
| `AppCore::owned_note_count()`、`LibraryController::owned_note_count()` | 私有空间中的笔记，包括回收站（与服务器相同的规则） |
| `StoreResult::AppStoreTransaction { transaction_id }` | StoreKit 1：`SKPaymentTransaction` 标识符；核心调用 `POST /v1/billing/apple/transactions`（调用期间显示“正在验证…”） |
| `BillingCommand::RestoreAppleTransactions { transaction_ids }` | StoreKit 1：`restoreCompletedTransactions` → 一次 `POST /v1/billing/restore`（`apple_transaction_ids`，去重） |

外壳循环：

1. `SyncConfigure { url, token }` 也会启用两个控制器对服务器的请求（URL 非空）。
   `Command::Billing(SetStore { .. })` 声明商店；若它在连接之后到达，则此时请求账户令牌
   （`appAccountToken` / `obfuscatedAccountId`）。
2. 每条命令之后以及每个 `Tick`：`TakeNetRequests`。每个 `NetRequestRecord` 携带
   `method`、`path`（相对于同步 URL，带 `Authorization: Bearer <jeton>`）、
   `body`、`content_type` 和 `external`（ICS 订阅源的绝对 URL：不带令牌，最多 5 次 https 重定向，
   20 s，5 MB）。
3. 通过 `NetResponse` 返回每个响应；重新读取 `calendar_view` / `billing_view`。
4. `Tick` 在到期时重放提醒卡片（`ReminderTick`，最多每 30 s）：外壳无需再调用它。

创建笔记或文件夹的日历命令（`NewNoteForEvent`、
`CourseFolder`、`ReminderRecord`、`SyllabusSubmit`、`AddCourse`）与其他命令一样经过笔记库
同步，并通知 `library_changed`。

## 外壳的隐藏输入字段（`ime`）

外壳使用 `nb-text` 绘制笔记文本，不显示
键盘写入的系统字段。**不要在输入每个字符后清空该字段**：Gboard、日文
和中文 IME、macOS 的重音菜单以及听写会返回或重写字段内容
（“BonjourOnjour”）。保留字段文本和一份镜像（文本、插入符），然后在每次变化时：

1. `nb_app::ime::ime_diff(ancien, nouveau, ancien_curseur, nouveau_curseur) -> ImeEdit`——**字符**
   序号；在此之前转换：`char_index(s, octets)`（Slint、winit、UTF-8）或
   `char_index_utf16(s, unités)`（Android `InputConnection`、iOS `UITextInput`）；
2. `EditCommand::TextImeEdit { move_before, delete_before, delete_after, insert, move_after }`
   在正在编辑区域的插入符周围重放该修改（纯插入会像键入一样替换
   选区；正在进行的 IME 组合由插入的文本确认）；
3. 当笔记的插入符以其他方式移动（单击、方向键、
   其他字段）以及超过 `ime::MAX_FIELD`（400）个字符时，在词边界处清空字段（和镜像）。

差异尽可能小（公共前缀与后缀；前缀以两个插入符中较小者为界，以便“aa” → “aaa” 在插入符处插入）：变化区域之外的文本不会被
重写，并保留其样式。`ime::apply` 在字符串上重放一个 `ImeEdit`
（镜像、测试）。测试：插入、退格、词中修正、重音菜单、
替换一段的听写、表情与组合字符、无事可做；以及在编辑器上
（`text_edit::tests::ime_field_diff_replayed_on_the_note`）。

## 本地化（`i18n`，`nb-i18n` crate）

供外壳使用的 API（`nb_app::i18n`）：

```rust
nb_app::i18n::set_locale("fr-CA");          // → "fr"（协商：zh-TW → zh-Hant，no → nb，iw → he…）
nb_app::i18n::t("library-untitled-note");   // "Note sans titre"
nb_app::i18n::t_args("relative-minutes-ago", &[("count", 5.into())]);
nb_app::i18n::is_rtl();                     // ar, he
nb_app::i18n::format_date(2026, 11, 13, 5, DateStyle::Long);  // « 13 nov. 2026 » / « Nov 13, 2026 »
nb_app::i18n::format_time(14, 5);           // « 14:05 » / « 2:05 PM »
nb_app::i18n::format_relative(-7_200_000);  // « il y a 2 heures »
nb_app::i18n::format_number(1234.5, 1);     // « 1 234,5 »
```

* 在启动时（系统语言）以及每次更改时调用 `set_locale`，**先于**重新读取
  视图：视图模型文本按当前语言按需生成。回退
  链：请求的语言 → 英语 → 法语；缺失的键返回键
  本身（可见，绝不为空）。23 种语言；只有 `fr` 和 `en` 经过审校，其他是
  机器翻译的草稿（每个 `.ftl` 的头部）。
* **“shell”命名空间**（`engine/crates/nb-i18n/locales/shell/<langue>.ftl`，23 种语言，`nb-i18n` 的 `shell`
  功能，默认启用）：外壳特有的文本（目前是 iOS 外壳的 676 个
  键：`ios-*`、`auth-*`、`account-*`、`consent-*`、`report-*`…），与核心加载在
  同一束中：`nb_app::i18n::t("ios-…")` 以相同的
  回退链找到它们。在 `shell/fr.ftl` **和** `shell/en.ftl` 中添加自己的键（外壳或
  屏幕前缀，绝不是核心键），然后添加其余 21 种语言；测试
  `shell_catalogs_cover_every_locale_without_overlap` 会校验这一点。供外壳使用的
  `shell_keys`、`shell_coverage`。体积：每个二进制约 876 KB 文本（压缩后约 247 KB）。
* **运行时目录（Web）**：nb-app 的 `i18n-runtime` 功能（→ `nb-i18n/runtime-only`）：
  不内置任何目录（wasm 模块 ≈ 精简 414 KB gzip）。外壳获取
  文件并交给核心：
  1. `engine/crates/nb-i18n/tools/export-catalogs.sh <dossier servi>` 复制 `core/<langue>.ftl`、
     `shell/<langue>.ftl` 和 `manifest.json`（用于缓存的指纹）；
  2. `let tag = nb_app::i18n::set_locale(navigator_language);` 然后，对
     `nb_app::i18n::needed_catalogs(tag)` 的每个 `(langue, espace)`（语言、`en`、`fr`；命名空间 `core` 和 `shell`），
     调用 `fetch("<dossier>/<espace>/<langue>.ftl")` 和
     `nb_app::i18n::add_catalog(langue, espace, &texte)?`（已校验文本，立即重新加载全局
     语言）；
  3. `nb_app::i18n::catalog_state()`：`Missing`（未加载任何内容：`t` 返回键，显示
     加载状态）、`Partial { missing }`、`Ready`；`loaded_catalogs()`、
     `I18n::loaded_locales()`。切换语言：先 `set_locale`，再调用 `needed_catalogs`。
  没有该功能时（原生，默认），一切不变。在原生开发环境中使用
  `--all-features` 时，仓库文件按需读取，以保持测试有效。
* 键是**我们自己的**（`library-*`、`calendar-*`、`billing-*`、`paywall-*`、`ai-*`…），
  位于 `engine/crates/nb-i18n/locales/<langue>.ftl`（Fluent）。外壳可以在其中以相同的屏幕前缀添加自己的界面字符串，写入 `fr.ftl` **和** `en.ftl`
  （测试 `every_key_exists_in_every_locale` 会报告缺失的其他语言）。
* 音频 toast 保留其规范键（`AudioNotice::key`）；
  `nb_app::i18n::audio_notice_text(key, args)` 给出当前语言的文本。

迁移（机械性，外壳的签名不变）：

| 变更 | 外壳端需要做什么 |
|---|---|
| `Collection::title()` 返回本地化的 `String`（之前：`&'static str`）；`Collection::title_key()` | 若标题按原样显示则无需改动；`.to_string()` 多余 |
| `ToolKind::label_text()`、`ShapeKind::label_text()`（+ `label_key()`） | 将 `label()`（仍为法语）替换为 `label_text()` |
| `TemplateInfo::name_text()`、`category_text()`（+ `name_key()`、`category_key()`） | 替换显示的 `name` / `category` |
| `library`、`commands`、`formats`、`pdf`、`ntb`、`images`、`image_export`、`engines`、`study`、`calendar`、`billing` 的消息 | 已本地化：无需改动 |
| `SyncStatus::label_text()`（+ `label_key()`）；`SyncRecord::label` 现在已本地化 | `label()` 仍是稳定的法语标识符（Web 的 `data-status` 属性）：不要显示它 |
| `sync`、`api`、`transcribe`、`recognize`（显示的 `ConvertError`）、`graph`、`audio`（`notice_text` 委托给 `nb_i18n::audio_notice_text`）的消息 | 已本地化：无需改动 |
| `learn.rs`（错误 `ai-error-*`、进度 `ai-progress-*`、工具批准与结果 `ai-approve-*` / `ai-tool-*`、计数 `ai-usage-*`、举报 `ai-report-*`）、`commands.rs` / `editor.rs`（`editor-*`）、`graph.rs` 的关键点（`graph-key-*`） | **已本地化**：`LearnKind::progress_label()` 和 `learn::report_reason_label()` 现在返回 `String`；其余签名不变 |
| 模型下载的错误消息（`recognize_models.rs`） | 仍为法语（日志，很少显示） |
| 绘制在页面模板 PDF **内**的标签 | 仍为法语（WinAnsi 字体） |

运行中切换语言：`set_locale` 然后重新读取视图（`AppCore` 在下一条命令时重建它们）。测试
`tests/locale_switch.rs`（独立二进制，因为语言是全局的）：Learn 错误、
编辑器消息和举报原因先为英语，然后切回法语。

图形的关键点（`graph::record_of`、`GraphRecord::key_points`）：每个位置一行——
重合的点（f 的根、g 的根、原点的交点）会合并，`labels` 按函数命名它们（“f 的根”、“f ∩ g 的交点”），`color` 是
曲线的颜色；`graph::plot`（用于预览和画布）每个位置只保留一个坐标
标签。

## 测试

```text
CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-app cargo test -p nb-app
CARGO_TARGET_DIR=~/Desktop/Notability-Rust/engine/target-app cargo clippy -p nb-app --all-targets
```

93 个无需窗口或 GPU 的测试（默认功能；另有 1 个针对真实服务器的被忽略测试）：针对假服务器的 Learn 与 AI（流式任务以及一步撤销内插入、记忆卡片留给同步、“补全我的笔记”无需转录、测验与讲解、配额耗尽、工具被批准或被拒绝的讨论、自动搜索、线程、附加图像、重放回合冲突、取消、MCP 同意、已连接应用、YouTube、Office 转换、服务器缺失、离线、`Command::Learn`），第一页在创建时而非打开时写入（两个合并的副本 → 一页），同一副本上笔记的两个视图（一个站点，ops 只写一次，每个视图独立撤销），iOS 命令（标题、模板与预览、贴纸、图像 → 墨迹、页面图像、缩略图、触摸到的工具 → 效果），界面的互斥性，缩放，有界的最近项，工具箱
（开关、颜色规则、快捷键、自定义、托盘），笔记库（文件夹、
深度、循环、移动、回收站、恢复、搜索、排序、收藏、最近项、
多选、复制、偏好设置持久化），编辑器（适应打开、
1 s 撤销分组、整笔与精确橡皮擦、套索 / 移动 / 粘贴、页面、
纸张、布局、缩放、形状、文本、200 字符标题、通过存储持久化），
`.ntb` 往返，PDF 导入 → 笔记 → PDF 导出，富文本（排版、粗体、字号、
文本层、PDF 文本、视图中的编辑块几何），`AppCore`（命令与
通知、笔记库与文件夹命令、完整事件、估计、边距），
单线程存储（广播、待写入的变更），图像块（插入、裁剪、镜像、
撤销），瓦片 PDF 背景（`Pending` 然后是精确像素、网格外回退），抬笔前修正的估计压力，
内容边距，编辑命令（指针效果、
Z 顺序、锁定、组、页面、工具设置、图像：选择、移动、裁剪、
撤销、旋转、镜像、在指定点粘贴；`Command::Edit` 往返），裁剪
几何，图像 → 墨迹，页面模板（含预览），贴纸，本地日期，标签页与
笔记切换器，色轮与吸管，专注与演示（Esc 顺序），
拖入的图像 → 笔记（每张图像一页），画布内文本编辑（键入、
导航、IME 组合、双击 → 词、⌘B、⌘C、Esc；Markdown、“ / ”菜单、⌘K 链接、
HTML 粘贴；跨多个字段搜索、替换、一步全部替换；表格：
Tab、行、列；公式；无页正文；通过 `apply` 的相同路径），搜索
（基于原始文本的高亮摘要片段、前缀、过滤、对没有文档的笔记进行
空闲索引、空闲持久化然后重新加载、清除；索引跟踪编辑器的 ops；
⌘F 忽略重音并使用字符范围、精确选项、替换），同步
（无服务器时禁用、设置持久化、假传输：`hello`、`welcome` → 在线、重新
打开的笔记、`note.revoked` → 应用于编辑器的只读、断开 → 离线；统计
待处理的 ops），学习卡片（牌组、卡片、会话：学习中的 Good 会回来、
Easy 离开、复习持久化并重新读取、一步删除；CSV 导入 / 手工
输入、3 000 限制且不写入、未知扩展名、CSV 导出），格式（转义的 Markdown、
RTF、文本；图像转为页面并复制资源、无部分导入、每张图像一步；
归档导出后恢复、跳过或复制），音频（合成麦克风：录制、
采集期间的预约、落笔时带时长的笔迹、停止 → 资源进入
存储且 op 无撤销条目、从存储读回；触摸实体或点
→ 定位与播放；回放：未来的实体先变淡再恢复正常；±10 s、拖动、速度、
语音、均衡器、暂停；WAV 导出；重命名、拆分、重排、合并、裁剪、删除、
撤销删除；应用内只有一次采集、“另一篇笔记”胶囊、从另一篇笔记停止 →
录音写入其已关闭的笔记；被中断的流由
`AppCore` 在启动时恢复；拒绝删除正在录制的笔记），以及全部通过 `AppCore::dispatch` 执行。
还要检查
Web 目标：
`cargo check -p nb-app --target wasm32-unknown-unknown`。

## 已知限制

* 选择：仅可移动（尚未接入调整大小 / 旋转控制柄，尽管 `nb-ink::select` 已提供）。
* 文本：正文（`BODY_TEXT`）只能在没有页面的布局中编辑（分页布局中
  既不绘制也不编辑）；文本框和表格列没有调整大小的控制柄
  （宽度跟随模型）；插入符固定（不闪烁）；“ : ”（表情）菜单
  只有 `nb-text` 自带的小表；公式通过其弹出层修改（在公式上
  使用文本工具），不能行内修改。
* 搜索：PDF 文本和识别出的手写尚未建立索引；转录已建立索引
  （`transcribe` 功能）；⌘F 只高亮键入的文本（音频片段由
  `TranscriptHits` 列出）。
* 音频：回放会使墨迹和形状变淡，但不会使图像或文本变淡；抬笔后
  到达的估计修正会被忽略；电脑系统声音采集（会议）尚待
  阶段 5（`nb-audio`）；M4A 导出包含 Opus（不含 AAC）。
* 同步：没有服务器也没有 TLS（仅 `ws://`）；REST 追赶
  （`CatchUpViaRest`）以及笔记库增量的整合尚待服务器的 HTTP 客户端
  （阶段 3）；服务器分配的副本尚未作为本地站点采用。
* 通过 `nb-render` 生成页面图像：始终绘制纸张（忽略 `paper: false`）；仅原生
  （阻塞式读回）——在 Web 上，使用 `image_export`（PDF 渲染）或
  `begin_thumbnail` + `try_take`。
* 功能：`math`（通过 Typst 的公式，≈ 26 MB wasm）与 `text` 分离；桌面
  外壳启用了它，Web 现在可以只启用 `text` 而不启用 `math`；iOS 外壳若
  要公式则必须添加 `math`（否则 LaTeX 源码以文本显示）。
* 图像块：绘制在墨迹下方（Z 顺序不会让图像移到笔画前面）；
  粘贴不会复制文本框（其内容单独存放）；复制粘贴不会复制组。
* 连接线、贴纸、音频录制：阶段 2。
* iOS 估计：触控笔抬笔后收到的修正不会被应用。
