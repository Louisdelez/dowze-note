# nb-pdf — PDF in Dowze Note

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

Everything related to PDF (`docs/PLAN_PRODUCTION.md` §3.1, phase 1 “PDF”): tile rendering at any zoom, text with character boxes, outline, links, forms, protected PDFs, import into a note (`nb-model`), page manager operations, faithful export (krilla), image export, Office → PDF conversion. Decision and alternatives: `docs/adr/ADR-006-pdf.md`.

The crate produces and consumes `nb-model` types (`PageBackground`, `PdfPageSource`, `PdfLayout`, `Payload::CreatePages` / `ModifyPages` / `SetPdfField`…); it does not duplicate the model.

```text
src/
  backend/mod.rs     PdfBackend / PdfDocument trait, PageInfo, Bitmap (premultiplied RGBA), RenderRequest,
                     CancelToken, PasswordPrompt + open_with_prompt, default_backend()
  backend/hayro.rs   100% Rust engine (hayro 0.9, vello_cpu); text via a Device that collects glyphs
  backend/pdfium.rs  pdfium engine (pdfium-render 0.9, dynamic library) on an “actor” thread
  backend/cache.rs   DocumentCache: documents per asset, bounded LRU, filled variants (forms)
  structure.rs       boxes, /Rotate, outline, links, fields (hayro-syntax, common to both engines)
  text.rs            TextPage: characters + boxes, lines, search, selection, word, snapping highlighter
  geom.rs            Affine, RectF, quarter turns, placement according to LayoutBehavior
  tiles.rs           512 px tiles, 2^(n/2) levels, TileRenderer (threads, priorities, cancellation), LRU TileCache
  night.rs           “night mode” inversion at render time (negative or luminance)
  forms.rs           filling (/V, /AS, /AP), flattening annotations, decryption (lopdf)
  import.rs          PDF import → CreatePages, “Add space”, rotate / delete / move /
                     copy-paste the background, images as pages, outline mapped to the note's pages
  export/mod.rs      note → PDF (krilla): paper, vector PDF pages, ink, shapes, blocks, links, outline, PDF/A
  export/ink.rs      nb-ink contours → paths; shapes; arrows
  export/text.rs     TextLayout trait (contract for nb-text) + BasicTextLayout (fallback, one font)
  export/images.rs   PNG / JPEG per page; PageRasterizer hook (nb-render off-screen)
  office.rs          Office → PDF via `soffice --headless` (`office` feature, desktops)
tests/               render.rs, roundtrip.rs, perf.rs; common/ = PDF generators (krilla + lopdf)
golden/              reference images (PNG) produced and verified by the tests
```

## Engines

| Platform | Default engine | Fallback |
|---|---|---|
| macOS x86_64 / arm64, Windows, Linux | pdfium (dynamic) | hayro if the library is missing |
| Android | pdfium (`libpdfium.so` in the APK, `jniLibs/<abi>/`) | hayro |
| iOS / iPadOS | **static** pdfium (`pdfium-static` feature, `.xcframework`) | hayro |
| Web (`wasm32-unknown-unknown`) | hayro | — |

`default_backend()` chooses pdfium if it is compiled and its library loads, otherwise hayro. Both engines render into the **same space** (“rendered page”: origin at the top left of the visible CropBox, y downward, `/Rotate` applied) and share structure reading (`structure.rs`): outline, links, and fields are identical everywhere.

pdfium is not reentrant: a dedicated thread owns the library and the documents; other threads send it messages (`PdfiumDocument` is `Send + Sync`). hayro is reentrant: tile threads render in parallel.

### Obtaining pdfium (not versioned in the repository)

Precompiled binaries from **bblanchon/pdfium-binaries** (built from Chromium sources; pdfium is under BSD-3-Clause, its third-party dependencies — FreeType, libjpeg-turbo, zlib, ICU… — are under permissive licenses listed in the archive). Pinned version: **chromium/8125**, the one `pdfium-render 0.9.5` expects (`pdfium_latest` feature = `pdfium_8125`).

```text
crates/nb-pdf/scripts/fetch-pdfium.sh <plateforme>     # → crates/nb-pdf/vendor/pdfium/<plateforme>/
```

| Target | Archive | Delivered file | Where to bundle it |
|---|---|---|---|
| macOS x86_64 | `pdfium-mac-x64.tgz` | `lib/libpdfium.dylib` | `DowzeNote.app/Contents/Frameworks/` (signed with the app); universal: `lipo -create` with arm64 |
| macOS arm64 | `pdfium-mac-arm64.tgz` | `lib/libpdfium.dylib` | same |
| Windows x64 / arm64 | `pdfium-win-x64.tgz`, `pdfium-win-arm64.tgz` | `bin/pdfium.dll` | next to `DowzeNote.exe` (Velopack package) |
| Linux x64 / arm64 | `pdfium-linux-x64.tgz`, `pdfium-linux-arm64.tgz` | `lib/libpdfium.so` | `lib/` next to the executable (AppImage, Flatpak) |
| Android | `pdfium-android-arm64.tgz`, `-arm`, `-x64`, `-x86` | `lib/libpdfium.so` | `app/src/main/jniLibs/<abi>/` |
| iOS | `pdfium-ios-device-arm64.tgz`, `pdfium-ios-simulator-arm64.tgz` | static library | static link (`--features pdfium-static`, `xcframework`): the App Store rejects `.dylib` outside a framework |

Runtime lookup (`backend::pdfium::library_candidates`): explicit path, `PDFIUM_DYNAMIC_LIB_PATH` environment variable (file or directory), executable directory, `../Frameworks`, `../lib`, `lib/`, current directory, system libraries. On the web, pdfium is **not** used (pdfium's wasm builds have a non-growable heap or weigh several MB): hayro is enough.

## Conventions with the model

* **PDF pages** (`format-ntb.md` §6.4): an import emits **one `CreatePages` per range** of consecutive PDF pages of the same size (a homogeneous 1,000-page PDF = one op). `PdfPageSource`: `page_offset` = first page, `pages_consumed` = number of pages, `crop_boxes` = one size per page, `total_pages`. The displayed page is `NoteState::pdf_page_index` (rank maintained by the model). Any background modification (rotate, paste) targets **one** page with a source of **one** page.
* **`LayoutBehavior`** (`geom::placement`): the reference box (visible CropBox; MediaBox for `DownscaleMaxBox`) is fitted into the note page, proportions preserved, centered; `FitCropBox` (default) enlarges or reduces, `Downscale*` only reduces. On import, the note page takes the box's size: the three modes coincide until the page changes size (background pasted elsewhere, template). Page rotation (`quarter_turns`) is applied afterward.
* **Rotate**: `quarter_turns ± 1`, displayed size swapped; the page's entities and the connectors' free endpoints **follow** (origin transformed, rotation ± π/2). Undoable in one step; undo also restores the correct PDF rank.
* **“Add space”** (None, Left, Right, Both): each page's CropBox/MediaBox is widened in a derived PDF (lopdf) that becomes the asset; default width 0.5 × the page (Notability value unknown, `07-import.md` question 1).
* **Protected PDFs**: `open_with_prompt` asks for the password (hook `PasswordPrompt`, 5 attempts, cancellation possible). On import, the stored asset is **decrypted**: rendering and export no longer need it. (Notability rejects these files; Dowze Note accepts them after entry.)
* **Forms**: values are in the note (`SetPdfField`, LWW per (asset, full name)). `forms::note_values` reads them, `forms::fill` derives a filled PDF (`/V`, `/AS`, appearances regenerated in Helvetica WinAnsi, `/NeedAppearances`); `DocumentCache::get_filled` caches it for tiles. Types: text (one or more lines), checkbox, radio, list / drop-down list; push buttons and signatures are read-only.
* **Night mode**: `Inversion::Full` (negative) or `Luminance` (hue preserved), applied only to PDF background tiles (imported images are not inverted, §7 of the inventory).

## Tiles

```rust
let doc = cache.get(&asset_hash)?;                                    // DocumentCache
let pdf_page = state.pdf_page_index(page_id).unwrap();
let src = TileSource::for_page(doc, pdf_page, &background, Inversion::None)?;
let level = level_for_zoom(zoom);                                     // scale 2^(level/2)
for (x, y) in visible_tiles(page_size, level, &viewport) {
    renderer.request(&src, level, x, y, priority, move |key, tile| { /* upload the texture */ });
}
renderer.retain(|k| still_visible(k));                                // cancels what went off screen
```

Tile = 512 × 512 premultiplied RGBA (1 MiB), PDF page on a white background in its visible area, transparent elsewhere (the paper of `nb-render` shows underneath). Identical requests merged; cancellation before rendering (pdfium and hayro do not interrupt mid-page).

**Tile memory**: a single bounded LRU cache **in bytes**, shared by all documents (the least recently read tile is evicted first, regardless of its PDF).

| Platform | `DEFAULT_CACHE_BYTES` | Threads (`with_defaults`) |
|---|---|---|
| Web (`wasm32`) | 48 MiB (48 tiles) | 0 (synchronous rendering) |
| iOS, Android | 96 MiB | up to 4 |
| macOS, Windows, Linux | 160 MiB (like `nb-render`) | up to 4 |

```rust
let r = TileRenderer::new(threads, 32 << 20);   // explicit budget, in bytes
r.set_cache_budget(16 << 20);                     // at runtime (memory pressure): immediate eviction
let used = r.stats().cache_bytes;                 // bytes used; r.cache_budget() = budget
```

The budget counts only tile pixels; open documents are bounded separately (`DocumentCache`, by count).

## Text

`PdfDocument::text(page)` → `TextPage`: characters (`ch`, box, font size), spaces and line ends reconstructed, writing direction inferred (including rotated text). `search` (case, flexible whitespace), `char_at` / `nearest_char` / `word_at` / `selection_rects` (selection), `snap_highlight` (smart highlighter: text range under a stroke, rectangles per line).

## Export

```rust
let layout = BasicTextLayout::new(FontData { data: inter_bytes, index: 0 }).unwrap(); // or nb-text
let ctx = ExportContext { assets: &store, backend: &*default_backend(), text: &layout, ink: InkConstants::default() };
let (pdf, report) = export_pdf(state, &ctx, &ExportOptions::default())?;
```

* original **vector** PDF pages (XObject embedded by krilla/hayro-write), forms written then annotations **flattened** (krilla only embeds the content stream), links recreated (internal if the target page is exported), PDF outlines mapped to the exported pages;
* ink: `nb-ink` contours filled as a single path per stroke (exact union), highlighter in “multiply” with the opacity of its color, below the ink; ribbons above;
* **function graphs** (`graph` feature, enabled by default; `EntityBody::Graph` entity): geometry recomputed by `nb-plot` from the model's parameters, curves / axes / ticks / grid / markers as **vector paths** (round strokes), labels as **real text** (layout `nb-text`, embedded subset font + `ToUnicode`: “time”, “π/2”, “(3, 9)” can be selected and searched), placement rotation included (`tests/graph.rs`);
* shapes (lines and Bézier, arrows, polygons, ellipses, dashes/dots, fill), connectors (straight, orthogonal, curved, terminations), tables (grid + cell text);
* PNG/JPEG/GIF/WebP images: crop (rectangle in image pixels), mirrors, placement rotation and scale, rounded corners;
* real text (subset font + `ToUnicode`) via the `TextLayout` trait: `nb-text` will provide its glyph runs; until then `BasicTextLayout` (one font, sizes, colors, links, underline, strikethrough, highlighting; note body distributed across pages);
* options: paper yes/no, annotations only, page range, whiteboard → a single page sized to the content, PDF/A-2b/3b (PDF pages then rasterized at `rasterize_dpi`: krilla rejects embedded PDFs in PDF/A; creation date required), title.

Images: `export::images::export_images(state, &mut rasterizer, pages, dpi, ImageFormat::Png | Jpeg(q))`. The `PageRasterizer` hook receives `nb-render`'s off-screen rendering (identical to the screen); `PdfRasterizer` (default) exports to PDF then renders each page with the PDF engine.

## Office → PDF

`office::convert_bytes(bytes, "cours.docx", timeout)` launches `soffice --headless --norestore --convert-to pdf --outdir <tmp>` with a throwaway LibreOffice profile (`-env:UserInstallation=file:///…`), kills the process after the timeout, and returns the PDF (to be imported with `import::prepare`). `soffice` is looked up in `DOWZE_NOTE_SOFFICE`, the `PATH`, then `/Applications/LibreOffice.app`, `/usr/lib/libreoffice`, `%ProgramFiles%\LibreOffice`. `office` feature, compiled only on macOS, Windows, and Linux; elsewhere the conversion is done by the server (same LibreOffice). Extensions: doc(x), odt, rtf, ppt(x), odp, key, xls(x), ods, csv, pages, txt.

## Tests

```text
CARGO_TARGET_DIR=target-pdf cargo test -p nb-pdf                      # 14 unit + 11 render + 10 round-trip
CARGO_TARGET_DIR=target-pdf cargo test -p nb-pdf --features office    # + 2 (conversion skipped without LibreOffice)
CARGO_TARGET_DIR=target-pdf cargo test --release -p nb-pdf --test perf -- --ignored --nocapture
CARGO_TARGET_DIR=target-pdf cargo clippy -p nb-pdf --all-targets --all-features -- -D warnings
CARGO_TARGET_DIR=target-pdf cargo build -p nb-pdf --target wasm32-unknown-unknown
PDFIUM_DYNAMIC_LIB_PATH=$PWD/crates/nb-pdf/vendor/pdfium/mac-x64/lib cargo test -p nb-pdf   # both engines
NB_PDF_UPDATE_GOLDEN=1 cargo test -p nb-pdf                            # regenerates golden/
```

No third-party PDF: `tests/common` builds the files with krilla and lopdf (3 pages with text, shapes, image, links, two-level outline, page 2 with `/Rotate 90` and reduced CropBox; text/checkbox/radio/list form; 1,000 pages; RC4 128 encryption). Test font: Tuffy (public domain, `tests/fonts/`).

| Test | Verifies |
|---|---|
| `render.rs` | geometry (`/Rotate`, CropBox), reference images, agreement of the two engines, tiles = full render at 3 zooms, tiles in quarter turn, night mode, background rendering + cancellation, text and search (including rotated page), snapping highlighter, outline and links, field reading, password (wrong then right, cancellation), bounded document cache |
| `roundtrip.rs` | import (ranges, sizes, ranks), export → new render (vector pages identical to the original, ink, “multiply” highlighter, extractable real text, links, outline), options (range, annotations only, PDF/A-2b), PNG/JPEG, whiteboard on a single page, filled form then exported, rotate / copy-paste background / move / delete + undo, added margin on a rotated page, encrypted PDF import, images as pages, outline mapped to the note, paper (lines, grid, dots) and body text distributed over two pages |
| `perf.rs` | 1,000 pages: opening, first tile, full page at 200%, 1,000 thumbnails with bounded cache, text, import, export |

Reference images (`golden/`, visually inspected): `sample_p1..3` (rotated and cropped page), `roundtrip_p1..3` (annotations on PDF), `annotations_only_p3`, `form_filled`, `form_exported`, `rotated_page` (annotations that follow the rotation), `add_space_right_p2`, `night_p1`, `paper_lines`, `paper_grid`, `paper_dots`.

## Measurements (`--release`, Intel i9-9880H, shared machine, load 4–23)

Synthetic PDF of 1,000 Letter pages (text + shapes, 0.7 MB). Two runs; pdfium = chromium/8125 (`mac-x64`).

| Measurement | hayro | pdfium |
|---|---|---|
| Opening | **3.3–6.5 ms**, +2.3 MB | **4.2 ms**, +2.3 MB¹ |
| Geometry of the 1,000 pages (after opening) | 4–10 µs | 3 µs |
| First 512 px tile (page 500, zoom 100%) | **5.6–9.7 ms** | **5.5–7.0 ms** |
| Full page at 200% (12 tiles, 4 threads) | 11–19 ms | 12 ms (single pdfium thread) |
| 1,000 thumbnails (one tile per page, cache capped at 32 MB) | 0.43–0.51 s, peak +55 MB | 1.1–1.5 s, peak +34 MB¹ |
| Text of one page | ≈ 2 ms | ≈ 1 ms |

¹ Rust allocations only: pdfium's C++ heap is not counted. pdfium is serialized on one thread: it does not benefit from the 4 tile threads (hayro does).

| 1,000-page PDF note + 100 text blocks | Value |
|---|---|
| Import (one `CreatePages` op) | 3 ms |
| **Export** (vector pages, krilla) | **110–120 ms**, 1.0 MB, peak +21 MB |

Engine agreement (`backends_agree`, threshold 48 levels): 0.43%, 0.03%, and 0.11% differing pixels on the three test pages, all on anti-aliased edges.

## Dependency licenses

All permissive, no copyleft (189 crates, `cargo metadata`): hayro, hayro-syntax, hayro-write, krilla, pdfium-render, skrifa, png, sha2, subsetter (MIT OR Apache-2.0); lopdf, rustybuzz (MIT); jpeg-encoder ((MIT OR Apache-2.0) AND IJG); tiny-skia-path, brotli (BSD-3); a few Zlib, ISC (libloading), Unicode-3.0, BSL-1.0 (ryu, optionally with Apache-2.0). Standard fonts embedded by hayro: Foxit (BSD, those of pdfium). pdfium binary: BSD-3-Clause + third-party licenses (FreeType FTL/GPL at choice → FTL, libjpeg-turbo, zlib, ICU…) to reproduce in the application's notices.

## Known limitations

* pdfium has only been run on macOS x86_64; iOS (static), Android, Windows, Linux, and arm64 are verified at compile time only.
* Cancellation in the middle of a page is impossible (neither pdfium nor hayro exposes a practical stopping point): cancellation acts before rendering each tile.
* Export: forms are **flattened** (no longer interactive); annotations of the source PDF other than links are flattened too. Form text in Helvetica WinAnsi (characters outside Latin-1 → `?`).
* Rich text: `BasicTextLayout` has only one font (no real bold/italic, no bidirectional text or complex shaping); math blocks exported as LaTeX source; image captions not exported. `nb-text` will replace the layout via `TextLayout`.
* Pencil: average opacity per stroke, without grain; orthogonal connectors simplified (one elbow).
* PDF/A: PDF pages rasterized (krilla constraint); PDF/A-1 not offered (transparency).
* Image crop interpreted in image pixels, rounded-corner radius 10 pt: to be confirmed.
* Multiple versions of `hayro-syntax` (0.7 for krilla, 0.9 for rendering) and `skrifa` in the tree: wasm size to be reduced when krilla follows hayro 0.9.
