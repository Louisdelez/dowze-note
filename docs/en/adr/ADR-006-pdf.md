# ADR-006 — PDF: pdfium + hayro behind a trait, krilla for export, lopdf for forms

[Français](../../adr/ADR-006-pdf.md) | **English** | [简体中文](../../zh-CN/adr/ADR-006-pdf.md)

> English translation of the [French original](../../adr/ADR-006-pdf.md). If there is any discrepancy, the French version prevails.

- **Status**: proposed (phase 1, implemented in `engine/crates/nb-pdf`)
- **Date**: November 13, 2026
- **Scope**: rendering, text, structure, forms, import into a note, PDF and image export, Office conversion on all platforms
- **Related documents**: `docs/PLAN_PRODUCTION.md` §3.1 (`nb-pdf`), §4 phase 1; `docs/INVENTAIRE_FONCTIONS.md`
  §6 (PDF import, Office, forms, `LayoutBehavior`), §7 (dark mode), §8 (pages, outlines), §18;
  `docs/specs/format-ntb.md` §6.3, §6.4, §6.13; `docs/specs/ecrans/07-import.md`,
  `21-export-impression.md`, `23-gestionnaire-pages.md`; `engine/crates/nb-pdf/README.md`

## Context

The plan requires a "faithful" PDF everywhere: importing very large files with a table of contents, annotations, form fields, rotation, background copying, dark mode inversion, and an export where the original pages remain **vector**. Targets range from iPad to browser (wasm), with a canvas tiled in 512 px (ADR-003). The prototype rasterized each page to PNG on import (hayro) and wrote the export by hand with `pdf-writer` (Helvetica WinAnsi, no original page).

Constraints: 100% Rust on the logic side; permissive licenses; the web without native libraries; no third-party PDFs in the repository (tests on files we make ourselves).

## Decisions

### 1. Rendering: `PdfBackend` trait, pdfium natively, hayro on the web and as fallback

| Option | Pros | Cons | Verdict |
|---|---|---|---|
| **pdfium (pdfium-render, dynamic)** | Chromium engine: maximum compatibility (non-embedded fonts, JBIG2, partial XFA, forms), battle-tested text and character boxes | C++: per-platform binary (≈ 5–8 MB), not reentrant, static mandatory on iOS | **Native** |
| **hayro (Rust)** | Pure Rust, wasm, reentrant (parallel tile threads), standard fonts included, RC4/AES passwords, annotation rendering | Younger; some advanced features missing | **Web + fallback** |
| MuPDF | Excellent rendering | **AGPL** (or commercial license) | Rejected |
| PDF.js (web) | Browser reference | JavaScript, no shared code with native | Rejected |
| Rasterize on import (prototype) | Simple | Blurry when zoomed, memory, non-vector export | Rejected |

A single trait (`PdfBackend` → `PdfDocument : Send + Sync`): opening (password), geometry, rendering of an area through any transformation, text, outline, links, fields. Both engines render into the same "rendered page space"; the **structure** (outline, links, fields, boxes) is read by the same code (`hayro-syntax`, lazy) for both, hence identical results on all platforms. pdfium runs on an **actor thread** (sole owner of the library).

Distribution: pinned binaries from `bblanchon/pdfium-binaries` (chromium/8125, the version for `pdfium-render 0.9.5`), downloaded by `scripts/fetch-pdfium.sh` in CI and bundled in the package (Frameworks, next to the exe, `jniLibs`, static link on iOS via the `pdfium-static` feature). If the library is missing, `default_backend()` falls back to hayro without a visible error.

### 2. Tiles

512 px tiles at levels `2^(n/2)` (same as `nb-render`), PDF page placed according to `LayoutBehavior` and `quarter_turns`, white under the visible area, transparent elsewhere (the note paper below). `TileRenderer`: priority queue, N threads, merging of identical requests, cancellation by token before rendering, bounded LRU cache in bytes; synchronous on wasm. Documents opened by asset in an LRU `DocumentCache`. Dark mode is an inversion **at render time** (negative or luminance), never a modification of the data.

### 3. Mapping to the model (`.ntb`)

* Import = one `CreatePages` per range of consecutive pages of the same size; `PdfPageSource` (`page_offset`, `pages_consumed`, `crop_boxes` in sizes, `total_pages`, `layout`). The rank of each page is kept by `nb-model` (`pdf_page_index`).
* Modifying a background (rotating, pasting) = `ModifyPages` on **one** page with a source of **one** page. Rotation makes the page's entities follow (op `ModifyPlacements` in the same undo step).
* `LayoutBehavior`: fit (`FitCropBox`) or only shrink (`Downscale*`) the CropBox, or the MediaBox for `DownscaleMaxBox`, centered. "Add space" expands the boxes in a derived PDF (the asset) rather than adding a field to the model: representable in `.ntb` as is.
* Protected PDF: the stored asset is decrypted on import.
* Forms: values in the note (`SetPdfField`), filled PDF **derived** on demand (lopdf) for display and export; the original file is never modified.

### 4. Export: krilla (and not pdf-writer alone)

| Option | Pros | Cons | Verdict |
|---|---|---|---|
| **krilla** | High level on pdf-writer: TrueType/CFF font subsetting + `ToUnicode` (real text), PNG/JPEG/GIF/WebP images, transparency and blend modes, link annotations, outline, metadata, **PDF/A validation**, and **embedding of PDF pages** (hayro-write) | Embedded pages = content stream only (annotations lost); embedded PDF forbidden in PDF/A | **Chosen** |
| pdf-writer alone (prototype) | Total control, lightweight | Font subsetting, images, page embedding, PDF/A: all to rewrite | Rejected |
| lopdf as a base (modify the source PDF) | Keeps interactive forms | Merging multiple sources and adding content is laborious, no font subsetting | Kept **for forms only** |
| pdfium (FPDF_ImportPages + objects) | Keeps everything | Unavailable on the web; poor content-writing API | Rejected |

Consequence: before embedding, lopdf writes the form values then **flattens** the annotations' appearances into the page content; links are recreated by krilla (internal if the target page is exported). In PDF/A-2b/3b, the original pages are rasterized (adjustable resolution). Text goes through the `TextLayout` trait (glyph runs) that `nb-text` will implement; `BasicTextLayout` (one font, word wrap) is used in the meantime. Image export goes through the `PageRasterizer` hook (off-screen rendering of `nb-render`); default: export PDF then render.

### 5. Office → PDF

On workstations, `office` feature: `soffice --headless --convert-to pdf` with a disposable LibreOffice profile and a timeout; elsewhere, server-side conversion with the same LibreOffice. The resulting PDF follows the normal import path.

## Consequences

### Positives (measured, release, hayro / pdfium chromium/8125 on macOS x86_64)

* 1,000 pages: open 3.3 / 4.2 ms (+2.3 MB on the Rust side), first tile 5.6 / 5.5 ms, whole page at 200% in 11–19 / 12 ms, 1,000 thumbnails in 0.43 / 1.1 s under a 32 MB cache (pdfium, serialized on one thread, does not benefit from parallelism), import in one op, vector export of the note in 110–120 ms.
* The two engines agree: 0.03 to 0.43% differing pixels (antialiased edges) on the test pages, identical text, outline, links and fields.
* Round trip import → export → render: original pages nearly identical apart from annotations (average difference < 3 levels in the controlled areas); original text and added text extractable; links and outline preserved.
* One structure and placement code for all platforms; wasm compiles (hayro).

### Negatives and risks

* pdfium was only run on macOS x86_64; the other targets are verified at compile time. Pitfall fixed: pdfium-render sets `FPDF_REVERSE_BYTE_ORDER` by default (RGBA output, not BGRA); the engine sets it explicitly and `backends_agree` checks the channel order.
* Forms flattened on export (non-interactive); field text in Helvetica WinAnsi.
* Two versions of `hayro-syntax` (0.7 via krilla, 0.9) and three of `skrifa`: wasm size.
* Notability values unknown: width of "Add space", rotation direction and tracking of annotations (chosen: they follow), unit of image cropping (chosen: pixels).

### Follow-up

1. CI: `fetch-pdfium.sh` for the other target families (Windows, Linux, Android, iOS, arm64).
2. Wire up `nb-text` (`TextLayout`) and `nb-render` (`PageRasterizer`, PDF tiles under the ink).
3. Interactive forms on export (rewrite the AcroForm on the produced pages).
4. Interrupting rendering mid-page (checkpoint in hayro's `Device`; progressive rendering `FPDF_RenderPageBitmap_Start`).
5. Request to `nb-model` / `nb-ntb`: clarify the unit of `BlockProps::crop`; keep `crop_boxes` in sizes (current choice compatible with `.ntb`).
