# ADR-007 — Audio: pure-Rust Opus, Ogg written second by second, the note's audio clock, WSOLA

[Français](../../adr/ADR-007-audio.md) | **English** | [简体中文](../../zh-CN/adr/ADR-007-audio.md)

> English translation of the [French original](../../adr/ADR-007-audio.md). If there is any discrepancy, the French version prevails.

- **Status**: proposed (phase 2, implemented in `engine/crates/nb-audio`)
- **Date**: November 13, 2026
- **Scope**: capture, encoding, durable storage and recovery, playback, speed, sound settings, synchronized playback, editing, export; platform hooks (sleep, interruptions, iOS session, system sound)
- **Related documents**: `docs/PLAN_PRODUCTION.md` §3.1 (`nb-audio`), §4 phase 2, §7 no. 7;
  `docs/INVENTAIRE_FONCTIONS.md` §9; `docs/specs/ecrans/26-audio.md`; `docs/specs/etats-ui.md` §4.1;
  `docs/specs/persistance.md` §8, §10; `docs/specs/format-ntb.md` §4 (`AudioTime`), §6.12;
  `engine/crates/nb-audio/README.md`

## Context

Synchronized playback (ink reappears at the pace of the audio, tapping a stroke jumps to the moment it was written) is one of the 15 hardest features in the plan. It rests on three things: an audio timestamp per op (`Op::audio_time`), segmented recordings (`CreateRecording`/`ModifyRecording`, `Segmentation`), and audio that does not get lost (crash, power cut). Targets range from the browser (wasm, without threads) to the iPad. The reference app records in webm/opus or mp4 via `MediaRecorder` on the Web, at 64 kbit/s, in 1 s chunks.

Constraints: 100% Rust; the same codec code everywhere (no C library to link on iOS or compile for wasm); licenses compatible with MIT/Apache.

## Decisions

### 1. Codec: Opus 64 kbit/s mono 48 kHz, encoded by `ropus`, decoded by `symphonia` + `symphonia-opus`

| Option | Pros | Cons | Verdict |
|---|---|---|---|
| **ropus** (Rust port of libopus, fixed point) | Bit-for-bit identical to the xiph reference; pure Rust; wasm; BSD-3 | Young (0.12); MSRV 1.88 | **Encoding** |
| `opus` / `audiopus` (libopus) | Proven | C to compile for iOS, Android, wasm | Rejected |
| `MediaRecorder` / WebCodecs (Web only) | Nothing to embed | Two formats (webm, mp4 on Safari), two code paths | **Web fallback** (`WebMediaRecorder`) |
| **symphonia 0.6 + symphonia-opus** | Pure Rust; Ogg, WebM, MP4/M4A (AAC), MP3, WAV, FLAC; MPL-2.0 (per-file copyleft, compatible) | `isomp4` 0.6.1 misreads the `pre-skip` of `dOps` | **Decoding** |

Settings: "Audio" application (better waveform fidelity than "VoIP": correlation
> 0.9 vs 0.74 on the synthetic voice of the tests), `Signal::Voice`, VBR, complexity 8, DTX off (one frame every 20 ms: the file duration remains exact).

### 2. Container: Ogg Opus written by us, one page per second

The Ogg writer (CRC, lacing, RFC 7845 granules) fits in 300 lines and gives exact control over pages: one page = 50 packets = 1 s, written and flushed to the system on each page, synchronized to disk every 10 pages. The last packet is held back so that the final page (`EOS`) carries the exact end granule (`pre-skip + échantillons réels`, trimming of the last frame). A crash loses at most ~1 s; a power outage at most ~10 s. `ogg::recover` keeps the longest prefix of valid pages and sets `EOS` on the last one. WebM is not written (only read): Ogg is enough and trivially repairable.

**Pitfall fixed**: the granule counts **decoded** samples, `pre-skip` included; end of stream requires pushing `pre-skip` samples of silence into the encoder (`OpusEncoder::finish`). The Dowze Note decoder discards frames whose timestamp is below the track delay (`track.delay`), which symphonia does not do itself.

### 3. Durable streams and validation (`persistance.md` §8)

A stream = added audio + text record (`StreamMeta`: id, note, start, MIME, duration, takes, last update, closed), replaced atomically. Native: `FileStreamStore` (`<id>.ogg`, `<id>.meta`); Web: chunks in memory (`MemoryStream`) that the shell stores in IndexedDB (`audioSegment`). On stop: ≤ 3,000 ms → discarded; otherwise SHA-512 → `AssetMeta` → `CreateRecording` (no undo entry). On startup: unclosed streams whose last update is older than 30 s are repaired and validated in the same way.

### 4. The note's audio clock

`format-ntb.md` §6.12: the audio time of an op is `audio_time`, otherwise `client_time`, on a **Unix ms clock** shared with the recordings' `[StartTime, EndTime]`. Dowze Note writes it during capture: `audio_time = début + durée enregistrée` (frozen during a pause, interpolated ≤ 100 ms between two received blocks). Consequences:

- `EndTime − StartTime` = duration of the **file** (not wall-clock time); pauses are not included;
- takes (pause/resume) become **contiguous** segments of the `Segmentation`;
- ink written during a pause is attached to the moment of the pause;
- ink written outside capture keeps `client_time` and points to no recording.

The comment of `nb_model::op::Op::audio_time` ("position in the current recording") contradicts the specification; nb-audio follows the specification (absolute clock) and reports it to the owner of `nb-model`.

**Stroke convention**: `nb-app` validates a stroke with `audio_time` = the clock **at stylus down** and `audio_duration` = lift − down. The stroke is revealed from `audio_time` to `audio_time + audio_duration`, proportional to arc length; tapping the stroke jumps to down.

### 5. Segmentation, timeline, editing

`Segmentation` = **retained** pieces of the file. Trimming and splitting do not rewrite the audio: splitting creates a second `CreateRecording` on the **same asset and the same interval**, with the second half of the segments, so sync stays exact. Merging two pieces of the same asset reunites the segments; merging different recordings produces a new asset where each audio keeps its place on the clock (the gap between them is encoded silence, removed by segmentation; maximum gap 6 h) — rejected for imported audio (rule of the reference app). The playback timeline concatenates the retained segments of all recordings, in list order (Z, otherwise creation).

### 6. Playback: pull-based engine, WSOLA, sound settings

`PlaybackEngine` (no I/O): timeline → streaming decode with precise seeking (80 ms pre-roll) → WSOLA (32 ms frames, Hann 50%, search ±8 ms, exact identity at 1×) for 0.5–2× without pitch change → 5-band equalizer and "voice amplification" (high-pass, presence, 4:1 compressor, soft limiter) → resampling to the output. Each sample keeps its source position: the displayed position and the ink playback follow exactly what is heard. Native: `RealtimePlayer` (feed thread + `rtrb` buffer of 100 ms flushed on every seek). Web: the WebAudio callback calls `render` (`ManualPlayer`). Writing WSOLA ourselves (≈ 250 lines) avoids a young dependency and keeps position tracking.

### 7. Capture and platforms

| Platform | Capture | Sleep | Interruptions |
|---|---|---|---|
| macOS, Windows, Linux | cpal → `rtrb` → encoding thread | IOKit / `SetThreadExecutionState` / `systemd-inhibit` | `DeviceChanged`, `DeviceNotAvailable` from cpal → switch to the default input, otherwise stop + save |
| iOS / iPadOS | cpal (CoreAudio); `AVAudioSession` `PlayAndRecord` + `DefaultToSpeaker` + `AllowBluetoothHFP` | background audio session | the shell translates notifications into `Interruption` |
| Web | `getUserMedia` → AudioWorklet (Blob URL) → Rust Opus; `MediaRecorder` as fallback | Screen Wake Lock (shell) | `devicechange` (shell) |
| System sound (Desktop, phase 5) | `SystemAudioCapture` trait + `Mixer2` mixer | — | — |

System sound: see §10.

### 8. Integration: `AudioService`, without depending on `nb-app`

`nb-audio` depends only on `nb-model`. `AudioService` carries the state machine (`etats-ui` §4.1), reservations, automatic stops, messages (specification keys), playback and synchronized playback; it emits events (`CommitRecording`, `Commit`, `StoreAsset`, `Notice`) that `nb-app` applies to its note and to `nb-store`. Time is passed in by the host: the service is deterministic and tested without hardware.

### 9. Live PCM tap (transcription)

`nb-transcribe`'s live feed followed the growing Ogg file: it therefore saw the audio with about a one-second delay. The session now publishes each received block to subscribers (`subscribe_pcm`). The block is mono 48 kHz and carries its position in the file and its instant on the clock. On the capture side, two preallocated `rtrb` buffers avoid any allocation and any lock. A block that does not fit is dropped whole and counted. The subscriber rebuilds a continuous stream aligned with the file: it fills gaps with Ogg, otherwise with silence. If the tap goes silent, it returns to following the file.

Measured latency between capture and availability for live transcription, on a loaded machine:

| Path | Average | Maximum |
|---|---|---|
| Ogg follow | ≈ 690 ms | ≈ 1.27 s |
| PCM tap | ≈ 13 ms | ≈ 70 ms |

Natively, add at most 10 ms for the encoding thread and the device buffer.

### 10. Meetings: microphone + computer sound (phase 5)

**One mixed stream, not two tracks.** `CreateRecording` carries a single asset (`format-ntb.md` §6.12). The reference app records "the microphone, possibly mixed with the device's sound" (`persistance.md` §8.1). Transcription, playback and export read only one stream. `MeetingMixer` therefore mixes the two sources into mono, with a gain per source.

**One clock.** The microphone is the master source: it sets the timer, the note clock and the file duration. System sound goes through an adaptive resampler and a 60 ms queue. A PI controller (error filtered over 1 s, anti-windup, ±2,000 ppm) compensates for drift between the two devices. If system sound goes silent (WASAPI delivers nothing when nothing is playing), the queue is re-primed without losing the acquired correction.

**Echo.** Without headphones, the microphone picks up remote participants coming out of the speakers. When system sound is active, the microphone is attenuated by 6 dB (attack 10 ms, release 300 ms). With headphones, set `duck_db = 0`. There is no adaptive echo cancellation: it is an open question.

The PCM tap (§9) receives the mix, like the file.

**Engines:**

| Platform | Engine | Permission | Verified |
|---|---|---|---|
| macOS 14.2+ | Core Audio process tap: everything except Dowze Note, private aggregate device whose default output is the clock | "System audio", with no public API to query it: `Unverified`, then `Granted` as soon as a non-zero sample arrives | run on this Mac: the tap and the aggregate start (48 kHz stereo), but deliver **silence**, because the permission is not granted to the test process |
| macOS 13+ (fallback) | ScreenCaptureKit, audio only | "Screen Recording", read via `CGPreflightScreenCaptureAccess` (here `NotDetermined`) | compiled, not run for lack of permission |
| Windows 10+ | WASAPI loopback on the default output | none | `clippy` for `x86_64-pc-windows-msvc` |
| Linux | `<puits>.monitor` source via cpal's PulseAudio host (pure Rust client, also for `pipewire-pulse`) | none | `clippy` for `x86_64-unknown-linux-gnu`, with a fake `alsa.pc` for alsa-sys's pkg-config probe |
| iOS, Android, Web | microphone only (`Unsupported`) | — | — |

**Requested sources:** `SourceSelection::{Microphone, System, Both}`. If system sound fails with "both", the microphone continues alone, with the message `errorRecordingNoSystemAudioTitle`. With "system only", starting is refused.

## Provisional values (to be measured on the bench)

Meter and warning thresholds (low volume −50 dBFS RMS over 10 s, no sound after 5 s of digital silence, activity if peak ≥ −45 dBFS), equalizer bands, voice amplification settings, ink highlight duration (1.5 s), future opacity (0.25). The jump buttons are **10 s** (iPad specification); the batch requirements document said 15 s: `skip(delta)` accepts any value.

## Consequences

- Positives: one codec and one file format everywhere; crash recovery tested; exact sync after trimming, splitting and merging; service testable without a microphone.
- Negatives: M4A export in Opus-in-MP4 (read by Chrome, Firefox, Safari 17+, recent QuickTime) and not AAC; an AAC encoder (AudioToolbox on Apple, Media Foundation on Windows) remains to be wired up for maximum compatibility. MP4/Opus decoding in symphonia 0.6.1 has a `pre-skip` defect. 1 s pages: up to ~1 s lost in case of a crash.
