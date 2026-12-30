# nb-transcribe — recording transcription

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

`nb-transcribe` transcribes the recordings of a note, **after the fact** and **live**, with
whisper.cpp (`whisper-rs`) on the device. It provides timestamped segments and words, recognizes
whisper's 100 languages, and detects the language automatically. It stores the transcriptions in
the note (`.ntb`) and in the library, and indexes them in `nb-search`.

References: `docs/specs/ecrans/27-transcription.md`, `docs/specs/etats-ui.md` §4.3–4.5,
`docs/specs/api-serveur.md` §14, `docs/PLAN_PRODUCTION.md` §3.6 and phase 4, `docs/adr/ADR-007-audio.md`.

```text
src/
  transcript.rs  Transcript / Segment / Word (ms in the audio file), invariants, JSON
  lang.rs        100 languages (whisper code, French name), “auto” setting
  models.rs      ggml catalog: size, SHA-256, pinned revision of the Hugging Face repository
  download.rs    model cache: resumable download (Range), SHA-256, sentinel
  pcm.rs         audio → PCM 16 kHz: files (nb-audio/symphonia), capture (resampling),
                 OggTail (Ogg/Opus file being written, decoded by ropus at 16 kHz)
  recognizer.rs  Recognizer trait (whisper, fake engine for tests, later Web/server)
  whisper.rs     whisper.cpp: tokens → timestamped words, language detection, cancellation
  batch.rs       after the fact: 2 min chunks, reprocessed margin, resume points
  jobs.rs        resume points on disk (JSON written atomically)
  live.rs        live: sliding window, local agreement (stable prefix + revisable tail)
  tapfeed.rs     live input from the nb-audio PCM tap (gaps filled by the Ogg)
  service.rs     task queue on one thread, downloads, cancellation, crash recovery
  persist.rs     .ntb (transcripts/<sha512>.json) and nb-store settings (transcript/<sha512>)
  search.rs      TranscriptPart for nb-search, result → word instant
  metrics.rs     word error rate (WER)
```

## What you need to know

**Key: the audio, not the recording.** A transcription is attached to the SHA-512 fingerprint of
the audio asset, like the `asr` jobs of the reference app. Times are in **file** ms.
Trimming or splitting a recording does not change the transcription: the view keeps the segments that
overlap the `Segmentation` and shows the time of the excerpt (`nb_audio::timeline::file_to_clip`).

**Models.** They are never in the repository. On first use, they are downloaded into
`<cache de l'app>/whisper/` from a pinned revision of `huggingface.co/ggerganov/whisper.cpp`.
The `.part` file is hashed as it goes, then checked (size and SHA-256) and renamed. A `.sha256`
sentinel avoids rehashing at launch. Canceling keeps the `.part`; the next download resumes with a
`Range` request. A wrong fingerprint deletes the file. Default: `base` (after the fact and live).
The catalog goes from `tiny-q5_1` (32 MB) to `large-v3` (3.1 GB).

**After the fact.** Audio is read in 2 min chunks, without ever decoding everything into memory. The
segments that end within the last 4 seconds of a chunk are rejected and reprocessed in the
next chunk, so a cut word is never validated. The language is detected once,
on the first 30 seconds, then enforced. The end of the validated text serves as context for the
next chunk. After each chunk, a resume point is written
(`<cache>/transcribe-jobs/<sha512>.json`). After a crash, `resume_pending` restarts from there.

**Live.** Every second of new audio, the window (at most 24 s) is recognized. The words
on which two successive passes agree are validated and no longer change. The rest forms
the provisional tail, replaced on each pass. Validated words form segments, closed on
an end of sentence, after 1.5 s of silence, or after 15 s. The window is cut at the end of the
last closed segment. On stop, a final pass validates everything. Three sources are possible. **Recommended source**: the PCM tap of
`nb-audio` (`LiveSource::Tap { reader: audio_service.subscribe_pcm(DEFAULT_TAP_CAPACITY)?, fallback:
Some(<flux>.ogg) }`). It reads timestamped blocks on the file every 20 ms. The latency
measured between capture and available audio is about 13 ms on average, 70 ms at most.
Dropped blocks are filled by the Ogg, otherwise by silence. If the tap goes silent for more than 1.5 s, the
session falls back to following the Ogg. The other two sources: PCM pushed by the host
(`LiveSession::push_pcm`), and the `<flux>.ogg` file alone (`LiveSource::OggFile`, fallback). The
file alone adds a latency of about 690 ms on average, 1.27 s at most, because `nb-audio`
writes it page by page, one page per second.

**Cancellation.** A flag is checked by ggml during inference (abort callback) and between
chunks. A deliberate cancellation erases the resume point.

## Wiring into nb-app

`transcribe` function of `nb-app` (module `transcribe`): `TranscribeController::native(store,
cache_dir)`, commands `TranscribeCommand`, `tick` on each clock tick, `view(store, note,
position de lecture)` → `TranscriptViewRecord`. On wasm, `without_engine`: view, persistence, and
search only.

## Tests

```sh
# logic (without model): chunking, resume, live, OggTail, .ntb, local download
CARGO_TARGET_DIR=target-transcribe cargo test -p nb-transcribe
# end to end with whisper.cpp (downloads tiny + base into models/, macOS `say` voice)
CARGO_TARGET_DIR=target-transcribe cargo test -p nb-transcribe --release --test whisper_e2e -- --ignored --nocapture --test-threads=1
```

`models/` and `testdata/` are ignored by git.

## Measurements (November 13, 2026, Intel i9-9880H 8 cores / 16 threads, CPU only, 8 ggml threads)

The machine was **loaded** by other compilations (load average 30 to 260 for 16 logical
threads): wall-clock times are pessimistic. Audio: `say` voices (Thomas in French, 36.7 s;
Samantha in English, 34.5 s).

| Measurement | tiny | base |
|---|---|---|
| WER after the fact, French | 20.4% | 9.7% |
| WER after the fact, English | 5.0% | 5.9% |
| Language detected | fr / en, correct | fr / en, correct |
| Wall-clock RTF after the fact (load ≈ 60) | 0.13–0.14 | 0.24–0.28 |
| WER after the fact from Dowze Note's Ogg/Opus (fr) | — | 8.7% |
| WER with 15 s chunks instead of 2 min (fr) | — | 9.7% |
| Simulated live (2 s step): WER fr / en | — | 7.8% / 5.0% |
| Live: gap versus after the fact (live WER ↔ after the fact) fr / en | — | 5.9% / 1.0% |
| Simulated live: average / max pass (2000 ms step), load ≈ 40 | — | 1.0–1.5 s / 1.6–2.7 s |
| Real live (Ogg file written at clock pace): RTF, max display delay, WER (en, load 31) | — | 0.47, 2.2 s, 4.0% |
| Cancellation: request → stop delay | 49–86 ms | — |
| Crash (SIGKILL) then resume: resumed at, final WER (fr) | 21%, 21.4% | — |

Real time is **not yet verified on an idle machine**: the test checks it when the
load is below the number of cores, and otherwise merely prints the measurement.

## Web: assessment and decision

Module sizes and wasm speeds: estimates (not measured here); model sizes: exact.

| Option | Size to load | Expected speed | Constraints | Verdict |
|---|---|---|---|---|
| whisper.cpp compiled to wasm (Emscripten, SIMD + pthreads) | module ≈ 1–2 MB + model: `tiny-q5_1` 32 MB, `base-q5_1` 60 MB (Cache API / IndexedDB) | same code as native, 128-bit SIMD instead of AVX2, threads via `SharedArrayBuffer` | Emscripten (C++) toolchain alongside the Rust toolchain; threads require cross-origin isolation (COOP/COEP), which breaks the Web app's third-party integrations (YouTube videos, remote PDFs); 32-bit wasm memory | possible later as a **separate module**, not now |
| candle-whisper in wasm (`wasm32-unknown-unknown`, pure Rust) | module ≈ 3–5 MB + safetensors model (`tiny` 75 MB, `base` 145 MB; quantized gguf smaller) | **single thread** (no wasm threads in stable Rust), SIMD128; candle has **no** official WebGPU engine | same toolchain as the rest of the Web | too slow for live; acceptable only for `tiny` after the fact |
| burn + wgpu (WebGPU) | same as candle | fast with WebGPU (Chrome/Edge, Safari 26) | community whisper ports, unmaintained | to watch |
| **Server** (`api-serveur.md` §14) | nothing | `large-v3-turbo` model on a server GPU | network, `transcription_seconds` quota | **chosen** |

Reference measurement (native, this Intel i9-9880H laptop, 8 cores): see the measurement report
in the tests (`whisper_e2e`). A SIMD128 wasm thread is 2 to 4 times slower than a native
AVX2 thread. `base` therefore needs several times real time in single-thread wasm: live does not hold up on
an average laptop, and processing a one-hour lecture after the fact would take hours in a tab.

**Decision.** The Web goes through the server. The core of `nb-transcribe` (transcription, languages,
live “stable prefix + tail”, persistence, search) already compiles to wasm; only
the engine is missing. A wasm module can later implement `Recognizer` and be plugged in without changing
the rest.

Endpoints used by the Web shell (already described in `docs/specs/api-serveur.md` §14):

* **After the fact**: `POST /v1/transcriptions {recording_sha512, note_id, language: "auto"|code}` →
  `{job_id}` (the audio is already an asset, §6), then `GET /v1/transcriptions/{job_id}` →
  `{state, segments:[{start_ms, end_ms, text, speaker?}], language}`. The shell converts the
  result into a `Transcript` (`producer.engine = "server"`, empty `words`) and passes it to
  `TranscribeController::insert_transcript`: view, persistence, and search are the same.
* **Live**: WebSocket `wss://<hôte>/v1/live-transcription`; `start {codec: opus 16 kHz mono,
  language?}`, `audio` frames (header `{chunk_index, start_ms}`), `partial {segment_id, start_ms,
  text}` → provisional tail, `final {segment_id, start_ms, end_ms, text}` → closed segment (same
  fields as `LiveUpdate`), `stopped {reason}` → “Live transcription interrupted” banner
  (`LiveView::incomplete`). On the server side, the same local agreement (`live.rs`) can run as is
  with whisper.cpp.
