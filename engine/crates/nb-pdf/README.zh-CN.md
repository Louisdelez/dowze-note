# nb-pdf — Dowze Note 中的 PDF

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

与 PDF 相关的一切（`docs/PLAN_PRODUCTION.md` §3.1，第 1 阶段“PDF”）：任意缩放下的瓦片渲染、带字符框的文本、大纲、链接、表单、受保护的 PDF、导入笔记（`nb-model`）、页面管理器操作、忠实导出（krilla）、导出为图像、Office → PDF 转换。决策与备选方案：`docs/adr/ADR-006-pdf.md`。

该 crate 生成和使用 `nb-model` 的类型（`PageBackground`、`PdfPageSource`、`PdfLayout`、`Payload::CreatePages` / `ModifyPages` / `SetPdfField`…）；它不复制模型。

```text
src/
  backend/mod.rs     PdfBackend / PdfDocument trait、PageInfo、Bitmap（预乘 RGBA）、RenderRequest、
                     CancelToken、PasswordPrompt + open_with_prompt、default_backend()
  backend/hayro.rs   100% Rust 引擎（hayro 0.9、vello_cpu）；通过收集字形的 Device 提取文本
  backend/pdfium.rs  pdfium 引擎（pdfium-render 0.9、动态库），运行在“actor”线程上
  backend/cache.rs   DocumentCache：按 asset 的文档、有界 LRU、填充后的变体（表单）
  structure.rs       框、/Rotate、大纲、链接、字段（hayro-syntax，两个引擎共用）
  text.rs            TextPage：字符 + 框、行、搜索、选择、单词、吸附荧光笔
  geom.rs            Affine、RectF、四分之一圈旋转、按 LayoutBehavior 放置
  tiles.rs           512 px 瓦片、2^(n/2) 层级、TileRenderer（线程、优先级、取消）、LRU TileCache
  night.rs           渲染时的“夜间模式”反转（负片或亮度）
  forms.rs           填充（/V、/AS、/AP）、注释扁平化、解密（lopdf）
  import.rs          PDF 导入 → CreatePages、“添加空间”、旋转 / 删除 / 移动 /
                     复制粘贴背景、图像转页面、大纲映射到笔记页面
  export/mod.rs      笔记 → PDF（krilla）：纸张、矢量 PDF 页面、墨迹、形状、块、链接、大纲、PDF/A
  export/ink.rs      nb-ink 轮廓 → 路径；形状；箭头
  export/text.rs     TextLayout trait（nb-text 的约定）+ BasicTextLayout（后备，单一字体）
  export/images.rs   每页 PNG / JPEG；PageRasterizer 钩子（nb-render 离屏）
  office.rs          通过 `soffice --headless` 实现 Office → PDF（`office` 功能，桌面端）
tests/               render.rs、roundtrip.rs、perf.rs；common/ = PDF 生成器（krilla + lopdf）
golden/              由测试生成并验证的参考图像（PNG）
```

## 引擎

| 平台 | 默认引擎 | 后备 |
|---|---|---|
| macOS x86_64 / arm64、Windows、Linux | pdfium（动态） | 缺少库时使用 hayro |
| Android | pdfium（APK 中的 `libpdfium.so`，`jniLibs/<abi>/`） | hayro |
| iOS / iPadOS | **静态** pdfium（`pdfium-static` 功能，`.xcframework`） | hayro |
| Web（`wasm32-unknown-unknown`） | hayro | — |

`default_backend()` 在 pdfium 已编译且其库能加载时选择 pdfium，否则选择 hayro。两个引擎都在**同一空间**中渲染（“渲染页面”：原点位于可见 CropBox 左上角，y 向下，已应用 `/Rotate`），并共享结构读取（`structure.rs`）：大纲、链接和字段在各处都相同。

pdfium 不是可重入的：一个专用线程拥有库和文档，其他线程向它发送消息（`PdfiumDocument` 是 `Send + Sync`）。hayro 可重入：瓦片线程并行渲染。

### 获取 pdfium（不在仓库中版本管理）

来自 **bblanchon/pdfium-binaries** 的预编译二进制文件（从 Chromium 源代码编译；pdfium 采用 BSD-3-Clause 许可，其第三方依赖——FreeType、libjpeg-turbo、zlib、ICU…——采用归档中列出的宽松许可）。固定版本：**chromium/8125**，即 `pdfium-render 0.9.5` 所期望的版本（`pdfium_latest` 功能 = `pdfium_8125`）。

```text
crates/nb-pdf/scripts/fetch-pdfium.sh <plateforme>     # → crates/nb-pdf/vendor/pdfium/<plateforme>/
```

| 目标 | 归档 | 交付文件 | 嵌入位置 |
|---|---|---|---|
| macOS x86_64 | `pdfium-mac-x64.tgz` | `lib/libpdfium.dylib` | `DowzeNote.app/Contents/Frameworks/`（随应用签名）；通用：用 arm64 执行 `lipo -create` |
| macOS arm64 | `pdfium-mac-arm64.tgz` | `lib/libpdfium.dylib` | 同上 |
| Windows x64 / arm64 | `pdfium-win-x64.tgz`, `pdfium-win-arm64.tgz` | `bin/pdfium.dll` | 放在 `DowzeNote.exe` 旁边（Velopack 包） |
| Linux x64 / arm64 | `pdfium-linux-x64.tgz`, `pdfium-linux-arm64.tgz` | `lib/libpdfium.so` | 可执行文件旁边的 `lib/`（AppImage、Flatpak） |
| Android | `pdfium-android-arm64.tgz`, `-arm`, `-x64`, `-x86` | `lib/libpdfium.so` | `app/src/main/jniLibs/<abi>/` |
| iOS | `pdfium-ios-device-arm64.tgz`, `pdfium-ios-simulator-arm64.tgz` | 静态库 | 静态链接（`--features pdfium-static`、`xcframework`）：App Store 拒绝框架之外的 `.dylib` |

运行时查找（`backend::pdfium::library_candidates`）：显式路径、`PDFIUM_DYNAMIC_LIB_PATH` 环境变量（文件或目录）、可执行文件所在目录、`../Frameworks`、`../lib`、`lib/`、当前目录、系统库。在 Web 上，pdfium **不**被使用（pdfium 的 wasm 构建堆不可扩展或体积达数 MB）：hayro 足够。

## 与模型的约定

* **PDF 页面**（`format-ntb.md` §6.4）：导入会为每一段连续且大小相同的 PDF 页面发出**一个 `CreatePages`**（一个 1 000 页的大小统一的 PDF = 一个操作）。`PdfPageSource`：`page_offset` = 第一页，`pages_consumed` = 页面数，`crop_boxes` = 每页一个大小，`total_pages`。显示的页面是 `NoteState::pdf_page_index`（由模型维护序号）。任何背景修改（旋转、粘贴）都只针对**一个**页面，且源只有**一**页。
* **`LayoutBehavior`**（`geom::placement`）：参考框（可见 CropBox；`DownscaleMaxBox` 使用 MediaBox）被适配到笔记页面中，保持比例并居中；`FitCropBox`（默认）可放大或缩小，`Downscale*` 只缩小。导入时，笔记页面采用该框的大小：在页面改变大小之前（背景贴到别处、模板），三种模式的结果一致。页面旋转（`quarter_turns`）随后应用。
* **旋转**：`quarter_turns ± 1`，显示大小互换；页面上的实体和连接线的自由端点**随之**变化（原点变换，旋转 ± π/2）。可一步撤销；撤销也会恢复正确的 PDF 序号。
* **“添加空间”**（无、左、右、两侧）：在派生 PDF（lopdf）中扩大每一页的 CropBox/MediaBox，该 PDF 成为 asset；默认宽度为页面的 0.5 ×（Notability 的值未知，`07-import.md` 问题 1）。
* **受保护的 PDF**：`open_with_prompt` 请求密码（`PasswordPrompt` 钩子，5 次尝试，可取消）。导入时，存储的 asset 会被**解密**：渲染和导出不再需要密码。（Notability 拒绝这些文件；Dowze Note 在输入密码后接受它们。）
* **表单**：值保存在笔记中（`SetPdfField`，按（asset，完整名称）的 LWW）。`forms::note_values` 读取它们，`forms::fill` 派生一个已填写的 PDF（`/V`、`/AS`，外观以 Helvetica WinAnsi 重新生成，`/NeedAppearances`）；`DocumentCache::get_filled` 将其缓存以供瓦片使用。类型：文本（单行或多行）、复选框、单选、列表 / 下拉列表；按钮和签名为只读。
* **夜间模式**：`Inversion::Full`（负片）或 `Luminance`（保留色调），仅应用于 PDF 背景瓦片（导入的图像不反转，清单 §7）。

## 瓦片

```rust
let doc = cache.get(&asset_hash)?;                                    // DocumentCache
let pdf_page = state.pdf_page_index(page_id).unwrap();
let src = TileSource::for_page(doc, pdf_page, &background, Inversion::None)?;
let level = level_for_zoom(zoom);                                     // 缩放比例 2^(level/2)
for (x, y) in visible_tiles(page_size, level, &viewport) {
    renderer.request(&src, level, x, y, priority, move |key, tile| { /* 上传纹理 */ });
}
renderer.retain(|k| still_visible(k));                                // 取消已经移出屏幕的内容
```

瓦片 = 512 × 512 预乘 RGBA（1 MiB），PDF 页面在其可见区域为白色背景，其他区域透明（下面的 `nb-render` 纸张会透出）。相同请求会合并；渲染前取消（pdfium 和 hayro 不会在页面中途中断）。

**瓦片内存**：一个以**字节**为上限的 LRU 缓存，由所有文档共享（最近最少读取的瓦片最先被淘汰，无论属于哪个 PDF）。

| 平台 | `DEFAULT_CACHE_BYTES` | 线程（`with_defaults`） |
|---|---|---|
| Web（`wasm32`） | 48 MiB（48 个瓦片） | 0（同步渲染） |
| iOS、Android | 96 MiB | 最多 4 |
| macOS、Windows、Linux | 160 MiB（与 `nb-render` 相同） | 最多 4 |

```rust
let r = TileRenderer::new(threads, 32 << 20);   // 显式预算，以字节为单位
r.set_cache_budget(16 << 20);                     // 运行时（内存压力）：立即淘汰
let used = r.stats().cache_bytes;                 // 已占用字节数；r.cache_budget() = budget
```

预算只计算瓦片的像素；打开的文档另行限额（`DocumentCache`，按数量）。

## 文本

`PdfDocument::text(page)` → `TextPage`：字符（`ch`、框、字号）、重建的空格和行尾、推断的书写方向（包括旋转文本）。`search`（大小写、弹性空白）、`char_at` / `nearest_char` / `word_at` / `selection_rects`（选择）、`snap_highlight`（智能荧光笔：笔画下方的文本范围，按行给出矩形）。

## 导出

```rust
let layout = BasicTextLayout::new(FontData { data: inter_bytes, index: 0 }).unwrap(); // 或 nb-text
let ctx = ExportContext { assets: &store, backend: &*default_backend(), text: &layout, ink: InkConstants::default() };
let (pdf, report) = export_pdf(state, &ctx, &ExportOptions::default())?;
```

* 原始**矢量** PDF 页面（XObject 由 krilla/hayro-write 嵌入）、写入表单后**扁平化**注释（krilla 只嵌入内容流）、重建链接（若目标页面被导出则为内部链接）、PDF 大纲映射到导出页面；
* 墨迹：`nb-ink` 轮廓按每个笔画填充为单一路径（精确并集），荧光笔使用“正片叠底”及其颜色不透明度，位于墨迹下方；丝带位于上方；
* **函数图**（默认启用的 `graph` 功能；`EntityBody::Graph` 实体）：由 `nb-plot` 根据模型参数重新计算几何，曲线 / 坐标轴 / 刻度 / 网格 / 标记为**矢量路径**（圆头线条），标签为**真实文本**（`nb-text` 排版、嵌入子集字体 + `ToUnicode`：“时间”、“π/2”、“(3, 9)” 可以选择和搜索），包括放置信息的旋转（`tests/graph.rs`）；
* 形状（直线和 Bézier、箭头、多边形、椭圆、虚线/点、填充）、连接线（直线、正交、曲线、终端）、表格（网格 + 单元格文本）；
* PNG/JPEG/GIF/WebP 图像：裁剪（以图像像素为单位的矩形）、镜像、放置的旋转和缩放、圆角；
* 真实文本（子集字体 + `ToUnicode`）通过 `TextLayout` trait：`nb-text` 将提供其字形序列；在此之前使用 `BasicTextLayout`（单一字体、字号、颜色、链接、下划线、删除线、高亮；笔记正文分布在页面之间）；
* 选项：纸张 有/无、仅注释、页面范围、白板 → 一页大小等于内容、PDF/A-2b/3b（此时 PDF 页面按 `rasterize_dpi` 栅格化：krilla 拒绝在 PDF/A 中嵌入 PDF；创建日期必填）、标题。

图像：`export::images::export_images(state, &mut rasterizer, pages, dpi, ImageFormat::Png | Jpeg(q))`。`PageRasterizer` 钩子接收 `nb-render` 的离屏渲染（与屏幕一致）；`PdfRasterizer`（默认）先导出为 PDF，再用 PDF 引擎渲染每一页。

## Office → PDF

`office::convert_bytes(bytes, "cours.docx", timeout)` 启动 `soffice --headless --norestore --convert-to pdf --outdir <tmp>`，使用一次性的 LibreOffice 配置（`-env:UserInstallation=file:///…`），超时后终止进程并返回 PDF（用 `import::prepare` 导入）。`soffice` 依次在 `DOWZE_NOTE_SOFFICE`、`PATH`、`/Applications/LibreOffice.app`、`/usr/lib/libreoffice`、`%ProgramFiles%\LibreOffice` 中查找。`office` 功能仅在 macOS、Windows 和 Linux 上编译；其他地方由服务器完成转换（同样的 LibreOffice）。扩展名：doc(x)、odt、rtf、ppt(x)、odp、key、xls(x)、ods、csv、pages、txt。

## 测试

```text
CARGO_TARGET_DIR=target-pdf cargo test -p nb-pdf                      # 14 个单元测试 + 11 个渲染测试 + 10 个往返测试
CARGO_TARGET_DIR=target-pdf cargo test -p nb-pdf --features office    # 另加 2 个（没有 LibreOffice 时跳过转换）
CARGO_TARGET_DIR=target-pdf cargo test --release -p nb-pdf --test perf -- --ignored --nocapture
CARGO_TARGET_DIR=target-pdf cargo clippy -p nb-pdf --all-targets --all-features -- -D warnings
CARGO_TARGET_DIR=target-pdf cargo build -p nb-pdf --target wasm32-unknown-unknown
PDFIUM_DYNAMIC_LIB_PATH=$PWD/crates/nb-pdf/vendor/pdfium/mac-x64/lib cargo test -p nb-pdf   # 两个引擎
NB_PDF_UPDATE_GOLDEN=1 cargo test -p nb-pdf                            # 重新生成 golden/
```

没有第三方 PDF：`tests/common` 使用 krilla 和 lopdf 生成文件（3 页，含文本、形状、图像、链接、两级大纲、第 2 页带 `/Rotate 90` 和缩小的 CropBox；文本/复选框/单选/列表表单；1 000 页；RC4 128 加密）。测试字体：Tuffy（公有领域，`tests/fonts/`）。

| 测试 | 验证内容 |
|---|---|
| `render.rs` | 几何（`/Rotate`、CropBox）、参考图像、两个引擎的一致性、瓦片 = 3 个缩放级别下的完整渲染、四分之一圈旋转后的瓦片、夜间模式、后台渲染 + 取消、文本和搜索（包括旋转页面）、吸附荧光笔、大纲和链接、字段读取、密码（先错误后正确、取消）、有界文档缓存 |
| `roundtrip.rs` | 导入（范围、大小、序号）、导出 → 新渲染（与原始相同的矢量页面、墨迹、“正片叠底”荧光笔、可提取的真实文本、链接、大纲）、选项（范围、仅注释、PDF/A-2b）、PNG/JPEG、单页白板、填写表单后导出、旋转 / 复制粘贴背景 / 移动 / 删除 + 撤销、在旋转页面上添加边距、导入加密 PDF、图像转页面、大纲映射到笔记、纸张（横线、方格、点阵）以及分布在两页上的正文文本 |
| `perf.rs` | 1 000 页：打开、首个瓦片、200% 下的整页、使用有界缓存的 1 000 个缩略图、文本、导入、导出 |

参考图像（`golden/`，人工目视检查）：`sample_p1..3`（旋转并裁剪的页面）、`roundtrip_p1..3`（PDF 上的注释）、`annotations_only_p3`、`form_filled`、`form_exported`、`rotated_page`（跟随旋转的注释）、`add_space_right_p2`、`night_p1`、`paper_lines`、`paper_grid`、`paper_dots`。

## 测量（`--release`，Intel i9-9880H，共享机器，负载 4–23）

1 000 页 Letter 的合成 PDF（文本 + 形状，0.7 MB）。两轮运行；pdfium = chromium/8125（`mac-x64`）。

| 测量项 | hayro | pdfium |
|---|---|---|
| 打开 | **3.3–6.5 ms**，+2.3 MB | **4.2 ms**，+2.3 MB¹ |
| 1 000 页的几何信息（打开后） | 4–10 µs | 3 µs |
| 首个 512 px 瓦片（第 500 页，缩放 100%） | **5.6–9.7 ms** | **5.5–7.0 ms** |
| 200% 下的整页（12 个瓦片、4 个线程） | 11–19 ms | 12 ms（单个 pdfium 线程） |
| 1 000 个缩略图（每页一个瓦片，缓存上限 32 MB） | 0.43–0.51 秒，峰值 +55 MB | 1.1–1.5 秒，峰值 +34 MB¹ |
| 单页文本 | ≈ 2 ms | ≈ 1 ms |

¹ 仅统计 Rust 分配：不包含 pdfium 的 C++ 堆。pdfium 在单个线程上串行执行：它无法利用 4 个瓦片线程（hayro 可以）。

| 1 000 页 PDF + 100 个文本块的笔记 | 数值 |
|---|---|
| 导入（一个 `CreatePages` 操作） | 3 ms |
| **导出**（矢量页面，krilla） | **110–120 ms**，1.0 MB，峰值 +21 MB |

引擎一致性（`backends_agree`，阈值 48 级）：三张测试页上不同像素分别为 0.43%、0.03% 和 0.11%，全部位于抗锯齿边缘。

## 依赖许可

全部为宽松许可，没有 copyleft（189 个 crate，`cargo metadata`）：hayro、hayro-syntax、hayro-write、krilla、pdfium-render、skrifa、png、sha2、subsetter（MIT OR Apache-2.0）；lopdf、rustybuzz（MIT）；jpeg-encoder（(MIT OR Apache-2.0) AND IJG）；tiny-skia-path、brotli（BSD-3）；若干 Zlib、ISC（libloading）、Unicode-3.0、BSL-1.0（ryu，可选 Apache-2.0）。hayro 嵌入的标准字体：Foxit（BSD，即 pdfium 的那些字体）。pdfium 二进制：BSD-3-Clause + 第三方许可（FreeType FTL/GPL 任选 → FTL、libjpeg-turbo、zlib、ICU…），需在应用的声明中复现。

## 已知限制

* pdfium 只在 macOS x86_64 上运行过；iOS（静态）、Android、Windows、Linux 和 arm64 仅通过编译验证。
* 无法在页面渲染中途取消（pdfium 和 hayro 都没有提供实用的停止点）：取消在渲染每个瓦片之前生效。
* 导出：表单被**扁平化**（不再可交互）；源 PDF 中除链接外的注释也会被扁平化。表单文本使用 Helvetica WinAnsi（Latin-1 之外字符 → `?`）。
* 富文本：`BasicTextLayout` 只有一种字体（没有真正的粗体/斜体，没有双向文本或复杂排版）；数学块导出为 LaTeX 源码；图像图注不导出。`nb-text` 将通过 `TextLayout` 替换排版。
* 铅笔：每个笔画的平均不透明度，无颗粒感；正交连接线简化（一个折弯）。
* PDF/A：PDF 页面被栅格化（krilla 的限制）；不提供 PDF/A-1（透明度）。
* 图像裁剪按图像像素解释，圆角半径 10 pt：待确认。
* 依赖树中存在多个版本的 `hayro-syntax`（krilla 用 0.7，渲染用 0.9）和 `skrifa`：待 krilla 跟进 hayro 0.9 后减小 wasm 体积。
