# nb-recognize — 手写、OCR 与数学

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

生产计划 §3.6 与第 4 阶段，困难功能第 5 和第 6 项（§7）；清单 §11；
界面 14（转换）与 37（图）。形状仍位于 `nb_ink::shapes`。

```text
笔画（nb-model / nb-ink） ─▶ ink::page_strokes / entity_strokes ─▶ segment（行、单词）
   ─▶ HandwritingRecognizer ── Vision（Apple）· Windows Ink · TrOCR（rten）· MyScript 插槽
   ─▶ engine::align_line：单词 ↔ 笔画标识符
   ─▶ PageRecognition ─▶ nb_search::HandwritingResult（搜索 + 墨迹高亮）
                      └▶ 文本（转换 → 文本）
笔画 ─▶ math::render_formula ─▶ MathRecognizer（Pix2Text MFR / rten）─▶ LaTeX ─▶ nb-text（Typst）
PDF / 图像 ─▶ ocr::OcrEngine（ocrs · Vision）─▶ nb_search::PdfPageText（无文本图层的页面）
index::HandwritingIndex：队列 + 后台索引的指纹
```

## 模块

| 模块 | 职责 |
|---|---|
| `ink` | `InkStroke`（带时间戳的点 + 实体标识符）；从 `NoteState` 中提取页面或选区的书写笔画（已应用放置变换，仅钢笔和铅笔）；指纹（标识符 + 边界框）。 |
| `segment` | 通过**垂直投影轮廓**分行（对点、重音符号、下伸部、断裂笔画稳健）；通过水平重叠再对间隙应用 **Otsu 阈值**分单词（回退值 0.5 × 高度）。 |
| `raster` | 自研的抗锯齿渲染，把墨迹渲染为灰度图像（供图像引擎使用）、PNG、缩放。 |
| `recognizer` | `HandwritingRecognizer` trait：`recognize_line`（必需）和 `recognize_page`（自行分词并返回每个单词笔画的引擎）。`NullRecognizer`。 |
| `engine` | `Recognizer`：分词 + 引擎 + **归属**（引擎提供笔画；否则使用单词边界框；否则文本片段 ↔ 位置）；`PageRecognition::{text, paragraph, to_search}`。 |
| `index` | `HandwritingIndex`：待处理 / 已索引 / 失败页面，优先处理当前打开的笔记，忽略过期结果，暂停（安全模式），JSON。 |
| `lang` | 清单中的 **23 种语言**（BCP 47、书写系统、Apple 与 Windows 代码），默认语言取自设备。 |
| `ocr` | `OcrEngine` trait，`needs_ocr`（页面有文本图层则跳过），转换为 `PdfPageText`（每个字符一个框）。 |
| `math` | `MathRecognizer` trait，公式的 2D 渲染，LaTeX 清理。LaTeX → Typst 的转换已存在于 `nb_text::math::latex_to_typst`：不重复实现。 |
| `commercial` | MyScript iink 的**插槽**：`CommercialInkEngine` trait、`CommercialRecognizer` 适配器（按页引擎）、`MyScriptSlot` 始终为“未配置”。无二进制文件，无密钥。 |
| `backends::vision` | Apple Vision（`VNRecognizeTextRequest`，精确模式，语言纠正），通过 objc2；行模式或页面模式；单词边界框（`boundingBoxForRange:`）；`VisionOcr`。 |
| `backends::windows_ink` | Windows Ink：`InkAnalyzer`（分词 + 系统识别）或 `InkRecognizerContainer`（按语言选择引擎）；带笔画标识符的单词。 |
| `backends::onnx` | rten（纯 Rust，wasm）：通用 `VisionEncoderDecoder`（图像编码器 + 解码器，贪心）、`TrocrRecognizer`、`MfrRecognizer`、`OcrsEngine`；`ModelSource`（`DirSource`、`BytesSource`）；自研反分词器（字节 BPE 与 SentencePiece）。 |
| `synth`（函数 `synth`） | 测试墨迹：系统字体字形 → 骨架（Zhang–Suen）→ 带抖动的时间戳笔画；用于 OCR 的印刷文本。 |

## Cargo 功能

| 功能 | 内容 | 目标平台 |
|---|---|---|
| （无） | 核心：分词、渲染、对齐、索引、语言、OCR/数学（接口）、MyScript 插槽 | 全部，包括 wasm |
| `onnx` | rten 0.28：**PaddleOCR PP-OCRv5**（Apple 之外的默认 OCR、手写回退）、Pix2Text MFR | 全部，包括 wasm |
| `trocr-research` | TrOCR —— **仅限研究**（IAM 权重，非商业）。非默认；**release** 构建缺少 `DOWZE_NOTE_ALLOW_RESEARCH_MODELS=1` 会失败（编译期断言） | 基准测试 |
| `ocrs` | ocrs 0.14 —— 轻量回退 OCR（ASCII） | 全部，包括 wasm |
| `vision` | objc2-vision 0.3 | macOS、iOS（其他平台无效果） |
| `windows-ink` | windows 0.62 | Windows（其他平台无效果） |
| `synth` | skrifa + tiny-skia，`eval` 和 `dump` 示例 | 基准测试 |

## 模型与许可

不嵌入也不提交任何内容：`sh crates/nb-recognize/fetch-models.sh [ppocr|mfr|ocrs|all|trocr-small|…]`
（`all` = PP-OCRv5 + Pix2Text MFR + ocrs，宽松许可；TrOCR 仅在明确请求时）
会下载到 `engine/models/`（已添加到 `.gitignore` 的行）。在生产环境中，外壳在
首次使用时下载，然后提供字节（`BytesSource`）或文件夹（`DirSource`）。

| 模型 | 用途 | 许可 | 大小 | 备注 |
|---|---|---|---|---|
| PaddleOCR **PP-OCRv5**：识别 `latin_PP-OCRv5_mobile_rec`（32 种拉丁语言，836 个字符）、`eslav_…`（西里尔字母）、`en_…`；检测 **PP-OCRv5 mobile**（默认）、PP-OCRv3 mobile 或 PP-OCRv5 server；方向 `PP-LCNet_x1_0_doc_ori` | OCR（Apple 之外的默认）、页面纠偏、手写回退 | **Apache-2.0**（PaddleOCR，官方 `PaddlePaddle/*` 权重） | 识别 7.9–8.0 MB/语言；检测 4.8 MB（v5 mobile）、2.4 MB（v3 mobile）、88 MB（v5 server）；方向 6.8 MB；默认 27.5 MB（检测 + 拉丁 + 西里尔 + 方向） | **Dowze Note 产物**：由我们从官方权重转换（§ 来源），指纹在 `models.sha256` 中 |
| `Xenova/trocr-small-handwritten`（来自 `microsoft/trocr-small-handwritten` 的 ONNX）—— **仅限研究** | 手写（英语） | MIT（Xenova 仓库；Microsoft 的 TrOCR 代码为 MIT；Microsoft *small* 模型的模型卡未声明许可） | 246 MB f32，63 MB int8 | 在 **IAM** 上微调，其使用条款面向非商业研究：存在需法务确认的法律风险 |
| `Xenova/trocr-base-handwritten` | 手写（英语） | MIT（Microsoft *base* 模型卡：MIT） | 1.3 GB f32，337 MB int8 | 同样的 IAM 说明 |
| `breezedeus/pix2text-mfr-1.5` | 数学 → LaTeX | MIT | 120 MB f32（编码器 87.5 + 解码器 32） | 适配印刷与手写公式的 TrOCR；**ONNX 由模型作者发布**（无第三方转换；没有可重新转换的已发布 PyTorch 权重）；固定修订 `1cef9f0`，指纹在 `models.sha256` 中 |
| ocrs `text-detection.onnx` + `text-recognition.onnx` | OCR | 代码 MIT/Apache-2.0；模型在 HierText 上训练（CC BY-SA 4.0） | 12 MB | ASCII 字母表（无重音符号）；作者不保证 URL：需我们自行托管 |
| Apple Vision | 手写、OCR | 系统 API | 0 | macOS 13+、iOS 16+ |
| Windows Ink | 手写（在线） | 系统 API | 0 | Windows 手写包 |

系统字体（Bradley Hand、Noteworthy、Chalkboard、Marker Felt、Snell Roundhand、Arial
Unicode、Hiragino、Apple SD Gothic Neo、Ayuthaya）：由基准测试**从本地读取**以
生成测试墨迹，从不复制或分发。未使用任何第三方数据集。

### 其他研究过的模型（未集成）

| 模型 | 许可 | 暂不采用的原因 |
|---|---|---|
| TrOCR large handwritten | MIT（代码） | 558 M 参数，≈ 2.2 GB f32；仅英语 |
| PP-OCRv5 中文 / 韩文 / 泰文 | Apache-2.0 | 相同模型，未下载也未测量（中文 84 MB） |
| TexTeller | Apache-2.0 | 数学非常好，包括手写，但 ≈ 1.2 GB f32：服务器候选 |
| UniMERNet small/base | Apache-2.0 | 仅有 `.pth` 权重（需做 ONNX 导出） |
| pix2tex（LaTeX-OCR） | MIT | 印刷公式；手写能力弱 |
| `fhswf/TrOCR_Math_handwritten` | AFL-3.0 | 许可宽松但文档不足；未测量 |
| 开放“在线”模型（轨迹） | — | 未找到宽松许可下达到生产质量的多语言模型（Zinnia：BSD，仅 CJK 字符；Tegaki：GPL）；检索不穷尽 |
| Google ML Kit Digital Ink（Android、iOS） | 免费，**专有**（Google 条款） | 在线，300+ 种语言，在设备上运行；Android 方面待所有者评估 |

## 模型来源（Dowze Note 产物）

PP-OCRv5 与方向分类器**由我们转换**，来源为官方 `PaddlePaddle/*` 权重（Hugging Face，修订
版本固定在 `tools/ppocr-convert.sh` 中），在**仓库之外**的隔离 Python 环境中进行：

```sh
sh crates/nb-recognize/tools/ppocr-convert.sh /chemin/temporaire   # venv、paddle2onnx、转换
DOWZE_NOTE_MODELS_SRC=/chemin/temporaire/dowze-note-models sh crates/nb-recognize/fetch-models.sh ppocr
```

1. `uv venv --python 3.12`；`paddlepaddle==3.0.0`（最后一个 macOS x86_64 wheel）、
   `paddle2onnx==2.1.0`（arm64/Linux 上的官方 wheel；在 macOS x86_64 上**从源码编译**，
   使用 protobuf 21.12 和面向 clang 21 的 `-Wno-invalid-specialization`）、
   `onnx`、`onnxruntime`、`numpy`、`pyyaml`。
2. 下载 `inference.json` / `inference.pdiparams` / `inference.yml`，取自各
   `PaddlePaddle/<modèle>` 仓库固定的修订版本。
3. `paddle2onnx --model_dir <m> --model_filename inference.json --params_filename
   inference.pdiparams --save_file <m>.onnx --opset_version 11 --enable_onnx_checker True`。
4. 词典 `dict.txt` = `inference.yml` 中的 `PostProcess.character_dict`（每行一个
   条目；引擎在末尾追加“空格”，在开头添加 CTC blank）。
5. 校验（`tools/ppocr-convert.py`，报告 `out/report.json`）：对 3 个随机条目
   和一张近乎纯白的图像，ONNX ↔ **官方 Paddle 推理**的最大差异 ≤ 1.7·10⁻⁵
   （检测 ≤ 1.2·10⁻⁶，方向 3.9·10⁻⁷）；↔ 第三方文件 `monkt/paddleocr-onnx`：
   对 v3/v5 server 检测、en、eslav 和方向**完全一致**（≤ 1.3·10⁻⁶）；
   拉丁识别**模型不同**（他们 504 类，当前官方权重 838 类）。转换是确定性的：两次运行
   产生相同的字节（SHA-256 一致）。
6. 指纹：`models.sha256`（由 `fetch-models.sh` 校验）。在所有者托管之前，
   `DOWZE_NOTE_MODELS_BASE` 指向一个暂未解析的临时 URL：
   通过 `DOWZE_NOTE_MODELS_SRC=<dossier>` 安装。

Pix2Text MFR：ONNX 由**模型作者**发布（breezedeus，MIT）—— 无第三方，也没有
可重新转换的已发布 PyTorch 权重；固定修订版本与指纹。ocrs：模型
由 ocrs 作者发布，指纹已固定。

## 平台

| 平台 | 手写 | OCR | 数学 |
|---|---|---|---|
| macOS、iPadOS、iOS | Vision（此处 23 种语言中的 22 种：除菲律宾语外全部） | Vision | Pix2Text MFR（rten） |
| Windows | Windows Ink（在线；语言 = 已安装的语言包） | **PP-OCRv5**（ocrs 回退） | Pix2Text MFR |
| Linux | **无系统 API**：仅 PP-OCRv5 识别器（Apache-2.0） | **PP-OCRv5**（ocrs 回退） | Pix2Text MFR |
| Android | 无系统 API；仅 PP-OCRv5 识别器，或 ML Kit Digital Ink（专有，JNI） | **PP-OCRv5**（或 ML Kit，专有） | Pix2Text MFR |
| Web（wasm） | 仅 PP-OCRv5 识别器 —— 或服务器 | **PP-OCRv5** | Pix2Text MFR —— 或服务器 |

`backends::default_ocr(open)` 的选择：Apple 上用 Vision，否则 PP-OCRv5（v5 mobile 检测 +
拉丁 + 西里尔 + 方向分类器，若已安装），否则 ocrs。`nb-app`：`RecognitionService::set_ocr_backend`，然后
`ocr_into_search`（无文本图层的页面）。

## 实测

Intel Core i9-9880H（8 核，MacBook Pro 2019），macOS 26.6，release，`examples/eval.rs` 和 `examples/page.rs`。**合成
墨迹**：20 个英语句子 × 6 种手写字体（120 行）+ 其余 22 种语言各 3 句（菲律宾语没有
Vision 引擎，未测量）。CER/WER 在转为小写并去除标点后计算。“笔画 ↔ 单词”：在
正确读出的单词中，所关联笔画与真值完全一致的比例。

### 手写

| 引擎 | 行数 | CER | WER | 延迟 / 行（中位、p90） | 笔画 ↔ 单词 |
|---|---|---|---|---|---|
| Vision — 英语 | 120 | 0.7% | 2.8% | 302 ms、324 ms | 96% |
| Vision — fr / es / it / pt / nl / vi | 各 3 | 0.9–2.7% | 5–8% | ≈ 300 ms | 94–100% |
| Vision — ja / ru / zh-Hans / zh-Hant | 各 3 | 0% | 0% | 230–340 ms | 100% |
| Vision — da / nb / ko / th | 各 3 | 2–3% | 17–33% | ≈ 300 ms | 100% |
| Vision — de / tr / id / ms / pl / sv / uk | 各 3 | 6.5–10.4% | 33–53% | ≈ 300 ms | 92–100% |
| TrOCR small f32（rten，**仅限研究**）— 英语 | 120 | 0.2% | 0.9% | 315 ms、380 ms | 89% |
| **PP-OCRv5 rec latin**（Apache-2.0，我们的转换）— 英语 | 120 | 0.7% | 3.4% | **32 ms**、43 ms | 90% |
| PP-OCRv5 rec english — 英语 | 120 | 0.5% | 3.0% | 32 ms、45 ms | 89% |
| PP-OCRv5 rec latin — nl / fr / it / da / ms / pt / fil | 各 3 | 1.1–4% | 6–25% | 26–44 ms | 89–100% |
| PP-OCRv5 rec latin — nb / es / de / id | 各 3 | 4.6–7.6% | 25–46% | 30–42 ms | 86–100% |
| PP-OCRv5 rec latin — pl / sv / tr / vi | 各 3 | 8.8–12.2% | 44–58% | ≈ 30 ms | 71–100% |
| PP-OCRv5 rec eslav — ru / uk | 各 3 | 0% / 16% | 0% / 73% | 31 ms | 100% |
| TrOCR small **int8**（rten） | 20 | 95% | 100% | 180 ms | — |
| TrOCR base **int8**（rten） | 20 | 146% | 127% | 3.0 s | — |

**宽松许可的手写回退**：仅使用 PP-OCRv5 识别器，对由笔画渲染出的行，英语的读取效果
几乎与 TrOCR 一样好（CER 0.5–0.7% 对 0.2%），**快 10 倍**，覆盖 32 种拉丁语言 + 西里尔字母，
采用 Apache-2.0：这是 Apple/Windows 之外推荐的回退方案（`PaddleHandwriting`）。它在重音符号上丢失得比 Vision 多。

10 行的页面（431 个笔画）：**Vision 页面模式 1.0 s**（100 ms/行，每次调用的固定 Vision
开销被摊薄 —— 默认模式），Vision 行模式 3.0 s，TrOCR small 3.1 s。
分词：80% 的行单词数完全正确（错误：下伸部
穿到下一个字母下方，“fox jumps”）。

解读：Vision 在英语/法语之外的错误主要来自**重音符号**
（ö → o、ü → u、ı → i、ą → a）和孤立字母；英语和 CJK 书写在这份
干净墨迹上几乎完美。TrOCR small（仅英语）在这里的英语上比 Vision
更好，但在**真实**手写（IAM）上公布的数值，*small* 约为
4% CER，*base* 为 3.4%：合成墨迹比真实
手写更容易。**int8** 模型（Xenova 导出的动态量化）在 rten 0.28 下会
输出空白或错误文本：只能在修复后使用（或使用 f16 / f32）。

### OCR（印刷文本，Arial Unicode 28 px；6 行带重音符号的页面，英文 10 行）

| 引擎 | en | fr | de | pl | tr | ru | 延迟 / 页（原生） |
|---|---|---|---|---|---|---|---|
| ocrs（12 MB） | 0% | 10.8% | 8.9% | 11.3% | 13.7% | 94% | 0.32–0.50 s |
| **PP-OCRv5，检测 mobile v5**（20.7 MB） | 0% | **0%** | 0.4% | **0%** | **0%** | 0% | **0.14–0.39 s** |
| PP-OCRv5，检测 mobile v3（18.4 MB） | 0% | 0% | 0% | 0% | 1.4% | 0% | 0.15–0.42 s |
| PP-OCRv5，检测 server v5（104 MB） | 0% | 0% | 0% | 0% | 0.5% | 0% | 0.58–1.47 s |
| Vision（Apple） | 0% | 0% | 0.4% | 0% | 0% | 0% | 0.86–2.4 s |

CER，使用**我们**转换的官方权重（当前拉丁识别，836
个字符）。最先尝试的第三方转换（`monkt/paddleocr-onnx`）带有
**旧版**拉丁识别（504 类），会丢 ą、ż、ı（pl 4.5%，tr 3.7%）；
当前官方权重在这里无误地读出波兰语和土耳其语。ocrs 会把每个
带重音符号的字母替换为“?”。**PP-OCRv5 是 Apple 之外的默认 OCR**（v5 mobile
检测）；ocrs 仍作为轻量回退。

**Wasm**（`wasm32-unknown-unknown` + SIMD128 探测程序，Node 26，单线程）：模块 4.5 MB
（gzip 后 1.2 MB）；加载 0.1 s（mobile 检测 + 拉丁）；3 行页面 **1.5–2.3 s**，文本
与原生一致；使用 server 检测时，每页 8–9 s。

**旋转页面**（`RotationMode`，`examples/rotation.rs`：3 个 fr/de/en 页面分别旋转 0°、
90°、180°、270°，v5 mobile 检测 + 拉丁）：

| 模式 | CER 0° | 90° | 180° | 270° | 方向正确 | 平均时间 / 页 |
|---|---|---|---|---|---|---|
| 不纠偏 | 0% | 99.7% | 83.4% | 100% | 3/12 | 116 ms |
| 试算（框形状，再置信度） | 0% | 0% | 0% | 0% | 12/12 | 256 ms（+120%） |
| **PP-LCNet_x1_0_doc_ori 分类器**（6.8 MB，Apache-2.0） | 0% | 0% | 0% | 0% | 12/12 | **185 ms（+60%）** |

模式 `Auto`（默认）：若已安装则用分类器，否则用试算。正置页面
用试算只需一次读取（置信度 ≥ 0.9）；分类器为每页增加 ≈ 70 ms
（Intel i9，一次调用）。最初的测量在高负载机器上进行，得到 275 / 661 /
467 ms：比例相同。倾斜文本（非 90° 整数倍的角度）未处理。

### 数学（Pix2Text MFR 1.5，rten）

10 个公式中 6 个完全正确（`x^{2}+2x+1`、`y=3x-5`、`\frac{a+b}{2}`、`\sqrt{x}`、`2x+3=7`、
`x^{3}-x`）；错误：大小写（`\frac{I}{X}`、`e^{X}`）、`c` 读成 `e`、`f(x)=x+1` 读错。
中位延迟 346 ms；加载 0.24 s。5 个公式直接进入 `nb-plot`。

### 体积与 wasm

| 项目 | 大小 |
|---|---|
| 探测用 wasm 模块（nb-recognize + rten + TrOCR，release，LTO，SIMD128） | 4.5 MB（gzip 后 1.2 MB） |
| TrOCR small f32 / int8 | 246 MB / 63 MB |
| TrOCR base f32 / int8 | 1.3 GB / 337 MB |
| Pix2Text MFR 1.5 f32 | 120 MB |
| ocrs（检测 + 识别） | 12 MB |

**Wasm 已执行**（不只是编译）：探测程序（`wasm32-unknown-unknown`，SIMD128）在 0.65 s 内
从字节加载 TrOCR small f32，并在 Node 26 下**2.2 s** 读取一行（V8，
单线程），文本与原生一致。未在真实浏览器中测试；246 MB 的模型需要
下载并保留在内存中：在 Web 上，优先使用服务器或更小的模型。

## 建议

**给所有者的建议。**

1. **Apple（iPad、iPhone、Mac）：Vision** —— 免费，23 种语言中的 22 种（不含菲律宾语），
   页面模式下约 100 ms/行，在干净墨迹上对英语、法语、西班牙语、意大利语、
   葡萄牙语、荷兰语、日语、中文、俄语的识别质量很好；在重音符号
   （德语、波兰语、瑞典语、土耳其语、乌克兰语）上较脆弱。这是 Notability 的主要
   平台：**在 Apple 上，Vision 足以启动手写搜索和文本转换**。
2. **Windows：Windows Ink**（系统在线识别，语言 = 已安装的语言包）——
   代码已就绪，待在 Windows 机器上验证。
3. **Linux、Android、Web：PP-OCRv5**（Apache-2.0）—— 默认 OCR（法语、德语、波兰语、
   土耳其语的重音符号正确）、旋转页面纠偏，以及手写回退（英语
   CER 0.5–0.7%，每行 32 ms，拉丁与西里尔语言），每语言 8 MB；模型
   由我们从官方权重转换（来源清白）。TrOCR 转为**仅限研究**（IAM）。它在重音符号上仍
   不如 Vision，也不读取轨迹；若要在 Apple 和 Windows 之外以 23 种语言获得一致质量，
   **MyScript iink** 仍是唯一选择（或 Android 上免费但专有的 ML Kit Digital Ink）。
4. **建议决策**：从不用 MyScript 开始（Vision + Windows Ink + TrOCR 英语作为回退，
   仅在缺少引擎处用于研究），在**真实**手写笔记上测量（观察基准），
   仅在要求 Android / Web / Linux 在 23 种语言上达到对等时才授权 MyScript ——
   `commercial` 插槽允许接入它而无需改动其余部分。数学：各处都用 Pix2Text MFR（MIT）；
   若质量不足，服务器端用 TexTeller。

## 测试

`cargo test -p nb-recognize`（核心 12 个测试；带 `synth,onnx,vision` 时为 15 个）；`tests/backends.rs`（针对真实引擎的 5 个测试，缺少模型或字体时跳过：TrOCR + 笔画归属、Pix2Text、Vision 法语页面/行带笔画、Vision OCR、ocrs OCR）；`cargo test -p nb-recognize --features synth`
（字形骨架）；`cargo check -p nb-recognize --features onnx,ocrs --target wasm32-unknown-unknown`；
`windows_ink.rs` 在一个探测 crate 中通过 `cargo check --target x86_64-pc-windows-msvc` 验证
（整个 crate 无法交叉检查到 Windows：`nb-store` 的 `libsqlite3-sys` 需要
Windows 的 C 头文件）。基准：`cargo run --release -p nb-recognize --example eval --features synth,onnx,ocrs,vision`。

## 未验证 / 局限

- **仅有合成墨迹**：字体字形骨架化 + 抖动。未在
  真实手写上测量（手头没有无版权限制的数据集，也没有平板）：这些数字
  **偏乐观**，尤其是 TrOCR 和数学。英语之外每种语言仅 3 句：
  置信区间较宽。
- **Windows Ink**：已编译（`cargo check --target x86_64-pc-windows-msvc`），从未运行。
- **iOS / iPadOS**：Vision 仅在 macOS 上运行过；同一份 objc2 代码面向 iOS
  （此处未为 iOS 编译）。
- **Android**：未集成任何内容（专有的 ML Kit 待决定；也可以选择开放模型）。
- **Wasm**：在 Node 下运行，不在浏览器中；ocrs 未在 wasm 下运行（已编译）；
  `nb-recognize` 为搜索类型拉入 `nb-search` → `nb-store`（以及 `wasm-bindgen`）。
- **int8 模型**：在 rten 0.28 下输出错误（TrOCR）；原因未分析。
- **语言**：TrOCR 忽略语言（英语）；Vision 接收语言 + 英语作为回退。
  无自动语言检测。
- **分词**：并排的列不分离；严重倾斜的手写未
  测试；连写的草写词被当作单个词（之后由引擎拆分）。
- **数学**：多行公式、矩阵、方程组未测试；孤立字母的大小写
  不可靠。化学与单位（清单 §11）未测试。
- **图**：实体 `EntityBody::Graph`（操作 `CreateGraph` / `ModifyGraphs`，Dowze Note
  扩展）；在 `.ntb` 中，扩展条目 `dowze-note/ext-ops`（由 Dowze Note 回读，其他
  读取器忽略：笔记在那里显示时没有其图）。渲染、触摸命中和 PDF 导出中
  尊重旋转与缩放；标签不会随剪切一起旋转
  （不合规的放置会在别处被拒绝）。
- **PP-OCRv5**：旋转 90°/180°/270° 的页面会纠偏；倾斜文本（其他角度）
  未处理（边界框轴对齐）；中文、日文、韩文、泰文未测量；在 Node 下的 wasm 中
  运行，不在浏览器中。产物需所有者托管
  （`DOWZE_NOTE_MODELS_BASE`，暂未解析的临时 URL）。
- **索引**：识别在调用线程上运行（空闲时一次一页）；尚无
  专用后台线程。单词 ↔ 笔画归属不持久化（重新计算）。
- 模型许可：取自 Hugging Face 模型卡和仓库；IAM 问题
  （TrOCR）与 HierText CC BY-SA（ocrs）待法务确认。
