# nb-transcribe — 录音转录

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

`nb-transcribe` 使用设备上的 whisper.cpp（`whisper-rs`）对笔记录音进行**事后**和**实时**
转录。它提供带时间戳的片段和单词，识别 whisper 的 100 种语言，并自动检测语言。
它把转录内容存放在笔记（`.ntb`）和笔记库中，并在 `nb-search` 中建立索引。

参考：`docs/specs/ecrans/27-transcription.md`、`docs/specs/etats-ui.md` §4.3–4.5、
`docs/specs/api-serveur.md` §14、`docs/PLAN_PRODUCTION.md` §3.6 与第 4 阶段、`docs/adr/ADR-007-audio.md`。

```text
src/
  transcript.rs  Transcript / Segment / Word（音频文件中的 ms）、不变量、JSON
  lang.rs        100 种语言（whisper 代码、法语名称）、“auto”设置
  models.rs      ggml 目录：大小、SHA-256、Hugging Face 仓库的固定修订版本
  download.rs    模型缓存：断点续传下载（Range）、SHA-256、标记文件
  pcm.rs         音频 → PCM 16 kHz：文件（nb-audio/symphonia）、采集（重采样）、
                 OggTail（正在写入的 Ogg/Opus 文件，由 ropus 以 16 kHz 解码）
  recognizer.rs  Recognizer trait（whisper、测试用的假引擎、之后的 Web/服务器）
  whisper.rs     whisper.cpp：词元 → 带时间戳的单词、语言检测、取消
  batch.rs       事后：2 min 分块、重处理的边缘、恢复点
  jobs.rs        磁盘上的恢复点（原子写入的 JSON）
  live.rs        实时：滑动窗口、局部一致（稳定前缀 + 可修订尾部）
  tapfeed.rs     通过 nb-audio 的 PCM 采集实现实时输入（缺口由 Ogg 填补）
  service.rs     单线程任务队列、下载、取消、崩溃后恢复
  persist.rs     .ntb（transcripts/<sha512>.json）与 nb-store 设置（transcript/<sha512>）
  search.rs      供 nb-search 使用的 TranscriptPart，结果 → 单词时刻
  metrics.rs     词错误率（WER）
```

## 需要了解的事项

**关键是音频，而不是录音。** 转录关联到音频 asset 的 SHA-512 指纹，
与参考应用的 `asr` 任务相同。时间以**文件**的 ms 为单位。
裁剪或拆分录音不会改变转录：视图保留与
`Segmentation` 相交的片段，并显示摘录的时间（`nb_audio::timeline::file_to_clip`）。

**模型。** 它们从不放在仓库中。首次使用时，从 `huggingface.co/ggerganov/whisper.cpp`
的固定修订版本下载到 `<cache de l'app>/whisper/`。
`.part` 文件在下载过程中计算哈希，然后校验（大小和 SHA-256）并重命名。`.sha256`
标记文件可避免启动时重新哈希。取消会保留 `.part`；下次下载通过 `Range` 请求续传。
指纹错误会删除该文件。默认：`base`（事后与实时）。
目录从 `tiny-q5_1`（32 MB）到 `large-v3`（3.1 GB）。

**事后。** 音频按 2 min 分块读取，从不全部解码到内存中。在某个分块最后 4 秒内
结束的片段会被拒绝并在下一分块中重新处理，因此被截断的单词永远不会
被确认。语言只在最初 30 秒内检测一次，然后强制使用。已确认文本的末尾作为
下一分块的上下文。每个分块之后都会写入一个恢复点
（`<cache>/transcribe-jobs/<sha512>.json`）。崩溃后，`resume_pending` 从该处继续。

**实时。** 每新增一秒音频，就对窗口（最多 24 s）进行一次识别。连续两次
处理结果一致的单词会被确认并不再变化。其余部分构成
临时尾部，每次处理时都会替换。已确认的单词组成片段，在
句末、静音 1.5 s 后或达到 15 s 时闭合。窗口在最后一个已闭合片段之后截断。
停止时，最后一次处理会确认全部内容。有三种可能的来源。**推荐来源**：`nb-audio` 的
PCM 采集（`LiveSource::Tap { reader: audio_service.subscribe_pcm(DEFAULT_TAP_CAPACITY)?, fallback:
Some(<flux>.ogg) }`）。它每 20 ms 读取文件中带时间戳的块。测得的
采集到可用音频之间的延迟平均约 13 ms，最大 70 ms。
被丢弃的块由 Ogg 补齐，否则以静音补齐。如果采集静默超过 1.5 s，
会话回退到跟随 Ogg。另外两种来源：由宿主推送的 PCM
（`LiveSession::push_pcm`），以及单独的 `<flux>.ogg` 文件（`LiveSource::OggFile`，备用）。单独
文件会增加平均约 690 ms、最大 1.27 s 的延迟，因为 `nb-audio`
逐页写入，每秒一页。

**取消。** ggml 在推理过程中（中止回调）以及分块之间检查
一个标志。主动取消会删除恢复点。

## 接入 nb-app

`nb-app` 的 `transcribe` 函数（`transcribe` 模块）：`TranscribeController::native(store,
cache_dir)`、命令 `TranscribeCommand`、每个时钟周期调用 `tick`、`view(store, note,
position de lecture)` → `TranscriptViewRecord`。在 wasm 上使用 `without_engine`：仅视图、持久化和
搜索。

## 测试

```sh
# 逻辑（无模型）：切分、恢复、实时、OggTail、.ntb、本地下载
CARGO_TARGET_DIR=target-transcribe cargo test -p nb-transcribe
# 使用 whisper.cpp 的端到端测试（下载 tiny + base 到 models/，macOS 的 `say` 语音）
CARGO_TARGET_DIR=target-transcribe cargo test -p nb-transcribe --release --test whisper_e2e -- --ignored --nocapture --test-threads=1
```

`models/` 和 `testdata/` 被 git 忽略。

## 实测（2026 年 11 月 13 日，Intel i9-9880H 8 核 / 16 线程，仅 CPU，8 个 ggml 线程）

机器被其他编译任务**压满**（16 个逻辑线程的负载均值在 30 到 260 之间）：
墙钟时间偏悲观。音频：`say` 语音（法语 Thomas 36.7 s，英语 Samantha 34.5 s）。

| 测量 | tiny | base |
|---|---|---|
| 事后 WER，法语 | 20.4% | 9.7% |
| 事后 WER，英语 | 5.0% | 5.9% |
| 检测到的语言 | fr / en，正确 | fr / en，正确 |
| 事后墙钟 RTF（负载 ≈ 60） | 0.13–0.14 | 0.24–0.28 |
| 从 Dowze Note 的 Ogg/Opus 进行的事后 WER（fr） | — | 8.7% |
| 使用 15 s 分块而非 2 min 分块的 WER（fr） | — | 9.7% |
| 模拟实时（步长 2 s）：WER fr / en | — | 7.8% / 5.0% |
| 实时：与事后的差异（实时 WER ↔ 事后）fr / en | — | 5.9% / 1.0% |
| 模拟实时：单次处理平均 / 最大（步长 2000 ms），负载 ≈ 40 | — | 1.0–1.5 s / 1.6–2.7 s |
| 真实实时（按时钟节奏写入 Ogg 文件）：RTF、最大显示延迟、WER（en，负载 31） | — | 0.47、2.2 s、4.0% |
| 取消：从请求到停止的延迟 | 49–86 ms | — |
| 崩溃（SIGKILL）后恢复：恢复位置、最终 WER（fr） | 21%，21.4% | — |

实时性**尚未在空闲机器上验证**：当负载低于核数时测试会进行检查，
否则只打印测量值。

## Web：评估与决策

模块大小和 wasm 速度：估计值（此处未测量）；模型大小：精确值。

| 方案 | 需加载的大小 | 预期速度 | 约束 | 结论 |
|---|---|---|---|---|
| whisper.cpp 编译为 wasm（Emscripten，SIMD + pthreads） | 模块 ≈ 1–2 MB + 模型：`tiny-q5_1` 32 MB、`base-q5_1` 60 MB（Cache API / IndexedDB） | 与原生相同的代码，用 128 位 SIMD 代替 AVX2，通过 `SharedArrayBuffer` 使用线程 | Emscripten（C++）工具链与 Rust 工具链并存；线程需要跨源隔离（COOP/COEP），这会破坏 Web 应用的第三方集成（YouTube 视频、远程 PDF）；wasm 内存为 32 位 | 以后可能作为**独立模块**实现，现在不做 |
| wasm 中的 candle-whisper（`wasm32-unknown-unknown`，纯 Rust） | 模块 ≈ 3–5 MB + safetensors 模型（`tiny` 75 MB、`base` 145 MB；量化后的 gguf 更小） | **单线程**（稳定版 Rust 中没有 wasm 线程），SIMD128；candle **没有**官方 WebGPU 引擎 | 与 Web 其余部分相同的工具链 | 对实时来说太慢；仅可用于事后的 `tiny` |
| burn + wgpu（WebGPU） | 同 candle | 有 WebGPU 时很快（Chrome/Edge、Safari 26） | 社区移植的 whisper，缺乏维护 | 持续关注 |
| **服务器**（`api-serveur.md` §14） | 无 | 服务器 GPU 上的 `large-v3-turbo` 模型 | 网络、`transcription_seconds` 配额 | **采用** |

基准测量（原生，这台 Intel i9-9880H 笔记本，8 核）：见测试中的测量报告
（`whisper_e2e`）。SIMD128 wasm 线程比原生 AVX2 线程慢 2 到 4 倍。
因此 `base` 在单线程 wasm 中需要数倍于实时的时间：实时在普通笔记本上
无法支撑，而一小时课程的事后处理在浏览器标签页中需要数小时。

**决策。** Web 通过服务器。`nb-transcribe` 的核心（转录、语言、
实时“稳定前缀 + 尾部”、持久化、搜索）已经可以编译为 wasm；只缺
引擎。以后一个 wasm 模块可以实现 `Recognizer` 并接入，而无需改动
其余部分。

Web 外壳使用的端点（已在 `docs/specs/api-serveur.md` §14 中描述）：

* **事后**：`POST /v1/transcriptions {recording_sha512, note_id, language: "auto"|code}` →
  `{job_id}`（音频已经是一个 asset，§6），然后 `GET /v1/transcriptions/{job_id}` →
  `{state, segments:[{start_ms, end_ms, text, speaker?}], language}`。外壳将结果
  转换为 `Transcript`（`producer.engine = "server"`，`words` 为空）并传给
  `TranscribeController::insert_transcript`：视图、持久化和搜索相同。
* **实时**：WebSocket `wss://<hôte>/v1/live-transcription`；`start {codec: opus 16 kHz mono,
  language?}`、`audio` 帧（头部 `{chunk_index, start_ms}`）、`partial {segment_id, start_ms,
  text}` → 临时尾部、`final {segment_id, start_ms, end_ms, text}` → 已闭合片段（字段与
  `LiveUpdate` 相同）、`stopped {reason}` → “实时转录已中断”横幅
  （`LiveView::incomplete`）。在服务器端，同样的局部一致（`live.rs`）可以直接配合
  whisper.cpp 运行。
