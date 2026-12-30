# nb-recognize — handwriting, OCR, and math

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Production plan §3.6 and phase 4, difficult features no. 5 and 6 (§7); inventory §11;
screens 14 (Convert) and 37 (graph). Shapes stay in `nb_ink::shapes`.

```text
strokes (nb-model / nb-ink) ─▶ ink::page_strokes / entity_strokes ─▶ segment (lines, words)
   ─▶ HandwritingRecognizer ── Vision (Apple) · Windows Ink · TrOCR (rten) · MyScript slot
   ─▶ engine::align_line : words ↔ stroke identifiers
   ─▶ PageRecognition ─▶ nb_search::HandwritingResult (search + ink highlighting)
                      └▶ text (Convert → Text)
strokes ─▶ math::render_formula ─▶ MathRecognizer (Pix2Text MFR / rten) ─▶ LaTeX ─▶ nb-text (Typst)
PDF / image ─▶ ocr::OcrEngine (ocrs · Vision) ─▶ nb_search::PdfPageText (pages without a text layer)
index::HandwritingIndex : queue + fingerprints of background indexing
```

## Modules

| Module | Role |
|---|---|
| `ink` | `InkStroke` (timestamped points + entity identifier); extraction of handwriting strokes of a page or a selection from `NoteState` (placements applied, pen and pencil only); fingerprint (identifiers + boxes). |
| `segment` | Lines by **vertical projection profile** (robust to dots, accents, descenders, fragmented strokes); words by horizontal overlap then **Otsu threshold** on gaps (fallback 0.5 × height). |
| `raster` | In-house anti-aliased rendering of ink into a grayscale image (for image engines), PNG, resizing. |
| `recognizer` | `HandwritingRecognizer` trait: `recognize_line` (required) and `recognize_page` (engines that segment themselves and return strokes per word). `NullRecognizer`. |
| `engine` | `Recognizer`: segmentation + engine + **attachment** (strokes provided by the engine; otherwise word boxes; otherwise text portions ↔ positions); `PageRecognition::{text, paragraph, to_search}`. |
| `index` | `HandwritingIndex`: pending / indexed / failed pages, priority to the open note, stale result ignored, pause (safe mode), JSON. |
| `lang` | The **23 languages** of the inventory (BCP 47, script, Apple and Windows codes), default language from the device. |
| `ocr` | `OcrEngine` trait, `needs_ocr` (page skipped if it has a text layer), conversion to `PdfPageText` (one box per character). |
| `math` | `MathRecognizer` trait, 2D rendering of a formula, LaTeX cleanup. The LaTeX → Typst conversion already exists in `nb_text::math::latex_to_typst`: not duplicated. |
| `commercial` | **Slot** for MyScript iink: `CommercialInkEngine` trait, `CommercialRecognizer` adapter (per-page engine), `MyScriptSlot` always “not configured”. No binary, no key. |
| `backends::vision` | Apple Vision (`VNRecognizeTextRequest`, accurate, language correction) via objc2; line or page mode; word boxes (`boundingBoxForRange:`); `VisionOcr`. |
| `backends::windows_ink` | Windows Ink: `InkAnalyzer` (segmentation + system recognition) or `InkRecognizerContainer` (engine chosen by language); words with stroke identifiers. |
| `backends::onnx` | rten (pure Rust, wasm): generic `VisionEncoderDecoder` (image encoder + decoder, greedy), `TrocrRecognizer`, `MfrRecognizer`, `OcrsEngine`; `ModelSource` (`DirSource`, `BytesSource`); in-house detokenizer (byte BPE and SentencePiece). |
| `synth` (function `synth`) | Test ink: system font glyphs → skeleton (Zhang–Suen) → timestamped strokes with jitter; printed text for OCR. |

## Cargo features

| Feature | Contents | Targets |
|---|---|---|
| (none) | core: segmentation, rendering, alignment, index, languages, OCR/math (interfaces), MyScript slot | all, including wasm |
| `onnx` | rten 0.28: **PaddleOCR PP-OCRv5** (default OCR outside Apple, handwriting fallback), Pix2Text MFR | all, including wasm |
| `trocr-research` | TrOCR — **research only** (IAM weights, non-commercial). Not default; a **release** build fails without `DOWZE_NOTE_ALLOW_RESEARCH_MODELS=1` (compile-time assertion) | benches |
| `ocrs` | ocrs 0.14 — lightweight fallback OCR (ASCII) | all, including wasm |
| `vision` | objc2-vision 0.3 | macOS, iOS (no effect elsewhere) |
| `windows-ink` | windows 0.62 | Windows (no effect elsewhere) |
| `synth` | skrifa + tiny-skia, `eval` and `dump` examples | benches |

## Models and licenses

Nothing is embedded or committed: `sh crates/nb-recognize/fetch-models.sh [ppocr|mfr|ocrs|all|trocr-small|…]`
(`all` = PP-OCRv5 + Pix2Text MFR + ocrs, permissive licenses; TrOCR only on explicit request)
downloads into `engine/models/` (line added to `.gitignore`). In production, the shell downloads on
first use then provides the bytes (`BytesSource`) or the folder (`DirSource`).

| Model | Use | License | Size | Notes |
|---|---|---|---|---|
| PaddleOCR **PP-OCRv5**: recognition `latin_PP-OCRv5_mobile_rec` (32 Latin languages, 836 characters), `eslav_…` (Cyrillic), `en_…`; detection **PP-OCRv5 mobile** (default), PP-OCRv3 mobile or PP-OCRv5 server; orientation `PP-LCNet_x1_0_doc_ori` | OCR (default outside Apple), page deskewing, handwriting fallback | **Apache-2.0** (PaddleOCR, official `PaddlePaddle/*` weights) | rec. 7.9–8.0 MB per language; det. 4.8 MB (v5 mobile), 2.4 MB (v3 mobile), 88 MB (v5 server); orientation 6.8 MB; default 27.5 MB (det. + Latin + Cyrillic + orientation) | **Dowze Note artifacts**: converted by us from the official weights (§ Provenance), fingerprints in `models.sha256` |
| `Xenova/trocr-small-handwritten` (ONNX from `microsoft/trocr-small-handwritten`) — **research only** | handwriting (English) | MIT (Xenova repository; Microsoft TrOCR code under MIT; the Microsoft model card for the *small* model carries no license) | 246 MB f32, 63 MB int8 | fine-tuned on **IAM**, whose terms of use target non-commercial research: legal risk to be validated |
| `Xenova/trocr-base-handwritten` | handwriting (English) | MIT (Microsoft *base* model card: MIT) | 1.3 GB f32, 337 MB int8 | same IAM note |
| `breezedeus/pix2text-mfr-1.5` | math → LaTeX | MIT | 120 MB f32 (encoder 87.5 + decoder 32) | TrOCR adapted to printed and handwritten formulas; **ONNX published by the model author** (no third-party conversion; no published PyTorch weights to reconvert); pinned revision `1cef9f0`, fingerprints in `models.sha256` |
| ocrs `text-detection.onnx` + `text-recognition.onnx` | OCR | MIT/Apache-2.0 code; models trained on HierText (CC BY-SA 4.0) | 12 MB | ASCII alphabet (no accents); URLs not guaranteed by the author: to be hosted by us |
| Apple Vision | handwriting, OCR | system API | 0 | macOS 13+, iOS 16+ |
| Windows Ink | handwriting (online) | system API | 0 | Windows handwriting packs |

System fonts (Bradley Hand, Noteworthy, Chalkboard, Marker Felt, Snell Roundhand, Arial
Unicode, Hiragino, Apple SD Gothic Neo, Ayuthaya): **read locally** by the bench to
build the test ink, never copied or distributed. No third-party dataset used.

### Other models considered (not integrated)

| Model | License | Why not now |
|---|---|---|
| TrOCR large handwritten | MIT (code) | 558 M parameters, ≈ 2.2 GB f32; English only |
| PP-OCRv5 Chinese / Korean / Thai | Apache-2.0 | same models, not downloaded or measured (Chinese 84 MB) |
| TexTeller | Apache-2.0 | very good math, including handwritten, but ≈ 1.2 GB f32: server candidate |
| UniMERNet small/base | Apache-2.0 | `.pth` weights only (ONNX export to do) |
| pix2tex (LaTeX-OCR) | MIT | printed formulas; weak on handwriting |
| `fhswf/TrOCR_Math_handwritten` | AFL-3.0 | permissive license but poorly documented; not measured |
| Open “online” models (trajectories) | — | no production-quality multilingual model found under a permissive license (Zinnia: BSD, CJK characters only; Tegaki: GPL); search not exhaustive |
| Google ML Kit Digital Ink (Android, iOS) | free, **proprietary** (Google terms) | online, 300+ languages, on the device; to be evaluated by the owner for Android |

## Model provenance (Dowze Note artifacts)

PP-OCRv5 and the orientation classifier are **converted by us** from the official
`PaddlePaddle/*` weights (Hugging Face, revisions pinned in `tools/ppocr-convert.sh`), in an isolated
Python environment **outside the repository**:

```sh
sh crates/nb-recognize/tools/ppocr-convert.sh /chemin/temporaire   # venv, paddle2onnx, conversion
DOWZE_NOTE_MODELS_SRC=/chemin/temporaire/dowze-note-models sh crates/nb-recognize/fetch-models.sh ppocr
```

1. `uv venv --python 3.12`; `paddlepaddle==3.0.0` (latest macOS x86_64 wheel),
   `paddle2onnx==2.1.0` (official wheel on arm64/Linux; **built from source** on
   macOS x86_64, with protobuf 21.12 and `-Wno-invalid-specialization` for clang 21),
   `onnx`, `onnxruntime`, `numpy`, `pyyaml`.
2. Download of `inference.json` / `inference.pdiparams` / `inference.yml` at the
   pinned revision of each `PaddlePaddle/<modèle>` repository.
3. `paddle2onnx --model_dir <m> --model_filename inference.json --params_filename
   inference.pdiparams --save_file <m>.onnx --opset_version 11 --enable_onnx_checker True`.
4. Dictionary `dict.txt` = `PostProcess.character_dict` from `inference.yml` (one entry per
   line; the engine appends “space” at the end and the CTC blank at the start).
5. Checks (`tools/ppocr-convert.py`, report `out/report.json`): on 3 random entries
   and an almost white image, max difference ONNX ↔ **official Paddle inference** ≤ 1.7·10⁻⁵
   (detections ≤ 1.2·10⁻⁶, orientation 3.9·10⁻⁷); ↔ third-party files `monkt/paddleocr-onnx`:
   **identical** (≤ 1.3·10⁻⁶) for the v3/v5 server detections, en, eslav and orientation;
   **different model** for Latin recognition (504 classes there, 838 in the current official
   weights). Conversion is deterministic: two runs give the same bytes (identical SHA-256).
6. Fingerprints: `models.sha256` (checked by `fetch-models.sh`). Pending hosting by the
   owner, `DOWZE_NOTE_MODELS_BASE` points to an unresolved provisional URL:
   installation via `DOWZE_NOTE_MODELS_SRC=<dossier>`.

Pix2Text MFR: ONNX published **by the model author** (breezedeus, MIT) — no third party, and
no published PyTorch weights to reconvert; pinned revision and fingerprints. ocrs: models
published by the ocrs author, pinned fingerprints.

## Platforms

| Platform | Handwriting | OCR | Math |
|---|---|---|---|
| macOS, iPadOS, iOS | Vision (22 of the 23 languages here: all but Filipino) | Vision | Pix2Text MFR (rten) |
| Windows | Windows Ink (online; languages = installed packs) | **PP-OCRv5** (ocrs fallback) | Pix2Text MFR |
| Linux | **no system API**: PP-OCRv5 recognizer only (Apache-2.0) | **PP-OCRv5** (ocrs fallback) | Pix2Text MFR |
| Android | no system API; PP-OCRv5 recognizer only, or ML Kit Digital Ink (proprietary, JNI) | **PP-OCRv5** (or ML Kit, proprietary) | Pix2Text MFR |
| Web (wasm) | PP-OCRv5 recognizer only — or server | **PP-OCRv5** | Pix2Text MFR — or server |

`backends::default_ocr(open)` chooses: Vision on Apple, otherwise PP-OCRv5 (v5 mobile det. +
Latin + Cyrillic + orientation classifier if installed), otherwise ocrs. `nb-app`: `RecognitionService::set_ocr_backend` then
`ocr_into_search` (pages without a text layer).

## Measurements

Intel Core i9-9880H (8 cores, MacBook Pro 2019), macOS 26.6, release, `examples/eval.rs` and `examples/page.rs`. **Synthetic
ink**: 20 English sentences × 6 handwriting fonts (120 lines) + 3 sentences for
each of 22 other languages (Filipino has no Vision engine and is not measured).
CER/WER after lowercasing and punctuation removal. “Strokes ↔ words”: among
correctly read words, the share of those whose attached strokes are exactly those of the ground truth.

### Handwriting

| Engine | Lines | CER | WER | Latency / line (median, p90) | Strokes ↔ words |
|---|---|---|---|---|---|
| Vision — English | 120 | 0.7% | 2.8% | 302 ms, 324 ms | 96% |
| Vision — fr / es / it / pt / nl / vi | 3 each | 0.9–2.7% | 5–8% | ≈ 300 ms | 94–100% |
| Vision — ja / ru / zh-Hans / zh-Hant | 3 each | 0% | 0% | 230–340 ms | 100% |
| Vision — da / nb / ko / th | 3 each | 2–3% | 17–33% | ≈ 300 ms | 100% |
| Vision — de / tr / id / ms / pl / sv / uk | 3 each | 6.5–10.4% | 33–53% | ≈ 300 ms | 92–100% |
| TrOCR small f32 (rten, **research only**) — English | 120 | 0.2% | 0.9% | 315 ms, 380 ms | 89% |
| **PP-OCRv5 rec Latin** (Apache-2.0, our conversion) — English | 120 | 0.7% | 3.4% | **32 ms**, 43 ms | 90% |
| PP-OCRv5 rec english — English | 120 | 0.5% | 3.0% | 32 ms, 45 ms | 89% |
| PP-OCRv5 rec Latin — nl / fr / it / da / ms / pt / fil | 3 each | 1.1–4% | 6–25% | 26–44 ms | 89–100% |
| PP-OCRv5 rec Latin — nb / es / de / id | 3 each | 4.6–7.6% | 25–46% | 30–42 ms | 86–100% |
| PP-OCRv5 rec Latin — pl / sv / tr / vi | 3 each | 8.8–12.2% | 44–58% | ≈ 30 ms | 71–100% |
| PP-OCRv5 rec eslav — ru / uk | 3 each | 0% / 16% | 0% / 73% | 31 ms | 100% |
| TrOCR small **int8** (rten) | 20 | 95% | 100% | 180 ms | — |
| TrOCR base **int8** (rten) | 20 | 146% | 127% | 3.0 s | — |

**Permissive fallback for handwriting**: the PP-OCRv5 recognizer alone, on lines rendered
from strokes, reads English almost as well as TrOCR (CER 0.5–0.7% vs. 0.2%),
**10 times faster** and in 32 Latin + Cyrillic languages, under Apache-2.0: it is the
recommended fallback outside Apple/Windows (`PaddleHandwriting`). It loses more diacritics than Vision.

Page of 10 lines (431 strokes): **Vision page mode 1.0 s** (100 ms/line, fixed Vision cost
per call amortized — default mode), Vision line mode 3.0 s, TrOCR small 3.1 s.
Segmentation: 80% of lines have exactly the right number of words (errors: descender
passing under the next letter, “fox jumps”).

Reading: Vision errors outside English/French mostly come from **diacritics**
(ö → o, ü → u, ı → i, ą → a) and isolated letters; English and CJK scripts are
near-perfect on this clean ink. TrOCR small (English only) does better than Vision
in English here, but the figures published on **real** handwriting (IAM) are around
4% CER for *small*, 3.4% for *base*: synthetic ink is easier than real
handwriting. The **int8** models (dynamic quantization from the Xenova export) give
empty or wrong text under rten 0.28: use only after a fix (or in f16 / f32).

### OCR (printed text, Arial Unicode 28 px; pages of 6 accented lines, 10 in English)

| Engine | en | fr | de | pl | tr | ru | Latency / page (native) |
|---|---|---|---|---|---|---|---|
| ocrs (12 MB) | 0% | 10.8% | 8.9% | 11.3% | 13.7% | 94% | 0.32–0.50 s |
| **PP-OCRv5, det. mobile v5** (20.7 MB) | 0% | **0%** | 0.4% | **0%** | **0%** | 0% | **0.14–0.39 s** |
| PP-OCRv5, det. mobile v3 (18.4 MB) | 0% | 0% | 0% | 0% | 1.4% | 0% | 0.15–0.42 s |
| PP-OCRv5, det. server v5 (104 MB) | 0% | 0% | 0% | 0% | 0.5% | 0% | 0.58–1.47 s |
| Vision (Apple) | 0% | 0% | 0.4% | 0% | 0% | 0% | 0.86–2.4 s |

CER, with **our** conversions of the official weights (current Latin recognition, 836
characters). The third-party conversion tried first (`monkt/paddleocr-onnx`) carried an
**old** Latin recognition (504 classes) that lost ą, ż, ı (pl 4.5%, tr 3.7%);
the current official weights read Polish and Turkish without error here. ocrs replaces each
accented letter with “?”. **PP-OCRv5 is the default OCR outside Apple** (v5 mobile
detection); ocrs remains the lightweight fallback.

**Wasm** (`wasm32-unknown-unknown` + SIMD128 probe under Node 26, one thread): module 4.5 MB
(1.2 MB gzip); load 0.1 s (mobile det. + Latin); 3-line page **1.5–2.3 s**, text
identical to native; with server detection, 8–9 s per page.

**Rotated pages** (`RotationMode`, `examples/rotation.rs`: 3 fr/de/en pages rotated by 0°,
90°, 180°, 270°, v5 mobile detection + Latin):

| Mode | CER 0° | 90° | 180° | 270° | Correct orientation | Average time / page |
|---|---|---|---|---|---|---|
| without deskewing | 0% | 99.7% | 83.4% | 100% | 3/12 | 116 ms |
| trials (box shape, then confidence) | 0% | 0% | 0% | 0% | 12/12 | 256 ms (+120%) |
| **PP-LCNet_x1_0_doc_ori classifier** (6.8 MB, Apache-2.0) | 0% | 0% | 0% | 0% | 12/12 | **185 ms (+60%)** |

Mode `Auto` (default): the classifier if installed, otherwise the trials. A straight page
costs only one read with the trials (confidence ≥ 0.9); the classifier adds ≈ 70 ms to
each page (Intel i9, one call). An initial measurement, on a loaded machine, gave 275 / 661 /
467 ms: same ratios. Skewed text (angles not multiples of 90°) not handled.

### Math (Pix2Text MFR 1.5, rten)

6 formulas out of 10 exact (`x^{2}+2x+1`, `y=3x-5`, `\frac{a+b}{2}`, `\sqrt{x}`, `2x+3=7`,
`x^{3}-x`); errors: case (`\frac{I}{X}`, `e^{X}`), `c` read as `e`, `f(x)=x+1` misread.
Median latency 346 ms; load 0.24 s. 5 formulas go directly into `nb-plot`.

### Sizes and wasm

| Item | Size |
|---|---|
| Probe wasm module (nb-recognize + rten + TrOCR, release, LTO, SIMD128) | 4.5 MB (1.2 MB gzip) |
| TrOCR small f32 / int8 | 246 MB / 63 MB |
| TrOCR base f32 / int8 | 1.3 GB / 337 MB |
| Pix2Text MFR 1.5 f32 | 120 MB |
| ocrs (detection + recognition) | 12 MB |

**Wasm executed** (not just compiled): the probe (`wasm32-unknown-unknown`, SIMD128) loads
TrOCR small f32 from bytes in 0.65 s and reads one line in **2.2 s** under Node 26 (V8,
single thread), text identical to native. Real browser not tested; 246 MB of model to
download and keep in memory: on the Web, prefer the server or a smaller model.

## Recommendation

**For the owner.**

1. **Apple (iPad, iPhone, Mac): Vision** — free, 22 of the 23 languages (not Filipino),
   ~100 ms per line in page mode, very good quality in English, French, Spanish, Italian,
   Portuguese, Dutch, Japanese, Chinese, Russian on clean ink; more fragile on
   diacritics (German, Polish, Swedish, Turkish, Ukrainian). It is Notability's main
   platform: **Vision is enough to launch search in handwriting and text conversion on
   Apple**.
2. **Windows: Windows Ink** (system online recognition, languages = installed packs) —
   code ready, to be validated on a Windows machine.
3. **Linux, Android, Web: PP-OCRv5** (Apache-2.0) — default OCR (accents correct in
   French, German, Polish, Turkish), rotated pages deskewed, and handwriting fallback (English
   CER 0.5–0.7%, 32 ms per line, Latin and Cyrillic languages), 8 MB per language; models
   converted by us from the official weights (clean provenance). TrOCR moves to **research only** (IAM). It
   remains worse than Vision on diacritics and does not read trajectories; for homogeneous
   quality in 23 languages outside Apple and Windows, **MyScript iink** remains the only
   option (or ML Kit Digital Ink on Android, free but proprietary).
4. **Suggested decision**: start without MyScript (Vision + Windows Ink + TrOCR English as fallback,
   research only where there is no engine), measure on **real** handwritten
   notes (observation bench), and license MyScript only if parity across Android / Web /
   Linux in 23 languages is required — the `commercial` slot allows plugging it in without
   touching the rest. Math: Pix2Text MFR (MIT) everywhere; TexTeller on the server side if
   quality is lacking.

## Tests

`cargo test -p nb-recognize` (core, 12 tests; 15 with `synth,onnx,vision`); `tests/backends.rs` (5 tests on the real engines, skipped if models or fonts are missing: TrOCR + stroke attachment, Pix2Text, Vision page/line in French with strokes, Vision OCR, ocrs OCR); `cargo test -p nb-recognize --features synth`
(glyph skeleton); `cargo check -p nb-recognize --features onnx,ocrs --target wasm32-unknown-unknown`;
`windows_ink.rs` checked by `cargo check --target x86_64-pc-windows-msvc` in a probe
crate (the whole crate does not cross-check to Windows: `libsqlite3-sys` from `nb-store`
requires the Windows C headers). Bench: `cargo run --release -p nb-recognize --example eval --features synth,onnx,ocrs,vision`.

## Not verified / limitations

- **Synthetic ink only**: skeletonized font glyphs + jitter. No measurement on
  real handwriting (no royalty-free dataset at hand, no tablet): the
  figures are **optimistic**, especially for TrOCR and math. 3 sentences per language outside
  English: wide confidence intervals.
- **Windows Ink**: compiled (`cargo check --target x86_64-pc-windows-msvc`), never run.
- **iOS / iPadOS**: Vision has only been run on macOS; the same objc2 code targets iOS
  (not compiled for iOS here).
- **Android**: nothing integrated (proprietary ML Kit to decide on; open model possible).
- **Wasm**: run under Node, not in a browser; ocrs not run in wasm (compiled);
  `nb-recognize` pulls in `nb-search` → `nb-store` (and `wasm-bindgen`) for the search types.
- **int8 models**: wrong output under rten 0.28 (TrOCR); cause not analyzed.
- **Language**: TrOCR ignores language (English); Vision receives the language + English as fallback.
  No automatic language detection.
- **Segmentation**: side-by-side columns not separated; strongly slanted handwriting not
  tested; touching cursive words taken as a single word (the engine separates them afterwards).
- **Math**: multiline formulas, matrices, systems not tested; case of isolated letters
  unreliable. Chemistry and units (inventory §11) not tested.
- **Graphs**: entity `EntityBody::Graph` (ops `CreateGraph` / `ModifyGraphs`, a Dowze Note
  extension); in `.ntb`, extension entry `dowze-note/ext-ops` (read back by Dowze Note, ignored by
  other readers: the note appears there without its graphs). Rotation and scale respected in
  rendering, hit testing, and PDF export; labels do not rotate with a shear
  (non-conforming placements rejected elsewhere).
- **PP-OCRv5**: pages rotated by 90°/180°/270° deskewed; skewed text (other angles)
  not handled (axis-aligned boxes); Chinese, Japanese, Korean, Thai not measured; run in wasm
  under Node, not in a browser. Artifacts to be hosted by the owner
  (`DOWZE_NOTE_MODELS_BASE`, unresolved provisional URL).
- **Index**: recognition runs on the calling thread (idle, one page at a time); no
  dedicated background thread yet. Word ↔ stroke attachment is not persisted (recomputed).
- Model licenses: taken from Hugging Face model cards and repositories; the IAM question
  (TrOCR) and HierText CC BY-SA (ocrs) are to be validated.
