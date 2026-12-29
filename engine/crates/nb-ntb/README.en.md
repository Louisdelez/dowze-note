# nb-ntb — `.ntb` format

[Français](README.md) | **English** | [简体中文](README.zh-CN.md)

> English translation of the [French original](README.md). If there is any discrepancy, the French version prevails.

`nb-ntb` reads and writes the Notability Web/Desktop exchange format (`.ntb`). It converts losslessly between the `.ntb` log and the Dowze Note operation log (`nb-model`). It also imports old iOS notes (`.note`) as ops, behind the `legacy-note` feature.

The code is written solely from our specifications, `docs/specs/format-ntb.md` and `docs/specs/format-ntb.fbs`. No original code, template, or third-party file is reused: all test data is produced by our tests.

| Module | Role |
|---|---|
| `fb` | Minimal FlatBuffers, written by hand (see the decision below) |
| `codec` | Field-by-field correspondence between the 36 op tables and `nb_model::Op`, same `id`s and defaults as the `.fbs` |
| `convert` | Rewriting of Dowze Note extensions on write; resolution of implicit values on read |
| `archive` | ZIP container |
| `export` | Text layer as Markdown, RTF, and plain text; page images via the `PageRenderer` hook |
| `images` | Image import as pages (PNG, JPEG, GIF, WebP, BMP) |
| `library` | Library archive (`library.json` + one `.ntb` per note) and restore |
| `study` | Study cards: manual entry / TXT / CSV / Anki `.apkg` import, 3,000-card limit, CSV export |
| `legacy` | iOS `.note` import (`legacy-note` feature) |

Size: about 2,850 lines of code and 640 lines of tests.

## Decision: hand-written FlatBuffers rather than `planus`

1. **Union of structs.** `CommentAnchor` and `ConnectorEndpoint` place an out-of-line struct, pointed to directly by the union (specification §2.6). `flatc` and `planus` cannot produce this case.
2. **Structs beyond the object size.** The reference writer places structs beyond the announced object size (§2.4). Our reader only checks buffer bounds: it accepts these files and refuses any access outside the buffer.
3. **Deterministic output.** The same ops always produce the same bytes:
   - parent written before its children, positive references;
   - natural alignment of scalars and structs (8 bytes for `Uuid` and `AssetHash`);
   - shared vtables.
4. **Little code and no generation.** The generic reader and writer fit in about 400 lines. The correspondence with `nb-model` would have been hand-written anyway.

## Reading

`archive::read` proceeds as follows:

1. It validates the archive:
   - `version` is `1`;
   - `manifest.json` is valid JSON;
   - `noteBundle` is present;
   - `SchemaVersion` does not exceed 21;
   - each asset's name is the SHA-512 of its content (extension ignored);
   - the thumbnail is read if present;
   - other entries are kept as-is.
2. It decodes the ops and discards transient ones.
3. It passes them through `normalize_foreign_ops`: sort by `Id`, one copy per `Id` (preferably the one with a `ServerTime`), `seq` ranks per site.
4. It resolves what `.ntb` leaves implicit:
   - a `CreatePage` without `Background` receives the note's default background;
   - an anchor page becomes its current location;
   - a connector's page is that of a free endpoint, otherwise that of the attached entity.

The reader accepts deflate and stored entries.

## Writing

`archive::write` produces, in order: `version`, `noteBundle`, `manifest.json`, `assets/<sha512>` without extension, `thumbnail.png`, then the additional entries. Entries are deflated with fixed dates, and `SchemaVersion` is 21.

Before encoding, `convert::to_ntb_ops` makes the log expressible in `.ntb`:

| Dowze Note case | Written in `.ntb` |
|---|---|
| Page anchor (sequence slot) | Page identifier |
| Page move by restore (undo) | `MoveTo` after the preceding page |
| `MoveText` | `InsertString` at the destination, with the same identifiers as our slots, then `RemoveChars` of the old characters (conversion site 65534). Subsequent references are redirected to the new characters |
| Style mark deleted at the end of the log (undoing a style) | Omitted, as are mark deletions and revivals |
| Neutralized op, transient op | Omitted |
| `Page` or `Origin` alone in a placement op | Filled in with the current value (`.ntb` requires them together) |
| Return to implicit Z order | Explicit `ZIndex` equal to the creation `client_time` |

## Round-trip coverage

Test `every_op_kind_roundtrips_to_identical_state`: a note is written, read back, then replayed in a fresh replica.

- The **materialized state is identical**, including LWW timestamps.
- The **second write is identical byte for byte**.
- The bundle contains the **34 durable types**; types 26 and 29 are transient by definition and are never written.

| `.ntb` types | What is covered |
|---|---|
| 1 `SetMetadata` | all fields, including `CoverPageId` and the “undefined” `SetString` envelope |
| 2 `AssetCloudPersisted` | site 65535 |
| 3 / 4 pages | PDF range (`PageOffset`, `PagesConsumed`, `CropBoxes`, rotation); move; bookmark |
| 5 / 6 recordings | asset, segments, `ZIndex` |
| 7–11 text | `InsertChar`, `InsertString` (emoji outside the basic plane), `RemoveChar`, `RemoveChars`, `ReviveChars`, note body (absent `TextField`) |
| 12–14 styles | the twelve attributes; empty envelopes; paragraph range; character and paragraph `ClearStyle` |
| 15–17 ink | paths copied byte for byte, `StyleMap`, pen, effects, ribbon, fill, live streaming with provisional tail |
| 18 / 19 shapes | line with handles and arrow, polygon, ellipse, dimension, `SmartHighlight`, `Force` |
| 20 / 21 groups | |
| 22 / 23 blocks | text (paper, margins, width fitting), image (crop, mirror, caption, URL), math, table |
| 24 positions | page, origin, rotation, scale, `ZIndex` |
| 25 deletions | six lists: entities, pages, table axes |
| 27 PDF fields | text and boolean |
| 28 checkboxes | including the first paragraph (without `Location`) |
| 30 / 31 comments | four anchors, resolution, pin move |
| 32 / 33 connectors | three endpoint kinds, elbows, terminations, label |
| 34–36 tables | axes, cells, sizes, header |

The other tests verify:

| Test | Content |
|---|---|
| `undo_redo_history_roundtrips` | 15 undos and 5 redos; same texts, paragraphs, pages, and entities |
| `extensions_are_rewritten` | `MoveText` (forward, back, deletion of a moved character), undone mark, page put back in place, neutralized op: same rendering |
| `reader_accepts_stored_entries_extensions_and_extra_files` | stored entries, `<sha512>.pdf` assets, iPad entries preserved |
| `reader_rejections` | the reader's eight rejection cases |
| `minimal_file_per_spec_procedure` | §9 procedure |
| `foreign_order_duplicates_and_default_background` | disorder, duplicates, implicit background |
| `random_notes_roundtrip` | proptest of 48 random notes: identical rendering and stable rewrite |
| `legacy` (`legacy-note` feature) | synthetic `.note` (keyed archive built by the test) and prototype document with PDF background, rotated image, styled text, highlighter with audio time, recording |

## `.note` import (`legacy-note` feature)

The feature relies on the prototype's `dowze-note-import` crate, included by path. It decodes `Session.plist` and produces a `dowze_note_core::Note`, which `legacy::from_core_note` converts into ops:

- metadata;
- pages (paper, or **vector PDF background**: the original PDF is found in the package under `…/PDFs/<nom>`, instead of the image rasterized by the prototype);
- strokes: origin plus relative path in f16, width and force derived from pressure;
- styled text;
- images, with crop and rotation;
- recordings and audio times of elements;
- Z order preserved.

## Other formats (phase 2)

### Text layer export (`export`)

- **Reading order.** Body text comes first. Then, page by page, blocks are taken from top to bottom and then left to right: text, image captions, tables, and formulas.
- **`to_markdown`.**
  - CommonMark, plus GFM tables and checkboxes.
  - Bold, italic, and strikethrough; highlighting with `==…==`; links; inline code and code blocks with their language; lists and block quotes.
  - Formulas in `$$…$$`. Special characters are escaped.
- **`to_rtf`.**
  - RTF 1.x with a color table (text and highlighting).
  - Bold, italic, underline, strikethrough, superscript, subscript, and size.
  - Lists as text, `\trowd` tables, Unicode as `\uN?`.
- **`to_plain_text`.** Cells separated by tabs.
- **Page images.** `export_page_images` calls a `PageRenderer`, which `nb-render` implements with its off-screen rendering. The hook receives the format (PNG or JPEG with its quality), the scale, and the “paper or transparent background” choice. File names follow the pattern `<titre> - page <n>.png`.

### Image import (`images`)

- The format and size are read from the header, without decoding.
- Each image creates a page at the end, with the note's default background. The image is centered within the margins and reduced if needed, never enlarged (1 px = 1 pt).
- A single undo removes the page and its image.
- The bytes go into `nb-store`'s asset store.
- An unrecognized file (HEIC for example) makes the entire import fail, with no partial import.

### Library archive (`library`)

- **Archive contents.**
  - `library.json`: workspaces, organizers, note summaries (including trash), audio streams, and study reviews.
  - `notes/<uuid>.ntb`: a file readable by any `.ntb` reader, with the referenced assets and the thumbnail.
  - `audio/<uuid>`: the raw audio streams.
- **Private entries of the `.ntb`.** They allow lossless restoration:
  - `dowze-note/snapshot`: the local snapshot, because the log may have been compacted;
  - `dowze-note/ops`: the native log following the snapshot, including study ops.
- **`restore_library`.**
  - A note already present is restored as a **copy**, under a new identifier, or skipped according to `OnConflict`.
  - Restored ops are marked “to send”; the server ignores duplicates.

### Study cards (`study`)

- **Formats read.**
  - Manual entry: term and definition separated by a tab or a comma; cards separated by a line ending or a `;`.
  - Anki TXT, with its `#separator` and `#html` headers.
  - RFC 4180 CSV: separator detected, header recognized and ignored.
  - `.apkg`: `collection.anki2`, `anki21`, or `anki21b` compressed with zstd (`ruzstd`). The database is read in memory with `rusqlite` (function `serialize`).
- **Anki field cleanup.**
  - HTML is reduced to text.
  - Cloze texts `{{c1::…}}` are converted.
  - Audio and images are removed, as in the original.
- **Limit.** `FREE_IMPORT_CARD_LIMIT = 3000` (`offres-quotas.md`) is checked before any write. `apply_import` creates the deck and its cards in one undo step.
- **wasm.** `.apkg` is not supported (no SQLite): the function returns `Unsupported`, and the web client goes through the service (`POST /v1/study/imports`). Other formats work everywhere.
- **`export_csv`.** Writes `front,back` in CRLF, with RFC 4180 escaping.

### Real files

If `DOWZE_NOTE_NTB_SAMPLES` points to a directory, `cargo test -p nb-ntb --test formats` reads back every `.ntb` it contains, including subdirectories. It rewrites it, reads it back, then compares the ops, assets, and materialized state. No file is copied into the repository.

## Limitations

- **No `.ntb` equivalent** (lost on write, documented):
  - `PositionLocked` of strokes and connectors;
  - changes to the tool, audio duration, force, or smart highlighter after creation;
  - a comment already resolved at creation;
  - a PDF field reset to its original value (written as empty text);
  - page, origin, rotation, and scale of connectors.
- **`Set*` “undefined” envelope**: it is read as the creation value or the default. Rendering is identical, but the byte of a foreign file is not.
- **Page anchors under concurrency**: the “page → current slot” resolution is done in `Id` order. For concurrent page moves, the position may differ from the author's; the result remains deterministic.
- **Conversion identifiers**: ops added by the `MoveText` rewrite use site 65534.
- **Compacted notes**: local compaction in `nb-store` removes the beginning of the log. `nb-ntb` must receive the complete log; it does not reconstruct ops from a state. The library archive works around the problem with the private entry `dowze-note/snapshot`, but the `.ntb` of a compacted note, when read by other software, contains only the end of the log.
- **Function graphs** (Dowze Note extension `CreateGraph` / `ModifyGraphs`): no `.ntb` object equivalent. These ops, and the generic ops targeting a graph (`SetDeleted`, `ModifyPlacements`), are written in full in the ZIP entry **`dowze-note/ext-ops`** (`b"ENX1"` + postcard, module `ext`); the bundle keeps only the expressible part. Dowze Note re-injects them on read (exact round trip, test `graphs_survive_roundtrip_in_extension_entry`); another reader ignores the entry and sees the note without graphs.
- **Study ops** (decks, cards): they have no `.ntb` equivalent and are omitted on write, as are deletions that target only them. The library archive preserves them.

## Commands

```text
CARGO_TARGET_DIR=target-model cargo test -p nb-ntb [--features legacy-note]
CARGO_TARGET_DIR=target-model cargo clippy -p nb-ntb --all-targets [--features legacy-note] -- -D warnings
CARGO_TARGET_DIR=target-model cargo build --target wasm32-unknown-unknown -p nb-ntb
```
