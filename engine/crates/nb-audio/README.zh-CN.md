# nb-audio — Dowze Note 的音频

[Français](README.md) | [English](README.en.md) | **简体中文**

> 本文是[法语原文](README.md)的简体中文译文。如与法语版本存在差异，以法语原文为准。

`nb-audio` 在笔记记录过程中录制音频、回放音频、将墨迹与声音同步
（“同步回放”）并剪辑录音。全部用 Rust 实现，包括编解码器：

- Opus 由 `ropus` 编码，它是 xiph 参考实现的 Rust 移植，产生相同的字节；
- 解码通过 `symphonia` 和 `symphonia-opus`。它读取 Ogg/Opus、WebM/Opus、M4A/AAC、MP3、
  WAV、FLAC 和 Vorbis。

该 crate 可编译到 macOS、Windows、Linux、iOS 和 `wasm32-unknown-unknown`。它只依赖
`nb-model`。

参考：`docs/adr/ADR-007-audio.md`（决策）、`docs/specs/ecrans/26-audio.md`、
`docs/specs/etats-ui.md` §4.1、`docs/specs/persistance.md` §8 和 `docs/specs/format-ntb.md` §6.12。

```text
src/
  pcm.rs          格式、转换、测试信号、m:ss 计时器
  resample.rs     流式采样率转换（多相加窗 sinc）
  meter.rs        音量表；“音量过低”和“无声音”提醒；无声 15 min 后停止
  opus.rs         Opus 编码器（64 kbit/s、单声道、48 kHz、20 ms 帧）、OpusHead、OpusTags
  ogg.rs          逐页写入 Ogg、读取页、修复被截断的文件
  container.rs    用于导出的 WAV 和 M4A（MP4 中的 Opus）
  decode.rs       带精确跳转的流式解码（80 ms 预卷、编码器延迟）
  session.rs      录制会话：暂停（录制片段）、音频时钟、校验、恢复
  store.rs        磁盘上的流（<id>.ogg 和 <id>.meta）、待校验的流（原生）
  timeline.rs     保留的片段、多条录音的时间轴、回放 ↔ 音频时钟
  stretch.rs      WSOLA：0.5× 至 2× 速度且不改变音高
  dsp.rs          5 段均衡器、人声增强（压缩器、限制器）
  player.rs       回放引擎：时间轴、跳转、速度、效果、任意频率输出
  output.rs       原生 cpal 输出（供给线程和实时缓冲区）
  tap.rs          实时 PCM 采集（转录）：带时间戳的块，无内存分配
  replay.rs       同步回放：可见状态、渐进描迹、触摸跳转
  edit.rs         重命名、裁剪、拆分、合并、删除、重排、导出 → op
  capture/        录音器：cpal（原生）、Web（AudioWorklet、MediaRecorder）、合成；
                  mix.rs：麦克风 + 系统声音混合（漂移、回声衰减）；
                  system/：系统声音（macOS Core Audio 采集 + ScreenCaptureKit、
                  Windows WASAPI 回环、Linux PulseAudio/PipeWire 监视器）
  platform/       保持唤醒、中断、iOS 音频会话
  service.rs      AudioService：面向 nb-app 的门面
```

## 需要了解的事项

**音频时钟。** 每个 op 都有一个音频时间：其 `audio_time`，否则其 `client_time`。该时间
以 Unix ms 计，与录音的 `StartTime` 和 `EndTime` 在同一时钟上。采集
期间，`audio_time` 等于录音开始时间加上已录制时长。暂停期间
保持不变。
笔画在校验时使用触控笔接触屏幕那一刻取得的 `audio_time`，以及
`audio_duration` = 触控笔抬起时刻 − 接触时刻（单位 ms）。

**片段。** `Segmentation` 列出文件中保留的部分。每次暂停和继续
都会创建一个录制片段，各片段首尾相接无空隙。裁剪和拆分从不重写
音频。拆分会在同一个 asset 上创建第二条录音，因此墨迹始终保持同步。

**持久性。** 文件每秒写入一个 Ogg 页，磁盘每
10 页同步一次。因此崩溃最多丢失约 1 s。时长不超过 3 s 的流会被丢弃。被放弃
超过 30 s 的流会被修复，然后在下次启动时校验。

**回放。** 每帧调用 `ReplayController::update(position)`。被描迹的
实体接收不透明度、高亮以及要绘制的路径比例（`partial_path`）。
`seek_time_for_entity` 提供反向映射：触摸实体即返回它
被写入的时刻。`ExactReplay` 计算某一时刻的精确状态：移动和
删除都会被考虑，结果在两个 op 之间缓存。

**实时 PCM 采集。** `AudioService::subscribe_pcm(capacité)` 返回一个 `PcmTapReader`：48 kHz
单声道块，每个块都带有它在文件中的位置以及在笔记时钟上的时刻。
它们在采集过程中陆续到达，无需等待一秒一次的 Ogg 页。在
采集侧既无内存分配也无锁：采集使用两个预分配的 `rtrb` 环形
缓冲区。如果订阅者落后，整块会被丢弃并计数（`dropped_blocks`、
`dropped_samples`）。`recording_stream()` 给出当前流的标识符，从而得到其 `.ogg` 的路径。

**会议。** `AudioService::set_sources(SourceSelection::Both)` 同时录制麦克风和系统声音，混合为一条流并使用麦克风时钟（漂移会被校正）。
`system_audio_status()` 和 `request_system_audio_permission()` 给出引擎、权限以及
要打开的系统设置。视图模型暴露 `mic_level`、`system_level`、`mix_stats` 和
`system_audio`。

## 接入 nb-app

`AudioService`（整个应用仅一个）的构造需要：

- 一个录音器工厂：原生平台用 `CpalFactory::new(<données>/audio-streams)`，Web
  用 `WebFactory`；
- `SystemKeepAwake`，用于防止进入休眠；
- 一个播放器创建器：原生平台用 `RealtimePlayer::new(engine, None)`，Web 用 `ManualPlayer`；
- 一个 UUID 生成器。

时间（`now_ms`）始终由宿主提供。

命令：`start_recording`、`skip_countdown`、`pause_recording`、`resume_recording`、
`stop_recording`、`select_input`、`toggle_playback`、`play_recording`、`seek`、`skip`、`scrub`、
`set_speed`、`set_voice_boost`、`set_eq`、`tap_entity`、`tap_char`、`rename`、`trim`、`split`、
`delete`、`reorder`、`merge`、`export`。

每帧，宿主调用：

- `tick(now)`；
- `view_model(note affichée)`；
- `replay_frame()` 和 `replay().entity_state(id)` 用于渲染；
- `note.set_audio_time(service.audio_time(note, now))`，在验证 op 之前调用。

需要处理的事件：

| 事件 | nb-app 执行的操作 |
|---|---|
| `CommitRecording` | 存放 asset，发布该 op（不带撤销条目），然后调用 `commit_settled(stream_id)` |
| `Commit(ops)` | 用 `note.commit_group` 发布（可撤销） |
| `StoreAsset` | 在随后的 `Commit` 之前存放 asset |
| `Notice` / `DismissNotice` | 显示或关闭 toast（规范中的键） |

在退出、删除笔记或切换笔记之前，nb-app 调用 `guard(action)`。
启动时，它调用 `recover_streams(now)`。

## 测试

```sh
CARGO_TARGET_DIR=target-audio cargo test -p nb-audio
CARGO_TARGET_DIR=target-audio cargo clippy -p nb-audio --all-targets -- -D warnings
CARGO_TARGET_DIR=target-audio cargo clippy -p nb-audio --target wasm32-unknown-unknown -- -D warnings
CARGO_TARGET_DIR=target-audio cargo clippy -p nb-audio --target aarch64-apple-ios -- -D warnings
# 真实麦克风（可能需要等待 macOS 的麦克风访问授权）：
CARGO_TARGET_DIR=target-audio cargo test -p nb-audio --test real_device -- --ignored --nocapture
```

测试覆盖：

- 编码 → 解码往返（长度精确、相关性 > 0.9）；
- 样本级精确跳转；
- 修复被截断的文件，包括内存中和磁盘上；
- 增量写入；
- 暂停与继续（录制片段、时钟冻结）；
- 多条裁剪后录音的时间轴；
- 0.5–2× 下的播放时长与音高保持；
- 均衡器与人声增强；
- 在合成笔记上回放：笔画、文本、暂停、渐进描迹、触摸跳转；
- 裁剪、拆分和合并不丢失同步；
- 拒绝合并导入的音频；
- 使用新 asset 合并；
- WAV、Ogg 和 M4A 导出后回读；
- `AudioService`：倒计时、同一时间仅一次采集、预留、提醒、自动停止、
  恢复、回放。

## 已知局限

- M4A 导出包含的是 Opus，不是 AAC。AAC 编码器仍需接入：Apple 上的 AudioToolbox，
  Windows 上的 Media Foundation。
- 系统声音只在 macOS 上做过真实验证（Core Audio 采集），而且是在没有
  权限的情况下：采集输出的是静音。WASAPI 和 PulseAudio 监视器仅通过
  编译检查。没有自适应回声消除：只是简单地衰减麦克风。
- 在 Web 上，切换麦克风需要通过新的 `getUserMedia`，它是异步的。由
  外壳负责这一步。
- 提醒阈值、均衡器频段和人声增强都是临时的。
  它们将在基准测试中测量。
