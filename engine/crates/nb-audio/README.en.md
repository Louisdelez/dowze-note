# nb-audio — audio in Dowze Note

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

`nb-audio` records audio during note-taking, plays it back, synchronizes ink with sound
(“synchronized playback”), and edits recordings. Everything is in Rust, codecs included:

- Opus is encoded by `ropus`, a Rust port of the xiph reference that produces the same bytes;
- decoding goes through `symphonia` and `symphonia-opus`. It reads Ogg/Opus, WebM/Opus, M4A/AAC, MP3,
  WAV, FLAC, and Vorbis.

The crate builds for macOS, Windows, Linux, iOS, and `wasm32-unknown-unknown`. It depends only
on `nb-model`.

References: `docs/adr/ADR-007-audio.md` (decisions), `docs/specs/ecrans/26-audio.md`,
`docs/specs/etats-ui.md` §4.1, `docs/specs/persistance.md` §8, and `docs/specs/format-ntb.md` §6.12.

```text
src/
  pcm.rs          formats, conversions, test signals, m:ss timer
  resample.rs     streaming sample-rate conversion (polyphase windowed sinc)
  meter.rs        VU meter; “low volume” and “no sound” alerts; stop after 15 min without sound
  opus.rs         Opus encoder (64 kbit/s, mono, 48 kHz, 20 ms frames), OpusHead, OpusTags
  ogg.rs          Ogg writing page by page, page reading, repair of a truncated file
  container.rs    WAV and M4A (Opus in MP4) for export
  decode.rs       streaming decoding with precise seek (80 ms preroll, encoder delay)
  session.rs      recording session: pauses (takes), audio clock, validation, recovery
  store.rs        on-disk streams (<id>.ogg and <id>.meta), streams ready to validate (native)
  timeline.rs     kept segments, timeline of several recordings, playback ↔ audio clock
  stretch.rs      WSOLA: 0.5× to 2× speed without changing pitch
  dsp.rs          5-band equalizer, voice boost (compressor, limiter)
  player.rs       playback engine: timeline, seeks, speed, effects, output at any sample rate
  output.rs       native cpal output (feeder thread and real-time buffer)
  tap.rs          live PCM tap (transcription): timestamped blocks, allocation-free
  replay.rs       synchronized playback: visible state, progressive tracing, tap to seek
  edit.rs         rename, trim, split, merge, delete, reorder, export → ops
  capture/        recorders: cpal (native), Web (AudioWorklet, MediaRecorder), synthetic;
                  mix.rs: mic + system audio mixing (drift, echo attenuation);
                  system/: system audio (macOS Core Audio capture + ScreenCaptureKit,
                  Windows WASAPI loopback, Linux PulseAudio/PipeWire monitor)
  platform/       keep-awake, interruptions, iOS audio session
  service.rs      AudioService: the facade for nb-app
```

## What you need to know

**Audio clock.** An op has an audio time: its `audio_time`, otherwise its `client_time`. This time
is in Unix ms, on the same clock as `StartTime` and `EndTime` of the recordings. During a
capture, `audio_time` equals the start of the recording plus the duration already recorded. It remains
frozen during a pause.
A stroke is validated with `audio_time` taken when the stylus touches the screen, and with
`audio_duration` = time when the stylus lifts − time when it touches (in ms).

**Segments.** The `Segmentation` lists the kept pieces of the file. Each pause and resume
creates a take, and the takes follow one another without gaps. Trimming and splitting never rewrite
the audio. Splitting creates a second recording on the same asset, so the ink stays synchronized.

**Durability.** The file receives one Ogg page per second, and the disk is synced every
10 pages. A crash therefore loses at most about 1 s. A stream of 3 s or less is discarded. A stream
abandoned for more than 30 s is repaired, then validated at the next start.

**Playback.** `ReplayController::update(position)` is called on each frame. The traced
entity receives an opacity, a highlight, and the fraction of path to draw (`partial_path`).
`seek_time_for_entity` gives the reverse mapping: touching an entity returns the instant when
it was written. `ExactReplay` computes the exact state at a given instant: moves and
deletions are taken into account, and the result is cached between two ops.

**Live PCM tap.** `AudioService::subscribe_pcm(capacité)` returns a `PcmTapReader`: mono 48 kHz
blocks, each with its position in the file and its instant on the note's clock.
They arrive as the capture progresses, without waiting for the one-second Ogg page. On the
capture side there is neither allocation nor lock: the tap uses two preallocated `rtrb` ring
buffers. If the subscriber falls behind, whole blocks are dropped and counted (`dropped_blocks`,
`dropped_samples`). `recording_stream()` gives the identifier of the current stream, hence the path of its `.ogg`.

**Meetings.** `AudioService::set_sources(SourceSelection::Both)` records the microphone and the system audio, mixed into a single stream on the microphone's clock (drift is corrected).
`system_audio_status()` and `request_system_audio_permission()` give the engine, the permission, and
the system setting to open. The view model exposes `mic_level`, `system_level`, `mix_stats`, and
`system_audio`.

## Wiring into nb-app

`AudioService` (a single one for the whole app) is built with:

- a recorder factory: `CpalFactory::new(<données>/audio-streams)` natively, `WebFactory`
  on the Web;
- `SystemKeepAwake` to prevent sleep;
- a player creator: `RealtimePlayer::new(engine, None)` natively, `ManualPlayer` on the Web;
- a UUID generator.

Time (`now_ms`) is always provided by the host.

Commands: `start_recording`, `skip_countdown`, `pause_recording`, `resume_recording`,
`stop_recording`, `select_input`, `toggle_playback`, `play_recording`, `seek`, `skip`, `scrub`,
`set_speed`, `set_voice_boost`, `set_eq`, `tap_entity`, `tap_char`, `rename`, `trim`, `split`,
`delete`, `reorder`, `merge`, `export`.

On each frame, the host calls:

- `tick(now)`;
- `view_model(note affichée)`;
- `replay_frame()` and `replay().entity_state(id)` for rendering;
- `note.set_audio_time(service.audio_time(note, now))` before validating ops.

Events to handle:

| Event | What nb-app does |
|---|---|
| `CommitRecording` | Store the asset, publish the op without an undo entry, then call `commit_settled(stream_id)` |
| `Commit(ops)` | Publish with `note.commit_group` (undoable) |
| `StoreAsset` | Store the asset before the following `Commit` |
| `Notice` / `DismissNotice` | Show or close a toast (specification keys) |

Before quitting, deleting a note, or switching notes, nb-app calls `guard(action)`. On
startup, it calls `recover_streams(now)`.

## Tests

```sh
CARGO_TARGET_DIR=target-audio cargo test -p nb-audio
CARGO_TARGET_DIR=target-audio cargo clippy -p nb-audio --all-targets -- -D warnings
CARGO_TARGET_DIR=target-audio cargo clippy -p nb-audio --target wasm32-unknown-unknown -- -D warnings
CARGO_TARGET_DIR=target-audio cargo clippy -p nb-audio --target aarch64-apple-ios -- -D warnings
# real microphone (may wait for macOS microphone access permission):
CARGO_TARGET_DIR=target-audio cargo test -p nb-audio --test real_device -- --ignored --nocapture
```

What the tests cover:

- encoding → decoding round trip (exact length, correlation > 0.9);
- sample-accurate seek;
- repair of a truncated file, in memory and on disk;
- incremental writing;
- pauses and resumes (takes, frozen clock);
- timeline of several trimmed recordings;
- playback duration at 0.5–2× and pitch preserved;
- equalizer and voice boost;
- playback on synthetic notes: strokes, text, pause, progressive tracing, tap to seek;
- trim, split, and merge without losing synchronization;
- refusal to merge an imported audio;
- merge with a new asset;
- WAV, Ogg, and M4A exports read back;
- `AudioService`: countdown, one capture at a time, reservations, alerts, automatic stops,
  recovery, playback.

## Known limitations

- M4A export contains Opus, not AAC. An AAC encoder remains to be hooked up: AudioToolbox on
  Apple, Media Foundation on Windows.
- System audio has only really been verified on macOS (Core Audio capture), and without the
  permission: the capture yields silence. WASAPI and the PulseAudio monitor are only checked
  by the compiler. No adaptive echo cancellation: the microphone is simply attenuated.
- On the Web, changing the microphone goes through a new `getUserMedia`, which is asynchronous. It
  is the shell that does this.
- Alert thresholds, equalizer bands, and voice boost are provisional.
  They will be measured on the bench.
