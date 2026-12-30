# 为每个平台构建 Dowze Note

[Français](../BUILD.md) | [English](../en/BUILD.md) | **简体中文**

> 本文是[法语原文](../BUILD.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

通用前置条件：Rust stable（1.85 或更高版本）和 Dioxus CLI **0.7.10**。

```bash
cargo binstall dioxus-cli@0.7.10   # 或：cargo install dioxus-cli --version 0.7.10
```

所有 `dx` 命令都从 `apps/dowze-note/` 运行。生成的包写入 `target/dx/dowze-note/…`，
或写入 `--out-dir` 指定的文件夹。

## 桌面端

| 操作系统 | 依赖 | 命令 | 结果 |
|---|---|---|---|
| macOS | Xcode Command Line Tools | `dx bundle --platform macos --release` | `DowzeNote.app`、`.dmg` |
| Windows | WebView2（Windows 10/11 已自带）、MSVC | `dx bundle --platform windows --release` | `.msi`、`.exe`（NSIS） |
| Linux | `libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev librsvg2-dev` | `dx bundle --platform linux --release` | `.deb`、`.AppImage` |

开发时，`dx serve --platform desktop` 会在每次修改后重新加载应用。
数据存储在 `~/Library/Application Support/ch.DowzeNote.DowzeNote`（macOS）、`%APPDATA%\Dowze Note\Dowze Note\data`（Windows）
或 `~/.local/share/dowze-note`（Linux）。`DOWZE_NOTE_DATA_DIR` 变量可用于选择其他文件夹。
导出内容保存在“下载”文件夹中。

签名：在 macOS 上，在 `Dioxus.toml` 中配置 `[bundle.macos] signing_identity`，然后使用
`xcrun notarytool` 进行公证。在 Windows 上，配置 `[bundle.windows] certificate_thumbprint`。

## Web 和 PWA — Rust DOM 外壳（`apps/dowze-note-web`）

新的 Web 应用（ADR-001，“B-Web”选项）：使用 **Dioxus web** 以 Rust 编写的 DOM 界面，
**nb-render** 画布（WebGPU，回退到 WebGL2），**nb-app** 逻辑，**nb-store** 存储（IndexedDB）。
它在 Web 和 GitHub Pages 上取代 `apps/dowze-note` 原型。详情：`apps/dowze-note-web/README.md`。

前置条件：`wasm32-unknown-unknown` 目标、`wasm-bindgen-cli` **0.2.130**（与 crate 相同的版本）、
可选的 `wasm-opt`（binaryen）。**不需要任何 JavaScript 工具**（既不用 `dx`，也不用 esbuild，也不用 npm）：
构建只需 `cargo` + `wasm-bindgen` + 手写的 `.mjs` 文件，这避免了 esbuild 被
macOS 的“桌面”保护阻止。

```bash
rustup target add wasm32-unknown-unknown
cargo binstall wasm-bindgen-cli@0.2.130        # 或：cargo install wasm-bindgen-cli --version 0.2.130
cd apps/dowze-note-web
./build.sh                                     # wasm-release 配置 → dist/（冷构建约 10 分钟）
PROFILE=dev ./build.sh                         # 开发（增量构建约 1–3 分钟）
cd dist && python3 -m http.server 8093         # http://localhost:8093/  （?webgl：强制使用 WebGL2）
```

- `CARGO_TARGET_DIR` 默认为 `apps/dowze-note-web/target`；`OUT=…` 选择输出文件夹。
- `build.sh` 还会构建 PDF 导出模块（`dist/pkg-export/`，按需加载）、PDF 瓦片渲染 Web Worker 模块（`dist/pkg-pdf/` + `pdf-worker.mjs`）、音频 worker（`pkg-audio/`）、识别 worker（`pkg-recognize/` + `recognize-worker.mjs`，按需加载）、服务模块（`pkg-services/`：日历、Learn / chat，按需加载）；`MODELS=engine/models ./build.sh` 会将 PP-OCRv5 模型复制到 `dist/models/`（不参与预缓存）。它会把版本（日期 + wasm 指纹）写入 `index.html`、`boot.mjs`、`sw.mjs`，以及 service worker
  缓存的文件列表；它还会打印大小（原始、gzip、brotli）。
- 所有 URL 都是相对的：站点在根路径和子路径（GitHub Pages）下都能工作。
- PWA：可安装（manifest、192/512 图标和可遮罩图标），首次访问后可离线使用，新版本就绪时会显示
  “更新”提示。数据存放在 IndexedDB（`dowze-note`）中，请求持久化存储；同一时间只有一个标签页写入（Web Locks），
  其他标签页为只读。
- CI：`.github/workflows/build.yml` 中的 `dowze-note-web` 作业（构建 + 产物），由 `pages` 作业
  在 `main` 分支上部署。

### 第 3 阶段：服务器服务（2026 年 11 月 14 日的测量）

本地 `server/`（PostgreSQL 55432，演示提供商：AI、转录）和
`apps/dowze-note-web/bench/mock/providers.py`（模拟 Stripe 和 Google 日历）；无头 Chromium。

| 测量 | 值 |
|---|---|
| 主 wasm | 20.3 MB 原始 · **7.55 MB gzip -9** · 6.03 MB brotli（目标 7 MB）；其中包括 `nb-i18n` 目录（23 种语言 × 核心 + 外壳，自本次工作起由 nb-app 内嵌）单独约 0.41 MB gzip；日历和 Learn 已移出（−0.5 MB gzip） |
| 按需模块 | 服务（日历 + 时区、Learn / chat）1.11 MB gzip；识别（rten、PP-OCRv5、Pix2Text）0.65 MB gzip；PP-OCRv5 模型 20.7 MB（Cache API） |
| 到达可交互的时间 | 冷启动 **0.30 s**（传输 21 MB），从 service worker 缓存加载 **0.12–0.13 s**（机器因其他构建而繁忙）；服务和识别模块不会在启动时加载 |
| 输入 → `present()` 延迟（40 词回放） | 空白笔记：**p50 8.5 · p95 16.3 · p99 17.5–17.6 · max 18.9–20.6 ms**（2 次）；每帧 CPU p95 0.7–0.8 ms |
| 转录（4 s 录音，演示服务器） | 资产已上传，任务完成并在约 1 s 内显示片段；搜索“démonstration” → 在 1.1 s 处播放 |
| 书写 → 文本（用一款手写字体书写“bonjour le monde”，行由 PP-OCRv5 拉丁模型读取） | “bon'our le monde”；首次 3.6–3.9 s（加载 worker 和 8 MB 模型，来自缓存），之后 14 ms；手写内容搜索：静止状态下索引了 3 页 |
| 导入图像的 OCR（3 行印刷文字） | 首次 21 s（检测器 + 识别器，13 MB，机器繁忙），图书馆搜索找到了文本（“bibliothèque”） |
| 图形 | 插入 → 图形… / `dowzeNote.insertGraph("sin(x)")`：图形被放置并由画布渲染；在“y = x^2 - 1”上使用测试字体书写后执行 转换 → 图形：完整流程（读取、解析），但该字体中的“x”被读作“\”，解析器拒绝该表达式（会显示消息） |
| Learn（演示提供商） | 摘要生成 0.3 s，作为一步撤销插入笔记；5 题测验、学习环节；聊天：首个文本 0.16 s（由 `fetch` 读取的 SSE 流）；聊天门控（不含 `ai_chat` 的方案），然后购买“Étude Max” |
| 日历 | 通过 OAuth 重定向连接 Google（模拟提供商）并返回应用；“即将到来”：4 个事件；下一天；“记录笔记”创建并打开该事件的笔记 |
| 订阅 | 免费套餐中的第 6 篇笔记 → 提示“升级到 notes · 3.00 €” → 模拟 Stripe Checkout → 返回应用的 `/billing/success` → “Notes”方案激活；门户并返回 `/billing` |
| 两个浏览器（同一账户） | A 的笔记包含一张图像、PDF 页面、录音和笔迹：出现在 B 的笔记库中，打开时包含其 4 个实体和 2 个页面；在限速网络下（1.5 s 延迟、16 KB/s）打开后约 2 s 收到资产（图像、渲染的 PDF、播放录音），期间显示占位符和“3 个项目正在下载”徽标 |

### 运行时目录和字体、实时转录（2026 年 11 月 14 日的测量，续）

nb-app 使用 `i18n-runtime`（Fluent 目录从 `dist/i18n/` 提供，由
`engine/crates/nb-i18n/tools/export-catalogs.sh` 写出），nb-text 不使用 `embedded-fonts`（字体包位于
`dist/fonts/`）；外壳字符串改为 `web-` 键；基准测试 `bench/i18n.mjs`、
`bench/p4.mjs`、`bench/sync4.mjs`、`bench/tti.mjs`、`bench/lat.mjs`（全新的 Chromium 配置）。

| 测量 | 值 |
|---|---|
| 主 wasm | 15.7 MB 原始 · **5.42 MB gzip -9** · 4.27 MB brotli（之前：7.55 MB gzip；目录 ≈ −0.41，字体 ≈ −1.9，键和实时 ≈ +0.1）；绑定 JS 221 KB |
| 按需模块（目录由页面提供） | 服务 **0.70 MB gzip**（之前 1.14）；导出 **5.46 MB gzip**（之前 5.89，含字体） |
| `latin` 字体包（预缓存） | 244 KB gzip；与目录并行加载，在启动结束前注册；输入“Привет — שלום — مرحبا”后 1.6 s 加载 `extended` + `hebrew` + `arabic`（CJK：没有字体，仅报告 `Hani` 文字） |
| 到达可交互的时间（含目录） | 冷启动 **0.20–0.22 s**（传输 17.3 MB，未压缩），从 service worker 缓存加载 **0.16–0.19 s**（3 次） |
| 输入 → `present()` 延迟（40 词回放） | **p50 8.4–8.9 · p95 16.3–16.4 · p99 17.5–17.8 · max 18.5–23.4 ms**（4 次，2 种配置）；每帧 CPU p95 0.7–0.8 ms |
| 语言 | 浏览器 en-US → 英语，fr-FR → 法语，de / ru / ar → nb-app 标签已翻译，`web-` 键回退为英语，阿拉伯语使用 `dir="rtl"`；不显示任何原始键（笔记库、设置）；用德语访问一次后离线：从缓存以德语启动（fr、en 预缓存，de 发给 service worker）；“浏览器语言”设置 → 重新加载为英语 |
| 实时转录（演示服务器） | 第一个最终片段在开始采集后 3.0–3.9 s 出现（3 s 分块），采集期间显示字幕；停止时，将 2 到 4 个片段的转录附加到录音 |
| 西里尔字母识别器 | 书写语言 `ru` → 仅在此时加载 `rec:eslav` 部分（之前：`det`、`rec:latin`）；俄语印刷图像 OCR 用时 11.7–12.9 s，通过“библиотеке”找到笔记 |
| 两个浏览器 | 同上；双方均显示“已更新”状态且无错误（创建笔记时旧的“NotFound”不再出现） |

### 无障碍，第 7 阶段（2026 年 11 月 14 日的测量）

目标：WCAG 2.2 AA。基准测试 `apps/dowze-note-web/bench/a11y.mjs`（axe-core 4.10.3，规则 `wcag2a`、
`wcag2aa`、`wcag21a`、`wcag21aa`、`wcag22aa`、`best-practice`，覆盖浅色和深色主题下的 30 个屏幕，
加上首页和空笔记库：笔记库、菜单、窗口、8 个设置分区、笔记选择器、
日历、快捷键、编辑器、工具设置、个性化、纸张、模板、搜索、
页面、Learn、学习、图形、录音和列表）以及 `a11y-zoom.mjs`。

| 测量 | 值 |
|---|---|
| axe 之前 | 771 个违规节点：**235 个严重**（`aria-required-children`、`aria-required-parent`、`aria-allowed-attr`）、**162 个较重**（`color-contrast` 152、`nested-interactive` 8、`aria-dialog-name` 2）、292 个中等（`region`）、82 个轻微（`aria-allowed-role`）；当时的基准测试停留在编辑器里（“返回”按钮定位错误），因此笔记库列表屏幕没有被单独审计 |
| axe 之后 | 所有严重级别均为 **0** 个违规，共 62 次审计（32 次浅色、30 次深色） |
| 键盘 | 从笔记库顶部开始按 18 次 Tab：跳转链接、侧边栏、搜索、集合、操作，均有可见的焦点环；快捷键窗口：焦点在其中，按 30 次 Tab 不会离开，按 Esc 将焦点返回打开它的按钮；画布：Tab 可离开（无焦点陷阱） |
| 无障碍树（Chromium） | 0 个无名称控件；地标：banner（跳转）、navigation（笔记库、标签页、页面）、main（编辑器）、search、complementary（Learn）、大纲区域；画布为带描述的 `application` |
| 笔记大纲 | 用键盘添加并键入的文本块，在大纲中被读取；从大纲中选择对象（选择 1）；书写“bonjour le monde”：“识别出的手写内容：bon'our le monde”，笔迹后 14 s（索引处于静止状态，模型已缓存） |
| 缩放 200%（640 × 410 px CSS）和系统字体 ×2 | 笔记库、设置、快捷键、编辑器、窗口：没有水平滚动或文本被截断（基准检测器 + 截图）；强制颜色、增强对比度、减少动态效果：已核对截图 |
| 非回归 | p4（包括实时、西里尔字母、字体、导出）和 sync4 通过；延迟 **p50 8.2–8.3 · p95 16.2 · p99 16.6–17.2 ms**；TTI 冷启动 0.22 s，从缓存 0.17–0.23 s；主 wasm 5.44 MB gzip（+0.01） |
| VoiceOver | **未完成**：此 Mac 上未授权 AppleScript 控制 VoiceOver（缺少 `SCREnableAppleScript`），启用它是系统安全设置；仅验证了 Chromium 无障碍树 |

### 测量（Intel i9-9880H Mac、Radeon Pro 5500M、共享且繁忙的机器）

基准测试：`dowzeNote.replay()` 和 `window.dowzeNote` 钩子（见应用 README），通过 CDP 在无头 Chromium 中驱动
（一次性配置）；Claude 应用的内置浏览器面板用于验证屏幕，但隐藏时其图像限制为约每秒 1 张，并且拒绝
注册 service worker（“unknown error when fetching the script”）：因此延迟测量和离线测试都在这套 Chromium 中进行。

| 测量 | 值 |
|---|---|
| 主 wasm（`wasm-release` 配置，LTO，`opt-level = "s"`，未使用 `wasm-opt`，此处未安装） | **17.3 MB** 原始 · **6.65 MB gzip -9** · **5.37 MB brotli**（这些修复之前：23.1 / 9.1 / 7.5；第 1 阶段：17.6 / 6.7 / 5.5）；绑定 JS 211 KB。已移出：PDF 渲染引擎（导入和模型通过 PDF Web Worker，`.note` 导入在按需模块中）、语法高亮语法定义（`syntaxes.bin`，0.96 MB，启动后加载）、采集 Opus 编码器（音频 worker） |
| ……其中剩余的音频（播放：symphonia；剪辑：ropus） | 约 0.7 MB gzip，位于主模块中（nb-audio 服务） |
| 导出模块（PDF、页面图像、`.note` 导入），按需加载 | 12.8 MB 原始 · 5.4 MB gzip |
| PDF Web Worker 模块（瓦片、导入几何、模板预览），预缓存 | 3.9 MB 原始 · 1.7 MB gzip |
| 音频 Web Worker 模块（nb-audio 会话：重采样、Opus、Ogg），预缓存 | 0.40 MB 原始 · 0.19 MB gzip |
| 到达可交互的时间（界面挂载），本地服务器 | 冷启动 **0.18–0.22 s**（传输 18.1 MB，包含 `syntaxes.bin`，之后加载） · 从 service worker 缓存加载 **0.15–0.17 s**（3 次，全新配置；之前：0.21 / 0.19 s） |
| 输入 → `present()` 延迟（240 Hz 触控笔回放，40 词，WebGPU，MSAA ×4，2040 × 1536 px） | 空白笔记：**p50 8.4–8.7 · p95 16.3 · p99 16.8–17.6 ms**（2 次）；滚动经过 40 页后的 PDF 页面：**p50 8.9 · p95 16.6 · p99 18.2 · max 22.9 ms**；共享视图和音频播放：见第 2 阶段（p95 ≤ 16.6 ms） |
| 录音的第一秒（回放进行中，书写期间开始录音；音频上下文和 worklet 在编辑器打开时准备，编码在 worker 中进行） | 3 次录制：帧间隔 **p99 17.0 / 17.0 / 18.5 ms**，最大 17.2–18.7 ms，无长帧；每帧 CPU **p99 0.4–0.7 ms**；p99 延迟 16.5–17.3 ms（之前：首次通过时停顿 0.5 到 1 s） |
| 恢复中断的录制（录制到 6.1 s 时关闭标签页） | 下次启动时重新打开：**5.0 s** 的录制在其笔记中验证（Ogg 页每 250 ms 写入 IndexedDB）；3 s 或更短的录制会被 nb-audio 丢弃 |
| 200 页 PDF（由我们生成） | 导入 100 ms（几何在 worker 中读取）；打开 2.1 s；滚动 40 页并回放后 wasm 内存约 43 MB；worker 中 48 MB 瓦片缓存，页面侧 16 MB |
| PDF 翻页（40 页，每 250 ms 一页） | 主线程每帧 CPU **p50 1 · p95 3.5 · max 6.5 ms**；帧间隔 p50 16.7 · p95 18.6 ms；没有 > 50 ms 的帧 |
| 缩略图 | 笔记（每 40 个操作以及离开笔记时）和管理器页面，通过异步 GPU 回读；8 个 PDF 页面缩略图在不到 1 s 内显示；贴纸（选择区域） |
| 导出 | 200 页 PDF：0.35 MB，用时 0.16 s（模块已加载）；`.ntb`：29 KB，7 ms；单页 PNG（缩放 2）0.4–1.5 s，JPEG 0.3–1 s；Markdown / RTF / TXT < 5 ms；笔记库归档（5 篇笔记）0.3 MB |
| 离线 | 无网络重新加载：应用启动并从 IndexedDB 显示笔记库 |
| 登录和同步（本地 `server/`，PostgreSQL 55432，两个 Chromium 和两个 IndexedDB） | 每个浏览器通过邮件链接登录（链接从开发服务器日志读取，在新标签页中打开）；双方均显示“已同步”状态；A 创建的笔记出现在 B 的笔记库中；A 的笔迹在 150 ms 内被 B 收到，B 的笔迹在 150–300 ms 内被 A 收到；双方的实体数量相同 |
| `.apkg` 导入（100 张卡片，`collection.anki21`） | 100 张卡片，填空题文本已转换，HTML 已精简（nb-ntb 中的纯 Rust SQLite 读取器，测试中与 SQLite 得到相同的卡片） |
| 更新 | 新的 service worker 版本 → “更新”横幅 → 重新加载到新版本 |

主模块不包含 PDF 导出、PDF 渲染引擎、采集编码器，也不包含语法高亮语法定义（见应用 README 中的“Wasm 大小”，`twiggy` 分析）。主要剩下的是 wgpu（WebGPU + WebGL2/naga）、nb-text 的内嵌字体和文本排版（parley、skrifa、harfrust）、symphonia（音频播放）、serde_json 和 Dioxus。`wasm-opt -Oz` 在 CI 中运行。

基准测试：`apps/dowze-note-web/bench/`（用于无头 Chromium 的 Node 脚本，见应用 README）。
第 2 阶段基准测试：CDP 脚本（编辑命令、裁剪、标签页、共享视图、专注模式、
演示、模板、贴纸、图像 → 墨迹、富文本、搜索、学习、导出、使用模拟麦克风
`--use-fake-device-for-media-stream` 的音频）；截图 `apps/dowze-note-web/captures/p2-*.jpg`。

## Web 和 PWA — 旧的 Dioxus 原型（`apps/dowze-note`）

```bash
dx serve --platform web --features web --no-default-features          # 开发
dx bundle --platform web --release --features web --no-default-features --out-dir dist/web
```

`public/` 文件夹包含 `manifest.webmanifest`、`sw.mjs`（离线 service worker，原样复制）和图标。

> macOS 说明：如果项目位于“桌面”，macOS 可能阻止 Dioxus 下载的工具
> （esbuild）读取该文件夹。此时构建会卡住。service worker 使用 `.mjs` 扩展名，以免
> 经过 esbuild。要添加其他 `.js` 文件，请授予 Terminal 对“桌面”的访问权限
> （系统设置 → 隐私与安全性 → 文件和文件夹），或移动项目。

在 HTTPS 服务器（或 `localhost`）上，浏览器会提示**安装**应用。之后，它可在无网络的情况下工作。
笔记保存在 IndexedDB 中（请求持久化存储）。
GitHub Pages 现在发布新的外壳（`apps/dowze-note-web`）；`web` 作业仍会构建此原型作为产物。

## Android

> 旧的 `dx … --platform android` 路径（Dioxus 原型）已被 **100% Rust** 的外壳
> `apps/dowze-note-android` 取代：Slint + nb-render 画布，AccessKit TalkBack 桥接，由
> JNI 驱动的 Android，Android 所需的 Java 类由 Rust 生成 DEX 字节码（没有任何 Java 源码），不
> 使用 Gradle。详情：`apps/dowze-note-android/README.md`；决策：`docs/adr/ADR-001-interface.md`
> （Android 附录）。

1. 前置条件：JDK 17、SDK（`platforms;android-35`、`build-tools;35.0.0`、`platform-tools`）、NDK
   `27.2.12479018`、目标 `aarch64-linux-android` 和 `x86_64-linux-android`、pdfium
   （`engine/crates/nb-pdf/scripts/fetch-pdfium.sh android-arm64` 和 `android-x64`）。
2. ```bash
   cd apps/dowze-note-android
   cargo test -p dexgen -p dowze-note-android-core -p xtask   # 宿主机测试
   cargo xtask apk --abi x86_64                          # 调试、模拟器
   cargo xtask apk --release                             # arm64-v8a + x86_64
   cargo xtask aab --release                             # Play Store
   cargo xtask install && cargo xtask run
   ```
3. 生产签名：`DOWZE_NOTE_ANDROID_KEYSTORE`、`DOWZE_NOTE_ANDROID_KEY_ALIAS`、
   `DOWZE_NOTE_ANDROID_KEYSTORE_PASS`（否则使用调试密钥，并给出警告）。

## iOS / iPadOS

> 旧的 `dx … --platform ios` 路径（Dioxus 原型）已弃用：Dowze Note 的 iPad 和 iPhone 版本
> 现在由 **Rust 驱动的 UIKit**（`objc2`）实现，没有任何 Swift 或 Objective-C — 见
> `docs/adr/ADR-001-interface.md`（最终决策）和 `apps/dowze-note-ios/README.md`（架构、
> 细节、开发者账户、描述文件配置、TestFlight）。

**目前，没有 Xcode**（仅 Command Line Tools）— 编译检查和测试：

```bash
cd apps/dowze-note-ios
./scripts/check-ios.sh     # 宿主机测试 + check + clippy -D warnings（aarch64-apple-ios、-sim、x86_64-apple-ios）+ Info.plist
```

**有 Xcode 时**：

1. 安装 Xcode，然后：
   ```bash
   sudo xcode-select -s /Applications/Xcode.app/Contents/Developer
   sudo xcodebuild -license accept
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
   ```
2. 模拟器（根据 Mac 是 Intel 还是 Apple silicon 选择目标）：
   ```bash
   cd apps/dowze-note-ios && ./scripts/build-ios.sh sim
   ```
3. 设备（Apple Developer 团队、开发描述文件、iPad 上的开发者模式）：
   ```bash
   DOWZE_NOTE_TEAM_ID=ABCDE12345 ./scripts/build-ios.sh device
   ```
4. TestFlight / App Store（App Store 描述文件、“Apple Distribution”证书、App Store Connect API 密钥）：
   ```bash
   DOWZE_NOTE_TEAM_ID=ABCDE12345 ASC_KEY_ID=… ASC_ISSUER_ID=… DOWZE_NOTE_BUILD=42 ./scripts/build-ios.sh ipa
   ```
5. 可选：Xcode 项目（调试、Instruments）：先 `brew install xcodegen`，然后
   `DOWZE_NOTE_TEAM_ID=ABCDE12345 ./scripts/gen-xcode.sh && open DowzeNote.xcodeproj`（没有任何 Swift /
   Objective-C 源码：一个脚本阶段运行 `cargo build` 并将可执行文件放入包中）。

该脚本无需 Xcode 项目即可组装 `DowzeNote.app`：Rust 可执行文件、`Info.plist`（场景，麦克风 /
语音识别 / 照片 / 相机权限，后台音频，外接屏幕场景，`.ntb` `.note` `.pdf` 类型，图像，学习卡片，笔记库归档，UTI，原地打开）、
由 `actool` 编译的资源目录（图标、颜色）、`codesign` 签名、通过
`simctl` 或 `devicectl` 安装（回退到 `ios-deploy`）。目标：iOS / iPadOS 17 或更高版本。

本地转录（whisper.cpp，默认 `transcribe` 功能）需要 **cmake** 和
C++ 编译器（`brew install cmake`）。没有 iOS SDK 时，`check-ios.sh` 使用
`GGML_BLAS=OFF GGML_NATIVE=OFF` 检查它；`--no-default-features` 会移除它。Info.plist 还声明了
`dowze-note://` scheme（从日历和 Stripe 登录返回）、本地网络访问
（自托管的 Dowze Note 服务器）和提醒通知。应用内购买：原生 StoreKit
（没有 Swift）；在应用标识符上启用“In-App Purchase”，在 App Store Connect 中创建产品
`ch.dowzenote.{notes,study,study_max}.{monthly,yearly}`，并将
App Store In-App Purchase 密钥交给服务器（`DOWZE_NOTE_APPLE_IAP_KEY_ID`、`DOWZE_NOTE_APPLE_IAP_ISSUER_ID`、`DOWZE_NOTE_APPLE_IAP_PRIVATE_KEY`）。
Sign in with Apple：在应用标识符上启用该能力（
`com.apple.developer.applesignin` 授权位于 `resources/DowzeNote.entitlements` 和
`resources/xcode/DowzeNote.entitlements`）。包中包含 `PrivacyInfo.xcprivacy`（隐私
清单）；`check-ios.sh` 会验证它，并且一项宿主机测试会将其与
`docs/conformite/app-store-confidentialite.md` 进行比较。

## 测试

```bash
cargo test -p dowze-note-core -p dowze-note-import
cargo build -p dowze-note-core -p dowze-note-import --target wasm32-unknown-unknown
```

使用真实文件进行 Notability 导入的测试仅在 `DOWZE_NOTE_NOTABILITY_SAMPLES` 指向一个
包含 `.note` / `.ntb` 文件的文件夹时运行。这些文件未提供。
