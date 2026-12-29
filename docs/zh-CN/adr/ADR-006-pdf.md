# ADR-006 — PDF：trait 背后的 pdfium + hayro，使用 krilla 导出，使用 lopdf 处理表单

[Français](../../adr/ADR-006-pdf.md) | [English](../../en/adr/ADR-006-pdf.md) | **简体中文**

> 本文是[法语原文](../../adr/ADR-006-pdf.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

- **状态**：提议（阶段 1，已在 `engine/crates/nb-pdf` 中实现）
- **日期**：2026 年 11 月 13 日
- **范围**：渲染、文本、结构、表单、导入笔记、PDF 与图片导出、所有平台上的 Office 转换
- **相关文档**：`docs/PLAN_PRODUCTION.md` §3.1（`nb-pdf`）、§4 阶段 1；`docs/INVENTAIRE_FONCTIONS.md`
  §6（PDF 导入、Office、表单、`LayoutBehavior`）、§7（夜间模式）、§8（页面、大纲）、§18；
  `docs/specs/format-ntb.md` §6.3、§6.4、§6.13；`docs/specs/ecrans/07-import.md`、
  `21-export-impression.md`、`23-gestionnaire-pages.md`；`engine/crates/nb-pdf/README.md`

## 背景

计划要求在各处都提供"忠实"的 PDF：导入带目录的超大文件、注解、表单字段、旋转、复制背景、夜间模式反转，并且导出的原始页面保持**矢量**。目标从 iPad 到浏览器（wasm），画布采用 512 px 瓦片（ADR-003）。原型在导入时把每页转成 PNG（hayro），并用 `pdf-writer` 手写导出（Helvetica WinAnsi，不保留原始页面）。

约束：逻辑侧 100% Rust；宽松许可证；Web 端不使用本地库；仓库中不放第三方 PDF（测试使用我们自己生成的文件）。

## 决策

### 1. 渲染：`PdfBackend` trait，原生使用 pdfium，Web 和备用使用 hayro

| 方案 | 优点 | 缺点 | 结论 |
|---|---|---|---|
| **pdfium（pdfium-render，动态库）** | Chromium 引擎：最大兼容性（未内嵌字体、JBIG2、部分 XFA、表单），经过验证的文本与字符框 | C++：各平台二进制（约 5–8 MB），不可重入，iOS 上必须静态链接 | **原生** |
| **hayro（Rust）** | 纯 Rust、wasm、可重入（瓦片线程并行）、内置标准字体、RC4/AES 密码、注解渲染 | 较新；缺少部分高级功能 | **Web + 备用** |
| MuPDF | 渲染出色 | **AGPL**（或商业许可） | 未采用 |
| PDF.js（Web） | 浏览器基准 | JavaScript，无法与原生共享代码 | 未采用 |
| 导入时转成像素（原型） | 简单 | 缩放模糊、内存、导出非矢量 | 未采用 |

单一 trait（`PdfBackend` → `PdfDocument : Send + Sync`）：打开（密码）、几何、按任意变换渲染区域、文本、大纲、链接、表单。两个引擎渲染到同一个"已渲染页面空间"；**结构**（大纲、链接、表单、框）由同一份代码（`hayro-syntax`，惰性读取）为两者读取，因此在所有平台上结果一致。pdfium 运行在 **actor 线程**上（该库的唯一所有者）。

分发：固定版本的 `bblanchon/pdfium-binaries` 二进制（chromium/8125，对应 `pdfium-render 0.9.5`），由 `scripts/fetch-pdfium.sh` 在 CI 中下载并打包进应用（Frameworks、可执行文件旁、`jniLibs`、iOS 上通过 `pdfium-static` 功能静态链接）。库缺失时，`default_backend()` 回退到 hayro，不显示错误。

### 2. 瓦片

512 px 瓦片，层级为 `2^(n/2)`（与 `nb-render` 相同），PDF 页面按 `LayoutBehavior` 和 `quarter_turns` 放置，可见区域下方为白色，其他区域透明（露出下方的笔记纸张）。`TileRenderer`：优先级队列、N 个线程、合并相同请求、渲染前按令牌取消、以字节为上限的有界 LRU 缓存；wasm 上同步执行。按资产打开的文档放在 LRU `DocumentCache` 中。夜间模式是**渲染时**的反转（取负或按亮度），绝不修改数据。

### 3. 与模型（`.ntb`）的对应

* 导入 = 每个同尺寸连续页面范围一个 `CreatePages`；`PdfPageSource`（`page_offset`、`pages_consumed`、以尺寸计的 `crop_boxes`、`total_pages`、`layout`）。每页的秩由 `nb-model` 维护（`pdf_page_index`）。
* 修改背景（旋转、粘贴）= 对**一**页执行 `ModifyPages`，源为**一**页。旋转会让页面上的实体跟随（同一撤销步骤中的 `ModifyPlacements` 操作）。
* `LayoutBehavior`：调整（`FitCropBox`）或仅缩小（`Downscale*`）CropBox，对 `DownscaleMaxBox` 则调整 MediaBox，居中。"添加空间"在派生 PDF（资产）中扩大框，而不是向模型添加字段：可以直接表示在 `.ntb` 中。
* 受保护的 PDF：存储的资产在导入时解密。
* 表单：值保存在笔记中（`SetPdfField`），按需生成**派生的**已填写 PDF（lopdf）用于显示和导出；原文件从不修改。

### 4. 导出：krilla（而非仅 pdf-writer）

| 方案 | 优点 | 缺点 | 结论 |
|---|---|---|---|
| **krilla** | 基于 pdf-writer 的高层封装：TrueType/CFF 字体子集化 + `ToUnicode`（真实文本）、PNG/JPEG/GIF/WebP 图像、透明与混合模式、链接注释、大纲、元数据、**PDF/A 校验**，以及 **PDF 页面嵌入**（hayro-write） | 嵌入的页面只有内容流（注解丢失）；PDF/A 中禁止嵌入 PDF | **采用** |
| 仅 pdf-writer（原型） | 完全可控、轻量 | 字体子集化、图像、页面嵌入、PDF/A：全部要重写 | 未采用 |
| 以 lopdf 为基（修改源 PDF） | 保留交互式表单 | 合并多个来源并添加内容很繁琐，没有字体子集化 | **仅用于表单** |
| pdfium（FPDF_ImportPages + 对象） | 保留一切 | Web 上不可用；内容写入 API 能力有限 | 未采用 |

后果：嵌入之前，lopdf 写入表单值，然后将注解外观**扁平化**到页面内容中；链接由 krilla 重新创建（若目标页面被导出则为内部链接）。在 PDF/A-2b/3b 中，原始页面被栅格化（分辨率可调）。文本通过 `TextLayout` trait（字形串）处理，`nb-text` 将实现它；在实现之前使用 `BasicTextLayout`（单一字体、按词换行）。图片导出通过 `PageRasterizer` 钩子（`nb-render` 的离屏渲染）；默认：先导出 PDF 再渲染。

### 5. Office → PDF

在工作站上使用 `office` 功能：`soffice --headless --convert-to pdf`，配合一次性 LibreOffice 配置和超时；其他环境在服务端用同一个 LibreOffice 转换。得到的 PDF 走正常导入路径。

## 影响

### 正面（实测，release，macOS x86_64 上的 hayro / pdfium chromium/8125）

* 1,000 页：打开 3.3 / 4.2 ms（Rust 侧增加 2.3 MB），首个瓦片 5.6 / 5.5 ms，整页 200% 需 11–19 / 12 ms，32 MB 缓存下 1,000 张缩略图需 0.43 / 1.1 s（pdfium 在单线程上串行，无法受益于并行），导入为单个操作，笔记矢量导出需 110–120 ms。
* 两个引擎结果一致：测试页面上 0.03% 到 0.43% 的像素不同（抗锯齿边缘），文本、大纲、链接和表单完全相同。
* 导入 → 导出 → 渲染往返：除注解外原始页面几乎相同（受控区域平均差异 < 3 个色阶）；原始文本与新增文本均可提取；链接和大纲保留。
* 所有平台共用一套结构与放置代码；wasm 可编译（hayro）。

### 负面与风险

* pdfium 只在 macOS x86_64 上运行过；其他目标仅在编译时验证。已修复的陷阱：pdfium-render 默认设置 `FPDF_REVERSE_BYTE_ORDER`（输出 RGBA 而非 BGRA）；引擎显式设置它，`backends_agree` 检查通道顺序。
* 导出时表单被扁平化（不可交互）；字段文本使用 Helvetica WinAnsi。
* 两版 `hayro-syntax`（通过 krilla 的 0.7，以及 0.9）和三版 `skrifa`：增加 wasm 体积。
* Notability 的数值未知："添加空间"的宽度、旋转方向与注解的跟随（选择：跟随）、图片裁剪的单位（选择：像素）。

### 后续

1. CI：为其他目标家族（Windows、Linux、Android、iOS、arm64）添加 `fetch-pdfium.sh`。
2. 接入 `nb-text`（`TextLayout`）和 `nb-render`（`PageRasterizer`，墨迹下方的 PDF 瓦片）。
3. 导出交互式表单（在生成的页面上重写 AcroForm）。
4. 页面渲染过程中的中断（hayro `Device` 中的检查点；pdfium 渐进渲染 `FPDF_RenderPageBitmap_Start`）。
5. 向 `nb-model` / `nb-ntb` 提出：明确 `BlockProps::crop` 的单位；保持 `crop_boxes` 以尺寸表示（当前选择与 `.ntb` 兼容）。
