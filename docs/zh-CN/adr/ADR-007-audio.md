# ADR-007 — 音频：纯 Rust 的 Opus、逐秒写入的 Ogg、笔记音频时钟、WSOLA

[Français](../../adr/ADR-007-audio.md) | [English](../../en/adr/ADR-007-audio.md) | **简体中文**

> 本文是[法语原文](../../adr/ADR-007-audio.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

- **状态**：提议（阶段 2，已在 `engine/crates/nb-audio` 中实现）
- **日期**：2026 年 11 月 13 日
- **范围**：采集、编码、持久存储与恢复、播放、速度、声音设置、同步回放、剪辑、导出；平台钩子（休眠、中断、iOS 会话、系统声音）
- **相关文档**：`docs/PLAN_PRODUCTION.md` §3.1（`nb-audio`）、§4 阶段 2、§7 第 7 项；
  `docs/INVENTAIRE_FONCTIONS.md` §9；`docs/specs/ecrans/26-audio.md`；`docs/specs/etats-ui.md` §4.1；
  `docs/specs/persistance.md` §8、§10；`docs/specs/format-ntb.md` §4（`AudioTime`）、§6.12；
  `engine/crates/nb-audio/README.md`

## 背景

同步回放（墨迹按音频节奏重新出现，点击笔迹跳到它被写下的时刻）是计划中最难的 15 个功能之一。它依赖三点：每个操作都有音频时间戳（`Op::audio_time`）、分段录制（`CreateRecording`/`ModifyRecording`、`Segmentation`），以及声音不丢失（崩溃、断电）。目标从浏览器（wasm，无线程）到 iPad。参考应用在 Web 上通过 `MediaRecorder` 以 webm/opus 或 mp4 录制，码率 64 kbit/s，按 1 s 分片。

约束：100% Rust；所有平台使用同一套编解码代码（iOS 上不链接 C 库，也不为 wasm 编译 C 库）；许可证与 MIT/Apache 兼容。

## 决策

### 1. 编解码器：Opus 64 kbit/s 单声道 48 kHz，由 `ropus` 编码，由 `symphonia` + `symphonia-opus` 解码

| 方案 | 优点 | 缺点 | 结论 |
|---|---|---|---|
| **ropus**（libopus 的 Rust 移植，定点） | 与 xiph 参考实现逐位一致；纯 Rust；wasm；BSD-3 | 较新（0.12）；MSRV 1.88 | **编码** |
| `opus` / `audiopus`（libopus） | 经过验证 | 需要为 iOS、Android、wasm 编译 C | 放弃 |
| `MediaRecorder` / WebCodecs（仅 Web） | 无需携带任何库 | 两种格式（webm、Safari 上的 mp4）、两条代码路径 | **Web 备用**（`WebMediaRecorder`） |
| **symphonia 0.6 + symphonia-opus** | 纯 Rust；Ogg、WebM、MP4/M4A（AAC）、MP3、WAV、FLAC；MPL-2.0（按文件 copyleft，兼容） | `isomp4` 0.6.1 错误读取 `pre-skip`（来自 `dOps`） | **解码** |

设置：应用类型"Audio"（波形保真度优于"VoIP"：在测试的合成语音上相关性
> 0.9，而后者为 0.74）、`Signal::Voice`、VBR、复杂度 8、关闭 DTX（每 20 ms 一帧：文件时长保持精确）。

### 2. 容器：由我们写入的 Ogg Opus，每秒一页

Ogg 写入器（CRC、lacing、RFC 7845 granule）约 300 行，可精确控制页面：一页 = 50 个包 = 1 s，每页写入并刷新到系统，每 10 页同步到磁盘。最后一个包被保留，使最终页（`EOS`）携带准确的结束 granule（`pre-skip + échantillons réels`，裁剪最后一帧）。崩溃最多丢失约 1 s；断电最多约 10 s。`ogg::recover` 保留最长的有效页前缀，并在最后一页设置 `EOS`。不写 WebM（只读）：Ogg 足够且易于修复。

**已修复的陷阱**：granule 统计的是**解码后的**采样数，包含 `pre-skip`；流结束需要向编码器推入 `pre-skip` 个静音采样（`OpusEncoder::finish`）。Dowze Note 解码器丢弃时间戳低于轨道延迟（`track.delay`）的帧，而 symphonia 自身不做这件事。

### 3. 持久流与校验（`persistance.md` §8）

一个流 = 添加的音频 + 文本记录（`StreamMeta`：id、笔记、开始时间、MIME、时长、录制片段、最后更新、已关闭），以原子方式替换。原生：`FileStreamStore`（`<id>.ogg`、`<id>.meta`）；Web：内存中的块（`MemoryStream`），由外壳存入 IndexedDB（`audioSegment`）。停止时：≤ 3,000 ms → 丢弃；否则 SHA-512 → `AssetMeta` → `CreateRecording`（不进入撤销记录）。启动时：未关闭且最后更新超过 30 s 的流会被修复并以同样方式校验。

### 4. 笔记音频时钟

`format-ntb.md` §6.12：操作的时间取 `audio_time`，否则取 `client_time`，位于与录音的 `[StartTime, EndTime]` 共用的 **Unix 毫秒时钟**上。Dowze Note 在采集期间写入：`audio_time = début + durée enregistrée`（暂停期间冻结，在两个接收块之间按 ≤ 100 ms 插值）。影响：

- `EndTime − StartTime` = **文件**时长（而非实际时间）；不含暂停；
- 录制片段（暂停/继续）成为 `Segmentation` 中**连续**的段；
- 暂停期间书写的墨迹归到暂停的时刻；
- 采集之外书写的墨迹保留 `client_time`，不指向任何录音。

`nb_model::op::Op::audio_time` 的注释（"当前录音中的位置"）与规范矛盾；nb-audio 遵循规范（绝对时钟），并将此问题报告给 `nb-model` 的所有者。

**笔迹约定**：`nb-app` 校验一条笔迹时，`audio_time` = **落笔时**的时钟，`audio_duration` = 抬笔 − 落笔。笔迹从 `audio_time` 到 `audio_time + audio_duration` 按弧长比例显现；点击笔迹跳到落笔时刻。

### 5. 分段、时间线、剪辑

`Segmentation` = 文件中**保留**的片段。裁剪和拆分不重写音频：拆分会在**同一资产、同一区间**上创建第二个 `CreateRecording`，携带后半段的段，因此同步保持精确。合并同一资产的两个片段会合并其段；合并不同录音会生成新资产，其中每段音频保留其在时钟上的位置（它们之间的空隙编码为静音，由分段去掉；最大间隔 6 h）——导入的音频不允许此操作（参考应用的规则）。播放时间线按列表顺序（Z，否则按创建顺序）把所有录音中保留的段首尾相接。

### 6. 播放：拉取式引擎、WSOLA、声音设置

`PlaybackEngine`（无 I/O）：时间线 → 带精确跳转的流式解码（80 ms 预卷）→ WSOLA（帧 32 ms、Hann 50%、搜索 ±8 ms、1× 时完全一致），实现 0.5–2× 变速不变调 → 5 段均衡器和"人声增强"（高通、临场感、4:1 压缩器、软限幅器）→ 重采样到输出。每个采样保留其源位置：显示的位置和墨迹回放精确跟随听到的内容。原生：`RealtimePlayer`（馈送线程 + `rtrb` 缓冲区 100 ms，每次跳转时清空）。Web：WebAudio 回调调用 `render`（`ManualPlayer`）。自行实现 WSOLA（约 250 行）避免依赖较新的库，并保留位置跟踪。

### 7. 采集与平台

| 平台 | 采集 | 休眠 | 中断 |
|---|---|---|---|
| macOS、Windows、Linux | cpal → `rtrb` → 编码线程 | IOKit / `SetThreadExecutionState` / `systemd-inhibit` | cpal 的 `DeviceChanged`、`DeviceNotAvailable` → 切换到默认输入，否则停止并保存 |
| iOS / iPadOS | cpal（CoreAudio）；`AVAudioSession` `PlayAndRecord` + `DefaultToSpeaker` + `AllowBluetoothHFP` | 后台音频会话 | 外壳将通知转换为 `Interruption` |
| Web | `getUserMedia` → AudioWorklet（Blob URL）→ Rust Opus；`MediaRecorder` 作为备用 | Screen Wake Lock（外壳） | `devicechange`（外壳） |
| 系统声音（桌面，阶段 5） | `SystemAudioCapture` trait + `Mixer2` 混音器 | — | — |

系统声音：见 §10。

### 8. 集成：`AudioService`，不依赖 `nb-app`

`nb-audio` 只依赖 `nb-model`。`AudioService` 负责状态机（`etats-ui` §4.1）、预留、自动停止、消息（规范中的键）、播放与同步回放；它发出事件（`CommitRecording`、`Commit`、`StoreAsset`、`Notice`），由 `nb-app` 应用到当前笔记和 `nb-store`。时间由宿主传入：服务是确定性的，可在无硬件的情况下测试。

### 9. 实时 PCM 直采（转录）

`nb-transcribe` 的实时通道原先跟随不断增长的 Ogg 文件：因此看到的音频约有一秒延迟。会话现在把每个接收到的块发布给订阅者（`subscribe_pcm`）。块为单声道 48 kHz，携带其在文件中的位置和在时钟上的时刻。采集侧使用两个预分配的 `rtrb` 缓冲区，避免分配和加锁。装不下的块整个丢弃并计数。订阅者重建与文件对齐的连续流：用 Ogg 填补空隙，否则用静音。若该直采没有声音，则回到跟随文件。

在负载较高的机器上测得的采集到可用于实时转录之间的延迟：

| 路径 | 平均 | 最大 |
|---|---|---|
| Ogg 跟随 | ≈ 690 ms | ≈ 1.27 s |
| PCM 直采 | ≈ 13 ms | ≈ 70 ms |

原生端还需加上编码线程和设备缓冲，最多 10 ms。

### 10. 会议：麦克风 + 电脑声音（阶段 5）

**一条混合流，而非两条音轨。** `CreateRecording` 只携带一个资产（`format-ntb.md` §6.12）。参考应用录制"麦克风，可能与本机声音混合"（`persistance.md` §8.1）。转录、回放和导出只读取一条流。因此 `MeetingMixer` 将两个来源混为单声道，每个来源有独立增益。

**一个时钟。** 麦克风是主来源：它决定计时器、笔记时钟和文件时长。系统声音经过自适应重采样器和 60 ms 队列。PI 控制器（1 s 滤波误差、抗积分饱和、±2,000 ppm）补偿两个设备之间的漂移。若系统声音静音（没有播放时 WASAPI 不提供数据），队列会重新预填，同时保留已有的补偿。

**回声。** 不戴耳机时，麦克风会拾取从扬声器传出的远端参与者声音。系统声音激活时，麦克风衰减 6 dB（起音 10 ms、释放 300 ms）。戴耳机时设置 `duck_db = 0`。没有自适应回声消除：这是一个未解决的问题。

PCM 直采（§9）与文件一样接收混合后的信号。

**引擎：**

| 平台 | 引擎 | 权限 | 已验证 |
|---|---|---|---|
| macOS 14.2+ | Core Audio 进程采集：除 Dowze Note 外的所有声音，私有聚合设备，其默认输出作为时钟 | "系统音频"，没有公开 API 可查询：先为 `Unverified`，一旦收到非零采样即变为 `Granted` | 已在本机运行：采集和聚合能启动（48 kHz 立体声），但输出**静音**，因为测试进程未获权限 |
| macOS 13+（备用） | ScreenCaptureKit，仅音频 | "屏幕录制"，由 `CGPreflightScreenCaptureAccess` 读取（此处为 `NotDetermined`） | 已编译，因无权限未运行 |
| Windows 10+ | 默认输出上的 WASAPI 回环 | 无 | `clippy`（针对 `x86_64-pc-windows-msvc`） |
| Linux | 通过 cpal 的 PulseAudio 宿主的 `<puits>.monitor` 源（纯 Rust 客户端，也支持 `pipewire-pulse`） | 无 | `clippy`（针对 `x86_64-unknown-linux-gnu`），并提供伪 `alsa.pc` 供 alsa-sys 的 pkg-config 探测 |
| iOS、Android、Web | 仅麦克风（`Unsupported`） | — | — |

**请求的来源：** `SourceSelection::{Microphone, System, Both}`。若在"两者"模式下系统声音失败，麦克风单独继续，并显示消息 `errorRecordingNoSystemAudioTitle`。在"仅系统"模式下，拒绝启动。

## 暂定值（待台架测量）

音量表与警告阈值（小音量 −50 dBFS RMS 持续 10 s、数字静音 5 s 后无声、峰值 ≥ −45 dBFS 视为有声）、均衡器频段、人声增强设置、墨迹高亮持续时间（1.5 s）、未来内容的不透明度（0.25）。跳转按钮为 **10 s**（iPad 规范）；该批次的需求文档写的是 15 s：`skip(delta)` 接受任意值。

## 影响

- 正面：所有平台只有一种编解码器和一种文件格式；崩溃恢复已测试；裁剪、拆分和合并后同步仍然精确；服务无需麦克风即可测试。
- 负面：M4A 导出为 Opus-in-MP4（Chrome、Firefox、Safari 17+、较新的 QuickTime 可读），而非 AAC；为获得最大兼容性，还需接入 AAC 编码器（Apple 上的 AudioToolbox、Windows 上的 Media Foundation）。symphonia 0.6.1 的 MP4/Opus 解码存在 `pre-skip` 缺陷。1 s 页面：崩溃时最多丢失约 1 s。
